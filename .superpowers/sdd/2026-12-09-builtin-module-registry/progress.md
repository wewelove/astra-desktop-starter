# SDD ledger — plan: docs/superpowers/plans/2026-12-09-builtin-module-registry.md

Pre-flight: Task 2 consumes Task 1's `BuiltinRegistry`, `BuiltinFunction`, and `RegistryError`; names match across both tasks. Task 3 is documentation only.

Ruling: Work on main branch — user asked to continue Phase 3.2 and has repeatedly committed/pushed directly to main. Cost if wrong: no isolation, but each task is committed and verifiable.

Ruling: Registry bodies are deterministic stubs returning integers, not real IO — the security model forbids raw handles and the task is about capability-gated visibility, not implementing IO. Cost if wrong: no real side effects, which is intentional for default-deny baseline.
