# Architecture

## Chosen shape

Use a **modular monolith**: one desktop process and one workspace, split into crates by responsibility. This avoids premature distributed-system complexity while preserving boundaries.

Dependency direction:

```text
desktop composition root
 ├── app-core
 ├── app-config
 ├── app-i18n
 ├── app-theme
 ├── app-plugin-api
 └── app-ui-api ← concrete Rune UI adapter (future)
```

`app-core` owns application behavior and domain events. It must not import UI framework types, OS handles, filesystem dialogs, or platform-specific crates.

## UI adapter boundary

The adapter translates UI-neutral models and commands to Rune UI. Do not leak Rune's `View`, `Element`, renderer, event, or window types into core crates. Keep the concrete adapter in a separate crate once upstream APIs have been verified against a pinned revision.

## Plugin execution modes

1. Built-in Rust modules: trusted, compiled with the application.
2. Rune Language scripts: embedded runtime, restricted host API and explicit capability grants.
3. Out-of-process plugins: IPC boundary, independent crash/resource isolation and protocol versioning.

Never treat a script sandbox as equivalent to process isolation. Native dynamic libraries are trusted code and should not be loaded from arbitrary plugin directories.

## Desktop shell composition

The eventual shell should compose: application menu, toolbar, navigation sidebar, split workspace, status bar, secondary windows, dialogs and system tray. Each surface should be independently testable and responsive to locale/theme changes.
