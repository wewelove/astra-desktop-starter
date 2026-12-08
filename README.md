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
| UI adapter contract | Implemented baseline; concrete Rune UI adapter pending |
| Plugin manifest and capability policy | Implemented baseline; process isolation pending |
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
- `crates/app-i18n`: locale identifiers and message lookup boundary.
- `crates/app-theme`: semantic theme tokens and light/dark mode.
- `crates/app-plugin-api`: plugin manifest and capability policy.
- `crates/app-ui-api`: UI-neutral adapter contracts.

See `docs/` and `AGENTS.md` before changing architecture.
