# Agent Operating Rules

## Before changing code
1. Read `README.md`, `docs/ARCHITECTURE.md`, and the relevant module document.
2. Identify the owning crate. Do not place domain logic in the UI adapter.
3. Check whether the task changes a public API, serialized format, permission boundary, or platform behavior.

## Mandatory engineering rules
- Keep the core UI-framework-agnostic and OS-agnostic.
- Prefer small, cohesive modules; avoid god objects and cross-crate reach-through.
- Public APIs require rustdoc and tests.
- Use typed errors; do not silently discard errors.
- No `unwrap()` or `expect()` in production paths unless the invariant is documented and justified.
- Do not use `unsafe` without a written safety argument and isolated module.
- Never claim platform support based only on successful compilation.
- Never invent Rune UI APIs. Verify the pinned upstream revision and its examples first.
- Treat plugin manifests and script inputs as untrusted.
- Request capabilities explicitly; default deny.
- Do not execute arbitrary plugin code in the main process.

## Required validation
Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
For UI changes, add headless render/tree tests where supported and manual smoke-test notes per OS.

## Completion report
State: files changed, design decisions, tests run and results, known limitations, and follow-up work. Distinguish implemented, integrated, and planned behavior.
