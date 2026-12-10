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
  failure — text still renders. Tracked as `ISSUE-0001` in `docs/ISSUES.md`.
- Runtime language switching: the built-in Help > Language menu offers
  `English` and `中文`. Picking one locks the locale (`ShellState::apply_user_locale`);
  the menu is redrawn in-window on the next frame, so menu labels and
  workspace text both change without a restart. A headless test drives the action
  through a running headless app (`Runtime::update`) and asserts it does not
  panic or deadlock.
- System language changes are detected automatically: while the locale is not
  locked, `shell::view` derives the display locale from `Cx::system_languages()`
  every render, and Rune re-runs the view when the OS language list changes, so
  text follows a live Windows `WM_SETTINGCHANGE "Intl"` without a restart. The
  Help > "Refresh language from system" item clears the lock and re-applies the
  OS list on demand. A headless test changes `Runtime::set_languages` and asserts
  the welcome node re-renders.
- Menus are drawn in-window with rune-kit `Menubar`/`Menu` (`app-menubar`,
  triggers `application-button`/`help-button`), not native `App::menu_item`
  menus, so light/dark and localisation follow the shell on every platform and
  the Win32 native-menu theme lag described below no longer applies. The
  Application slot renders dynamic `MenuModel` items; the Help slot holds
  Welcome / About / Language / Theme.
- Limitation: the in-window menubar replaces the OS menu bar, so macOS no longer
  shows a global system menu bar and there are no OS-level menu shortcuts.
- Theme switching: the in-window Help > Theme menu offers `System`, `Light` and
  `Dark` (with a checkmark on the active mode). `shell::view` resolves the
  palette with `tok::theme(dark)`, where `dark = ThemeMode::is_dark(cx.system_dark())`,
  so `System` follows the OS and explicit modes force light/dark; the rune-kit
  `Kit::neutral(dark)` tints the menubar to match. Each Theme action also pushes
  the scheme through its own `Tx::set_color_scheme` so the native title bar
  updates in the same turn. The initial mode comes from `AppConfig.theme`
  (`system`/`light`/`dark`) and is applied with `App::color_scheme`. Headless
  tests cover theme config, live switching, the palette repaint, and palette
  resolution; live OS appearance changes re-run the view for `System`.
- CI now runs format, clippy, tests and the headless `--tree` smoke on Windows,
  macOS and Linux with the pinned Rust 1.99.1 toolchain. This proves those
  builds and the render path; it does not replace the manual checks listed in
  `docs/PLATFORM_SMOKE_TESTS.md`.
- A separate `astra-gallery` binary demonstrates every rune-kit component in
  nine groups (tokens → basics → controls → containers → overlays → feedback →
  shell → content → headless). It enables all optional rune-kit features and
  uses `Kit::neutral` instead of the product app's `rune::tok` palette. Its
  headless `--tree` smoke verifies all nine navigable groups and every scene;
  the Windows real-window screenshot was not captured in this session because
  the harness' screen-capture helper failed (`CopyFromScreen`), so the gallery
  remains unverified on a real Windows desktop and on macOS/Linux.
