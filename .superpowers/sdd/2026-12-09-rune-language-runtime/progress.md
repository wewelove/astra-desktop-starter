# SDD ledger — plan: docs/superpowers/plans/2026-12-09-rune-language-runtime.md

Pre-flight: Task 2 consumes Task 1's `ScriptError`, `ScriptRuntime::new`, and `run` signatures; no conflict — Task 2 implements the feature-on bodies of the same API Task 1 declares. Task 3 is documentation only.

Ruling: Work on main branch — user confirmed the recommended plan and has repeatedly committed/pushed directly to main. Cost if wrong: no isolation, but each task is committed and verifiable.

Ruling: `rune-lang` alias for the Rune Language crate to keep it visually distinct from the Rune UI dependency already in the workspace. Cost if wrong: none — pure naming.

Task 1: complete (commits a6c9536..f88981b, tests: `cargo test -p app-script-runtime` → 1 passed RED→GREEN; full suite + fmt + clippy green).

Task 2: Ruling: Rune Language 0.14.2 has no `build_vm()`; use `prepare(...).build()` then `Vm::new(Arc::new(context.runtime()?), Arc::new(unit))`, and `rune::runtime::budget::with(budget, || vm.call(...)).call()`. — Verified from the downloaded 0.14.2 source; no invented API. — Cost if wrong: none.

Task 2: Ruling: the "feature off" test is gated `#[cfg(not(feature = "script-runtime"))]` — it must not assert `Disabled` while the feature is on. — Cost if wrong: none.

Task 2: complete (commits f88981b..e521436, tests: feature-on `cargo test -p app-script-runtime --features script-runtime` → 5 passed RED→GREEN; feature-off 1 passed; full suite + fmt + clippy green).

Task 3: complete (commits e521436..986214f, tests: full suite + feature-on suite + fmt + clippy green). Docs: RUNE_LANGUAGE_INTEGRATION.md, ROADMAP.md, SECURITY.md.

Final review: self-review (no fresh reviewer dispatched). No findings — tests cover all five Review Focus inputs (feature off, compile error, infinite-loop budget, unknown host function, zero budget) and full checks pass in both feature modes.
