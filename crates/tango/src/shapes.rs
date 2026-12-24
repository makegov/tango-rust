//! Shape presets for the Tango API's dynamic response-shaping feature.
//!
//! Every list/get endpoint accepts a `shape=` query parameter selecting which
//! fields the API returns. Use one of the [`shapes`](self) constants as a
//! sensible default, or pass a custom comma-separated field list of your own.
//!
//! These constants mirror the canonical defaults in `tango-node` and
//! `tango-python` so identical calls return identical bodies across SDKs.

/// The public Tango SaaS endpoint.
pub const DEFAULT_BASE_URL: &str = "https://tango.makegov.com";

/// What a shaped route sends when the call names no `shape`; set it with `.default_shape_mode(...)` on [`Client::builder`](crate::Client::builder).
///
/// A call's own `shape` always wins: a non-empty one is sent as given, and `.shape("")` sends none, whatever the mode.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DefaultShapeMode {
    /// Send the route's `SHAPE_*` preset, the narrow field set each method documents. The default.
    #[default]
    Minimal,
    /// Send no `shape`, so the API applies its own default, usually wider than the preset.
    ApiDefault,
}

/// Default shape for [`Client::list_contracts`](crate::Client::list_contracts).
pub const SHAPE_CONTRACTS_MINIMAL: &str =
    "key,piid,award_date,recipient(display_name),description,total_contract_value";

/// Default shape for the four assistance award lists and details, e.g. [`Client::list_assistance_grants`](crate::Client::list_assistance_grants) and [`Client::get_assistance_grant`](crate::Client::get_assistance_grant).
///
/// Mirrors the API's own default (the same for list and detail).
pub const SHAPE_ASSISTANCE_AWARDS_MINIMAL: &str = concat!(
    "key,fain,uri,award_date,fiscal_year,assistance_type(code,description),",
    "record_type,cfda_number,assistance_listing(number,title),title,",
    "obligated,pragmatic_obligations,face_value_of_loan,loan_subsidy_cost,",
    "awarding_office(*),funding_office(*),recipient(*),place_of_performance(*),",
    "period_of_performance(start_date,current_end_date)",
);

/// Default shape for [`Client::list_budget_accounts`](crate::Client::list_budget_accounts) and [`Client::get_budget_account`](crate::Client::get_budget_account).
///
/// Mirrors the API's own default budget-account shape, including `data_through_period`, `account_category` and `source_anomalies` (typed as [`BudgetSourceAnomaly`](crate::models::BudgetSourceAnomaly) on [`BudgetAccountRecord::source_anomalies`](crate::models::BudgetAccountRecord::source_anomalies)).
pub const SHAPE_BUDGET_ACCOUNTS_MINIMAL: &str = concat!(
    "id,federal_account_symbol,fiscal_year,data_through_period,agency_code,agency_name,",
    "bureau_name,",
    "account_title,bea_category,on_off_budget,subfunction_code,account_category,",
    "requested_ba,enacted_ba,apportioned,obligated_total,outlayed_total,",
    "unobligated_balance,contract_obligated,attribution_status,",
    "attribution_confidence,contract_obligated_estimated,",
    "contract_share_of_obligated_capped,",
    "assistance_obligated,obligated_to_apportioned_pct_capped,",
    "obligated_to_enacted_pct_capped,outlayed_to_obligated_pct_capped,",
    "ba_growth_next_year_pct,source_anomalies",
);

/// Default shape for [`Client::list_entities`](crate::Client::list_entities).
pub const SHAPE_ENTITIES_MINIMAL: &str = "uei,legal_business_name,cage_code,business_types";

/// Default shape for [`Client::get_entity`](crate::Client::get_entity).
pub const SHAPE_ENTITIES_COMPREHENSIVE: &str = concat!(
    "uei,legal_business_name,dba_name,cage_code,",
    "business_types,primary_naics,naics_codes,psc_codes,",
    "email_address,entity_url,description,capabilities,keywords,",
    "physical_address,mailing_address,",
    "federal_obligations(*),congressional_district",
);

/// Default shape for [`Client::list_forecasts`](crate::Client::list_forecasts).
pub const SHAPE_FORECASTS_MINIMAL: &str =
    "id,title,anticipated_award_date,fiscal_year,naics_code,status";

/// Default shape for [`Client::list_opportunities`](crate::Client::list_opportunities).
pub const SHAPE_OPPORTUNITIES_MINIMAL: &str =
    "opportunity_id,title,solicitation_number,response_deadline,active";

/// Default shape for [`Client::list_notices`](crate::Client::list_notices).
pub const SHAPE_NOTICES_MINIMAL: &str = "notice_id,title,solicitation_number,posted_date";

/// Default shape for [`Client::list_protests`](crate::Client::list_protests).
pub const SHAPE_PROTESTS_MINIMAL: &str =
    "case_id,case_number,title,source_system,outcome,filed_date";

/// Suggested list shape for
/// [`Client::list_contract_appeals`](crate::Client::list_contract_appeals).
///
/// Mirrors the API's own list default. Deliberately does not name `decision_text`: the decision body needs an Enterprise plan, so a suggested shape carrying it would make every list page pay for text most callers are not served.
/// Name it explicitly when you are entitled to it; `text_status` and `text_char_count` describe the text at every plan.
pub const SHAPE_CONTRACT_APPEALS_MINIMAL: &str =
    "uuid,board,docket_numbers,decision_date,appellant,judge,decision_type,url";

/// Suggested detail shape for
/// [`Client::get_contract_appeal`](crate::Client::get_contract_appeal).
///
/// Mirrors the API's own detail default. `decision_text` is left out for the same reason as on the list: it runs to about 100,000 characters and needs an Enterprise plan.
pub const SHAPE_CONTRACT_APPEALS_COMPREHENSIVE: &str = concat!(
    "uuid,board,docket_numbers,decision_date,appellant,judge,decision_type,url,",
    "docket_raw,docket_source,decision_date_repaired,decision_type_raw,",
    "listing_year,first_listed_at,listed,text_status,text_char_count",
);

/// Suggested list shape for [`Client::list_dibbs_rfqs`](crate::Client::list_dibbs_rfqs).
pub const SHAPE_DIBBS_RFQS_MINIMAL: &str = concat!(
    "uuid,solicitation,nsn,part_number,nomenclature,quantity,",
    "issue_date,return_by_date,is_open",
);

/// Suggested list shape for [`Client::list_dibbs_rfps`](crate::Client::list_dibbs_rfps).
pub const SHAPE_DIBBS_RFPS_MINIMAL: &str =
    "uuid,solicitation,nsn,part_number,nomenclature,issued_date,closes_date,is_open";

/// Suggested list shape for [`Client::list_dibbs_awards`](crate::Client::list_dibbs_awards).
///
/// `total_contract_price` is the order total repeated on every line item, so never sum it across rows.
pub const SHAPE_DIBBS_AWARDS_MINIMAL: &str = concat!(
    "uuid,award_number,solicitation,nsn,part_number,nomenclature,",
    "awardee_cage,award_date,total_contract_price",
);

/// Suggested list shape for [`Client::list_exclusions`](crate::Client::list_exclusions).
pub const SHAPE_EXCLUSIONS_MINIMAL: &str = concat!(
    "exclusion_key,display_name,entity_name,uei,classification_type,exclusion_type,",
    "excluding_agency_name,activate_date,termination_date,is_currently_excluded",
);

/// Default shape for [`Client::list_grants`](crate::Client::list_grants).
pub const SHAPE_GRANTS_MINIMAL: &str = "grant_id,opportunity_number,title,status(*),agency_code";

/// Default shape for [`Client::list_idvs`](crate::Client::list_idvs).
pub const SHAPE_IDVS_MINIMAL: &str = concat!(
    "key,piid,award_date,recipient(display_name,uei),description,",
    "total_contract_value,obligated,idv_type",
);

/// Default shape for [`Client::get_idv`](crate::Client::get_idv).
pub const SHAPE_IDVS_COMPREHENSIVE: &str = concat!(
    "key,piid,award_date,description,fiscal_year,total_contract_value,obligated,",
    "idv_type,multiple_or_single_award_idv,type_of_idc,period_of_performance(start_date,last_date_to_order),",
    "recipient(display_name,legal_business_name,uei,cage),",
    "awarding_office(*),funding_office(*),place_of_performance(*),parent_award(key,piid),",
    "competition(*),legislative_mandates(*),transactions(*),subawards_summary(*)",
);

/// Default shape for [`Client::list_vehicles`](crate::Client::list_vehicles).
pub const SHAPE_VEHICLES_MINIMAL: &str = concat!(
    "uuid,solicitation_identifier,is_synthetic_solicitation,program_acronym,",
    "organization_id,organization,vehicle_type,description,",
    "idv_count,awardee_count,holder_count,order_winner_count,order_count,total_obligated,",
    "vehicle_obligations,vehicle_contracts_value,latest_award_date,",
    "solicitation_title,solicitation_date",
);

/// Default shape for [`Client::get_vehicle`](crate::Client::get_vehicle).
pub const SHAPE_VEHICLES_COMPREHENSIVE: &str = concat!(
    "uuid,solicitation_identifier,is_synthetic_solicitation,agency_id,program_acronym,",
    "organization_id,organization(*),vehicle_type,who_can_use,",
    "solicitation_title,solicitation_description,solicitation_date,opportunity_id,",
    "naics_code,psc_code,set_aside,",
    "fiscal_year,award_date,latest_award_date,last_date_to_order,",
    "description,idv_count,awardee_count,holder_count,order_winner_count,order_count,total_obligated,",
    "vehicle_obligations,vehicle_contracts_value,",
    "type_of_idc,contract_type,metrics(*)",
);

/// Default shape for [`Client::list_vehicle_awardees`](crate::Client::list_vehicle_awardees).
pub const SHAPE_VEHICLE_AWARDEES_MINIMAL: &str = concat!(
    "uuid,key,piid,award_date,title,order_count,idv_obligations,",
    "idv_contracts_value,recipient(display_name,uei)",
);

/// Default shape for [`Client::list_vehicle_orders`](crate::Client::list_vehicle_orders).
pub const SHAPE_VEHICLE_ORDERS_MINIMAL: &str = concat!(
    "key,piid,award_date,obligated,total_contract_value,description,",
    "recipient(display_name,uei)",
);

/// Default shape for [`Client::list_organizations`](crate::Client::list_organizations).
pub const SHAPE_ORGANIZATIONS_MINIMAL: &str = "key,fh_key,name,level,type,short_name";

/// Default shape for [`Client::list_otas`](crate::Client::list_otas).
pub const SHAPE_OTAS_MINIMAL: &str = concat!(
    "key,piid,award_date,recipient(display_name,uei),description,",
    "total_contract_value,obligated",
);

/// Default shape for [`Client::list_otidvs`](crate::Client::list_otidvs).
pub const SHAPE_OTIDVS_MINIMAL: &str = concat!(
    "key,piid,award_date,recipient(display_name,uei),description,",
    "total_contract_value,obligated,idv_type",
);

/// Default shape for [`Client::list_subawards`](crate::Client::list_subawards).
///
/// The Tango API rejects `id` and `amount` in subaward shapes; stick to the
/// canonical fields below or roll your own subset.
pub const SHAPE_SUBAWARDS_MINIMAL: &str =
    "award_key,prime_recipient(uei,display_name),subaward_recipient(uei,display_name)";

/// Default shape for the subgrant lists and detail, e.g. [`Client::list_subgrants`](crate::Client::list_subgrants) and [`Client::get_subgrant`](crate::Client::get_subgrant): the subgrant twin of [`SHAPE_SUBAWARDS_MINIMAL`].
pub const SHAPE_SUBGRANTS_MINIMAL: &str =
    "award_key,prime_recipient(uei,display_name),subgrant_recipient(uei,display_name)";

/// Default shape for [`Client::list_gsa_elibrary_contracts`](crate::Client::list_gsa_elibrary_contracts).
pub const SHAPE_GSA_ELIBRARY_CONTRACTS_MINIMAL: &str = concat!(
    "uuid,contract_number,schedule,active,listed,delisted_on,",
    "current_option_period_end_date,recipient(display_name,uei),",
    "idv(key,award_date)",
);

/// Default shape for [`Client::list_itdashboard`](crate::Client::list_itdashboard).
/// Mirrors the API's `INVESTMENT_LIST_DEFAULT_SHAPE`.
pub const SHAPE_ITDASHBOARD_INVESTMENTS_MINIMAL: &str = concat!(
    "uii,agency_name,bureau_name,investment_title,",
    "type_of_investment,part_of_it_portfolio,updated_time,url,organization(*)",
);

/// Default shape for [`Client::get_itdashboard`](crate::Client::get_itdashboard).
/// Mirrors the API's `INVESTMENT_RETRIEVE_DEFAULT_SHAPE`.
pub const SHAPE_ITDASHBOARD_INVESTMENTS_COMPREHENSIVE: &str = concat!(
    "uii,agency_code,agency_name,bureau_code,bureau_name,",
    "investment_title,type_of_investment,part_of_it_portfolio,",
    "updated_time,url,organization(*)",
);

/// Suggested list shape for
/// [`Client::list_sled_opportunities`](crate::Client::list_sled_opportunities).
///
/// `description` is detail-only on the API — its median is around 550
/// characters and its tail runs past 120,000 — so it is deliberately absent
/// here. Name it explicitly, or pass `verbose=true` via `extra`.
///
/// `delisted_at` is when the portal stopped listing the solicitation before its deadline; when set, `status` is `closed` and `status_reason` is `delisted`, unless the portal itself already called it closed, awarded or cancelled. It is null for a solicitation never delisted, or seen again since.
pub const SHAPE_SLED_OPPORTUNITIES_MINIMAL: &str = concat!(
    "opportunity_id,solicitation_number,solicitation_type,title,state,",
    "jurisdiction,agency,status,status_reason,delisted_at,posted_date,response_deadline,",
    "source_url,has_documents,first_seen_at,last_change_seen_at",
);

/// Suggested detail shape for
/// [`Client::get_sled_opportunity`](crate::Client::get_sled_opportunity).
///
/// Deliberately does not name `attachments(extracted_text)`. The document body
/// needs a Small plan and the API resolves it only for a caller who names the
/// leaf, so a default shape carrying it would make every detail fetch pay for a
/// document nobody asked to read. Ask for it explicitly instead:
///
/// ```text
/// opportunity_id,attachments(name,size_bytes,extracted_text)
/// ```
pub const SHAPE_SLED_OPPORTUNITIES_COMPREHENSIVE: &str = concat!(
    "opportunity_id,solicitation_number,solicitation_type,",
    "solicitation_type_source,title,description,state,jurisdiction,agency,",
    "status,status_reason,delisted_at,status_computed_at,source_status,source_url,",
    "posted_date,response_deadline,response_deadline_original,",
    "bid_opening_date,bid_opening_raw,category_codes,has_documents,",
    "first_seen_at,last_seen_at,last_change_seen_at,",
    "organization(*),contact(*),meta(*),attachments(*),revisions(*)",
);

/// Suggested list shape for
/// [`Client::list_sled_forecasts`](crate::Client::list_sled_forecasts).
pub const SHAPE_SLED_FORECASTS_MINIMAL: &str = concat!(
    "forecast_id,state,agency,title,estimated_advertisement_date,",
    "estimated_advertisement_raw,procurement_category,procurement_method,",
    "contract_number,incumbent_name,source_url,estimated_value(*)",
);

/// Suggested detail shape for
/// [`Client::get_sled_forecast`](crate::Client::get_sled_forecast).
pub const SHAPE_SLED_FORECASTS_COMPREHENSIVE: &str = concat!(
    "forecast_id,state,agency,title,description,",
    "estimated_advertisement_date,estimated_advertisement_raw,",
    "procurement_category,procurement_method,contract_term,contract_number,",
    "incumbent_name,mbe_dbe_goal,delivery_location,source_url,source_status,",
    "has_documents,first_seen_at,last_seen_at,",
    "organization(*),contact(*),estimated_value(*)",
);

/// Suggested list shape for [`Client::list_sbir_topics`](crate::Client::list_sbir_topics).
pub const SHAPE_SBIR_TOPICS_MINIMAL: &str = concat!(
    "topic_id,topic_number,title,agency,activity,year,",
    "solicitation_number,open_date,close_date,listed_open",
);

/// Suggested list shape for [`Client::list_sbir_solicitations`](crate::Client::list_sbir_solicitations).
pub const SHAPE_SBIR_SOLICITATIONS_MINIMAL: &str = concat!(
    "solicitation_id,solicitation_number,title,program,activity,",
    "cycle_name,solicitation_status,year,start_date,end_date",
);

/// Suggested list shape for [`Client::list_federal_register_documents`](crate::Client::list_federal_register_documents).
///
/// Mirrors the API's default list shape. `full_text` is never on the list.
pub const SHAPE_FEDERAL_REGISTER_MINIMAL: &str = concat!(
    "uuid,document_number,publication_date,type,subtype,title,abstract,action,",
    "agencies,cfr_references,citation,significant,comments_close_on,effective_on,",
    "html_url,pdf_url",
);

/// Suggested detail shape for [`Client::get_federal_register_document`](crate::Client::get_federal_register_document).
///
/// Mirrors the API's default detail shape. `full_text` is left out on purpose: it can run to several MB, so name it when you want it.
pub const SHAPE_FEDERAL_REGISTER_COMPREHENSIVE: &str = concat!(
    "uuid,document_number,publication_date,type,subtype,title,abstract,action,",
    "agencies,cfr_references,citation,significant,comments_close_on,effective_on,",
    "html_url,pdf_url,dates,signing_date,start_page,end_page,volume,docket_ids,",
    "dockets,regulation_id_numbers,topics,correction_of,corrections,",
    "executive_order_number,presidential_document_number,proclamation_number,",
    "comment_url,regulations_dot_gov_url,raw_text_url,body_html_url",
);

/// Suggested list shape for [`Client::list_award_announcements`](crate::Client::list_award_announcements).
///
/// Mirrors the API's default list shape. `text` is left out: it can run past 16,000 characters, so name it when you want it on a list.
pub const SHAPE_AWARD_ANNOUNCEMENTS_MINIMAL: &str = concat!(
    "uuid,source,source_name,source_url,published_date,award_date,title,amount,",
    "value_kind,action_type,announcement_type,awardee_count,piids,is_modification,",
    "is_multiple_award,is_withdrawn,awardees(*)",
);

/// Suggested detail shape for [`Client::get_award_announcement`](crate::Client::get_award_announcement).
///
/// Mirrors the API's default detail shape, including the `awardees(*)` and `organization(*)` expands.
pub const SHAPE_AWARD_ANNOUNCEMENTS_COMPREHENSIVE: &str = concat!(
    "uuid,source,source_name,source_url,published_date,award_date,title,amount,",
    "value_kind,action_type,announcement_type,awardee_count,piids,is_modification,",
    "is_multiple_award,is_withdrawn,awardees(*),source_record_id,text,obligated_at_award,award_kind,",
    "award_uuids,civilian,component,contracting_activity,corrections,",
    "organization(*)",
);

/// Suggested list shape for [`Client::list_ebuy_requests`](crate::Client::list_ebuy_requests).
///
/// Mirrors the API's default list shape. `description` is detail-only; `attachment_count` says whether a detail fetch is worth it.
pub const SHAPE_EBUY_REQUESTS_MINIMAL: &str = concat!(
    "rfq_id,request_type,title,schedule,sin,status,buyer_name,buyer_agency,",
    "buyer_agency_code,reference_number,issue_date,close_date,attachment_count,",
    "link_count,contains_cui,last_seen",
);

/// Suggested detail shape for [`Client::get_ebuy_request`](crate::Client::get_ebuy_request).
///
/// Mirrors the API's own detail default, with the attachment fields named rather than `attachments(*)`. `extracted_text` is left out: document bodies are large and the API serves them only when named.
pub const SHAPE_EBUY_REQUESTS_COMPREHENSIVE: &str = concat!(
    "rfq_id,request_type,title,description,schedule,sin,status,buyer_name,",
    "buyer_agency,buyer_agency_code,buyer_email,buyer_user_id,reference_number,",
    "award_method,contract_type,commercial_type,follow_on,source_sought,issue_date,",
    "close_date,cancel_date,last_mod_date,pop_start_date,pop_end_date,oco_name,",
    "oco_title,oco_agency,oco_phone,oco_aac,ocs_name,ocs_title,ocs_agency,ocs_phone,",
    "ocs_aac,amendment_count,mod_version,qa_document_count,attachment_count,",
    "link_count,contains_cui,amendments,line_items,addresses,detail_fetched,first_seen,last_seen,",
    "organization(*),",
    "attachments(doc_seq_num,doc_name,doc_type,doc_path,is_link,doc_session_date,",
    "cui_status,cui_marking)",
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract_appeal_detail_shape_extends_the_list_shape() {
        assert!(SHAPE_CONTRACT_APPEALS_COMPREHENSIVE
            .starts_with(&format!("{SHAPE_CONTRACT_APPEALS_MINIMAL},")));
        for shape in [
            SHAPE_CONTRACT_APPEALS_MINIMAL,
            SHAPE_CONTRACT_APPEALS_COMPREHENSIVE,
        ] {
            assert!(!shape.contains("decision_text"), "{shape}");
        }
        assert!(!SHAPE_CONTRACT_APPEALS_MINIMAL
            .split(',')
            .any(|f| f == "listed"));
    }

    #[test]
    fn ebuy_detail_shape_leaves_out_document_text() {
        assert!(!SHAPE_EBUY_REQUESTS_COMPREHENSIVE.contains("extracted_text"));
        assert!(SHAPE_EBUY_REQUESTS_COMPREHENSIVE.contains("description"));
    }

    #[test]
    fn ebuy_and_itdashboard_shapes_carry_the_api_default_fields() {
        for shape in [
            SHAPE_EBUY_REQUESTS_MINIMAL,
            SHAPE_EBUY_REQUESTS_COMPREHENSIVE,
        ] {
            assert!(shape.split(',').any(|f| f == "contains_cui"), "{shape}");
        }
        assert!(SHAPE_EBUY_REQUESTS_COMPREHENSIVE.ends_with(",cui_status,cui_marking)"));
        for shape in [
            SHAPE_ITDASHBOARD_INVESTMENTS_MINIMAL,
            SHAPE_ITDASHBOARD_INVESTMENTS_COMPREHENSIVE,
        ] {
            assert!(shape.ends_with(",organization(*)"), "{shape}");
        }
    }

    #[test]
    fn vehicle_shapes_carry_company_counts() {
        for (name, shape) in [
            ("SHAPE_VEHICLES_MINIMAL", SHAPE_VEHICLES_MINIMAL),
            ("SHAPE_VEHICLES_COMPREHENSIVE", SHAPE_VEHICLES_COMPREHENSIVE),
        ] {
            let fields: Vec<&str> = shape.split(',').collect();
            for want in ["awardee_count", "holder_count", "order_winner_count"] {
                assert!(
                    fields.contains(&want),
                    "{name} should carry {want:?}: {shape:?}"
                );
            }
        }
    }
}
