# Audit log + real plugin SDK Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add structured audit logging to the plugin host and ship a real v1 plugin SDK with a runnable example, proving the IPC path end-to-end in CI.

**Architecture:** Extract v1 wire types into `app-plugin-protocol` (re-exported by `app-plugin-host` for compatibility) so both host and SDK depend on one source of truth. Add an `AuditSink` trait with a `tracing` default and an in-memory test sink to the host. Add `app-plugin-sdk` with a `PluginHandler` trait and a stdin/stdout client loop; a thin `[[bin]]` in `app-plugin-host` calls it so the integration test can spawn the compiled binary via `CARGO_BIN_EXE_*`.

**Tech Stack:** Rust 1.99.1, edition 2024, serde/serde_json, thiserror, tracing (all already workspace deps).

**Spec:** `docs/superpowers/specs/2026-12-09-audit-log-plugin-sdk-design.md`

## Global Constraints

- Pinned Rune UI rev `880390d51a5cf8ce905f0339d2d89e6e2c607153`; do not touch UI code.
- `AGENTS.md`: public APIs need rustdoc + tests; typed errors; no `unwrap()`/`expect()` in production paths; treat plugin input as untrusted; default deny.
- Wire format stays v1: newline-delimited JSON, `MAX_LINE_BYTES = 64 * 1024`, `PROTOCOL_VERSION = 1`.
- Re-export all protocol names from `app-plugin-host` so `use app_plugin_host::{...}` keeps compiling.
- Required validation after every task: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.

## Review Focus

- Wrong protocol version in a plugin request must be rejected and produce an error response, not a panic — covered in Task 3 SDK unit test.
- Oversized IPC line must be rejected before parsing — covered in Task 3 SDK unit test and existing protocol test (Task 1 preserves it).
- Empty plugin id in a request must be rejected — covered by preserved protocol test (Task 1).
- Audit events must include the correct plugin id and nonce — covered in Task 5 E2E assertions.
- An invalid response from a plugin must be recorded as `InvalidResponse` and return a typed error, not silently succeed — covered in Task 4 audit unit test.

---

### Task 1: Extract `app-plugin-protocol` crate

**Files:**
- Create: `crates/app-plugin-protocol/Cargo.toml`
- Create: `crates/app-plugin-protocol/src/lib.rs` (moved from `crates/app-plugin-host/src/protocol.rs`)
- Modify: `Cargo.toml` (add workspace member)
- Modify: `crates/app-plugin-host/Cargo.toml` (add app-plugin-protocol dep)
- Modify: `crates/app-plugin-host/src/lib.rs` (re-export from new crate, remove `mod protocol`)
- Delete: `crates/app-plugin-host/src/protocol.rs`

**Interfaces:**
- Consumes: existing `app-plugin-host/src/protocol.rs` content verbatim.
- Produces: crate `app_plugin_protocol` exporting `PROTOCOL_VERSION`, `MAX_LINE_BYTES`, `ProtocolError`, `Command`, `HostRequest`, `PluginResponse`, `encode`, `decode`, `validate_request`. `app_plugin_host` re-exports all of these under the same names.

- [ ] **Step 1: Add crate manifest and move protocol source**

Create `crates/app-plugin-protocol/Cargo.toml` with workspace deps: `serde`, `serde_json`, `thiserror`, `app-plugin-api`. Copy `crates/app-plugin-host/src/protocol.rs` to `crates/app-plugin-protocol/src/lib.rs`, adjusting the module doc to describe the standalone crate (keep all types/functions/tests unchanged).

- [ ] **Step 2: Update workspace and host manifests + lib.rs**

Add `"crates/app-plugin-protocol"` to workspace members in root `Cargo.toml`. In `crates/app-plugin-host/Cargo.toml` add `app-plugin-protocol = { path = "../app-plugin-protocol" }`. In `crates/app-plugin-host/src/lib.rs` replace `mod protocol;` and its `pub use protocol::{...}` with `pub use app_plugin_protocol::{Command, HostRequest, MAX_LINE_BYTES, PROTOCOL_VERSION, PluginResponse, ProtocolError, decode, encode, validate_request};`. Delete `crates/app-plugin-host/src/protocol.rs`.

- [ ] **Step 3: Verify no behavior change**

Run: `cargo test --workspace`
Expected: all tests pass, including 5 protocol tests now under `app_plugin_protocol` and 4 host tests, with no `use` breakage.

- [ ] **Step 4: Commit**

```bash
git add -A && git commit -m "refactor: extract app-plugin-protocol wire crate"
```

---

### Task 2: Add audit module (types + sinks) to host

**Files:**
- Create: `crates/app-plugin-host/src/audit.rs`
- Modify: `crates/app-plugin-host/src/lib.rs`

**Interfaces:**
- Consumes: `app_plugin_api::{Capability}`.
- Produces: `AuditEvent` enum with variants `GrantPlan { plugin_id: String, granted: Vec<Capability> }`, `Launch { plugin_id: String, executable: String }`, `LaunchFailed { plugin_id: String, reason: String }`, `InvalidResponse { plugin_id: String, nonce: u64 }`, `Shutdown { plugin_id: String }`; `AuditSink` trait `fn record(&self, event: &AuditEvent)` (`Send + Sync`); `TracingAuditSink`; `MemoryAuditSink` with `events()` returning a cloned `Vec<AuditEvent>`.

- [ ] **Step 1: Write failing test for audit sinks**

In `audit.rs` `#[cfg(test)] mod tests`: construct `MemoryAuditSink`, record a `GrantPlan` for `"org.example.demo"` with `vec![Capability::ReadWorkspace]`, assert `events()` returns exactly one matching `AuditEvent::GrantPlan`. Also assert `TracingAuditSink::record` compiles and returns `()`.

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p app-plugin-host audit`
Expected: compile FAIL — `AuditEvent`, `AuditSink`, `MemoryAuditSink`, `TracingAuditSink` undefined.

- [ ] **Step 3: Implement `audit.rs`**

Define `AuditEvent`, `AuditSink`, `TracingAuditSink` (use `tracing::info!`/`tracing::warn!` with structured fields, no new deps), `MemoryAuditSink` (wrap `Mutex<Vec<AuditEvent>>`, public). All public items get rustdoc. No `unwrap()` in production paths: use a documented invariant comment if lock is poisoned, or recover via `into_inner()`.

- [ ] **Step 4: Wire module into `lib.rs`**

Add `mod audit;` and `pub use audit::{AuditEvent, AuditSink, MemoryAuditSink, TracingAuditSink};`.

- [ ] **Step 5: Run test to verify it passes**

Run: `cargo test -p app-plugin-host audit`
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add -A && git commit -m "feat: plugin audit event types and sinks"
```

---

### Task 3: Add `app-plugin-sdk` crate with client loop

**Files:**
- Create: `crates/app-plugin-sdk/Cargo.toml`
- Create: `crates/app-plugin-sdk/src/lib.rs`

**Interfaces:**
- Consumes: `app_plugin_protocol::{Command, HostRequest, PluginResponse, PROTOCOL_VERSION, MAX_LINE_BYTES, decode, encode, validate_request}`, `app_plugin_api::Capability`.
- Produces: `SdkError` enum `Io(std::io::Error)` / `Protocol(app_plugin_protocol::ProtocolError)`; `PluginHandler` trait `fn handle(&mut self, command: &Command) -> Result<(), String>`; `serve<R: BufRead, W: Write>(reader: &mut R, writer: &mut W, expected_id: &str, handler: &mut impl PluginHandler) -> Result<(), SdkError>`.

- [ ] **Step 1: Write failing SDK tests**

In `lib.rs` `#[cfg(test)] mod tests`: use `Cursor<Vec<u8>>` as input and `Vec<u8>` as output. Build a valid `HostRequest` with `plugin_id = "org.example.demo"`, `granted = []`, `command = Ping { nonce: 42 }`, encode it, call `serve` with a handler returning `Ok(())`, assert the output decodes to a `PluginResponse` with matching protocol/id/nonce and `result = Ok(())`. Add two more tests: (a) request with `protocol = PROTOCOL_VERSION + 1` yields an error response (result is `Err`) with nonce preserved when parseable; (b) an oversized line (length > MAX_LINE_BYTES) yields an error response and `serve` does not panic.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p app-plugin-sdk`
Expected: compile FAIL — crate/types do not exist yet.

- [ ] **Step 3: Implement the SDK**

Add crate manifest with workspace deps `serde`, `serde_json`, `thiserror`, `tracing`, `app-plugin-api`, `app-plugin-protocol`. Implement `SdkError`, `PluginHandler`, and `serve`: loop over `reader.read_line(&mut line)`; on EOF return `Ok(())`; on IO error return `SdkError::Io`. For each line, attempt `decode::<HostRequest>` then `validate_request(&request, &[])` — note the SDK expects the host to send only capabilities it granted; validation against `&request.granted` is not meaningful, so validate version/id using a dedicated check (reuse `validate_request` with `&request.granted`, which checks version/id and trivially accepts its own capabilities). Build a `PluginResponse` with `protocol: PROTOCOL_VERSION`, `plugin_id: request.plugin_id`, `nonce` from the request (or 0 if unparseable), and `result` from `handler.handle(&request.command)` or the parse/validation error string. `encode` + `writer.write_all` + `flush`. Never panic on malformed input.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p app-plugin-sdk`
Expected: 3 tests PASS.

- [ ] **Step 5: Commit**

```bash
git add -A && git commit -m "feat: plugin SDK v1 client loop"
```

---

### Task 4: Emit audit events from host lifecycle

**Files:**
- Modify: `crates/app-plugin-host/src/host.rs`
- Modify: `crates/app-plugin-host/Cargo.toml` (add `tracing`, already transitive but declare explicit)

**Interfaces:**
- Consumes: Task 2 `AuditEvent`/`AuditSink`/`TracingAuditSink`/`MemoryAuditSink`; Task 1 re-exported protocol types.
- Produces: `PluginHost::with_sink(approved: Vec<Capability>, sink: Arc<dyn AuditSink>) -> Self`; existing `new` unchanged; `PluginProcess` gains a cloned `Arc<dyn AuditSink>`; `launch`/`ping`/`shutdown` emit events.

- [ ] **Step 1: Write failing host audit tests**

In `host.rs` tests: (a) `launch` with a nonexistent path records a `LaunchFailed` event for `"org.example.demo"` whose reason contains "No such file"; (b) `validate_response` mismatch via `ping` on a manually constructed invalid response records `InvalidResponse` with the expected nonce — test the pure emit path by calling a new `record_invalid_response(&self, nonce)` helper on `PluginProcess`, or by feeding a fake reader; simplest: add a `#[cfg(test)]` helper `PluginProcess::emit_invalid_response(nonce)` that calls the same sink path as `ping`. (c) `shutdown` records `Shutdown`; `Drop` also calls `shutdown`, assert only one `Shutdown` per explicit `shutdown` call (Drop after shutdown must not double-record — implement via a `shutdown_complete: bool` flag).

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p app-plugin-host host::tests`
Expected: compile FAIL — `with_sink`, sink field, and helper undefined.

- [ ] **Step 3: Implement audit emission**

Add `sink: Arc<dyn AuditSink>` to `PluginHost` and `PluginProcess`. `new` uses `Arc::new(TracingAuditSink)`. `with_sink` accepts a custom sink. In `launch`: compute grants, call `sink.record(GrantPlan)`, on spawn/pipe error call `sink.record(LaunchFailed { reason: e.to_string() })` before returning the typed error, on success `sink.record(Launch)`. In `ping`, when `validate_response` fails or response result is Err, record `InvalidResponse { nonce }`. In `shutdown`, record `Shutdown` once (guard with flag). `Drop` calls `shutdown` (which no-ops if already done). Keep all typed errors intact; audit is additive.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p app-plugin-host host::tests`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add -A && git commit -m "feat: emit plugin lifecycle audit events"
```

---

### Task 5: Example binary + E2E round-trip test

**Files:**
- Modify: `crates/app-plugin-host/Cargo.toml` (add `[[bin]] name = "astra-ping-plugin" path = "src/bin/astra-ping-plugin.rs"` and `app-plugin-sdk` dep)
- Create: `crates/app-plugin-host/src/bin/astra-ping-plugin.rs`
- Create: `crates/app-plugin-host/tests/plugin_roundtrip.rs`

**Interfaces:**
- Consumes: Task 3 `app_plugin_sdk::{serve, PluginHandler}`; Task 1 `Command`.
- Produces: a compiled binary `astra-ping-plugin` that speaks v1 over stdio; an integration test proving `PluginHost` ping round-trip and audit events.

- [ ] **Step 1: Write the example binary**

Create `src/bin/astra-ping-plugin.rs`: define `struct PingHandler` implementing `PluginHandler` with `handle` returning `Ok(())` for `Command::Ping { .. }`; in `main`, call `app_plugin_sdk::serve(&mut BufReader::new(stdin()), &mut stdout().lock(), "org.astra.ping", &mut PingHandler)` and map errors to `std::process::ExitCode::FAILURE`. No unwrap.

- [ ] **Step 2: Write the failing E2E integration test**

In `tests/plugin_roundtrip.rs`: use `MemoryAuditSink` from `app_plugin_host`, build `PluginHost::with_sink(vec![], Arc::new(sink.clone()))` (derive `Clone` on `MemoryAuditSink` or wrap in `Arc`), manifest id `"org.astra.ping"` with `requested_capabilities: vec![]`, `launch(..., Path::new(env!("CARGO_BIN_EXE_astra-ping-plugin")))`, `ping(42)` returns `Ok(())`, `shutdown()` returns `Ok(())`, then assert audit events include `GrantPlan`, `Launch`, `Shutdown` for that id.

- [ ] **Step 3: Run test to verify it fails**

Run: `cargo test -p app-plugin-host --test plugin_roundtrip`
Expected: FAIL — binary/target or audit assertions not yet satisfied.

- [ ] **Step 4: Implement/fix until it passes**

Add the `[[bin]]` and dep if missing; fix any audit-event ordering/duplication so the assertions hold. Run again.

- [ ] **Step 5: Commit**

```bash
git add -A && git commit -m "feat: real ping plugin and E2E IPC round-trip"
```

---

### Task 6: Docs + final validation

**Files:**
- Modify: `docs/SECURITY.md`
- Modify: `docs/ARCHITECTURE.md`
- Modify: `README.md`
- Modify: `docs/ROADMAP.md`

**Interfaces:**
- Consumes: all above.
- Produces: accurate docs.

- [ ] **Step 1: Update docs**

SECURITY.md: replace "Add audit logs..." with a statement that audit logging is implemented via `AuditSink`, and that a real SDK + E2E test exist; keep resource quotas/cancellation as the remaining gap; remove "Real plugin binaries are not shipped" claim. ARCHITECTURE.md: add `app-plugin-protocol` and `app-plugin-sdk` to the implementation map; update the "Real plugin binaries are not shipped" sentence. README.md: add the three new crates to the crate list. ROADMAP.md: mark the plugin audit/SDK follow-up items if present (otherwise leave).

- [ ] **Step 2: Run full validation**

Run: `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`
Expected: all pass.

- [ ] **Step 3: Commit and push**

```bash
git add -A && git commit -m "docs: record audit log and plugin SDK status" && git push -u origin main
```
