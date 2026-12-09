//! DLA DIBBS records: RFQs, solicitations, and awards under `/api/dibbs/`.

use crate::models::de::shaped_record;
use crate::models::OrganizationOfficePayload;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A DLA DIBBS request for quotation.
    ///
    /// Returned by [`Client::list_dibbs_rfqs`](crate::Client::list_dibbs_rfqs) and [`Client::get_dibbs_rfq`](crate::Client::get_dibbs_rfq).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct DibbsRfqRecord {
        /// Link to the RFQ document.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub document_url: Option<String>,

        /// Computed: whether the RFQ is still accepting quotes today.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub is_open: Option<bool>,

        /// DIBBS archive date (newest-wins arbitration signal).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub issue_date: Option<String>,

        /// Item nomenclature / description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub nomenclature: Option<String>,

        /// National Stock Number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub nsn: Option<String>,

        /// Buying organization (DLA), as the canonical 7-key office payload.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub organization: Option<OrganizationOfficePayload>,

        /// Manufacturer part number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub part_number: Option<String>,

        /// Purchase request number (second half of the natural key).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub purchase_request: Option<String>,

        /// Quantity requested.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub quantity: Option<i64>,

        /// RFQ close date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub return_by_date: Option<String>,

        /// Set-aside flag (`Y` / `N`; other values normalize to null).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub set_aside: Option<String>,

        /// DLA solicitation number, e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation: Option<String>,

        /// Formatted solicitation number (detail default only).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_formatted: Option<String>,

        /// 11-character composite DIBBS status code, e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub status_code: Option<String>,

        /// Unit of issue.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub unit_of_issue: Option<String>,

        /// Synthetic primary key; the detail lookup value.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uuid: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// A DLA DIBBS solicitation (request for proposal).
    ///
    /// Returned by [`Client::list_dibbs_rfps`](crate::Client::list_dibbs_rfps) and [`Client::get_dibbs_rfp`](crate::Client::get_dibbs_rfp).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct DibbsRfpRecord {
        /// DLA buyer code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub buyer_code: Option<String>,

        /// Solicitation close date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub closes_date: Option<String>,

        /// Link to the solicitation document.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub document_url: Option<String>,

        /// Computed: whether the solicitation is still accepting offers today.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub is_open: Option<bool>,

        /// DIBBS posting date (newest-wins arbitration signal).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub issued_date: Option<String>,

        /// Item nomenclature / description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub nomenclature: Option<String>,

        /// National Stock Number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub nsn: Option<String>,

        /// Buying organization (DLA), as the canonical 7-key office payload.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub organization: Option<OrganizationOfficePayload>,

        /// Manufacturer part number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub part_number: Option<String>,

        /// Solicitation number (null on pending `NEW` postings).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation: Option<String>,

        /// DLA TDMT technical-data-package link, when present.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub tech_docs_url: Option<String>,

        /// Synthetic primary key; the detail lookup value.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uuid: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// One DLA DIBBS award line item.
    ///
    /// Returned by [`Client::list_dibbs_awards`](crate::Client::list_dibbs_awards) and [`Client::get_dibbs_award`](crate::Client::get_dibbs_award).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct DibbsAwardRecord {
        /// Award date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_date: Option<String>,

        /// Award or basic contract number; for a delivery order, its parent contract.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_number: Option<String>,

        /// Resolved Tango entity (`uei`, `cage_code`, `legal_business_name`); null when the CAGE is unresolved.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub awardee: Option<DibbsAwardee>,

        /// Awardee CAGE code (populated on every award row).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub awardee_cage: Option<String>,

        /// Delivery-order counter (null on basic awards).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub delivery_order_counter: Option<String>,

        /// The delivery order's own number (null on basic awards).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub delivery_order_number: Option<String>,

        /// Last modification posting date (detail default only).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_mod_posting_date: Option<String>,

        /// Item nomenclature / description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub nomenclature: Option<String>,

        /// National Stock Number (line-item-scoped; mutually exclusive with `part_number`).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub nsn: Option<String>,

        /// Buying organization (DLA), as the canonical 7-key office payload.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub organization: Option<OrganizationOfficePayload>,

        /// Manufacturer part number (line-item-scoped).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub part_number: Option<String>,

        /// DIBBS posting date (newest-wins arbitration signal).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub posted_date: Option<String>,

        /// Purchase request number (line-item-scoped).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub purchase_request: Option<String>,

        /// Solicitation number (present on ~35% of awards).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation: Option<String>,

        /// Order total, replicated per line item — never summable across rows.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub total_contract_price: Option<f64>,

        /// Raw price cell verbatim (e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub total_contract_price_text: Option<String>,

        /// Synthetic primary key; the detail lookup value.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uuid: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `awardee` expand on a [`DibbsAwardRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct DibbsAwardee {
        /// Cage code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub cage_code: Option<String>,

        /// Legal business name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub legal_business_name: Option<String>,

        /// UEI.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uei: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}
