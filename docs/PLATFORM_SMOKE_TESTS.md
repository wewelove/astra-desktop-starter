# Platform Smoke Test Checklist

This document is a **manual verification checklist**, not a record of passed
tests. Only entries explicitly marked "Verified" have actually been observed.
Automated headless checks run in CI (`cargo run -p astra-desktop -- --tree`)
and unit tests cover the view tree, but they do **not** prove native menu
activation, tray clicks, IME, accessibility or GPU fallback on a real desktop.

## Evidence template

Record each manual run with: OS version, display server (Linux), GPU/driver,
Rune revision (`880390d5…`), date, result (pass/fail), and notes.

## Windows

| # | Step | Expected result | Status |
|---|---|---|---|
| W1 | `cargo run -p astra-desktop -- --ui` | Main window opens with toolbar, sidebar, split workspace, status bar | Manual run pending |
| W2 | Click sidebar items | Workspace content changes; selected item highlighted | Headless test passed; real window pending |
| W3 | Open native menu items | Each item fires without crashing | Manual run pending |
| W3a | Open Help > Welcome | Workspace switches to Welcome and shows the welcome message | Logic + headless render tested; native click pending |
| W3b | Open Help > About | Native About dialog shows version, Rust and Rune revision | Text unit tested; native click pending |
| W3c | Help > Language > 中文 then English | Menu labels and workspace text switch live | Headless action tested; native menu label refresh pending |
| W3d | Change Windows display language, then Help > Refresh language from system | Text follows the new OS language | Language switching tested headless; live OS change pending |
| W3e | Help > Theme > Light / Dark / System | Palette and native title bar switch; System follows OS appearance | State switching tested headless; live native chrome pending |
| W4 | Trigger a modal message dialog | Native TaskDialog/MessageBox appears and returns a button index | Manual run pending |
| W5 | Launch with tray enabled | Tray icon appears; click and menu items deliver events | Manual run pending |
| W6 | Open/close secondary window | Secondary window opens; closing it leaves main window alive | Headless test passed; real window pending |
| W7 | Type using IME (e.g. Microsoft Pinyin) | Characters compose correctly in text fields | Pending |
| W8 | Move window between monitors with different scaling | Layout stays crisp; no clipping | Pending |
| W9 | Force software rendering (`WGPU_ADAPTER_NAME` / WARP) | App still renders via CPU fallback | Pending |
| W10 | Inspect with Narrator / UIA | Toolbar, navigation, main, status roles announced | Headless tree roles verified; real AT pending |

Headless verification already performed (2026-12-08/09): see
`docs/PLATFORM_CAPABILITIES.md`. `cargo run -p astra-desktop -- --tree <file>`
was observed to complete successfully on Windows with GPU `Intel UHD Graphics 630`
(wgpu/Dx12) on 2026-12-09.

## macOS

| # | Step | Expected result | Status |
|---|---|---|---|
| M1 | `cargo run -p astra-desktop -- --ui` | Main window with all shell surfaces | Pending (no macOS host) |
| M2 | Native app menu activation | Items fire; About behaviour correct | Pending |
| M3 | Modal `NSAlert` dialog | Appears and returns the clicked button | Pending |
| M4 | Tray (`NSStatusItem`) | Icon appears and menu works | Pending |
| M5 | Secondary windows | Open/close/reopen keeps shared state | Pending |
| M6 | IME (Kana/Pinyin) | Composition works | Pending |
| M7 | Retina / mixed DPI | Crisp rendering, correct hit testing | Pending |
| M8 | VoiceOver | Roles and labels announced | Pending |
| M9 | Metal backend and CPU fallback | Renders on supported GPUs and without one | Pending |

## Linux (X11 and Wayland)

| # | Step | Expected result | Status |
|---|---|---|---|
| L1 | `cargo run -p astra-desktop -- --ui` on X11 | Main window with all shell surfaces | Pending (no Linux host) |
| L2 | Same on Wayland (with and without decoration protocol) | Window renders; client-side frame correct | Pending |
| L3 | Native menu / popup menu | Items fire | Pending |
| L4 | Modal dialog via `zenity`/`kdialog` | Dialog appears; unsupported when headless | Pending |
| L5 | Tray via StatusNotifierItem | Icon appears; DE variance documented | Pending |
| L6 | Secondary windows | Open/close/reopen across both display servers | Pending |
| L7 | IME (IBus/Fcitx) | Composition works on both display servers | Pending |
| L8 | Mixed scaling | Correct layout and hit testing | Pending |
| L9 | AT-SPI / Orca | Roles and labels announced | Pending |
| L10 | Vulkan, GLES and CPU fallback | Renders with each backend present | Pending |

System packages required for a windowed Linux run (from upstream Rune docs):
`libxkbcommon0`, `libwayland-client0`; X11/Xvfb additionally
`libxkbcommon-x11-0` and `mesa-vulkan-drivers`. On `musl`, windowed binaries
need `RUSTFLAGS="-C target-feature=-crt-static"`.

## Automated CI coverage

The three-platform CI job runs, on each OS: `cargo fmt --all -- --check`,
`cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
and a headless `--tree` render smoke test. This proves the code builds and the
real render path can produce a tree on each platform; it does **not** replace
the manual checks above.
