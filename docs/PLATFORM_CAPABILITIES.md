# Platform Capability Matrix

Statuses below reflect implementation in this repository plus **headless
verification against the pinned Rune revision**. "Verified" means a headless
tree/input test ran; "Windows smoke-tested" additionally means the surface was
built and observed in a Windows session. Successful compilation on macOS or
Linux is **not** evidence of runtime support there.

| Capability | Windows | macOS | Linux |
|---|---|---|---|
| Main window and GPU rendering | Implemented; core window build verified | Pending runtime verification | Pending runtime verification (X11 + Wayland) |
| Native menu integration | Implemented via `rune::MenuItem` incl. built-in Help > Welcome/About; activation not clicked interactively | Pending runtime verification | Pending runtime verification |
| Core shell (toolbar/sidebar/split workspace/status bar) | Implemented; headless tree + input tests pass | Pending runtime verification | Pending runtime verification |
| Native modal message dialogs | `MessageDialog` wired; upstream maps Win32 TaskDialog/MessageBox; live click pending | Pending runtime verification | Pending runtime verification (requires zenity/kdialog) |
| System tray | Wired via `Tray::new` with a pure-code icon; opt-in; invalid specs validated in tests; real icon click pending | Wiring compiles; runtime verification pending | Wiring compiles; runtime pending (desktop-environment variance) |
| File dialogs | Not implemented | Not implemented | Not implemented |
| IME/input methods | Verify | Verify | Verify |
| Accessibility | Headless tree roles verified (Toolbar/Navigation/Main/Status) | Verify VoiceOver | Verify AT-SPI |
| Multi-window lifecycle | Shared secondary window registered; headless open/close/reopen lifecycle test passes | Wiring compiles; runtime verification pending | Wiring compiles; runtime verification pending |
| HiDPI/mixed scaling | Verify | Verify | Verify |

Track tested OS versions, display servers, GPU/driver, and test date in release evidence.

## Verification evidence (2026-12-08, Windows)

- `cargo test --workspace`: all tests pass.
- Headless shell test asserts the presence of `toolbar`, `sidebar`, `workspace`,
  `workspace-navigator`, `workspace-content`, `status-bar` plus their
  accessibility roles.
- Headless input test proves selecting a sidebar item changes the workspace.
- Native message dialogs are deliberately **not** invoked from tests because
  they block the test process; upstream unit tests cover button/result mapping
  and headless suppression.

## Verification evidence (2026-12-09, Windows)

- Secondary windows: headless runtime lists the registered key, renders the
  `"secondary-window"` view, and closing it leaves the main shell alive.
- System tray: invalid ids, empty item lists, empty labels and duplicate item
  ids are rejected before `Tray::new`; no real tray icon is created in tests.
  A real tray icon is only created by the explicit `enable_tray` call in a
  running app and still needs a manual click smoke test.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --
  -D warnings` and `cargo test --workspace` all pass.
- Headless render smoke (`cargo run -p astra-desktop -- --tree <file>`) completed
  on Windows with GPU `Intel UHD Graphics 630` (wgpu/Dx12) on 2026-12-09.
- Built-in Help menu: Help > Welcome switching and About technical text are unit
  tested; the rendered welcome node (`workspace-welcome`) is present in the
  headless tree. Real native menu activation and the About modal still need a
  manual click per OS.
- i18n: all shell strings (welcome, Help labels, About dialog, sidebar
  section names, status bar, toolbar/sidebar/navigator/content labels) are
  sourced from `app-i18n` (`en-US`, `zh-CN`, English fallback). Section keys
  stay stable for hit testing; only display labels localise.
- System language auto-detection: when no locale is configured, the adapter
  calls Rune UI's `system_languages()` and picks the first catalog-supported
  language (`best_supported_locale`), falling back to English. On this Windows
  host the detected locale was `zh-CN`, and the headless tree rendered Chinese
  section names, welcome text and status bar. Note: the headless renderer logs
  `ICU4X data error: No segmentation model for complex script` because the
  pinned Rune revision ships no CJK segmentation model; it is a warning, not a
  failure — text still renders.
- The workspace welcome/status text re-localises at runtime via
  `ShellState::set_locale`; native menu labels are generated at build time from
  the adapter locale and change on restart (or via `AppHandle::set_menu` once
  wired).
- CI now runs format, clippy, tests and the headless `--tree` smoke on Windows,
  macOS and Linux with the pinned Rust 1.99.1 toolchain. This proves those
  builds and the render path; it does not replace the manual checks listed in
  `docs/PLATFORM_SMOKE_TESTS.md`.
