# Development

## Prerequisites
- Rust 1.99.1 (pinned in `rust-toolchain.toml`, required by the pinned Rune UI revision) with rustfmt and clippy.
- Platform build tools appropriate to Windows, macOS or Linux.
- For future Rune UI integration, install the platform graphics/windowing development dependencies documented by the pinned Rune revision.

## Commands
```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p astra-desktop
```

## Branch and review workflow
Use short-lived feature branches. Require review for changes to public APIs, plugin permissions, configuration formats, CI, and platform integrations. Keep commits focused and update docs with behavior changes.
