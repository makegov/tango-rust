//! `FiscalYearObligation` — typed view of the `obligations_by_fiscal_year` shape expand on contracts, IDVs, OTAs and OT IDVs.

use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use tango_derive::ShapedRecord;

/// One federal fiscal year of an award's obligations, from the `obligations_by_fiscal_year(fiscal_year,obligated)` shape expand (Tango API 5.11.0).
///
/// The expand sums the award's transactions per federal fiscal year (October 1 starts the next fiscal year), oldest year first, each rounded to cents.
/// A de-obligation nets against its own year, so a year can be zero or negative.
/// It is returned only when named in `shape`: no default shape includes it.
/// It is always null on IDVs and OT IDVs, whose transactions report a running lifetime total rather than each action's obligation.
/// It is the element type of `obligations_by_fiscal_year` on [`ContractRecord`](crate::models::ContractRecord), [`IDVRecord`](crate::models::IDVRecord), [`OTARecord`](crate::models::OTARecord), and [`OTIDVRecord`](crate::models::OTIDVRecord).
#[derive(Debug, Clone, Default, Serialize, ShapedRecord, PartialEq)]
pub struct FiscalYearObligation {
    /// The federal fiscal year, e.g. `2025` for October 2024 through September 2025.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fiscal_year: Option<i64>,

    /// Net obligations in that fiscal year, in dollars, rounded to cents.
    #[serde(
        default,
        deserialize_with = "crate::models::de::float",
        skip_serializing_if = "Option::is_none"
    )]
    pub obligated: Option<f64>,

    /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
    #[serde(flatten, default)]
    pub extra: HashMap<String, Value>,
}

#[cfg(test)]
mod tests {
    use crate::models::ContractRecord;
    use serde_json::json;

    #[test]
    fn decodes_years_in_order_including_a_negative_year() {
        let rec: ContractRecord = serde_json::from_value(json!({
            "key": "CONT_AWD_1",
            "obligations_by_fiscal_year": [
                {"fiscal_year": 2024, "obligated": 125_000.5},
                {"fiscal_year": 2025, "obligated": -1_200.0},
                {"fiscal_year": 2026, "obligated": "300.25"}
            ]
        }))
        .expect("decode");
        let years = rec.obligations_by_fiscal_year.expect("present");
        assert_eq!(years.len(), 3);
        assert_eq!(years[0].fiscal_year, Some(2024));
        assert_eq!(years[0].obligated, Some(125_000.5));
        assert_eq!(years[1].obligated, Some(-1_200.0));
        assert_eq!(years[2].obligated, Some(300.25));
        assert!(rec.extra.is_empty());
    }

    #[test]
    fn null_and_absent_are_none() {
        for v in [json!({"obligations_by_fiscal_year": null}), json!({})] {
            let rec: ContractRecord = serde_json::from_value(v).expect("decode");
            assert_eq!(rec.obligations_by_fiscal_year, None);
            assert!(rec.extra.is_empty());
        }
    }

    #[test]
    fn a_non_list_stays_in_extra() {
        let sent = json!({"fiscal_year": 2025});
        let rec: ContractRecord =
            serde_json::from_value(json!({ "obligations_by_fiscal_year": sent })).expect("decode");
        assert_eq!(rec.obligations_by_fiscal_year, None);
        assert_eq!(rec.extra.get("obligations_by_fiscal_year"), Some(&sent));
    }
}
