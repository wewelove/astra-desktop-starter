# Design: Out-of-process Plugin Host and Versioned IPC (Phase 3.3)

Date: 2026-12-09
Status: Approved (user asked to continue Phase 3.3)

## Intent

Add an out-of-process plugin host with a versioned IPC protocol. Third-party
extensions run in their own process, giving crash and resource isolation that
an in-process script sandbox cannot provide. The host never executes arbitrary
plugin code in the main process and treats every IPC message as untrusted.

## Goals / Non-goals

- Goals: a versioned request/response protocol over stdio with length limits;
  strict validation of protocol version, plugin id and message size; default
  deny on capabilities; explicit process lifecycle (spawn/health/shutdown);
  typed errors; tests that never spawn arbitrary executables.
- Non-goals: loading native dynamic libraries into the main process; claiming a
  security sandbox; implementing a real plugin SDK beyond the protocol;
  filesystem/network access from the host on behalf of untrusted plugins.
- Anti-goals: executing plugin code in the main process; trusting message
  contents; silently granting requested capabilities.

## Verified constraints

- `docs/SECURITY.md`: default deny, validate ids/versions/message sizes,
  treat IPC as untrusted, prefer out-of-process, add audit logs, define quotas.
- `app-plugin-api` provides `PluginIdentity` and `Capability`; capability
  grants use `granted_subset` (default deny).
- stdio JSON line protocol needs only `std` + `serde_json` (already a workspace
  dependency via Rune; add explicitly to the new crate).

## Approaches

1. **Dedicated `app-plugin-host` crate, stdio JSON-lines, pure protocol core
   (chosen)**. Protocol encode/decode and validation are pure functions, fully
   testable without spawning processes. Process management is a thin
   `std::process::Child` wrapper with explicit allowed executable path supplied
   by the caller (never from plugin-controlled data). Trade-off: real plugin
   binaries still need a separate SDK/repository; the protocol is the contract.
2. Reuse in-process script runtime for plugins. Rejected: no process isolation.
3. Native dynamic plugins. Rejected: unsafe/trusted code in main process.

## Design

- `crates/app-plugin-host/Cargo.toml`: `serde`, `serde_json`, `thiserror`,
  `app-plugin-api`, `uuid` (all workspace deps).
- `src/protocol.rs` (testable core):
  - `PROTOCOL_VERSION: u32 = 1`.
  - `HostRequest { protocol: u32, plugin_id: String, granted: Vec<Capability>, command: Command }`,
    `Command::Ping { nonce: u64 }`.
  - `PluginResponse { protocol: u32, plugin_id: String, nonce: u64, result: Result<(), String> }`
    (serde-friendly representation).
  - `encode(&impl Serialize) -> Result<String, ProtocolError>` and
    `decode<T: DeserializeOwned>(line: &str) -> Result<T, ProtocolError>`;
    `validate_request` rejects wrong version, empty plugin id, oversized line
    (MAX_LINE_BYTES = 64 KiB), and capabilities not in the approved set.
  - `ProtocolError::{InvalidVersion, InvalidPluginId, TooLarge, InvalidJson,
    UnapprovedCapability}`.
- `src/host.rs`:
  - `PluginHost { approved_capabilities: Vec<Capability> }`.
  - `PluginHost::launch(&self, manifest: &PluginManifest, executable: &Path)`
    validates the manifest, computes `granted_subset(&approved)`, and spawns the
    caller-provided executable with piped stdio. Returns `PluginProcess`.
  - `PluginProcess::ping(&mut self, nonce: u64)` writes a `HostRequest` line,
    reads one response line, validates protocol/plugin id/nonce, maps failures
    to `HostError`. `shutdown()` kills and waits.
  - `HostError::{Manifest(ManifestError), Protocol(ProtocolError), Io,
    InvalidResponse, ProcessExit}`.
- Tests: protocol round-trip; wrong version; empty id; oversized input;
  unapproved capability stripped/denied; mismatched nonce/plugin id rejected;
  manifest default-deny. No test spawns a real plugin binary — launch tests use
  a deliberately nonexistent path and assert a typed Io error, and a pure
  `plan_grants()` helper exposes the grant decision for testing.

## Verification

`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --
-D warnings`, `cargo test --workspace`.
