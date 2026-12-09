# ADR 0003: Pinned Rune UI Revision

Status: Accepted

Date: 2026-12-08

## Decision

Rune UI (`anomalyco/rune`) is pinned to immutable commit
`880390d51a5cf8ce905f0339d2d89e6e2c607153` (2026-12-08). Every Rune dependency
and `[patch.crates-io]` entry uses the same git URL and revision, as required by
`docs/RUNE_UI_INTEGRATION.md` and the upstream `crates/rune/README.md`.

The upstream root `Cargo.toml` at this revision has nine patches:
`wgpu-hal`, `naga`, `winit`, `sctk-adwaita`, `parley_engine`,
`accesskit_windows`, `accesskit_atspi_common`, `accesskit_unix`, and
`accesskit_macos`. All nine are copied verbatim (as git+rev entries) into the
workspace root `Cargo.toml`. Cargo does not inherit patches from a dependency's
manifest, and every entry must share the same `(git URL, rev)` pair.

Only `crates/app-ui-rune` depends on Rune UI, preserving ADR 0002's boundary.

## Verified surfaces

Implemented and covered by headless tests against the pinned revision:
- Main/auxiliary window spec translation into `AppSpec`.
- Application menu translation into `rune::MenuItem` with unique item ids.
- Headless frame construction via `App::headless_runtime` (no display server).
- Core shell: toolbar, navigation sidebar, split workspace (navigator + content
  panes) and status bar, built from Rune elements with stable keys and
  accessibility roles. A headless input test confirms sidebar selection changes
  the workspace content.
- Native modal message dialogs (`rune::MessageDialog`) are wired as
  `RuneUiAdapter::show_message`. Tests do not invoke `show()` because it blocks
  on a real desktop; upstream unit tests cover button/result mapping.
- Shared secondary windows: registered via `App::shared_window`; a headless
  test proves the key is listed, the view renders, and closing the secondary
  window leaves the main shell alive.
- System tray: `RuneUiAdapter::enable_tray` builds `TraySpec` from a pure-code
  `TrayIcon::rgba` and calls `Tray::new` only when explicitly requested;
  validation of invalid specs is tested before any OS resource is created.

Explicitly not implemented yet: file dialogs, native menu activation on real
windows, IME, accessibility on real assistive technology, DPI and GPU fallback.
Real system-tray icon clicks and cross-platform window lifecycle are still
pending manual smoke tests; see `docs/PLATFORM_CAPABILITIES.md`. These are listed in
`docs/PLATFORM_CAPABILITIES.md` as pending and must not be claimed as supported
before a platform smoke test.

## Validation

`cargo test --workspace`, `cargo fmt --all -- --check`, and
`cargo clippy --workspace --all-targets -- -D warnings` pass on Windows with the
pinned revision. Successful compilation is not evidence of runtime support on
macOS or Linux.
