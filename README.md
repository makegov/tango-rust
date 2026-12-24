# Tango Rust SDK

[![Crates.io](https://img.shields.io/crates/v/makegov-tango.svg)](https://crates.io/crates/makegov-tango)
[![Documentation](https://docs.rs/makegov-tango/badge.svg)](https://docs.rs/makegov-tango)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

Official, async-first Rust SDK for the [Tango API](https://tango.makegov.com) — federal contracts, IDVs, entities, opportunities, grants, vehicles, and more, with dynamic response shaping so you fetch only the fields you need.

> **v3 matches the other Tango SDKs.** The crates went from 0.5 straight to 3.0.0 so their major version lines up with the sibling SDKs; 1.x and 2.x were never published. The public API follows semver from here, so a breaking change bumps the major version; new fields on response records ship in minor releases, so end a record struct literal with `..Default::default()` (see [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md#versioning-and-release-flow)).

The sibling SDKs are `tango-python`, `tango-node`, and `tango-go`. This Rust port ships the full transport, error model, retry / rate-limit handling, webhook signing (in the separate `tango-webhooks` crate), and the resource-method surface.

## Features

- **Async-first** — built on `tokio` + `reqwest`. One runtime, clean `futures::Stream`-based pagination.
- **Dynamic response shaping** — request exactly the fields you need via 42 built-in [`SHAPE_*`](https://docs.rs/makegov-tango/latest/tango/#constants) presets or a custom comma-separated field list. A call that names no shape sends its route's preset, or no shape at all when the client is built with `DefaultShapeMode::ApiDefault`.
- **Typed errors** — single [`Error`](https://docs.rs/makegov-tango/latest/tango/enum.Error.html) enum with rich payload variants (`Auth`, `NotFound`, `Validation`, `RateLimit`, `Timeout`, `Api`, `Transport`, `Decode`, `Build`). Programmatic dispatch via `err.status()` and `err.is_retryable()`.
- **Smart retries** — GET requests back off and retry on 5xx / 408 / transport errors and on a 429 whose wait is 10 seconds or less; writes are never retried, and a longer rate-limit wait (a daily lockout) is raised at once with the full wait.
- **Compile-time-checked client builder** — via [`bon`](https://docs.rs/bon). Missing `api_key`? Won't compile.
- **Async pagination** — `PageStream<T>` implements `futures::Stream`. Yields one item at a time, fetches successive pages automatically.
- **Typed records** — every shaped resource decodes into a record from [`tango::models`](https://docs.rs/makegov-tango/latest/tango/models/index.html) (`ContractRecord`, `EntityRecord`, `OpportunityRecord`, …) with every shape field typed and optional, nested expands included.
- **Forward-compatible models** — every typed model carries `#[serde(flatten)] extra: HashMap<String, Value>`, so a server-side schema addition or an alias in a custom shape surfaces in `record.extra["new_field"]` rather than being silently dropped.
- **Webhook signing** — in the separate [`makegov-tango-webhooks`](https://docs.rs/makegov-tango-webhooks) crate: zero transport deps, timestamped HMAC-SHA256 verification with replay protection and secret-rotation support, constant-time via `subtle`.

## Installation

```toml
[dependencies]
makegov-tango = "3.1"

# Optional: webhook signing for receivers
makegov-tango-webhooks = "3.1"
```

Crates publish under the `makegov-` prefix on crates.io; Rust imports stay short — `use tango::Client;` and `use tango_webhooks::Verifier;` — thanks to a `[lib] name` shim in each crate (same pattern as the `aws-sdk-*` family).

Requires Rust **1.80** or later.

## Quick start

```rust,no_run
use tango::Client;
use futures::TryStreamExt;

#[tokio::main]
async fn main() -> tango::Result<()> {
    let client = Client::builder().api_key("your-api-key").build()?;

    // Single page
    let page = client.list_contracts(
        tango::ListContractsOptions::builder()
            .awarding_agency("9700")
            .shape(tango::SHAPE_CONTRACTS_MINIMAL)
            .limit(25u32)
            .build(),
    ).await?;
    for contract in page.results {
        println!("{:?}", contract.piid);
    }

    // Walk every page as a stream
    let mut stream = client.iterate_contracts(
        tango::ListContractsOptions::builder()
            .awarding_agency("9700")
            .fiscal_year("2025")
            .build(),
    );
    while let Some(contract) = stream.try_next().await? {
        println!("{:?}", contract.piid);
    }

    Ok(())
}
```

### Get a typed agency

`get_agency` returns the typed [`AgencyRecord`](https://docs.rs/makegov-tango/latest/tango/models/struct.AgencyRecord.html); forward-compatible fields land in `agency.extra`.

```rust,no_run
# use tango::Client;
# async fn run() -> tango::Result<()> {
# let client = Client::builder().api_key("x").build()?;
let agency = client.get_agency("9700", None).await?;
println!("{}", agency.name.unwrap_or_default());
# Ok(()) }
```

### Get a fully-shaped entity

```rust,no_run
# use tango::{Client, GetEntityOptions, SHAPE_ENTITIES_COMPREHENSIVE};
# async fn run() -> tango::Result<()> {
# let client = Client::builder().api_key("x").build()?;
let entity = client.get_entity(
    "ABC123DEF456",
    Some(GetEntityOptions::builder().shape(SHAPE_ENTITIES_COMPREHENSIVE).build()),
).await?;
# Ok(()) }
```

## Authentication

Pass an API key via `Client::builder().api_key(...)`, or set `TANGO_API_KEY` in the environment and call `Client::from_env()`. You can also override the base URL via `TANGO_BASE_URL` for staging environments, or via the builder:

```rust,no_run
# use tango::Client;
# async fn run() -> tango::Result<()> {
let client = Client::builder()
    .api_key("your-key")
    .base_url("https://staging.tango.makegov.com".to_string())
    .build()?;
# Ok(()) }
```

## Core concepts

### Dynamic response shaping

Every shaped list and get endpoint accepts a `shape` parameter selecting which fields the API returns. The SDK ships 42 presets matching the Python and Node SDKs, and a call that leaves `shape` unset sends its route's preset (`SHAPE_CONTRACTS_MINIMAL` on `list_contracts`, for example; see [Default shapes](#default-shapes)). Pass `.shape("")` to send no shape, so the API applies its own default:

```rust,no_run
# use tango::{Client, ListContractsOptions, SHAPE_CONTRACTS_MINIMAL};
# async fn run() -> tango::Result<()> {
# let client = Client::builder().api_key("x").build()?;
// Preset:
let page = client.list_contracts(
    ListContractsOptions::builder().shape(SHAPE_CONTRACTS_MINIMAL).build(),
).await?;

// Custom:
let page = client.list_contracts(
    ListContractsOptions::builder()
        .shape("key,piid,recipient(uei,display_name)")
        .build(),
).await?;
# Ok(()) }
```

See [`docs/SHAPES.md`](docs/SHAPES.md) for the full grammar and the available presets.

### Default shapes

A call that names no `shape` sends its route's MINIMAL preset, a narrow field set such as `SHAPE_CONTRACTS_MINIMAL` on `list_contracts` and `get_contract`. That is the default. To have those calls send no shape instead, so the API applies its own default (usually wider), set the client's default shape mode:

```rust,no_run
use tango::{Client, DefaultShapeMode};
# fn run() -> tango::Result<()> {
let client = Client::builder()
    .api_key("your-api-key")
    .default_shape_mode(DefaultShapeMode::ApiDefault)
    .build()?;
# Ok(()) }
```

The mode fills in only a missing shape, on every shaped list, `iterate_*`, and `get_*`. A call's own shape always wins:

| The call passes | `DefaultShapeMode::Minimal` (default) | `DefaultShapeMode::ApiDefault` |
| --- | --- | --- |
| no `shape` | the route's `SHAPE_*` preset | no `shape`: the API's default |
| `.shape("key,piid")` | `key,piid` | `key,piid` |
| `.shape("")` | no `shape`: the API's default | no `shape`: the API's default |

Either way the response decodes into the same typed record; a field the shape leaves out is `None`.

### Pagination

Each list pages the way its route does. The keyset lists (contracts, IDVs, OTAs, OT IDVs, their sub-lists, and the assistance award lists) take `cursor`; every other list takes `page`, and each options type has only its route's param. An `extra` entry can't set that param: it's an `Error::Validation` naming the typed option. A list with no `limit` sends 25 (100 on the transaction lists, 10 on the assistance award listings); `limit(0)` sends none. `Page<T>` exposes the next URL plus the extracted `cursor` for keyset endpoints:

```rust,no_run
# use tango::{Client, ListIDVsOptions};
# async fn run() -> tango::Result<()> {
# let client = Client::builder().api_key("x").build()?;
let page = client.list_idvs(ListIDVsOptions::builder().limit(50u32).build()).await?;
// Fetch the next page:
let next_page = client.list_idvs(
    ListIDVsOptions::builder().limit(50u32).cursor(page.cursor.unwrap_or_default()).build()
).await?;
# Ok(()) }
```

`page.count` is the total across every page. Past 1,000 matches the contract, IDV, opportunity and notice lists may report a query-planner estimate there instead of an exact count, and `page.count_type` says which you got: `Some("exact")`, `Some("approximate")`, or `None` when the endpoint does not say. It is read from that page's own response, so concurrent calls on one client never see each other's value.

`page.meta` is the response's `meta` object as the API sends it. On a list filtered by agency it carries the filter diagnostics: each entry of `meta["resolved_filters"][<filter name>]` that resolved says how its token matched in `matched_by` (Tango API 5.9.0+): `key`, `code`, `name`, `alias` or `fuzzy`. A `fuzzy` match is worth checking against the resolved name.

`page.upstream_warnings` lists the parts of a combined listing the API couldn't include in that page, such as `ebuy: unavailable`, and is `None` when the response has none. The opportunities list sends it when a request combines SAM and eBuy rows.

```rust,no_run
# use tango::{Client, ListContractsOptions};
# async fn run() -> tango::Result<()> {
# let client = Client::builder().api_key("x").build()?;
let page = client
    .list_contracts(ListContractsOptions::builder().awarding_agency("Navy").build())
    .await?;
if page.count_type.as_deref() == Some("approximate") {
    println!("about {} matches", page.count);
}
if let Some(entries) = page
    .meta
    .as_ref()
    .and_then(|m| m["resolved_filters"]["awarding_agency"].as_array())
{
    for entry in entries {
        if entry["matched_by"] == "fuzzy" {
            println!("check this match: {entry}");
        }
    }
}
# Ok(()) }
```

Or just iterate via `PageStream<T>`. A stream starts at the options' own `page` or `cursor` (the first page when unset), so passing a saved `cursor` resumes where an earlier stream stopped:

```rust,no_run
# use tango::{Client, ListIDVsOptions};
# use futures::TryStreamExt;
# async fn run() -> tango::Result<()> {
# let client = Client::builder().api_key("x").build()?;
let mut stream = client.iterate_idvs(ListIDVsOptions::builder().build());
while let Some(idv) = stream.try_next().await? {
    // process one IDV at a time
    let _ = idv;
}
# Ok(()) }
```

Or drain the whole thing:

```rust,no_run
# use tango::{Client, ListIDVsOptions};
# async fn run() -> tango::Result<()> {
# let client = Client::builder().api_key("x").build()?;
let all = client.iterate_idvs(ListIDVsOptions::builder().build()).collect_all().await?;
# Ok(()) }
```

### Rate limits

After each request, `client.rate_limit_info()` returns a snapshot of the rate-limit headers:

```rust,no_run
# use tango::Client;
# async fn run() -> tango::Result<()> {
# let client = Client::builder().api_key("x").build()?;
if let Some(info) = client.rate_limit_info() {
    println!(
        "remaining={:?} limit={:?} reset_in={:?}",
        info.remaining, info.limit, info.reset_in
    );
}
# Ok(()) }
```

A GET that gets a 429 with a wait of 10 seconds or less is retried after that wait; a longer one, such as a daily lockout, returns `Error::RateLimit` at once with `retry_after` set to the full wait and `limit_type` naming `daily`, `burst`, or `premium_daily`. See [`docs/CLIENT.md`](docs/CLIENT.md) for the full retry semantics.

### Webhook verification

Webhook signing lives in the separate [`makegov-tango-webhooks`](https://crates.io/crates/makegov-tango-webhooks) crate so a receiver service doesn't have to pull in the full SDK:

```rust
use tango_webhooks::{Verifier, VerifyError};

// `header_value` is the request's `X-Tango-Webhook-Signature` (`TIMESTAMPED_SIGNATURE_HEADER`).
fn check(raw_body: &[u8], header_value: Option<&str>, secret: &str) -> Result<(), VerifyError> {
    Verifier::new(secret).verify(raw_body, header_value, None)?;
    Ok(())
}
```

`Verifier` rejects a delivery whose timestamp is more than five minutes off, and accepts several secrets so a receiver keeps verifying across a secret rotation. The deprecated body-only `X-Tango-Signature` header is sent until Tango API v6.1.0 (January 2027); `Verifier::allow_legacy_signature` falls back to it when the new header is absent. [`docs/WEBHOOKS.md`](docs/WEBHOOKS.md#migrating-from-x-tango-signature) has the migration.

The CRUD methods for managing webhook endpoints and alerts live on `tango::Client`:
`list_webhook_endpoints`, `create_webhook_endpoint`, `update_webhook_endpoint`, `rotate_webhook_endpoint_secret`, `delete_webhook_endpoint`, `test_webhook_endpoint`, `list_webhook_alerts`, `create_webhook_alert`, etc. Only create and rotate return the endpoint's `secret`.

See [`docs/WEBHOOKS.md`](docs/WEBHOOKS.md) for the full surface, signature format, and middleware patterns.

## Error handling

Every fallible call returns `Result<T, tango::Error>`. The `Error` enum carries rich payloads — match the variant to dispatch on the failure mode:

```rust,no_run
use tango::{Client, Error};

# async fn run() -> tango::Result<()> {
# let client = Client::builder().api_key("x").build()?;
match client.get_agency("9700", None).await {
    Ok(agency) => println!("{}", agency.name.unwrap_or_default()),
    Err(Error::NotFound { .. }) => println!("not found"),
    Err(Error::RateLimit { retry_after, limit_type, .. }) => {
        println!("rate limited; retry in {retry_after}s (bucket: {limit_type:?})");
    }
    Err(Error::Validation { message, .. }) => eprintln!("bad input: {message}"),
    Err(Error::Api { status, message, .. }) => eprintln!("status={status}: {message}"),
    Err(e) => return Err(e),
}
# Ok(()) }
```

`err.is_retryable()` reports the SDK's retry decision (it already retries internally; this is for callers building their own retry policies on top). `err.status()` returns the HTTP status when one is associated with the error.

`err.response()` gives the parsed body. Its `detail()` is the API's explanation: today's API sends it as `error` on a 400 or 404, which `detail()` reads too. `issues()` lists rejected shape paths (`path` and `reason`) and is empty otherwise, and `code()` is set only on a plan-gated 403 (`tier_required`) until a future API release adds both to every error; see [`docs/CLIENT.md`](docs/CLIENT.md#error-handling).

## API methods

The SDK exposes a method on `Client` for every public endpoint the sibling SDKs cover. The main resources are listed here; the **full method-by-method reference lives in [`docs/API_REFERENCE.md`](docs/API_REFERENCE.md)**.

| Resource | List | Get | Iterate |
| ---- | ---- | ---- | ---- |
| Agencies | `list_agencies` | `get_agency` | — |
| Contracts | `list_contracts` | `get_contract` | `iterate_contracts` |
| Entities | `list_entities` | `get_entity` | `iterate_entities` |
| IDVs | `list_idvs` | `get_idv` | `iterate_idvs` |
| Vehicles | `list_vehicles` | `get_vehicle` | `iterate_vehicles` |
| OTAs | `list_otas` | `get_ota` | `iterate_otas` |
| OTIDVs | `list_otidvs` | `get_otidv` | `iterate_otidvs` |
| Subawards | `list_subawards` | `get_subaward` | `iterate_subawards` |
| Subgrants | `list_subgrants` | `get_subgrant` | `iterate_subgrants` |
| Opportunities | `list_opportunities` | `get_opportunity` | `iterate_opportunities` |
| Notices | `list_notices` | `get_notice` | `iterate_notices` |
| Forecasts | `list_forecasts` | `get_forecast` | `iterate_forecasts` |
| Grants | `list_grants` | `get_grant` | `iterate_grants` |
| Protests | `list_protests` | `get_protest` | `iterate_protests` |
| Assistance awards | `list_assistance_grants` / `_loans` / `_direct_payments` / `_other` | `get_assistance_grant` / `_loan` / `_direct_payment` / `_other` | `iterate_assistance_*` |
| Contract appeals | `list_contract_appeals` | `get_contract_appeal` | `iterate_contract_appeals` |
| DIBBS (DLA) | `list_dibbs_rfqs` / `list_dibbs_rfps` / `list_dibbs_awards` | `get_dibbs_rfq` / `get_dibbs_rfp` / `get_dibbs_award` | `iterate_dibbs_*` |
| GSA eBuy | `list_ebuy_requests` | `get_ebuy_request` | `iterate_ebuy_requests` |
| Exclusions | `list_exclusions` | `get_exclusion` | `iterate_exclusions` |
| Award announcements | `list_award_announcements` | `get_award_announcement` | `iterate_award_announcements` |
| Federal Register | `list_federal_register_documents` | `get_federal_register_document` | `iterate_federal_register_documents` |
| SBIR / STTR | `list_sbir_topics` / `list_sbir_solicitations` | `get_sbir_topic` / `get_sbir_solicitation` | `iterate_sbir_*` |
| State & local (SLED) | `list_sled_opportunities` / `list_sled_forecasts` | `get_sled_opportunity` / `get_sled_forecast` | `iterate_sled_*` |
| Budget accounts | `list_budget_accounts` | `get_budget_account` | `iterate_budget_accounts` |
| IT Dashboard | `list_itdashboard` | `get_itdashboard` | `iterate_itdashboard` |
| NAICS / PSC | `list_naics` / `list_psc` | `get_naics` / `get_psc` | — |
| Webhooks (CRUD) | `list_webhook_endpoints` / `list_webhook_alerts` | `get_` / `create_` / `update_` / `rotate_webhook_endpoint_secret` / `delete_` / `test_` | — |

Sub-resources and lookups: `list_contract_subawards` / `_transactions`, `list_assistance_grant_transactions` / `_listings` / `_subgrants` (and the loan, direct-payment and other equivalents), `list_entity_subgrants`, `list_entity_contracts` / `_idvs` / `_otas` / `_otidvs` / `_subawards` / `_lcats` / `get_entity_metrics` / `get_entity_budget_flows`, `get_budget_account_quarters` / `_recipients`, `list_sled_opportunity_revisions` / `get_sled_coverage`, `get_ebuy_attachment_url` / `get_ebuy_access`, `list_idv_awards` / `_child_idvs` / `_transactions` / `_lcats`, `list_agency_awarding_contracts` / `_funding_contracts`, `list_vehicle_awardees` / `_orders`, `list_otidv_awards`, `list_gsa_elibrary_contracts`, `list_business_types`, `list_offices`, `list_departments`, `list_mas_sins`, `list_assistance_listings`, `list_lcats` (dispatcher). Meta: `resolve`, `validate`, `get_version`, `list_api_keys`. `list_opportunities` with `search` also matches attachment text. Metrics dispatcher: `list_metrics`. Every paged list has an `iterate_*` twin.

Each shaped resource's methods return its record type from `tango::models`: `ContractRecord` for every contract list (an agency's, an entity's, an IDV's awards, and a vehicle's orders), `IDVRecord`, `EntityRecord`, and so on; [`docs/API_REFERENCE.md`](docs/API_REFERENCE.md) names the type each method returns. Routes without a shape return typed records too: `AwardTransaction` for transactions, `MetricsResponse` for metrics, `EntityBudgetFlow` for budget flows, `VersionInfo` for the version, and so on.

**eBuy rows on the opportunities list.** `list_opportunities` and `iterate_opportunities` return every row as an `OpportunityRecord`. Rows from the eBuy listing (a `domain` of `ebuy` or `sam,ebuy`) carry `domain: "ebuy"` and a fixed set of fields whatever `shape` asks for, which land in the record's `extra`; `tango::models::EbuyOpportunity::from_opportunity` decodes one into the typed `EbuyOpportunity`, and returns `Ok(None)` for a row that isn't an eBuy row. When the combined listing returns SAM rows, the API doesn't apply `shape` to them, so they come back with `domain: "sam"` in `extra`.

```rust,no_run
# use tango::{Client, ListOpportunitiesOptions};
# use tango::models::EbuyOpportunity;
# async fn run() -> Result<(), Box<dyn std::error::Error>> {
# let client = Client::builder().api_key("x").build()?;
# let opts = ListOpportunitiesOptions::builder().build();
let page = client.list_opportunities(opts).await?;
for row in &page.results {
    match EbuyOpportunity::from_opportunity(row)? {
        Some(ebuy) => println!("eBuy {:?} closes {:?}", ebuy.request_id, ebuy.closes_at),
        None => println!("SAM {:?}", row.title),
    }
}
# Ok(()) }
```

Award announcements (Tango API 5.14.0) name their `source` on every row: `official_release` rows are the Department of War's daily contracts release, and `makegov_generated` rows are written by MakeGov from FPDS data with a language model and are not government text.

See [`docs/API_REFERENCE.md`](docs/API_REFERENCE.md) for full signatures, filter fields, and quirks.

## Workspace layout

This is a Cargo workspace with three published crates:

```
.
├── crates/
│   ├── tango/             # main SDK
│   ├── tango-derive/      # the ShapedRecord derive behind the typed records
│   └── tango-webhooks/    # HMAC-SHA256 signing/verification (no transport deps)
├── docs/                  # in-repo guides
├── xtask/                 # `cargo xtask models`: regenerates the typed records from the pinned shape contract and observed types
├── justfile               # task runner (test / fmt / lint / cover / release-check)
├── Cargo.toml             # workspace manifest
└── README.md
```

## Documentation

In-repo guides:

- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — crate layout, request lifecycle, design rationale
- [`docs/CLIENT.md`](docs/CLIENT.md) — builder options, env vars, retry semantics, error model, rate-limit observability
- [`docs/API_REFERENCE.md`](docs/API_REFERENCE.md) — method-by-method reference for every public method
- [`docs/SHAPES.md`](docs/SHAPES.md) — shape grammar, default shapes, the 42 presets, `flat` / `flat_lists` / `joiner`, trade-offs
- [`docs/WEBHOOKS.md`](docs/WEBHOOKS.md) — receiving deliveries, CRUD methods, troubleshooting

External:

- API docs (Rust): <https://docs.rs/makegov-tango> · <https://docs.rs/makegov-tango-webhooks>
- API reference: <https://docs.makegov.com>
- Sibling SDKs: [`@makegov/tango-node`](https://github.com/makegov/tango-node) · [`tango-python`](https://github.com/makegov/tango-python) · [`tango-go`](https://github.com/makegov/tango-go)

## Development

```bash
just test         # cargo test --workspace
just fmt          # cargo fmt --all
just lint         # cargo clippy --workspace --all-features -- -D warnings
just cover        # cargo llvm-cov --workspace --lcov --output-path lcov.info
just ci           # fmt-check + lint + test (run before opening a PR)
just release-check  # cargo publish --dry-run for both crates
```

## Requirements

- Rust **1.80** or later.

## License

MIT — see [LICENSE](LICENSE).

## Support

Open an issue at <https://github.com/makegov/tango-rust/issues> or email support@makegov.com.

## Contributing

PRs welcome. See [`CONTRIBUTING.md`](CONTRIBUTING.md). Run `just ci` before opening — fmt, clippy, and the full test suite must pass.
