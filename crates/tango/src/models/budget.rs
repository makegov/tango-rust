//! `BudgetSourceAnomaly`: one element of a budget account's `source_anomalies` list, with the source rows behind it.

use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use tango_derive::ShapedRecord;

/// One problem found in the source data behind a budget-account row.
///
/// One element of a [`BudgetAccountRecord`](crate::models::BudgetAccountRecord)'s [`source_anomalies`](crate::models::BudgetAccountRecord::source_anomalies), which is empty when the row is clean.
///
/// `code` is an open set, so match on the strings you know and treat anything else as a new kind of anomaly.
/// Known codes: `contract_exceeds_obligations` (contract obligations reported above the account's obligations, so `contract_obligated` is capped), `assistance_exceeds_obligations` and `contract_without_obligations` (both flagged, the served values unchanged).
///
/// Every field is optional, and unknown server-side fields fall through to [`extra`](Self::extra).
#[derive(Debug, Clone, Default, Serialize, ShapedRecord, PartialEq)]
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

/// Where a [`BudgetSourceAnomaly`] came from.
#[derive(Debug, Clone, Default, Serialize, ShapedRecord, PartialEq)]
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

/// One source row behind a [`BudgetSourceAnomaly`].
#[derive(Debug, Clone, Default, Serialize, ShapedRecord, PartialEq)]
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::BudgetAccountRecord;
    use serde_json::json;

    fn anomalies(v: Value) -> Vec<BudgetSourceAnomaly> {
        let rec: BudgetAccountRecord = serde_json::from_value(v).expect("decode");
        assert!(rec.extra.is_empty(), "{:?}", rec.extra);
        rec.source_anomalies.expect("source_anomalies")
    }

    #[test]
    fn decodes_a_capped_contract_anomaly_with_source_rows() {
        let got = anomalies(json!({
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
        let got = anomalies(json!({"source_anomalies": [{"code": "something_new"}]}));
        assert_eq!(got[0].code.as_deref(), Some("something_new"));
        assert!(got[0].source.is_none());
    }

    #[test]
    fn a_clean_row_is_empty_and_absent_or_null_is_none() {
        assert!(anomalies(json!({"source_anomalies": []})).is_empty());
        for v in [json!({}), json!({"source_anomalies": null})] {
            let rec: BudgetAccountRecord = serde_json::from_value(v).expect("decode");
            assert_eq!(rec.source_anomalies, None);
        }
    }

    #[test]
    fn amounts_sent_as_strings_decode() {
        let got = anomalies(json!({"source_anomalies": [{
            "reported_value": "73470455401.80",
            "served_value": null,
            "source": {"rows": [{"transaction_obligated_amount": "-12.5"}]}
        }]}));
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
    fn a_non_list_stays_in_extra() {
        let rec: BudgetAccountRecord =
            serde_json::from_value(json!({"source_anomalies": "oops"})).expect("decode");
        assert_eq!(rec.source_anomalies, None);
        assert_eq!(rec.extra.get("source_anomalies"), Some(&json!("oops")));
    }

    #[test]
    fn data_through_period_decodes_as_a_whole_number() {
        for (sent, want) in [
            (json!(9), Some(9)),
            (json!("12"), Some(12)),
            (Value::Null, None),
        ] {
            let rec: BudgetAccountRecord =
                serde_json::from_value(json!({ "data_through_period": sent })).expect("decode");
            assert_eq!(rec.data_through_period, want);
        }
    }
}
