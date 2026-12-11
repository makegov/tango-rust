---
description: "Field definitions for /api/subawards/, Tango's subaward endpoint built from SAM subcontract reports and USAspending."
updated: 2026-10-30
---

# Subawards Data Dictionary

This document describes the fields available in the Subawards API endpoints (`/api/subawards/`). For filtering, ordering, and pagination, see the [Subawards API Reference](../api-reference/subawards.md).

## Overview

A subaward is a subcontract a prime contractor reports under a federal contract or IDV. Each row is **one subaward report**, keyed by the report's own UUID, and carries the report's facts plus the ids that link it to the prime award, the recipients and the place of performance. Recipient and place details live on those records rather than on the subaward.

## Sources

Two feeds carry the same reports under two spellings of the same report UUID, and Tango reads both:

- **SAM.gov subcontract reporting** — the system the prime files the report in, and the authoritative spelling of every field it publishes.
- **USAspending** — republishes the reports, with the place of performance, the officers and the fiscal-year framing SAM.gov does not publish.

Where both publish a field, SAM.gov's value wins; USAspending fills the rest. Amounts are served exactly as published, with `amount_suspect` flagging the implausible ones.

## Identifiers

- `key` (subaward): the report UUID, SAM.gov's `subAwardReportNumber` and USAspending's `subaward_sam_report_id`, lowercase. `GET /api/subawards/{key}/`. Keys from before API 5.15.0 were integers and redirect until 2027-04-30; see [Keys](../api-reference/subawards.md#keys).
- `award_key` (prime award): the canonical identifier of the prime contract or IDV, the same award-key convention as `/api/contracts/{key}/` and `/api/idvs/{key}/`.
- `prime_recipient_id`, `recipient_id`, `recipient_parent_id`: the entity ids (the `uuid` of `/api/entities/`) minted from the prime, subawardee and subawardee-parent UEIs; `null` when the report carries no UEI.
- `place_of_performance_id`: the place record the subaward's place of performance resolves to, the same place dimension the award resources use.

**Note**: The full set of fields is available via the `shape` query parameter. See [Response Shaping](../guides/patterns/response-shaping.md) for details.

## Update Frequency

Subaward reports are refreshed **daily** from the SAM.gov subcontract feed and USAspending's daily files, and reconciled against USAspending's full-year archives on each new pull.

## Fields

| Field | Type | Description | Source |
| ----- | ---- | ----------- | ------ |
| `key` | UUID | The report UUID. | SAM.gov / USAspending |
| `award_key` | String | Canonical identifier of the prime award. | USAspending / Tango |
| `piid` | String | Prime award PIID. | SAM.gov / USAspending |
| `prime_awardee_uei` | String | Prime awardee UEI. | SAM.gov / USAspending |
| `prime_recipient_id` | UUID | The prime awardee's entity id. | Tango (derived) |
| `recipient_uei` | String | Subawardee UEI. | SAM.gov / USAspending |
| `recipient_id` | UUID | The subawardee's entity id. | Tango (derived) |
| `recipient_parent_uei` | String | Subawardee parent UEI. | SAM.gov / USAspending |
| `recipient_parent_id` | UUID | The subawardee parent's entity id. | Tango (derived) |
| `place_of_performance_id` | UUID | The place-of-performance record. | Tango (derived) |
| `pop_cd_original` | String | Place-of-performance congressional district as reported. | USAspending |
| `pop_cd_current` | String | Place-of-performance congressional district under current boundaries. | USAspending |
| `amount_suspect` | Boolean | The reported amount is not plausibly a subcontract; see below. | Tango (derived) |
| `retired_at` | Timestamp | When the report stopped being published; `null` while live. | Tango (derived) |
| `usaspending_permalink` | String | Link to the subaward on USAspending. | USAspending |

### `amount_suspect`

`true` when either the amount is at or above one billion dollars, or the amount's digit string is itself written twice (`25092509` for `2509`), a known serialization defect in the reporting system. The amount is served as published either way; this flag says whether to trust it.

### `retired_at`

Set when USAspending published the report and its newest full-year archive no longer does, with no re-filing on SAM.gov since; or when a later archive pull no longer carries the report at all. The timestamp is when Tango first saw the report gone, and it stays put; a report that reappears has it cleared. A report only SAM.gov holds is never retired. Lists omit retired reports unless `include_retired=true`.

## Expansions (via `shape`)

- `subaward_details` – `description`, `type`, `number`, `amount`, `action_date`, `fiscal_year`
- `fsrs_details` – `last_modified_date` (timestamp of the report's last modification), `id` (the report UUID), `year`, `month`
- `place_of_performance` – `city`, `state` (two-letter code), `zip`, `country_code`, from the place record
- `highly_compensated_officers` – `name`, `amount`, up to five
- `prime_recipient` – `uei`, `display_name`, from the entity record
- `subaward_recipient` – `uei`, `display_name`, `duns`, from the entity record; an unregistered subawardee returns its `uei` with `display_name: null`, and `duns` is always `null`
- `awarding_office` / `funding_office` – office fields, from the prime award

## Data Sources

- **SAM.gov** – Subcontract reports: the report, the prime, the subawardee and its parent, the officers.
- **USAspending** – The same reports with the place of performance, the officers, the fiscal year and the permalink.
- **Tango** – `award_key`, the entity and place ids, `amount_suspect`, `retired_at`, and the arbitration between the two feeds.

## Usage Notes

- **Use `key` for subaward lookups.** Use `award_key` to link to the prime contract or IDV.
- **Scoped lists:** `/api/contracts/{key}/subawards/` lists subawards under a contract; `/api/entities/{uei}/subawards/` lists those where the entity is the subawardee.
- **Several reports can describe one subcontract.** A prime re-files a report when it amends or re-reports a subcontract, so the same prime award, subaward number and subawardee can appear under several keys with different action dates and amounts; summing `amount` across them overstates.
