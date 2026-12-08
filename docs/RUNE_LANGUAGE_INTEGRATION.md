# Rune Language Integration Plan

Rune Language (`rune-rs/rune`) is an embeddable dynamic language. It is separate from Rune UI.

Introduce it in a dedicated `app-script-runtime` crate behind an optional feature. Expose a narrow host API rather than raw application internals. Register only approved functions/modules, enforce execution limits where supported, and treat script errors as plugin failures rather than process failures.

Before adding a dependency, verify the current Rune Language release, MSRV, feature flags and embedding API. Keep script runtime disabled by default until the permission model and tests are complete.
