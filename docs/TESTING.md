# Testing Strategy

- Unit tests: validation, locale parsing, theme selection, capability filtering.
- Contract tests: adapter behavior and plugin protocol compatibility.
- Integration tests: configuration persistence, plugin lifecycle, IPC.
- UI tests: headless snapshots/tree inspection where supported by the pinned UI framework.
- Platform smoke tests: window lifecycle, menu, tray, dialogs, IME, accessibility, DPI/scaling, GPU fallback.

A successful `cargo check` is not proof of runtime support on all three desktop OSes.
