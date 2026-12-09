//! `ITDashboardInvestmentRecord`: federal IT investments at `/api/itdashboard/`.

use crate::models::de::shaped_record;
use crate::models::OrganizationOfficePayload;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A federal IT investment from ITDashboard.gov.
    ///
    /// Returned by [`Client::list_itdashboard`](crate::Client::list_itdashboard) and [`Client::get_itdashboard`](crate::Client::get_itdashboard).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct ITDashboardInvestmentRecord {
        /// Numeric agency code (e.g., 21 for Department of Transportation).
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency_code: Option<i64>,

        /// Full agency name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency_name: Option<String>,

        /// Numeric bureau code within the agency.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub bureau_code: Option<i64>,

        /// Bureau name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub bureau_name: Option<String>,

        /// Full HTML content of the business case page from IT Dashboard.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub business_case_html: Option<String>,

        /// The `cio_evaluation` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub cio_evaluation: Option<Vec<Value>>,

        /// The `contracts` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub contracts: Option<Vec<Value>>,

        /// The `cost_pools_towers` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub cost_pools_towers: Option<Vec<Value>>,

        /// The `details` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub details: Option<ITDashboardInvestmentDetails>,

        /// The `funding` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub funding: Option<ITDashboardInvestmentFunding>,

        /// The `funding_sources` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub funding_sources: Option<Vec<Value>>,

        /// Title of the IT investment.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub investment_title: Option<String>,

        /// The `operational_analysis` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub operational_analysis: Option<Vec<Value>>,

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

        /// IT portfolio area (e.g., "Mission Delivery", "Infrastructure").
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub part_of_it_portfolio: Option<String>,

        /// The `performance_actual` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub performance_actual: Option<Vec<Value>>,

        /// The `performance_metrics` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub performance_metrics: Option<Vec<Value>>,

        /// The `projects` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub projects: Option<Vec<Value>>,

        /// Classification (e.g., "Major IT Investment", "Standard IT Infrastructure").
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub type_of_investment: Option<String>,

        /// Unique Investment Identifier (e.g., `021-488119819`).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uii: Option<String>,

        /// Last update timestamp from the source data.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub updated_time: Option<String>,

        /// Canonical URL to the investment on itdashboard.gov.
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
    /// The `details` expand on an [`ITDashboardInvestmentRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct ITDashboardInvestmentDetails {
        /// Business case URL.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub business_case_url: Option<Value>,

        /// Change in status.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub change_in_status: Option<Value>,

        /// Current UII.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub current_uii: Option<Value>,

        /// Investment description.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub investment_description: Option<Value>,

        /// It infrastructure and management type.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub it_infrastructure_and_management_type: Option<Value>,

        /// Last updated.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub last_updated: Option<Value>,

        /// Mission delivery and management support area.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub mission_delivery_and_management_support_area: Option<Value>,

        /// Mission support investment categories.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub mission_support_investment_categories: Option<Value>,

        /// National security system identifier.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub national_security_system_identifier: Option<Value>,

        /// Previous UII.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub previous_uii: Option<Value>,

        /// Public urls.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub public_urls: Option<Value>,

        /// Shared services category.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub shared_services_category: Option<Value>,

        /// Shared services identifier.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub shared_services_identifier: Option<Value>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `funding` expand on an [`ITDashboardInvestmentRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct ITDashboardInvestmentFunding {
        /// Fy2020 contribution.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fy2020_contribution: Option<Value>,

        /// Fy2020 internal funding.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fy2020_internal_funding: Option<Value>,

        /// Fy2021 contribution.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fy2021_contribution: Option<Value>,

        /// Fy2021 internal funding.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fy2021_internal_funding: Option<Value>,

        /// Fy2022 contribution.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fy2022_contribution: Option<Value>,

        /// Fy2022 internal funding.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fy2022_internal_funding: Option<Value>,

        /// Fy2023 contribution.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fy2023_contribution: Option<Value>,

        /// Fy2023 internal funding.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fy2023_internal_funding: Option<Value>,

        /// Fy2024 contribution.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fy2024_contribution: Option<Value>,

        /// Fy2024 internal funding.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fy2024_internal_funding: Option<Value>,

        /// Fy2025 contribution.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fy2025_contribution: Option<Value>,

        /// Fy2025 internal funding.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fy2025_internal_funding: Option<Value>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}
