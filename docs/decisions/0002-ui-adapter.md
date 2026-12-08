# ADR 0002: UI Adapter Boundary

Status: Accepted

Keep UI framework types outside application core. Rune UI is integrated through a dedicated adapter crate so framework upgrades do not force domain-layer rewrites.
