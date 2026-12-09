# Built-in Module Registry Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Centralize approved host functions with capability requirements and make the script runtime install only functions granted to a plugin.

**Architecture:** `app-module-registry` is framework-agnostic and depends only on `app-plugin-api`; it stores function descriptors (name + required capability) and resolves them against a granted-capability set. `app-script-runtime` (feature-gated) materializes the granted descriptors as Rune native functions. No raw OS handles are exposed.

**Tech Stack:** Rust 1.99.1; Rune Language 0.14.2 behind `script-runtime`.

**Spec:** `docs/superpowers/specs/2026-12-09-builtin-module-registry-design.md`

## Global Constraints

- Default deny: a function with `Some(cap)` is available only if `cap` is in the granted set; `None` means always available.
- Only `app-script-runtime` depends on Rune Language; registry stays framework-agnostic.
- No raw filesystem/network/process handles in scripts; built-in bodies must be safe stubs.
- Required checks: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, feature-on runtime tests.

## Review Focus

- Empty granted set: expect only `add` available; test in Task 1 and Task 2.
- Duplicate registration: expect `RegistryError::DuplicateName`; test in Task 1.
- Granted `Notifications`: expect `notify` available but `network_fetch` still denied; test in Task 1 and Task 2.
- Script calling a denied function: expect `Compile` error (function not installed); test in Task 2.
- Unknown function name in the runtime materializer: expect `RegistryError::UnknownName` mapped to `ScriptError::Compile`; test in Task 2.

---

### Task 1: Framework-agnostic registry crate

**Files:**
- Create: `crates/app-module-registry/Cargo.toml`
- Create: `crates/app-module-registry/src/lib.rs`
- Modify: `Cargo.toml` (workspace member)

**Interfaces:**
- Consumes: `app_plugin_api::Capability`.
- Produces: `BuiltinFunction { name: &'static str, capability: Option<Capability> }`, `is_available_to(&self, granted: &[Capability]) -> bool`, `BuiltinRegistry::{new, register, granted, names}`; `RegistryError::{DuplicateName(String), UnknownName(String)}`.

- [ ] **Step 1: Write failing tests** for: default deny (only `add`), granted subset exposes matching function, duplicate registration rejected, unknown name lookup.
- [ ] **Step 2: Run `cargo test -p app-module-registry` and verify failures are missing types/methods.**
- [ ] **Step 3: Implement the registry** with the four preloaded descriptors and typed errors.
- [ ] **Step 4: Run tests and full workspace checks; all green.**
- [ ] **Step 5: Commit** `feat: capability-aware built-in registry`.

### Task 2: Wire registry into the script runtime

**Files:**
- Modify: `crates/app-script-runtime/Cargo.toml` (dependency on registry, feature-on only)
- Modify: `crates/app-script-runtime/src/lib.rs`

**Interfaces:**
- Consumes: `app_module_registry::{BuiltinRegistry, BuiltinFunction, RegistryError}`.
- Produces: `ScriptRuntime::with_registry(budget, granted: &[Capability]) -> Result<Self, ScriptError>` (feature-gated); the existing `new(budget)` delegates to `with_registry(budget, &[])`.

- [ ] **Step 1: Write failing feature-on tests**: `add` works with empty grants; `notify` denied with empty grants; `notify` works when `Notifications` granted while `network_fetch` still denied; result type remains `i64`.
- [ ] **Step 2: Run `cargo test -p app-script-runtime --features script-runtime` and verify RED.**
- [ ] **Step 3: Implement the Rune function bodies table** for `add`, `notify`, `read_workspace`, `network_fetch` (safe stubs returning deterministic integers, no real IO); install only granted descriptors; map `RegistryError::UnknownName` to `ScriptError::Compile`.
- [ ] **Step 4: Run feature-on and full workspace checks; all green.**
- [ ] **Step 5: Commit** `feat: install only granted built-in functions`.

### Task 3: Documentation and roadmap

**Files:** Modify `docs/RUNE_LANGUAGE_INTEGRATION.md`, `docs/ROADMAP.md`, `docs/SECURITY.md`.

- [ ] **Step 1: Document the registry**, default-deny behavior, and that built-in bodies are safe stubs (no real IO).
- [ ] **Step 2: Tick roadmap Phase 3.2.**
- [ ] **Step 3: Run full checks and commit** `docs: record built-in registry status`.
