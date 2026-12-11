//! Resource endpoints. Each submodule binds one resource family to a set of
//! methods on [`Client`](crate::Client) and exports its `*Options` builders.

pub(crate) mod agencies;
pub(crate) mod assistance;
pub(crate) mod award_announcements;
mod award_filters;
pub(crate) mod budget;
pub(crate) mod contract_appeals;
pub(crate) mod contracts;
pub(crate) mod dibbs;
pub(crate) mod ebuy;
pub(crate) mod entities;
pub(crate) mod entity_subresources;
pub(crate) mod exclusions;
pub(crate) mod federal_register;
pub(crate) mod gsa;
pub(crate) mod idv_subresources;
pub(crate) mod idvs;
pub(crate) mod itdashboard;
pub(crate) mod lcats;
pub(crate) mod lookups;
pub(crate) mod meta;
pub(crate) mod metrics;
pub(crate) mod opportunities;
pub(crate) mod otas;
pub(crate) mod protests;
pub(crate) mod resolve_validate;
pub(crate) mod sbir;
pub(crate) mod sled;
pub(crate) mod subawards;
pub(crate) mod subgrants;
pub(crate) mod vehicle_subresources;
pub(crate) mod vehicles;
pub(crate) mod webhooks_api;

pub use agencies::{
    AgencyContractsOptions, GetAgencyOptions, ListAgenciesOptions,
    ListAgencyAwardingContractsOptions, ListAgencyFundingContractsOptions,
};
pub use assistance::{
    AssistanceSubresourceOptions, GetAssistanceAwardOptions, ListAssistanceAwardsOptions,
};
pub use award_announcements::{GetAwardAnnouncementOptions, ListAwardAnnouncementsOptions};
pub use budget::{
    BudgetAccountQuartersOptions, BudgetAccountRecipientsOptions, GetBudgetAccountOptions,
    ListBudgetAccountsOptions,
};
pub use contract_appeals::{GetContractAppealOptions, ListContractAppealsOptions};
pub use contracts::{GetContractOptions, ListContractsOptions, ListTransactionsOptions};
pub use dibbs::{
    GetDibbsOptions, ListDibbsAwardsOptions, ListDibbsRfpsOptions, ListDibbsRfqsOptions,
};
pub use ebuy::{GetEbuyRequestOptions, ListEbuyRequestsOptions};
pub use entities::{GetEntityOptions, ListEntitiesOptions};
pub use entity_subresources::{EntityBudgetFlowsOptions, EntitySubresourceOptions};
pub use exclusions::{GetExclusionOptions, ListExclusionsOptions};
pub use federal_register::{
    GetFederalRegisterDocumentOptions, ListFederalRegisterDocumentsOptions,
};
pub use gsa::{GetGsaElibraryContractOptions, ListGsaElibraryContractsOptions};
pub use idv_subresources::{ListIdvAwardsOptions, ListIdvChildIdvsOptions};
pub use idvs::{GetIDVOptions, ListIDVsOptions};
pub use itdashboard::{GetItdashboardOptions, ListItdashboardOptions};
pub use lcats::{LcatSubresourceOptions, ListLcatsOptions};
pub use lookups::{
    GetAssistanceListingOptions, GetBusinessTypeOptions, GetDepartmentOptions, GetMasSinOptions,
    GetNaicsOptions, GetOfficeOptions, GetOrganizationOptions, GetPscOptions,
    ListAssistanceListingsOptions, ListBusinessTypesOptions, ListDepartmentsOptions,
    ListMasSinsOptions, ListNaicsOptions, ListOfficesOptions, ListOrganizationsOptions,
    ListPscOptions,
};
pub use metrics::{
    ListMetricsOptions, MetricsOptions, METRICS_OWNER_ENTITY, METRICS_OWNER_NAICS,
    METRICS_OWNER_PSC,
};
pub use opportunities::{
    GetForecastOptions, GetGrantOptions, GetNoticeOptions, GetOpportunityOptions,
    ListForecastsOptions, ListGrantsOptions, ListNoticesOptions, ListOpportunitiesOptions,
};
pub use otas::{
    GetOTAOptions, GetOTIDVOptions, ListOTAsOptions, ListOTIDVAwardsOptions, ListOTIDVsOptions,
};
pub use protests::{GetProtestOptions, ListProtestsOptions};
pub use sbir::{GetSbirOptions, ListSbirSolicitationsOptions, ListSbirTopicsOptions};
pub use sled::{
    GetSledOptions, ListSledForecastsOptions, ListSledOpportunitiesOptions,
    ListSledOpportunityRevisionsOptions,
};
pub use subawards::{GetSubawardOptions, ListSubawardsOptions};
pub use subgrants::{GetSubgrantOptions, ListSubgrantsOptions};
pub use vehicle_subresources::{ListVehicleAwardeesOptions, ListVehicleOrdersOptions};
pub use vehicles::{GetVehicleOptions, ListVehiclesOptions};
pub use webhooks_api::{ListWebhookAlertsOptions, ListWebhookEndpointsOptions};
