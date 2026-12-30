<!-- markdownlint-disable MD024 MD013 -->
# Changelog

All notable changes to the `makegov-tango` and `makegov-tango-webhooks` crates are documented here.

This project follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [3.3.1] — 2026-12-30

### Fixed

- **An id or code that contains `/`, or is `.` or `..`, is refused before a request goes out**: a method that puts one in the path now returns `Error::Validation`. No id the API accepts contains a slash.

## [3.3.0] — 2026-12-29

### Added

- **DIBBS RFQ source and prior-awardee filters (Tango API 5.25.0)**: `ListDibbsRfqsOptions` gains `approved_source_cage_code`, `approved_part_number`, `reference_cage_code` and `prior_awardee_cage_code`, each taking `a|b` for several values. They need a Small plan or above; below it the API returns 403 `tier_required`.

### Changed

- **The DIBBS RFQ expands are documented**: the `details`, `approved_sources`, `reference_drawings`, `procurement_history` and `text` expands on `DibbsRfqRecord`, and each field of their records, now say what they hold and that they are served on a Small plan or above. `text.extracted_text`, the full text of the solicitation PDF, comes only from `get_dibbs_rfq`; on `list_dibbs_rfqs`, `text(*)` returns the counts and naming `extracted_text` is a 400.

### Fixed

- **DIBBS RFQ `purchase_request` docs**: the field is part of the row's natural key, not its second half, because one purchase request can carry several items.

## [3.2.0] — 2026-12-23

### Added

- **DIBBS RFQ expands are typed**: `DibbsRfqRecord` gains `details` (`DibbsRfqDetails`), `text` (`DibbsRfqText`), `approved_sources` (`Vec<DibbsRfqApprovedSources>`), `procurement_history` (`Vec<DibbsRfqProcurementHistory>`), and `reference_drawings` (`Vec<DibbsRfqReferenceDrawings>`), typed from the API's 5.29.0 filter/shape contract. A procurement-history entry's `quantity` and `unit_cost` are decimal text (`Option<String>`), which a JSON number decodes into too, so `DibbsRfqRecord` keeps `Eq`.
- **Opportunity and notice deadline fields**: `OpportunityRecord` and `NoticeRecord` gain `deadline_suspect`, `deadline_suspect_reason`, `naics_source`, and `response_timezone`.
- **eBuy CUI fields**: `EbuyRequestRecord` gains `contains_cui` (`Option<bool>`), and the `attachments` expand (`EbuyAttachment`) gains `cui_marking` and `cui_status`.
- **Vehicle name on contracts**: the contract `vehicle` expand (`VehicleSummary`) gains `name` and `program_acronym`.

### Fixed

- **eBuy presets carry the CUI fields**: `SHAPE_EBUY_REQUESTS_MINIMAL` and `SHAPE_EBUY_REQUESTS_COMPREHENSIVE` now request `contains_cui`, and the comprehensive preset's `attachments(...)` list names `cui_status` and `cui_marking`, matching the API's default shapes, so a call with no `shape` no longer reads those fields as empty.
- **IT Dashboard presets carry the organization**: `SHAPE_ITDASHBOARD_INVESTMENTS_MINIMAL` and `SHAPE_ITDASHBOARD_INVESTMENTS_COMPREHENSIVE` now end with `organization(*)`, matching the API's default list and detail shapes they mirror, so a call with no `shape` reads `organization`.

## [3.1.0] — 2026-12-23

### Added

- **eLibrary contract status fields**: `GsaElibraryContractRecord` and the `gsa_elibrary` expand (`IDVGsaElibrary`) gain `active`, `listed`, `delisted_on`, and `current_option_period_end_date` (Tango API 5.27.0), and `SHAPE_GSA_ELIBRARY_CONTRACTS_MINIMAL` requests all four.
- **`active` and `delisted` filters on `ListGsaElibraryContractsOptions`**: `Option<bool>` filters on contract status.

### Changed

- **`list_gsa_elibrary_contracts` and `iterate_gsa_elibrary_contracts` return only active contracts by default**: the API now hides contracts GSA has delisted or whose current option period has ended; set `active` or `delisted` to replace that default. `get_gsa_elibrary_contract` still returns any contract by uuid.

### Internal / Infra

- **`cargo xtask models` reads response field types from the API contract**: a field's published type (`field_types`) and an expand's `many` now outrank the Django introspection and name rules, which stay the fallback for `unknown` types and older contracts. `docs/ARCHITECTURE.md` lists the mapping.
- **Docs, code comments, and the docs-dispatch workflow's comments and step names are reworded for clarity.**

## [3.0.0] — 2026-12-16

### Added

- **`makegov-tango-webhooks`:** **Timestamped signature verification** for the `X-Tango-Webhook-Signature: t=<unix>,v1=<hex>` header (Tango API 5.22.0). `Verifier` checks a delivery against one or more secrets, rejects a `t` more than `DEFAULT_TOLERANCE_SECS` (300) from the clock (a zero tolerance is an `InvalidTolerance` error when it's set), accepts any matching `v1` so a receiver keeps verifying across a secret rotation, and reports a distinct `VerifyError` for each failure. Also `verify_signature`, `VerifyOptions`, `compute_signature`, `generate_signature_header`, `parse_signature_header`, `SignatureScheme`, and the `TIMESTAMPED_SIGNATURE_HEADER` and `LEGACY_SIGNATURE_HEADER` constants.
- **`makegov-tango`:** **`rotate_webhook_endpoint_secret`** calls `POST /api/webhooks/endpoints/{id}/rotate-secret/` with a `WebhookEndpointRotateSecretInput` (`overlap_hours`, 0 to 168, server default 24) and returns the endpoint with its new `secret`.
- **`makegov-tango`:** **`WebhookEndpoint::previous_secret_expires_at`**, set while a rotated-out secret still signs deliveries, and **`WebhookSamplePayloadResponse::legacy_signature_header`**.

### Changed

- **`makegov-tango`:** **`WebhookEndpoint::secret` is `None` on list, get, and update**, since the API returns it only from create and rotate.

### Breaking

- **All crates:** **The version jumps from 0.5.1 to 3.0.0**, skipping 1.x and 2.x so the major version matches the other Tango SDKs. A dependent pinned to `"0.5"` won't pick it up; change the requirement to `"3"`. From 3.0.0 on, a breaking change bumps the major version.
- **`makegov-tango-webhooks`:** **`verify_request` requires `X-Tango-Webhook-Signature`** and no longer reads `X-Tango-Signature`, so a receiver upgraded before Tango sends the new header rejects every delivery. `Verifier::verify_request` with `allow_legacy_signature(true)` falls back to the legacy header, only when the new one is absent.

### Deprecated

- **`makegov-tango-webhooks`:** **`verify`, `generate`, `parse`, `SIGNATURE_HEADER`, and `SIGNATURE_PREFIX`**, which cover the body-only `X-Tango-Signature` header: it has no timestamp, so a captured delivery verifies forever, and no overlap window after a rotation. `SIGNATURE_HEADER` still names `"X-Tango-Signature"`; verify `TIMESTAMPED_SIGNATURE_HEADER` with `Verifier` instead. Tango stops sending the header in API v6.1.0 (January 2027).

## [0.5.1] — 2026-12-11

### Added

- **`makegov-tango-derive`:** **A README on its crates.io page**, saying it's an internal part of `makegov-tango` that you don't need to depend on, and pointing to `makegov-tango` instead.

## [0.5.0] — 2026-12-11

### `makegov-tango`

#### Added

- **Opportunities `domain` filter.** `ListOpportunitiesOptions` gains `domain`, which picks which listing to search. The API defaults to `"sam"` and returns a 400 for a value it doesn't accept. `None` by default, so existing calls send the same request.
- **`Page::upstream_warnings`**: the parts of a combined listing the API couldn't include in that page, such as `ebuy: unavailable`, read from the response's top-level `upstream_warnings`. `None` when the response has none.
- **Award announcements** (Tango API 5.14.0). `list_award_announcements`, `iterate_award_announcements` and `get_award_announcement` read `/api/news/award_announcements/`, with `ListAwardAnnouncementsOptions` naming all twenty of the API's filters plus `ordering` (`published_date`, `amount`, `rank`), `GetAwardAnnouncementOptions`, and `SHAPE_AWARD_ANNOUNCEMENTS_MINIMAL` / `SHAPE_AWARD_ANNOUNCEMENTS_COMPREHENSIVE` mirroring the API's list and detail defaults. Every row names its `source`: `official_release` rows are the Department of War's daily contracts release, and `makegov_generated` rows are written by MakeGov from FPDS data with a language model and are not government text.
- **`award_announcement` alerts** (Tango API 5.14.0). `create_webhook_alert` accepts the `award_announcement` query type, which emits `alerts.award_announcement.match`.

### Added

- **`makegov-tango-derive`:** **New crate**, the tolerant `Deserialize` derive behind `makegov-tango`'s typed records. `makegov-tango` depends on it, so it's published with each release; it isn't meant to be used directly.
- **`makegov-tango`:** **Subgrants**: `list_subgrants`, `get_subgrant`, `list_assistance_{grant,loan,direct_payment,other}_subgrants`, and `list_entity_subgrants`, each list with an iterator, all returning `SubgrantRecord`, plus `ListSubgrantsOptions` and `SHAPE_SUBGRANTS_MINIMAL`.
- **`makegov-tango`:** **17 more iterators** (listed in `docs/API_REFERENCE.md`), among them `iterate_agencies`, the assistance transaction and listing iterators, `iterate_contract_transactions`, `iterate_budget_account_quarters`, and `iterate_webhook_alerts`.
- **`makegov-tango`:** **`joiner` wherever the API takes `shape`**, sent only with `flat`: every shaped list and detail options type has it now.
- **`makegov-tango`:** **`ProtestDocket::base_case_number`**, which `dockets(*)` returns though the API's shape contract doesn't list it.
- **`makegov-tango`:** **`ListAgenciesOptions` takes `shape`, `flat`, `flat_lists`, and `joiner`**, which `/api/agencies/` reads; unset sends no shape, as before.
- **`makegov-tango`:** **`exact`** on the assistance award lists, contracts, IDVs, an IDV's awards and child IDVs, notices, and opportunities asks for a real `count` instead of the estimate the API reports past 1,000 matches.
- **`makegov-tango`:** **Budget account filters**: an exact-match filter on each of the 26 numeric lifecycle and ratio fields, plus `agency_code_in`, `bea_category_in`, `bureau_name_icontains`, `bureau_name_in`, `federal_account_symbol_in`, `fiscal_year_in`, and `subfunction_code_in`.
- **`makegov-tango`:** **`ListMetricsOptions::metrics`** carries `fiscal_year`, `group_by`, and `rolling`, which `list_metrics` sends for NAICS, PSC, and entity owners.
- **`makegov-tango`:** **`GetVehicleOptions::search`** narrows the `awardees(...)` expand on `get_vehicle`.
- **`makegov-tango`:** **`ErrorBody::detail()`, `code()`, and `issues()`** read the API's error fields. Today's API sends `error`, which `detail()` reads; `code` and full `issues` arrive in a future API release (see `docs/CLIENT.md`).
- **`makegov-tango`:** **`SHAPE_CONTRACT_APPEALS_COMPREHENSIVE` and `SHAPE_EBUY_REQUESTS_COMPREHENSIVE`**, mirroring the API's detail defaults.
- **`makegov-tango`:** **`WebhookEndpointCreateInput::new(name, callback_url)`** builds a create body.
- **`makegov-tango`:** **A typed record for every shaped resource** in `tango::models` (`ContractRecord`, `EntityRecord`, `OpportunityRecord`, and the rest, plus `SubgrantRecord`), with every shape field optional, nested expands typed, and unknown keys in `extra` (see `docs/ARCHITECTURE.md`).
- **`makegov-tango`:** **Typed records decode scalars leniently.** A count sent as `"12"`, a code sent as `97`, or a flag sent as `"Y"` decodes, and a bare leaf like `set_aside` decodes into the same `CodeDescription` as its `set_aside(*)` expand.
- **`makegov-tango`:** **Mistyped fields land in `extra` instead of failing the call.** A value that doesn't fit its field's type (an object where a number belongs, a string where an expand belongs) leaves the field `None` and keeps the raw value in the record's `extra` under the field's key, in nested records too, so one unexpected value no longer fails a whole page or get. Each record decodes through `#[derive(ShapedRecord)]` from the new `makegov-tango-derive` crate, which reads the field's existing `#[serde]` attributes and decodes each key once.
- **`makegov-tango`:** **`models::EbuyOpportunity` for eBuy rows on the opportunities list.** `list_opportunities` and `iterate_opportunities` return every row as an `OpportunityRecord`. Rows from the eBuy listing (a `domain` of `ebuy` or `sam,ebuy`) carry `domain: "ebuy"` and a fixed set of fields whatever `shape` asks for, and `EbuyOpportunity::from_opportunity` decodes one: `request_id`, `request_type`, `title`, `description`, `set_aside_type`, `contract_type`, `award_method`, `reference_number`, `buyer_name`, `buyer_department`, `buyer_agency`, `posted_at`, and `closes_at` (`DateTime<Utc>`), each optional, with unrecognized keys in `extra`. It returns `Ok(None)` for a row whose `domain` isn't `"ebuy"` and an error only for an eBuy row with a wrongly typed field. When the combined listing returns SAM rows, the API doesn't apply `shape` to them, so they come back as the plain record the API sent, with `domain: "sam"` and `notice_id` in place of `opportunity_id` on a notice with no parent opportunity.
- **`makegov-tango`:** **Financial-assistance awards** (Tango API 5.12.0). `resources/assistance.rs` covers `/api/assistance/grants/`, `/loans/`, `/direct_payments/` and `/other/`: per group a `list_assistance_*` / `iterate_assistance_*`, a `get_assistance_*` by `key`, and `list_assistance_*_transactions` / `list_assistance_*_listings` for the `/<key>/transactions/` and `/<key>/listings/` sub-routes (e.g. `list_assistance_grants`, `get_assistance_loan`, `list_assistance_direct_payment_transactions`, `list_assistance_other_listings`). `ListAssistanceAwardsOptions` names every filter the four lists take, under the API's own names: the contract filters assistance inherits (`key`, `uei`, `recipient`, `awarding_agency`, `funding_agency`, the `award_date`, `fiscal_year` and `pop_start_date` / `pop_end_date` ranges, `search`, `ordering`) plus `fain`, `uri`, `cfda_number`, `assistance_type`, `record_type`, `business_funds_indicator`, `disaster_emergency_fund_code`, `funding_opportunity_number`, `pop_state`, `pop_country`, `pop_zip` and `obligated_gte` / `_lte`. The lists are cursor-paginated only, so the options carry no `page`; the sub-routes take only `page` and `limit` (`AssistanceSubresourceOptions`). Lists and details return the typed `models::AssistanceAwardRecord`; the sub-routes return `Page<AssistanceTransaction>` and `Page<AssistanceAwardListing>`. These are grant AWARDS, money already obligated; grant OPPORTUNITIES stay on `list_grants`.
- **`makegov-tango`:** **`AwardTransaction` types the FPDS columns an older transaction snapshot carries** (`approval_date`, `transaction_number`, `closed_status`, `base_and_all_options_value`, and the rest), which the bare `transactions` leaf sends whole, as an IDV's `awards(key,transactions)` now does on 5.20.1.
- **`makegov-tango`:** **`Page::federal_account_symbol`, `Page::fiscal_year`, and `Page::uei`**: the budget account quarters and recipients and the entity budget flows send these beside `results`, and the page dropped them.
- **`makegov-tango`:** **`WebhookEndpoint::disabled_reason` and `disabled_at`, and `WebhookSampleDelivery::delivery_id`**, which the API returns and the models dropped into `extra`.
- **`makegov-tango`:** **`tango::chrono`** re-exports the `chrono` the date and timestamp fields use, so callers needn't match its version.
- **`makegov-tango`:** **`tango::Pipe` and `tango::Comma`** encode a list for an OR filter or a budget `*_in` filter; `.into()` gives the joined string for an `extra` entry.
- **`makegov-tango`:** **`Error::Pagination`** ends an `iterate_*` stream whose server `next` URL lacks the route's paging param, after the rows it fetched.
- **`makegov-tango`:** **`Client::builder().default_shape_mode(DefaultShapeMode)`** picks what a shaped list, iterator, or `get_*` that names no `shape` sends: `DefaultShapeMode::Minimal`, the default, sends the route's `SHAPE_*` preset, and `DefaultShapeMode::ApiDefault` sends none, so the API applies its own default. A call's own `shape`, `.shape("")` included, overrides it (see `docs/SHAPES.md`).
- **`makegov-tango-webhooks`:** **`verify_request`**, behind the `http` feature, checks a received `http::Request<B>`'s `X-Tango-Signature` against its body bytes in one call.

### Changed

- **`makegov-tango`:** **Calls that name no `shape` now send their route's `SHAPE_*` preset**, the default tango-python sends, so they return the preset's fields instead of the API's wider default (see `docs/SHAPES.md`). `.shape("")` sends no shape.
- **`makegov-tango`:** **Paged lists send `limit=25` when unset** (100 on the transaction lists, 10 on the assistance award listings), so pages that used the API's default of 10 or 1,000 now hold 25 rows. `limit(0)` sends none.
- **`makegov-tango`:** **Only GET requests are retried**, and a 429 is retried only when its wait is 10 seconds or less. A POST, PATCH, or DELETE is sent once, and a daily lockout returns `Error::RateLimit` at once instead of after three retries.
- **`makegov-tango`:** **`Error::RateLimit::retry_after` is the server's full wait**, read from the body's `wait_in_seconds`, else `Retry-After`; it was capped at 10. `limit_type` reports `premium_daily` instead of folding it into `daily`.
- **`makegov-tango`:** **`list_agencies` sends `limit` as given**; it capped it at 100, and the API clamps an oversized page itself.
- **`makegov-tango`:** **`SHAPE_CONTRACT_APPEALS_MINIMAL` drops `listed`** to equal the API's list default; `listed` is in `SHAPE_CONTRACT_APPEALS_COMPREHENSIVE`.
- **`makegov-tango`:** **`EbuyOpportunity::from_opportunity` reads the row's typed `title`, `description`, and `extra` directly** instead of re-encoding the row to JSON; a named field that isn't a string or null is still an error.
- **`makegov-tango`:** **Typed records are generated by `cargo xtask models`** from a pinned shape contract; CI fails when regenerating changes anything.
- **`makegov-tango`:** **The pinned shape contract is API 5.20.3**, which gates a protest docket's `decision_text` at Enterprise, as the case's already was. `ProtestRecord::decision_text` and `ProtestDocket::decision_text` now say the text needs an Enterprise plan and is absent rather than null below it, and `SledRevision::changes` says it needs a Small plan and that a `revisions(*)` response names it in `meta.upgrade_hints` below one.
- **`makegov-tango`:** **`makegov-tango` depends on `chrono`**, with its default features off and only `serde` on, for the date and timestamp fields.
- **`makegov-tango`:** **Each record field's type follows what prod sends**, read from a byte-for-byte pin of the types-only observed-types file the four SDKs share (`cargo xtask pin-observed` refreshes it); regenerating fails where a record disagrees with it (see `docs/ARCHITECTURE.md`).
- **`makegov-tango`:** **`AssistanceTransaction`, `AssistanceAwardListing`, `FiscalYearObligation`, and the budget anomaly records decode leniently**, like every other record: a count sent as `"12"` or a code sent as a number decodes.
- **`makegov-tango`:** **`flat_lists` goes out only with `flat`**, like `joiner`; both apply only to a flattened response.

### Breaking

- **`makegov-tango`:** **`list_api_keys()` takes no options and returns `Vec<ApiKey>`.** The route returns a bare JSON array and reads no params, so every call failed to decode; `ListApiKeysOptions` is gone.
- **`makegov-tango`:** **Seven detail routes take their own shaping options.** `get_contract`, `get_budget_account`, `get_subaward`, `get_opportunity`, `get_notice`, `get_forecast`, and `get_grant` take `Get*Options` (`shape`, `flat`, `flat_lists`, `joiner`) instead of `ListOptions`, so paging params can't reach a detail route.
- **`makegov-tango`:** **`get_organization`, `get_naics`, `get_psc`, `get_mas_sin`, `get_assistance_listing`, `get_business_type`, `get_office`, and `get_department` take an options argument** (`Get*Options`) carrying the shaping params the API accepts on each.
- **`makegov-tango`:** **The transaction lists take `ListTransactionsOptions` (`page`, `limit`).** `list_contract_transactions`, `list_idv_transactions`, and `iterate_idv_transactions` sent `shape` and `ordering`, which the API rejects there with a 400.
- **`makegov-tango`:** **`list_contract_subawards` and `list_entity_subawards` take `ListSubawardsOptions`**, which carries the subaward filters; the `search` they sent before is not read there.
- **`makegov-tango`:** **`list_idv_awards` and `list_idv_child_idvs` take `ListIdvAwardsOptions` and `ListIdvChildIdvsOptions`**, carrying the contract and IDV filters each route accepts.
- **`makegov-tango`:** **The webhook lists take `ListWebhookEndpointsOptions` and `ListWebhookAlertsOptions`.** `list_webhook_alerts` now sends `page_size`, the page-size param the route reads; the `limit` it sent was ignored.
- **`makegov-tango`:** **`ListOrganizationsOptions::type` is a list**, each value sent as its own `type=` key: `.r#type(["AGENCY", "OFFICE"])`. A pipe-joined string matched nothing.
- **`makegov-tango`:** **`get_naics_metrics`, `get_psc_metrics`, and `get_entity_metrics` take an `Option<MetricsOptions>`** carrying `fiscal_year`, `group_by`, and `rolling`, the params `list_metrics` sends; pass `None` to send none, as before.
- **`makegov-tango`:** **`ValidateResult::errors` is `Vec<String>`**, as the API sends it; decoding failed on any PIID with errors. `result` reads `not_valid`, not `invalid`.
- **`makegov-tango`:** **Shaped list, iterate, and get methods return typed records instead of `Record`.** `list_contracts` returns `Page<ContractRecord>`, `get_entity` returns `EntityRecord`, and so on for every shaped resource; read `contract.piid` where you indexed `record["piid"]`.
- **`makegov-tango`:** **`AgencyRecord::department` is a `DepartmentRecord`** instead of a raw `Value`.
- **`makegov-tango`:** **Options types carry only the params their route reads**, so setting another fails to compile. Gone: a keyset list's `page`, a page-numbered list's `cursor`, the notices `notice_id`/`department`/`office`, the unsearched lookups' `search`, and the SLED revisions shaping fields.
- **`makegov-tango`:** **`EntitySubresourceOptions` is keyset-only.** `list_entity_lcats` and `list_idv_lcats` take the new page-numbered `LcatSubresourceOptions`, which replaces `IdvSubresourceOptions`.
- **`makegov-tango`:** **Filters the API ORs are `Option<Pipe>`, and `ordering`, the budget `*_in` filters, and the opportunities `domain` are `Option<Comma>`**, per the API's own classification of each param: pass one value as before (a `&str`, `String`, or `&String`), or a list (`.uei(["A", "B"])`), joined with `|` or `,` where the option is set.
- **`makegov-tango`:** **`ListMetricsOptions` holds its `fiscal_year`, `group_by`, and `rolling` in `metrics: MetricsOptions`**, set with `.metrics(...)`, instead of copying the three fields.
- **`makegov-tango`:** **Generated records moved under a `generated` module**: `models::assistance::AssistanceAwardRecord`, `models::budget::BudgetAccountRecord`, and `models::ebuy::EbuyRequestRecord` are now `models::AssistanceAwardRecord` and so on.
- **`makegov-tango`:** **64 record fields that were `serde_json::Value` are typed**, among them forecast display and contact, IT Dashboard details, code lists as `Vec<String>`, and new records such as `ObligationTotals` and `ForecastContact`. `Value` stays only on upstream-source JSON.
- **`makegov-tango`:** **`AwardCompetition`'s `contract_type`, `extent_competed`, `other_than_full_and_open_competition`, and `solicitation_procedures`, and six `LegislativeMandates` fields, are `CodeDescription`**: the API sends each as `{code, description}`, so the `String` fields left every value in `extra`.
- **`makegov-tango`:** **`PscRecord::current` is one `PscDescription`**, as the API sends it, not a `Vec`.
- **`makegov-tango`:** **Records that now hold an `f64` no longer derive `Eq`**: `FederalObligations`, `EntityRecord`, `EntityPastPerformance`, `BudgetAccountAppendix`, `ITDashboardInvestmentRecord`, `ITDashboardInvestmentFunding`, `OrganizationBudgetAppropriation`, `OrganizationBudgetSpending`.
- **`makegov-tango`:** **`OpportunityRecord`, `OpportunityAward`, and `NoticeRecord` no longer derive `Eq`**, since `award_amount` is an `f64` now.
- **`makegov-tango`:** **`naics_code` and `dod_transaction_number` are `Option<String>`** on contracts, IDVs, and vehicle awardees, and `naics_code` on vehicles, vehicle summaries, and opportunities: a code is text in every SDK, and one the API sends as a number still decodes.
- **`makegov-tango`:** **`NaicsRecord::code`, `OfficeRecord::department_code`, `OpportunityRecord::department_id`, `PscRecord::level_1_category_code`, and the IT Dashboard `agency_code` and `bureau_code` are `Option<String>`**, for the same reason.
- **`makegov-tango`:** **Amounts are `Option<f64>` wherever the API sends one**: `award_amount` on opportunities, notices, and opportunity awards and `ContractRecord::price_evaluation_percent_difference` were text, and the IDV and vehicle-awardee `fee_range_lower_value` and `fee_range_upper_value` were `i64`.
- **`makegov-tango`:** **The award, OTA, and DIBBS Y/N indicators are `Option<bool>`**: `government_furnished_property`, `local_area_set_aside`, `simplified_procedures_for_certain_commercial_items`, and `purchase_card_as_payment_method` on awards, `consortia` on OTAs and OT IDVs, and the DIBBS RFQ `set_aside`.
- **`makegov-tango`:** **`EntityNaicsCode::sba_small_business` is `Option<String>`**: the API sends `E` and the text `null` beside `Y` and `N`, which a boolean pushed into `extra`.
- **`makegov-tango`:** **FPDS choice codes are `CodeDescription` on every award and vehicle record**: 55 IDV, vehicle awardee, OT IDV, and vehicle fields that another award record renders as `{code, description}` were text; a bare code decodes into `code`.
- **`makegov-tango`:** **`AwardTransaction::action_type` is `Option<CodeDescription>`**: the `/transactions/` routes send `{code, description}`, and the `transactions(*)` expand's bare code decodes into its `code`.
- **`makegov-tango`:** **`EntityPastPerformanceAgency::top_naics` is `Vec<String>`**, as NAICS codes are everywhere else.
- **`makegov-tango`:** **The unshaped routes return typed records instead of `Record`**: `AwardTransaction` from the contract and IDV transactions, `BudgetAccountQuarter`, `BudgetAccountRecipient`, `EntityBudgetFlow`, `MetricsResponse` from every metrics getter, `SledRevision`, `SledCoverage`, and `VersionInfo`.
- **`makegov-tango`:** **Date fields are `chrono::NaiveDate` and timestamp fields `chrono::DateTime<Utc>`**, on every record and model: a date decodes from `YYYY-MM-DD` or compact `YYYYMMDD`, a timestamp with no offset is UTC, and a string that doesn't parse lands in `extra` (see `docs/API_REFERENCE.md`).
- **`makegov-tango`:** **`EbuyOpportunity`'s `posted_at` and `closes_at` and the webhook `created_at`, `updated_at`, `last_checked_at`, and sample `timestamp` are `DateTime<Utc>`**, decoded the same way; an unparseable one fails the decode.
- **`makegov-tango`:** **`WebhookTestDeliveryResult::response_body` is gone**: the API never returns the destination's response body, so the field was always `None`.
- **`makegov-tango`:** **`models::assistance`, `models::awards`, and `models::budget` are gone**: `AssistanceTransaction`, `AssistanceAwardListing`, `AssistanceRecipientOwner`, `FiscalYearObligation`, and the `BudgetSourceAnomaly` records are generated now; import them from `tango::models`.
- **`makegov-tango`:** **`SledCoverageTotals::by_status` and `SledStateCoverage::by_status` are a `SledStatusCounts`** with `open`, `closed`, `awarded`, `cancelled`, and `unknown` counts, instead of a `HashMap<String, i64>`: the API sends every status as a key, so the keys are fixed.
- **`makegov-tango`:** **`ExclusionRecord`'s `primary_address` and `secondary_address` are an `ExclusionAddress`, and `references` an `ExclusionReference`**, instead of a `serde_json::Value`: the API builds each from a fixed set of SAM.gov keys. A camelCase key reads through a snake_case field (`address_line1`, `zip_code_plus4`, `exclusion_name`) and re-encodes as SAM.gov sends it.
- **`makegov-tango`:** **`FederalRegisterDocumentRecord::agencies` is a `Vec<FederalRegisterAgency>`** (`id`, `name`, `raw_name`, `slug`, `url`, `json_url`, and `parent_id`) instead of a `serde_json::Value`.
- **`makegov-tango`:** **`SledRevision::changes` is a `SledRevisionChanges`** instead of a `serde_json::Value`: one field per solicitation field a revision can change, each `None` unless it moved. A text or date field's change is a `SledTextChange` or `SledTimestampChange` (`from` and `to`), the description's a `SledDescriptionChange` whose values are a `SledChangedText` (`truncated` and, where the API cut it at 500 characters, `length`), `category_codes` a `SledCodesChange`, and `files` a `SledFilesChange` (`added`, `removed`, and `replaced` paths).
- **`makegov-tango`:** **`IDVRecord::period_of_performance` and `VehicleAwardeeRecord::period_of_performance` are an `IDVPeriodOfPerformance`** (`start_date` and `last_date_to_order`), and `PeriodOfPerformance` has no `last_date_to_order`: the API never sends an IDV's period of performance a `current_end_date` or `ultimate_completion_date`, nor a contract's a `last_date_to_order`.

### Removed

- **`makegov-tango`:** **`ListOptions`**: no method takes it.
- **`makegov-tango`:** **`event_types` on `WebhookEndpointCreateInput` and `WebhookEndpointUpdateInput`**: the API's endpoint serializer drops it.
- **`makegov-tango`:** **`SHAPE_SLED_REVISIONS_MINIMAL`**: the revisions route is unshaped.
- **`makegov-tango`:** **`AgencyRecord::agency_id`**: the API's agency payload has no such field. Use `code`.
- **`makegov-tango`:** **`Record`**: no method returns it.
- **`makegov-tango`:** **`FiscalYearObligation::from_record`, `BudgetSourceAnomaly::from_record`, `budget_data_through_period`, `AssistanceAwardRecord::from_record`, and `EbuyOpportunity::from_record`**: read the typed field, or call `EbuyOpportunity::from_opportunity`.

### Fixed

- **`makegov-tango`:** **An `extra` key replaces the typed param of the same name** instead of going out beside it, so no key is sent twice.
- **`makegov-tango`:** **`extra` can't set the route's paging param.** An `extra` `page`, `cursor`, or `limit` overrode an `iterate_*` stream's advance and re-fetched one page forever; it's now an `Error::Validation` naming the typed option, sent before any request.
- **`makegov-tango`:** **`iterate_*` starts at the options' `page` or `cursor`.** The first fetch overwrote them, so a resume cursor or start page was thrown away.
- **`makegov-tango`:** **A stream whose `next` lacks its paging param ends with `Error::Pagination`** instead of stopping quietly with part of the results.
- **`makegov-tango`:** **`ErrorBody::detail()` reads today's API errors**: a 400 or 404 sends `error` with no `detail`, so it returned `None`.
- **`makegov-tango`:** **`list_entity_subgrants` with an empty `uei` says `uei is required`**, not `key`.
- **`makegov-tango`:** **A code list's `{code: flag}` form reads flags like a boolean field**: `"N"`, `0`, and `"false"` no longer mark a code set, and an unreadable flag keeps the value in `extra`.
- **`makegov-tango`:** **`joiner` goes out only with `flat`.** The vehicle and OTA lists sent it on every call.
- **`makegov-tango`:** **A vehicle's `agency_details` offices decode the JSON text a full shape returns**, into the office fields; the text landed in `organization_id`.
- **`makegov-tango`:** **An opportunity's or a notice's bare `set_aside` decodes into `description`**, since that leaf sends the label (`"SDVOSB Sole Source"`), not the code.
- **The README and webhooks guide install pins read `0.3`**, which keeps Cargo on 0.3.x; they now pin `0.4`, and the release workflow moves them with every version.

### Internal / Infra

- **Releases cut on a labeled merge**: `version.yml` moves every version source in lockstep through `scripts/bump_version.py`, then tags, releases, and starts `release.yml`, which now only publishes to crates.io and runs on dispatch (see `CONTRIBUTING.md`).
- **Changelog fragments**: a PR adds `changelog.d/<branch>.md` instead of editing `CHANGELOG.md`, and the `Changelog check` job enforces it.
- **`docs-dispatch.yml` notifies the docs site through an AWS Lambda over GitHub OIDC**, so the repo no longer holds a GitHub App credential.

## [0.4.0] — 2026-10-29

### `makegov-tango`

#### Added

- **DIBBS `fsc` filter** (Tango API 5.13.0). `ListDibbsRfqsOptions`, `ListDibbsRfpsOptions` and `ListDibbsAwardsOptions` gain `fsc`, the Federal Supply Class (the first four digits of the NSN, e.g. `6515`). Several classes OR together with `|` (`6515|6530`); the API rejects any value that is not exactly four digits with a 400.

## [0.3.1] — 2026-10-19

### `makegov-tango`

#### Fixed

- **`Error::RateLimit`'s `limit_type` now says which limit a 429 hit.** It was read only from an `X-RateLimit-Type` header the Tango API does not send, so it was always `None`. It is now `"daily"` or `"burst"`, read from the rate the API names in the 429's `detail` (`Rate limit exceeded for daily. Please try again in 16 hours, 58 minutes.`), so a daily lockout that lasts until midnight UTC can be told apart from a burst limit that clears in seconds. Only the rate's name is read, never the wait, and a premium endpoint's daily budget reports as `"daily"`. An `X-RateLimit-Type` header still wins if the server sends one, and the value is `None` when the response names no limit.

### `makegov-tango-webhooks`

No changes; the version moves to 0.3.1 in lockstep with `makegov-tango`.

## [0.3.0] — 2026-10-19

Pre-1.0 (SemVer 0.x): the change under **Breaking** ships without a deprecation cycle.

### `makegov-tango`

#### Breaking

- **`Page<T>` is now `#[non_exhaustive]` and gains `count_type` and `meta`.** Code that reads a page is unaffected; code that built a `Page` with a struct literal or destructured it without `..` no longer compiles. The SDK builds pages and callers read them, so this closes the door on the next field addition being breaking too.

#### Added

- **GSA eBuy requests** (Tango API 5.1.0). `resources/ebuy.rs` adds `list_ebuy_requests` / `iterate_ebuy_requests`, `get_ebuy_request`, `get_ebuy_attachment_url` and `get_ebuy_access`, with `ListEbuyRequestsOptions` (every filter the endpoint accepts, plus `ordering`), `GetEbuyRequestOptions`, the typed `models::EbuyAccess` and `SHAPE_EBUY_REQUESTS_MINIMAL`.

  **The resource needs the Pro plan and is scoped to your own GSA schedule contracts.** With no linked contract the list is empty rather than an error; `get_ebuy_access` returns `enabled`, a `reason` (`tier_required` or `no_contract_grant`) and your linked `contracts`, which is how to tell "no access" from "no matches". **`status` is frozen at the state it was last seen in** — a request that closes stops appearing rather than getting a final row — so read `last_seen` for staleness.

  **`get_ebuy_attachment_url` returns the redirect target instead of following it**: the API redirects to a presigned URL valid for about five minutes, and following it would download the document and send your API key to the download host. The call runs on a client with redirects disabled, which the new `no_redirect_http_client` builder option overrides. An attachment that is an outbound link returns the new `Error::ExternalLink { url, .. }` variant (status 400, not retryable).

- **`attachments(extracted_text)` — eBuy attachment text** (Tango API 5.9.1). This SDK returns `Record` and passes `shape` through unchanged, so the leaf needs no code change; it is documented on `get_ebuy_request`, in `docs/API_REFERENCE.md` and in `docs/SHAPES.md`. The leaf must be **named**: neither the default shape nor `attachments(*)` carries it, and `SHAPE_EBUY_REQUESTS_MINIMAL` does not include it. The **key is absent rather than null** on an attachment with no text (a link, an empty scan, or a document not yet extracted).

- **Budget-account `source_anomalies` and `account_category`** (Tango API 5.7.0). `models::BudgetSourceAnomaly` (with `BudgetSourceAnomalySource` and `BudgetSourceAnomalyRow`) types each element of a row's `source_anomalies` list, and `BudgetSourceAnomaly::from_record` decodes it from a `list_budget_accounts` / `get_budget_account` record, returning an empty list when the field is `[]`, absent or null. Every field is optional and `code` is an open string (`contract_exceeds_obligations`, `assistance_exceeds_obligations`, `contract_without_obligations` today). `reported_value`, `served_value` and `transaction_obligated_amount` decode from a JSON number or a numeric string. There is no filter on anomalies.
- **Budget-account `data_through_period`** (Tango API 5.8.0): the File A fiscal period (1–12) an account-year's figures run through, so the latest fiscal year is partial until it reaches 12; null when the row has no File A data. `models::budget_data_through_period` reads it from a record as `Option<u8>`, and `ListBudgetAccountsOptions` gains `data_through_period`, `data_through_period_gte`, `data_through_period_lte` (sent as `__gte` / `__lte`) and `data_through_period_isnull` (sent as `data_through_period__isnull`).
- **`account_category` and `account_category_in` on `ListBudgetAccountsOptions`** (sent as `account_category` and `account_category__in`). Values are `budgetary` or `credit_financing` today; credit financing accounts have null `enacted_ba` and are left out of organization budget totals.
- **Vehicle company counts** (Tango API 5.8.0): `SHAPE_VEHICLES_MINIMAL` and `SHAPE_VEHICLES_COMPREHENSIVE` now request `holder_count` (distinct companies holding one of the vehicle's IDVs) and `order_winner_count` (distinct companies that have won a task order under it), next to `awardee_count`.

- **`Page::count_type`**: `"exact"` or `"approximate"`, read from the `X-Results-CountType` header of each list response, `None` when the endpoint does not send it. Past 1,000 matches the contract, IDV, opportunity and notice lists may report a query-planner estimate as `count`, which can be well off; this is how to tell. It is taken from each response itself, so concurrent calls on one client never see each other's value the way `last_response_headers` can.
- **`Page::meta`**: the response's `meta` object, passed through as the API sends it. The SDK dropped it before, so agency-filter diagnostics and upgrade hints were unreachable. Each entry of `meta["resolved_filters"][<filter name>]` that resolved now says how its token matched in `matched_by` (Tango API 5.9.0): `key` (an organization UUID), `code` (a 3-digit CGAC or 4-digit FPDS code), `name` (the organization's name, including a department's everyday name, a spelling variant or a rename), `alias` (an abbreviation or the organization's own alias) or `fuzzy` (a looser text match, worth checking against the resolved name). An entry that did not resolve has no `matched_by`.
- **Federal Register documents** (Tango API 5.3.0). `resources/federal_register.rs` adds `list_federal_register_documents` / `iterate_federal_register_documents` and `get_federal_register_document`, with `ListFederalRegisterDocumentsOptions`, `GetFederalRegisterDocumentOptions`, `SHAPE_FEDERAL_REGISTER_MINIMAL` and `SHAPE_FEDERAL_REGISTER_COMPREHENSIVE`. These are the rules, proposed rules, notices and presidential documents published in the Federal Register since 1994. All seventeen of the API's filters are named fields, including `comments_open`, `cfr_title` / `cfr_part`, `rin`, and both `agency` (a Tango organization, including its sub-agencies) and `fr_agency` (the Federal Register's own agency slug); the document type filter is `r#type`. `get_federal_register_document` takes the document's `uuid`, not its `document_number`, because a document number is not unique on its own: the Federal Register reused some before 2016. Look a document up by number with `document_number` on the list. `full_text` is served on the detail method only when named in `shape`, and neither shape constant includes it, since it can run to several MB. `ordering = "rank"` requires a non-empty `search`, matching the API.
- **`federal_register` and `ebuy_request` alert query types** (`alerts.federal_register.match`, `alerts.ebuy_request.match`). The SDK models `query_type` and event types as strings, so `create_webhook_alert` already accepted them; `docs/WEBHOOKS.md` now names them, and that an eBuy alert sees only the requests your account can read.
- **`agency` on `ListBudgetAccountsOptions`, `ListExclusionsOptions` and `ListItdashboardOptions`** (Tango API 5.3.0). It takes a Tango agency name, abbreviation, code or organization key (e.g. `EPA`) and matches the whole organization subtree, so a department includes its sub-agencies; OR several with `|`. On exclusions it scopes by the excluding agency. On IT Dashboard it is available at every plan.
- **The `organization(...)` expand on budget accounts, exclusions, SBIR topics and SBIR solicitations, and `organization_id` on budget accounts and exclusions** (Tango API 5.3.0), carrying `agency_code`, `agency_name`, `department_code`, `department_name`, `office_code`, `office_name` and `organization_id`. This SDK passes `shape` through, so it needed no code change; `docs/API_REFERENCE.md` documents it. The default shapes are unchanged.
- **`cycle_name` on `ListSbirTopicsOptions`** (Tango API 5.3.1) filters topics by their exact DoD DSIP solicitation cycle (e.g. `DOD_SBIR_2026_P1_CBZ`); `cycle_name` is also a topic field.
- **`awarded` and `awardee_uei` on `ListOpportunitiesOptions`** (Tango API 5.5.0). Both search every opportunity rather than only active ones. `get_opportunity`, `get_notice` and `docs/API_REFERENCE.md` document the award leaves (`awarded`, `award_date`, `award_amount`, `awardee`, `awardee_uei`, `award_count`, `solicitation_opportunity_id`) and the `awards(...)` expand; none is in a default shape.
- **File and link counts on opportunities and notices** (Tango API 5.9.0), documented on `get_opportunity`, `get_notice` and `get_vehicle`: `meta.files_count` and `meta.links_count` on opportunities, `file_count` and `link_count` on notices, and `opportunity(meta(files_count,links_count))` on vehicles. The existing totals still count every attachment, links included, so files plus links need not equal them. The new fields are null until a record has been counted, so treat null as unknown, not zero. No default shape names them.
- **`commercial_item_acquisition_procedures` on `ListContractsOptions` and `ListIDVsOptions`** (Tango API 5.10.0). Filters by the FPDS commercial item acquisition procedures code: `A` (commercial products/services), `B` (products or services pursuant to FAR 12.102(f)), `C` (services pursuant to FAR 12.102(g)), `D` (commercial procedures not used) or `E` (DoD Section 803 Commercial Solutions Opening). Codes are case-insensitive and pipe-separated for OR, e.g. `"A|E"`; an unknown or multi-character code matches nothing. The API does not offer it on OTAs or OT IDVs, so their options do not take it.
- **`obligations_by_fiscal_year(fiscal_year, obligated)` on contracts, IDVs, OTAs and OT IDVs** (Tango API 5.11.0). The shape expand returns the award's obligations per federal fiscal year, oldest first, each rounded to cents; `models::FiscalYearObligation::from_record` decodes it from a record (`fiscal_year` as `i64`, `obligated` as `f64`), returning `Ok(None)` when it is null or not in the shape. It is always null on IDVs and OT IDVs, whose transactions report a running lifetime total.
- **`attachments(extraction_status)` on opportunities and notices** (Tango API 5.11.0), documented on `get_opportunity` and `get_notice`: `pending`, `extracting`, `completed`, `failed` or `unsupported` for each attachment, so you can tell why `extracted_text` is missing. It is returned only when named, at every plan.
- **Filters tango-python already exposed:** `has_awards` on `ListPscOptions` (only codes with contract award history), `search` on `ListVehicleAwardeesOptions` and `ordering` on `ListVehicleOrdersOptions` (`award_date`, the default, `obligated` or `total_contract_value`).

#### Changed

- The retry loop is shared between body-returning requests and the redirect-reading call, so `get_ebuy_attachment_url` retries 429, 5xx and transport failures exactly as every other method does.
- **`SHAPE_BUDGET_ACCOUNTS_MINIMAL` matches the API's default shape again.** It adds `data_through_period` (right after `fiscal_year`), `account_category` and `source_anomalies`, plus `attribution_status`, `attribution_confidence` and `contract_obligated_estimated`, which the API's default already carried.
- **The API's default budget-account ordering now puts null `enacted_ba` last** within each fiscal year, with `id` breaking ties so pages are stable. No SDK change is needed; the `ordering` field documents it.
- `uei` / `recipient_uei` on `ListContractsOptions`, and `uei` on `ListIDVsOptions`, `ListOTAsOptions` and `ListOTIDVsOptions`, document that several UEIs joined by `|` match awards to any of them, up to 500 (Tango API 5.11.0). The SDK already passed the value through unchanged.

#### Deprecated

- **`awardee_count` on vehicles** is deprecated by the Tango API as an alias of `order_winner_count`, and is removed at the API's next major version. The vehicle shapes still request it so existing readers keep working; read `order_winner_count` instead.

#### Fixed

- **`ListItdashboardOptions` documents the API's current filter tiers.** `agency_name` is available at every plan, not Business+ only, and so are `agency` and `previous_uii`.
- **The SBIR topic `agency` filter is documented as organization-resolved.** It rolls up the hierarchy (`HHS` includes NIH topics) and falls back to the raw agency text only for a token that does not resolve; the docs said it never resolved.
- **API errors now carry the server's reason when it is nested under `detail`.** A 403 or other non-2xx response the SDK had no dedicated variant for kept a top-level `detail`, `message` or `error` string, but a structured body such as a plan gate's `{"detail": {"error": "...", "code": "tier_required"}}` left `Error::Api`'s `message` at `API request failed with status 403`, so a caller refused for a plan-gated filter couldn't tell why. The message is now the API's own explanation (`tango: API error (status 403): The 'psc' filter requires a Small plan or higher.`), and the parsed body stays on `response`. When a body carries several of these keys, `error` now wins over `message` and `detail`, matching the Python SDK. Non-JSON bodies, such as a proxy's 502 page, keep the old message.

### `makegov-tango-webhooks`

No changes; the version moves to 0.3.0 in lockstep with `makegov-tango`.

## [0.2.0] — 2026-09-23

Pre-1.0 (SemVer 0.x): the removals under **Breaking** ship without a deprecation cycle.

### `makegov-tango`

#### Breaking

- **Removed `get_idv_summary` and `list_idv_summary_awards`.** They called `/api/idvs/{key}/summary/` and `/api/idvs/{key}/summary/awards/`, which have never existed in the Tango API, so every call returned 404. Use `get_idv` with `SHAPE_IDVS_COMPREHENSIVE` and `list_idv_awards` instead.
- **Removed `search_opportunity_attachments` and `SearchOpportunityAttachmentsOptions`.** The API retired `/api/opportunities/attachment-search/`: it returns 404 for every query and keeps the route only so a missing `q` still gets its 400. `list_opportunities` with `search` matches attachment text and returns a `snippet` for the hit.

#### Added

- **Budget accounts** (`resources/budget.rs`): `list_budget_accounts` / `iterate_budget_accounts`, `get_budget_account`, `get_budget_account_quarters` and `get_budget_account_recipients`, with `ListBudgetAccountsOptions`, `BudgetAccountQuartersOptions` (`tas`), `BudgetAccountRecipientsOptions` (`funding_organization_id`) and `SHAPE_BUDGET_ACCOUNTS_MINIMAL`, which mirrors the API's default shape. The list endpoint rejects an unknown filter name with a 400, so the identity filters are typed fields and the numeric `__gte` / `__lte` range filters go through `extra`. `{id}` is the row's numeric `id`, not the federal account symbol.
- **`get_entity_budget_flows`** (`GET /api/entities/{uei}/budget-flows/`) with `EntityBudgetFlowsOptions` (pagination plus `fiscal_year`): the federal accounts that paid an entity, contract flows only.
- **DIBBS** (`resources/dibbs.rs`): `list_dibbs_rfqs` / `get_dibbs_rfq`, `list_dibbs_rfps` / `get_dibbs_rfp`, `list_dibbs_awards` / `get_dibbs_award`, each with an `iterate_*`, plus `SHAPE_DIBBS_RFQS_MINIMAL`, `SHAPE_DIBBS_RFPS_MINIMAL` and `SHAPE_DIBBS_AWARDS_MINIMAL`. Every filter the API accepts is a named field. RFQ and RFP `open` is derived at query time and is `Option<bool>`, so `Some(false)` reaches the server. An award row is one line item and `total_contract_price` is the order total repeated on each, so it must not be summed across rows.
- **Exclusions** (`resources/exclusions.rs`): `list_exclusions` / `get_exclusion` / `iterate_exclusions` and `SHAPE_EXCLUSIONS_MINIMAL`. `active` (in force today, derived at query time) and `delisted` (lifted or withdrawn by SAM, which is not the same as expiring) are `Option<bool>`.
- **SBIR / STTR** (`resources/sbir.rs`): `list_sbir_topics` / `get_sbir_topic` / `iterate_sbir_topics`, `list_sbir_solicitations` / `get_sbir_solicitation` / `iterate_sbir_solicitations`, `SHAPE_SBIR_TOPICS_MINIMAL` and `SHAPE_SBIR_SOLICITATIONS_MINIMAL`. `activity` is open/closed derived at query time; a topic with no close date to go on is `unknown`.
- **Singleton detail GETs:** `get_contract`, `get_opportunity`, `get_notice`, `get_forecast`, `get_grant` and `get_subaward`, each taking `Option<ListOptions>` for `shape` / `flat`.
- **Contract sub-routes:** `list_contract_subawards` (`GET /api/contracts/{key}/subawards/`) and `list_contract_transactions` (`GET /api/contracts/{key}/transactions/`).
- **Filters the API accepts that the SDK did not name:** `key` on `ListContractsOptions`, `ListIDVsOptions`, `ListOTAsOptions`, `ListOTIDVsOptions` and `ListOTIDVAwardsOptions` (award keys, `|` for several); `grant_id` on `ListGrantsOptions`; `cage` on `ListEntitiesOptions` (an alias of `cage_code`; the API rejects a request that sets both); `notice_id`, `department` and `office` on `ListNoticesOptions`; `opportunity_id` on `ListOpportunitiesOptions`; `id` on `ListForecastsOptions`; `previous_uii` on `ListItdashboardOptions`; and `verbose` on `ListSledOpportunitiesOptions`, which adds `description` and `contact` to each list row.
- **Contract appeals — CBCA and ASBCA decisions** (Tango API 4.26.0). `resources/contract_appeals.rs` adds `list_contract_appeals` / `get_contract_appeal` / `iterate_contract_appeals`, two `bon`-derived options builders (`ListContractAppealsOptions`, `GetContractAppealOptions`), the typed `models::ContractAppealRecord`, and `SHAPE_CONTRACT_APPEALS_MINIMAL`. Every filter the endpoint accepts is a named field: `search`, `board`, `docket`, `appellant`, `judge`, `decision_type`, `decision_date_after` / `_before`, `listed`, `document_id`, plus `ordering` over `decision_date` (the server's default is `-decision_date`), `appellant`, `first_listed_at` and `rank`.

  **These are Contract Disputes Act appeals, not bid protests.** An appeal is a dispute under a contract already awarded, decided by a board; a protest challenges the award itself and stays on `list_protests`. A company can appear in both corpora and nothing joins the two.

  **`decision_text` needs an Enterprise plan, and below it the key is absent rather than null** — so `ContractAppealRecord::decision_text == None` means "not served to this caller", never "this decision has no text". `text_status` and `text_char_count` describe the text at every plan, and `SHAPE_CONTRACT_APPEALS_MINIMAL` deliberately does not name the body, so a list page never pays for text most callers are not served. `minimal_shape_does_not_name_the_paid_decision_text` pins the constant.

  Every field on `ContractAppealRecord` is `Option<...>` because an unshaped list response carries only a core subset — an unrequested field is absent, not null, and `serde(skip_serializing_if)` keeps a round-trip from reintroducing it. `listed` is `Option<bool>` on the options builder for the same reason `active` is on SLED: `false` has to reach the server as a filter value rather than collapsing into the default.

- **`naics_code` on `ListProtestsOptions`.** Filters protests by the NAICS code at issue, which only SBA OHA size and NAICS appeals carry; GAO and COFC records never match it.

- **`attachments(extracted_text)` — SLED document bodies on the Small plan and above** (Tango API 4.25.1; parity with tango-python, tango-node and tango-go). This SDK returns `Record`, so the leaf needs no type change — what it needed was saying so. Documented on `get_sled_opportunity`, on `SHAPE_SLED_OPPORTUNITIES_COMPREHENSIVE` and in `docs/API_REFERENCE.md`: the leaf must be **named** (no `SHAPE_SLED_*` constant includes it, and `attachments(*)` does not carry it, because the API resolves the body only for a caller who asked); the **key is absent rather than null** when the text is not being served; and a **contested document never returns text at any plan**. `suggested_shapes_do_not_name_the_paid_document_body` pins the constants. Searching document text stays ungated on every plan and returns no fragment of it.

- **State, local and education (SLED) procurement** (Tango API 4.25.0; parity with tango-python, tango-node and tango-go). `resources/sled.rs` adds `list_sled_opportunities` / `get_sled_opportunity`, `list_sled_opportunity_revisions`, `get_sled_coverage`, `list_sled_forecasts` / `get_sled_forecast`, plus `iterate_sled_opportunities` and `iterate_sled_forecasts`. Four `bon`-derived options builders (`ListSledOpportunitiesOptions`, `ListSledOpportunityRevisionsOptions`, `ListSledForecastsOptions`, `GetSledOptions`) name every one of the API's 27 solicitation filters and 13 forecast filters, and five `SHAPE_SLED_*` constants land in `shapes.rs`.

  Four behaviors are documented on the options builders because each misleads a caller who assumes federal semantics. **Leaving both `status` and `active` unset returns open solicitations only** — that default is the API's, and `list_sled_opportunities` deliberately does not synthesize `status=open`, since doing so would make `active = Some(false)` unreachable (pinned by a test). **`status` is Tango-derived and refreshed every fifteen minutes**; the portal's own word is served as `source_status`, is frozen at last capture, and is not a liveness filter. **Category scheme tagging is mid-migration**, so `naics` matches only the small tagged share and `category_code` is the escape hatch. And **`meta.attachment_count` can be lower than the length of `attachments`**, because an auto-generated portal cover sheet is listed and flagged `is_generated_summary` but excluded from the count.

  `active`, `has_documents` and `source_declared` are `Option<bool>` rather than `bool`, so `false` reaches the server as a filter value instead of collapsing into the default — the same reason `push_opt_bool` exists.

  `SHAPE_SLED_REVISIONS_MINIMAL` omits `changes` on purpose: the per-field before/after needs a Small plan, so naming it in a suggested shape would 403 a Free caller. `changed_fields` is in the shape and available at every plan.

#### Changed

- **`SHAPE_SLED_OPPORTUNITIES_MINIMAL` and `SHAPE_SLED_OPPORTUNITIES_COMPREHENSIVE` now include `delisted_at`**, matching the API's own default shapes. It is when the portal stopped listing a solicitation before its deadline, and it is what `status_reason = "delisted"` refers to.

#### Fixed

- **Protest enum values are documented in the casing the API returns.** `source_system` is lowercase (`gao`, `cofc`, `sba_oha`) and `outcome` is title-case (`Sustained`, `Denied`, …), not `"GAO"` / `"sustained"` as the rustdoc on `ListProtestsOptions` and `ProtestRecord` previously said. Filters were always case-insensitive, but code comparing returned values against the old examples would miss every match. The protests docs now also name SBA OHA as a source and list its extra outcomes (`Granted`, `Remanded`, `Reversed`, `Vacated`).
- The `ListProtestsOptions::agency` rustdoc now describes what the filter accepts: a name, abbreviation or code, with `|` for multiple values.
- `get_department`'s rustdoc gave the department code as `"097"`. The API's department `code` is an integer (`97` for DoD) and comes back as a JSON number; the docs now say so, and a wire test pins that both `get_department` and the nested `department.code` on `get_agency` decode it.

#### Documentation

- New **Contract appeals** section in `docs/API_REFERENCE.md`, and a row in the README method table. Both say what the resource is not: an appeal is a dispute under an awarded contract, so an appeals search is not a substitute for a protests search or the reverse.
- New **State & Local — SLED** section in `docs/API_REFERENCE.md` covering all six methods and both defaults that surprise people.
- `docs/WEBHOOKS.md` alert semantics names `contract_appeal` / `alerts.contract_appeal.match` and says it overlaps neither `contract` nor the protest corpus. The SDK models `query_type` and `event_types` as free-form strings, so this is a documentation change rather than a new constant.
- `docs/WEBHOOKS.md` alert semantics gained the date-lapse rule and its one exception. An exclusion or DIBBS solicitation reaching its date fires nothing, because open/closed is derived at query time — but `alerts.sled_opportunity.match` **does** fire on a closing, since SLED liveness is a stored column a fifteen-minute sweep writes.
- New **Budget**, **DIBBS**, **Exclusions** and **SBIR / STTR** sections in `docs/API_REFERENCE.md`, new rows in the README method table, and the 13 shape constants `docs/SHAPES.md` did not list.
- `docs/API_REFERENCE.md` gave the child-IDV route as `/api/idvs/{key}/child-idvs/`; the SDK always called the correct `/api/idvs/{key}/idvs/`.

### `makegov-tango-webhooks`

No changes; the version moves to 0.2.0 in lockstep with `makegov-tango`.

## [0.1.0] — 2026-05-15

First public release of the Tango Rust SDK.

This is an initial **v0.1.0** rather than v1.0.0 — the sibling `tango-node` and `tango-python` SDKs are at v1.0.0; `tango-go` is at v0.1.0 with the same surface. Same logic: the transport, error model, retry / rate-limit handling, pagination, and webhook signing are at sibling-SDK quality and not expected to change. The resource-method surface stabilizes once integration with the sibling SDKs is verified against the live API. Final 1.0.0 is the target.

### `makegov-tango` v0.1.0

#### Added

- `Client` with a `bon`-derived builder (`Client::builder().api_key(...).build()?`) plus `Client::from_env()` for environments where `TANGO_API_KEY` (and optionally `TANGO_BASE_URL`) are set.
- Async transport built on `reqwest` + `tokio`: connection pooling, per-request `timeout`, configurable `retries` and `retry_backoff`.
- `X-API-KEY` authentication (matches `tango-node` / `tango-python` / `tango-go`).
- Single-enum `Error` with rich payload variants (`Auth`, `NotFound`, `Validation`, `RateLimit`, `Timeout`, `Api`, `Transport`, `Decode`, `Build`). Public helpers: `err.is_retryable()`, `err.status()`, `err.response()`.
- Automatic retry on 5xx / 408 / 429 / transport errors with exponential backoff (250ms base, doubling, capped at 10s). Server `Retry-After` overrides the backoff.
- `Client::rate_limit_info()` and `Client::last_response_headers()` for observability (parity with the Python `rate_limit_info` / `last_response_headers` properties).
- `Page<T>` envelope + `PageStream<T>` (async `futures::Stream`) for paginated walks. The stream follows `?cursor=` (keyset) when the server returns one, falling back to `?page=` for offset-paginated endpoints. `PageStream::collect_all()` drains the stream into a single `Vec`.
- All 21 shape presets exported as `SHAPE_*` constants (`SHAPE_CONTRACTS_MINIMAL`, `SHAPE_ENTITIES_COMPREHENSIVE`, ...). Same values as the sibling SDKs.
- Typed response models in `tango::models` mirror the typed surface in the Node SDK:
  - `AgencyRecord` (returned by `get_agency`)
  - `ProtestRecord` (returned by `get_protest`)
  - `ResolveInput`, `ResolveResult`, `ResolveCandidate`, `ResolveTargetType`
  - `ValidateInput`, `ValidateInputType`, `ValidateResult`
  - `WebhookEndpoint`, `WebhookEndpointCreateInput`, `WebhookEndpointUpdateInput`
  - `WebhookEventType`, `WebhookEventTypesResponse`
  - `WebhookSampleDelivery`, `WebhookSamplePayloadResponse`, `WebhookTestDeliveryResult`
  - `WebhookAlert`, `WebhookAlertCreateInput`, `WebhookAlertUpdateInput`

  Each carries `#[serde(flatten)] pub extra: HashMap<String, Value>` so a server-side schema addition surfaces in `extra["new_field"]` rather than being silently dropped.

- Resource methods (~75 total) covering parity with sibling SDKs:
  - **Agencies** — `list_agencies`, `get_agency`, `list_agency_awarding_contracts` / `_funding_contracts` (+ iterators).
  - **Contracts** — `list_contracts`, `iterate_contracts`.
  - **IDVs** — `list_idvs`, `get_idv`, `iterate_idvs`, plus sub-resources: `list_idv_awards`, `list_idv_child_idvs`, `list_idv_transactions`, `list_idv_lcats`, `get_idv_summary` *(deprecated)*, `list_idv_summary_awards` *(deprecated)* (+ iterators).
  - **Entities** — `list_entities`, `get_entity`, `iterate_entities`, plus sub-resources: `list_entity_contracts`, `list_entity_idvs`, `list_entity_otas`, `list_entity_otidvs`, `list_entity_subawards`, `list_entity_lcats`, `get_entity_metrics` (+ iterators).
  - **Vehicles** — `list_vehicles`, `get_vehicle`, `iterate_vehicles`, `list_vehicle_awardees`, `list_vehicle_orders` (+ iterators).
  - **Opportunities / Notices / Forecasts / Grants** — `list_opportunities` / `iterate_opportunities`, `list_notices` / `iterate_notices`, `list_forecasts` / `iterate_forecasts`, `list_grants` / `iterate_grants`, `search_opportunity_attachments`.
  - **OTAs / OTIDVs** — `list_otas`, `get_ota`, `iterate_otas`, `list_otidvs`, `get_otidv`, `iterate_otidvs`, `list_otidv_awards`.
  - **Subawards** — `list_subawards`.
  - **GSA eLibrary** — `list_gsa_elibrary_contracts`, `get_gsa_elibrary_contract`.
  - **Protests** — `list_protests`, `get_protest` (typed: `ProtestRecord`), `iterate_protests`.
  - **IT Dashboard** — `list_itdashboard`, `get_itdashboard`, `iterate_itdashboard`.
  - **LCATs** — `list_lcats` (dispatches to entity or IDV sub-resource).
  - **Lookups** — `list_naics` / `get_naics`, `list_psc` / `get_psc`, `list_mas_sins` / `get_mas_sin`, `list_assistance_listings` / `get_assistance_listing`, `list_business_types` / `get_business_type`, `list_offices` / `get_office`, `list_departments` / `get_department`, `list_organizations` / `get_organization`.
  - **Metrics** — `get_naics_metrics`, `get_psc_metrics`, `get_entity_metrics`, `list_metrics` (dispatcher).
  - **Resolve / Validate** — `resolve`, `validate`.
  - **Webhooks API** — `list_webhook_event_types`, `list_webhook_endpoints`, `get_webhook_endpoint`, `create_webhook_endpoint`, `update_webhook_endpoint`, `delete_webhook_endpoint`, `test_webhook_endpoint`, `get_webhook_sample_payload`, `list_webhook_alerts`, `get_webhook_alert`, `create_webhook_alert`, `update_webhook_alert`, `delete_webhook_alert`. Client-side validation rejects empty `name` / `callback_url` on `create_webhook_endpoint` and empty `filters` on `create_webhook_alert`, matching the `tango-node` v1.0.0 behavior.
  - **Meta** — `get_version`, `list_api_keys`.

#### Design decisions

Locked at the planning stage:

- Async-only (tokio + reqwest); no `blocking` feature in 0.1.
- `reqwest` with `default-features=false` and `rustls-tls` (avoids OpenSSL).
- Single-enum `thiserror` `Error` with rich payload variants.
- `bon`-derived client builder for compile-time required-field checking.
- Hybrid response typing: typed structs for fixed-schema endpoints (Agency, Protest, webhook resources, resolve, validate); `Record = serde_json::Map<String, Value>` for shape-driven endpoints.
- `futures::Stream` for async pagination, plus `PageStream::collect_all()` convenience.
- Edition 2021, MSRV 1.80 (edition 2024 bump deferred to 0.2+).
- Bare `&str` / `String` for identifiers (no newtype `Uei` / `Piid` yet — mirrors sibling SDKs).

### `makegov-tango-webhooks` v0.1.0

#### Added

- `generate(body, secret) -> String` — HMAC-SHA256, returns `sha256=<lowercase hex>`.
- `verify(body, header, secret) -> bool` — constant-time via `subtle::ConstantTimeEq`; never panics; returns false for absent / malformed / mismatched.
- `parse(header) -> Option<ParsedSignature>` — accepts canonical `"sha256=<hex>"` and bare hex (legacy compatibility, mirrors Node/Python).
- `SIGNATURE_HEADER` and `SIGNATURE_PREFIX` constants.
- Zero transport dependencies — pulls in only `hmac`, `sha2`, `subtle`, `hex`. A verifier service can use this crate without linking the full SDK.
- 19 unit tests + 4 doctests; known-vector cross-check (HMAC-SHA256 of `"hello"` with secret `"shh"`) pinned identical to the Go SDK.
