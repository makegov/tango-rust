//! `OrganizationRecord`: the federal organization hierarchy at `/api/organizations/`.

use crate::models::de::shaped_record;
use crate::models::{AgencyRecord, DepartmentRecord};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A node of the federal organization hierarchy: a department, agency, sub-tier, or office.
    ///
    /// Returned by [`Client::list_organizations`](crate::Client::list_organizations) and [`Client::get_organization`](crate::Client::get_organization).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct OrganizationRecord {
        /// Activity Address Code, used in some procurement and financial transactions.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub aac_code: Option<String>,

        /// The `agency` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub agency: Option<AgencyRecord>,

        /// The `ancestors` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub ancestors: Option<Vec<OrganizationSummary>>,

        /// The `budget_appropriation` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub budget_appropriation: Option<OrganizationBudgetAppropriation>,

        /// The `budget_spending` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub budget_spending: Option<OrganizationBudgetSpending>,

        /// Level-prefixed canonical code combining hierarchy level and the appropriate code type (e.g., `"L1:097"` for a department, `"L2:5700"` for an agency).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub canonical_code: Option<String>,

        /// Common Government-wide Accounting Classification code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub cgac: Option<String>,

        /// The `children` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub children: Option<Vec<OrganizationSummary>>,

        /// Office or agency code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub code: Option<String>,

        /// The `department` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub department: Option<DepartmentRecord>,

        /// A description of the organization's mission or purpose, when available.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// The date the organization was deactivated, if applicable.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub end_date: Option<String>,

        /// Zero-padded 9-character string representation of the Federal Hierarchy `orgKey` (e.g., `"000000001"`).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub fh_key: Option<String>,

        /// Federal Procurement Data System code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub fpds_code: Option<String>,

        /// The FPDS organization identifier, when available.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub fpds_org_id: Option<String>,

        /// A human-readable path showing the full hierarchy from the top-level department to this organization, separated by " > " (e.g., "Department of…
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub full_parent_path_name: Option<String>,

        /// Indicates whether the organization is currently active.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub is_active: Option<bool>,

        /// Tango's internal UUID primary key for the organization record.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub key: Option<String>,

        /// Zero-padded 9-character `fh_key` of the ancestor at each hierarchy level (L1 through L8).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub l1_fh_key: Option<String>,

        /// L2 Federal Hierarchy key.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub l2_fh_key: Option<String>,

        /// L3 Federal Hierarchy key.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub l3_fh_key: Option<String>,

        /// L4 Federal Hierarchy key.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub l4_fh_key: Option<String>,

        /// L5 Federal Hierarchy key.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub l5_fh_key: Option<String>,

        /// L6 Federal Hierarchy key.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub l6_fh_key: Option<String>,

        /// L7 Federal Hierarchy key.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub l7_fh_key: Option<String>,

        /// L8 Federal Hierarchy key.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub l8_fh_key: Option<String>,

        /// The depth level in the organizational hierarchy.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub level: Option<i64>,

        /// URL to the organization's logo, when available.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub logo: Option<String>,

        /// The modification status of the organization in the Federal Hierarchy (e.g., "ACTIVE", "INACTIVE").
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub mod_status: Option<String>,

        /// The full official name of the organization (e.g., "Federal Emergency Management Agency").
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub name: Option<String>,

        /// A percentile ranking (1-100) of this organization's obligations relative to other organizations.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligation_rank: Option<i64>,

        /// Total federal contract and financial assistance obligations associated with this organization and all its descendants (rolled up from the entire…
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligations: Option<f64>,

        /// The `parent` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub parent: Option<OrganizationSummary>,

        /// Zero-padded 9-character `fh_key` of this organization's parent.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub parent_fh_key: Option<String>,

        /// The abbreviated or common name of the organization (e.g., "FEMA", "DHS").
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub short_name: Option<String>,

        /// The date the organization became active in the Federal Hierarchy.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub start_date: Option<String>,

        /// Short description or mission summary for the organization.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub summary: Option<String>,

        /// Direct obligations for this specific organization (not rolled up from descendants).
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub total_obligations: Option<f64>,

        /// Total obligations for this organization's entire subtree (the organization plus all descendants).
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub tree_obligations: Option<f64>,

        /// The organizational type within the federal hierarchy (e.g., "DEPARTMENT", "AGENCY", "OFFICE").
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub r#type: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `ancestors` expand on an [`OrganizationRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct OrganizationSummary {
        /// CGAC.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub cgac: Option<String>,

        /// Code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub code: Option<String>,

        /// Federal Hierarchy key.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub fh_key: Option<String>,

        /// Is active.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub is_active: Option<bool>,

        /// Key.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub key: Option<String>,

        /// Level.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub level: Option<i64>,

        /// Name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub name: Option<String>,

        /// Short name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub short_name: Option<String>,

        /// Type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub r#type: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `budget_appropriation` expand on an [`OrganizationRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct OrganizationBudgetAppropriation {
        /// CGAC.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub cgac: Option<String>,

        /// Fiscal year.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub fiscal_year: Option<i64>,

        /// N accounts.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub n_accounts: Option<i64>,

        /// Scope.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub scope: Option<String>,

        /// Summary.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub summary: Option<Value>,

        /// Top accounts.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub top_accounts: Option<Vec<Value>>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `budget_spending` expand on an [`OrganizationRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct OrganizationBudgetSpending {
        /// Fiscal year.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub fiscal_year: Option<i64>,

        /// N orgs in rollup.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub n_orgs_in_rollup: Option<i64>,

        /// Organization ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub organization_id: Option<String>,

        /// Summary.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub summary: Option<Value>,

        /// Top accounts.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub top_accounts: Option<Vec<Value>>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}
