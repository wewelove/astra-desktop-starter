# Coding Standards

- Prefer explicit types at module boundaries.
- Keep functions focused and avoid hidden global state.
- Use `Result` for fallible operations and preserve error context.
- Document public types, methods, invariants and compatibility expectations.
- Use semantic theme tokens; do not scatter raw colors through feature code.
- Store locale keys separately from translated text; never concatenate sentence fragments.
- Persist stable identifiers, not localized labels.
- Make async cancellation and shutdown behavior explicit when async services are introduced.
- Keep unsafe code isolated and justified.
