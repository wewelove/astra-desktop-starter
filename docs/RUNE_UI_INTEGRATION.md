# Rune UI Integration Plan

Rune UI is the `anomalyco/rune` native GPU UI framework. It is not Rune Language.

## Pinning policy

Rune UI is pre-release. Pin an immutable commit revision; never depend on a moving branch. At the workspace root, add the Rune dependency and the **complete** `[patch.crates-io]` table copied from that exact revision. Cargo does not inherit patch tables from dependency manifests. All Rune-related patch entries must use the same Git URL and revision.

Do not copy an old patch list blindly. Check the upstream root `Cargo.toml` at the chosen commit, then add the exact entries. Record the SHA, date, and tested platforms in `docs/decisions/`.

## Adapter implementation sequence
1. Inspect upstream `examples/hello`, examples index, and `crates/rune/README.md`.
2. Pin the revision and verify the upstream patch table.
3. Add `crates/app-ui-rune` as the only crate depending on Rune UI.
4. Implement `UiAdapter` and menu/window adapters.
5. Build shell primitives incrementally: main window, menu, toolbar, sidebar, split workspace, status bar.
6. Add dialogs, secondary windows and tray only after checking support in the pinned revision.
7. Add headless render snapshots and platform smoke tests.

Do not claim a surface is implemented until it exists and is tested.
