# Security Model

- Default deny: no capability is granted because a plugin requested it.
- Validate plugin IDs, versions, manifest size and protocol versions.
- Treat script source, IPC messages, file paths and network responses as untrusted.
- Restrict filesystem access to user-approved workspace roots.
- Do not expose raw process, filesystem or network handles to scripts.
- Prefer out-of-process execution for third-party extensions requiring stronger isolation.
- Add audit logs for permission grants, plugin startup, failures and revocation.
- Define resource quotas and cancellation before enabling untrusted scripts.
- The `script-runtime` feature is off by default. Instruction budgets in
  `app-script-runtime` are best-effort host limits, not a sandbox: never enable
  arbitrary third-party scripts until capability enforcement, process isolation
  and audit logging are in place (see `docs/RUNE_LANGUAGE_INTEGRATION.md`).
- `app-module-registry` applies default deny to built-in functions: a function
  is installed into a script only when its required capability is in the
  plugin's granted set. Built-in bodies are safe integer stubs with no real IO;
  never replace them with raw-handle operations without re-review.
