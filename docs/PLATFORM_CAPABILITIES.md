# Platform Capability Matrix

Statuses below reflect implementation in this repository plus **headless
verification against the pinned Rune revision**. "Verified" means a headless
tree/input test ran; "Windows smoke-tested" additionally means the surface was
built and observed in a Windows session. Successful compilation on macOS or
Linux is **not** evidence of runtime support there.

| Capability | Windows | macOS | Linux |
|---|---|---|---|
| Main window and GPU rendering | Implemented; core window build verified | Pending runtime verification | Pending runtime verification (X11 + Wayland) |
| Native menu integration | Implemented via `rune::MenuItem`; activation not clicked interactively | Pending runtime verification | Pending runtime verification |
| Core shell (toolbar/sidebar/split workspace/status bar) | Implemented; headless tree + input tests pass | Pending runtime verification | Pending runtime verification |
| Native modal message dialogs | `MessageDialog` wired; upstream maps Win32 TaskDialog/MessageBox; live click pending | Pending runtime verification | Pending runtime verification (requires zenity/kdialog) |
| System tray | Not implemented | Not implemented | Not implemented; desktop-environment variance |
| File dialogs | Not implemented | Not implemented | Not implemented |
| IME/input methods | Verify | Verify | Verify |
| Accessibility | Headless tree roles verified (Toolbar/Navigation/Main/Status) | Verify VoiceOver | Verify AT-SPI |
| Multi-window lifecycle | Verify | Verify | Verify |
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
