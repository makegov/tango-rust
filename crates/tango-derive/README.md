# makegov-tango-derive

You almost certainly don't need this crate. It's an internal part of [`makegov-tango`](https://crates.io/crates/makegov-tango), the Rust SDK for the [Tango API](https://docs.makegov.com), and it's on crates.io only because `makegov-tango` depends on it.

It holds the `ShapedRecord` derive, which `makegov-tango`'s typed records use in place of serde's `Deserialize`. That derive decodes each field from its own key, and puts a value of the wrong kind in the record's `extra` map instead of failing the whole response. Rust requires a procedural macro to live in a crate of its own, so this is a separate crate.

It makes no API promise of its own: it's versioned and released in lockstep with `makegov-tango`, and it can change in any release. To use Tango from Rust, depend on `makegov-tango`:

```toml
[dependencies]
makegov-tango = "0.5"
```

Source, issues, and the architecture notes are in [makegov/tango-rust](https://github.com/makegov/tango-rust) (`crates/tango-derive`, and `docs/ARCHITECTURE.md`).

Licensed under the MIT license, like the rest of the workspace.
