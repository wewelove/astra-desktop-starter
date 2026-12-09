# Design: Rune Language Runtime Crate (Phase 3.1)

Date: 2026-12-09
Status: Approved (user confirmed recommended plan)

## Intent

Add an embeddable Rune Language runtime in a dedicated crate, disabled by
default, exposing a narrow host API with explicit resource limits. This is the
foundation for Phase 3.2 (module registry) and must not be confused with Rune UI.

## Verified facts (before adding a dependency)

- Rune Language is `rune-rs/rune`, version 0.14.2, MSRV 1.88 (our toolchain is
  1.99.1), license MIT OR Apache-2.0.
- Embedding API: `Context::with_default_modules()`, `Sources`/`Source::memory`,
  `rune::prepare(&mut sources).with_context(&context).build_vm()`, `Vm::call`,
  `rune::from_value`, `Module::function(...).build()`.
- Host-controlled limits exist (instruction budget, memory limits, bounded
  compiler); Rune upstream states it is not yet a full sandbox and native
  functions must cooperate.
- Dependency is behind an optional cargo feature, off by default.

## Goals / Non-goals

- Goals: compile and run trusted scripts from memory; register only an approved
  function; enforce an instruction budget; return typed errors; tests prove
  behavior without enabling the feature by surprise.
- Non-goals: untrusted script execution claim, raw filesystem/network/process
  host APIs, process isolation (Phase 3.3), enabling by default.
- Anti-goals: mixing Rune Language with Rune UI; claiming a sandbox.

## Approaches

1. **Optional feature `script-runtime`, narrow host module (chosen)**. Crate
   compiles without Rune Language unless the feature is on. Host module exposes
   one pure function (`add`) for the baseline test. Budget via `Vm` limits.
   Trade-off: feature-off builds cannot exercise the runtime in tests, so
   feature-on tests run explicitly.
2. Always-on dependency. Rejected: violates "disabled by default" rule.
3. Spike. Rejected: roadmap wants landed code.

## Design

- `crates/app-script-runtime/Cargo.toml`: optional `rune-lang = { package = "rune", version = "0.14.2", optional = true }`; feature `script-runtime = ["dep:rune-lang"]`.
- `src/lib.rs`: typed `ScriptError` (Compile, Runtime, Limit, Disabled); `ScriptRuntime` with `new(budget: u64) -> Result<Self, ScriptError>` (errors when feature off), `run(source: &str, args: (i64, i64)) -> Result<i64, ScriptError>` using an approved `add` native module and budget.
- Tests gated on the feature: trusted script returns sum; budget exceeded returns `Limit`; compile error returns `Compile`. Feature-off test asserts `ScriptError::Disabled`.
- Docs: update `RUNE_LANGUAGE_INTEGRATION.md` status, `ROADMAP.md`, `SECURITY.md` note that script execution is not a sandbox.

## Verification

`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, plus `cargo test -p app-script-runtime --features script-runtime`.
