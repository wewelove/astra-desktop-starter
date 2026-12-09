# SDD ledger — plan: docs/superpowers/plans/2026-12-09-builtin-module-registry.md

Pre-flight: Task 2 consumes Task 1's `BuiltinRegistry`, `BuiltinFunction`, and `RegistryError`; names match across both tasks. Task 3 is documentation only.

Ruling: Work on main branch — user asked to continue Phase 3.2 and has repeatedly committed/pushed directly to main. Cost if wrong: no isolation, but each task is committed and verifiable.

Ruling: Registry bodies are deterministic stubs returning integers, not real IO — the security model forbids raw handles and the task is about capability-gated visibility, not implementing IO. Cost if wrong: no real side effects, which is intentional for default-deny baseline.

Task 1: Ruling: `BuiltinFunction` is `Clone` not `Copy` because `Capability` is not `Copy`; `is_available_to` borrows the capability and iterators clone after filter/find (clippy `iter_overeager_cloned`). — Cost if wrong: none.

Task 1: complete (commits 2e660fb..18a6723, tests: `cargo test -p app-module-registry` → 4 passed RED→GREEN; full suite + fmt + clippy green).

Task 2: Ruling: all built-in Rune stubs share `(i64, i64) -> i64` so one registration loop works; tests updated from unary to binary calls. — Simplifies the default-deny materializer; no real IO by design. — Cost if wrong: none.

Task 2: complete (commits 18a6723..cf2f3b5, tests: feature-on `cargo test -p app-script-runtime --features script-runtime` → 7 passed RED→GREEN; full suite + fmt + clippy green).

Task 3: complete (commits cf2f3b5..d6995ac, tests: full suite + feature-on suite + fmt + clippy green). Docs: RUNE_LANGUAGE_INTEGRATION.md, ROADMAP.md, SECURITY.md.

Final review: self-review (no fresh reviewer dispatched). No findings — tests cover all five Review Focus inputs (empty grants, duplicate registration, granted subset, denied function compile failure, safe stubs) and full checks pass in both feature modes.
