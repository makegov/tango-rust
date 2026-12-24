//! Decode tests for payloads whose sample rows matter beyond the generated `records` tests: an assistance award's default shape and sub-route rows, an award's fiscal-year obligations, a budget account's source anomalies, a SLED revision's changes, an exclusion's SAM.gov blocks, a Federal Register document's agencies, an IDV's period of performance, and a DIBBS RFQ's procurement history.

fn day(y: i32, m: u32, d: u32) -> Option<tango::chrono::NaiveDate> {
    tango::chrono::NaiveDate::from_ymd_opt(y, m, d)
}

fn utc(text: &str) -> Option<tango::chrono::DateTime<tango::chrono::Utc>> {
    tango::chrono::DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|t| t.with_timezone(&tango::chrono::Utc))
}

mod assistance {
    use super::{day, utc};
    use serde_json::{json, Value};
    use tango::models::{AssistanceAwardListing, AssistanceAwardRecord, AssistanceTransaction};

    fn default_shape_award() -> Value {
        json!({
            "assistance_listing": {"number": "20.823", "title": "Port Infrastructure Development Program"},
            "assistance_type": {"code": "F001", "description": "Grant"},
            "award_date": "2026-10-19",
            "awarding_office": {
                "organization_id": "261f885d-c8b6-5e0d-b2f8-e0799a4e1de2",
                "office_code": "69A334",
                "office_name": "MARITIME ADMINISTRATION",
                "agency_code": "6938",
                "agency_name": "MARITIME ADMINISTRATION",
                "department_code": "069",
                "department_name": "TRANSPORTATION, DEPARTMENT OF"
            },
            "cfda_number": "20.823",
            "face_value_of_loan": 0.0,
            "fain": "693JF72640002",
            "fiscal_year": 2027,
            "funding_office": {"office_code": "69A334", "department_code": "069"},
            "key": "ASST_NON_693JF72640002_069",
            "loan_subsidy_cost": 0.0,
            "obligated": 2_000_000.0,
            "period_of_performance": {"start_date": "2026-10-19", "current_end_date": "2029-04-30"},
            "place_of_performance": {
                "city_name": "MOBILE",
                "code": "AL36633",
                "country": "USA",
                "county_fips": "01097",
                "county_name": "MOBILE",
                "foreign_location": null,
                "scope": "SINGLE ZIP CODE",
                "state_code": "AL",
                "state_fips": "01",
                "state_name": "ALABAMA",
                "zip_code": "36633",
                "zip_plus_four": "1588"
            },
            "pragmatic_obligations": 2_000_000.0,
            "recipient": {
                "uuid": "510bd6cc-9840-5adb-98d1-d8e5f74dff6b",
                "uei": "EKPQAJKKV549",
                "duns": null,
                "legal_business_name": "CITY OF CRISFIELD",
                "legal_business_name_raw": "CITY OF CRISFIELD",
                "county": "SOMERSET",
                "congressional_district": "MD-01",
                "congressional_district_original": "MD-01",
                "highest_owner": {
                    "uei": null,
                    "duns": null,
                    "legal_business_name": null,
                    "legal_business_name_raw": "CITY OF CRISFIELD"
                },
                "business_types": [{"code": "A", "description": "State Government"}]
            },
            "record_type": "2",
            "title": "AWARD PURPOSE THE PROJECT INCLUDES ELECTRICAL…",
            "uri": null,
            "former_award_keys": ["ASST_NON_OLD_069"]
        })
    }

    #[test]
    fn award_decodes_every_default_shape_field() {
        let rec: AssistanceAwardRecord =
            serde_json::from_value(default_shape_award()).expect("decode");
        assert_eq!(rec.key.as_deref(), Some("ASST_NON_693JF72640002_069"));
        assert_eq!(rec.fain.as_deref(), Some("693JF72640002"));
        assert_eq!(rec.uri, None);
        assert_eq!(rec.award_date, day(2026, 10, 19));
        assert_eq!(rec.fiscal_year, Some(2027));
        let kind = rec.assistance_type.as_ref().expect("assistance_type");
        assert_eq!(kind.code.as_deref(), Some("F001"));
        assert_eq!(kind.description.as_deref(), Some("Grant"));
        assert_eq!(rec.record_type.as_deref(), Some("2"));
        assert_eq!(rec.cfda_number.as_deref(), Some("20.823"));
        assert_eq!(
            rec.assistance_listing
                .as_ref()
                .and_then(|l| l.title.as_deref()),
            Some("Port Infrastructure Development Program")
        );
        assert_eq!(
            rec.title.as_deref(),
            Some("AWARD PURPOSE THE PROJECT INCLUDES ELECTRICAL…")
        );
        assert_eq!(rec.obligated, Some(2_000_000.0));
        assert_eq!(rec.pragmatic_obligations, Some(2_000_000.0));
        assert_eq!(rec.face_value_of_loan, Some(0.0));
        assert_eq!(rec.loan_subsidy_cost, Some(0.0));
        let office = rec.awarding_office.as_ref().expect("awarding_office");
        assert_eq!(
            office.organization_id.as_deref(),
            Some("261f885d-c8b6-5e0d-b2f8-e0799a4e1de2")
        );
        assert_eq!(
            office.department_name.as_deref(),
            Some("TRANSPORTATION, DEPARTMENT OF")
        );
        assert_eq!(
            rec.funding_office
                .as_ref()
                .and_then(|o| o.office_code.as_deref()),
            Some("69A334")
        );
        let recipient = rec.recipient.as_ref().expect("recipient");
        assert_eq!(recipient.uei.as_deref(), Some("EKPQAJKKV549"));
        assert_eq!(recipient.duns, None);
        assert_eq!(recipient.congressional_district.as_deref(), Some("MD-01"));
        assert_eq!(
            recipient
                .highest_owner
                .as_ref()
                .and_then(|o| o.legal_business_name_raw.as_deref()),
            Some("CITY OF CRISFIELD")
        );
        let types = recipient.business_types.as_deref().expect("business_types");
        assert_eq!(types[0].code.as_deref(), Some("A"));
        assert_eq!(types[0].description.as_deref(), Some("State Government"));
        let place = rec.place_of_performance.as_ref().expect("place");
        assert_eq!(place.state_code.as_deref(), Some("AL"));
        assert_eq!(place.zip_plus_four.as_deref(), Some("1588"));
        assert_eq!(place.foreign_location, None);
        let period = rec.period_of_performance.as_ref().expect("period");
        assert_eq!(period.current_end_date, day(2029, 4, 30));
        assert_eq!(
            rec.former_award_keys.as_deref(),
            Some(&["ASST_NON_OLD_069".to_string()][..])
        );
        assert!(rec.extra.is_empty());
    }

    #[test]
    fn assistance_type_leaf_decodes_as_a_bare_code() {
        let rec: AssistanceAwardRecord =
            serde_json::from_value(json!({"key": "K", "assistance_type": "F003"})).expect("decode");
        let kind = rec.assistance_type.expect("assistance_type");
        assert_eq!(kind.code.as_deref(), Some("F003"));
        assert_eq!(kind.description, None);
    }

    #[test]
    fn null_recipient_on_an_aggregate_record_is_none() {
        let rec: AssistanceAwardRecord = serde_json::from_value(
            json!({"key": "K", "record_type": "1", "recipient": null, "assistance_type": null}),
        )
        .expect("decode");
        assert_eq!(rec.recipient, None);
        assert_eq!(rec.assistance_type, None);
    }

    #[test]
    fn award_round_trips_without_reintroducing_absent_keys() {
        let rec = AssistanceAwardRecord {
            key: Some("K".into()),
            obligated: Some(1.5),
            ..Default::default()
        };
        let value = serde_json::to_value(&rec).expect("serialize");
        assert_eq!(value, json!({"key": "K", "obligated": 1.5}));
    }

    #[test]
    fn transaction_decodes_every_field() {
        let tx: AssistanceTransaction = serde_json::from_value(json!({
            "key": "6938_693JF72640002_-NONE-_20.823_-NONE-",
            "modification_number": null,
            "transaction_date": "2026-10-19",
            "action_type": "A1",
            "assistance_type_code": "F001",
            "correction_delete_indicator": null,
            "cfda_number": "20.823",
            "obligated": 2_000_000.0,
            "pragmatic_obligations": 2_000_000.0,
            "non_federal_funding_amount": 500_000.0,
            "indirect_cost_federal_share_amount": 0.0,
            "face_value_of_loan": 0.0,
            "loan_subsidy_cost": "12.50",
            "award_amount_basis": "A01",
            "award_recipient_basis": "R01",
            "action_date_fiscal_year": 2027,
            "last_modified_date": "2026-10-20T13:59:38Z",
            "initial_report_date": "2026-10-20T13:59:38Z"
        }))
        .expect("decode");
        assert_eq!(
            tx.key.as_deref(),
            Some("6938_693JF72640002_-NONE-_20.823_-NONE-")
        );
        assert_eq!(tx.modification_number, None);
        assert_eq!(tx.action_type.as_deref(), Some("A1"));
        assert_eq!(tx.assistance_type_code.as_deref(), Some("F001"));
        assert_eq!(tx.non_federal_funding_amount, Some(500_000.0));
        assert_eq!(tx.loan_subsidy_cost, Some(12.5));
        assert_eq!(tx.award_recipient_basis.as_deref(), Some("R01"));
        assert_eq!(tx.action_date_fiscal_year, Some(2027));
        assert_eq!(tx.initial_report_date, utc("2026-10-20T13:59:38Z"));
        assert!(tx.extra.is_empty());
    }

    #[test]
    fn listing_decodes_every_field() {
        let listing: AssistanceAwardListing = serde_json::from_value(json!({
            "cfda_number": "20.823",
            "is_primary": true,
            "obligated": 2_000_000.0,
            "pragmatic_obligations": 2_000_000.0,
            "non_federal_funding_amount": 500_000.0,
            "indirect_cost_federal_share_amount": 0.0,
            "face_value_of_loan": 0.0,
            "loan_subsidy_cost": 0.0,
            "transactions_count": 1,
            "first_action_date": "2026-10-19",
            "last_action_date": "2026-10-19"
        }))
        .expect("decode");
        assert_eq!(listing.cfda_number.as_deref(), Some("20.823"));
        assert_eq!(listing.is_primary, Some(true));
        assert_eq!(listing.obligated, Some(2_000_000.0));
        assert_eq!(listing.transactions_count, Some(1));
        assert_eq!(listing.last_action_date, day(2026, 10, 19));
        assert!(listing.extra.is_empty());
    }
}

mod fiscal_year_obligations {
    use serde_json::json;
    use tango::models::ContractRecord;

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

mod budget_source_anomalies {
    use serde_json::{json, Value};
    use tango::models::{BudgetAccountRecord, BudgetSourceAnomaly};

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

mod idv_child_transactions {
    use super::{day, utc};
    use serde_json::json;
    use tango::models::IDVRecord;

    #[test]
    fn an_older_snapshot_decodes_every_source_column_typed() {
        let idv: IDVRecord = serde_json::from_value(json!({
            "key": "CONT_IDV_EXAMPLE0001_9700",
            "awards": [{
                "key": "CONT_AWD_EXAMPLE0002_9700_EXAMPLE0001_9700",
                "transactions": [{
                    "action_type": "M",
                    "approval_date": "2009-06-15",
                    "approved_by": "approver@agency.gov",
                    "base_and_all_options_value": 125_000.5,
                    "base_and_exercised_options_value": 100_000.0,
                    "closed_by": "closer@agency.gov",
                    "closed_date": "2011-02-01",
                    "closed_status": "Y",
                    "contingency_humanitarian_or_peacekeeping_operation": "X",
                    "created_by": "creator@agency.gov",
                    "created_date": "2009-06-12",
                    "current_completion_date": "2010-06-30",
                    "description": "FUNDING ACTION",
                    "domestic_or_foreign_entity": null,
                    "last_date_to_order": null,
                    "last_modified_by": "editor@agency.gov",
                    "last_modified_date": "2009-06-15T10:22:33",
                    "modification_number": "0",
                    "non_governmental_dollars": null,
                    "obligated": 100_000.0,
                    "purchase_card_as_payment_method": "N",
                    "status": "F",
                    "total_estimated_order_value": null,
                    "transaction_date": "2009-06-15",
                    "transaction_number": "0",
                    "ultimate_completion_date": "2011-06-30",
                    "undefinitized_action": "X"
                }]
            }]
        }))
        .expect("decode");
        assert!(idv.extra.is_empty());
        let award = &idv.awards.as_ref().expect("awards")[0];
        assert!(award.extra.is_empty());
        let tx = &award.transactions.as_ref().expect("transactions")[0];
        assert!(
            tx.extra.is_empty(),
            "{:?}",
            tx.extra.keys().collect::<Vec<_>>()
        );
        assert_eq!(
            tx.action_type.as_ref().and_then(|a| a.code.as_deref()),
            Some("M")
        );
        assert_eq!(tx.approval_date, day(2009, 6, 15));
        assert_eq!(tx.base_and_all_options_value, Some(125_000.5));
        assert_eq!(tx.closed_status, Some(true));
        assert_eq!(tx.purchase_card_as_payment_method, Some(false));
        assert_eq!(tx.last_modified_date, utc("2009-06-15T10:22:33Z"));
        assert_eq!(tx.transaction_number.as_deref(), Some("0"));
        assert_eq!(tx.total_estimated_order_value, None);
        assert_eq!(
            tx.undefinitized_action
                .as_ref()
                .and_then(|c| c.code.as_deref()),
            Some("X")
        );
        assert_eq!(
            tx.contingency_humanitarian_or_peacekeeping_operation
                .as_ref()
                .and_then(|c| c.code.as_deref()),
            Some("X")
        );
    }
}

mod sled_revision_changes {
    use super::utc;
    use serde_json::json;
    use tango::models::{SledOpportunityRecord, SledRevision};

    #[test]
    fn each_changed_field_decodes_typed() {
        let rev: SledRevision = serde_json::from_value(json!({
            "sequence": 3,
            "kind": "deadline_change",
            "changed_fields": ["due_date", "files", "category_codes", "contact_name", "description"],
            "changes": {
                "due_date": {"from": "2026-11-20T17:00:00+00:00", "to": "2026-12-04T17:00:00+00:00"},
                "files": {"added": ["addendum-1.pdf"], "removed": [], "replaced": ["specs.pdf"]},
                "category_codes": {"from": ["91536"], "to": ["91536", "92000"]},
                "contact_name": {"from": null, "to": "Pat Buyer"},
                "description": {
                    "from": "Roof repair at the county annex.",
                    "to": {"truncated": "Roof repair and gutter replacement", "length": 1834}
                }
            }
        }))
        .expect("decode");
        assert!(rev.extra.is_empty(), "{:?}", rev.extra);
        let changes = rev.changes.expect("changes");
        assert!(changes.extra.is_empty(), "{:?}", changes.extra);
        let due = changes.due_date.expect("due_date");
        assert_eq!(due.from, utc("2026-11-20T17:00:00Z"));
        assert_eq!(due.to, utc("2026-12-04T17:00:00Z"));
        let files = changes.files.expect("files");
        assert_eq!(files.added, Some(vec!["addendum-1.pdf".to_string()]));
        assert_eq!(files.removed, Some(vec![]));
        assert_eq!(files.replaced, Some(vec!["specs.pdf".to_string()]));
        let codes = changes.category_codes.expect("category_codes");
        assert_eq!(codes.to.as_ref().map(Vec::len), Some(2));
        let contact = changes.contact_name.expect("contact_name");
        assert_eq!(contact.from, None);
        assert_eq!(contact.to.as_deref(), Some("Pat Buyer"));
        let description = changes.description.expect("description");
        let before = description.from.expect("from");
        assert_eq!(
            before.truncated.as_deref(),
            Some("Roof repair at the county annex.")
        );
        assert_eq!(before.length, None);
        let after = description.to.expect("to");
        assert_eq!(
            after.truncated.as_deref(),
            Some("Roof repair and gutter replacement")
        );
        assert_eq!(after.length, Some(1834));
        assert_eq!(changes.title, None);
    }

    #[test]
    fn the_revisions_expand_decodes_changes_typed() {
        let rec: SledOpportunityRecord = serde_json::from_value(json!({
            "revisions": [{"changes": {"title": {"from": "Roof repair", "to": "Roof and gutter repair"}}}]
        }))
        .expect("decode");
        let title = rec.revisions.expect("revisions")[0]
            .changes
            .as_ref()
            .and_then(|c| c.title.clone())
            .expect("title");
        assert_eq!(title.to.as_deref(), Some("Roof and gutter repair"));
    }
}

mod exclusion_blocks {
    use serde_json::json;
    use tango::models::ExclusionRecord;

    #[test]
    fn addresses_and_references_decode_from_sam_keys() {
        let rec: ExclusionRecord = serde_json::from_value(json!({
            "primary_address": {
                "addressLine1": "100 Main St",
                "city": "Springfield",
                "stateOrProvinceCode": "VA",
                "zipCode": "22150",
                "countryCode": "USA"
            },
            "secondary_address": {"city": "Arlington", "zipCode": "22201", "zipCodePlus4": "1234", "countryCode": "USA"},
            "references": {"exclusionName": "ACME HOLDINGS LLC", "type": "Affiliate"}
        }))
        .expect("decode");
        assert!(rec.extra.is_empty(), "{:?}", rec.extra);
        let primary = rec.primary_address.expect("primary_address");
        assert_eq!(primary.address_line1.as_deref(), Some("100 Main St"));
        assert_eq!(primary.state_or_province_code.as_deref(), Some("VA"));
        assert_eq!(primary.zip_code.as_deref(), Some("22150"));
        assert_eq!(primary.address_line2, None);
        let secondary = rec.secondary_address.expect("secondary_address");
        assert_eq!(secondary.zip_code_plus4.as_deref(), Some("1234"));
        let references = rec.references.expect("references");
        assert_eq!(
            references.exclusion_name.as_deref(),
            Some("ACME HOLDINGS LLC")
        );
        assert_eq!(references.r#type.as_deref(), Some("Affiliate"));
    }

    #[test]
    fn an_address_reencodes_with_sam_keys() {
        let rec: ExclusionRecord = serde_json::from_value(json!({
            "primary_address": {"addressLine1": "100 Main St", "zipCodePlus4": "0001"}
        }))
        .expect("decode");
        assert_eq!(
            serde_json::to_value(&rec).expect("encode"),
            json!({"primary_address": {"addressLine1": "100 Main St", "zipCodePlus4": "0001"}})
        );
    }
}

mod federal_register_agencies {
    use serde_json::json;
    use tango::models::FederalRegisterDocumentRecord;

    #[test]
    fn each_agency_decodes_typed() {
        let rec: FederalRegisterDocumentRecord = serde_json::from_value(json!({
            "agencies": [
                {
                    "id": 145,
                    "name": "Environmental Protection Agency",
                    "raw_name": "ENVIRONMENTAL PROTECTION AGENCY",
                    "slug": "environmental-protection-agency",
                    "url": "https://www.federalregister.gov/agencies/environmental-protection-agency",
                    "json_url": "https://www.federalregister.gov/api/v1/agencies/145",
                    "parent_id": null
                },
                {"raw_name": "OFFICE OF THE SECRETARY"}
            ]
        }))
        .expect("decode");
        assert!(rec.extra.is_empty(), "{:?}", rec.extra);
        let agencies = rec.agencies.expect("agencies");
        assert_eq!(agencies[0].id, Some(145));
        assert_eq!(
            agencies[0].slug.as_deref(),
            Some("environmental-protection-agency")
        );
        assert_eq!(agencies[0].parent_id, None);
        assert_eq!(
            agencies[1].raw_name.as_deref(),
            Some("OFFICE OF THE SECRETARY")
        );
        assert_eq!(agencies[1].id, None);
    }
}

mod idv_period_of_performance {
    use super::day;
    use serde_json::json;
    use tango::models::{IDVRecord, VehicleAwardeeRecord};

    #[test]
    fn an_idv_reads_its_start_and_last_date_to_order() {
        let pop = json!({"period_of_performance": {"start_date": "2021-04-01", "last_date_to_order": "2031-03-31"}});
        let idv: IDVRecord = serde_json::from_value(pop.clone()).expect("idv");
        let got = idv.period_of_performance.expect("idv pop");
        assert_eq!(got.start_date, day(2021, 4, 1));
        assert_eq!(got.last_date_to_order, day(2031, 3, 31));
        let awardee: VehicleAwardeeRecord = serde_json::from_value(pop).expect("awardee");
        assert_eq!(
            awardee
                .period_of_performance
                .and_then(|p| p.last_date_to_order),
            day(2031, 3, 31)
        );
    }
}

mod dibbs_procurement_history {
    use serde_json::json;
    use tango::models::DibbsRfqRecord;

    fn assert_eq_impl<T: Eq>() {}

    #[test]
    fn the_rfq_record_stays_eq() {
        assert_eq_impl::<DibbsRfqRecord>();
    }

    #[test]
    fn quantity_and_unit_cost_read_numbers_and_numeric_strings_as_text() {
        let rec: DibbsRfqRecord = serde_json::from_value(json!({
            "procurement_history": [
                {"quantity": 40, "unit_cost": 1250.75},
                {"quantity": "40", "unit_cost": "1250.75"}
            ]
        }))
        .expect("decode");
        assert!(rec.extra.is_empty(), "{:?}", rec.extra);
        let history = rec.procurement_history.expect("procurement_history");
        for entry in &history {
            assert!(entry.extra.is_empty(), "{:?}", entry.extra);
            assert_eq!(entry.quantity.as_deref(), Some("40"));
            assert_eq!(entry.unit_cost.as_deref(), Some("1250.75"));
        }
    }
}
