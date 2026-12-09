# Architecture

A walk-through of how the `tango`, `tango-derive`, and `tango-webhooks` crates are laid out, why they're shaped the way they are, and what happens when you call a method on `Client`. Read this first if you want to extend the SDK; the other docs are reference material.

## Workspace + crate layout

The repo is a Cargo workspace with three published members:

```text
tango-rust/                           (workspace root)
├── Cargo.toml                        # workspace manifest, pinned shared deps
├── crates/
│   ├── tango/                        # the SDK
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs                # crate doc + re-exports
│   │       ├── client.rs             # Client + bon-derived ClientBuilder
│   │       ├── transport.rs          # request loop, retries, header parsing,
│   │       │                         # validation-message extraction
│   │       ├── error.rs              # Error enum (thiserror) + helpers
│   │       ├── pagination.rs         # Page<T> + PageStream<T>
│   │       ├── shapes.rs             # SHAPE_* constants + DEFAULT_BASE_URL
│   │       ├── internal.rs           # per-route paging, shaping, and query-string helpers
│   │       ├── version.rs            # VERSION const
│   │       ├── models/               # Typed input/output structs
│   │       │   ├── de.rs             # Lenient field decoders the records share
│   │       │   ├── common.rs         # CodeDescription, OrganizationOfficePayload, shared award expands
│   │       │   ├── agency.rs         # AgencyRecord, DepartmentRecord, OfficeRecord
│   │       │   ├── assistance.rs     # AssistanceAwardRecord, transactions, listings
│   │       │   ├── awards.rs         # FiscalYearObligation
│   │       │   ├── budget.rs         # BudgetAccountRecord, BudgetSourceAnomaly
│   │       │   ├── contract.rs       # ContractRecord
│   │       │   ├── idv.rs / ota.rs   # IDVRecord, OTARecord, OTIDVRecord
│   │       │   ├── subaward.rs / subgrant.rs
│   │       │   ├── vehicle.rs        # VehicleRecord, VehicleAwardeeRecord
│   │       │   ├── entity.rs / opportunity.rs / …  # one file per resource family
│   │       │   ├── reference.rs      # NAICS, PSC, MAS SINs, business types, assistance listings
│   │       │   ├── ebuy.rs
│   │       │   ├── resolve.rs
│   │       │   ├── validate.rs
│   │       │   └── webhook.rs
│   │       └── resources/            # One module per resource family
│   │           ├── agencies.rs
│   │           ├── assistance.rs     # grants / loans / direct payments / other
│   │           ├── award_announcements.rs # award announcements (official + generated)
│   │           ├── contracts.rs
│   │           ├── idvs.rs
│   │           ├── idv_subresources.rs
│   │           ├── entities.rs
│   │           ├── entity_subresources.rs
│   │           ├── vehicles.rs
│   │           ├── vehicle_subresources.rs
│   │           ├── opportunities.rs   # opps / notices / forecasts / grants
│   │           ├── otas.rs            # OTAs + OTIDVs
│   │           ├── subawards.rs
│   │           ├── subgrants.rs
│   │           ├── gsa.rs
│   │           ├── protests.rs
│   │           ├── ebuy.rs            # GSA eBuy requests + attachment URL + access
│   │           ├── federal_register.rs # Federal Register documents
│   │           ├── itdashboard.rs
│   │           ├── lcats.rs           # dispatcher (entity vs IDV)
│   │           ├── lookups.rs        # organizations, NAICS, PSC, business types,
│   │           │                     # offices, departments, MAS SINs, assistance listings
│   │           ├── metrics.rs        # naics/psc/entity getters + dispatcher
│   │           ├── resolve_validate.rs
│   │           ├── webhooks_api.rs   # webhook endpoint + alert CRUD (server-side)
│   │           └── meta.rs           # get_version + list_api_keys
│   ├── tango-derive/                 # the ShapedRecord derive the typed records decode through
│   │   ├── Cargo.toml
│   │   └── src/lib.rs                # attribute parsing + the generated Deserialize
│   └── tango-webhooks/               # signing + verification (no transport deps)
│       ├── Cargo.toml
│       └── src/lib.rs                # generate / verify / parse + constants
├── docs/                             # in-repo guides (this directory)
├── .github/workflows/                # CI: test / lint / coverage / release / docs-dispatch
├── justfile                          # task recipes
└── README.md
```

### Why three crates?

`tango-webhooks` exists separately because signature verification has a fundamentally different consumer profile: a webhook receiver service shouldn't have to pull `reqwest`, the retry loop, the rate-limit state, or the resource methods just to compute an HMAC. Keeping the signing crate tiny — `hmac`, `sha2`, `subtle`, `hex`, and nothing else — keeps verifier builds fast and dependency surface auditable.

The SDK crate doesn't depend on the webhooks crate (the signing primitives aren't needed inside the API client). The two are wire-compatible: a signature produced by `tango_webhooks::generate` verifies fine on the server, and vice versa.

`tango-derive` holds the `ShapedRecord` derive (see [Typed records](#typed-records)), because a proc-macro has to be a crate of its own. It is published only because `tango` depends on it, and makes no API promise of its own.

### Why a single resource directory?

Idiomatic Rust HTTP SDKs (e.g. `octocrab`, `aws-sdk-rust`) keep the public surface flat on a single `Client` type so callers can write `client.list_contracts(...)` rather than `client.contracts().list(...)`. The internal layout — one file per resource family — is purely organizational; nothing in the public surface reflects it.

### Typed records

Every shaped resource has a record type in `models/` (`ContractRecord`, `EntityRecord`, `VehicleRecord`, …), and its list, iterate, and get methods return it: `Page<ContractRecord>`, `PageStream<ContractRecord>`, `ContractRecord`.

- **Fields are the API's shape vocabulary.** Each record carries every field the API's `shape` accepts for that resource (the prod shape contract's `runtime.shape` tree), so any shape, the default one included, decodes into it.
- **Every field is optional.** A shape can omit anything, and an omitted field is absent rather than null.
- **Nested expands are records too**, and one record serves every payload the API reuses: `CodeDescription` for every choice-style expand, `OrganizationOfficePayload` for every office expand, `AwardRecipient`, `PeriodOfPerformance`, and so on (`models/generated/common.rs`).
- **Nothing is lost.** Every record carries `#[serde(flatten)] pub extra: HashMap<String, Value>`, so a key it does not model (a new server field, an alias in a custom shape, a `flat=true` key) lands there, and `serde_json::to_value(&record)` gives back every non-null key the API sent. A value a decoder coerced comes back normalized: `97` in a text field as `"97"`, `"12"` in a count as `12`, `"Y"` as `true`, a bare `set_aside` leaf as `{"code": …}`.
- **Decoding is lenient about scalars** (`models/de.rs`): a count sent as `"12"`, a code sent as `97`, or a flag sent as `"Y"` decodes, and a bare leaf such as `set_aside` decodes into the same `CodeDescription` as its expand.
- **A value of the wrong kind lands in `extra`.** Each record derives `ShapedRecord` (`crates/tango-derive`) in place of serde's `Deserialize`. The derived `Deserialize` reads the object into a `serde_json::Map` and decodes each field once, from its own key, with the field's `deserialize_with` decoder or its type's `Deserialize`. A value that doesn't fit (an object where a number belongs, a string where an expand belongs) leaves the field `None` and lands in `extra` under its JSON key, beside the keys no field reads, so one unexpected value can't fail a page. Nested records derive it too, so they decode the same way.
- **The derive reads the fields' own `#[serde]` attributes**: `default`, `rename`, `deserialize_with`, and `flatten` (the `extra` field), and passes over the serialization-only ones. Any other `#[serde]` attribute is a compile error, as is a field without `#[serde(default)]`, the value a missing or mistyped key falls back to.

The fixed-schema routes keep their hand-written types (`AssistanceTransaction`, `AssistanceAwardListing`, `EbuyAccess`, `ResolveResult`, `ValidateResult`, and the webhook models), and the routes without a shape (transactions, metrics, budget flows, budget quarters and recipients, SLED revisions and coverage, version, and API keys) return `Record`, an alias for `serde_json::Map<String, Value>`.

The records under `models/generated/`, `tests/records.rs`, and `tests/fixtures/records.json` are generated by `cargo xtask models` from pinned inputs in `xtask/models/inputs/`, and CI fails when regenerating changes anything. Each fixture row is built from the shape contract, with values of the kind the API sends; its sent form must decode with nothing in `extra` and re-encode to its decoded form, which states every normalization. `tests/records.rs` also sets each key in turn to a value of the wrong kind, and decodes each top-level record's server default shape.

`tests/or_filters.rs` sets each typed filter of every list route in turn and checks how its value goes out against `xtask/models/inputs/or-filters.json`, the API's classification of each filter param: a list joined with `|`, joined with `,`, as repeated keys, or one value. It also fails on an options field it doesn't list, so a new filter can't skip the check.

`EbuyOpportunity::from_opportunity` reads an eBuy row of the opportunities list from its `OpportunityRecord`: `title` and `description` from the typed fields, the other eBuy fields from `extra`.

## Major components

### `Client` and `ClientBuilder`

`Client` is the entry point. Construct it with the `bon`-derived builder:

```rust
let client = tango::Client::builder()
    .api_key("…")
    .timeout(std::time::Duration::from_secs(60))
    .build()?;
```

The builder enforces required-field correctness at compile time. Required: `api_key` (or the `TANGO_API_KEY` env var). Everything else is optional with documented defaults.

`Client` is `Clone + Send + Sync` — clone it freely across tasks. All state is held behind an `Arc` so clones are cheap.

There is no per-request configuration. Timeouts, retries, etc. are resolved at construction. To deviate on a specific call, construct a separate client.

### Transport (`transport.rs`)

The request loop is `send_with_retries(inner, method, url, body)`. Each attempt:

1. Builds a `reqwest::RequestBuilder` with `X-API-KEY`, `Accept`, `User-Agent`, and (for POST/PATCH) `Content-Type: application/json`.
2. Applies the per-request timeout.
3. Awaits the response, reads bytes.
4. Snapshots the response headers (rate-limit + everything else) for `client.rate_limit_info()` and `client.last_response_headers()`.
5. Returns `Ok(bytes)` on 2xx, or maps the non-2xx status to the appropriate `Error` variant.

Retries apply to GET requests only; a POST, PATCH, or DELETE is sent once. They fire on `5xx`, `408`, a `429` whose wait is at most 10s, transport errors (DNS / TLS / TCP), and timeouts. Backoff is exponential (`retry_backoff × 2^attempt`) capped at 10s. A 429's wait (the body's `wait_in_seconds`, else `Retry-After`) overrides the computed backoff; a longer wait is raised at once.

The body of a POST/PATCH is serialized once and re-used across retry attempts — we don't re-encode on each try.

### Error model (`error.rs`)

All fallible calls return `Result<T, Error>` where `Error` is a single `thiserror`-derived enum:

| Variant | When | Retryable? |
| ------- | ---- | ---------- |
| `Auth { response }` | HTTP 401 | no |
| `NotFound { response }` | HTTP 404 | no |
| `Validation { message, response }` | HTTP 400 | no |
| `RateLimit { retry_after, limit_type, response }` | HTTP 429 | **yes** when `retry_after` ≤ 10s |
| `Timeout { timeout }` | per-request deadline elapsed | **yes** |
| `Api { status, message, response }` | other non-2xx | **yes** for 5xx / 408 |
| `Transport(reqwest::Error)` | DNS / TLS / TCP failure | **yes** |
| `Decode(serde_json::Error)` | response body wasn't valid JSON | no |
| `Build(String)` | SDK couldn't construct the request | no |

Programmatic helpers: `err.is_retryable()`, `err.status()`, `err.response()`. The `response` payload on each variant carries the parsed server error body (when one was returned), so callers can introspect a custom error shape without re-parsing.

Validation-message extraction (`extract_validation_message`) walks the parsed body in priority order: `detail` → `message` → `error` envelope keys, then sorted-key iteration over the remaining keys (preferring array values over strings). The sort makes the surfaced message deterministic — Rust HashMaps have randomized iteration order, so naive walks would surface different messages across runs.

### Pagination (`pagination.rs`)

`Page<T>` is the decoded envelope returned by `list_*` methods:

```rust
#[non_exhaustive]
pub struct Page<T> {
    pub count: u64,
    pub next: Option<String>,
    pub previous: Option<String>,
    pub count_type: Option<String>,  // from this response's X-Results-CountType header
    pub meta: Option<Value>,         // the response's `meta`, passed through
    pub upstream_warnings: Option<Vec<String>>,  // parts of a combined listing left out of this page
    pub page_metadata: Option<Value>,
    pub cursor: Option<String>,  // extracted from `next` for keyset endpoints
    pub results: Vec<T>,
}
```

`PageStream<T>` is the async stream returned by `iterate_*` methods. It implements `futures::Stream<Item = Result<T, Error>>`. Internally:

1. `PageStream::over` builds it from the route's options and its `list_*` call. The options type implements the internal `Paged` trait (through the `paged!` macro), which says whether the route pages by `page` or `cursor` and reads and sets that field.
2. On the first poll, it fetches the page or cursor the options name, so a stream resumes where the caller says.
3. When the fetch completes, it buffers `results` and inspects `next`:
   - If `next` is `None`, it sets `done = true` (but keeps the buffer).
   - On a keyset route it stores the `?cursor=` from `next`; on a page-numbered route, the `?page=N`, and sets that on a copy of the options for the next fetch.
   - If `next` carries neither, it sets `done = true`.
4. Subsequent polls yield buffered items first, then kick off the next fetch when the buffer drains.

**Buffer-drain-before-honoring-done** is the same bug fix the Go SDK applied (Go's F1 fix): the last page legitimately holds results even after `next=null`, so yielding them before checking `done` is what makes single-page-N-items and last-page-N-items iteration correct.

`PageStream::collect_all()` is the convenience for "give me every result"; for huge result sets, prefer the streaming `try_next` to bound memory.

### Builder pattern (bon)

Every options struct is `#[derive(Builder)]` from `bon`. This gives callers a fluent, type-state-checked construction site:

```rust
let opts = ListContractsOptions::builder()
    .awarding_agency("9700")
    .fiscal_year("2025")
    .shape(SHAPE_CONTRACTS_MINIMAL)
    .limit(25u32)
    .build();
```

Top-level pagination and shaping fields (`page` or `cursor`, `limit`, `shape`, `flat`, `flat_lists`, `joiner`) sit directly on each list-options builder. Each `to_query` calls `internal::push_page` or `internal::push_cursor` for its route's paging (with the route's default `limit`) and `internal::push_shaping` with the route's default `SHAPE_*`; `internal::apply_extra` appends `extra` last, replacing any typed param of the same key, and returns `Error::Validation` for a key the route's paging already sends, so a `to_query` that takes `extra` returns a `Result`. Detail routes share the `shape_options!` macro, whose `to_query(default_shape)` the method calls. `to_query` returns an `internal::Query`: the query pairs, and beside them the route's default `SHAPE_*`, set only when the caller left `shape` unset. Nothing internal goes into the pairs. `Client::build_url` takes the preset as its own argument and applies the mode through `internal::wire_pairs`: sent as `shape` under `DefaultShapeMode::Minimal`, not sent under `ApiDefault` or when the pairs already name a `shape`. That is the one place the client's `default_shape_mode` is read.

## Request lifecycle

A typical call:

```rust
client.list_contracts(opts).await?
```

unfolds as:

1. `list_contracts` calls `opts.to_query()` to produce a `Vec<(String, String)>`.
2. It calls `Client::get_bytes("/api/contracts/", &q)`, which:
   - Resolves `base_url + path` and appends query pairs.
   - Hands the URL to `transport::send_with_retries`.
3. `send_with_retries` runs `attempt_once` up to `retries + 1` times.
4. `attempt_once` builds the `reqwest::Request`, sends it, captures headers/body, and either returns bytes (2xx) or constructs the appropriate `Error` variant (non-2xx).
5. On a retryable error, the retry loop sleeps `min(backoff(attempt), MAX_BACKOFF)` (or `Retry-After` if set) and tries again.
6. `list_contracts` calls `Page::<ContractRecord>::decode(&bytes)` and returns the typed page.

For typed return types (e.g. `get_agency` → `AgencyRecord`), the resource method calls `Client::get_json::<AgencyRecord>(path, &q)` which serializes the path/query the same way and decodes via `serde_json::from_slice`.

## Test layout

- Unit tests live in `#[cfg(test)] mod tests` blocks inline next to the code they exercise. Pure-logic tests (query-string builders, header parsing, error decoding) need no HTTP.
- HTTP-level tests use [`httpmock`](https://crates.io/crates/httpmock) — see the `client.rs` and `transport.rs` test modules, and the per-resource test modules.
- Doctests live on every public item that's worth a runnable example. They're `no_run` for anything that would hit the network.
- Integration tests gated by `#[ignore]` (so `just integration` runs them, `cargo test` skips them) live in `tests/` and require `TANGO_API_KEY` in the env.

## Versioning + release flow

- `tango`, `tango-derive`, and `tango-webhooks` share the workspace `version` field and ship together. `tango` takes `tango-derive` through the `makegov-tango-derive` requirement in the root `Cargo.toml`, so a minor bump (`0.4` to `0.5`) bumps that requirement too; cargo refuses to build until it matches.
- The release workflow publishes `tango-webhooks`, then `tango-derive`, then `tango` on a `v*` tag. `just release-check` dry-runs all three with `cargo publish --dry-run --workspace`, which verifies `tango` against the packaged `tango-derive` before that version is on crates.io.
- Pre-1.0 the public surface is stabilizing; 1.0 will ship once the API matches sibling SDKs and the live-API smoke pass is clean.
