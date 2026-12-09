# Rune Language Runtime Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a feature-gated Rune Language runtime crate with a narrow host API, typed errors and an instruction budget, disabled by default.

**Architecture:** `app-script-runtime` compiles without Rune Language unless `script-runtime` is enabled. When enabled it builds a `Context` containing only an approved `add` native function, compiles the supplied source with `rune::prepare`, and runs it on a `Vm` with a bounded instruction budget. Script errors are plugin failures, not process failures.

**Tech Stack:** Rust 1.99.1; Rune Language (`rune-rs/rune`) 0.14.2 behind `dep:rune-lang`.

**Spec:** `docs/superpowers/specs/2026-12-09-rune-language-runtime-design.md`

## Global Constraints

- Rune Language is `rune-rs/rune` 0.14.2, MSRV 1.88; never conflate with Rune UI (`anomalyco/rune`).
- Feature `script-runtime` must be off by default.
- Do not expose raw filesystem, network or process handles to scripts.
- Do not claim a sandbox; budgets are best-effort host limits.
- Required checks: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo test -p app-script-runtime --features script-runtime`.

## Review Focus

- Feature off: `ScriptRuntime::new` returns `ScriptError::Disabled`; test in Task 1.
- Compile error in source: expect `ScriptError::Compile`, no panic; test in Task 2.
- Infinite loop: expect `ScriptError::Limit`, not a hung test; test in Task 2.
- Unknown host function: expect `Compile` (module only exposes `add`); test in Task 2.
- Budget zero: expect immediate `Limit`, not a success; test in Task 2.

---

### Task 1: Feature-gated crate skeleton and disabled behavior

**Files:**
- Create: `crates/app-script-runtime/Cargo.toml`
- Create: `crates/app-script-runtime/src/lib.rs`
- Modify: `Cargo.toml` (workspace members + workspace dependency)

**Interfaces:**
- Consumes: nothing.
- Produces: `ScriptError` enum (`Disabled`, `Compile(String)`, `Runtime(String)`, `Limit(String)`), `ScriptRuntime::new(budget: u64) -> Result<Self, ScriptError>`, `run(&self, source: &str, a: i64, b: i64) -> Result<i64, ScriptError>`.

- [ ] **Step 1: Write the failing test** in `crates/app-script-runtime/src/lib.rs`: with the feature off, `ScriptRuntime::new(1000)` is `Err(ScriptError::Disabled)`.
- [ ] **Step 2: Run `cargo test -p app-script-runtime` and verify it fails** because the crate/type does not exist.
- [ ] **Step 3: Implement the crate skeleton** with `thiserror` typed errors and the `#[cfg(not(feature = "script-runtime"))]` branch returning `Disabled`.
- [ ] **Step 4: Run the test and verify it passes; run full workspace checks.**
- [ ] **Step 5: Commit** `feat: feature-gated script runtime crate skeleton`.

### Task 2: Feature-on execution, budget and errors

**Files:**
- Modify: `crates/app-script-runtime/src/lib.rs`, `crates/app-script-runtime/Cargo.toml` (feature).

**Interfaces:**
- Consumes: `rune-lang::{Context, Module, Source, Sources, Vm}` (aliased crate name).
- Produces: feature-on `ScriptRuntime::new` and `run` using `add` native function and `Vm` budget.

- [ ] **Step 1: Write failing feature-on tests** for: trusted script sum; compile error; infinite loop budget; unknown host function; zero budget.
- [ ] **Step 2: Run `cargo test -p app-script-runtime --features script-runtime` and verify failures are feature/absence of behavior, not typos.**
- [ ] **Step 3: Implement the feature-on path**: `Module::new().function("add", |a: i64, b: i64| a + b).build()`; `Context::with_default_modules()?.install(module)?`; compile via `rune_lang::prepare`; set instruction budget on `Vm`; convert errors into `ScriptError` variants.
- [ ] **Step 4: Run feature-on tests and full workspace checks; ensure all pass.**
- [ ] **Step 5: Commit** `feat: run approved scripts with instruction budget`.

### Task 3: Documentation and roadmap

**Files:** Modify `docs/RUNE_LANGUAGE_INTEGRATION.md`, `docs/ROADMAP.md`, `docs/SECURITY.md`.

- [ ] **Step 1: Update integration doc** with implemented status, feature flag, verified Rune Language version/MSRV and the "not a sandbox" caveat.
- [ ] **Step 2: Tick roadmap Phase 3.1** and add a security note that scripts are untrusted and budgets are best-effort.
- [ ] **Step 3: Run full checks and commit** `docs: record script runtime status and limits`.
