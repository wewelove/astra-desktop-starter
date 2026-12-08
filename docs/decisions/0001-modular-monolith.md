# ADR 0001: Modular Monolith

Status: Accepted

Use a single desktop application process with independently owned Rust crates. This provides clear dependency boundaries without the operational cost of microservices. Out-of-process plugins are a deliberate exception for isolation, not a general service architecture.
