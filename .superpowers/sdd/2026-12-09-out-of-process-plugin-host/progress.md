# SDD ledger — plan: docs/superpowers/plans/2026-12-09-out-of-process-plugin-host.md

Pre-flight: Task 2 consumes Task 1's protocol types and `ProtocolError`; names match. Task 3 is documentation only.

Ruling: Work on main branch — user asked to continue Phase 3.3 and has repeatedly committed/pushed directly to main. Cost if wrong: no isolation, but each task is committed and verifiable.

Ruling: Tests never spawn a real plugin binary; launch errors are verified with a nonexistent path and grant decisions via a pure `plan_grants()` helper. — Security model forbids executing arbitrary plugin code in tests. — Cost if wrong: actual stdio round-trip with a real plugin is unverified and needs an integration smoke test with a shipped SDK binary.

Task 1: complete (commits 08ca403..cfaa037, tests: `cargo test -p app-plugin-host` → 5 passed RED→GREEN; full suite + fmt + clippy green).

Task 2: complete (commits cfaa037..2f16bf0, tests: `cargo test -p app-plugin-host` → 9 passed RED→GREEN; full suite + fmt + clippy green). `PluginProcess` kills/reaps on Drop; no test spawns an arbitrary executable.

Task 3: complete (commits 2f16bf0..94af736, tests: full suite + fmt + clippy green). Docs: ROADMAP.md, SECURITY.md, ARCHITECTURE.md.

Final review: self-review (no fresh reviewer dispatched). No findings — tests cover all five Review Focus inputs (wrong version, oversized line, empty id, unapproved capability, wrong nonce/plugin id) plus default-deny grants and typed IO error; full checks pass.
