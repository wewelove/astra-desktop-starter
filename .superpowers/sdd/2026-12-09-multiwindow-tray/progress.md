# SDD ledger — plan: docs/superpowers/plans/2026-12-09-multiwindow-tray.md

Pre-flight: no shared interfaces — Task 2 consumes Task 1's `SecondaryWindowSpec` and `register_secondary_window`, but that interface is defined in Task 1's Interfaces block; no conflict. Task 3 and 4 are independent.

Ruling: Work on main branch — user has repeatedly committed/pushed directly to main in this session, constituting explicit consent; no fresh worktree created. Cost if wrong: no isolation, but changes are committed per task and verifiable.
