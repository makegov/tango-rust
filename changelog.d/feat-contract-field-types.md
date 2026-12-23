### Internal / Infra

- **`cargo xtask models` reads response field types from the API contract**: where the pinned contract publishes a field's type (`field_types`) or whether an expand is a list (`many`), the generator uses it ahead of the Django introspection and name rules, and falls back to them where the type is `unknown` or the contract predates the keys; `docs/ARCHITECTURE.md` lists the mapping. The committed records don't change until the contract is re-pinned.
