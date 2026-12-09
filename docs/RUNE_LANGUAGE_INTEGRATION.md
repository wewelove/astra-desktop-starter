# Rune Language Integration

Rune Language (`rune-rs/rune`) is an embeddable dynamic language. It is a **different project** from Rune UI (`anomalyco/rune`) and must not be conflated with it.

## Status

Implemented in `crates/app-script-runtime` behind the optional `script-runtime`
cargo feature. The feature is **off by default**: without it,
`ScriptRuntime::new` returns `ScriptError::Disabled` and no Rune Language code
is linked.

### Verified dependency facts (checked before adding the dependency)

- Rune Language version: 0.14.2 (published 2026-05-22).
- MSRV: 1.88; this project pins 1.99.1, which satisfies it.
- License: MIT OR Apache-2.0.
- Embedding API used at this version: `Context::with_default_modules()`,
  `Module::function(...).build()`, `Context::install(module)`,
  `Sources`/`Source::memory`, `rune::prepare(&mut sources).with_context(...).build()`,
  `Vm::new(Arc<runtime>, Arc<unit>)`, `vm.call`, `rune::from_value`, and
  `rune::runtime::budget::with(budget, || ...).call()`.
  Note: 0.14.2 has no `build_vm()` builder method.

## Host API

`ScriptRuntime::new(budget)` creates a runtime with no granted capabilities
(only the pure `add` helper), and a bounded instruction budget.
`ScriptRuntime::with_registry(budget, granted)` installs only the built-ins
available to a plugin's granted capabilities. Raw filesystem, network, process
and application internals are not exposed. `run(source, a, b)` compiles the
supplied in-memory source, executes `main`, and converts failures into typed
`ScriptError` variants (`Compile`, `Runtime`, `Limit`). Script failures are
plugin failures, not process failures.

## Built-in module registry

`crates/app-module-registry` is framework-agnostic (depends only on
`app-plugin-api`) and holds descriptors mapping stable function names to the
capability required to call them:

| Function | Required capability |
|---|---|
| `add` | none (pure helper) |
| `notify` | `Notifications` |
| `read_workspace` | `ReadWorkspace` |
| `network_fetch` | `Network` |

Default deny: a function with a required capability is installed only when that
capability is in the plugin's granted set. The Rune bodies in
`app-script-runtime` are deterministic integer stubs — they perform no real IO.
Duplicate registration and unknown names are typed `RegistryError`s.

Tests cover: approved script result; compile error; unknown host function;
infinite loop hitting the budget; zero budget rejected; disabled behavior when
the feature is off; empty grants exposing only `add`; granted capability
exposing its function while other functions remain denied.

## Security caveat

Instruction budgets are **best-effort host limits**, not a sandbox. Rune
upstream states that limits only hold where exposed native functions cooperate,
and that untrusted-script execution is a goal rather than a guarantee.
Treat all script source as untrusted; do not enable this feature for arbitrary
third-party scripts until the permission model, process isolation and audits
required by `docs/SECURITY.md` are complete.
