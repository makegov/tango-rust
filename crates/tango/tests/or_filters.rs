//! Every typed filter option encodes a list the way the API splits its param: joined with `|` for an OR filter, with `,` for a comma list, as repeated keys for organizations `type`, and as one value otherwise.
//!
//! The classes are the pinned `xtask/models/inputs/or-filters.json`, traced from tango's filters; `ordering` is a comma list wherever a route takes it.
//! Each route names every field of its options type, so a field added without a class here fails the test.

use httpmock::prelude::*;
use serde_json::Value;
use std::sync::Mutex;
use std::time::Duration;
use tango::{Client, Comma, Pipe};

/// The fields every route reads for paging and shaping, which aren't filters.
const NOT_FILTERS: [&str; 8] = [
    "page",
    "limit",
    "cursor",
    "shape",
    "flat",
    "flat_lists",
    "joiner",
    "extra",
];

static LAST_QUERY: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

fn record(req: &HttpMockRequest) -> bool {
    *LAST_QUERY.lock().expect("lock") = req.query_params.clone().unwrap_or_default();
    true
}

fn last_query() -> Vec<(String, String)> {
    LAST_QUERY.lock().expect("lock").clone()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    Pipe,
    Comma,
    Repeated,
    Single,
}

/// A field type the probe can set, and the encoding that type gives a list.
trait Probe {
    const CLASS: Class;
    fn probe() -> Self;
}

impl Probe for Option<Pipe> {
    const CLASS: Class = Class::Pipe;
    fn probe() -> Self {
        Some(Pipe::from(["p1", "p2"]))
    }
}

impl Probe for Option<Comma> {
    const CLASS: Class = Class::Comma;
    fn probe() -> Self {
        Some(Comma::from(["p1", "p2"]))
    }
}

impl Probe for Vec<String> {
    const CLASS: Class = Class::Repeated;
    fn probe() -> Self {
        vec!["p1".to_string(), "p2".to_string()]
    }
}

impl Probe for Option<String> {
    const CLASS: Class = Class::Single;
    fn probe() -> Self {
        Some("p1".to_string())
    }
}

impl Probe for Option<u32> {
    const CLASS: Class = Class::Single;
    fn probe() -> Self {
        Some(7)
    }
}

impl Probe for Option<bool> {
    const CLASS: Class = Class::Single;
    fn probe() -> Self {
        Some(true)
    }
}

impl Probe for bool {
    const CLASS: Class = Class::Single;
    fn probe() -> Self {
        true
    }
}

fn class_of<T: Probe>(_: &T) -> Class {
    T::CLASS
}

fn or_filters() -> Value {
    let pinned: Value =
        serde_json::from_str(include_str!("../../../xtask/models/inputs/or-filters.json"))
            .expect("or-filters.json parses");
    pinned["resources"].clone()
}

/// The class `or-filters.json` gives `key` on `resource`.
fn expected(classes: &Value, resource: &str, key: &str) -> Class {
    let listed = &classes[resource];
    assert!(listed.is_object(), "{resource} is not in or-filters.json");
    if key == "ordering" {
        return Class::Comma;
    }
    for (list, class) in [
        ("or_pipe", Class::Pipe),
        ("comma_list", Class::Comma),
        ("repeated", Class::Repeated),
    ] {
        if listed[list]
            .as_array()
            .is_some_and(|params| params.iter().any(|p| p == key))
        {
            return class;
        }
    }
    Class::Single
}

/// The pairs `probed` sends beyond `baseline`.
fn added(baseline: &[(String, String)], probed: &[(String, String)]) -> Vec<(String, String)> {
    let mut rest = baseline.to_vec();
    let mut out = Vec::new();
    for pair in probed {
        match rest.iter().position(|p| p == pair) {
            Some(i) => {
                rest.remove(i);
            }
            None => out.push(pair.clone()),
        }
    }
    out
}

/// The param a probed field sent, when it sent the probe value in its class's encoding.
fn sent_key(class: Class, pairs: &[(String, String)]) -> Option<String> {
    let key = pairs.first()?.0.clone();
    let values: Vec<&str> = pairs.iter().map(|(_, v)| v.as_str()).collect();
    let same_key = pairs.iter().all(|(k, _)| *k == key);
    let encoded = match class {
        Class::Pipe => values == ["p1|p2"],
        Class::Comma => values == ["p1,p2"],
        Class::Repeated => values == ["p1", "p2"],
        Class::Single => values.len() == 1,
    };
    (same_key && encoded).then_some(key)
}

/// The top-level field names in a struct's `Debug` output.
fn debug_fields(debug: &str) -> Vec<String> {
    let body = &debug
        [debug.find('{').map_or(debug.len(), |i| i + 1)..debug.rfind('}').unwrap_or(debug.len())];
    let (mut depth, mut names, mut current) = (0_i32, Vec::new(), String::new());
    for ch in body.chars() {
        match ch {
            '{' | '[' | '(' => depth += 1,
            '}' | ']' | ')' => depth -= 1,
            ',' if depth == 0 => {
                names.push(std::mem::take(&mut current));
                continue;
            }
            _ => {}
        }
        current.push(ch);
    }
    names.push(current);
    names
        .iter()
        .filter_map(|field| field.split(':').next())
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .collect()
}

fn field_name(ident: &str) -> &str {
    ident.trim_start_matches("r#")
}

/// One route's probe: its call, its default options, and what they send.
struct Route<'a, T> {
    name: String,
    resource: &'static str,
    classes: &'a Value,
    base: &'a dyn Fn() -> T,
    run: &'a dyn Fn(T) -> tango::Result<()>,
    baseline: Vec<(String, String)>,
    listed: Vec<&'static str>,
}

impl<'a, T> Route<'a, T> {
    fn new(
        name: String,
        resource: &'static str,
        classes: &'a Value,
        base: &'a dyn Fn() -> T,
        run: &'a dyn Fn(T) -> tango::Result<()>,
    ) -> Self {
        run(base()).unwrap_or_else(|e| panic!("{name}: {e}"));
        Self {
            name,
            resource,
            classes,
            base,
            run,
            baseline: last_query(),
            listed: Vec::new(),
        }
    }

    /// Sends the options with one field set to its probe value, which `set` assigns and classifies.
    fn sent(
        &self,
        set: impl FnOnce(&mut T) -> Class,
    ) -> tango::Result<(Class, Vec<(String, String)>)> {
        let mut o = (self.base)();
        let class = set(&mut o);
        (self.run)(o)?;
        Ok((class, added(&self.baseline, &last_query())))
    }

    fn filter(
        &mut self,
        report: &mut Vec<String>,
        field: &'static str,
        set: impl FnOnce(&mut T) -> Class,
    ) {
        self.listed.push(field);
        let route = &self.name;
        match self.sent(set) {
            Err(e) => report.push(format!("{route}: `{field}` failed: {e}")),
            Ok((class, pairs)) => match sent_key(class, &pairs) {
                None => report.push(format!("{route}: `{field}` ({class:?}) sent {pairs:?}")),
                Some(key) => {
                    let want = expected(self.classes, self.resource, &key);
                    if want != class {
                        report.push(format!("{route}: `{field}` sends `{key}` as {class:?}; or-filters.json says {want:?}"));
                    }
                }
            },
        }
    }

    /// A field that sends nothing on its own.
    fn bare(
        &mut self,
        report: &mut Vec<String>,
        field: &'static str,
        set: impl FnOnce(&mut T) -> Class,
    ) {
        self.listed.push(field);
        match self.sent(set) {
            Ok((_, pairs)) if pairs.is_empty() => {}
            other => report.push(format!("{}: `{field}` alone sent {other:?}", self.name)),
        }
    }

    fn finish(self, report: &mut Vec<String>, debug: &str) -> usize {
        let unlisted: Vec<String> = debug_fields(debug)
            .into_iter()
            .filter(|name| {
                !NOT_FILTERS.contains(&name.as_str()) && !self.listed.contains(&name.as_str())
            })
            .collect();
        if !unlisted.is_empty() {
            report.push(format!(
                "{}: fields this test doesn't classify: {unlisted:?}",
                self.name
            ));
        }
        self.listed.len()
    }
}

macro_rules! route {
    ($report:ident, $rt:ident, $client:ident, $ty:ident, $resource:literal, |$c:ident, $o:ident| $call:expr
        $(, base: |$bo:ident| $base:block)?,
        fields: [$($field:ident),* $(,)?]
        $(, path: [$($path:ident),*])?
        $(, bare: [$($bare:ident),*])?
        $(, single_alias: [$($alias:ident),*])? $(,)?) => {{
        let classes = or_filters();
        let base = || {
            #[allow(unused_mut)] // only a route with a `base` setup mutates it
            let mut o = tango::$ty::default();
            $(let $bo = &mut o; $base)?
            o
        };
        let run = |$o: tango::$ty| {
            let $c = &$client;
            $rt.block_on($call).map(|_| ())
        };
        #[allow(unused_mut)] // a route whose options type has no filters never mutates it
        let mut route = Route::new(concat!(stringify!($ty), " on ", $resource).to_string(), $resource, &classes, &base, &run);
        $(route.filter(&mut $report, field_name(stringify!($field)), |o| {
            o.$field = Probe::probe();
            class_of(&o.$field)
        });)*
        $($(route.listed.push(field_name(stringify!($path)));)*)?
        $($(route.bare(&mut $report, field_name(stringify!($bare)), |o| {
            o.$bare = Probe::probe();
            class_of(&o.$bare)
        });)*)?
        $($(
            route.listed.push(field_name(stringify!($alias)));
            let mut o = base();
            o.$alias = Probe::probe();
            assert_eq!(class_of(&o.$alias), Class::Single, "{}: `{}`", route.name, stringify!($alias));
        )*)?
        route.finish(&mut $report, &format!("{:?}", tango::$ty::default()))
    }};
}

#[test]
fn every_typed_filter_encodes_lists_the_way_the_api_splits_them() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let server = MockServer::start();
    server.mock(|when, then| {
        when.method(GET).matches(record);
        then.status(200).json_body(
            serde_json::json!({"count": 0, "next": null, "previous": null, "results": []}),
        );
    });
    let c = Client::builder()
        .api_key("test-key")
        .base_url(server.base_url())
        .retries(0u32)
        .timeout(Duration::from_secs(5))
        .build()
        .expect("client");
    let mut r: Vec<String> = Vec::new();
    let mut checked = 0;
    checked += route!(r, rt, c, AgencyContractsOptions, "agencies_contracts_awarding", |c, o| c.list_agency_awarding_contracts("A1", o),
        fields: [ordering, search]);
    checked += route!(r, rt, c, AgencyContractsOptions, "agencies_contracts_funding", |c, o| c.list_agency_funding_contracts("A1", o),
        fields: [ordering, search]);
    checked += route!(r, rt, c, EntitySubresourceOptions, "entities_contracts", |c, o| c.list_entity_contracts("U1", o),
        fields: [ordering, search]);
    checked += route!(r, rt, c, EntitySubresourceOptions, "entities_idvs", |c, o| c.list_entity_idvs("U1", o),
        fields: [ordering, search]);
    checked += route!(r, rt, c, EntitySubresourceOptions, "entities_otas", |c, o| c.list_entity_otas("U1", o),
        fields: [ordering, search]);
    checked += route!(r, rt, c, EntitySubresourceOptions, "entities_otidvs", |c, o| c.list_entity_otidvs("U1", o),
        fields: [ordering, search]);
    checked += route!(r, rt, c, LcatSubresourceOptions, "entities_lcats", |c, o| c.list_entity_lcats("U1", o),
        fields: [ordering, search]);
    checked += route!(r, rt, c, LcatSubresourceOptions, "idvs_lcats", |c, o| c.list_idv_lcats("I1", o),
        fields: [ordering, search]);
    checked += route!(r, rt, c, ListAgenciesOptions, "agencies", |c, o| c.list_agencies(o),
        fields: [search]);
    checked += route!(r, rt, c, ListAssistanceAwardsOptions, "assistance/grants", |c, o| c.list_assistance_grants(o),
        fields: [exact, key, fain, uri, funding_opportunity_number, uei, recipient, awarding_agency, funding_agency, cfda_number, assistance_type, record_type, business_funds_indicator, disaster_emergency_fund_code, award_date, award_date_gte, award_date_lte, fiscal_year, fiscal_year_gte, fiscal_year_lte, pop_start_date_gte, pop_start_date_lte, pop_end_date_gte, pop_end_date_lte, pop_state, pop_country, pop_zip, obligated_gte, obligated_lte, search, ordering]);
    checked += route!(r, rt, c, ListAssistanceAwardsOptions, "assistance/loans", |c, o| c.list_assistance_loans(o),
        fields: [exact, key, fain, uri, funding_opportunity_number, uei, recipient, awarding_agency, funding_agency, cfda_number, assistance_type, record_type, business_funds_indicator, disaster_emergency_fund_code, award_date, award_date_gte, award_date_lte, fiscal_year, fiscal_year_gte, fiscal_year_lte, pop_start_date_gte, pop_start_date_lte, pop_end_date_gte, pop_end_date_lte, pop_state, pop_country, pop_zip, obligated_gte, obligated_lte, search, ordering]);
    checked += route!(r, rt, c, ListAssistanceAwardsOptions, "assistance/direct_payments", |c, o| c.list_assistance_direct_payments(o),
        fields: [exact, key, fain, uri, funding_opportunity_number, uei, recipient, awarding_agency, funding_agency, cfda_number, assistance_type, record_type, business_funds_indicator, disaster_emergency_fund_code, award_date, award_date_gte, award_date_lte, fiscal_year, fiscal_year_gte, fiscal_year_lte, pop_start_date_gte, pop_start_date_lte, pop_end_date_gte, pop_end_date_lte, pop_state, pop_country, pop_zip, obligated_gte, obligated_lte, search, ordering]);
    checked += route!(r, rt, c, ListAssistanceAwardsOptions, "assistance/other", |c, o| c.list_assistance_other(o),
        fields: [exact, key, fain, uri, funding_opportunity_number, uei, recipient, awarding_agency, funding_agency, cfda_number, assistance_type, record_type, business_funds_indicator, disaster_emergency_fund_code, award_date, award_date_gte, award_date_lte, fiscal_year, fiscal_year_gte, fiscal_year_lte, pop_start_date_gte, pop_start_date_lte, pop_end_date_gte, pop_end_date_lte, pop_state, pop_country, pop_zip, obligated_gte, obligated_lte, search, ordering]);
    checked += route!(r, rt, c, ListAssistanceListingsOptions, "assistance_listings", |c, o| c.list_assistance_listings(o),
        fields: []);
    checked += route!(r, rt, c, ListAwardAnnouncementsOptions, "news/award_announcements", |c, o| c.list_award_announcements(o),
        fields: [search, source, agency, component, published_date_after, published_date_before, award_date_after, award_date_before, amount_min, amount_max, piid, awardee, uei, action_type, announcement_type, civilian, small_business, is_modification, is_multiple_award, include_withdrawn, ordering]);
    checked += route!(r, rt, c, ListBudgetAccountsOptions, "budget/accounts", |c, o| c.list_budget_accounts(o),
        fields: [federal_account_symbol, fiscal_year, fiscal_year_gte, fiscal_year_lte, data_through_period, data_through_period_gte, data_through_period_lte, data_through_period_isnull, agency, agency_code, bureau_name, account_title, subfunction_code, bea_category, on_off_budget, account_category, account_category_in, agency_code_in, bea_category_in, bureau_name_icontains, bureau_name_in, federal_account_symbol_in, fiscal_year_in, subfunction_code_in, actual_vs_requested_contract, actual_vs_requested_contract_gte, actual_vs_requested_contract_lte, actual_vs_requested_contract_capped, actual_vs_requested_contract_capped_gte, actual_vs_requested_contract_capped_lte, apportioned, apportioned_gte, apportioned_lte, apportioned_to_enacted_pct, apportioned_to_enacted_pct_gte, apportioned_to_enacted_pct_lte, apportioned_to_enacted_pct_capped, apportioned_to_enacted_pct_capped_gte, apportioned_to_enacted_pct_capped_lte, assistance_obligated, assistance_obligated_gte, assistance_obligated_lte, assistance_outlayed, assistance_outlayed_gte, assistance_outlayed_lte, ba_growth_next_year_pct, ba_growth_next_year_pct_gte, ba_growth_next_year_pct_lte, contract_obligated, contract_obligated_gte, contract_obligated_lte, contract_outlayed, contract_outlayed_gte, contract_outlayed_lte, contract_share_of_obligated_capped, contract_share_of_obligated_capped_gte, contract_share_of_obligated_capped_lte, enacted_ba, enacted_ba_gte, enacted_ba_lte, enacted_ba_5yr_cagr, enacted_ba_5yr_cagr_gte, enacted_ba_5yr_cagr_lte, enacted_ba_yoy_pct, enacted_ba_yoy_pct_gte, enacted_ba_yoy_pct_lte, obligated_to_apportioned_pct, obligated_to_apportioned_pct_gte, obligated_to_apportioned_pct_lte, obligated_to_apportioned_pct_capped, obligated_to_apportioned_pct_capped_gte, obligated_to_apportioned_pct_capped_lte, obligated_to_enacted_pct, obligated_to_enacted_pct_gte, obligated_to_enacted_pct_lte, obligated_to_enacted_pct_capped, obligated_to_enacted_pct_capped_gte, obligated_to_enacted_pct_capped_lte, obligated_total, obligated_total_gte, obligated_total_lte, obligated_yoy_pct, obligated_yoy_pct_gte, obligated_yoy_pct_lte, outlayed_to_obligated_pct, outlayed_to_obligated_pct_gte, outlayed_to_obligated_pct_lte, outlayed_to_obligated_pct_capped, outlayed_to_obligated_pct_capped_gte, outlayed_to_obligated_pct_capped_lte, outlayed_total, outlayed_total_gte, outlayed_total_lte, requested_ba, requested_ba_gte, requested_ba_lte, unobligated_balance, unobligated_balance_gte, unobligated_balance_lte, unobligated_pct, unobligated_pct_gte, unobligated_pct_lte, search, ordering]);
    checked += route!(r, rt, c, ListBusinessTypesOptions, "business_types", |c, o| c.list_business_types(o),
        fields: []);
    checked += route!(r, rt, c, ListContractAppealsOptions, "contract_appeals", |c, o| c.list_contract_appeals(o),
        fields: [search, board, docket, appellant, judge, decision_type, listed, document_id, decision_date_after, decision_date_before, ordering]);
    // `sort` and `order` build a one-field `ordering`; the `ordering` option takes the comma list.
    checked += route!(r, rt, c, ListContractsOptions, "contracts", |c, o| c.list_contracts(o),
        fields: [exact, solicitation_identifier, naics_code, psc_code, recipient_name, recipient_uei, set_aside_type, keyword, award_date, award_date_gte, award_date_lte, award_type, awarding_agency, funding_agency, commercial_item_acquisition_procedures, expiring_gte, expiring_lte, fiscal_year, fiscal_year_gte, fiscal_year_lte, key, naics, obligated_gte, obligated_lte, piid, pop_end_date_gte, pop_end_date_lte, pop_start_date_gte, pop_start_date_lte, psc, recipient, set_aside, uei, search, ordering],
        bare: [order],
        single_alias: [sort]);
    checked += route!(r, rt, c, ListDepartmentsOptions, "departments", |c, o| c.list_departments(o),
        fields: []);
    checked += route!(r, rt, c, ListDibbsAwardsOptions, "dibbs/awards", |c, o| c.list_dibbs_awards(o),
        fields: [nsn, fsc, part_number, solicitation, award_number, delivery_order_number, purchase_request, awardee_cage, entity, organization, award_date_after, award_date_before, posted_date_after, posted_date_before, total_contract_price_min, total_contract_price_max, search, ordering]);
    checked += route!(r, rt, c, ListDibbsRfpsOptions, "dibbs/rfps", |c, o| c.list_dibbs_rfps(o),
        fields: [open, nsn, fsc, part_number, solicitation, buyer_code, organization, issued_date_after, issued_date_before, closes_date_after, closes_date_before, search, ordering]);
    checked += route!(r, rt, c, ListDibbsRfqsOptions, "dibbs/rfqs", |c, o| c.list_dibbs_rfqs(o),
        fields: [open, nsn, fsc, part_number, solicitation, purchase_request, set_aside, status_code, organization, quantity_min, quantity_max, return_by_date_after, return_by_date_before, issue_date_after, issue_date_before, search, ordering]);
    checked += route!(r, rt, c, ListEbuyRequestsOptions, "ebuy/requests", |c, o| c.list_ebuy_requests(o),
        fields: [search, rfq_id, reference_number, request_type, status, sin, schedule, buyer_agency, agency, contract_number, issue_date_after, issue_date_before, close_date_after, close_date_before, ordering]);
    checked += route!(r, rt, c, ListEntitiesOptions, "entities", |c, o| c.list_entities(o),
        fields: [search, cage_code, cage, naics, name, psc, purpose_of_registration_code, socioeconomic, state, total_awards_obligated_gte, total_awards_obligated_lte, uei, zip_code]);
    checked += route!(r, rt, c, ListExclusionsOptions, "exclusions", |c, o| c.list_exclusions(o),
        fields: [active, delisted, classification_type, exclusion_type, exclusion_program, agency, excluding_agency_code, excluding_agency_name, uei, cage_code, npi, entity_uei, activate_date_after, activate_date_before, termination_date_after, termination_date_before, update_date_after, update_date_before, search, ordering]);
    checked += route!(r, rt, c, ListFederalRegisterDocumentsOptions, "federal_register", |c, o| c.list_federal_register_documents(o),
        fields: [search, document_number, r#type, agency, fr_agency, publication_date_after, publication_date_before, effective_on_after, effective_on_before, comments_close_on_after, comments_close_on_before, comments_open, cfr_title, cfr_part, significant, rin, executive_order_number, ordering]);
    checked += route!(r, rt, c, ListForecastsOptions, "forecasts", |c, o| c.list_forecasts(o),
        fields: [agency, award_date_after, award_date_before, fiscal_year, fiscal_year_gte, fiscal_year_lte, modified_after, modified_before, naics_code, naics_starts_with, ordering, search, source_system, status, id]);
    checked += route!(r, rt, c, ListGrantsOptions, "grants", |c, o| c.list_grants(o),
        fields: [agency, applicant_types, cfda_number, grant_id, funding_categories, funding_instruments, opportunity_number, ordering, posted_date_after, posted_date_before, response_date_after, response_date_before, search, status]);
    checked += route!(r, rt, c, ListGsaElibraryContractsOptions, "gsa_elibrary_contracts", |c, o| c.list_gsa_elibrary_contracts(o),
        fields: [schedule, contract_number, key, piid, uei, sin, search, ordering]);
    checked += route!(r, rt, c, ListIDVsOptions, "idvs", |c, o| c.list_idvs(o),
        fields: [exact, solicitation_identifier, award_date, award_date_gte, award_date_lte, awarding_agency, funding_agency, commercial_item_acquisition_procedures, expiring_gte, expiring_lte, fiscal_year, fiscal_year_gte, fiscal_year_lte, idv_type, key, last_date_to_order_gte, last_date_to_order_lte, naics, piid, pop_start_date_gte, pop_start_date_lte, psc, recipient, set_aside, uei, search, ordering]);
    checked += route!(r, rt, c, ListItdashboardOptions, "itdashboard", |c, o| c.list_itdashboard(o),
        fields: [search, agency_code, agency_name, agency, type_of_investment, updated_time_after, updated_time_before, cio_rating, cio_rating_max, performance_risk, previous_uii]);
    checked += route!(r, rt, c, ListMasSinsOptions, "mas_sins", |c, o| c.list_mas_sins(o),
        fields: [search]);
    checked += route!(r, rt, c, ListNaicsOptions, "naics", |c, o| c.list_naics(o),
        fields: [search, revenue_limit, employee_limit, revenue_limit_gte, revenue_limit_lte, employee_limit_gte, employee_limit_lte]);
    checked += route!(r, rt, c, ListNoticesOptions, "notices", |c, o| c.list_notices(o),
        fields: [exact, active, agency, naics, notice_type, posted_date_after, posted_date_before, psc, response_deadline_after, response_deadline_before, search, set_aside, solicitation_number]);
    checked += route!(r, rt, c, ListOTAsOptions, "otas", |c, o| c.list_otas(o),
        fields: [awarding_agency, funding_agency, piid, recipient, uei, fiscal_year, fiscal_year_gte, fiscal_year_lte, award_date, award_date_gte, award_date_lte, expiring_gte, expiring_lte, pop_start_date_gte, pop_start_date_lte, pop_end_date_gte, pop_end_date_lte, psc, search, ordering, key]);
    checked += route!(r, rt, c, ListOTIDVsOptions, "otidvs", |c, o| c.list_otidvs(o),
        fields: [awarding_agency, funding_agency, piid, recipient, uei, fiscal_year, fiscal_year_gte, fiscal_year_lte, award_date, award_date_gte, award_date_lte, expiring_gte, expiring_lte, pop_start_date_gte, pop_start_date_lte, pop_end_date_gte, pop_end_date_lte, psc, search, ordering, key]);
    checked += route!(r, rt, c, ListOfficesOptions, "offices", |c, o| c.list_offices(o),
        fields: [search]);
    checked += route!(r, rt, c, ListOpportunitiesOptions, "opportunities", |c, o| c.list_opportunities(o),
        fields: [exact, active, awarded, awardee_uei, domain, agency, first_notice_date_after, first_notice_date_before, last_notice_date_after, last_notice_date_before, naics, notice_type, ordering, place_of_performance, psc, response_deadline_after, response_deadline_before, search, set_aside, solicitation_number, opportunity_id]);
    checked += route!(r, rt, c, ListOrganizationsOptions, "organizations", |c, o| c.list_organizations(o),
        fields: [search, r#type, level, cgac, parent, include_inactive]);
    checked += route!(r, rt, c, ListProtestsOptions, "protests", |c, o| c.list_protests(o),
        fields: [source_system, outcome, case_type, agency, case_number, solicitation_number, naics_code, protester, search, filed_date_after, filed_date_before, decision_date_after, decision_date_before]);
    checked += route!(r, rt, c, ListPscOptions, "psc", |c, o| c.list_psc(o),
        fields: [has_awards]);
    checked += route!(r, rt, c, ListSbirSolicitationsOptions, "sbir/solicitations", |c, o| c.list_sbir_solicitations(o),
        fields: [activity, program, solicitation_number, cycle_name, solicitation_status, out_of_cycle, year, start_date_after, start_date_before, end_date_after, end_date_before, search, ordering]);
    checked += route!(r, rt, c, ListSbirTopicsOptions, "sbir/topics", |c, o| c.list_sbir_topics(o),
        fields: [activity, agency, topic_number, cycle_name, solicitation_number, year, doc_source, close_date_after, close_date_before, open_date_after, open_date_before, release_date_after, release_date_before, search, ordering]);
    checked += route!(r, rt, c, ListSledForecastsOptions, "sled/forecasts", |c, o| c.list_sled_forecasts(o),
        fields: [state, agency, procurement_category, procurement_method, contract_number, incumbent_name, advertisement_after, advertisement_before, first_seen_after, first_seen_before, modified_after, modified_before, search, ordering]);
    checked += route!(r, rt, c, ListSledOpportunitiesOptions, "sled/opportunities", |c, o| c.list_sled_opportunities(o),
        fields: [state, jurisdiction, status, active, agency, solicitation_number, solicitation_type, has_documents, revision_kind, naics, nigp, unspsc, category, category_code, posted_after, posted_before, response_deadline_after, response_deadline_before, first_seen_after, first_seen_before, change_seen_after, modified_after, modified_before, platform, native_id, external_id, search, ordering, verbose]);
    checked += route!(r, rt, c, ListSubawardsOptions, "subawards", |c, o| c.list_subawards(o),
        fields: [award_key, prime_uei, sub_uei, awarding_agency, funding_agency, fiscal_year, fiscal_year_gte, fiscal_year_lte, recipient, ordering]);
    checked += route!(r, rt, c, ListSubgrantsOptions, "assistance/subgrants", |c, o| c.list_subgrants(o),
        fields: [assistance_listing, award_key, fain, fiscal_year, fiscal_year_gte, fiscal_year_lte, include_retired, key, prime_assistance_group, prime_uei, recipient, sub_uei, ordering]);
    checked += route!(r, rt, c, ListVehiclesOptions, "vehicles", |c, o| c.list_vehicles(o),
        fields: [search, vehicle_type, type_of_idc, contract_type, set_aside, who_can_use, naics_code, psc_code, program_acronym, agency, organization_id, total_obligated_min, total_obligated_max, idv_count_min, idv_count_max, order_count_min, order_count_max, fiscal_year, award_date_after, award_date_before, last_date_to_order_after, last_date_to_order_before, ordering]);
    checked += route!(r, rt, c, ListIdvAwardsOptions, "idvs_awards", |c, o| c.list_idv_awards("I1", o),
        fields: [exact, award_date, award_date_gte, award_date_lte, award_type, awarding_agency, funding_agency, commercial_item_acquisition_procedures, expiring_gte, expiring_lte, fiscal_year, fiscal_year_gte, fiscal_year_lte, key, naics, obligated_gte, obligated_lte, piid, pop_end_date_gte, pop_end_date_lte, pop_start_date_gte, pop_start_date_lte, psc, recipient, set_aside, uei, search, ordering]);
    checked += route!(r, rt, c, ListIdvChildIdvsOptions, "idvs_idvs", |c, o| c.list_idv_child_idvs("I1", o),
        fields: [exact, award_date, award_date_gte, award_date_lte, awarding_agency, funding_agency, commercial_item_acquisition_procedures, expiring_gte, expiring_lte, fiscal_year, fiscal_year_gte, fiscal_year_lte, idv_type, key, last_date_to_order_gte, last_date_to_order_lte, naics, piid, pop_start_date_gte, pop_start_date_lte, psc, recipient, set_aside, uei, search, ordering]);
    checked += route!(r, rt, c, ListOTIDVAwardsOptions, "otidvs_awards", |c, o| c.list_otidv_awards("O1", o),
        fields: [awarding_agency, funding_agency, piid, recipient, uei, fiscal_year, fiscal_year_gte, fiscal_year_lte, award_date, award_date_gte, award_date_lte, expiring_gte, expiring_lte, pop_start_date_gte, pop_start_date_lte, pop_end_date_gte, pop_end_date_lte, psc, search, ordering, key]);
    checked += route!(r, rt, c, ListLcatsOptions, "entities_lcats", |c, o| c.list_lcats(o), base: |o| { o.uei = Some("U1".into()); },
        fields: [search, ordering],
        path: [uei, idv_key]);
    checked += route!(r, rt, c, ListSubawardsOptions, "contracts_subawards", |c, o| c.list_contract_subawards("K1", Some(o)),
        fields: [award_key, prime_uei, sub_uei, awarding_agency, funding_agency, fiscal_year, fiscal_year_gte, fiscal_year_lte, recipient, ordering]);
    checked += route!(r, rt, c, ListSubawardsOptions, "entities_subawards", |c, o| c.list_entity_subawards("U1", o),
        fields: [award_key, prime_uei, sub_uei, awarding_agency, funding_agency, fiscal_year, fiscal_year_gte, fiscal_year_lte, recipient, ordering]);
    // The contract lists the four groups' subgrant routes, one viewset, under one key.
    checked += route!(r, rt, c, ListSubgrantsOptions, "assistance_direct_payments_subgrants", |c, o| c.list_assistance_grant_subgrants("K1", o),
        fields: [assistance_listing, award_key, fain, fiscal_year, fiscal_year_gte, fiscal_year_lte, include_retired, key, prime_assistance_group, prime_uei, recipient, sub_uei, ordering]);
    checked += route!(r, rt, c, ListSubgrantsOptions, "assistance_direct_payments_subgrants", |c, o| c.list_assistance_loan_subgrants("K1", o),
        fields: [assistance_listing, award_key, fain, fiscal_year, fiscal_year_gte, fiscal_year_lte, include_retired, key, prime_assistance_group, prime_uei, recipient, sub_uei, ordering]);
    checked += route!(r, rt, c, ListSubgrantsOptions, "assistance_direct_payments_subgrants", |c, o| c.list_assistance_direct_payment_subgrants("K1", o),
        fields: [assistance_listing, award_key, fain, fiscal_year, fiscal_year_gte, fiscal_year_lte, include_retired, key, prime_assistance_group, prime_uei, recipient, sub_uei, ordering]);
    checked += route!(r, rt, c, ListSubgrantsOptions, "assistance_direct_payments_subgrants", |c, o| c.list_assistance_other_subgrants("K1", o),
        fields: [assistance_listing, award_key, fain, fiscal_year, fiscal_year_gte, fiscal_year_lte, include_retired, key, prime_assistance_group, prime_uei, recipient, sub_uei, ordering]);
    checked += route!(r, rt, c, ListSubgrantsOptions, "entities_subgrants", |c, o| c.list_entity_subgrants("U1", o),
        fields: [assistance_listing, award_key, fain, fiscal_year, fiscal_year_gte, fiscal_year_lte, include_retired, key, prime_assistance_group, prime_uei, recipient, sub_uei, ordering]);
    checked += route!(r, rt, c, ListVehicleOrdersOptions, "vehicles_orders", |c, o| c.list_vehicle_orders("V1", o),
        fields: [ordering]);
    assert!(checked > 600, "checked only {checked} fields");
    assert!(r.is_empty(), "{} mismatches:\n{}", r.len(), r.join("\n"));
}
