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
- [x] Out-of-process plugin host and versioned IPC (v1 JSON-line protocol, default-deny grants, caller-supplied executable, audit events, real SDK + E2E round-trip)

## Phase 4 — Production readiness
- [x] Windows/macOS/Linux CI with pinned toolchain and headless render smoke test
- [ ] Manual platform smoke tests (checklist in docs/PLATFORM_SMOKE_TESTS.md; real desktop runs pending)
- [ ] Accessibility, IME, DPI and GPU fallback validation (pending real hardware/AT)
- [x] Packaging, signing, update and crash-reporting strategy documented (docs/RELEASE_STRATEGY.md; credentials/services not configured)

## Phase 5 — Rune-kit component gallery
- [x] Component reference with all public exports and minimal examples (`docs/RUNE_KIT_COMPONENTS.md`)
- [x] Staged plan, global-to-local (`docs/RUNE_KIT_GALLERY_PLAN.md`)
- [x] `apps/gallery`: 9 groups, 56 scenes, boot CLI (`--theme`/`--locale`/`--scene`)
- [x] Doc examples compile-tested (`crates/app-ui-rune/tests/kit_examples.rs`, 9 blocks)
- [x] All optional rune-kit features enabled in the gallery (`markdown`/`mermaid`/`math`/`serde`)
- [ ] macOS/Linux gallery runtime smoke (no host available)
