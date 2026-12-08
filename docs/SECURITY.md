# Security Model

- Default deny: no capability is granted because a plugin requested it.
- Validate plugin IDs, versions, manifest size and protocol versions.
- Treat script source, IPC messages, file paths and network responses as untrusted.
- Restrict filesystem access to user-approved workspace roots.
- Do not expose raw process, filesystem or network handles to scripts.
- Prefer out-of-process execution for third-party extensions requiring stronger isolation.
- Add audit logs for permission grants, plugin startup, failures and revocation.
- Define resource quotas and cancellation before enabling untrusted scripts.
