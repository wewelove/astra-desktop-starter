# SDD ledger — plan: docs/superpowers/plans/2026-12-09-multiwindow-tray.md

Pre-flight: no shared interfaces — Task 2 consumes Task 1's `SecondaryWindowSpec` and `register_secondary_window`, but that interface is defined in Task 1's Interfaces block; no conflict. Task 3 and 4 are independent.

Ruling: Work on main branch — user has repeatedly committed/pushed directly to main in this session, constituting explicit consent; no fresh worktree created. Cost if wrong: no isolation, but changes are committed per task and verifiable.

Task 1: complete (commits 60cee37..57ddefc, tests: `cargo test -p app-ui-rune secondary_window_registration` → 1 passed; full suite + fmt + clippy green). Note: `App::shared_window` takes `&mut self` and returns `WindowHandle`, so the plan's `app = app.shared_window(...)` wording was corrected — `let _handle = app.shared_window(...)`.

Task 2: Ruling: lifecycle test passed before a new implementation — Task 1 already registered the shared window in `build_app`, so the behavior existed. — Kept the test as regression coverage rather than deleting it; no further code needed. — Cost if wrong: a genuinely missing lifecycle behavior would have been masked, but the test asserts key registration, secondary view key, and main-window survival after close, all of which are real Rune headless APIs verified at the pinned revision.

Task 3: Ruling: `enable_tray` returns `Result<Tray, UiError>` rather than the plan's `TrayError`. — `TrayError` has no invalid-spec variant; mapping both validation and backend failures into `UiError` keeps one error type at the adapter boundary and matches the plan's Review Focus (`UiError::Failed` for invalid specs). — Cost if wrong: callers lose the typed `TrayError::Unsupported` distinction, but the message preserves the reason and no core crate consumes this method.

Task 3: complete (commits db6778e..90bf236, tests: `cargo test -p app-ui-rune tray_setup` → 1 passed RED→GREEN; full suite + fmt + clippy green).

Task 4: complete (commits 90bf236..88fa6ca, tests: `cargo test --workspace` + fmt + clippy green). Docs updated: PLATFORM_CAPABILITIES.md (2026-12-09 evidence), ROADMAP.md, ADR 0003.

Final review: self-review (no fresh reviewer dispatched this run). One finding: two `Box::leak` calls for secondary window key/title were unnecessary because `SharedWindowSpec::new` takes `impl Into<String>`; fixed in 80ee423 with the full suite green. No other findings.
