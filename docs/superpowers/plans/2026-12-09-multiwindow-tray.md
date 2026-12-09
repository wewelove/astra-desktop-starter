# Secondary Windows and System Tray Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add shared secondary windows and an opt-in system tray to the Rune UI backend, with headless lifecycle tests and honest per-platform capability records.

**Architecture:** Keep everything in `app-ui-rune` as backend-specific methods; do not change `UiAdapter`. Register a shared secondary window with `App::shared_window(SharedWindowSpec::new(...))` and verify its lifecycle without a display. Build the tray from pure-code pixel data and only when explicitly enabled, returning `TrayError::Unsupported` on unsupported hosts without touching the desktop in tests.

**Tech Stack:** Rust 1.99.1, Rune UI pinned at `880390d51a5cf8ce905f0339d2d89e6e2c607153`.

**Spec:** `docs/superpowers/specs/2026-12-09-multiwindow-tray-design.md`

## Global Constraints

- Rune git URL and rev must match every `[patch.crates-io]` entry in `Cargo.toml` exactly: `https://github.com/anomalyco/rune`, rev `880390d51a5cf8ce905f0339d2d89e6e2c607153`.
- Only `crates/app-ui-rune` may depend on Rune UI (ADR 0002).
- All APIs must exist at the pinned revision (ADR 0003); do not invent them.
- Tests must not create a real system-tray icon or invoke blocking native dialogs.
- Required checks after each task: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.

## Review Focus

- Empty/duplicate secondary-window key: expect `UiError::Failed` before touching Rune; test in Task 1.
- Closed shared window can be reopened without closing the main window; test in Task 2.
- Tray with empty id or duplicate item ids: expect `UiError::Failed`; test in Task 3.
- Unsupported tray host: expect `TrayError::Unsupported` propagation, not a panic; test in Task 3.
- macOS/Linux runtime claims: expect docs to say "pending", not "supported"; verified by reading updated docs in Task 4.

---

### Task 1: Secondary window module and registration spec

**Files:**
- Create: `crates/app-ui-rune/src/windows.rs`
- Modify: `crates/app-ui-rune/src/lib.rs` (module declaration, adapter field, `build_app`)

**Interfaces:**
- Consumes: `ShellState` from `shell.rs`.
- Produces: `SecondaryWindowSpec { key: String, title: String, width: u32, height: u32 }`, `secondary_view(&ShellState, &mut Cx<ShellState>) -> El`, and `RuneUiAdapter::register_secondary_window(spec: SecondaryWindowSpec) -> Result<(), UiError>`.

- [ ] **Step 1: Write the failing test** in `crates/app-ui-rune/src/lib.rs` tests: `register_secondary_window` rejects an empty key and duplicate key, and accepts a valid spec.
- [ ] **Step 2: Run `cargo test -p app-ui-rune` and verify the test fails** with "method not found".
- [ ] **Step 3: Implement `windows.rs` and the adapter method**: mirror `shell.rs` structure with key `"secondary-window"`; store specs in a `Vec`; use `SharedWindowSpec::new(key, title, (w, h), secondary_view)` inside `build_app`.
- [ ] **Step 4: Run the full checks; ensure all tests pass.**
- [ ] **Step 5: Commit** `feat: register shared secondary windows`.

### Task 2: Headless secondary-window lifecycle

**Files:**
- Modify: `crates/app-ui-rune/src/lib.rs` tests only.

**Interfaces:**
- Consumes: `Runtime::with_window`, `Runtime::shared_window_keys`, `Runtime::request_close_window` (verify exact names at the pinned revision before use).

- [ ] **Step 1: Write a failing test** asserting the registered secondary window key appears in the headless runtime, `with_window` renders its keyed element, and closing it does not close the main runtime (a subsequent frame still works).
- [ ] **Step 2: Run the test and verify it fails.**
- [ ] **Step 3: Adjust `build_app`/tests minimally to satisfy the lifecycle assertions.**
- [ ] **Step 4: Run the full checks; ensure all tests pass.**
- [ ] **Step 5: Commit** `test: headless secondary window lifecycle`.

### Task 3: Opt-in system tray

**Files:**
- Create: `crates/app-ui-rune/src/tray.rs`
- Modify: `crates/app-ui-rune/src/lib.rs` (module, method)

**Interfaces:**
- Consumes: `app_ui_api::UiError`; `rune::{Tray, TrayError, TrayIcon, TrayItem, TraySpec}`.
- Produces: `TrayItemSpec { id: String, label: String }`, `RuneUiAdapter::enable_tray(&self, id: &str, title: &str, items: &[TrayItemSpec]) -> Result<Tray, TrayError>`.

- [ ] **Step 1: Write failing tests** for empty id, duplicate item ids, and an all-empty-labels rejection (map to `UiError::Failed`).
- [ ] **Step 2: Run the test and verify it fails.**
- [ ] **Step 3: Implement `tray.rs`**: construct `TrayIcon::rgba(16, 16, vec![255; 16*16*4])`, `TraySpec::new(...).tooltip(...).menu(items.map(TrayItem::action))`, call `Tray::new`, and propagate `TrayError` unchanged. Validation happens before `Tray::new`.
- [ ] **Step 4: Run the full checks; ensure all tests pass without creating a real tray icon.**
- [ ] **Step 5: Commit** `feat: opt-in system tray setup`.

### Task 4: Platform capability documentation

**Files:**
- Modify: `docs/PLATFORM_CAPABILITIES.md`, `docs/ROADMAP.md`, `docs/decisions/0003-rune-ui-revision.md`.

- [ ] **Step 1: Update the matrix** to mark secondary windows headless-verified, tray wiring present but real click pending, macOS/Linux pending for both; add 2026-12-09 Windows evidence.
- [ ] **Step 2: Tick roadmap items** for secondary windows and tray wiring; add "platform smoke tests" as remaining.
- [ ] **Step 3: Update ADR 0003** verified/not-implemented lists accordingly.
- [ ] **Step 4: Run full checks and commit** `docs: record multi-window and tray platform status`.
