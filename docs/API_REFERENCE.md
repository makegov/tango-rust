# API reference

Method-by-method reference for every public method on `tango::Client`. For the deep architectural walk-through see [`ARCHITECTURE.md`](ARCHITECTURE.md); for builder/transport/error specifics see [`CLIENT.md`](CLIENT.md).

The canonical, always-up-to-date reference is the auto-generated rustdoc at **<https://docs.rs/makegov-tango>**. This document is a curated overview keyed to the resource groups in the plan.

## Conventions

- All `Client` methods are `async`. Every call returns `Result<T, tango::Error>`.
- Methods named `list_*` return `Page<T>` for a single page; methods named `iterate_*` return a `PageStream<T>` for streaming every page.
- `get_*(id, opts)` methods validate `id` non-empty client-side; an empty id returns `Error::Validation` without making an HTTP call.
- Options builders are `#[derive(Builder)]` from `bon`. Construct with `.builder()...build()`.
- "Shape-driven" endpoints (most lists, all entity/contract/IDV/vehicle/opportunity/protest details) accept `shape`, `flat`, `flat_lists`, and `joiner` (the last two sent only with `flat`). When `shape` is unset the method sends its route's `SHAPE_*` preset, the same default tango-python sends, unless the client says otherwise (see [Default shapes](#default-shapes)); an empty `shape` (`.shape("")`) sends none, so the API applies its own default. Routes with no preset (agencies, lookups, LCATs) send no shape. See [`SHAPES.md`](SHAPES.md).
- Every paged list sends `limit = 25` when `limit` is unset: 100 on the contract, IDV, and assistance transaction lists, and 10 on the assistance award listings. `list_webhook_alerts` pages with `page_size` and sends no default. `limit = 0` sends no `limit`, so the API applies its own default.
- Keyset lists (contracts, IDVs, OTAs, OT IDVs, their agency, entity, and IDV sub-lists, and the four assistance award lists) page with `cursor`; every other paged list pages with `page`. Each options type carries only its route's param: a keyset list's options have no `page`, and a page-numbered list's have no `cursor`. `iterate_*` starts at the options' own `page` or `cursor` (the first page when unset), so it can resume where an earlier stream stopped, then follows the matching param from the server's `next` and stops when `next` is null; a `next` without that param ends the stream with `Error::Pagination`.
- A filter the API ORs is typed `Option<tango::Pipe>`: pass one string, sent as written, or a list (`.uei(["A", "B"])`), sent joined with `|`. `ordering`, the budget-account `*_in` filters, and the opportunities `domain` are `Option<tango::Comma>`, joined with `,`. `ListOrganizationsOptions::r#type` sends one `type=` key per value. Every other filter takes one value. Each list is encoded where the option is set; the request builder never rewrites a value by its key's name.
- `extra` values are strings, sent as written; build a joined value with `Pipe::from([..]).into()` or `Comma::from([..]).into()`.
- An `extra` entry replaces a typed param of the same name instead of sending the key twice. An `extra` entry naming the route's paging param (`page` or `cursor`, and `limit`) is an `Error::Validation` that names the typed option to set instead, so it can't pin an `iterate_*` stream to one page.
- Dates decode into `chrono::NaiveDate` (from `YYYY-MM-DD`, or the compact `YYYYMMDD` some source fields send) and timestamps into `chrono::DateTime<Utc>` (a timestamp the API sends with no offset is UTC). They re-encode as `YYYY-MM-DD` and RFC 3339, and `tango::chrono` re-exports the crate, so callers needn't match its version.
- Every shaped resource decodes into a typed record from `tango::models` (`ContractRecord`, `EntityRecord`, …). Its fields are the API's full shape vocabulary for that resource, all optional because a shape can omit any of them, and nested expands are typed records too. Keys a record does not model, such as an alias in a custom shape or a field `flat=true` produces, land in its `extra` map. The routes without a shape return typed records as well, named in the tables below.
- Method paths in the table below assume the resolved base URL (`https://tango.makegov.com` by default).
- Every `Page<T>` carries `count_type` (`"exact"` or `"approximate"`, from that response's `X-Results-CountType` header; `None` when the endpoint does not send it) and `meta` (the response's `meta` object as sent). Past 1,000 matches the contract, IDV, opportunity and notice lists may report a query-planner estimate as `count`. On an agency-filtered list, each resolved entry of `meta["resolved_filters"][<filter name>]` says how its token matched in `matched_by` (`key`, `code`, `name`, `alias` or `fuzzy`; Tango API 5.9.0+), and an unresolved entry has none.
- The budget account quarters and recipients pages also carry `federal_account_symbol` and `fiscal_year`, the account-year they list, and an entity's budget-flows page carries `uei` and `fiscal_year`, the filter it applied; both are `None` on every other page.
- Every `Page<T>` also carries `upstream_warnings` (`Option<Vec<String>>`): the parts of a combined listing the API couldn't include in that page, such as `ebuy: unavailable`, from the response's top-level `upstream_warnings`. It is `None` when the response has none or an empty list. The opportunities list sends it when a request combines SAM and eBuy rows.

## Default shapes

A shaped list, `iterate_*`, or `get_*` that names no `shape` sends its route's MINIMAL preset (`SHAPE_CONTRACTS_MINIMAL` on `list_contracts`, for example). That is the default, `DefaultShapeMode::Minimal`. Build the client with `.default_shape_mode(DefaultShapeMode::ApiDefault)` to send no shape on those calls instead, so the API applies its own default:

```rust
use tango::{Client, DefaultShapeMode};
# fn run() -> tango::Result<()> {
let client = Client::builder()
    .api_key("your-api-key")
    .default_shape_mode(DefaultShapeMode::ApiDefault)
    .build()?;
# Ok(()) }
```

A call's own shape overrides the mode: `.shape("key,piid")` sends `key,piid`, and `.shape("")` sends no shape, in either mode. The response decodes into the same typed record either way. The preset each method sends is in [`SHAPES.md`](SHAPES.md#shape-preset-constants).

## Resources

### Agencies (`agencies.rs`)

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_agencies(opts)` / `iterate_agencies(opts)` | `GET /api/agencies/` | `Page<AgencyRecord>` / `PageStream<AgencyRecord>` |
| `get_agency(code, opts)` | `GET /api/agencies/{code}/` | `AgencyRecord` |
| `list_agency_awarding_contracts(code, opts)` / `iterate_*` | `GET /api/agencies/{code}/contracts/awarding/` | `Page<ContractRecord>` / `PageStream<ContractRecord>` |
| `list_agency_funding_contracts(code, opts)` / `iterate_*` | `GET /api/agencies/{code}/contracts/funding/` | `Page<ContractRecord>` / `PageStream<ContractRecord>` |

Options: `ListAgenciesOptions` (`shape`, `flat`, `flat_lists`, `joiner`; no default shape), `GetAgencyOptions`, `AgencyContractsOptions` (alias: `ListAgencyAwardingContractsOptions`, `ListAgencyFundingContractsOptions`).

### Contracts (`contracts.rs`)

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_contracts(opts)` / `iterate_contracts(opts)` | `GET /api/contracts/` | `Page<ContractRecord>` / `PageStream<ContractRecord>` |
| `get_contract(key, opts)` | `GET /api/contracts/{key}/` | `ContractRecord` |
| `list_contract_subawards(key, opts)` / `iterate_*` | `GET /api/contracts/{key}/subawards/` | `Page<SubawardRecord>` / `PageStream<SubawardRecord>` |
| `list_contract_transactions(key, opts)` / `iterate_*` | `GET /api/contracts/{key}/transactions/` | `Page<AwardTransaction>` / `PageStream<AwardTransaction>` |

Options: `ListContractsOptions` (list; `exact` asks for a real `count` past 1,000 matches), `GetContractOptions` (`get_contract`: `shape`, `flat`, `flat_lists`, `joiner`), `ListSubawardsOptions` (`/subawards/`; the route has no `search`), `ListTransactionsOptions` (`/transactions/`: `page` and `limit` only, since `shape` and `ordering` are 400s there). SDK-friendly filter aliases (`naics_code`, `psc_code`, `recipient_name`, `recipient_uei`, `set_aside_type`, `keyword`) map onto canonical API names. When both are set, the SDK alias wins (mirrors Node/Python). `sort`+`order` combine into `ordering` with `-` prefix for descending.

- **`uei` / `recipient_uei` accept several UEIs joined by `|`** and match awards to any of them, up to 500 (Tango API 5.11.0). The same holds for `uei` on the IDV, OTA and OT IDV lists.
- **`commercial_item_acquisition_procedures`** (Tango API 5.10.0) filters by the FPDS code, case-insensitive: `A` (commercial products/services), `B` (products or services pursuant to FAR 12.102(f)), `C` (services pursuant to FAR 12.102(g)), `D` (commercial procedures not used) or `E` (DoD Section 803 Commercial Solutions Opening). OR several with `|`, e.g. `A|E`; an unknown or multi-character code matches nothing. It is on `ListContractsOptions` and `ListIDVsOptions` only: the API does not offer it on OTAs or OT IDVs.
- **`obligations_by_fiscal_year(fiscal_year,obligated)`** (Tango API 5.11.0) is a shape expand on contracts, IDVs, OTAs and OT IDVs, list and detail. It sums the award's transactions per federal fiscal year (October 1 starts the next one), oldest first, each rounded to cents; a de-obligation nets against its own year, so a year can be zero or negative. It is returned only when named, and it is always null on IDVs and OT IDVs, whose transactions report a running lifetime total. It decodes into the record's `obligations_by_fiscal_year` field (`Option<Vec<FiscalYearObligation>>`), `None` when null or not in the shape.

### IDVs (`idvs.rs`, `idv_subresources.rs`)

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_idvs(opts)` / `iterate_idvs(opts)` | `GET /api/idvs/` | `Page<IDVRecord>` / `PageStream<IDVRecord>` |
| `get_idv(key, opts)` | `GET /api/idvs/{key}/` | `IDVRecord` |
| `list_idv_awards(key, opts)` / `iterate_*` | `GET /api/idvs/{key}/awards/` | `Page<ContractRecord>` / `PageStream<ContractRecord>` |
| `list_idv_child_idvs(key, opts)` / `iterate_*` | `GET /api/idvs/{key}/idvs/` | `Page<IDVRecord>` / `PageStream<IDVRecord>` |
| `list_idv_transactions(key, opts)` / `iterate_*` | `GET /api/idvs/{key}/transactions/` | `Page<AwardTransaction>` / `PageStream<AwardTransaction>` |
| `list_idv_lcats(key, opts)` / `iterate_*` | `GET /api/idvs/{key}/lcats/` | `Page<LcatRecord>` / `PageStream<LcatRecord>` |

Options: `ListIDVsOptions` (adds `exact`), `GetIDVOptions`, `ListIdvAwardsOptions` (`/awards/`: the contract filters and `exact`), `ListIdvChildIdvsOptions` (`/idvs/`: the IDV filters and `exact`), `ListTransactionsOptions` (`/transactions/`: `page` and `limit`), `LcatSubresourceOptions` (`/lcats/`).

### Entities (`entities.rs`, `entity_subresources.rs`)

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_entities(opts)` / `iterate_entities(opts)` | `GET /api/entities/` | `Page<EntityRecord>` / `PageStream<EntityRecord>` |
| `get_entity(uei, opts)` | `GET /api/entities/{uei}/` | `EntityRecord` |
| `list_entity_contracts(uei, opts)` / `iterate_*` | `GET /api/entities/{uei}/contracts/` | `Page<ContractRecord>` / `PageStream<ContractRecord>` |
| `list_entity_idvs(uei, opts)` / `iterate_*` | `GET /api/entities/{uei}/idvs/` | `Page<IDVRecord>` / `PageStream<IDVRecord>` |
| `list_entity_otas(uei, opts)` / `iterate_*` | `GET /api/entities/{uei}/otas/` | `Page<OTARecord>` / `PageStream<OTARecord>` |
| `list_entity_otidvs(uei, opts)` / `iterate_*` | `GET /api/entities/{uei}/otidvs/` | `Page<OTIDVRecord>` / `PageStream<OTIDVRecord>` |
| `list_entity_subawards(uei, opts)` / `iterate_*` | `GET /api/entities/{uei}/subawards/` | `Page<SubawardRecord>` / `PageStream<SubawardRecord>` |
| `list_entity_lcats(uei, opts)` / `iterate_*` | `GET /api/entities/{uei}/lcats/` | `Page<LcatRecord>` / `PageStream<LcatRecord>` |
| `get_entity_budget_flows(uei, opts)` / `iterate_entity_budget_flows(uei, opts)` | `GET /api/entities/{uei}/budget-flows/` | `Page<EntityBudgetFlow>` / `PageStream<EntityBudgetFlow>` |
| `get_entity_metrics(uei, months, period_grouping, opts)` | `GET /api/entities/{uei}/metrics/{months}/{period_grouping}/` | `MetricsResponse` |

Options: `ListEntitiesOptions`, `GetEntityOptions`, `EntitySubresourceOptions` (contracts, IDVs, OTAs, and OT IDVs, paged with `cursor`), `LcatSubresourceOptions` (`/lcats/`, paged with `page`), `ListSubawardsOptions` (`/subawards/`; the route has no `search`), `EntityBudgetFlowsOptions` (`get_entity_budget_flows`: pagination plus `fiscal_year`). `ListEntitiesOptions` exposes `cage` as an alias for `cage_code`; the server rejects a request that sets both. Budget flows are contract flows only: grant and assistance flows are not in that index.

### Vehicles (`vehicles.rs`, `vehicle_subresources.rs`)

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_vehicles(opts)` / `iterate_vehicles(opts)` | `GET /api/vehicles/` | `Page<VehicleRecord>` / `PageStream<VehicleRecord>` |
| `get_vehicle(uuid, opts)` | `GET /api/vehicles/{uuid}/` | `VehicleRecord` |
| `list_vehicle_awardees(uuid, opts)` / `iterate_*` | `GET /api/vehicles/{uuid}/awardees/` | `Page<VehicleAwardeeRecord>` / `PageStream<VehicleAwardeeRecord>` |
| `list_vehicle_orders(uuid, opts)` / `iterate_*` | `GET /api/vehicles/{uuid}/orders/` | `Page<ContractRecord>` / `PageStream<ContractRecord>` |

Options: `ListVehiclesOptions`, `GetVehicleOptions`, `ListVehicleAwardeesOptions` (adds `search`), `ListVehicleOrdersOptions` (adds `ordering` over `award_date`, the default, `obligated` and `total_contract_value`).

- The default vehicle shapes request `holder_count` (distinct companies holding one of the vehicle's IDVs) and `order_winner_count` (distinct companies that have won a task order under it). `awardee_count` is a deprecated alias of `order_winner_count`.
- The embedded solicitation accepts the opportunity attachment counts: `opportunity(meta(files_count,links_count))`.

### Opportunities, notices, forecasts, and grants (`opportunities.rs`)

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_opportunities(opts)` / `iterate_*` | `GET /api/opportunities/` | `Page<OpportunityRecord>` / `PageStream<OpportunityRecord>` |
| `get_opportunity(opportunity_id, opts)` | `GET /api/opportunities/{opportunity_id}/` | `OpportunityRecord` |
| `list_notices(opts)` / `iterate_*` | `GET /api/notices/` | `Page<NoticeRecord>` / `PageStream<NoticeRecord>` |
| `get_notice(notice_id, opts)` | `GET /api/notices/{notice_id}/` | `NoticeRecord` |
| `list_forecasts(opts)` / `iterate_*` | `GET /api/forecasts/` | `Page<ForecastRecord>` / `PageStream<ForecastRecord>` |
| `get_forecast(id, opts)` | `GET /api/forecasts/{id}/` | `ForecastRecord` |
| `list_grants(opts)` / `iterate_*` | `GET /api/grants/` | `Page<GrantRecord>` / `PageStream<GrantRecord>` |
| `get_grant(grant_id, opts)` | `GET /api/grants/{grant_id}/` | `GrantRecord` |

Options: `ListOpportunitiesOptions`, `ListNoticesOptions`, `ListForecastsOptions`, `ListGrantsOptions`; the opportunity and notice lists add `exact`. The singleton `get_*` methods take `GetOpportunityOptions`, `GetNoticeOptions`, `GetForecastOptions`, and `GetGrantOptions` (`shape`, `flat`, `flat_lists`, `joiner`). `ListGrantsOptions` exposes a typed `grant_id` filter; `ListNoticesOptions` has no `notice_id`, `department`, or `office`, because `/api/notices/` has no such filters (filter by organization with `agency`; fetch one notice with `get_notice`); `ListOpportunitiesOptions` adds `opportunity_id`; `ListForecastsOptions` adds `id`.

`ListOpportunitiesOptions` also takes `awarded` (`Option<bool>`) and `awardee_uei` (case-insensitive, `|` for several), Tango API 5.5.0. Both search every opportunity rather than only active ones, so set `active` too to narrow to open opportunities.

`domain` picks which listing to search; the API defaults to `"sam"` and returns a 400 for a value it doesn't accept.

**Award fields** (Tango API 5.5.0) are not in the default shape, so name them: `awarded`, `award_date`, `award_amount`, `awardee`, `awardee_uei`, `award_count`, `solicitation_opportunity_id` and `awards(opportunity_id,notice_id,award_number,award_date,award_amount,awardee,awardee_uei)`. `award_date`, `award_amount`, `awardee` and `awardee_uei` are filled only where SAM.gov posted an award notice, and `award_amount` is the amount SAM.gov published, which the API sends as text and the records decode into an `f64`. When an award posted as its own opportunity references its solicitation, its `solicitation_opportunity_id` points back, and the solicitation's `awards(...)` lists up to ten of the most recent linked awards (`award_count` is the full count). Notices accept `award_date`, `award_amount`, `awardee` and `awardee_uei`.

**Attachment counts** (Tango API 5.9.0): an attachment's `type` is `file` (a document attached to the notice; only files have extracted text) or `link` (a URL the notice lists). Opportunities carry `meta(attachments_count,files_count,links_count)` and notices `attachment_count`, `file_count` and `link_count`. The total still counts every attachment, so files plus links need not equal it, and the file and link counts are null until the record has been counted: **treat null as unknown, not zero**. No default shape names them.

**`attachments(extraction_status)`** (Tango API 5.11.0) reports `pending`, `extracting`, `completed`, `failed` or `unsupported` for each attachment on an opportunity or notice, which says why `extracted_text` is missing. It is available on every plan and returned only when named: `attachments(*)` does not carry it.

**There is no attachment-search method.** The API retired `/api/opportunities/attachment-search/` (it returns 404 for every query). `list_opportunities` with `search` matches attachment text and returns a `snippet` for the hit.

**eBuy rows.** The request's `domain` picks the listing: `sam` (the default), `ebuy`, or `sam,ebuy`. `domain=ebuy` needs eBuy access (a linked GSA Schedule contract): without it the API returns 403, and where eBuy isn't enabled it returns 400. Rows of the default SAM listing carry no `domain` key and follow `shape` as usual. The eBuy listing ignores `shape`: every eBuy row carries `domain: "ebuy"` and the fields `request_id`, `request_type`, `title`, `description`, `set_aside_type`, `contract_type`, `award_method`, `reference_number`, `buyer_name`, `buyer_department`, `buyer_agency`, `posted_at`, and `closes_at` (ISO 8601 datetimes), any of which can be null. In the combined `sam,ebuy` listing the SAM rows come first and are not shaped either: each carries `domain: "sam"` and the API's plain opportunity fields (`opportunity_id`, `title`, `office`, `response_deadline`, `sam_url`, and so on), with `notice_id` in place of `opportunity_id` on a notice that has no parent opportunity. Every row decodes as an `OpportunityRecord`, with the keys it does not model (`domain`, the eBuy fields, `notice_id`) in its `extra`; **`models::EbuyOpportunity::from_opportunity`** decodes an eBuy row into the typed `EbuyOpportunity` (`posted_at` and `closes_at` as `DateTime<Utc>`, and unrecognized keys in `extra`), returns `Ok(None)` for any row whose `domain` isn't `"ebuy"`, and returns an error only for an eBuy row with a wrongly typed field. A combined listing can send a null `count` when the total is unknown, which `Page` reports as that page's own row count, as it does for any list without a count. `Page::upstream_warnings` names any part of a combined listing the API couldn't include in that page.

### OTAs and OT IDVs (`otas.rs`)

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_otas(opts)` / `iterate_otas(opts)` | `GET /api/otas/` | `Page<OTARecord>` / `PageStream<OTARecord>` |
| `get_ota(key, opts)` | `GET /api/otas/{key}/` | `OTARecord` |
| `list_otidvs(opts)` / `iterate_otidvs(opts)` | `GET /api/otidvs/` | `Page<OTIDVRecord>` / `PageStream<OTIDVRecord>` |
| `get_otidv(key, opts)` | `GET /api/otidvs/{key}/` | `OTIDVRecord` |
| `list_otidv_awards(key, opts)` / `iterate_*` | `GET /api/otidvs/{key}/awards/` | `Page<OTARecord>` / `PageStream<OTARecord>` |

Options: `ListOTAsOptions`, `GetOTAOptions`, `ListOTIDVsOptions`, `GetOTIDVOptions`, `ListOTIDVAwardsOptions`. Like contracts and IDVs, each list options struct carries a `key` filter that accepts `|`-separated award keys.

### Subawards (`subawards.rs`)

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_subawards(opts)` / `iterate_subawards(opts)` | `GET /api/subawards/` | `Page<SubawardRecord>` / `PageStream<SubawardRecord>` |
| `get_subaward(key, opts)` | `GET /api/subawards/{key}/` | `SubawardRecord` |

Options: `ListSubawardsOptions` (list, and the contract and entity subaward sub-lists), `GetSubawardOptions` (`get_subaward`). **Note**: the server rejects `id` and `amount` in subaward shapes; use `SHAPE_SUBAWARDS_MINIMAL` or a custom shape that avoids them.

### Assistance awards (`assistance.rs`)

Federal financial-assistance awards from USAspending (Tango API 5.12.0), split into four endpoints by the GSDM assistance type of each award's latest action. All four take the same options, shapes and sub-routes.

| Group | Endpoint | Assistance types |
| ----- | -------- | ---------------- |
| grant | `/api/assistance/grants/` | `F001` grant, `F002` cooperative agreement |
| loan | `/api/assistance/loans/` | `F003` direct loan, `F004` loan guarantee |
| direct_payment | `/api/assistance/direct_payments/` | `F006`, `F007` direct payments |
| other | `/api/assistance/other/` | `F005` insurance, `F008`–`F010` |

| Method (grant shown; `loan`, `direct_payment`, `other` match) | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_assistance_grants(opts)` / `iterate_assistance_grants(opts)` | `GET /api/assistance/grants/` | `Page<AssistanceAwardRecord>` / `PageStream<AssistanceAwardRecord>` |
| `get_assistance_grant(key, opts)` | `GET /api/assistance/grants/{key}/` | `AssistanceAwardRecord` |
| `list_assistance_grant_transactions(key, opts)` / `iterate_*` | `GET /api/assistance/grants/{key}/transactions/` | **`Page<AssistanceTransaction>`** (typed) / `PageStream<AssistanceTransaction>` |
| `list_assistance_grant_listings(key, opts)` / `iterate_*` | `GET /api/assistance/grants/{key}/listings/` | **`Page<AssistanceAwardListing>`** (typed) / `PageStream<AssistanceAwardListing>` |
| `list_assistance_grant_subgrants(key, opts)` / `iterate_*` | `GET /api/assistance/grants/{key}/subgrants/` | `Page<SubgrantRecord>` / `PageStream<SubgrantRecord>` (see [Subgrants](#subgrants-subgrantsrs)) |

The plural list methods are `list_assistance_loans`, `list_assistance_direct_payments` and `list_assistance_other`; the rest follow the singular group name (`get_assistance_direct_payment`, `list_assistance_loan_listings`, `iterate_assistance_other`, …).

Options: `ListAssistanceAwardsOptions` (lists), `GetAssistanceAwardOptions` (`shape`, `flat`, `flat_lists`, `joiner`), `AssistanceSubresourceOptions` (`page`, `limit`). Shape: `SHAPE_ASSISTANCE_AWARDS_MINIMAL`, the API's default for list and detail.

Filters, each under the API's own name: `key`, `fain`, `uri`, `funding_opportunity_number`, `uei`, `recipient`, `awarding_agency`, `funding_agency`, `cfda_number`, `assistance_type`, `record_type`, `business_funds_indicator`, `disaster_emergency_fund_code`, `award_date` / `_gte` / `_lte`, `fiscal_year` / `_gte` / `_lte`, `pop_start_date_gte` / `_lte`, `pop_end_date_gte` / `_lte`, `pop_state`, `pop_country`, `pop_zip`, `obligated_gte` / `_lte`, `search`. Ordering: `award_date` (the default is `-award_date`), `obligated`, `pragmatic_obligations`. `exact` asks for a real `count`.

- **These are grant awards, not grant opportunities.** Money already obligated to a recipient is here; Grants.gov opportunities you can apply for are `list_grants`. An award's `funding_opportunity_number` names the opportunity it was made under, and the filter of that name finds every award made under one.
- **Compare money across groups with `pragmatic_obligations`.** It is the obligation for grants and payments and the subsidy cost for loans; a loan's `obligated` is not comparable to a grant's.
- **`cfda_number` matches the primary listing only.** An award funded under several programs carries the others on its `/listings/` sub-route.
- **The lists are cursor-paginated only**, so `ListAssistanceAwardsOptions` has no `page`; `iterate_*` follows the server's cursor. The sub-routes are page-numbered and take nothing else (no shape, filter or ordering): `/transactions/` defaults to 100 a page (max 500), `/listings/` to 10 (max 100).
- **A retired key still resolves.** A key from an award's `former_award_keys` serves the award that carries it now, on detail and sub-routes. An award whose latest action moves to another group moves endpoints with the same `key`, and its old URL 404s; a key that names no award in the group 404s on detail and returns an empty page on the sub-routes.
- **`recipient` is null on aggregate and PII-redacted records** (record types `1` and `3`). `assistance_type` decodes from the `{code, description}` expand or from the bare code the leaf form sends.

### Subgrants (`subgrants.rs`)

Subawards reported under financial-assistance awards. The lists answer 400 to a query param outside `ListSubgrantsOptions` (there is no `search`).

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_subgrants(opts)` / `iterate_subgrants(opts)` | `GET /api/assistance/subgrants/` | `Page<SubgrantRecord>` / `PageStream<SubgrantRecord>` |
| `get_subgrant(key, opts)` | `GET /api/assistance/subgrants/{key}/` | `SubgrantRecord` |
| `list_assistance_grant_subgrants(key, opts)` / `iterate_*` | `GET /api/assistance/grants/{key}/subgrants/` | `Page<SubgrantRecord>` / `PageStream<SubgrantRecord>` |
| `list_assistance_loan_subgrants(key, opts)` / `iterate_*` | `GET /api/assistance/loans/{key}/subgrants/` | `Page<SubgrantRecord>` / `PageStream<SubgrantRecord>` |
| `list_assistance_direct_payment_subgrants(key, opts)` / `iterate_*` | `GET /api/assistance/direct_payments/{key}/subgrants/` | `Page<SubgrantRecord>` / `PageStream<SubgrantRecord>` |
| `list_assistance_other_subgrants(key, opts)` / `iterate_*` | `GET /api/assistance/other/{key}/subgrants/` | `Page<SubgrantRecord>` / `PageStream<SubgrantRecord>` |
| `list_entity_subgrants(uei, opts)` / `iterate_*` | `GET /api/entities/{uei}/subgrants/` | `Page<SubgrantRecord>` / `PageStream<SubgrantRecord>` |

Options: `ListSubgrantsOptions` (`assistance_listing`, `award_key`, `fain`, `fiscal_year` / `_gte` / `_lte`, `include_retired`, `key`, `prime_assistance_group`, `prime_uei`, `recipient`, `sub_uei`, `ordering` over `last_modified_date`, plus paging and shaping), `GetSubgrantOptions`. Shape: `SHAPE_SUBGRANTS_MINIMAL`, the subgrant twin of `SHAPE_SUBAWARDS_MINIMAL`, on all seven.

- `get_subgrant` takes the report's UUID `key` and answers for a retired report too; the lists hide retired reports unless `include_retired = Some(true)`.
- On the per-award lists `{key}` is the assistance award key, and a retired award key still resolves. On `list_entity_subgrants` it is the subgrantee's UEI.

### Budget (`budget.rs`)

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_budget_accounts(opts)` / `iterate_budget_accounts(opts)` | `GET /api/budget/accounts/` | `Page<BudgetAccountRecord>` / `PageStream<BudgetAccountRecord>` |
| `get_budget_account(id, opts)` | `GET /api/budget/accounts/{id}/` | `BudgetAccountRecord` |
| `get_budget_account_quarters(id, opts)` / `iterate_budget_account_quarters(id, opts)` | `GET /api/budget/accounts/{id}/quarters/` | `Page<BudgetAccountQuarter>` / `PageStream<BudgetAccountQuarter>` |
| `get_budget_account_recipients(id, opts)` / `iterate_budget_account_recipients(id, opts)` | `GET /api/budget/accounts/{id}/recipients/` | `Page<BudgetAccountRecipient>` / `PageStream<BudgetAccountRecipient>` |

One row per federal account and fiscal year, covering the budget lifecycle (requested, enacted, apportioned, obligated, outlayed) with pre-computed ratios, trends and the contract / assistance breakdown.

Options: `ListBudgetAccountsOptions` (list), `GetBudgetAccountOptions` (`get_budget_account`), `BudgetAccountQuartersOptions` (pagination plus `tas`), `BudgetAccountRecipientsOptions` (pagination plus `funding_organization_id`). `SHAPE_BUDGET_ACCOUNTS_MINIMAL` mirrors the API's default shape.

- **The list endpoint rejects an unknown filter name** with a 400 and a did-you-mean, rather than silently returning the unfiltered page. Typed fields cover the identity filters (`federal_account_symbol`, `fiscal_year` and its range, `data_through_period` with its range and `data_through_period_isnull`, `agency_code`, `bureau_name`, `bureau_name_icontains`, `account_title`, `bea_category`, `on_off_budget`, `subfunction_code`, `account_category`), the comma-separated `__in` filters (`account_category_in`, `agency_code_in`, `bea_category_in`, `bureau_name_in`, `federal_account_symbol_in`, `fiscal_year_in`, `subfunction_code_in`), and an exact-match filter on each of the 26 numeric lifecycle and ratio fields (e.g. `enacted_ba`); their `__gte` / `__lte` ranges go through `extra`.
- **`data_through_period`** is in the default shape, right after `fiscal_year`: the File A fiscal period (1–12) the account-year's figures run through, so the latest fiscal year is partial until it reaches 12. It is null when the row has no File A data. It is `BudgetAccountRecord::data_through_period`, an `Option<i64>`.
- **`account_category`** is an open string, `budgetary` or `credit_financing` today. Credit financing accounts have null `enacted_ba` and are left out of organization budget totals. The default ordering is latest fiscal year first, then largest `enacted_ba`, with null `enacted_ba` last and `id` breaking ties.
- **`source_anomalies`** is in the default shape: a list of problems found in the source data behind the row, `[]` when the row is clean. It is `BudgetAccountRecord::source_anomalies`: `Some(vec![])` for a clean row, `None` when not in the shape. Each element names a `code` (an open string; `contract_exceeds_obligations`, `assistance_exceeds_obligations` and `contract_without_obligations` today), the `action` taken (`capped` changes the served value, `flagged` does not), the `reported_value` and `served_value`, and the `source` rows behind it. There is no filter on it.
- **`{id}` is the row's numeric `id`**, not the federal account symbol.
- **`quarters` covers FY2021 onward**; an earlier account-year returns an empty page.
- **`recipients` is contract flows only.** Each row carries the resolved `funding_office` and `recipient` plus a capped `contracts` list; a row that hits the cap sets `contracts_truncated`.
- **`agency`** (Tango API 5.3.0) takes a Tango agency name, abbreviation, code or organization key (e.g. `EPA`) and matches the account's resolved organization, including every sub-agency beneath it; `|` for several. A token that does not resolve falls back to an exact `agency_code` match. The `organization(...)` expand (`agency_code`, `agency_name`, `department_code`, `department_name`, `office_code`, `office_name`, `organization_id`) is accepted in shapes, as is `organization_id`; the default shape is unchanged.
- The `quarters` and `recipients` envelopes also carry `federal_account_symbol` and `fiscal_year`, which `Page` does not surface.

### GSA eLibrary (`gsa.rs`)

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_gsa_elibrary_contracts(opts)` / `iterate_*` | `GET /api/gsa_elibrary_contracts/` | `Page<GsaElibraryContractRecord>` / `PageStream<GsaElibraryContractRecord>` |
| `get_gsa_elibrary_contract(uuid, opts)` | `GET /api/gsa_elibrary_contracts/{uuid}/` | `GsaElibraryContractRecord` |

Options: `ListGsaElibraryContractsOptions`, `GetGsaElibraryContractOptions`.

The list returns only active contracts (still listed by GSA, with a current option period ending today or later) unless `ListGsaElibraryContractsOptions` sets `active` or `delisted`, either of which replaces that default. `get_gsa_elibrary_contract` returns a contract whatever its status.

### Protests (`protests.rs`)

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_protests(opts)` / `iterate_protests(opts)` | `GET /api/protests/` | `Page<ProtestRecord>` / `PageStream<ProtestRecord>` |
| `get_protest(case_id, opts)` | `GET /api/protests/{case_id}/` | `ProtestRecord` |

Records come from GAO, the U.S. Court of Federal Claims and the SBA Office of Hearings and Appeals. `source_system` is returned lowercase (`gao`, `cofc`, `sba_oha`) and `outcome` title-case (`Denied`, `Dismissed`, `Withdrawn`, `Sustained`; SBA OHA adds `Granted`, `Remanded`, `Reversed`, `Vacated`). Both filters are case-insensitive, but compare returned values in the API's casing. `naics_code` matches the NAICS code at issue in an SBA OHA size or NAICS appeal; GAO and COFC records carry none.

Options: `ListProtestsOptions`, `GetProtestOptions`. No `ordering` (server rejects it for this resource).

### Contract appeals (`contract_appeals.rs`)

Contract Disputes Act appeal decisions from the Civilian Board of Contract Appeals (CBCA) and the Armed Services Board of Contract Appeals (ASBCA).

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_contract_appeals(opts)` / `iterate_contract_appeals(opts)` | `GET /api/contract_appeals/` | `Page<ContractAppealRecord>` / `PageStream<ContractAppealRecord>` |
| `get_contract_appeal(uuid, opts)` | `GET /api/contract_appeals/{uuid}/` | `ContractAppealRecord` |

Options: `ListContractAppealsOptions`, `GetContractAppealOptions`. Shapes: `SHAPE_CONTRACT_APPEALS_MINIMAL` (list) and `SHAPE_CONTRACT_APPEALS_COMPREHENSIVE` (detail), which mirror the API's defaults.

Filters: `search`, `board` (`cbca` / `asbca`), `docket`, `appellant`, `judge`, `decision_type`, `decision_date_after` / `_before`, `listed`, `document_id`. Ordering: `decision_date` (the server's default is `-decision_date`), `appellant`, `first_listed_at`, `rank` — and `rank` is only meaningful alongside a non-empty `search`.

**These are not bid protests.** An appeal is a dispute under a contract already awarded — a claim, a termination, a delay, a defective specification — decided by a board rather than by GAO or the Court of Federal Claims. A company can appear in both corpora and nothing joins the two, so an appeals search is not a substitute for a [protests](#protests-protestsrs) search or the reverse.

**One decision can resolve several dockets.** `docket_numbers` is a list for that reason, and the `docket` filter matches any member of it. `docket_raw`, `decision_date_raw` and `decision_type_raw` are the board's own strings, kept beside the parsed values; `decision_date_repaired` flags a date reconstructed rather than parsed straight through.

**`listed` is shelf presence, not validity.** It says the decision is still on a current board listing page. A board rotating its listings does not vacate the decisions that fall off them.

**The decision body is `decision_text`, on an Enterprise plan.** Below Enterprise the key is **absent rather than null**, so `None` means "not served to this caller" and never "this decision has no text" — `text_status` and `text_char_count` describe the text at every plan. `SHAPE_CONTRACT_APPEALS_MINIMAL` deliberately does not name it, so a list page never pays for text most callers are not served.

### DIBBS (`dibbs.rs`)

Defense Logistics Agency solicitations and awards from DIBBS.

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_dibbs_rfqs(opts)` / `iterate_dibbs_rfqs(opts)` | `GET /api/dibbs/rfqs/` | `Page<DibbsRfqRecord>` / `PageStream<DibbsRfqRecord>` |
| `get_dibbs_rfq(uuid, opts)` | `GET /api/dibbs/rfqs/{uuid}/` | `DibbsRfqRecord` |
| `list_dibbs_rfps(opts)` / `iterate_dibbs_rfps(opts)` | `GET /api/dibbs/rfps/` | `Page<DibbsRfpRecord>` / `PageStream<DibbsRfpRecord>` |
| `get_dibbs_rfp(uuid, opts)` | `GET /api/dibbs/rfps/{uuid}/` | `DibbsRfpRecord` |
| `list_dibbs_awards(opts)` / `iterate_dibbs_awards(opts)` | `GET /api/dibbs/awards/` | `Page<DibbsAwardRecord>` / `PageStream<DibbsAwardRecord>` |
| `get_dibbs_award(uuid, opts)` | `GET /api/dibbs/awards/{uuid}/` | `DibbsAwardRecord` |

Options: `ListDibbsRfqsOptions`, `ListDibbsRfpsOptions`, `ListDibbsAwardsOptions`, `GetDibbsOptions`. Shapes: `SHAPE_DIBBS_RFQS_MINIMAL`, `SHAPE_DIBBS_RFPS_MINIMAL`, `SHAPE_DIBBS_AWARDS_MINIMAL`.

- **Open/closed is derived at query time** from `return_by_date` (RFQs) or `closes_date` (RFPs); there is no stored flag. Filter with `open`, which is `Option<bool>` so `Some(false)` reaches the server.
- **An award row is one line item, and `total_contract_price` is the order total repeated on every line.** Never sum it across rows; deduplicate on `award_number` + `delivery_order_number` first.
- `entity` matches only awards whose CAGE code resolved to a registered entity; `awardee_cage` reaches every award.

**An RFQ's solicitation document, on a Small plan or above.** Name the expands in `shape`; `SHAPE_DIBBS_RFQS_MINIMAL` names none of them.

| Expand | Field | What it holds |
| ------ | ----- | ------------- |
| `details(*)` | `details: Option<DibbsRfqDetails>` | Buyer, delivery, FOB, inspection, packaging and clause terms, plus `excerpt` (the solicitation's own lines without DLA boilerplate); null until the document is parsed |
| `approved_sources(*)` | `approved_sources: Option<Vec<DibbsRfqApprovedSources>>` | CAGE code, company name and part number of each approved source |
| `reference_drawings(*)` | `reference_drawings: Option<Vec<DibbsRfqReferenceDrawings>>` | CAGE code, drawing number and `BASIC`/`REFERENCE` kind of each cited drawing |
| `procurement_history(*)` | `procurement_history: Option<Vec<DibbsRfqProcurementHistory>>` | The NSN's prior awards, newest first: CAGE code, contract number, quantity and unit cost (decimal text), award date, surplus flag |
| `text(*)` | `text: Option<DibbsRfqText>` | The solicitation PDF's text: `char_count`, `page_count`, `extraction_status`, `extracted_at`, and on `get_dibbs_rfq` only, `extracted_text`; null until the PDF is extracted (Tango API 5.26.0) |

- **`extracted_text` is retrieve-only.** On `list_dibbs_rfqs`, `text(*)` returns the four counts and naming `text(extracted_text)` is a 400 (`Error::Validation`); bodies average about 68,000 characters. Fetch the body with `get_dibbs_rfq(uuid, …)` and `shape("uuid,text(*)")`.
- **Below Small the expands are left out, not refused.** The response carries the other fields and names the withheld ones in `meta.upgrade_hints.fields` (`Page::meta` on a list), so `None` means "not served" as well as "not parsed yet".
- **The four source filters need Small too**: `approved_source_cage_code`, `approved_part_number`, `reference_cage_code` and `prior_awardee_cage_code` on `ListDibbsRfqsOptions`, each taking `a|b` for several values. Below Small they return a 403 (`Error::Api`, whose body's `code()` is `tier_required`) (Tango API 5.25.0).

### GSA eBuy (`ebuy.rs`)

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_ebuy_requests(opts)` / `iterate_ebuy_requests(opts)` | `GET /api/ebuy/requests/` | `Page<EbuyRequestRecord>` / `PageStream<EbuyRequestRecord>` |
| `get_ebuy_request(rfq_id, opts)` | `GET /api/ebuy/requests/{rfq_id}/` | `EbuyRequestRecord` |
| `get_ebuy_attachment_url(rfq_id, doc_seq_num)` | `GET /api/ebuy/requests/{rfq_id}/attachments/{doc_seq_num}/download/` | `String` (the redirect target) |
| `get_ebuy_access()` | `GET /api/ebuy/access/` | **`EbuyAccess`** (typed) |

Options: `ListEbuyRequestsOptions` (`search`, `rfq_id`, `reference_number`, `request_type`, `status`, `sin`, `schedule`, `buyer_agency`, `agency`, `contract_number`, `issue_date_after` / `_before`, `close_date_after` / `_before`, `ordering` over `issue_date`, `close_date`, `last_seen` and `modified`), `GetEbuyRequestOptions`. Shapes: `SHAPE_EBUY_REQUESTS_MINIMAL` (list) and `SHAPE_EBUY_REQUESTS_COMPREHENSIVE` (detail), which mirror the API's defaults. Available from Tango API 5.1.0.

**Requires the Pro plan, and is scoped to your own GSA schedule contracts.** You see a request only while your account is linked to a contract it was posted under. With no linked contract the list is **empty rather than an error**, so call `get_ebuy_access` to tell "no access" from "no matches": it returns `enabled`, a `reason` (`tier_required` or `no_contract_grant`; `tier_required` wins when both apply) and your linked `contracts`. A request outside your scope 404s on lookup, the same as an unknown id. `contract_number` narrows to one of your own contracts; a contract you are not linked to returns nothing.

**`status` is frozen at the state it was last seen in.** Only currently-active requests are published, so a request that closes stops appearing rather than getting a final row: `Open` means "open the last time it was seen". Read `last_seen` for staleness. The contract number a request was posted under is never returned in any payload, and `buyer_agency_code` and some other buyer and contact fields are sparse on older requests.

**`get_ebuy_attachment_url` does not follow the redirect.** The API answers with a redirect to a presigned URL valid for about five minutes; the method returns that URL, so fetch it promptly. It runs on a client with redirects disabled (override it with the builder's `no_redirect_http_client` if your proxy or TLS setup must apply). An attachment with `is_link = true` has no stored document: the call returns `Error::ExternalLink { url, .. }` carrying the link. A document not yet captured returns `Error::NotFound`.

**The document text is `attachments(extracted_text)`** (API 5.9.1+). It must be **named** — neither the default shape nor `attachments(*)` carries it, and `SHAPE_EBUY_REQUESTS_MINIMAL` does not include it. Ask for it with a shape such as `rfq_id,attachments(doc_seq_num,doc_name,extracted_text)`. Its key is **absent rather than null** on an attachment with no text: a link, an empty scan, or a document not yet extracted.

### Federal Register (`federal_register.rs`)

Rules, proposed rules, notices and presidential documents published in the Federal Register since 1994 (Tango API 5.3.0).

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_federal_register_documents(opts)` / `iterate_federal_register_documents(opts)` | `GET /api/federal_register/` | `Page<FederalRegisterDocumentRecord>` / `PageStream<FederalRegisterDocumentRecord>` |
| `get_federal_register_document(uuid, opts)` | `GET /api/federal_register/{uuid}/` | `FederalRegisterDocumentRecord` |

Options: `ListFederalRegisterDocumentsOptions` (`search`, `document_number`, `r#type`, `agency`, `fr_agency`, `publication_date_after` / `_before`, `effective_on_after` / `_before`, `comments_close_on_after` / `_before`, `comments_open`, `cfr_title`, `cfr_part`, `significant`, `rin`, `executive_order_number`, and `ordering` over `publication_date`, `effective_on`, `comments_close_on`, `document_number` and `rank`), `GetFederalRegisterDocumentOptions`. Shapes: `SHAPE_FEDERAL_REGISTER_MINIMAL` and `SHAPE_FEDERAL_REGISTER_COMPREHENSIVE`, which mirror the API's list and detail defaults.

- **The detail route takes the `uuid`, not the `document_number`.** The Federal Register reused some document numbers before 2016, so a number is not unique on its own; look one up with `document_number` on the list, which matches every document carrying it.
- **`full_text` is detail-only and must be named.** It can run to several MB, so neither default shape includes it.
- `agency` is a Tango organization and matches a document when any agency it lists falls within it (a department includes its sub-agencies); `fr_agency` is the Federal Register's own agency slug, e.g. `environmental-protection-agency`.
- Each of a document's `agencies` is a `FederalRegisterAgency` (`id`, `name`, `raw_name`, `slug`, `url`, `json_url`, `parent_id`), as the Federal Register lists it; `cfr_references`, `dockets`, `regulation_id_number_info`, and `regulations_dot_gov_info` stay raw JSON.
- `comments_open = Some(true)` keeps documents whose comment period closes today or later and `Some(false)` those already closed; a document with no comment deadline matches neither. `cfr_part` requires `cfr_title`, and both must match the same CFR reference. `ordering = "rank"` requires a non-empty `search`.
- Documents published before 2008 are mostly typed `Uncategorized Document`.

### Award announcements (`award_announcements.rs`)

Federal award announcements from two sources, named on every row by `source` (Tango API 5.14.0), free at every tier.

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_award_announcements(opts)` / `iterate_award_announcements(opts)` | `GET /api/news/award_announcements/` | `Page<AwardAnnouncementRecord>` / `PageStream<AwardAnnouncementRecord>` |
| `get_award_announcement(uuid, opts)` | `GET /api/news/award_announcements/{uuid}/` | `AwardAnnouncementRecord` |

Options: `ListAwardAnnouncementsOptions` (`search`, `source`, `agency`, `component`, `published_date_after` / `_before`, `award_date_after` / `_before`, `amount_min`, `amount_max`, `piid`, `awardee`, `uei`, `action_type`, `announcement_type`, `civilian`, `small_business`, `is_modification`, `is_multiple_award`, `include_withdrawn`, and `ordering` over `published_date`, `amount` and `rank`), `GetAwardAnnouncementOptions`. Shapes: `SHAPE_AWARD_ANNOUNCEMENTS_MINIMAL` and `SHAPE_AWARD_ANNOUNCEMENTS_COMPREHENSIVE`, which mirror the API's list and detail defaults.

- **`source` says who wrote the row.** `official_release` rows are the awards of $7.5 million or more that the Department of War publishes in its daily contracts release, with the text as published. `makegov_generated` rows cover new civilian IDVs of $25 million or more and every new OTA and OT IDV: they are written by MakeGov from FPDS data with a language model and are **not government text**. A generated announcement is dropped when an official release covers the same award.
- **Withdrawn announcements are hidden from lists** unless `include_withdrawn = Some(true)`, and stay retrievable by `uuid`.
- **`text` must be named on a list.** It can run past 16,000 characters, so only the detail default carries it.
- The expands are `awardees(name,uei,location,small_business)` and `organization(organization_id,office_code,office_name,agency_code,agency_name,department_code,department_name)`, and `*` selects every key of either.
- `piid` takes a contract number as printed (`N00019-25-C-0070`) or bare (`N0001925C0070`); dashes and case are ignored. `awardee` is a case-insensitive substring match of at least three characters, and shorter values return a 400. `uei` matches only where one was resolved, since official releases print none.
- `small_business = Some(true)` keeps announcements with at least one small-business awardee and `Some(false)` those whose awardees are stated not to be small; generated announcements state neither, so they match neither. `component` is the release's section header as printed, compared case-insensitively, and generated announcements have none.
- `ordering = "rank"` requires a non-empty `search`, and a `search` with no `ordering` sorts by `-rank`. Otherwise the default is `-published_date`. Descending `published_date` and `amount` put rows with no value last.
- This endpoint pages by `page`, so `ListAwardAnnouncementsOptions` has no `cursor`.

### Exclusions (`exclusions.rs`)

SAM.gov exclusions: debarments, suspensions and other ineligibility records.

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_exclusions(opts)` / `iterate_exclusions(opts)` | `GET /api/exclusions/` | `Page<ExclusionRecord>` / `PageStream<ExclusionRecord>` |
| `get_exclusion(exclusion_key, opts)` | `GET /api/exclusions/{exclusion_key}/` | `ExclusionRecord` |

Options: `ListExclusionsOptions`, `GetExclusionOptions`. Shape: `SHAPE_EXCLUSIONS_MINIMAL`.

- **Whether an exclusion is in force is derived at query time**: not delisted, already activated, not yet terminated. Filter with `active` rather than trusting a stored flag.
- **`delisted` is not expiry.** It means SAM lifted or withdrew the record; a natural expiration leaves the record listed.
- Most exclusions are individuals and carry no UEI. `entity_uei` is set only when the record's UEI matches a registered entity.
- `primary_address` and `secondary_address` are an `ExclusionAddress` and `references` an `ExclusionReference`, keyed as SAM.gov sends them (`addressLine1`, `zipCodePlus4`, `exclusionName`) and read through snake_case fields (`address_line1`, `zip_code_plus4`, `exclusion_name`).
- **`agency`** (Tango API 5.3.0) scopes by the excluding agency: a Tango agency name, abbreviation, code or organization key, including every component of it; `|` for several. A token that does not resolve falls back to an exact `excluding_agency_code` match. The `organization(...)` expand (`agency_code`, `agency_name`, `department_code`, `department_name`, `office_code`, `office_name`, `organization_id`) is accepted in shapes, as is `organization_id`.

### SBIR and STTR (`sbir.rs`)

SBIR/STTR topics and DoD DSIP solicitation cycles.

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_sbir_topics(opts)` / `iterate_sbir_topics(opts)` | `GET /api/sbir/topics/` | `Page<SbirTopicRecord>` / `PageStream<SbirTopicRecord>` |
| `get_sbir_topic(topic_id, opts)` | `GET /api/sbir/topics/{topic_id}/` | `SbirTopicRecord` |
| `list_sbir_solicitations(opts)` / `iterate_sbir_solicitations(opts)` | `GET /api/sbir/solicitations/` | `Page<SbirSolicitationRecord>` / `PageStream<SbirSolicitationRecord>` |
| `get_sbir_solicitation(solicitation_id, opts)` | `GET /api/sbir/solicitations/{solicitation_id}/` | `SbirSolicitationRecord` |

Options: `ListSbirTopicsOptions`, `ListSbirSolicitationsOptions`, `GetSbirOptions`. Shapes: `SHAPE_SBIR_TOPICS_MINIMAL`, `SHAPE_SBIR_SOLICITATIONS_MINIMAL`.

- **`activity` is open/closed, derived at query time** from the close or end date. A topic with no close date and no parent solicitation to inherit one from is `unknown`.
- The topic `agency` filter is organization-resolved and rolls up the hierarchy (`HHS` includes NIH topics); a token that does not resolve falls back to a partial match on the raw agency text.
- `ListSbirTopicsOptions::cycle_name` filters topics by their exact DoD DSIP cycle (e.g. `DOD_SBIR_2026_P1_CBZ`, Tango API 5.3.1); only topics fed from DSIP carry one. `cycle_name` is also a topic field.
- The `organization(...)` expand (`agency_code`, `agency_name`, `department_code`, `department_name`, `office_code`, `office_name`, `organization_id`) is accepted in shapes on topics and solicitations.

### SLED: state and local (`sled.rs`) **Beta**

State, local and education procurement: solicitations that never appear on SAM.gov because they were never federal. Coverage is partial and grows one jurisdiction at a time.

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_sled_opportunities(opts)` / `iterate_sled_opportunities(opts)` | `GET /api/sled/opportunities/` | `Page<SledOpportunityRecord>` / `PageStream<SledOpportunityRecord>` |
| `get_sled_opportunity(id, opts)` | `GET /api/sled/opportunities/{opportunity_id}/` | `SledOpportunityRecord` |
| `list_sled_opportunity_revisions(id, opts)` / `iterate_sled_opportunity_revisions(id, opts)` | `GET /api/sled/opportunities/{opportunity_id}/revisions/` | `Page<SledRevision>` / `PageStream<SledRevision>` |
| `get_sled_coverage()` | `GET /api/sled/opportunities/coverage/` | `SledCoverage` |
| `list_sled_forecasts(opts)` / `iterate_sled_forecasts(opts)` | `GET /api/sled/forecasts/` | `Page<SledForecastRecord>` / `PageStream<SledForecastRecord>` |
| `get_sled_forecast(id, opts)` | `GET /api/sled/forecasts/{forecast_id}/` | `SledForecastRecord` |

Options: `ListSledOpportunitiesOptions`, `ListSledOpportunityRevisionsOptions`, `ListSledForecastsOptions`, `GetSledOptions`. Shapes: `SHAPE_SLED_OPPORTUNITIES_MINIMAL` / `_COMPREHENSIVE`, `SHAPE_SLED_FORECASTS_MINIMAL` / `_COMPREHENSIVE`. The revisions route is unshaped and page-numbered: its options are `page`, `limit`, `kind`, `source_declared`, `observed_after`, and `observed_before`. `ListSledOpportunitiesOptions::verbose` adds `description` and `contact` to each list row; `description` is otherwise detail-only because its longest values run past 120,000 characters.

**A revision's `changes` is a `SledRevisionChanges`**, one field per curated solicitation field that can move (`title`, `due_date`, `posted_date`, `description`, `source_status`, `files`, `category_codes`, `agency`, the three `contact_*` fields, and `solicitation_number`), each `None` unless it moved. A text field's change is a `SledTextChange` and a date's a `SledTimestampChange`, each a `from` and a `to`; `category_codes` is a `SledCodesChange` of code lists, and `files` a `SledFilesChange` of the paths `added`, `removed`, and `replaced`. A description past 500 characters is cut, so the description's `from` and `to` are each a `SledChangedText`: `truncated` holds the text, and `length` the full length when it was cut.

**This data does not join to the federal data.** No UEI, no PIID, no agency-hierarchy key and no NAICS/PSC crosswalk; the `organization(*)` expand here is three strings, not the federal 7-key office payload.

**Leaving both `status` and `active` unset returns open solicitations only.** Only about a fifth of the corpus is open, and a portal drops a closed solicitation rather than restating it, so the API defaults the list to `status=open`. Set `status` explicitly to page the whole corpus; `status = "open|unknown"` also reaches the standing rosters and dateless RFIs that `unknown` covers. `get_sled_opportunity` returns a solicitation whatever its status.

`list_sled_opportunities` deliberately does **not** synthesize `status=open` client-side: doing so would make `active = Some(false)` unreachable, since `active=false` is the complement of open rather than an independent value. `active`, `has_documents` and `source_declared` are `Option<bool>` for the same reason — `false` has to be distinguishable from unset.

**`status` is Tango's answer, not the portal's.** Derived from the portal's word, the delisting, the deadline and the clock, and refreshed every fifteen minutes. A solicitation the portal stopped listing before its deadline carries `delisted_at`, reads `status = "closed"` and `status_reason = "delisted"` (a portal's own closed, awarded or cancelled still takes precedence); both suggested opportunity shapes include `delisted_at`. The portal's own word is served as `source_status`, is frozen at last capture, and is **not** filterable — most of what it calls open already has a passed deadline.

**Category scheme tagging is mid-migration**, so `naics` matches only the small tagged share. Use `category_code` to match a code under any scheme, including the untagged pre-migration strings.

**`meta.attachment_count` can be lower than the length of `attachments`.** Some portals auto-generate a cover sheet alongside the real documents; it is listed and flagged `is_generated_summary` but excluded from the count and from `has_documents`. The count answers "does this record hold its solicitation package"; the array answers "what files exist".

**The document body is `attachments(extracted_text)`, on a Small plan or above** (API 4.25.1+). It must be **named** — no `SHAPE_SLED_*` constant includes it and `attachments(*)` does not carry it, because the API resolves the body only for a caller who asked. Its key is **absent rather than null** whenever the text is not being served: below Small (withheld and named in `meta.upgrade_hints`), on a contested document, or where it could not be resolved. A **contested document never returns text at any plan**, because its stored bytes disagree with what the record advertised. Searching document text and reading it are separate — `search` matches inside attachment text on every plan and returns no fragment of it.

`get_sled_coverage` takes no parameters and is neither shaped nor paginated. **Call it before treating a per-state count as market size** — a thin result for a state is at least as likely to be a portal Tango does not read as a quiet market, and every state row carries all five status buckets whether or not they have rows.

Forecasts carry **no liveness at all**: no deadline to have passed, so no `status`, no `active`, and no open-only default. `estimated_advertisement_date` is the start of the published quarter rather than a posting date, and `estimated_value(min,max,raw)` is parsed from a free-text award band — a band naming one number is a floor, so `max` is null.

### IT Dashboard (`itdashboard.rs`)

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_itdashboard(opts)` / `iterate_itdashboard(opts)` | `GET /api/itdashboard/` | `Page<ITDashboardInvestmentRecord>` / `PageStream<ITDashboardInvestmentRecord>` |
| `get_itdashboard(uii, opts)` | `GET /api/itdashboard/{uii}/` | `ITDashboardInvestmentRecord` |

Options: `ListItdashboardOptions`, `GetItdashboardOptions`. `previous_uii` finds the investment(s) that superseded a retired UII. `agency` (Tango API 5.3.0) matches the investment's resolved organization, including every sub-agency and office beneath it, falling back to a partial `agency_name` match.

Some filters are tier-gated by the server: `search`, `agency_name`, `agency` and `previous_uii` are available at every plan; `agency_code`, `type_of_investment` and the `updated_time` bounds need Pro; `cio_rating`, `cio_rating_max` and `performance_risk` need Business or above. A gated filter below its plan returns a 403.

### LCATs (`lcats.rs`)

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_lcats(opts)` / `iterate_lcats(opts)` | dispatched | `Page<LcatRecord>` / `PageStream<LcatRecord>` |

`ListLcatsOptions` requires exactly one of `uei` or `idv_key`. The method dispatches to `list_entity_lcats` / `list_idv_lcats` (or the iterate equivalents). Neither set → `Error::Validation`.

### Lookups (`lookups.rs`)

| Resource | List | Get | Record |
| -------- | ---- | --- | ------ |
| Organizations | `list_organizations` / `iterate_organizations` | `get_organization(key, opts)` | `OrganizationRecord` |
| NAICS | `list_naics` / `iterate_naics` | `get_naics(code, opts)` | `NaicsRecord` |
| PSC | `list_psc` / `iterate_psc` | `get_psc(code, opts)` | `PscRecord` |
| MAS SINs | `list_mas_sins` | `get_mas_sin(sin, opts)` | `MasSinRecord` |
| Assistance listings | `list_assistance_listings` | `get_assistance_listing(number, opts)` | `AssistanceListingRecord` |
| Business types | `list_business_types` | `get_business_type(code, opts)` | `BusinessTypeRecord` |
| Offices | `list_offices` | `get_office(code, opts)` | `OfficeRecord` |
| Departments | `list_departments` | `get_department(code, opts)` | `DepartmentRecord` |

Paths: `/api/organizations/`, `/api/naics/`, `/api/psc/`, `/api/mas_sins/`, `/api/assistance_listings/`, `/api/business_types/`, `/api/offices/`, `/api/departments/`. (The underscore/hyphen split is the server's; the SDK matches it.)

The `get_*` methods above take `GetOrganizationOptions`, `GetNaicsOptions`, `GetPscOptions`, `GetMasSinOptions`, `GetAssistanceListingOptions`, `GetBusinessTypeOptions`, `GetOfficeOptions`, and `GetDepartmentOptions` (`shape`, `flat`, `flat_lists`, `joiner`). Organizations send `SHAPE_ORGANIZATIONS_MINIMAL` by default; the other lookups send no default shape.

`ListOrganizationsOptions::type` takes several organization types (`DEPARTMENT`, `AGENCY`, `MAJOR COMMAND`, `SUB COMMAND`, `OFFICE`), each sent as its own `type=` key: `.r#type(["AGENCY", "OFFICE"])`. The API ignores a type it doesn't know, so a pipe-joined value matches nothing.

Options: `ListOrganizationsOptions`, `ListNaicsOptions`, `ListPscOptions` (`has_awards = Some(true)` keeps only codes with contract award history), `ListMasSinsOptions`, `ListAssistanceListingsOptions`, `ListBusinessTypesOptions`, `ListOfficesOptions`, `ListDepartmentsOptions`.

`search` works on organizations, NAICS, MAS SINs, and offices. `ListPscOptions`, `ListAssistanceListingsOptions`, `ListBusinessTypesOptions`, and `ListDepartmentsOptions` have no `search`: those endpoints don't read one. For departments, use `list_organizations` with `search` and `level = "1"`.

A department's `code` is an integer (`97` for DoD), returned as a JSON number; `get_department` takes it as a string (`"97"`), and `DepartmentRecord::code` holds it as one. An agency's own `code` is a string (`"9700"`), and its nested `department.code` is the department's code.

### Metrics (`metrics.rs`)

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `get_naics_metrics(code, months, period_grouping, opts)` | `GET /api/naics/{code}/metrics/{months}/{period_grouping}/` | `MetricsResponse` |
| `get_psc_metrics(code, months, period_grouping, opts)` | `GET /api/psc/{code}/metrics/{months}/{period_grouping}/` | `MetricsResponse` |
| `list_metrics(opts)` | dispatched | `MetricsResponse` |

Constants: `METRICS_OWNER_NAICS`, `METRICS_OWNER_PSC`, `METRICS_OWNER_ENTITY` for `ListMetricsOptions.owner_type`.

The three getters take an `Option<MetricsOptions>`, and `list_metrics` calls the NAICS, PSC, or entity windowed-metrics path (`/api/{naics|psc|entities}/{id}/metrics/{months}/{period_grouping}/`) based on `owner_type`. Both send the routes' three params: `fiscal_year(true)` buckets by federal fiscal year, `group_by([...])` breaks the metrics down by fields (sent comma-joined), and `rolling(true)` adds rolling averages (the API skips them when `group_by` is set). `None` sends none of them.

### Resolve and validate (`resolve_validate.rs`)

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `resolve(input)` | `POST /api/resolve/` | `ResolveResult` |
| `validate(input)` | `POST /api/validate/` | `ValidateResult` |

Inputs and outputs are typed (`ResolveInput`, `ResolveResult`, `ResolveCandidate`, `ResolveTargetType`; `ValidateInput`, `ValidateInputType`, `ValidateResult`). `resolve` validates `name` non-empty; `validate` validates `value` non-empty. `ValidateResult::result` is `valid`, `not_valid`, or `low_confidence` (solicitations only), and `errors` is a list of strings, sent only for a PIID.

### Webhooks API (`webhooks_api.rs`)

Webhook **endpoints**:

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_webhook_event_types()` | `GET /api/webhooks/event-types/` | `WebhookEventTypesResponse` |
| `list_webhook_endpoints(opts)` / `iterate_webhook_endpoints(opts)` | `GET /api/webhooks/endpoints/` | `Page<WebhookEndpoint>` / `PageStream<WebhookEndpoint>` |
| `get_webhook_endpoint(id)` | `GET /api/webhooks/endpoints/{id}/` | `WebhookEndpoint` |
| `create_webhook_endpoint(input)` | `POST /api/webhooks/endpoints/` | `WebhookEndpoint` |
| `update_webhook_endpoint(id, input)` | `PATCH /api/webhooks/endpoints/{id}/` | `WebhookEndpoint` |
| `rotate_webhook_endpoint_secret(id, input)` | `POST /api/webhooks/endpoints/{id}/rotate-secret/` | `WebhookEndpoint` |
| `delete_webhook_endpoint(id)` | `DELETE /api/webhooks/endpoints/{id}/` | `()` |
| `test_webhook_endpoint(endpoint_id)` | `POST /api/webhooks/endpoints/test-delivery/` | `WebhookTestDeliveryResult` |
| `get_webhook_sample_payload(event_type)` | `GET /api/webhooks/endpoints/sample-payload/` | `WebhookSamplePayloadResponse` |

Webhook **alerts** (filter-based subscriptions):

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_webhook_alerts(opts)` / `iterate_webhook_alerts(opts)` | `GET /api/webhooks/alerts/` | `Page<WebhookAlert>` / `PageStream<WebhookAlert>` |
| `get_webhook_alert(id)` | `GET /api/webhooks/alerts/{id}/` | `WebhookAlert` |
| `create_webhook_alert(input)` | `POST /api/webhooks/alerts/` | `WebhookAlert` |
| `update_webhook_alert(id, input)` | `PATCH /api/webhooks/alerts/{id}/` | `WebhookAlert` |
| `delete_webhook_alert(id)` | `DELETE /api/webhooks/alerts/{id}/` | `()` |

Options: `ListWebhookEndpointsOptions` (`page`, `limit`) and `ListWebhookAlertsOptions` (`page`, `page_size`: the alerts route reads `page_size`, not `limit`, and caps it by plan). Build an endpoint body with `WebhookEndpointCreateInput::new(name, callback_url)`; neither endpoint body has `event_types`, since the API keeps no per-endpoint event list (alerts choose what an endpoint receives). Build a rotation body with `WebhookEndpointRotateSecretInput::with_overlap_hours(n)`, or `default()` for the server's 24 hours. Only create and rotate return `secret`; every endpoint response carries `previous_secret_expires_at`, set while a rotated-out secret still signs deliveries.

Client-side validations (return `Error::Validation` before any HTTP call):
- `create_webhook_endpoint`: `name` non-empty, `callback_url` non-empty
- `create_webhook_alert`: `name` non-empty, `query_type` non-empty (singular!), `filters` non-empty
- `rotate_webhook_endpoint_secret`: `overlap_hours` at most 168
- All `get_*`, `update_*`, `delete_*`, `test_webhook_endpoint`, `rotate_webhook_endpoint_secret`: `id` non-empty

For HMAC-SHA256 signing/verification on incoming deliveries, use the separate [`makegov-tango-webhooks`](https://docs.rs/makegov-tango-webhooks) crate. See [`WEBHOOKS.md`](WEBHOOKS.md).

### Meta (`meta.rs`)

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `get_version()` | `GET /api/version/` | `VersionInfo` |
| `list_api_keys()` | `GET /api/api-keys/` | `Vec<ApiKey>` (a bare array, not paginated) |

## Observability (on `Client`)

| Method | Returns | Notes |
| ------ | ------- | ----- |
| `client.base_url()` | `&str` | Resolved base URL. |
| `client.rate_limit_info()` | `Option<RateLimitInfo>` | Snapshot of `X-RateLimit-*` and `Retry-After` from the last response. |
| `client.last_response_headers()` | `Option<HeaderMap>` | Full response headers from the last completed request. |

## See also

- [`SHAPES.md`](SHAPES.md) — the full grammar, the default shape each method sends, and the 42 `SHAPE_*` preset constants.
- [`WEBHOOKS.md`](WEBHOOKS.md) — signing, verification, middleware, CRUD.
- [`CLIENT.md`](CLIENT.md) — builder options, env vars, retry semantics, error model.
- [`ARCHITECTURE.md`](ARCHITECTURE.md) — design walk-through.
