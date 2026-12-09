//! `BudgetAccountRecord`: budget accounts at `/api/budget/accounts/`, with the `BudgetSourceAnomaly` rows of their `source_anomalies` list.

use crate::models::de::shaped_record;
use crate::models::OrganizationOfficePayload;
use crate::Record;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// One problem found in the source data behind a budget-account row.
    ///
    /// One element of a [`BudgetAccountRecord`]'s [`source_anomalies`](BudgetAccountRecord::source_anomalies), which is empty when the row is clean.
    /// [`BudgetSourceAnomaly::from_record`] decodes the same list from a raw row.
    ///
    /// `code` is an open set, so match on the strings you know and treat anything else as a new kind of anomaly.
    /// Known codes: `contract_exceeds_obligations` (contract obligations reported above the account's obligations, so `contract_obligated` is capped), `assistance_exceeds_obligations` and `contract_without_obligations` (both flagged, the served values unchanged).
    ///
    /// Every field is optional, and unknown server-side fields fall through to [`extra`](Self::extra).
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct BudgetSourceAnomaly {
        /// What kind of anomaly this is, e.g. `"contract_exceeds_obligations"`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub code: Option<String>,

        /// The row field the anomaly is about, e.g. `"contract_obligated"`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub field: Option<String>,

        /// The field whose value [`field`](Self::field) was checked against, e.g. `"obligated_total"`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub bound_field: Option<String>,

        /// What was done about it: `"capped"` (the served value was reduced to the bound) or `"flagged"` (served unchanged).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub action: Option<String>,

        /// The value the source data reported.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub reported_value: Option<f64>,

        /// The value the API serves for [`field`](Self::field).
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub served_value: Option<f64>,

        /// Short description of the most likely cause.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub likely_cause: Option<String>,

        /// Every served field the anomaly affects, including values derived from [`field`](Self::field).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub affected_fields: Option<Vec<String>>,

        /// Human-readable explanation.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub message: Option<String>,

        /// The source rows behind the anomaly.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub source: Option<BudgetSourceAnomalySource>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten, default)]
        pub extra: HashMap<String, Value>,
    }
}

/// Read the `data_through_period` field of a budget-account [`Record`]: the File A fiscal period (1-12) the account-year's figures run through.
///
/// Below 12 the fiscal year is partial.
/// Returns `None` when the row has no File A data (null), the field is not in the requested shape, or the value is not a whole number from 0 to 255.
pub fn budget_data_through_period(record: &Record) -> Option<u8> {
    record
        .get("data_through_period")
        .and_then(Value::as_u64)
        .and_then(|n| u8::try_from(n).ok())
}

impl BudgetSourceAnomaly {
    /// Decode the `source_anomalies` field of a budget-account [`Record`].
    ///
    /// Returns an empty list when the field is absent (not in the requested shape) or null, and an error when it is present but not a list of anomaly objects.
    pub fn from_record(record: &Record) -> serde_json::Result<Vec<Self>> {
        match record.get("source_anomalies") {
            None | Some(Value::Null) => Ok(Vec::new()),
            Some(v) => serde_json::from_value(v.clone()),
        }
    }
}

shaped_record! {
    /// Where a [`BudgetSourceAnomaly`] came from.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct BudgetSourceAnomalySource {
        /// The source dataset the rows were read from.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub dataset: Option<String>,

        /// Fiscal year of the source rows.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fiscal_year: Option<i64>,

        /// The source rows that account for the anomaly.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub rows: Option<Vec<BudgetSourceAnomalyRow>>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten, default)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// One source row behind a [`BudgetSourceAnomaly`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct BudgetSourceAnomalyRow {
        /// Fiscal period (month of the fiscal year) the row was reported in.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fiscal_period: Option<i64>,

        /// Award PIID.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub piid: Option<String>,

        /// Parent award PIID, for an order under an IDV.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub parent_piid: Option<String>,

        /// Treasury Account Symbol the row was reported against.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub tas: Option<String>,

        /// Reporting agency identifier.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub reporting_agency_id: Option<String>,

        /// Obligated amount the row reports.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub transaction_obligated_amount: Option<f64>,

        /// Which source file the row came from.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub file_c_source: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten, default)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// One federal budget account for one fiscal year.
    ///
    /// Returned by [`Client::list_budget_accounts`](crate::Client::list_budget_accounts) and [`Client::get_budget_account`](crate::Client::get_budget_account).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct BudgetAccountRecord {
        /// `budgetary`, `credit_financing`, `request_only` or `proposed`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub account_category: Option<String>,

        /// Short excerpt from the appendix narrative.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub account_narrative_excerpt: Option<String>,

        /// Human-readable account name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub account_title: Option<String>,

        /// `contract_obligated / requested_contractual_services`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub actual_vs_requested_contract: Option<f64>,

        /// Same, bounded.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub actual_vs_requested_contract_capped: Option<f64>,

        /// `true` when the cap was applied.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub actual_vs_requested_contract_capped_flag: Option<bool>,

        /// 3-character CGAC of the owning agency.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency_code: Option<String>,

        /// Full name of the owning agency.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency_name: Option<String>,

        /// The `appendix` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub appendix: Option<BudgetAccountAppendix>,

        /// URL to the President's Budget Appendix PDF for this account.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub appendix_pdf_url: Option<String>,

        /// Amount OMB has apportioned (released to the agency to spend).
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub apportioned: Option<f64>,

        /// Apportioned to enacted pct.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub apportioned_to_enacted_pct: Option<f64>,

        /// Apportioned to enacted pct capped.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub apportioned_to_enacted_pct_capped: Option<f64>,

        /// Apportioned to enacted pct capped flag.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub apportioned_to_enacted_pct_capped_flag: Option<bool>,

        /// Obligations attributable to financial assistance (grants, loans, etc.).
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub assistance_obligated: Option<f64>,

        /// Outlays attributable to financial assistance.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub assistance_outlayed: Option<f64>,

        /// `true` when the cap was applied.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub assistance_share_capped_flag: Option<bool>,

        /// `assistance_obligated / obligated_total`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub assistance_share_of_obligated: Option<f64>,

        /// Same ratio, bounded.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub assistance_share_of_obligated_capped: Option<f64>,

        /// Attribution confidence.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub attribution_confidence: Option<String>,

        /// Attribution status.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub attribution_status: Option<String>,

        /// `next_year_requested_ba - enacted_ba` (absolute dollar change).
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub ba_growth_next_year: Option<f64>,

        /// Relative change (`(next - current) / current`).
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub ba_growth_next_year_pct: Option<f64>,

        /// Budget enforcement category: `Discretionary`, `Mandatory`, or `Net interest`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub bea_category: Option<String>,

        /// Bureau / sub-agency name as published in the source.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub bureau_name: Option<String>,

        /// Obligations attributable to contract awards (FPDS).
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_obligated: Option<f64>,

        /// 5-year CAGR of contract obligations.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_obligated_5yr_cagr: Option<f64>,

        /// Contract obligated estimated.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_obligated_estimated: Option<f64>,

        /// Year-over-year change in contract-side obligations.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_obligated_yoy_pct: Option<f64>,

        /// Outlays attributable to contract awards.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_outlayed: Option<f64>,

        /// `true` when the cap was applied to this row.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_share_capped_flag: Option<bool>,

        /// `contract_obligated / obligated_total`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_share_of_obligated: Option<f64>,

        /// Same ratio, bounded for sort/filter stability.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_share_of_obligated_capped: Option<f64>,

        /// Standard timestamps.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub created: Option<String>,

        /// File A fiscal period (1–12) the account-year's figures run through.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub data_through_period: Option<i64>,

        /// Budget authority enacted by Congress.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub enacted_ba: Option<f64>,

        /// 5-year compound annual growth rate of enacted BA.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub enacted_ba_5yr_cagr: Option<f64>,

        /// Year-over-year change in enacted BA vs prior FY.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub enacted_ba_yoy_pct: Option<f64>,

        /// Enacted to requested pct.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub enacted_to_requested_pct: Option<f64>,

        /// Enacted to requested pct capped.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub enacted_to_requested_pct_capped: Option<f64>,

        /// Enacted to requested pct capped flag.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub enacted_to_requested_pct_capped_flag: Option<bool>,

        /// Canonical key.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub federal_account_symbol: Option<String>,

        /// Fiscal year of the snapshot.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub fiscal_year: Option<i64>,

        /// ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub id: Option<i64>,

        /// Modified (ISO 8601 timestamp).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub modified: Option<String>,

        /// Distinct contract count under this account-year.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub n_contracts: Option<i64>,

        /// Distinct grant count under this account-year.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub n_grants: Option<i64>,

        /// Distinct UEIs receiving contract dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub n_unique_contract_recipients: Option<i64>,

        /// Distinct recipient count on the assistance side.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub n_unique_grant_recipients: Option<i64>,

        /// The `narratives` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub narratives: Option<Vec<BudgetAccountNarrative>>,

        /// BA requested for the following fiscal year.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub next_year_requested_ba: Option<f64>,

        /// Obligated to apportioned pct.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligated_to_apportioned_pct: Option<f64>,

        /// Obligated to apportioned pct capped.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligated_to_apportioned_pct_capped: Option<f64>,

        /// Obligated to apportioned pct capped flag.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligated_to_apportioned_pct_capped_flag: Option<bool>,

        /// Obligated to enacted pct.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligated_to_enacted_pct: Option<f64>,

        /// Obligated to enacted pct capped.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligated_to_enacted_pct_capped: Option<f64>,

        /// Obligated to enacted pct capped flag.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligated_to_enacted_pct_capped_flag: Option<bool>,

        /// Total obligated against this account.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligated_total: Option<f64>,

        /// Year-over-year change in total obligations.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligated_yoy_pct: Option<f64>,

        /// `On-budget` or `Off-budget`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub on_off_budget: Option<String>,

        /// The `organization` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub organization: Option<OrganizationOfficePayload>,

        /// Organization ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub organization_id: Option<String>,

        /// Outlayed to obligated pct.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub outlayed_to_obligated_pct: Option<f64>,

        /// Outlayed to obligated pct capped.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub outlayed_to_obligated_pct_capped: Option<f64>,

        /// Outlayed to obligated pct capped flag.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub outlayed_to_obligated_pct_capped_flag: Option<bool>,

        /// Total outlayed (cash actually paid).
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub outlayed_total: Option<f64>,

        /// Budget authority requested by the President.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub requested_ba: Option<f64>,

        /// Object-class amount requested for contractual services.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub requested_contractual_services: Option<f64>,

        /// Ratio of requested personnel comp to total request.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub requested_personnel_share: Option<f64>,

        /// Source anomalies.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub source_anomalies: Option<Vec<BudgetSourceAnomaly>>,

        /// OMB budget subfunction code (e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub subfunction_code: Option<String>,

        /// Lightweight name-only list of top contract recipients.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub top_contract_recipients: Option<Vec<String>>,

        /// Lightweight name-only list of top grant recipients.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub top_grant_recipients: Option<Vec<String>>,

        /// Obligations that don't match either FPDS or USAspending assistance — internal transfers, misclassified rows, etc.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub unlinked_obligated: Option<f64>,

        /// Apportioned but not yet obligated.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub unobligated_balance: Option<f64>,

        /// Unobligated pct.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub unobligated_pct: Option<f64>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `appendix` expand on a [`BudgetAccountRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct BudgetAccountAppendix {
        /// Agency code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency_code: Option<String>,

        /// Appendix granule ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub appendix_granule_id: Option<String>,

        /// Appendix pdf URL.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub appendix_pdf_url: Option<String>,

        /// Federal account symbol.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub federal_account_symbol: Option<String>,

        /// Fiscal year.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub fiscal_year: Option<i64>,

        /// Has object classification.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub has_object_classification: Option<bool>,

        /// Has program financing.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub has_program_financing: Option<bool>,

        /// N program activities.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub n_program_activities: Option<i64>,

        /// Narrative length.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub narrative_length: Option<i64>,

        /// On off budget.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub on_off_budget: Option<String>,

        /// Request.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub request: Option<Value>,

        /// Subfunction code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub subfunction_code: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `narratives` expand on a [`BudgetAccountRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct BudgetAccountNarrative {
        /// Account code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub account_code: Option<String>,

        /// Account heading.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub account_heading: Option<String>,

        /// Agency code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency_code: Option<String>,

        /// Agency title.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency_title: Option<String>,

        /// Appropriations length.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub appropriations_length: Option<i64>,

        /// Appropriations text.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub appropriations_text: Option<String>,

        /// Budget year.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub budget_year: Option<i64>,

        /// Bureau title.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub bureau_title: Option<String>,

        /// Date issued (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub date_issued: Option<String>,

        /// Federal account symbol.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub federal_account_symbol: Option<String>,

        /// Fiscal year.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub fiscal_year: Option<i64>,

        /// Fund type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub fund_type: Option<String>,

        /// Granule ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub granule_id: Option<String>,

        /// Granule title.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub granule_title: Option<String>,

        /// Narrative ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub narrative_id: Option<String>,

        /// Narrative length.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub narrative_length: Option<i64>,

        /// Narrative text.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub narrative_text: Option<String>,

        /// Notes.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub notes: Option<Vec<String>>,

        /// On off budget.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub on_off_budget: Option<String>,

        /// Source URL.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub source_url: Option<String>,

        /// Subaccount code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub subaccount_code: Option<String>,

        /// Subfunction code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub subfunction_code: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn record(v: Value) -> Record {
        v.as_object().cloned().expect("object")
    }

    #[test]
    fn decodes_a_capped_contract_anomaly_with_source_rows() {
        let r = record(json!({
            "federal_account_symbol": "020-4159",
            "source_anomalies": [{
                "code": "contract_exceeds_obligations",
                "field": "contract_obligated",
                "bound_field": "obligated_total",
                "action": "capped",
                "reported_value": 73_470_455_401.8,
                "served_value": 4_748_670_061.77,
                "likely_cause": "unit error",
                "affected_fields": ["contract_obligated", "contract_share_of_obligated_capped"],
                "message": "reported contracts exceed obligations",
                "new_key": 1,
                "source": {
                    "dataset": "file_c",
                    "fiscal_year": 2025,
                    "rows": [{
                        "fiscal_period": 6,
                        "piid": "P1",
                        "parent_piid": null,
                        "tas": "020-2025/2025-4159",
                        "reporting_agency_id": "020",
                        "transaction_obligated_amount": 68_721_785_340.03,
                        "file_c_source": "award_financial"
                    }]
                }
            }]
        }));
        let got = BudgetSourceAnomaly::from_record(&r).expect("decode");
        assert_eq!(got.len(), 1);
        let a = &got[0];
        assert_eq!(a.code.as_deref(), Some("contract_exceeds_obligations"));
        assert_eq!(a.action.as_deref(), Some("capped"));
        assert_eq!(a.reported_value, Some(73_470_455_401.8));
        assert_eq!(a.served_value, Some(4_748_670_061.77));
        assert_eq!(a.affected_fields.as_ref().map(Vec::len), Some(2));
        assert_eq!(a.extra.get("new_key"), Some(&json!(1)));
        let src = a.source.as_ref().expect("source");
        assert_eq!(src.fiscal_year, Some(2025));
        let row = &src.rows.as_ref().expect("rows")[0];
        assert_eq!(row.fiscal_period, Some(6));
        assert_eq!(row.parent_piid, None);
        assert_eq!(row.reporting_agency_id.as_deref(), Some("020"));
        assert_eq!(row.transaction_obligated_amount, Some(68_721_785_340.03));
    }

    #[test]
    fn sparse_anomaly_and_unknown_code_decode() {
        let r = record(json!({"source_anomalies": [{"code": "something_new"}]}));
        let got = BudgetSourceAnomaly::from_record(&r).expect("decode");
        assert_eq!(got[0].code.as_deref(), Some("something_new"));
        assert!(got[0].source.is_none());
    }

    #[test]
    fn clean_absent_and_null_are_empty() {
        for v in [
            json!({"source_anomalies": []}),
            json!({}),
            json!({"source_anomalies": null}),
        ] {
            assert!(BudgetSourceAnomaly::from_record(&record(v))
                .expect("decode")
                .is_empty());
        }
    }

    #[test]
    fn amounts_sent_as_strings_decode() {
        let r = record(json!({"source_anomalies": [{
            "reported_value": "73470455401.80",
            "served_value": null,
            "source": {"rows": [{"transaction_obligated_amount": "-12.5"}]}
        }]}));
        let got = BudgetSourceAnomaly::from_record(&r).expect("decode");
        assert_eq!(got[0].reported_value, Some(73_470_455_401.8));
        assert_eq!(got[0].served_value, None);
        let rows = got[0]
            .source
            .as_ref()
            .and_then(|s| s.rows.as_ref())
            .expect("rows");
        assert_eq!(rows[0].transaction_obligated_amount, Some(-12.5));
    }

    #[test]
    fn non_list_is_an_error() {
        let r = record(json!({"source_anomalies": "oops"}));
        assert!(BudgetSourceAnomaly::from_record(&r).is_err());
    }
}
