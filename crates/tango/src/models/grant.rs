//! `GrantRecord`: Grants.gov opportunities at `/api/grants/`.

use crate::models::de::shaped_record;
use crate::models::{CodeDescription, OrganizationOfficePayload};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A grant opportunity from Grants.gov.
    ///
    /// Returned by [`Client::list_grants`](crate::Client::list_grants) and [`Client::get_grant`](crate::Client::get_grant).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct GrantRecord {
        /// The `additional_info` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub additional_info: Option<GrantAdditionalInfo>,

        /// Funding agency code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency_code: Option<String>,

        /// Who may apply.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub applicant_eligibility_description: Option<String>,

        /// The `applicant_types` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub applicant_types: Option<Vec<CodeDescription>>,

        /// The `attachments` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub attachments: Option<Vec<GrantAttachment>>,

        /// The `category` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub category: Option<CodeDescription>,

        /// The `cfda_numbers` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub cfda_numbers: Option<Vec<GrantCfdaNumber>>,

        /// Grant description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// Forecast data associated with the grant, if any.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub forecast: Option<Value>,

        /// Funding activity category.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub funding_activity_category_description: Option<String>,

        /// The `funding_categories` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub funding_categories: Option<Vec<CodeDescription>>,

        /// The `funding_details` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub funding_details: Option<GrantFundingDetails>,

        /// The `funding_instruments` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub funding_instruments: Option<Vec<CodeDescription>>,

        /// Unique identifier for the grant opportunity (Grants.gov).
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub grant_id: Option<i64>,

        /// Grantor contact info (expand for subfields).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub grantor_contact: Option<GrantGrantorContact>,

        /// The `important_dates` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub important_dates: Option<GrantImportantDates>,

        /// Last updated timestamp.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_updated: Option<String>,

        /// History of changes to the opportunity.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub opportunity_history: Option<Value>,

        /// Opportunity number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub opportunity_number: Option<String>,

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

        /// Opportunity status.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub status: Option<CodeDescription>,

        /// Synopsis data for the grant opportunity.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub synopsis: Option<Value>,

        /// Grant title.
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
    /// The `additional_info` expand on a [`GrantRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct GrantAdditionalInfo {
        /// Description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// Link.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub link: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `attachments` expand on a [`GrantRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct GrantAttachment {
        /// Mime type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub mime_type: Option<String>,

        /// Name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub name: Option<String>,

        /// Posted date (ISO 8601 timestamp).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub posted_date: Option<String>,

        /// Resource ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub resource_id: Option<String>,

        /// Type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub r#type: Option<String>,

        /// URL.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub url: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `cfda_numbers` expand on a [`GrantRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct GrantCfdaNumber {
        /// Number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub number: Option<String>,

        /// Title.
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
    /// The `funding_details` expand on a [`GrantRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct GrantFundingDetails {
        /// Award ceiling.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_ceiling: Option<i64>,

        /// Award floor.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_floor: Option<i64>,

        /// Estimated total funding.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub estimated_total_funding: Option<i64>,

        /// Expected number of awards.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub expected_number_of_awards: Option<i64>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `grantor_contact` expand on a [`GrantRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct GrantGrantorContact {
        /// Email.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub email: Option<String>,

        /// Name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub name: Option<String>,

        /// Phone.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub phone: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `important_dates` expand on a [`GrantRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct GrantImportantDates {
        /// Estimated application response date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub estimated_application_response_date: Option<String>,

        /// Estimated application response date description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub estimated_application_response_date_description: Option<String>,

        /// Estimated project start date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub estimated_project_start_date: Option<String>,

        /// Estimated synopsis post date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub estimated_synopsis_post_date: Option<String>,

        /// Posted date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub posted_date: Option<String>,

        /// Response date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub response_date: Option<String>,

        /// Response date description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub response_date_description: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}
