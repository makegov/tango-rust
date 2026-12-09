# Response shaping

Dynamic response shaping is the Tango API's signature feature: instead of always receiving every field on a resource, you tell the server exactly which fields you want, and it returns only those. Payloads stay small, responses stay fast, and the SDK doesn't have to chase schema drift.

This guide covers the shape grammar, the default shape each method sends, the 42 built-in `SHAPE_*` constants, the `flat` / `flat_lists` / `joiner` modifiers, and the trade-offs to think about when picking a shape.

## What is a shape?

A shape is a comma-separated list of fields to return. The simplest shape is a flat field list:

```text
key,piid,award_date
```

You can nest fields with `parent(child1, child2)`:

```text
key,piid,recipient(display_name,uei),total_contract_value
```

You can request every field at a given level with `*`:

```text
key,piid,recipient(*)
```

You can alias fields with `::`:

```text
recipient::vendor(display_name,uei)
```

The grammar (informally):

```text
shape       := field_list
field_list  := field ("," field)*
field       := field_name [alias] [nested]
field_name  := identifier | "*"
alias       := "::" identifier
nested      := "(" field_list ")"
identifier  := [a-zA-Z_][a-zA-Z0-9_]*
```

The SDK doesn't parse or validate shape strings client-side — it passes the value through as the `shape` query parameter. The server returns `400` with a parse error in the body if the shape is malformed; that surfaces as `Error::Validation { message, .. }`.

## Using a shape

Every list and get options builder has a `.shape(...)` setter:

```rust
use tango::{Client, ListContractsOptions};
# async fn run() -> tango::Result<()> {
# let client = Client::builder().api_key("x").build()?;
let page = client.list_contracts(
    ListContractsOptions::builder()
        .shape("key,piid,award_date,recipient(display_name)")
        .limit(25u32)
        .awarding_agency("9700")
        .build(),
).await?;
# Ok(()) }
```

For convenience, the SDK ships 42 preset constants. Use them when you don't need a custom selector:

```rust
use tango::{Client, ListContractsOptions, SHAPE_CONTRACTS_MINIMAL};
# async fn run() -> tango::Result<()> {
# let client = Client::builder().api_key("x").build()?;
let page = client.list_contracts(
    ListContractsOptions::builder().shape(SHAPE_CONTRACTS_MINIMAL).build(),
).await?;
# Ok(()) }
```

## Default shapes

When you leave `shape` unset, the method sends its route's MINIMAL preset, the same default tango-python, tango-node, and tango-go send, so the call returns the preset's fields rather than the API's own (usually wider) default. The table below names the preset each method sends. Routes with no preset (agencies, the lookups other than organizations, LCATs, transactions, and the assistance transactions and listings sub-routes) send no shape.

Sending the preset is the default. To have every call that names no shape send none instead, so the API applies its own default, build the client with `DefaultShapeMode::ApiDefault`:

```rust
use tango::{Client, DefaultShapeMode};
# fn run() -> tango::Result<()> {
let client = Client::builder()
    .api_key("your-api-key")
    .default_shape_mode(DefaultShapeMode::ApiDefault)
    .build()?;
# Ok(()) }
```

`DefaultShapeMode::Minimal` is the default. The mode applies to every shaped list, `iterate_*`, and `get_*`, and only when the call names no shape. A call's own `shape` overrides it:

| The call passes | `DefaultShapeMode::Minimal` (default) | `DefaultShapeMode::ApiDefault` |
| --- | --- | --- |
| no `shape` | the route's preset, from the table below | no `shape`: the API's default |
| `.shape("key,piid")` | `key,piid` | `key,piid` |
| `.shape("")` | no `shape`: the API's default | no `shape`: the API's default |

The response decodes into the same typed record in either mode; a field the shape leaves out is `None`.

## Shape preset constants

All 43 constants live in `shapes.rs` and are re-exported at the crate root; `SHAPE_SLED_REVISIONS_MINIMAL` is deprecated. They mirror the `ShapeConfig.*` values in `tango-python`: same names, same field selectors, same intent.

| Constant | Sent by default on | Notes |
| -------- | ------------ | ----- |
| `SHAPE_CONTRACTS_MINIMAL` | `list_contracts`, `get_contract`, `list_agency_awarding_contracts`, `list_agency_funding_contracts`, `list_entity_contracts`, `list_idv_awards`, `list_otidv_awards` | key, piid, award_date, recipient (name), description, total_contract_value |
| `SHAPE_ENTITIES_MINIMAL` | `list_entities` | uei, legal_business_name, cage_code, business_types |
| `SHAPE_ENTITIES_COMPREHENSIVE` | `get_entity` | UEI + names + NAICS/PSC + addresses + federal_obligations + congressional district |
| `SHAPE_FORECASTS_MINIMAL` | `list_forecasts`, `get_forecast` | id, title, anticipated_award_date, fiscal_year, naics_code, status |
| `SHAPE_OPPORTUNITIES_MINIMAL` | `list_opportunities`, `get_opportunity` | opportunity_id, title, solicitation_number, response_deadline, active |
| `SHAPE_NOTICES_MINIMAL` | `list_notices`, `get_notice` | notice_id, title, solicitation_number, posted_date |
| `SHAPE_PROTESTS_MINIMAL` | `list_protests`, `get_protest` | case_id, case_number, title, source_system, outcome, filed_date |
| `SHAPE_GRANTS_MINIMAL` | `list_grants`, `get_grant` | grant_id, opportunity_number, title, status(*), agency_code |
| `SHAPE_IDVS_MINIMAL` | `list_idvs`, `list_entity_idvs`, `list_idv_child_idvs` | key, piid, award_date, recipient(name,uei), description, totals, idv_type |
| `SHAPE_IDVS_COMPREHENSIVE` | `get_idv` | all the above + period_of_performance, awarding/funding office, transactions, parent award |
| `SHAPE_VEHICLES_MINIMAL` | `list_vehicles` | uuid + solicitation + program + counts + obligations |
| `SHAPE_VEHICLES_COMPREHENSIVE` | `get_vehicle` | the above + agency_id + naics/psc + metrics |
| `SHAPE_VEHICLE_AWARDEES_MINIMAL` | `list_vehicle_awardees` | per-awardee summary across orders |
| `SHAPE_VEHICLE_ORDERS_MINIMAL` | `list_vehicle_orders` | per-order summary |
| `SHAPE_ORGANIZATIONS_MINIMAL` | `list_organizations`, `get_organization` | key, fh_key, name, level, type, short_name |
| `SHAPE_OTAS_MINIMAL` | `list_otas`, `get_ota`, `list_entity_otas` | OTA awards (mirror of contracts minimal) |
| `SHAPE_OTIDVS_MINIMAL` | `list_otidvs`, `get_otidv`, `list_entity_otidvs` | OTA IDVs |
| `SHAPE_SUBAWARDS_MINIMAL` | `list_subawards`, `get_subaward`, `list_contract_subawards`, `list_entity_subawards` | award_key + prime/sub recipient (id and amount NOT allowed) |
| `SHAPE_SUBGRANTS_MINIMAL` | `list_subgrants`, `get_subgrant`, and the per-award and per-entity subgrant lists | award_key + prime and subgrant recipient (uei, display_name): the subgrant twin of `SHAPE_SUBAWARDS_MINIMAL` |
| `SHAPE_GSA_ELIBRARY_CONTRACTS_MINIMAL` | `list_gsa_elibrary_contracts`, `get_gsa_elibrary_contract` | uuid + contract_number + schedule + recipient + idv |
| `SHAPE_ITDASHBOARD_INVESTMENTS_MINIMAL` | `list_itdashboard` | matches `INVESTMENT_LIST_DEFAULT_SHAPE` server-side |
| `SHAPE_ITDASHBOARD_INVESTMENTS_COMPREHENSIVE` | `get_itdashboard` | matches `INVESTMENT_RETRIEVE_DEFAULT_SHAPE` server-side |
| `SHAPE_CONTRACT_APPEALS_MINIMAL` | `list_contract_appeals` | uuid, board, dockets, decision date, appellant, judge, decision type, url: the API's list default (never `decision_text`) |
| `SHAPE_CONTRACT_APPEALS_COMPREHENSIVE` | `get_contract_appeal` | the API's detail default: the list fields + raw docket and date strings, docket source, listing year, first listed, `listed`, text status and character count (never `decision_text`) |
| `SHAPE_SLED_OPPORTUNITIES_MINIMAL` | `list_sled_opportunities` | solicitation identity, jurisdiction, status, dates, source URL |
| `SHAPE_SLED_OPPORTUNITIES_COMPREHENSIVE` | `get_sled_opportunity` | the above + description, contact, attachments metadata |
| `SHAPE_SLED_REVISIONS_MINIMAL` | none (deprecated: the revisions route is unshaped) | observed_at, sequence, kind, changed_fields, source_declared |
| `SHAPE_SLED_FORECASTS_MINIMAL` | `list_sled_forecasts` | forecast identity, agency, advertisement estimate, value band |
| `SHAPE_SLED_FORECASTS_COMPREHENSIVE` | `get_sled_forecast` | the above + description, organization, contact |
| `SHAPE_BUDGET_ACCOUNTS_MINIMAL` | `list_budget_accounts`, `get_budget_account` | the API's default: identity (including `data_through_period` and `account_category`) + lifecycle dollars + attribution status + capped ratios + `source_anomalies` |
| `SHAPE_FEDERAL_REGISTER_MINIMAL` | `list_federal_register_documents` | the API's default: uuid, document number, publication date, type, title, abstract, action, agencies, CFR references, citation, significance, comment and effective dates, links |
| `SHAPE_FEDERAL_REGISTER_COMPREHENSIVE` | `get_federal_register_document` | the API's detail default: the above + dates, pages, dockets, RINs, topics, corrections, presidential document numbers, comment and text URLs (never `full_text`, which can run to several MB and must be named) |
| `SHAPE_AWARD_ANNOUNCEMENTS_MINIMAL` | `list_award_announcements` | the API's default: uuid, source, publication and award dates, title, amount, value kind, action and announcement types, awardee count, PIIDs, modification, multiple-award and withdrawn flags, `awardees(*)` (never `text`, which can run past 16,000 characters and must be named) |
| `SHAPE_AWARD_ANNOUNCEMENTS_COMPREHENSIVE` | `get_award_announcement` | the API's detail default: the above + `text`, source record id, obligated at award, award kind, award UUIDs, civilian flag, component, contracting activity, corrections, `awardees(*)`, `organization(*)` |
| `SHAPE_EBUY_REQUESTS_MINIMAL` | `list_ebuy_requests` | the API's default: request identity, schedule/SIN, frozen status, buyer, dates, attachment and link counts, last_seen (never the attachment text: name `attachments(extracted_text)`, which `attachments(*)` does not carry and which is absent on an attachment with no text) |
| `SHAPE_EBUY_REQUESTS_COMPREHENSIVE` | `get_ebuy_request` | the API's detail default: the list fields + description, buyer and contracting-officer contacts, dates, amendments, line items, addresses, `organization(*)`, named attachment fields (never `extracted_text`) |
| `SHAPE_ASSISTANCE_AWARDS_MINIMAL` | `list_assistance_*` / `get_assistance_*` | the API's default for list and detail: key, FAIN/URI, award date, fiscal year, assistance type, record type, CFDA number + listing, title, obligation and loan amounts, awarding/funding office, recipient, place and period of performance |
| `SHAPE_DIBBS_RFQS_MINIMAL` | `list_dibbs_rfqs`, `get_dibbs_rfq` | uuid, solicitation, NSN, part number, nomenclature, quantity, dates, is_open |
| `SHAPE_DIBBS_RFPS_MINIMAL` | `list_dibbs_rfps`, `get_dibbs_rfp` | uuid, solicitation, NSN, part number, nomenclature, dates, is_open |
| `SHAPE_DIBBS_AWARDS_MINIMAL` | `list_dibbs_awards`, `get_dibbs_award` | uuid, award number, solicitation, NSN, part, awardee CAGE, award date, order total |
| `SHAPE_EXCLUSIONS_MINIMAL` | `list_exclusions`, `get_exclusion` | exclusion_key, names, UEI, classification, type, excluding agency, dates, is_currently_excluded |
| `SHAPE_SBIR_TOPICS_MINIMAL` | `list_sbir_topics`, `get_sbir_topic` | topic identity, agency, activity, year, solicitation, open/close dates |
| `SHAPE_SBIR_SOLICITATIONS_MINIMAL` | `list_sbir_solicitations`, `get_sbir_solicitation` | solicitation identity, program, activity, cycle, status, year, dates |

## `flat` and `flat_lists` modifiers

By default, nested objects come back nested. Set `flat=true` to collapse them into dot-separated keys at the top level:

```rust
# use tango::{Client, ListContractsOptions};
# async fn run() -> tango::Result<()> {
# let client = Client::builder().api_key("x").build()?;
let page = client.list_contracts(
    ListContractsOptions::builder()
        .shape("recipient(display_name,uei)")
        .flat(true)
        .build(),
).await?;
// Each record looks like:
//   { "recipient.display_name": "...", "recipient.uei": "..." }
// instead of:
//   { "recipient": { "display_name": "...", "uei": "..." } }
# Ok(()) }
```

With `flat=false` (default), arrays of nested objects come back as arrays. With both `flat=true` AND `flat_lists=true`, those arrays are spread into numbered keys:

```text
"period_of_performance.0.start_date": "...",
"period_of_performance.0.end_date": "...",
"period_of_performance.1.start_date": "...",
...
```

`joiner` changes the separator between flattened keys (the API defaults to `.`); the SDK sends it only together with `flat`.

Most callers want `flat=false`. The `flat` family exists for spreadsheet exporters and downstream systems that can't handle JSON nesting.

## Custom shapes

The presets are starting points. Roll your own when the use case warrants:

```rust
use tango::{Client, ListContractsOptions};
# async fn run() -> tango::Result<()> {
# let client = Client::builder().api_key("x").build()?;
// Just the keys you'll use, no more.
let page = client.list_contracts(
    ListContractsOptions::builder()
        .shape("piid,obligated,recipient(uei),awarding_agency(name)")
        .build(),
).await?;
# Ok(()) }
```

The narrower the shape, the smaller the payload and the faster the response. For very wide-fanout endpoints (e.g. `list_entities`), shaving an unused field can shave a noticeable percentage of latency.

## Trade-offs

- **Wider shapes** are easier to start with — you don't have to think about which fields you need. But payloads grow quickly, particularly when you ask for nested aggregates (`federal_obligations(*)`, `metrics(*)`, etc.).
- **Narrower shapes** are leaner over the wire but bake in a dependency on the field list you chose. If the server adds a new field you'd want, you have to update the shape.
- **Typed records** (`ContractRecord`, `EntityRecord`, `AgencyRecord`, …) accept any shape: every field the shape vocabulary allows has a named, optional slot, a field the shape leaves out is `None`, and an unknown key or a custom alias (`key::id`) lands in `extra`, so a shape change doesn't break the deserialization.

Pick the narrowest shape that gives you everything you need today, and revisit when the API surface grows.
