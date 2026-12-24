### Internal / Infra

- **`cargo xtask models` reads response field types from the API contract**: a field's published type (`field_types`) and an expand's `many` now outrank the Django introspection and name rules, which stay the fallback for `unknown` types and older contracts. `docs/ARCHITECTURE.md` lists the mapping.
