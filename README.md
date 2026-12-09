# Astra Desktop

A cross-platform desktop application foundation for Windows, macOS and Linux, built as a Rust modular monolith. The UI is isolated behind an adapter boundary so the application core does not depend on Rune UI or operating-system APIs.

> **Naming:** Rune UI (`anomalyco/rune`) is a native GPU UI framework. Rune Language (`rune-rs/rune`) is an embeddable scripting language. They are separate projects and must not be conflated.

## Status

This repository is a structured starter foundation, not a finished production application.

| Area | Status |
|---|---|
| Workspace and crate boundaries | Implemented |
| Core application model and event bus | Implemented baseline |
| Configuration, locale and theme models | Implemented baseline |
| UI adapter contract | Implemented baseline |
| Rune UI adapter (main window + menu, Help > Welcome/About) | Implemented (pinned rev `880390d5`); headless tests pass |
| Localised UI strings (en-US, zh-CN, English fallback) + system language detection/switch | Implemented in `app-i18n` / adapter (Help > Language, runtime menu rebuild) |
| Theme switching (system, light, dark) | Implemented in `app-theme` / adapter (Help > Theme, runtime color scheme) |
| Plugin manifest and capability policy | Implemented; process isolation + audit logging |
| Rune Language runtime integration | Planned behind feature boundary |
| Native menus, tray, dialogs, multi-window | Platform adapter work required |
| Windows/macOS/Linux runtime validation | Not yet performed |

## Quick start

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo run -p astra-desktop
```

## Architecture

- `apps/desktop`: composition root and executable.
- `crates/app-core`: domain state, events and application lifecycle.
- `crates/app-config`: validated configuration model.
- `crates/app-i18n`: locale identifiers and localised message catalog (en-US, zh-CN, English fallback).
- `crates/app-theme`: semantic theme tokens and light/dark mode.
- `crates/app-plugin-api`: plugin manifest and capability policy.
- `crates/app-plugin-protocol`: shared v1 IPC wire types and validation.
- `crates/app-plugin-host`: out-of-process plugin lifecycle and audit events.
- `crates/app-plugin-sdk`: plugin-side v1 client loop; `astra-ping-plugin` is a runnable example binary.
- `crates/app-ui-api`: UI-neutral adapter contracts.
- `crates/app-ui-rune`: concrete Rune UI backend (the only crate depending on Rune UI).

Run `cargo run -p astra-desktop -- --ui` to open the window; without `--ui` the
composition root only initializes the core and reports that the adapter is ready.

See `docs/`, `AGENTS.md`, and `docs/decisions/0003-rune-ui-revision.md` before
changing architecture or bumping the pinned Rune revision. Known accepted gaps
are logged in `docs/ISSUES.md`.
