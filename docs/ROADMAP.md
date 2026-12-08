# Roadmap

## Phase 1 — Foundation
- [x] Workspace and crate boundaries
- [x] UI-neutral adapter contract
- [x] Configuration, locale and theme primitives
- [x] Plugin manifest/capability baseline

## Phase 2 — UI integration
- [x] Pin Rune UI revision and patch table (ADR 0003)
- [x] Implement concrete adapter and headless tests (minimal: main window + menu)
- [ ] Main shell: menu, toolbar, sidebar, split workspace, status bar
- [ ] Dialogs, secondary windows, system tray

## Phase 3 — Extensibility
- [ ] Rune Language runtime crate
- [ ] Built-in module registry
- [ ] Out-of-process plugin host and versioned IPC

## Phase 4 — Production readiness
- [ ] Windows/macOS/Linux CI and manual smoke tests
- [ ] Accessibility, IME, DPI and GPU fallback validation
- [ ] Packaging, signing, update and crash-reporting strategy
