# SDD ledger — plan: docs/superpowers/plans/2026-12-09-rune-language-runtime.md

Pre-flight: Task 2 consumes Task 1's `ScriptError`, `ScriptRuntime::new`, and `run` signatures; no conflict — Task 2 implements the feature-on bodies of the same API Task 1 declares. Task 3 is documentation only.

Ruling: Work on main branch — user confirmed the recommended plan and has repeatedly committed/pushed directly to main. Cost if wrong: no isolation, but each task is committed and verifiable.

Ruling: `rune-lang` alias for the Rune Language crate to keep it visually distinct from the Rune UI dependency already in the workspace. Cost if wrong: none — pure naming.

Task 1: complete (commits a6c9536..f88981b, tests: `cargo test -p app-script-runtime` → 1 passed RED→GREEN; full suite + fmt + clippy green).
