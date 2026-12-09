//! Typed records for the financial-assistance award endpoints under `/api/assistance/` (Tango API 5.12.0).
//!
//! [`AssistanceAwardRecord`] is one award, [`AssistanceTransaction`] one row of an award's `/transactions/` sub-route, and [`AssistanceAwardListing`] one row of its `/listings/` sub-route.

use crate::models::de::shaped_record;
use crate::models::{
    AwardOfficers, CodeDescription, FiscalYearObligation, OrganizationOfficePayload,
    PeriodOfPerformance,
};
use crate::Record;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A financial-assistance award: a grant, loan, direct payment, or other assistance award from USAspending.
    ///
    /// Returned by [`Client::list_assistance_grants`](crate::Client::list_assistance_grants) and [`Client::get_assistance_grant`](crate::Client::get_assistance_grant).
    /// The loan, direct-payment, and other-assistance methods return it too.
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct AssistanceAwardRecord {
        /// The primary assistance listing's number and title from the catalog; null when the catalog does not list the number.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub assistance_listing: Option<AssistanceListingSummary>,

        /// GSDM assistance type of the award's latest action.
        /// Shaped as the bare leaf `assistance_type` the API sends only the code; that decodes here with [`description`](CodeDescription::description) unset.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub assistance_type: Option<CodeDescription>,

        /// How many distinct assistance types the award's transactions carry.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub assistance_types_count: Option<i64>,

        /// How the award amount was selected (GSDM v1.2), from the most recent action that reports it.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_amount_basis: Option<String>,

        /// ISO date of the award.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_date: Option<String>,

        /// How the recipient was selected (GSDM v1.2), from the most recent action that reports it.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_recipient_basis: Option<String>,

        /// Total face value of loans as published.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_total_face_value_of_loan: Option<f64>,

        /// Total loan subsidy cost as published.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_total_loan_subsidy_cost: Option<f64>,

        /// Total non-federal funding as published.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_total_non_federal_funding: Option<f64>,

        /// Total obligations as USAspending published them for the award.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_total_obligated: Option<f64>,

        /// Total outlays as USAspending published them for the award.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_total_outlayed: Option<f64>,

        /// The office that made the award.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub awarding_office: Option<OrganizationOfficePayload>,

        /// `NON` (not Recovery Act funds) or `REC` (Recovery Act funds).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub business_funds_indicator: Option<String>,

        /// The award's primary assistance listing (CFDA) number, e.g. `93.778`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub cfda_number: Option<String>,

        /// Obligations and outlays from COVID-19 supplemental appropriations, as published.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub covid19_obligated: Option<f64>,

        /// Covid19 outlayed.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub covid19_outlayed: Option<f64>,

        /// Disaster Emergency Fund Codes (DEFC) on the award, as `code: description` entries separated by `;`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub disaster_emergency_fund_codes: Option<String>,

        /// Face value of a direct loan or loan guarantee, in dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub face_value_of_loan: Option<f64>,

        /// Federal Award Identification Number, carried by non-aggregate records.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub fain: Option<String>,

        /// Federal accounts that fund the award, e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub federal_accounts_funding_this_award: Option<String>,

        /// Federal fiscal year of the award.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub fiscal_year: Option<i64>,

        /// Retired award IDs that now resolve to this award; `[]` when none.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub former_award_keys: Option<Vec<String>>,

        /// The office that funded the award.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub funding_office: Option<OrganizationOfficePayload>,

        /// The goals of that funding opportunity, as the agency reported them.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub funding_opportunity_goals_text: Option<String>,

        /// The funding opportunity number the award was made under, as on the Grants.gov opportunity.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub funding_opportunity_number: Option<String>,

        /// Obligations and outlays from Infrastructure Investment and Jobs Act appropriations, as published.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub iija_obligated: Option<f64>,

        /// Iija outlayed.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub iija_outlayed: Option<f64>,

        /// The federal share of indirect costs, summed over the transactions.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub indirect_cost_federal_share_amount: Option<f64>,

        /// Insurance coverage in force, reported only for FEMA's National Flood Insurance Program (`97.022`), whose aggregate records report coverage as…
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub insurance_coverage_amount: Option<f64>,

        /// Tango's award key, and the path segment every detail and sub-route method takes.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub key: Option<String>,

        /// Date of the award's most recent action.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_action_date: Option<String>,

        /// The latest source modification time among the award's transactions.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_modified_date: Option<String>,

        /// The `listings` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub listings: Option<Vec<AssistanceAwardListing>>,

        /// How many distinct assistance listing numbers the award's transactions name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub listings_count: Option<i64>,

        /// Estimated long-term cost of a loan to the government, in dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub loan_subsidy_cost: Option<f64>,

        /// Non-federal funding the recipient contributes, summed over the transactions.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub non_federal_funding_amount: Option<f64>,

        /// Object classes of the funding, e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub object_classes_funding_this_award: Option<String>,

        /// Federal obligation in dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligated: Option<f64>,

        /// The `obligations_by_fiscal_year` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub obligations_by_fiscal_year: Option<Vec<FiscalYearObligation>>,

        /// The `officers` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub officers: Option<AwardOfficers>,

        /// When the work runs.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub period_of_performance: Option<PeriodOfPerformance>,

        /// Where the work is done.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub place_of_performance: Option<AssistancePlaceOfPerformance>,

        /// The obligation for grants and payments and the subsidy cost for loans, in dollars: the one amount comparable across the four assistance groups.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub pragmatic_obligations: Option<f64>,

        /// Program activities of the funding, e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub program_activities_funding_this_award: Option<String>,

        /// `true` when the award's transactions describe different purposes, `false` when they don't (including when there's only one description), `null`…
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub purposes_differ: Option<bool>,

        /// The recipient record; null on aggregate and PII-redacted records (record types `1` and `3`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub recipient: Option<AssistanceRecipient>,

        /// The `recipient_address` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub recipient_address: Option<AssistanceRecipientAddress>,

        /// Record type: `1` aggregate, `2` non-aggregate, `3` non-aggregate to an individual (PII-redacted).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub record_type: Option<String>,

        /// State Application Identifier from the state's intergovernmental review (Executive Order 12372), or `SAI EXEMPT`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub sai_number: Option<String>,

        /// A plain-language summary of what the award funds, written from its base description and its transactions' descriptions.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub summary: Option<String>,

        /// Short award title.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub title: Option<String>,

        /// Every transaction on the award.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub transactions: Option<Vec<AssistanceTransaction>>,

        /// How many transactions the award has.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub transactions_count: Option<i64>,

        /// Treasury account symbols that fund the award, e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub treasury_accounts_funding_this_award: Option<String>,

        /// Unique Record Identifier, carried by aggregate records.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uri: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `assistance_listing` expand on an [`AssistanceAwardRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct AssistanceListingSummary {
        /// Assistance listing (CFDA) number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub number: Option<String>,

        /// Program title.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub title: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `place_of_performance` expand on an [`AssistanceAwardRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct AssistancePlaceOfPerformance {
        /// City name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub city_name: Option<String>,

        /// Place-of-performance code as filed, e.g. `AL36633`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub code: Option<String>,

        /// ISO 3166 alpha-3 country code, e.g. `USA`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub country: Option<String>,

        /// County FIPS code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub county_fips: Option<String>,

        /// County name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub county_name: Option<String>,

        /// Free-text location outside the United States.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub foreign_location: Option<String>,

        /// Scope of the place of performance, e.g. `SINGLE ZIP CODE`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub scope: Option<String>,

        /// State code, e.g. `VA`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub state_code: Option<String>,

        /// State FIPS code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub state_fips: Option<String>,

        /// State name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub state_name: Option<String>,

        /// Five-digit ZIP code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub zip_code: Option<String>,

        /// ZIP+4 suffix.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub zip_plus_four: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `recipient` expand on an [`AssistanceAwardRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct AssistanceRecipient {
        /// USAspending recipient-type codes (not SAM.gov's), each with its description.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub business_types: Option<Vec<CodeDescription>>,

        /// The recipient's current congressional district, e.g. `MD-01`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub congressional_district: Option<String>,

        /// The congressional district as filed.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub congressional_district_original: Option<String>,

        /// County of the recipient's address.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub county: Option<String>,

        /// Legacy DUNS number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub duns: Option<String>,

        /// The recipient's highest-level owner, when reported.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub highest_owner: Option<AssistanceRecipientOwner>,

        /// Normalized recipient name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub legal_business_name: Option<String>,

        /// Recipient name as filed.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub legal_business_name_raw: Option<String>,

        /// Unique Entity Identifier.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uei: Option<String>,

        /// Tango's recipient identifier; for a recipient with a UEI it is the entity's UUID.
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
    /// The `recipient_address` expand on an [`AssistanceAwardRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct AssistanceRecipientAddress {
        /// Address line1.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub address_line1: Option<String>,

        /// Address line2.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub address_line2: Option<String>,

        /// City.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub city: Option<String>,

        /// Congressional district current.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub congressional_district_current: Option<String>,

        /// Congressional district original.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub congressional_district_original: Option<String>,

        /// Country code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub country_code: Option<String>,

        /// County fips.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub county_fips: Option<String>,

        /// Foreign city name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub foreign_city_name: Option<String>,

        /// Foreign postal code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub foreign_postal_code: Option<String>,

        /// Foreign province name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub foreign_province_name: Option<String>,

        /// State fips.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub state_fips: Option<String>,

        /// State or province code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub state_or_province_code: Option<String>,

        /// Zip code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub zip_code: Option<String>,

        /// Zip code plus4.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub zip_code_plus4: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

impl AssistanceAwardRecord {
    /// Decode a raw row, such as one from a response the SDK has no method for.
    pub fn from_record(record: &Record) -> serde_json::Result<Self> {
        serde_json::from_value(Value::Object(record.clone()))
    }
}

shaped_record! {
    /// The `highest_owner` of an [`AssistanceRecipient`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct AssistanceRecipientOwner {
        /// The owner's UEI.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub uei: Option<String>,

        /// The owner's legacy DUNS number.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub duns: Option<String>,

        /// Normalized owner name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub legal_business_name: Option<String>,

        /// Owner name as filed.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub legal_business_name_raw: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// One action on an assistance award, from its `/transactions/` sub-route (latest first).
    ///
    /// Returned in pages by [`Client::list_assistance_grant_transactions`](crate::Client::list_assistance_grant_transactions) and its loan, direct-payment and other-assistance siblings.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct AssistanceTransaction {
        /// The transaction's own key.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub key: Option<String>,

        /// Modification number; null on the base action.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub modification_number: Option<String>,

        /// ISO date of the action.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub transaction_date: Option<String>,

        /// Action type code, e.g. `A1`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub action_type: Option<String>,

        /// GSDM assistance type code of the action.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub assistance_type_code: Option<String>,

        /// Correction or delete indicator.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub correction_delete_indicator: Option<String>,

        /// Assistance listing (CFDA) number of the action.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub cfda_number: Option<String>,

        /// Federal obligation of the action, in dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligated: Option<f64>,

        /// The action's obligation for grants and payments and its subsidy cost for loans, in dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub pragmatic_obligations: Option<f64>,

        /// The recipient's cost share, in dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub non_federal_funding_amount: Option<f64>,

        /// Federal share of indirect costs, in dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub indirect_cost_federal_share_amount: Option<f64>,

        /// Face value of a loan, in dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub face_value_of_loan: Option<f64>,

        /// Loan subsidy cost, in dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub loan_subsidy_cost: Option<f64>,

        /// Award amount basis code, e.g. `A01`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub award_amount_basis: Option<String>,

        /// Award recipient basis code, e.g. `R01`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub award_recipient_basis: Option<String>,

        /// Federal fiscal year of the action date.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub action_date_fiscal_year: Option<i64>,

        /// Timestamp the action was last modified at the source.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub last_modified_date: Option<String>,

        /// Timestamp the action was first reported.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub initial_report_date: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// An assistance award's money under one assistance listing (CFDA), from its `/listings/` sub-route (primary listing first).
    ///
    /// Returned in pages by [`Client::list_assistance_grant_listings`](crate::Client::list_assistance_grant_listings) and its loan, direct-payment and other-assistance siblings.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct AssistanceAwardListing {
        /// Assistance listing (CFDA) number.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub cfda_number: Option<String>,

        /// Whether this is the award's primary listing, the one the `cfda_number` filter matches.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub is_primary: Option<bool>,

        /// Federal obligation under this listing, in dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligated: Option<f64>,

        /// Obligation for grants and payments and subsidy cost for loans under this listing, in dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub pragmatic_obligations: Option<f64>,

        /// The recipient's cost share under this listing, in dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub non_federal_funding_amount: Option<f64>,

        /// Federal share of indirect costs under this listing, in dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub indirect_cost_federal_share_amount: Option<f64>,

        /// Face value of loans under this listing, in dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub face_value_of_loan: Option<f64>,

        /// Loan subsidy cost under this listing, in dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub loan_subsidy_cost: Option<f64>,

        /// Number of the award's transactions under this listing.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub transactions_count: Option<i64>,

        /// ISO date of the first action under this listing.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub first_action_date: Option<String>,

        /// ISO date of the last action under this listing.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub last_action_date: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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
        assert_eq!(rec.award_date.as_deref(), Some("2026-10-19"));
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
        assert_eq!(period.current_end_date.as_deref(), Some("2029-04-30"));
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
    fn from_record_decodes_a_list_row() {
        let row = default_shape_award().as_object().cloned().expect("object");
        let rec = AssistanceAwardRecord::from_record(&row).expect("decode");
        assert_eq!(rec.key.as_deref(), Some("ASST_NON_693JF72640002_069"));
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
        assert_eq!(
            tx.initial_report_date.as_deref(),
            Some("2026-10-20T13:59:38Z")
        );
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
        assert_eq!(listing.last_action_date.as_deref(), Some("2026-10-19"));
        assert!(listing.extra.is_empty());
    }
}
