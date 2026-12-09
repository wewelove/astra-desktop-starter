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

Implementation map:
- `app-script-runtime` (feature-gated) embeds Rune Language with an instruction budget.
- `app-module-registry` holds capability-gated built-in function descriptors.
- `app-plugin-protocol` holds the v1 JSON-line wire types and validation as a dependency-free core shared by host and SDK.
- `app-plugin-host` owns the out-of-process lifecycle and audit events. The pure protocol core validates every untrusted line (version, plugin id, nonce, 64 KiB cap) before use; grants are default deny and the executable path is caller-supplied. `AuditSink` records grant plans, launches, failures, invalid responses and shutdowns.
- `app-plugin-sdk` implements the plugin-side v1 client loop; `astra-ping-plugin` is a runnable example binary, spawned by an integration test that proves a real stdio round-trip.

Never treat a script sandbox as equivalent to process isolation. Native dynamic libraries are trusted code and should not be loaded from arbitrary plugin directories. Resource quotas and cancellation tokens are not yet implemented.

## Desktop shell composition

The eventual shell should compose: application menu, toolbar, navigation sidebar, split workspace, status bar, secondary windows, dialogs and system tray. Each surface should be independently testable and responsive to locale/theme changes.
