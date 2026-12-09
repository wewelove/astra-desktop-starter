# Roadmap

## Phase 1 — Foundation
- [x] Workspace and crate boundaries
- [x] UI-neutral adapter contract
- [x] Configuration, locale and theme primitives
- [x] Plugin manifest/capability baseline

## Phase 2 — UI integration
- [x] Pin Rune UI revision and patch table (ADR 0003)
- [x] Implement concrete adapter and headless tests (minimal: main window + menu)
- [x] Main shell: menu, toolbar, sidebar, split workspace, status bar (headless tree/input tests)
- [x] Native modal message dialogs (wired; live click pending; see PLATFORM_CAPABILITIES.md)
- [x] Secondary windows (shared state; headless open/close lifecycle tests pass)
- [x] System tray wiring (opt-in; pure-code icon; invalid specs rejected in tests; live click pending)
- [ ] Platform smoke tests on macOS/Linux for implemented surfaces

## Phase 3 — Extensibility
- [x] Rune Language runtime crate (feature-gated; narrow `add` host API; instruction budget; tests)
- [x] Built-in module registry (capability-gated descriptors; default deny; runtime installs only granted functions)
- [x] Out-of-process plugin host and versioned IPC (v1 JSON-line protocol, default-deny grants, caller-supplied executable)

## Phase 4 — Production readiness
- [ ] Windows/macOS/Linux CI and manual smoke tests
- [ ] Accessibility, IME, DPI and GPU fallback validation
- [ ] Packaging, signing, update and crash-reporting strategy
