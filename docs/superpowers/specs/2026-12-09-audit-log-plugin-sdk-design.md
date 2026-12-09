# Design: Plugin audit log + real plugin SDK

Date: 2026-12-09

## Intent

Close two gaps called out in `docs/SECURITY.md` and `docs/ARCHITECTURE.md`:

1. Record plugin security events (permission grants, startup, failures,
   revocation) instead of only returning typed errors.
2. Ship a real, reusable plugin-side SDK implementing the v1 JSON-line
   protocol, plus a runnable example binary, so the IPC path can be exercised
   end-to-end in CI rather than only via pure-function unit tests.

## Goals

- Audit events are structured, typed, and testable without a real log system.
- The host emits events for: grant plan, successful launch, launch failure,
  invalid/unexpected response, and shutdown (revocation).
- SDK implements the v1 client loop: read `HostRequest` from stdin, validate
  it, dispatch to a handler, emit `PluginResponse` on stdout with the matching
  nonce/protocol/id.
- An example binary uses the SDK to answer `Ping`; an integration test spawns
  it and verifies a real stdio round-trip through `PluginHost`.

## Non-goals

- No file-based/rotating audit log, no external log service, no new runtime
  dependency beyond `tracing` (already a workspace dep).
- No dynamic library loading; no arbitrary plugin execution in the main
  process. The example binary is a normal child process.
- No new protocol version. Wire format stays v1: newline-delimited JSON with
  `HostRequest` / `PluginResponse` types from `app-plugin-host`.
- No resource quotas or cancellation tokens (separate future work).

## Constraints

- `AGENTS.md`: framework/OS-agnostic core, typed errors, rustdoc + tests on
  public APIs, no `unwrap()`/`expect()` in production paths, untrusted input.
- The protocol core is currently in `app-plugin-host`. To avoid a circular
  dependency (SDK → host protocol, host test → SDK example), the wire types
  must live in a dependency both crates can use. Move them into a new small
  crate `app-plugin-protocol` and re-export from `app-plugin-host` for
  compatibility. This changes no wire format.
- The example binary is built via `cargo test` integration harness using
  `env!("CARGO_BIN_EXE_<name>")`; no shelling out to `cargo build` inside tests.

## Approaches considered

1. **trait + tracing default (chosen)** — `AuditSink` trait with a
   `TracingAuditSink` default; in-memory sink for tests. Pluggable, no new
   deps, easy assertions. Rejected alternatives: plain `tracing` events
   (untestable, not replaceable); file sink (needs rotation/permissions).
2. **SDK crate + example + E2E test (chosen)** — reusable client loop and
   handler API, runnable `ping` example, real round-trip test. Rejected:
   library-only (no proof of end-to-end), binary-only (no reuse).
3. **E2E via `env!("CARGO_BIN_EXE_...")` (chosen)** — integration test in
   `app-plugin-host/tests` spawns the prebuilt example binary directly.
   Rejected: manual script (not in CI), no E2E (unverified path).

## Design

### `app-plugin-protocol` (new crate)

- Moves `protocol.rs` from `app-plugin-host`: constants, `ProtocolError`,
  `Command`, `HostRequest`, `PluginResponse`, `encode`, `decode`,
  `validate_request`.
- `app-plugin-host` depends on it and re-exports the same names, so existing
  users (`use app_plugin_host::{...}`) keep working.
- Pure functions, no I/O, no runtime deps beyond `serde`/`serde_json`/`thiserror`.

### `app-plugin-host` audit additions

- New module `audit.rs`:
  - `AuditEvent` enum: `GrantPlan { plugin_id, granted }`,
    `Launch { plugin_id, executable }`, `LaunchFailed { plugin_id, reason }`,
    `InvalidResponse { plugin_id, nonce }`, `Shutdown { plugin_id }`.
    (Capability/ids are owned values; no borrowed lifetimes.)
  - `AuditSink` trait: `fn record(&self, event: &AuditEvent);` with
    `Send + Sync`.
  - `TracingAuditSink` default: emits `tracing::info!`/`warn!` with structured
    fields.
  - `MemoryAuditSink` (test-only behind `#[cfg(test)]` or public for downstream
    tests) storing `Vec<AuditEvent>` behind a `Mutex`.
- `PluginHost::new(approved)` keeps signature; add
  `with_sink(approved, Arc<dyn AuditSink>)` constructor. Default uses
  `TracingAuditSink`.
- Emit events:
  - `plan_grants` cannot record by itself (takes `&self`, no mutation needed —
    sink can still record through interior mutability). Record `GrantPlan` in
    `launch` after computing grants.
  - `launch` success → `Launch`; error → `LaunchFailed`.
  - `ping` invalid response → `InvalidResponse`.
  - `shutdown` → `Shutdown` (also on `Drop` via `shutdown`).
- Reason field is a string derived from the typed error (`error.to_string()`),
  preserving typed errors for callers.

### `app-plugin-sdk` (new crate)

- Depends on `app-plugin-protocol` + `app-plugin-api` + `serde_json` +
  `thiserror` + `tracing`.
- `PluginHandler` trait: `fn handle(&mut self, command: Command) ->
  Result<(), String>`.
- `run(handler)`: BufRead stdin lines; for each line `decode::<HostRequest>`,
  `validate_request`, build `PluginResponse { protocol: PROTOCOL_VERSION,
  plugin_id: request.plugin_id, nonce, result }`, `encode` to stdout, flush.
  Decode/validation errors produce an error response with nonce 0 when the
  request cannot be parsed; never panic.
- `SdkError` typed error (`Io`, `Protocol`).
- Unit tests covering: valid ping round-trip through in-memory reader/writer,
  wrong version produces error response, oversized line rejected.

### Example binary `astra-ping-plugin`

- lives in `crates/app-plugin-sdk/src/bin/astra-ping-plugin.rs`.
- uses SDK with a handler that returns `Ok(())` for `Ping`.
- Its manifest id is a constant `org.astra.ping`.

### Integration E2E test

- `crates/app-plugin-host/tests/plugin_roundtrip.rs`.
- `env!("CARGO_BIN_EXE_astra-ping-plugin")` gives the path to the example
  binary (Cargo builds bins for integration tests of the same package only —
  since the bin is in a different crate, use a path computed from
  `target_dir` instead, or move the example bin into `app-plugin-host` via a
  `[[bin]]` that depends on the SDK. Resolution: put a thin `[[bin]]` wrapper
  in `app-plugin-host` that calls the SDK's `run`, so
  `CARGO_BIN_EXE_astra-ping-plugin` is available to the host's integration
  test without cross-crate env var assumptions.)
- Test: build `PluginHost::new(vec![])`, manifest with id `org.astra.ping`,
  `launch` the example binary path, `ping(42)` → `Ok(())`, `shutdown` → `Ok`,
  and assert `MemoryAuditSink` recorded `GrantPlan`, `Launch`, `Shutdown`.

### Docs

- `SECURITY.md`: state audit logging is implemented (trait + tracing) and that
  a real SDK + E2E test exist; keep resource quotas as remaining gap.
- `ARCHITECTURE.md`: add `app-plugin-protocol`, `app-plugin-sdk` to map; remove
  "no real plugin binaries are shipped" claim.
- `README.md` crate list update.
- `docs/PLATFORM_SMOKE_TESTS.md`: no change needed (CI covers E2E).

## Risks / decisions made by builder

- Extracting shared protocol crate is a public API move; re-exports preserve
  compatibility. This is a call by the builder, recorded here.
- Example bin placed in `app-plugin-host` via `[[bin]]` so the integration
  test can reference `CARGO_BIN_EXE_*`. Builder call.
- `MemoryAuditSink` made public behind `#[cfg(any(test, feature = "test-utils"))]`
  so downstream tests can assert; no prod use. Builder call.
