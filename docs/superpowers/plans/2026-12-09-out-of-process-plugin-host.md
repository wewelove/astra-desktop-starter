# Out-of-process Plugin Host Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a versioned, untrusted-input-hardened IPC protocol and a thin out-of-process host that never executes plugin code in the main process.

**Architecture:** `app-plugin-host` separates a pure protocol/validation core (`protocol.rs`, fully testable) from process lifecycle (`host.rs`, thin `std::process::Child` wrapper). The caller supplies the executable path; plugin manifests never choose what binary runs. Capability grants are default deny via `app-plugin-api`.

**Tech Stack:** Rust 1.99.1; `serde`/`serde_json`, `thiserror`, `uuid`, `app-plugin-api`.

**Spec:** `docs/superpowers/specs/2026-12-09-out-of-process-plugin-host-design.md`

## Global Constraints

- PROTOCOL_VERSION = 1; MAX_LINE_BYTES = 64 KiB.
- Treat every IPC line as untrusted: validate version, plugin id, size, ids, nonces before use.
- Default deny: requested capabilities are granted only if in the host's approved set.
- Executable path is caller-supplied, never from plugin data; no arbitrary code in the main process.
- Tests must not spawn arbitrary executables.
- Required checks: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.

## Review Focus

- Wrong protocol version in a request/response: expect `ProtocolError::InvalidVersion`; test in Task 1.
- Oversized line (>64 KiB): expect `TooLarge` without parsing; test in Task 1.
- Empty plugin id: expect `InvalidPluginId`; test in Task 1.
- Requested capability not approved: expect it stripped from grants / `UnapprovedCapability`; test in Task 1 and Task 2.
- Response with wrong nonce or plugin id: expect `InvalidResponse`; test in Task 2.

---

### Task 1: Versioned protocol core

**Files:**
- Create: `crates/app-plugin-host/Cargo.toml`
- Create: `crates/app-plugin-host/src/protocol.rs`
- Create: `crates/app-plugin-host/src/lib.rs` (module + re-exports)
- Modify: `Cargo.toml` (workspace member)

**Interfaces:**
- Consumes: `app_plugin_api::Capability`.
- Produces: `PROTOCOL_VERSION`, `MAX_LINE_BYTES`, `HostRequest`, `Command`, `PluginResponse`, `ProtocolResult`, `encode<T: Serialize>`, `decode<T: DeserializeOwned>`, `validate_request(&HostRequest, &[Capability]) -> Result<(), ProtocolError>`, `ProtocolError`.

- [ ] **Step 1: Write failing tests** in `protocol.rs`: round-trip; wrong version; empty plugin id; oversized line; unapproved capability.
- [ ] **Step 2: Run `cargo test -p app-plugin-host` and verify RED.**
- [ ] **Step 3: Implement the protocol** with serde derives, length check before JSON parse, and capability validation against the approved set.
- [ ] **Step 4: Run tests and full workspace checks; all green.**
- [ ] **Step 5: Commit** `feat: versioned IPC protocol with validation`.

### Task 2: Process lifecycle and default-deny grants

**Files:**
- Create: `crates/app-plugin-host/src/host.rs`
- Modify: `crates/app-plugin-host/src/lib.rs`

**Interfaces:**
- Consumes: Task 1's protocol types, `app_plugin_api::{PluginManifest, Capability}`.
- Produces: `PluginHost::new(approved: Vec<Capability>)`, `PluginHost::plan_grants(&PluginManifest) -> Vec<Capability>`, `PluginHost::launch(&self, manifest: &PluginManifest, executable: &Path) -> Result<PluginProcess, HostError>`, `PluginProcess::ping(&mut self, nonce: u64) -> Result<(), HostError>`, `PluginProcess::shutdown(&mut self)`, `HostError`.

- [ ] **Step 1: Write failing tests**: `plan_grants` default-deny and approved subset; launch with a nonexistent executable returns typed `Io` error; response validation rejects wrong nonce/plugin id via a pure `validate_response` helper.
- [ ] **Step 2: Run `cargo test -p app-plugin-host` and verify RED.**
- [ ] **Step 3: Implement the host**: validate manifest, compute grants, spawn with piped stdio; ping writes a newline-terminated request and reads/validates one response line; shutdown kills and waits. No arbitrary executable in tests.
- [ ] **Step 4: Run tests and full workspace checks; all green.**
- [ ] **Step 5: Commit** `feat: out-of-process plugin lifecycle`.

### Task 3: Documentation and roadmap

**Files:** Modify `docs/ROADMAP.md`, `docs/SECURITY.md`, `docs/ARCHITECTURE.md`.

- [ ] **Step 1: Document the host**, protocol version/size limits, default-deny and the caller-supplied executable rule; note that real plugin binaries need a separate SDK and are not shipped.
- [ ] **Step 2: Tick roadmap Phase 3.3.**
- [ ] **Step 3: Run full checks and commit** `docs: record plugin host status`.
