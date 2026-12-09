# Release and Packaging Strategy (planned)

This document records the **intended** production-readiness approach. Nothing
here is configured or live: signing identities, update endpoints and crash
reporting services require credentials and infrastructure that are not present
in this repository. Do not read this as implemented behaviour.

## Current state

- The workspace builds a single binary: `astra-desktop`.
- CI runs format, clippy, tests and a headless render smoke test on Windows,
  macOS and Linux with the pinned Rust 1.99.1 toolchain.
- No installer, signing, updater or crash reporter is wired.

## Packaging (planned)

| Platform | Planned artifact | Notes |
|---|---|---|
| Windows | MSI or NSIS installer | Needs a code-signing certificate; SmartScreen reputation requires repeated signed releases |
| macOS | `.app` bundle inside a `.dmg` or `.pkg` | Developer ID Application certificate, hardened runtime and notarization required for Gatekeeper |
| Linux | AppImage plus distro packages (deb/rpm) | No universal signing model; document checksum verification |

Keep artifact naming versioned (`astra-desktop-<version>-<target>`) and publish
checksums. Do not ship unsigned binaries as "supported".

## Signing (planned)

- Store signing material in CI secrets or a hardware-backed service, never in
  the repository.
- Sign Windows binaries with `signtool` (or a cross-platform signer) using an
  EV/OV certificate.
- Sign, notarize and staple macOS bundles; verify with `spctl -a -vv`.
- Record the signing identity and certificate expiry in release evidence.

## Updates (planned)

- Use a signed update manifest with a monotonically increasing version and a
  per-platform download URL; validate the artifact checksum and signature
  before applying.
- Fetch updates only over TLS; treat the manifest as untrusted input and cap
  its size.
- Provide an explicit opt-out and a rollback path. Do not auto-apply updates
  from an unverified source.

## Crash reporting (planned)

- Opt-in only; collect a minimal report (version, OS, Rune revision, stack
  trace) with no plugin source, workspace paths or user data by default.
- Transport over TLS with a bounded queue and offline discard.
- Document retention and deletion requests in the privacy policy before
  enabling any collector.

## Required before enabling

- Manual platform smoke tests in `docs/PLATFORM_SMOKE_TESTS.md` for all three
  OS families.
- Capability enforcement, process isolation and audit logging reviewed for the
  plugin host (`docs/SECURITY.md`).
- A release owner, signing credentials, an update endpoint and a crash-report
  endpoint.

Until these exist, releases remain source-only and no production support is
claimed.
