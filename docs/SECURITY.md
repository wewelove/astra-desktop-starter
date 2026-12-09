# Security Model

- Default deny: no capability is granted because a plugin requested it.
- Validate plugin IDs, versions, manifest size and protocol versions.
- Treat script source, IPC messages, file paths and network responses as untrusted.
- Restrict filesystem access to user-approved workspace roots.
- Do not expose raw process, filesystem or network handles to scripts.
- Prefer out-of-process execution for third-party extensions requiring stronger isolation.
- Audit logging is implemented in `app-plugin-host`: an `AuditSink` trait with a
  default `tracing` sink records grant plans, launches, launch failures,
  invalid responses and shutdowns (grant revocation). Downstream apps can
  install their own sink via `PluginHost::with_sink`.
- Define resource quotas and cancellation before enabling untrusted scripts.
- The `script-runtime` feature is off by default. Instruction budgets in
  `app-script-runtime` are best-effort host limits, not a sandbox: never enable
  arbitrary third-party scripts until capability enforcement, process isolation
  and audit logging are in place (see `docs/RUNE_LANGUAGE_INTEGRATION.md`).
- `app-module-registry` applies default deny to built-in functions: a function
  is installed into a script only when its required capability is in the
  plugin's granted set. Built-in bodies are safe integer stubs with no real IO;
  never replace them with raw-handle operations without re-review.
- `app-plugin-host` runs third-party extensions out of process with a v1
  newline-delimited JSON protocol. Every incoming line is untrusted: protocol
  version, plugin id, nonce and a 64 KiB size cap are validated before use.
  Capabilities are default deny (`PluginHost::plan_grants`), and the executable
  path is always supplied by the caller — plugin manifests never choose which
  binary runs. Plugin code is never loaded into the main process. A real plugin
  SDK (`app-plugin-sdk`) and a runnable `astra-ping-plugin` example are shipped;
  an integration test spawns the example and verifies a stdio ping round-trip
  end-to-end. Resource quotas and cancellation tokens remain unimplemented.
