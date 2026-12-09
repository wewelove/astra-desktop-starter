# Design: Secondary Windows and System Tray (Rune UI backend)

Date: 2026-12-09
Status: Approved (option 1, confirmed by user)

## Intent

Finish the remaining Phase 2 surfaces in the roadmap: multi-window lifecycle
and system tray. Continue to respect ADR 0002 (framework types stay in
`app-ui-rune`) and ADR 0003 (verify every API against the pinned Rune revision
`880390d51a5cf8ce905f0339d2d89e6e2c607153`).

## Goals / Non-goals

- Goals: register a shared secondary window on the Rune app; verify its
  headless lifecycle (open/close/reopen); provide an opt-in tray setup path
  with a pure-code icon; document per-platform evidence.
- Non-goals: extending the `UiAdapter` trait; real tray clicks on macOS/Linux;
  file dialogs; claiming runtime support from compilation alone.
- Anti-goals: creating a real system-tray icon inside `cargo test` (it would
  mutate the developer's desktop); inventing Rune APIs not present at the pin.

## Approaches (considered)

1. **Backend-specific methods + headless tests (chosen)**. Keep the UI-neutral
   contract unchanged; add `RuneUiAdapter` methods returning Rune-specific
   types. Tests exercise headless shared-window lifecycle and tray-spec
   validation/`Unsupported` paths. Trade-off: real tray click needs a manual
   smoke test.
2. Extend `UiAdapter` with window/tray methods. Rejected: changes a public API,
   forces core crates to understand window kinds, and makes platform-specific
   behavior part of the neutral contract.
3. Throwaway spike. Rejected: the roadmap asks for landed functionality.

## Design

- `crates/app-ui-rune/src/windows.rs`: `secondary_view(state, cx) -> El` with a
  stable `"secondary-window"` key; uses the same theme tokens as `shell.rs`.
- `RuneUiAdapter::build_app()` registers a secondary window with
  `App::shared_window(SharedWindowSpec::new(key, title, size, view))`. The
  adapter stores the spec (`key`, `title`, `size`) so headless tests can assert
  it. `SharedWindowSpec` fields are crate-private; use its constructor.
- `RuneUiAdapter::enable_tray(&self, id: &str, items: &[TrayItemSpec])`:
  builds `TraySpec::new(id, title, TrayIcon::rgba(...))` with `TrayItem::action`
  entries and calls `Tray::new`. Returns `Result<Tray, TrayError>` so callers
  handle `Unsupported` explicitly. The tray is never created implicitly.
- `TrayItemSpec` is a small plain struct (`id`, `label`) defined in
  `app-ui-rune` so no Rune type leaks to callers.
- Tests (TDD): shared window registration/lifecycle in a headless runtime;
  tray spec validation and `Unsupported` handling without creating OS UI.

## Verification

Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --
-D warnings`, `cargo test --workspace`. Update
`docs/PLATFORM_CAPABILITIES.md` and ADR 0003 with evidence; mark macOS/Linux as
pending runtime verification.
