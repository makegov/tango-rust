//! Payloads several records share: code/description pairs, the office payload, and the expands contracts, IDVs, OTAs, OT IDVs, and subawards have in common.

use crate::models::de::shaped_record;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A code and its description, the payload of every choice-style expand (`set_aside(code,description)`, `naics(code,description)`, …).
    /// Where the bare leaf sends only the code, it decodes here with [`description`](Self::description) unset.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct CodeDescription {
        /// The code, as the source system sends it.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub code: Option<String>,

        /// What the code means; null when the source carries no description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The office payload of the `awarding_office(*)`, `funding_office(*)`, `office(*)`, and `organization(*)` expands: the office, its agency, and its department.
    /// Where the bare leaf sends only the organization UUID, it decodes into [`organization_id`](Self::organization_id).
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct OrganizationOfficePayload {
        /// Agency code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency_code: Option<String>,

        /// Agency name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency_name: Option<String>,

        /// Department code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub department_code: Option<String>,

        /// Department name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub department_name: Option<String>,

        /// Office code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub office_code: Option<String>,

        /// Office name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub office_name: Option<String>,

        /// Tango organization UUID of the office.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub organization_id: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `competition(*)` expand on a contract or IDV.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct AwardCompetition {
        /// Contract type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_type: Option<String>,

        /// Extent competed.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub extent_competed: Option<String>,

        /// Number of offers received.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub number_of_offers_received: Option<i64>,

        /// Other than full and open competition.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub other_than_full_and_open_competition: Option<String>,

        /// Solicitation date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_date: Option<String>,

        /// Solicitation identifier.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_identifier: Option<String>,

        /// Solicitation procedures.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_procedures: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `legislative_mandates(*)` expand on a contract or IDV.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct LegislativeMandates {
        /// Clinger cohen act planning.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub clinger_cohen_act_planning: Option<String>,

        /// Construction wage rate requirements.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub construction_wage_rate_requirements: Option<String>,

        /// Employment eligibility verification.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub employment_eligibility_verification: Option<bool>,

        /// Interagency contracting authority.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub interagency_contracting_authority: Option<String>,

        /// Labor standards.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub labor_standards: Option<String>,

        /// Materials supplies articles equipment.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub materials_supplies_articles_equipment: Option<String>,

        /// Other statutory authority.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub other_statutory_authority: Option<String>,

        /// Service contract inventory.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub service_contract_inventory: Option<bool>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `officers(*)` expand: the recipient's five most highly compensated officers.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct AwardOfficers {
        /// Highly compensated officer 1 amount.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub highly_compensated_officer_1_amount: Option<f64>,

        /// Highly compensated officer 1 name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub highly_compensated_officer_1_name: Option<String>,

        /// Highly compensated officer 2 amount.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub highly_compensated_officer_2_amount: Option<f64>,

        /// Highly compensated officer 2 name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub highly_compensated_officer_2_name: Option<String>,

        /// Highly compensated officer 3 amount.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub highly_compensated_officer_3_amount: Option<f64>,

        /// Highly compensated officer 3 name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub highly_compensated_officer_3_name: Option<String>,

        /// Highly compensated officer 4 amount.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub highly_compensated_officer_4_amount: Option<f64>,

        /// Highly compensated officer 4 name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub highly_compensated_officer_4_name: Option<String>,

        /// Highly compensated officer 5 amount.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub highly_compensated_officer_5_amount: Option<f64>,

        /// Highly compensated officer 5 name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub highly_compensated_officer_5_name: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `parent_award(key,piid)` expand: the IDV a contract or OTA was ordered under.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct ParentAward {
        /// Key.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub key: Option<String>,

        /// PIID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub piid: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `period_of_performance(*)` expand on an award.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct PeriodOfPerformance {
        /// ISO current end date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub current_end_date: Option<String>,

        /// Last date to order (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_date_to_order: Option<String>,

        /// ISO start date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub start_date: Option<String>,

        /// Ultimate completion date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub ultimate_completion_date: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `place_of_performance(*)` expand on a contract, IDV, OTA, or OT IDV.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct AwardPlaceOfPerformance {
        /// City name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub city_name: Option<String>,

        /// Country code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub country_code: Option<String>,

        /// Country name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub country_name: Option<String>,

        /// State code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub state_code: Option<String>,

        /// State name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub state_name: Option<String>,

        /// Zip code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub zip_code: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `recipient(*)` expand on a contract, IDV, OTA, or OT IDV.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct AwardRecipient {
        /// Cage.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub cage: Option<String>,

        /// Cage code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub cage_code: Option<String>,

        /// Display name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub display_name: Option<String>,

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

shaped_record! {
    /// The `subawards_summary(count,total_amount)` expand on a contract or IDV.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct SubawardsSummary {
        /// Count.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub count: Option<i64>,

        /// Total amount.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub total_amount: Option<f64>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// One action on an award, from the `transactions(*)` expand (latest first).
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct AwardTransaction {
        /// Action type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub action_type: Option<String>,

        /// Description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// Modification number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub modification_number: Option<String>,

        /// Obligated.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligated: Option<f64>,

        /// Transaction date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub transaction_date: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `fsrs_details(*)` expand on a subaward or subgrant: the source report it came from.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct FsrsDetails {
        /// ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub id: Option<String>,

        /// Last modified date (ISO 8601 timestamp).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_modified_date: Option<String>,

        /// Month.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub month: Option<i64>,

        /// Year.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub year: Option<i64>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// One of a subaward or subgrant recipient's highly compensated officers.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct HighlyCompensatedOfficer {
        /// Amount.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub amount: Option<f64>,

        /// Name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub name: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `place_of_performance(*)` expand on a subaward or subgrant.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct SubawardPlaceOfPerformance {
        /// City.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub city: Option<String>,

        /// Country code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub country_code: Option<String>,

        /// State.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub state: Option<String>,

        /// Zip.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub zip: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// A recipient's identity: the `recipient`, `prime_recipient`, `subaward_recipient`, and `subgrant_recipient` expands.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct RecipientSummary {
        /// Display name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub display_name: Option<String>,

        /// DUNS.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub duns: Option<String>,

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

shaped_record! {
    /// The `federal_obligations(*)` expand: obligations in total and on active awards.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct FederalObligations {
        /// Active.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub active: Option<Value>,

        /// Total.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub total: Option<Value>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

impl crate::models::de::FromScalar for CodeDescription {
    fn from_scalar(value: String) -> Self {
        Self {
            code: Some(value),
            ..Self::default()
        }
    }
}

impl crate::models::de::FromScalar for OrganizationOfficePayload {
    fn from_scalar(value: String) -> Self {
        Self {
            organization_id: Some(value),
            ..Self::default()
        }
    }
}
