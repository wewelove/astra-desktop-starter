# Design: Built-in Module Registry (Phase 3.2)

Date: 2026-12-09
Status: Approved (user asked to continue Phase 3.2)

## Intent

Replace the hard-coded `add` host function with a central registry that maps
approved host functions to the capabilities required to call them. A plugin's
granted capabilities determine which functions are installed into the Rune
Language context. Default deny: no capability means no functions.

## Goals / Non-goals

- Goals: a typed registry keyed by stable function name; each entry declares a
  `Capability` (or `None` for always-available pure helpers); a resolver that
  filters entries by a plugin's granted capabilities; integration with
  `ScriptRuntime` so scripts only see granted functions; tests for default-deny,
  granted/denied resolution and duplicate registration.
- Non-goals: exposing raw filesystem/network/process handles; dynamic loading
  of native libraries; process isolation (Phase 3.3); claiming a sandbox.
- Anti-goals: granting a capability because it was requested; placing host
  logic in the UI adapter or core crate.

## Verified facts

- `app-plugin-api` exposes `Capability` and `PluginManifest::granted_subset`;
  `app-script-runtime` builds a `rune_lang::Module` with one `add` function and
  installs it into the context (Phase 3.1).
- Rune Language 0.14.2 `Module::function(name, f).build()` and
  `Context::install(module)` are the real APIs used at the pinned version.

## Approaches

1. **Registry crate `app-module-registry` + parameterize `ScriptRuntime` (chosen)**.
   A framework-agnostic registry (no Rune dependency) describes functions by
   name/capability; `app-script-runtime` (feature-gated) materializes only
   granted entries as Rune functions. Trade-off: the registry list of callable
   functions is a small fixed set, which is the point (default deny).
2. Put the registry inside `app-script-runtime`. Rejected: couples capability
   policy to one scripting engine and forces the Rune dependency for policy
   tests.
3. Dynamic plugin-provided Rust modules. Rejected: requires unsafe/native
   loading and violates the security model.

## Design

- `crates/app-module-registry/Cargo.toml`: depends on `app-plugin-api`.
- `src/lib.rs`:
  - `BuiltinFunction { name: &'static str, capability: Option<Capability> }`
    with `is_available_to(&self, granted: &[Capability]) -> bool`
    (`None` = always available; `Some(c)` = requires `c`).
  - `BuiltinRegistry::new()` preloaded with: `add` (`None`, pure arithmetic),
    `notify` (`Some(Capability::Notifications)`), `read_workspace`
    (`Some(Capability::ReadWorkspace)`), `network_fetch`
    (`Some(Capability::Network)`). No implementation bodies live here — only
    descriptors.
  - `BuiltinRegistry::register` rejects duplicate names; `granted(&self, caps)`.
  - `RegistryError::{DuplicateName, UnknownName}` typed errors.
- `app-script-runtime` gains `ScriptRuntime::with_registry(budget, &[BuiltinFunction], granted)` (feature-gated): installs only available functions. The concrete Rune bodies for the four built-ins are registered in a small table inside the runtime crate; unknown names map to `RegistryError::UnknownName`. Feature-off path unchanged.
- Tests: default deny (empty granted → only `add`), granted subset exposes only matching function, duplicate registration rejected, runtime script calling a denied function fails to compile (feature-on), granted notification function compiles.

## Verification

`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo test -p app-script-runtime --features script-runtime`.
