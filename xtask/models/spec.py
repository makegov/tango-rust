"""The naming, typing, and documentation decisions the generator applies on top of its inputs.

`TOPS` lists every top-level record with the contract resource its shape comes from and the file it lands in; `NAMES` names the nested records; `TYPES` overrides a leaf's type where the Django introspection is missing or wrong; `KINDS` says whether an expand is a list or an object.
"""

TOPS = [
    ("AgencyRecord", "agencies", "agency.rs"),
    ("DepartmentRecord", "departments", "agency.rs"),
    ("OfficeRecord", "offices", "agency.rs"),
    ("OrganizationRecord", "organizations", "organization.rs"),
    ("ContractRecord", "contracts", "contract.rs"),
    ("IDVRecord", "idvs", "idv.rs"),
    ("OTARecord", "otas", "ota.rs"),
    ("OTIDVRecord", "otidvs", "ota.rs"),
    ("SubawardRecord", "subawards", "subaward.rs"),
    ("SubgrantRecord", "assistance/subgrants", "subgrant.rs"),
    ("AssistanceAwardRecord", "assistance/grants", "assistance_award.rs"),
    ("VehicleRecord", "vehicles", "vehicle.rs"),
    ("GsaElibraryContractRecord", "gsa_elibrary_contracts", "gsa.rs"),
    ("LcatRecord", "entities_lcats", "lcat.rs"),
    ("EntityRecord", "entities", "entity.rs"),
    ("OpportunityRecord", "opportunities", "opportunity.rs"),
    ("NoticeRecord", "notices", "opportunity.rs"),
    ("ForecastRecord", "forecasts", "forecast.rs"),
    ("GrantRecord", "grants", "grant.rs"),
    ("ExclusionRecord", "exclusions", "exclusion.rs"),
    ("FederalRegisterDocumentRecord", "federal_register", "federal_register.rs"),
    ("ITDashboardInvestmentRecord", "itdashboard", "itdashboard.rs"),
    ("AwardAnnouncementRecord", "news/award_announcements", "award_announcement.rs"),
    ("DibbsRfqRecord", "dibbs/rfqs", "dibbs.rs"),
    ("DibbsRfpRecord", "dibbs/rfps", "dibbs.rs"),
    ("DibbsAwardRecord", "dibbs/awards", "dibbs.rs"),
    ("EbuyRequestRecord", "ebuy/requests", "ebuy_request.rs"),
    ("SbirTopicRecord", "sbir/topics", "sbir.rs"),
    ("SbirSolicitationRecord", "sbir/solicitations", "sbir.rs"),
    ("SledOpportunityRecord", "sled/opportunities", "sled.rs"),
    ("SledForecastRecord", "sled/forecasts", "sled.rs"),
    ("BudgetAccountRecord", "budget/accounts", "budget_account.rs"),
    ("ContractAppealRecord", "contract_appeals", "contract_appeal.rs"),
    ("ProtestRecord", "protests", "protest.rs"),
    ("NaicsRecord", "naics", "reference.rs"),
    ("PscRecord", "psc", "reference.rs"),
    ("MasSinRecord", "mas_sins", "reference.rs"),
    ("BusinessTypeRecord", "business_types", "reference.rs"),
    ("AssistanceListingRecord", "assistance_listings", "reference.rs"),
]
FILES = {t: f for t, _, f in TOPS}
NAMES = {}
KINDS = {}
TYPES = {}
HINT_MODELS = {}
HINT_ALIASES = {}
CODE_LIST = set()
LEAF_SCALAR = set()
MODEL_DOCS = {}
FIELD_DOCS = {}
GENERIC_OBJECT_DOCS = {}
DD_SOURCES = {}
BOOL_NAMES = set()
INT_NAMES = set()
FLOAT_NAMES = set()

# ---- nested model names (shared payloads first)
OFFICE = "OrganizationOfficePayload"
for e in ("awarding_office", "funding_office", "office", "organization"):
    NAMES[("*", e)] = OFFICE
NAMES.update({
    ("SledOpportunityRecord", "organization"): "SledOpportunityOrganization",
    ("SledForecastRecord", "organization"): "SledForecastOrganization",
    ("*", "competition"): "AwardCompetition",
    ("*", "legislative_mandates"): "LegislativeMandates",
    ("*", "obligations_by_fiscal_year"): "FiscalYearObligation",
    ("*", "officers"): "AwardOfficers",
    ("*", "highly_compensated_officers"): "HighlyCompensatedOfficer",
    ("*", "parent_award"): "ParentAward",
    ("*", "period_of_performance"): "PeriodOfPerformance",
    ("IDVRecord", "period_of_performance"): "IDVPeriodOfPerformance",
    ("VehicleAwardeeRecord", "period_of_performance"): "IDVPeriodOfPerformance",
    ("*", "subawards_summary"): "SubawardsSummary",
    ("*", "transactions"): "AwardTransaction",
    ("AssistanceAwardRecord", "transactions"): "AssistanceTransaction",
    ("AssistanceAwardRecord", "listings"): "AssistanceAwardListing",
    ("AssistanceAwardRecord", "recipient"): "AssistanceRecipient",
    ("AssistanceAwardRecord", "recipient_address"): "AssistanceRecipientAddress",
    ("AssistanceAwardRecord", "place_of_performance"): "AssistancePlaceOfPerformance",
    ("AssistanceAwardRecord", "assistance_listing"): "AssistanceListingSummary",
    ("AssistanceRecipient", "highest_owner"): "AssistanceRecipientOwner",
    ("ContractRecord", "recipient"): "AwardRecipient",
    ("IDVRecord", "recipient"): "AwardRecipient",
    ("OTARecord", "recipient"): "AwardRecipient",
    ("OTIDVRecord", "recipient"): "AwardRecipient",
    ("VehicleAwardeeRecord", "recipient"): "AwardRecipient",
    ("ContractRecord", "place_of_performance"): "AwardPlaceOfPerformance",
    ("IDVRecord", "place_of_performance"): "AwardPlaceOfPerformance",
    ("OTARecord", "place_of_performance"): "AwardPlaceOfPerformance",
    ("OTIDVRecord", "place_of_performance"): "AwardPlaceOfPerformance",
    ("VehicleAwardeeRecord", "place_of_performance"): "AwardPlaceOfPerformance",
    ("ContractRecord", "vehicle"): "VehicleSummary",
    ("*", "gsa_elibrary"): "IDVGsaElibrary",
    ("IDVRecord", "awards"): "ContractRecord",
    ("VehicleAwardeeRecord", "awards"): "ContractRecord",
    ("VehicleAwardeeRecord", "orders"): "ContractRecord",
    ("VehicleRecord", "awardees"): "VehicleAwardeeRecord",
    ("VehicleRecord", "opportunity"): "OpportunityRecord",
    ("VehicleRecord", "agency_details"): "VehicleAgencyDetails",
    ("VehicleRecord", "competition_details"): "VehicleCompetitionDetails",
    ("VehicleRecord", "metrics"): "VehicleMetrics",
    ("SubawardRecord", "prime_recipient"): "RecipientSummary",
    ("SubawardRecord", "subaward_recipient"): "RecipientSummary",
    ("SubgrantRecord", "prime_recipient"): "RecipientSummary",
    ("SubgrantRecord", "subgrant_recipient"): "RecipientSummary",
    ("LcatRecord", "recipient"): "RecipientSummary",
    ("GsaElibraryContractRecord", "recipient"): "RecipientSummary",
    ("SubawardRecord", "place_of_performance"): "SubawardPlaceOfPerformance",
    ("SubgrantRecord", "place_of_performance"): "SubawardPlaceOfPerformance",
    ("SubawardRecord", "fsrs_details"): "FsrsDetails",
    ("SubgrantRecord", "fsrs_details"): "FsrsDetails",
    ("SubawardRecord", "subaward_details"): "SubawardDetails",
    ("SubgrantRecord", "subgrant_details"): "SubgrantDetails",
    ("*", "agency"): "AgencyRecord",
    ("*", "department"): "DepartmentRecord",
    ("OpportunityRecord", "latest_notice"): "LatestNotice",
    ("OpportunityRecord", "meta"): "OpportunityMeta",
    ("NoticeRecord", "meta"): "OpportunityMeta",
    ("OpportunityMeta", "notice_type"): "NoticeType",
    ("OpportunityRecord", "notice_history"): "NoticeHistoryEntry",
    ("OpportunityRecord", "awards"): "OpportunityAward",
    ("OpportunityRecord", "primary_contact"): "OpportunityContact",
    ("OpportunityRecord", "secondary_contact"): "OpportunityContact",
    ("NoticeRecord", "primary_contact"): "OpportunityContact",
    ("NoticeRecord", "secondary_contact"): "OpportunityContact",
    ("OpportunityRecord", "place_of_performance"): "OpportunityPlaceOfPerformance",
    ("NoticeRecord", "place_of_performance"): "OpportunityPlaceOfPerformance",
    ("OpportunityRecord", "attachments"): "OpportunityAttachment",
    ("NoticeRecord", "attachments"): "OpportunityAttachment",
    ("NoticeRecord", "opportunity"): "NoticeOpportunity",
    ("GrantRecord", "attachments"): "GrantAttachment",
    ("GrantRecord", "cfda_numbers"): "GrantCfdaNumber",
    ("EbuyRequestRecord", "attachments"): "EbuyAttachment",
    ("SledOpportunityRecord", "attachments"): "SledAttachment",
    ("SledOpportunityRecord", "contact"): "SledContact",
    ("SledForecastRecord", "contact"): "SledContact",
    ("SledOpportunityRecord", "meta"): "SledMeta",
    ("SledOpportunityRecord", "revisions"): "SledRevision",
    ("SledForecastRecord", "estimated_value"): "SledEstimatedValue",
    ("EntityRecord", "highest_owner"): "EntityOwner",
    ("EntityRecord", "immediate_owner"): "EntityOwner",
    ("EntityRecord", "mailing_address"): "EntityAddress",
    ("EntityRecord", "physical_address"): "EntityAddress",
    ("EntityRecord", "naics_codes"): "EntityNaicsCode",
    ("EntityRecord", "sba_business_types"): "EntitySbaBusinessType",
    ("EntityRecord", "relationships"): "EntityRelationship",
    ("EntityRecord", "federal_obligations"): "FederalObligations",
    ("NaicsRecord", "federal_obligations"): "FederalObligations",
    ("OrganizationRecord", "parent"): "OrganizationSummary",
    ("OrganizationRecord", "children"): "OrganizationSummary",
    ("OrganizationRecord", "ancestors"): "OrganizationSummary",
    ("PscRecord", "current"): "PscDescription",
    ("PscRecord", "historical"): "PscDescription",
    ("ProtestRecord", "decisions"): "ProtestDecision",
    ("ProtestRecord", "dockets"): "ProtestDocket",
    ("ProtestRecord", "resolved_protester"): "ProtestResolvedEntity",
    ("SbirSolicitationRecord", "documents"): "SbirSolicitationDocument",
    ("SbirSolicitationRecord", "topics"): "SbirSolicitationTopic",
    ("BudgetAccountRecord", "narratives"): "BudgetAccountNarrative",
    ("AwardAnnouncementRecord", "awardees"): "AwardAnnouncementAwardee",
    ("DibbsAwardRecord", "awardee"): "DibbsAwardee",
})
for e in ("transactions", "obligations_by_fiscal_year", "listings", "awards", "orders", "awardees", "attachments",
          "notice_history", "business_types", "naics_codes", "sba_business_types", "relationships",
          "highly_compensated_officers", "ancestors", "children", "decisions", "dockets", "narratives", "revisions",
          "documents", "topics", "applicant_types", "funding_categories", "funding_instruments", "cfda_numbers",
          "historical", "cio_evaluation", "contracts", "cost_pools_towers", "funding_sources", "operational_analysis",
          "performance_actual", "performance_metrics", "projects"):
    KINDS[("*", e)] = "list"
CODE_LIST = {("EntityRecord", "business_types"), ("EntityRecord", "naics_codes"), ("EntityRecord", "sba_business_types")}

HINT_MODELS = {
    "AgencyRecord": ["Agency"],
    "DepartmentRecord": ["Department"],
    "OfficeRecord": ["Office"],
    "OrganizationSummary": ["Organization"],
    "AwardCompetition": ["IDV"],
    "AwardOfficers": ["ContractOfficers"],
    "ContractRecord": ["Contract"],
    "VehicleAwardeeRecord": ["IDV"],
    "VehicleSummary": ["Vehicle"],
    "VehicleMetrics": ["VehicleStats"],
    "IDVGsaElibrary": ["GsaELibraryContract"],
    "BudgetAccountAppendix": ["BudgetAccountAppendix"],
    "BudgetAccountNarrative": ["BudgetAccountNarrative"],
    "EbuyAttachment": ["EbuyAttachment"],
    "OpportunityAttachment": ["OpportunityAttachment"],
    "SledAttachment": ["SledAttachment"],
    "SledRevision": ["SledOpportunityRevision"],
    "PscDescription": ["ProductServiceCodeDescription"],
    "ProtestDocket": ["BidProtest"],
    "ProtestDecision": ["BidProtestDocument"],
    "EntityWorkforce": ["EntityWorkforce"],
    "NaicsSizeStandards": ["NaicsSizeStandard"],
    "GrantFundingDetails": ["GrantOpportunity"],
    "GrantImportantDates": ["GrantOpportunity"],
    "VehicleCompetitionDetails": ["IDV"],
}
HINT_ALIASES = {
    ("IDVGsaElibrary", "sins"): "sin_codes",
    ("VehicleSummary", "description"): "descriptions",
    ("VehicleCompetitionDetails", "most_recent_solicitation_date"): "solicitation_date",
    ("VehicleCompetitionDetails", "original_solicitation_date"): "solicitation_date",
    ("VehicleCompetitionDetails", "set_aside"): "type_of_set_aside",
}
CODE = "rust:CodeDescription"
OFFICE_T = "rust:OrganizationOfficePayload"
TYPES.update({
    # Codes that carry leading zeros travel as strings even when the column is an integer.
    ("DepartmentRecord", "code"): "str",
    ("AgencyRecord", "code"): "str",
    ("OrganizationSummary", "code"): "str",
    ("OrganizationSummary", "fh_key"): "str",
    ("CodeDescription", "code"): "str",
    # Vehicle choice leaves are rendered as {code, description} by `*_choice` properties.
    ("VehicleRecord", "contract_type"): CODE,
    ("VehicleRecord", "type_of_idc"): CODE,
    ("VehicleRecord", "vehicle_type"): CODE,
    ("VehicleRecord", "who_can_use"): CODE,
    ("VehicleRecord", "awardee_count"): "int",
    ("VehicleRecord", "holder_count"): "int",
    ("VehicleRecord", "order_winner_count"): "int",
    ("VehicleRecord", "vehicle_contracts_value"): "float",
    ("VehicleRecord", "vehicle_obligations"): "float",
    ("VehicleAgencyDetails", "awarding_office"): OFFICE_T,
    ("VehicleAgencyDetails", "funding_office"): OFFICE_T,
    ("VehicleAwardeeRecord", "order_count"): "int",
    ("VehicleAwardeeRecord", "idv_obligations"): "float",
    ("VehicleAwardeeRecord", "idv_contracts_value"): "float",
    ("VehicleAwardeeRecord", "title"): "str",
    ("VehicleAwardeeRecord", "vehicle_uuid"): "str",
    ("IDVRecord", "vehicle_uuid"): "str",
    ("AwardTransaction", "obligated"): "float",
    ("AwardTransaction", "transaction_date"): "date",
    ("HighlyCompensatedOfficer", "amount"): "float",
    ("SubawardsSummary", "count"): "int",
    ("SubawardsSummary", "total_amount"): "float",
    ("IDVPeriodOfPerformance", "last_date_to_order"): "date",
    ("SubawardDetails", "amount"): "float",
    ("SubgrantDetails", "amount"): "float",
    ("SubawardDetails", "action_date"): "datetime",
    ("SubgrantDetails", "action_date"): "datetime",
    ("FsrsDetails", "year"): "int",
    ("FsrsDetails", "month"): "int",
    ("FsrsDetails", "last_modified_date"): "datetime",
    # Prod sends `E` and the text `null` beside `Y` and `N`, so a boolean would drop values.
    ("EntityNaicsCode", "sba_small_business"): "str",
    ("EntityPastPerformance", "summary"): "rust:EntityPastPerformanceSummary",
    ("EntityPastPerformance", "top_agencies"): "rust:Vec<EntityPastPerformanceAgency>",
    ("FederalObligations", "active"): "rust:ObligationTotals",
    ("FederalObligations", "total"): "rust:ObligationTotals",
    ("EntityRecord", "g2x_employee_count"): "str",
    ("EntityRecord", "g2x_about"): "str",
    ("EntityRecord", "g2x_ai_summary"): "str",
    ("OrganizationBudgetAppropriation", "summary"): "rust:OrganizationBudgetAppropriationSummary",
    ("OrganizationBudgetAppropriation", "top_accounts"): "rust:Vec<OrganizationBudgetAppropriationAccount>",
    ("OrganizationBudgetSpending", "summary"): "rust:OrganizationBudgetSpendingSummary",
    ("OrganizationBudgetSpending", "top_accounts"): "rust:Vec<OrganizationBudgetSpendingAccount>",
    ("OrganizationBudgetAppropriation", "fiscal_year"): "int",
    ("OrganizationBudgetSpending", "fiscal_year"): "int",
    ("OrganizationSummary", "level"): "int",
    ("OpportunityAward", "award_amount"): "float",
    ("NoticeHistoryEntry", "deleted"): "bool",
    ("NoticeHistoryEntry", "latest"): "bool",
    ("NoticeHistoryEntry", "index"): "int",
    ("NoticeHistoryEntry", "posted_date"): "datetime",
    ("OpportunityAttachment", "file_size"): "int",
    ("OpportunityMeta", "attachments_count"): "int",
    ("OpportunityMeta", "files_count"): "int",
    ("OpportunityMeta", "links_count"): "int",
    ("OpportunityMeta", "notices_count"): "int",
    ("SledEstimatedValue", "min"): "float",
    ("SledEstimatedValue", "max"): "float",
    ("SledEstimatedValue", "raw"): "str",
    ("SledAttachment", "pages"): "int",
    ("SledAttachment", "word_count"): "int",
    ("SledAttachment", "char_count"): "int",
    ("SledRevision", "changed_fields"): "list_str",
    ("SledMeta", "jurisdiction_declared"): "bool",
    ("SledMeta", "last_change_source_declared"): "bool",
    ("SledMeta", "attachment_count"): "int",
    ("SledMeta", "revision_count"): "int",
    ("ProtestRecord", "case_id"): "str",
    ("ProtestRecord", "digest"): "str",
    ("ProtestResolvedAgency", "match_confidence"): "str",
    ("ProtestResolvedEntity", "match_confidence"): "str",
    ("ProtestDocket", "digest"): "str",
    ("DibbsRfqRecord", "is_open"): "bool",
    # Text, not f64, so `DibbsRfqRecord` keeps `Eq` and adding this expand isn't a breaking change.
    ("DibbsRfqProcurementHistory", "quantity"): "str",
    ("DibbsRfqProcurementHistory", "unit_cost"): "str",
    ("DibbsRfpRecord", "is_open"): "bool",
    ("ExclusionRecord", "is_currently_excluded"): "bool",
    ("ExclusionRecord", "display_name"): "str",
    ("EntityRecord", "display_name"): "str",
    ("GsaElibraryContractRecord", "uei"): "str",
    ("ITDashboardInvestmentRecord", "url"): "str",
    ("SbirTopicRecord", "activity"): "str",
    ("SbirSolicitationRecord", "activity"): "str",
    ("SubawardRecord", "fsrs_report_id"): "str",
    ("EbuyAttachment", "extracted_text"): "str",
    ("AwardAnnouncementAwardee", "small_business"): "bool",
    ("AwardAnnouncementAwardee", "location"): "str",
    ("VehicleCompetitionDetails", "number_of_offers_received"): "int",
    ("VehicleMetrics", "avg_offers_received"): "float",
})
# The forecast display fields are `NormalizedForecastRecord.display_data`, typed by that Pydantic model; the top-level ones fall back to the raw feed's text.
for f in ("contract_vehicle", "estimated_period", "place_of_performance", "set_aside"):
    TYPES[("ForecastRecord", f)] = "str"
    TYPES[("ForecastDisplay", f)] = "str"
for f in ("agency", "description", "naics_code", "status", "title"):
    TYPES[("ForecastDisplay", f)] = "str"
TYPES[("ForecastDisplay", "anticipated_award_date")] = "date"
TYPES[("ForecastDisplay", "fiscal_year")] = "int"
TYPES[("ForecastRecord", "primary_contact")] = "rust:ForecastContact"
TYPES[("ForecastDisplay", "primary_contact")] = "rust:ForecastContact"
# IT Dashboard `details` is a subset of a JSON column: text fields, per the data dictionary. Its `funding` amounts take their type from the pin's `funding.*`.
for f in ("business_case_url", "change_in_status", "current_uii", "investment_description",
          "it_infrastructure_and_management_type", "mission_delivery_and_management_support_area",
          "mission_support_investment_categories", "national_security_system_identifier", "previous_uii", "public_urls",
          "shared_services_category", "shared_services_identifier"):
    TYPES[("ITDashboardInvestmentDetails", f)] = "str"
# JSON columns that hold a list of scalars.
for m, f in (("EntityRecord", "naics_small_codes"), ("EntityRecord", "psc_codes"),
             ("FederalRegisterDocumentRecord", "corrections"), ("FederalRegisterDocumentRecord", "docket_ids"),
             ("FederalRegisterDocumentRecord", "regulation_id_numbers"), ("FederalRegisterDocumentRecord", "topics"),
             ("MasSinRecord", "naics_codes")):
    TYPES[(m, f)] = "list_str"
TYPES[("AwardAnnouncementRecord", "corrections")] = "rust:Vec<AwardAnnouncementCorrection>"
TYPES[("SledOpportunityRecord", "category_codes")] = "rust:Vec<SledCategoryCode>"
TYPES[("ExclusionRecord", "primary_address")] = "rust:ExclusionAddress"
TYPES[("ExclusionRecord", "secondary_address")] = "rust:ExclusionAddress"
TYPES[("ExclusionRecord", "references")] = "rust:ExclusionReference"
TYPES[("FederalRegisterDocumentRecord", "agencies")] = "rust:Vec<FederalRegisterAgency>"
TYPES[("SledRevision", "changes")] = "rust:SledRevisionChanges"

# The kind of value the API sends for a nested leaf that no Django field, type override, or data dictionary row describes, where it isn't text (`expand:<resource>.<path>` for a leaf that sends that expand's payload); the decode fixtures read it, the records don't.
WIRE_KINDS = {
    **{(m, f): "date" for m, f in (
        ("EntitySbaBusinessType", "entry_date"), ("EntitySbaBusinessType", "exit_date"), ("NoticeArchive", "date"),
        ("OpportunityAward", "award_date"), ("PeriodOfPerformance", "current_end_date"), ("PeriodOfPerformance", "start_date"), ("IDVPeriodOfPerformance", "start_date"),
        ("PeriodOfPerformance", "ultimate_completion_date"), ("VehicleSummary", "solicitation_date"))},
    ("OrganizationBudgetAppropriation", "n_accounts"): "int",
    ("OrganizationBudgetSpending", "n_orgs_in_rollup"): "int",
    ("SubawardDetails", "fiscal_year"): "int",
    ("SubgrantDetails", "fiscal_year"): "int",
    # The bare leaf renders the award's stored transaction snapshot: the `transactions` expand's fields, plus the source columns an older snapshot carries (`UNLISTED_FIELDS`).
    ("ContractRecord", "transactions"): "expand:contracts.transactions",
    # Older transaction snapshots send their FPDS indicators as `Y`/`N` text.
    ("AwardTransaction", "closed_status"): "flag_text",
    ("AwardTransaction", "purchase_card_as_payment_method"): "flag_text",
    # Typed as text in the record (see `TYPES`), but sent as numbers.
    ("DibbsRfqProcurementHistory", "quantity"): "float",
    ("DibbsRfqProcurementHistory", "unit_cost"): "float",
}

# Objects tango builds with a fixed set of keys, under a leaf rather than an expand: the generator emits a record for each, with the field kinds of the tango code that builds it.
# `Value` is left only for JSON whose structure is the upstream source's (`raw_data`, `source_data`, the Federal Register's citation, docket, RIN, and regulations.gov blocks, eBuy and Grants.gov payloads, an exclusion's `more_locations`, IT Dashboard sub-tables).
_MONEY = "float"
LEAF_RECORDS = {
    "ObligationTotals": {
        "file": "common.rs",
        "doc": "Obligation totals and counts: the `total` and `active` halves of a [`FederalObligations`] payload.\nOnly an entity's payload carries the subaward and IDV figures.",
        "fields": {"awards_obligated": _MONEY, "awards_count": "int", "subawards_obligated": _MONEY, "subawards_count": "int", "idv_count": "int"},
    },
    "ForecastContact": {
        "file": "forecast.rs",
        "doc": "A forecast's primary contact, as the agency feed names one.",
        "fields": {"name": "str", "email": "str", "phone": "str", "title": "str"},
    },
    "EntityPastPerformanceSummary": {
        "file": "entity.rs",
        "doc": "The `summary` of an [`EntityPastPerformance`]: the entity's prime awards across every agency.",
        "fields": {"total_obligated": _MONEY, "total_awards": "int", "agency_count": "int", "naics_count": "int", "psc_count": "int"},
    },
    "EntityPastPerformanceAgency": {
        "file": "entity.rs",
        "doc": "One of the agencies in an [`EntityPastPerformance`]'s `top_agencies`, by obligations.",
        "fields": {"agency_code": "str", "agency_name": "str", "department_code": "str", "department_name": "str", "obligations": _MONEY, "awards_count": "int", "top_naics": "list_str", "top_psc": "list_str"},
    },
    "BudgetAccountRequest": {
        "file": "budget_account.rs",
        "doc": "The President's budget request by object class, the `request` of a [`BudgetAccountAppendix`], in dollars.",
        "fields": {f: _MONEY for f in (
            "requested_personnel_comp", "requested_personnel_benefits", "requested_travel", "requested_transportation",
            "requested_rent_communications_utilities", "requested_printing", "requested_contractual_services",
            "requested_supplies_materials", "requested_equipment", "requested_land_structures", "requested_investments_loans",
            "requested_grants_subsidies", "requested_insurance_claims", "requested_interest_dividends",
            "requested_other_object_class", "requested_total_from_object_class")},
    },
    "OrganizationBudgetAppropriationSummary": {
        "file": "organization.rs",
        "doc": "The `summary` of an [`OrganizationBudgetAppropriation`]: summed budget authority and lifecycle amounts, with ratios recomputed from the sums.",
        "fields": {**{f: _MONEY for f in (
            "requested_ba", "enacted_ba", "apportioned", "obligated_total", "outlayed_total", "unobligated_balance",
            "contract_obligated", "assistance_obligated", "enacted_to_requested_pct", "apportioned_to_enacted_pct",
            "obligated_to_apportioned_pct", "obligated_to_enacted_pct", "outlayed_to_obligated_pct",
            "contract_share_of_obligated")}},
    },
    "OrganizationBudgetAppropriationAccount": {
        "file": "organization.rs",
        "doc": "One of the budget accounts in an [`OrganizationBudgetAppropriation`]'s `top_accounts`, by enacted budget authority.",
        "fields": {"federal_account_symbol": "str", "account_title": "str", "bureau_name": "str", "bea_category": "str",
                   **{f: _MONEY for f in ("enacted_ba", "obligated_total", "outlayed_total", "contract_obligated",
                                          "contract_share_of_obligated_capped", "obligated_to_apportioned_pct_capped",
                                          "ba_growth_next_year_pct")}},
    },
    "OrganizationBudgetSpendingSummary": {
        "file": "organization.rs",
        "doc": "The `summary` of an [`OrganizationBudgetSpending`]: contract spending through the organization's funding offices.",
        "fields": {"contract_obligated": _MONEY, "contract_outlayed": _MONEY, "n_distinct_recipients": "int", "n_distinct_accounts": "int",
                   "n_distinct_funding_offices": "int", "n_contracts": "int"},
    },
    "OrganizationBudgetSpendingAccount": {
        "file": "organization.rs",
        "doc": "One of the budget accounts in an [`OrganizationBudgetSpending`]'s `top_accounts`, by contract obligations.",
        "fields": {"federal_account_symbol": "str", "account_title": "str", "contract_obligated": _MONEY, "contract_outlayed": _MONEY,
                   "n_distinct_recipients": "int"},
    },
    "AwardAnnouncementCorrection": {
        "file": "award_announcement.rs",
        "doc": "One correction the Department of War applied to an [`AwardAnnouncementRecord`].",
        "fields": {"article_id": "str", "position": "int", "publish_date": "date", "text": "str", "changes": "list_json"},
        "docs": {"changes": "Each change, as `{field, previous, corrected}`; `previous` and `corrected` take the type of the field they change."},
    },
    "SledCategoryCode": {
        "file": "sled.rs",
        "doc": "One classification code on a [`SledOpportunityRecord`], tagged with its scheme.",
        "fields": {"scheme": "str", "code": "str"},
        "docs": {"scheme": "`nigp`, `unspsc`, `naics`, `text`, or `unknown`."},
    },
    # The exclusions producer builds these from fixed SAM.gov column groups, dropping a key whose value is empty.
    "ExclusionAddress": {
        "file": "exclusion.rs",
        "doc": "An exclusion's `primary_address` or `secondary_address`, keyed as SAM.gov sends it; a part SAM.gov leaves empty is absent.",
        "fields": {"addressLine1": "str", "addressLine2": "str", "city": "str", "stateOrProvinceCode": "str", "zipCode": "str", "zipCodePlus4": "str", "countryCode": "str"},
        "docs": {
            "addressLine1": "First street line.",
            "addressLine2": "Second street line.",
            "city": "City.",
            "stateOrProvinceCode": "State or province code.",
            "zipCode": "ZIP or postal code.",
            "zipCodePlus4": "ZIP+4 extension.",
            "countryCode": "Country code, e.g. `USA`.",
        },
    },
    "ExclusionReference": {
        "file": "exclusion.rs",
        "doc": "An exclusion's `references` block, keyed as SAM.gov sends it.",
        "fields": {"exclusionName": "str", "type": "str"},
        "docs": {"exclusionName": "The name of the related exclusion.", "type": "How it relates to this one."},
    },
    "FederalRegisterAgency": {
        "file": "federal_register.rs",
        "doc": "One of a Federal Register document's `agencies`, as the Federal Register lists it.",
        "fields": {"id": "int", "name": "str", "raw_name": "str", "slug": "str", "url": "str", "json_url": "str", "parent_id": "int"},
        "docs": {
            "id": "The Federal Register's own agency ID.",
            "name": "The agency's name.",
            "raw_name": "The agency name as printed on the document.",
            "slug": "The Federal Register's agency slug, e.g. `environmental-protection-agency`.",
            "url": "The agency's page on federalregister.gov.",
            "json_url": "The agency's record in the Federal Register API.",
            "parent_id": "The parent agency's ID; `None` for a top-level agency.",
        },
    },
    # A SLED revision's `changes`: the producer diffs a fixed set of curated fields, so each key is a field and its value that field's before and after.
    "SledRevisionChanges": {
        "file": "sled.rs",
        "doc": "A [`SledRevision`]'s `changes`: each field that moved, with its value before and after.\nA field that didn't move in the revision is absent, so `None`.",
        "fields": {"title": "rust:SledTextChange", "due_date": "rust:SledTimestampChange", "posted_date": "rust:SledTimestampChange",
                   "description": "rust:SledDescriptionChange", "source_status": "rust:SledTextChange", "files": "rust:SledFilesChange",
                   "category_codes": "rust:SledCodesChange", "agency": "rust:SledTextChange", "contact_name": "rust:SledTextChange",
                   "contact_email": "rust:SledTextChange", "contact_phone": "rust:SledTextChange", "solicitation_number": "rust:SledTextChange"},
        "docs": {
            "title": "The title.",
            "due_date": "The response deadline.",
            "posted_date": "The posting date.",
            "description": "The description.",
            "source_status": "The portal's own status.",
            "files": "The documents added, removed, or replaced.",
            "category_codes": "The classification codes.",
            "agency": "The buying body.",
            "contact_name": "The contact's name.",
            "contact_email": "The contact's email.",
            "contact_phone": "The contact's phone number.",
            "solicitation_number": "The solicitation number.",
        },
    },
    "SledTextChange": {
        "file": "sled.rs",
        "doc": "A text field's value before and after a [`SledRevision`].",
        "fields": {"from": "str", "to": "str"},
        "docs": {"from": "The value before; `None` when the field was empty.", "to": "The value after."},
    },
    "SledTimestampChange": {
        "file": "sled.rs",
        "doc": "A date field's value before and after a [`SledRevision`].",
        "fields": {"from": "datetime", "to": "datetime"},
        "docs": {"from": "The value before; `None` when the field was empty.", "to": "The value after."},
    },
    "SledDescriptionChange": {
        "file": "sled.rs",
        "doc": "The description before and after a [`SledRevision`].",
        "fields": {"from": "rust:SledChangedText", "to": "rust:SledChangedText"},
        "docs": {"from": "The description before; `None` when there was none.", "to": "The description after."},
    },
    "SledChangedText": {
        "file": "sled.rs",
        "doc": "A changed text value in a [`SledRevision`], which the API cuts to its first 500 characters past that length.\nThe API sends a value it didn't cut as a bare string, which decodes into [`truncated`](Self::truncated) with no [`length`](Self::length).",
        "fields": {"truncated": "str", "length": "int"},
        "docs": {"truncated": "The text: its first 500 characters when [`length`](Self::length) is set, else all of it.", "length": "The full text's length in characters, set only when the API cut it."},
    },
    "SledCodesChange": {
        "file": "sled.rs",
        "doc": "The classification codes before and after a [`SledRevision`].",
        "fields": {"from": "list_str", "to": "list_str"},
        "docs": {"from": "The codes before; empty when there were none.", "to": "The codes after."},
    },
    "SledFilesChange": {
        "file": "sled.rs",
        "doc": "The documents a [`SledRevision`] added, removed, or replaced, by path.",
        "fields": {"added": "list_str", "removed": "list_str", "replaced": "list_str"},
        "docs": {"added": "Paths of the documents added.", "removed": "Paths of the documents removed.", "replaced": "Paths of the documents whose content changed."},
    },
    "AssistanceRecipientOwner": {
        "file": "assistance_award.rs",
        "doc": "The `highest_owner` of an [`AssistanceRecipient`].",
        "fields": {"uei": "str", "duns": "str", "legal_business_name": "str", "legal_business_name_raw": "str"},
        "docs": {"uei": "The owner's UEI.", "duns": "The owner's legacy DUNS number.", "legal_business_name": "Normalized owner name.", "legal_business_name_raw": "Owner name as filed."},
    },
    "BudgetSourceAnomaly": {
        "file": "budget_account.rs",
        "doc": "One problem found in the source data behind a budget-account row.\n\nOne element of a [`BudgetAccountRecord`]'s [`source_anomalies`](BudgetAccountRecord::source_anomalies), which is empty when the row is clean.\n\n`code` is an open set, so match on the strings you know and treat anything else as a new kind of anomaly.\nKnown codes: `contract_exceeds_obligations` (contract obligations reported above the account's obligations, so `contract_obligated` is capped), `assistance_exceeds_obligations` and `contract_without_obligations` (both flagged, the served values unchanged).",
        "fields": {"code": "str", "field": "str", "bound_field": "str", "action": "str", "reported_value": _MONEY, "served_value": _MONEY, "likely_cause": "str",
                   "affected_fields": "list_str", "message": "str", "source": "rust:BudgetSourceAnomalySource"},
        "docs": {
            "code": "What kind of anomaly this is, e.g. `\"contract_exceeds_obligations\"`.",
            "field": "The row field the anomaly is about, e.g. `\"contract_obligated\"`.",
            "bound_field": "The field whose value [`field`](Self::field) was checked against, e.g. `\"obligated_total\"`.",
            "action": "What was done about it: `\"capped\"` (the served value was reduced to the bound) or `\"flagged\"` (served unchanged).",
            "reported_value": "The value the source data reported.",
            "served_value": "The value the API serves for [`field`](Self::field).",
            "likely_cause": "Short description of the most likely cause.",
            "affected_fields": "Every served field the anomaly affects, including values derived from [`field`](Self::field).",
            "message": "Human-readable explanation.",
            "source": "The source rows behind the anomaly.",
        },
    },
    "BudgetSourceAnomalySource": {
        "file": "budget_account.rs",
        "doc": "Where a [`BudgetSourceAnomaly`] came from.",
        "fields": {"dataset": "str", "fiscal_year": "int", "rows": "rust:Vec<BudgetSourceAnomalyRow>"},
        "docs": {"dataset": "The source dataset the rows were read from.", "fiscal_year": "Fiscal year of the source rows.", "rows": "The source rows that account for the anomaly."},
    },
    "BudgetSourceAnomalyRow": {
        "file": "budget_account.rs",
        "doc": "One source row behind a [`BudgetSourceAnomaly`].",
        "fields": {"fiscal_period": "int", "piid": "str", "parent_piid": "str", "tas": "str", "reporting_agency_id": "str", "transaction_obligated_amount": _MONEY, "file_c_source": "str"},
        "docs": {
            "fiscal_period": "Fiscal period (month of the fiscal year) the row was reported in.",
            "piid": "Award PIID.",
            "parent_piid": "Parent award PIID, for an order under an IDV.",
            "tas": "Treasury Account Symbol the row was reported against.",
            "reporting_agency_id": "Reporting agency identifier.",
            "transaction_obligated_amount": "Obligated amount the row reports.",
            "file_c_source": "Which source file the row came from.",
        },
    },
}

LEAF_SCALAR = {("ProtestRecord", "organization"), ("ProtestDocket", "organization"), ("OpportunityRecord", "set_aside"), ("NoticeRecord", "set_aside")}
# Bare leaves that send the description rather than the code: an opportunity's or a notice's `set_aside` sends its label.
DESCRIPTION_LEAVES = {("OpportunityRecord", "set_aside"), ("NoticeRecord", "set_aside")}
SCALAR_FIELD = {OFFICE: "organization_id", "CodeDescription": "code", "SledChangedText": "truncated"}
HINT_MODELS["LegislativeMandates"] = ["Contract"]
HINT_MODELS["AssistanceRecipient"] = ["Recipient"]
HINT_MODELS["AssistancePlaceOfPerformance"] = ["AssistancePlaceOfPerformance"]
TYPES[("AssistanceRecipient", "business_types")] = "rust:Vec<CodeDescription>"
TYPES[("AssistanceRecipient", "highest_owner")] = "rust:AssistanceRecipientOwner"
# No Django field or model name says these two are dollar amounts.
for _m in ("AssistanceTransaction", "AssistanceAwardListing"):
    for _f in ("face_value_of_loan", "loan_subsidy_cost"):
        TYPES[(_m, _f)] = "float"
DD_SOURCES = {
    "AgencyRecord": ("agencies.md", ""), "DepartmentRecord": ("departments.md", ""), "OfficeRecord": ("offices.md", ""),
    "OrganizationRecord": ("organizations.md", ""), "ContractRecord": ("contracts.md", ""), "IDVRecord": ("idvs.md", ""),
    "OTARecord": ("otas.md", ""), "OTIDVRecord": ("otidvs.md", ""), "SubawardRecord": ("subawards.md", ""),
    "SubgrantRecord": ("subgrants.md", ""), "AssistanceAwardRecord": ("assistance-grants.md", ""),
    "VehicleRecord": ("vehicles.md", ""), "GsaElibraryContractRecord": ("gsa-elibrary-contracts.md", ""),
    "LcatRecord": ("lcats.md", ""), "EntityRecord": ("entities.md", ""), "OpportunityRecord": ("opportunities.md", ""),
    "NoticeRecord": ("notices.md", ""), "ForecastRecord": ("forecasts.md", ""), "GrantRecord": ("grants.md", ""),
    "ExclusionRecord": ("exclusions.md", ""), "FederalRegisterDocumentRecord": ("federal-register.md", ""),
    "ITDashboardInvestmentRecord": ("itdashboard.md", ""), "AwardAnnouncementRecord": ("award-announcements.md", ""),
    "DibbsRfqRecord": ("dibbs.md", "RFQ"), "DibbsRfpRecord": ("dibbs.md", "RFP"), "DibbsAwardRecord": ("dibbs.md", "Award"),
    "EbuyRequestRecord": ("ebuy.md", ""), "SbirTopicRecord": ("sbir.md", "Topic"),
    "SbirSolicitationRecord": ("sbir.md", "Solicitation"), "SledOpportunityRecord": ("sled.md", "Solicitation"),
    "SledForecastRecord": ("sled.md", "Forecast"), "BudgetAccountRecord": ("budget.md", ""),
    "ContractAppealRecord": ("contract-appeals.md", ""), "ProtestRecord": ("protests.md", ""), "NaicsRecord": ("naics.md", ""),
    "PscRecord": ("psc.md", ""), "MasSinRecord": ("mas-sins.md", ""), "BusinessTypeRecord": ("business-types.md", ""),
    "AssistanceListingRecord": ("assistance-listings.md", ""),
    "SledAttachment": ("sled.md", "attachments"), "SledRevision": ("sled.md", "revisions"), "SledMeta": ("sled.md", "meta"),
    "SledContact": ("sled.md", "contact"), "SledOpportunityOrganization": ("sled.md", "organization"),
    "SledEstimatedValue": ("sled.md", "estimated_value"), "AssistanceTransaction": ("assistance-grants.md", "transaction"),
}

def _c(m):
    return f"[`Client::{m}`](crate::Client::{m})"

SHAPE_NOTE = "Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.\nKeys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing."
TOP_DOCS = {
    "AgencyRecord": ("A federal agency, keyed by its code (e.g. `\"9700\"` for the Department of Defense).", ["list_agencies", "get_agency"]),
    "DepartmentRecord": ("A federal department.", ["list_departments", "get_department"]),
    "OfficeRecord": ("A federal contracting or funding office.", ["list_offices", "get_office"]),
    "OrganizationRecord": ("A node of the federal organization hierarchy: a department, agency, sub-tier, or office.", ["list_organizations", "get_organization"]),
    "ContractRecord": ("A definitive contract award from FPDS.", ["list_contracts", "get_contract"]),
    "IDVRecord": ("An indefinite delivery vehicle (IDV) award from FPDS.", ["list_idvs", "get_idv"]),
    "OTARecord": ("An other transaction agreement (OTA) award.", ["list_otas", "get_ota"]),
    "OTIDVRecord": ("An other transaction IDV (OT IDV) award.", ["list_otidvs", "get_otidv"]),
    "SubawardRecord": ("A subcontract reported against a prime contract or IDV.", ["list_subawards", "get_subaward"]),
    "SubgrantRecord": ("A subgrant reported against a prime financial-assistance award.", []),
    "VehicleRecord": ("A contract vehicle: the solicitation that a group of IDVs was awarded under.", ["list_vehicles", "get_vehicle"]),
    "VehicleAwardeeRecord": ("One awardee (an IDV) on a contract vehicle.", ["list_vehicle_awardees"]),
    "GsaElibraryContractRecord": ("A GSA Multiple Award Schedule contract from GSA eLibrary.", ["list_gsa_elibrary_contracts", "get_gsa_elibrary_contract"]),
    "LcatRecord": ("A labor-category rate (LCAT) from GSA CALC.", ["list_lcats"]),
    "EntityRecord": ("A vendor or recipient entity, keyed by its UEI.", ["list_entities", "get_entity"]),
    "OpportunityRecord": ("A SAM.gov contract opportunity: every notice for one solicitation, rolled up.", ["list_opportunities", "get_opportunity"]),
    "NoticeRecord": ("One SAM.gov contract opportunity notice.", ["list_notices", "get_notice"]),
    "ForecastRecord": ("A procurement forecast from an agency feed.", ["list_forecasts", "get_forecast"]),
    "GrantRecord": ("A grant opportunity from Grants.gov.", ["list_grants", "get_grant"]),
    "ExclusionRecord": ("A SAM.gov exclusion (debarment or suspension) record.", ["list_exclusions", "get_exclusion"]),
    "FederalRegisterDocumentRecord": ("A Federal Register document: a rule, proposed rule, notice, or presidential document.", ["list_federal_register_documents", "get_federal_register_document"]),
    "ITDashboardInvestmentRecord": ("A federal IT investment from ITDashboard.gov.", ["list_itdashboard", "get_itdashboard"]),
    "AwardAnnouncementRecord": ("An award announcement: a DoD daily contracts release entry or a generated announcement.", ["list_award_announcements", "get_award_announcement"]),
    "DibbsRfqRecord": ("A DLA DIBBS request for quotation.", ["list_dibbs_rfqs", "get_dibbs_rfq"]),
    "DibbsRfpRecord": ("A DLA DIBBS solicitation (request for proposal).", ["list_dibbs_rfps", "get_dibbs_rfp"]),
    "DibbsAwardRecord": ("One DLA DIBBS award line item.", ["list_dibbs_awards", "get_dibbs_award"]),
    "EbuyRequestRecord": ("A GSA eBuy request (RFQ, RFP, or RFI).", ["list_ebuy_requests", "get_ebuy_request"]),
    "SbirTopicRecord": ("An SBIR/STTR topic.", ["list_sbir_topics", "get_sbir_topic"]),
    "SbirSolicitationRecord": ("A DoD DSIP SBIR/STTR solicitation (BAA cycle).", ["list_sbir_solicitations", "get_sbir_solicitation"]),
    "SledOpportunityRecord": ("A state or local (SLED) solicitation.", ["list_sled_opportunities", "get_sled_opportunity"]),
    "SledForecastRecord": ("A state or local (SLED) procurement forecast.", ["list_sled_forecasts", "get_sled_forecast"]),
    "BudgetAccountRecord": ("One federal budget account for one fiscal year.", ["list_budget_accounts", "get_budget_account"]),
    "ContractAppealRecord": ("A Contract Disputes Act appeal decision from a board of contract appeals.\nThese are disputes under a contract already awarded, not bid protests; those are [`ProtestRecord`](crate::models::ProtestRecord).", ["list_contract_appeals", "get_contract_appeal"]),
    "ProtestRecord": ("A bid-protest case from GAO, the Court of Federal Claims, or SBA OHA.", ["list_protests", "get_protest"]),
    "NaicsRecord": ("A NAICS code.", ["list_naics", "get_naics"]),
    "PscRecord": ("A product and service code (PSC).", ["list_psc", "get_psc"]),
    "MasSinRecord": ("A GSA Multiple Award Schedule special item number (SIN).", ["list_mas_sins", "get_mas_sin"]),
    "BusinessTypeRecord": ("A SAM.gov business type.", ["list_business_types", "get_business_type"]),
    "AssistanceListingRecord": ("An assistance listing (CFDA program) from the catalog.", ["list_assistance_listings", "get_assistance_listing"]),
    "AssistanceAwardRecord": ("A financial-assistance award: a grant, loan, direct payment, or other assistance award from USAspending.", ["list_assistance_grants", "get_assistance_grant"]),
}
EXTRA_RETURNS = {
    "ContractRecord": "Also the row type of every contract list under another resource: an agency's, an entity's, an IDV's awards, and a vehicle's orders.",
    "IDVRecord": "Also the row type of an entity's IDVs and an IDV's child IDVs.",
    "OTARecord": "Also the row type of an entity's OTAs and an OT IDV's awards.",
    "OTIDVRecord": "Also the row type of an entity's OT IDVs.",
    "SubawardRecord": "Also the row type of a contract's and an entity's subawards.",
    "LcatRecord": "Also the row type of [`Client::list_entity_lcats`](crate::Client::list_entity_lcats) and [`Client::list_idv_lcats`](crate::Client::list_idv_lcats).",
    "AssistanceAwardRecord": "The loan, direct-payment, and other-assistance methods return it too.",
    "VehicleAwardeeRecord": "Also the element type of a vehicle's `awardees(...)` expand.",
    "SubgrantRecord": "Returned by [`Client::list_subgrants`](crate::Client::list_subgrants), [`Client::get_subgrant`](crate::Client::get_subgrant), and the per-award and per-entity subgrant lists.",
}
MODEL_DOCS = {}
for name, (summary, methods) in TOP_DOCS.items():
    parts = [summary, ""]
    if methods:
        parts.append("Returned by " + " and ".join(_c(m) for m in methods) + ".")
    if EXTRA_RETURNS.get(name):
        parts.append(EXTRA_RETURNS[name])
    parts.append(SHAPE_NOTE)
    MODEL_DOCS[name] = "\n".join(p for p in parts if p is not None).replace("\n\n\n", "\n\n")
MODEL_DOCS.update({name: record["doc"] for name, record in LEAF_RECORDS.items()})
MODEL_DOCS.update({
    "CodeDescription": "A code and its description, the payload of every choice-style expand (`set_aside(code,description)`, `naics(code,description)`, …).\nWhere the bare leaf sends only the code, it decodes here with [`description`](Self::description) unset.",
    "OrganizationOfficePayload": "The office payload of the `awarding_office(*)`, `funding_office(*)`, `office(*)`, and `organization(*)` expands: the office, its agency, and its department.\nWhere the bare leaf sends only the organization UUID, it decodes into [`organization_id`](Self::organization_id).",
    "AwardRecipient": "The `recipient(*)` expand on a contract, IDV, OTA, or OT IDV.",
    "AwardPlaceOfPerformance": "The `place_of_performance(*)` expand on a contract, IDV, OTA, or OT IDV.",
    "AwardCompetition": "The `competition(*)` expand on a contract or IDV.",
    "AwardOfficers": "The `officers(*)` expand: the recipient's five most highly compensated officers.",
    "AwardTransaction": "One action on an award, latest first: an element of a contract's, IDV's, OTA's, or OT IDV's `transactions`, and the row of the contract and IDV `/transactions/` routes.\nThe expand and the routes send the action's five summary fields; the bare `transactions` leaf sends the award's stored snapshot, which on an older award also carries the FPDS action's own columns (`approval_date`, `transaction_number`, and the rest).",
    "LegislativeMandates": "The `legislative_mandates(*)` expand on a contract or IDV.",
    "ParentAward": "The `parent_award(key,piid)` expand: the IDV a contract or OTA was ordered under.",
    "PeriodOfPerformance": "The `period_of_performance(*)` expand on a contract, OTA, OT IDV, or assistance award.",
    "IDVPeriodOfPerformance": "The `period_of_performance(*)` expand on an IDV: when it starts and the last date to order under it.",
    "SubawardsSummary": "The `subawards_summary(count,total_amount)` expand on a contract or IDV.",
    "RecipientSummary": "A recipient's identity: the `recipient`, `prime_recipient`, `subaward_recipient`, and `subgrant_recipient` expands.",
    "HighlyCompensatedOfficer": "One of a subaward or subgrant recipient's highly compensated officers.",
    "SubawardPlaceOfPerformance": "The `place_of_performance(*)` expand on a subaward or subgrant.",
    "FsrsDetails": "The `fsrs_details(*)` expand on a subaward or subgrant: the source report it came from.",
    "FederalObligations": "The `federal_obligations(*)` expand: obligations in total and on active awards.",
    "FiscalYearObligation": "One federal fiscal year of an award's obligations, from the `obligations_by_fiscal_year(fiscal_year,obligated)` expand.\n\nThe expand sums the award's transactions per federal fiscal year (October 1 starts the next fiscal year), oldest year first, each rounded to cents.\nA de-obligation nets against its own year, so a year can be zero or negative.\nIt is returned only when named in `shape`: no default shape includes it.\nIt is always null on IDVs and OT IDVs, whose transactions report a running lifetime total rather than each action's obligation.",
    "AssistanceTransaction": "One action on an assistance award, latest first: an element of the `transactions(*)` expand on an [`AssistanceAwardRecord`], and the row of its `/transactions/` sub-route.\n\nReturned in pages by [`Client::list_assistance_grant_transactions`](crate::Client::list_assistance_grant_transactions) and its loan, direct-payment, and other-assistance siblings.",
    "AssistanceAwardListing": "An assistance award's money under one assistance listing (CFDA), primary listing first: an element of the `listings(*)` expand on an [`AssistanceAwardRecord`], and the row of its `/listings/` sub-route.\n\nReturned in pages by [`Client::list_assistance_grant_listings`](crate::Client::list_assistance_grant_listings) and its loan, direct-payment, and other-assistance siblings.",
})
FILE_DOCS = {
    "agency.rs": "Agency, department, and office records: `/api/agencies/`, `/api/departments/`, and `/api/offices/`.",
    "assistance_award.rs": "`AssistanceAwardRecord`: financial-assistance awards at `/api/assistance/grants/`, `/api/assistance/loans/`, `/api/assistance/direct_payments/`, and `/api/assistance/other/`.",
    "award_announcement.rs": "`AwardAnnouncementRecord`: award announcements at `/api/news/award_announcements/`.",
    "budget_account.rs": "`BudgetAccountRecord`: budget accounts at `/api/budget/accounts/`.",
    "common.rs": "Payloads several records share: code/description pairs, the office payload, and the expands contracts, IDVs, OTAs, OT IDVs, and subawards have in common.",
    "contract.rs": "`ContractRecord`: contract awards at `/api/contracts/` and every contract list under another resource.",
    "contract_appeal.rs": "`ContractAppealRecord`: board of contract appeals decisions at `/api/contract_appeals/`.",
    "dibbs.rs": "DLA DIBBS records: RFQs, solicitations, and awards under `/api/dibbs/`.",
    "ebuy_request.rs": "`EbuyRequestRecord`: GSA eBuy requests at `/api/ebuy/requests/`.",
    "entity.rs": "`EntityRecord`: vendors and recipients at `/api/entities/`.",
    "exclusion.rs": "`ExclusionRecord`: SAM.gov exclusions at `/api/exclusions/`.",
    "federal_register.rs": "`FederalRegisterDocumentRecord`: Federal Register documents at `/api/federal_register/`.",
    "forecast.rs": "`ForecastRecord`: procurement forecasts at `/api/forecasts/`.",
    "grant.rs": "`GrantRecord`: Grants.gov opportunities at `/api/grants/`.",
    "gsa.rs": "`GsaElibraryContractRecord`: GSA schedule contracts at `/api/gsa_elibrary_contracts/`.",
    "idv.rs": "`IDVRecord`: indefinite delivery vehicles at `/api/idvs/`.",
    "itdashboard.rs": "`ITDashboardInvestmentRecord`: federal IT investments at `/api/itdashboard/`.",
    "lcat.rs": "`LcatRecord`: labor-category rates under `/api/entities/{uei}/lcats/` and `/api/idvs/{key}/lcats/`.",
    "opportunity.rs": "`OpportunityRecord` and `NoticeRecord`: SAM.gov contract opportunities at `/api/opportunities/` and `/api/notices/`.",
    "organization.rs": "`OrganizationRecord`: the federal organization hierarchy at `/api/organizations/`.",
    "ota.rs": "`OTARecord` and `OTIDVRecord`: other transaction agreements at `/api/otas/` and `/api/otidvs/`.",
    "protest.rs": "`ProtestRecord`: bid-protest cases at `/api/protests/`.",
    "reference.rs": "Reference-data records: NAICS codes, PSCs, MAS SINs, business types, and assistance listings.",
    "sbir.rs": "SBIR/STTR records: topics and DSIP solicitations under `/api/sbir/`.",
    "sled.rs": "State and local (SLED) records: solicitations and forecasts under `/api/sled/`.",
    "subaward.rs": "`SubawardRecord`: subcontracts at `/api/subawards/`.",
    "subgrant.rs": "`SubgrantRecord`: subgrants at `/api/assistance/subgrants/`.",
    "vehicle.rs": "`VehicleRecord` and `VehicleAwardeeRecord`: contract vehicles at `/api/vehicles/`.",
}
FIELD_DOCS.update({
    ("FiscalYearObligation", "fiscal_year"): "The federal fiscal year, e.g. `2025` for October 2024 through September 2025.",
    ("FiscalYearObligation", "obligated"): "Net obligations in that fiscal year, in dollars, rounded to cents.",
    **{("AssistanceTransaction", f): d for f, d in {
        "key": "The transaction's own key.",
        "modification_number": "Modification number; null on the base action.",
        "transaction_date": "Date of the action.",
        "action_type": "Action type code, e.g. `A1`.",
        "assistance_type_code": "GSDM assistance type code of the action.",
        "correction_delete_indicator": "Correction or delete indicator.",
        "cfda_number": "Assistance listing (CFDA) number of the action.",
        "obligated": "Federal obligation of the action, in dollars.",
        "pragmatic_obligations": "The action's obligation for grants and payments and its subsidy cost for loans, in dollars.",
        "non_federal_funding_amount": "The recipient's cost share, in dollars.",
        "indirect_cost_federal_share_amount": "Federal share of indirect costs, in dollars.",
        "face_value_of_loan": "Face value of a loan, in dollars.",
        "loan_subsidy_cost": "Loan subsidy cost, in dollars.",
        "award_amount_basis": "Award amount basis code, e.g. `A01`.",
        "award_recipient_basis": "Award recipient basis code, e.g. `R01`.",
        "action_date_fiscal_year": "Federal fiscal year of the action date.",
        "last_modified_date": "Timestamp the action was last modified at the source.",
        "initial_report_date": "Timestamp the action was first reported.",
    }.items()},
    **{("AssistanceAwardListing", f): d for f, d in {
        "cfda_number": "Assistance listing (CFDA) number.",
        "is_primary": "Whether this is the award's primary listing, the one the `cfda_number` filter matches.",
        "obligated": "Federal obligation under this listing, in dollars.",
        "pragmatic_obligations": "Obligation for grants and payments and subsidy cost for loans under this listing, in dollars.",
        "non_federal_funding_amount": "The recipient's cost share under this listing, in dollars.",
        "indirect_cost_federal_share_amount": "Federal share of indirect costs under this listing, in dollars.",
        "face_value_of_loan": "Face value of loans under this listing, in dollars.",
        "loan_subsidy_cost": "Loan subsidy cost under this listing, in dollars.",
        "transactions_count": "Number of the award's transactions under this listing.",
        "first_action_date": "Date of the first action under this listing.",
        "last_action_date": "Date of the last action under this listing.",
    }.items()},
    ("CodeDescription", "code"): "The code, as the source system sends it.",
    ("CodeDescription", "description"): "What the code means; null when the source carries no description.",
    ("OrganizationOfficePayload", "organization_id"): "Tango organization UUID of the office.",
    ("OrganizationOfficePayload", "office_code"): "Office code.",
    ("OrganizationOfficePayload", "office_name"): "Office name.",
    ("OrganizationOfficePayload", "agency_code"): "Agency code.",
    ("OrganizationOfficePayload", "agency_name"): "Agency name.",
    ("OrganizationOfficePayload", "department_code"): "Department code.",
    ("OrganizationOfficePayload", "department_name"): "Department name.",
})
TYPES[("BudgetAccountRecord", "source_anomalies")] = "rust:Vec<BudgetSourceAnomaly>"
# The award serializers render these choice fields as `{code, description}`, as the prod samples show.
for f in ("contract_type", "extent_competed", "other_than_full_and_open_competition", "solicitation_procedures"):
    TYPES[("AwardCompetition", f)] = CODE
for f in ("clinger_cohen_act_planning", "construction_wage_rate_requirements", "interagency_contracting_authority",
          "labor_standards", "materials_supplies_articles_equipment", "other_statutory_authority"):
    TYPES[("LegislativeMandates", f)] = CODE
# The `transactions` expand sends each action's bare code; the `/transactions/` routes send `{code, description}`.
TYPES[("AwardTransaction", "action_type")] = CODE
# A PSC's `current` description is one object; only `historical` is a list.
KINDS[("PscRecord", "current")] = "object"

# Leaves the API sends that the contract's shape tree doesn't list, with their kind: `dockets(*)` renders every column of the docket model.
UNLISTED_FIELDS = {("ProtestDocket", "base_case_number"): "str"}
# An older award's stored transaction snapshot, which the bare `transactions` leaf renders whole (an IDV's `awards(key,transactions)` among them), carries the FPDS action's own columns beside the expand's five fields.
UNLISTED_FIELDS.update({("AwardTransaction", f): kind for f, kind in {
    "approval_date": "date", "approved_by": "str", "base_and_all_options_value": _MONEY, "base_and_exercised_options_value": _MONEY,
    "closed_by": "str", "closed_date": "date", "closed_status": "bool", "contingency_humanitarian_or_peacekeeping_operation": CODE,
    "created_by": "str", "created_date": "date", "current_completion_date": "date", "domestic_or_foreign_entity": CODE,
    "last_date_to_order": "date", "last_modified_by": "str", "last_modified_date": "datetime", "non_governmental_dollars": _MONEY,
    "purchase_card_as_payment_method": "bool", "status": "str", "total_estimated_order_value": _MONEY, "transaction_number": "str",
    "ultimate_completion_date": "date", "undefinitized_action": CODE,
}.items()})
# The snapshot sends its FPDS choice codes bare, as the `transactions` leaf does `action_type`.
WIRE_KINDS.update({("AwardTransaction", f): "str" for f in (
    "contingency_humanitarian_or_peacekeeping_operation", "domestic_or_foreign_entity", "undefinitized_action")})
# The award and vehicle records an FPDS choice code appears on. Where one of them types a field `CodeDescription` (the award serializers render it `{code, description}`), every one of them does, and a bare code decodes into `code`.
CHOICE_CODE_RECORDS = (
    "ContractRecord", "IDVRecord", "VehicleAwardeeRecord", "AwardTransaction", "OTARecord", "OTIDVRecord",
    "VehicleRecord", "VehicleSummary", "VehicleCompetitionDetails", "AwardCompetition", "LegislativeMandates",
)
FIELD_DOCS.update({("AwardTransaction", f): d for f, d in {
    "approval_date": "When the FPDS action was approved.",
    "approved_by": "The FPDS user who approved the action.",
    "closed_by": "The FPDS user who closed the award out, on the closing action.",
    "closed_date": "When the award was closed out, on the closing action.",
    "closed_status": "Whether the award is closed out as of this action.",
    "created_by": "The FPDS user who created the action.",
    "created_date": "When the FPDS action was created.",
    "last_modified_by": "The FPDS user who last modified the action.",
    "last_modified_date": "When the FPDS action was last modified; the API sends it with no UTC offset, so it is read as UTC.",
    "status": "The FPDS record status code, e.g. `F` for final.",
    "transaction_number": "The FPDS transaction number, which tells apart actions that share a modification number.",
}.items()})
FIELD_DOCS[("ProtestDocket", "base_case_number")] = "The case number every docket of the protest shares (e.g. `b-421000`)."
FIELD_DOCS[("ProtestRecord", "decision_text")] = "The decision text, on an Enterprise plan.\nBelow Enterprise the key is ABSENT rather than null, so `None` here means \"not served\" and never \"the decision has no text\"."
FIELD_DOCS[("ProtestDocket", "decision_text")] = "The docket's decision text, on an Enterprise plan, as for the case's [`ProtestRecord::decision_text`](crate::models::ProtestRecord::decision_text).\nBelow Enterprise the key is ABSENT rather than null, under a bare `dockets` or `dockets(*)` too, so `None` here means \"not served\" and never \"the decision has no text\"."
FIELD_DOCS[("SledRevision", "changes")] = "The per-field before and after, on a Small plan or above.\nBelow Small the key is ABSENT rather than null, and a `revisions(*)` response names `revisions.changes` in `meta.upgrade_hints`; [`changed_fields`](Self::changed_fields) names what moved at every plan."
FIELD_DOCS[("DibbsRfqProcurementHistory", "quantity")] = "Quantity awarded, as decimal text (`\"40.0\"`); a JSON number decodes into the same text."
FIELD_DOCS[("DibbsRfqProcurementHistory", "unit_cost")] = "Unit cost, as decimal text (`\"1250.75\"`); a JSON number decodes into the same text."
FIELD_DOCS[("ExclusionRecord", "primary_address")] = "The excluded party's primary address."
FIELD_DOCS[("ExclusionRecord", "secondary_address")] = "The excluded party's secondary address, where SAM.gov lists one."
FIELD_DOCS[("ExclusionRecord", "references")] = "The related exclusion SAM.gov cross-references, where it lists one."
FIELD_DOCS[("FederalRegisterDocumentRecord", "agencies")] = "The issuing agencies, as the Federal Register lists them."

# The RFQ expands read from the solicitation document, on a Small plan or above (Tango API 5.25.0; `text` 5.26.0).
_DIBBS_PARSED_TIER = "On a Small plan or above; below it the API leaves the key out and names it in `meta.upgrade_hints.fields`."
FIELD_DOCS.update({
    ("DibbsRfqRecord", "details"): "What the RFQ line's solicitation document says about it: buyer, delivery, inspection, and packaging terms.\n" + _DIBBS_PARSED_TIER + "\nNull until the document is parsed.",
    ("DibbsRfqRecord", "approved_sources"): "The approved sources the solicitation names for the line, in the document's order.\n" + _DIBBS_PARSED_TIER + "\nEmpty until the document is parsed.",
    ("DibbsRfqRecord", "reference_drawings"): "The basic and reference drawings the solicitation cites for the line, in the document's order.\n" + _DIBBS_PARSED_TIER + "\nEmpty until the document is parsed.",
    ("DibbsRfqRecord", "procurement_history"): "The NSN's prior awards as DLA solicitations print them, newest first; every RFQ for the same NSN carries the same list.\n" + _DIBBS_PARSED_TIER,
    ("DibbsRfqRecord", "text"): "The text extracted from the solicitation's PDF, one document per solicitation, so every line of a solicitation carries the same one.\n" + _DIBBS_PARSED_TIER + "\nNull until the PDF is extracted. [`extracted_text`](DibbsRfqText::extracted_text) comes only from [`Client::get_dibbs_rfq`](crate::Client::get_dibbs_rfq); a list page carries the counts.",
    **{("DibbsRfqDetails", f): d for f, d in {
        "acceptance_point": "Where the government accepts the item: `ORIGIN` or `DESTINATION`.",
        "buyer_code": "DLA buyer code.",
        "buyer_email": "The buyer's email address.",
        "buyer_name": "The buyer's name.",
        "buyer_phone": "The buyer's phone number.",
        "clause_codes": "The DLA technical, quality, and packaging requirement codes the solicitation cites (`RA001`, `IP056`, …), sorted.",
        "clin": "Contract line item number.",
        "delivery_days": "Days after the order date the delivery is due.",
        "dpas_rating": "Defense Priorities and Allocations System rating, e.g. `DO-C9`.",
        "excerpt": "The solicitation's own lines with DLA boilerplate removed, at most 4,000 characters; the same on every line of a solicitation.",
        "first_article_required": "Whether first article testing is required.",
        "fob": "FOB point: `ORIGIN` or `DESTINATION`.",
        "form_type": "Solicitation form type: the 9th character of the solicitation number.",
        "has_drawings": "Whether the line cites technical data: a basic or reference drawing, specification, or standard, or a technical data package.",
        "inspection_point": "Where the government inspects the item: `ORIGIN` or `DESTINATION`.",
        "pack_code": "Pack code, from the packaging block.",
        "packaging": "Every label and value of the packaging block, keyed by the label as printed (`PRES MTHD`, `UNIT CONT`, …).",
        "packaging_standard": "The packaging standard the packaging block names.",
        "qup": "Quantity per unit pack, from the packaging block.",
        "special_marking_code": "Special marking code.",
    }.items()},
    ("DibbsRfqApprovedSources", "cage_code"): "The approved source's CAGE code.",
    ("DibbsRfqApprovedSources", "company_name"): "The approved source's company name.",
    ("DibbsRfqApprovedSources", "part_number"): "The part number approved for that source.",
    ("DibbsRfqReferenceDrawings", "cage_code"): "CAGE code of the drawing's owner, the item's manufacturer of record.",
    ("DibbsRfqReferenceDrawings", "drawing_kind"): "`BASIC` or `REFERENCE`.",
    ("DibbsRfqReferenceDrawings", "drawing_number"): "Drawing reference number.",
    ("DibbsRfqProcurementHistory", "award_date"): "Date of the award.",
    ("DibbsRfqProcurementHistory", "cage_code"): "The awardee's CAGE code.",
    ("DibbsRfqProcurementHistory", "contract_number"): "The award's contract number.",
    ("DibbsRfqProcurementHistory", "surplus"): "Whether the history row flags the award as surplus; null when the row carries no flag.",
    ("DibbsRfqText", "char_count"): "Characters in the extracted text.",
    ("DibbsRfqText", "extracted_at"): "When the text was extracted.",
    ("DibbsRfqText", "extracted_text"): "The full text of the solicitation's PDF, about 68,000 characters on average.\nServed only by [`Client::get_dibbs_rfq`](crate::Client::get_dibbs_rfq): a list page leaves it out of `text(*)`, and naming `text(extracted_text)` on [`Client::list_dibbs_rfqs`](crate::Client::list_dibbs_rfqs) is a 400.",
    ("DibbsRfqText", "extraction_status"): "`completed`, `empty` (the PDF has no text layer), or `failed`.",
    ("DibbsRfqText", "page_count"): "Pages in the PDF.",
})
MODEL_DOCS.update({
    "DibbsRfqDetails": "The `details` expand on a [`DibbsRfqRecord`]: the terms the RFQ line's solicitation document states, on a Small plan or above.",
    "DibbsRfqApprovedSources": "One element of the `approved_sources` expand on a [`DibbsRfqRecord`]: a source the solicitation approves for the line.",
    "DibbsRfqReferenceDrawings": "One element of the `reference_drawings` expand on a [`DibbsRfqRecord`]: a drawing the solicitation cites for the line.",
    "DibbsRfqProcurementHistory": "One element of the `procurement_history` expand on a [`DibbsRfqRecord`]: a prior award of the RFQ's NSN.",
    "DibbsRfqText": "The `text` expand on a [`DibbsRfqRecord`]: the text extracted from the solicitation's PDF and its counts, on a Small plan or above.\n\n[`extracted_text`](Self::extracted_text) is set only on a record from [`Client::get_dibbs_rfq`](crate::Client::get_dibbs_rfq).\nOn [`Client::list_dibbs_rfqs`](crate::Client::list_dibbs_rfqs), `text(*)` returns the four counts and naming `extracted_text` is a 400.",
})


TYPES[("OpportunityRecord", "awarded")] = "bool"
# The notice serializer renders `last_updated` from `modified` as a timestamp; prod sends it null today.
TYPES[("NoticeRecord", "last_updated")] = "datetime"
TYPES[("BudgetAccountAppendix", "request")] = "rust:BudgetAccountRequest"

# The record each sampled route's rows decode into, keyed by its name in `inputs/observed-types.json`; `observed.py` walks every path prod sent from there.
OBSERVED_ROUTES = {
    "agencies": "AgencyRecord", "departments": "DepartmentRecord", "offices": "OfficeRecord", "organizations": "OrganizationRecord",
    **{f"assistance/{g}": "AssistanceAwardRecord" for g in ("grants", "loans", "direct_payments", "other")},
    "assistance/subgrants": "SubgrantRecord", "entities_subgrants": "SubgrantRecord",
    "assistance_listings": "AssistanceListingRecord", "budget/accounts": "BudgetAccountRecord", "business_types": "BusinessTypeRecord",
    "contract_appeals": "ContractAppealRecord",
    **{r: "ContractRecord" for r in ("contracts", "entities_contracts", "idvs_awards", "vehicles_orders")},
    **{r: "SubawardRecord" for r in ("subawards", "contracts_subawards", "entities_subawards")},
    "dibbs/awards": "DibbsAwardRecord", "dibbs/rfps": "DibbsRfpRecord", "dibbs/rfqs": "DibbsRfqRecord",
    "entities": "EntityRecord", **{r: "IDVRecord" for r in ("idvs", "entities_idvs", "idvs_idvs")},
    **{r: "OTARecord" for r in ("otas", "entities_otas", "otidvs_awards")}, **{r: "OTIDVRecord" for r in ("otidvs", "entities_otidvs")},
    "entities_lcats": "LcatRecord", "idvs_lcats": "LcatRecord", "exclusions": "ExclusionRecord",
    "federal_register": "FederalRegisterDocumentRecord", "forecasts": "ForecastRecord", "grants": "GrantRecord",
    "gsa_elibrary_contracts": "GsaElibraryContractRecord", "itdashboard": "ITDashboardInvestmentRecord", "mas_sins": "MasSinRecord",
    "naics": "NaicsRecord", "news/award_announcements": "AwardAnnouncementRecord", "notices": "NoticeRecord",
    "opportunities": "OpportunityRecord", "protests": "ProtestRecord", "psc": "PscRecord",
    "sbir/solicitations": "SbirSolicitationRecord", "sbir/topics": "SbirTopicRecord",
    "sled/forecasts": "SledForecastRecord", "sled/opportunities": "SledOpportunityRecord", "vehicles": "VehicleRecord",
    **{f"assistance-{g}_transactions": "AssistanceTransaction" for g in ("grants", "loans", "direct_payments", "other")},
    **{f"assistance-{g}_listings": "AssistanceAwardListing" for g in ("grants", "loans", "direct_payments", "other")},
}
# Codes whose names don't say so: IT Dashboard enumerations prod sends as integers.
CODES = {("ITDashboardInvestmentDetails", f) for f in ("it_infrastructure_and_management_type", "mission_delivery_and_management_support_area")}
# Flags prod sends as `Y`/`N` text and nothing else, each a single-byte indicator in tango; `observed-types.json` carries no values, so the text-flag fields are named here.
FLAG_TEXT = {
    *((m, f) for m in ("ContractRecord", "IDVRecord", "VehicleAwardeeRecord")
      for f in ("government_furnished_property", "local_area_set_aside", "simplified_procedures_for_certain_commercial_items")),
    ("ContractRecord", "purchase_card_as_payment_method"),
    ("VehicleCompetitionDetails", "simplified_procedures_for_certain_commercial_items"),
    ("OTARecord", "consortia"),
    ("OTIDVRecord", "consortia"),
    ("DibbsRfqRecord", "set_aside"),
}
TYPES.update({key: "bool" for key in FLAG_TEXT})

# Records for the routes that take no `shape`, each typed from the tango view or serializer that builds its rows; `ROUTE_RECORDS` get decode tests of their own, since no shaped row holds them.
_OFFICE_PAYLOAD = "rust:OrganizationOfficePayload"
_BUDGET_FLOW = {
    "contract_obligated": _MONEY, "contract_outlayed": _MONEY, "n_contracts": "int", "funding_organization_id": "str", "funding_office": _OFFICE_PAYLOAD,
    "contracts": "rust:Vec<BudgetFlowContract>", "contracts_truncated": "bool", "piids": "list_str",
}
_BUDGET_FLOW_DOCS = {
    "contract_obligated": "Contract obligations in the bucket, in dollars.",
    "contract_outlayed": "Contract outlays in the bucket, in dollars.",
    "n_contracts": "Number of contracts in the bucket.",
    "funding_organization_id": "Tango organization UUID of the funding office, resolvable through `get_organization`.",
    "funding_office": "The funding office, resolved from `funding_organization_id`; null when it doesn't resolve.",
    "contracts": "The bucket's contracts, largest obligation first, capped at ten.",
    "contracts_truncated": "Whether `contracts` was cut at the cap; `piids` then lists every PIID.",
    "piids": "Every PIID in the bucket, sent only when `contracts_truncated` is true.",
}
LEAF_RECORDS.update({
    "BudgetAccountQuarter": {
        "file": "budget_account.rs",
        "doc": "One Treasury Account Symbol's obligations and outlays for one quarter of a budget account's fiscal year (FY2021 on).\n\nReturned in pages by [`Client::get_budget_account_quarters`](crate::Client::get_budget_account_quarters), ordered by TAS, then quarter.",
        "fields": {"tas": "str", "quarter": "int", "period": "str", "obligated_quarterly": _MONEY, "outlayed_quarterly": _MONEY,
                   "obligated_cumulative": _MONEY, "outlayed_cumulative": _MONEY, "quarterly_source": "str"},
        "docs": {
            "tas": "The Treasury Account Symbol.",
            "quarter": "Fiscal quarter, 1 to 4.",
            "period": "The reporting period the quarter's figures come from.",
            "obligated_quarterly": "Obligations in the quarter, in dollars.",
            "outlayed_quarterly": "Outlays in the quarter, in dollars.",
            "obligated_cumulative": "Obligations through the quarter, in dollars.",
            "outlayed_cumulative": "Outlays through the quarter, in dollars.",
            "quarterly_source": "Where the quarterly figures come from.",
        },
    },
    "BudgetAccountRecipient": {
        "file": "budget_account.rs",
        "doc": "One funding office and recipient pair under a budget account-year: the contract flows from that office to that recipient.\n\nReturned in pages by [`Client::get_budget_account_recipients`](crate::Client::get_budget_account_recipients), largest `contract_obligated` first.",
        "fields": {"recipient_id": "str", "recipient": "rust:BudgetFlowRecipient", **_BUDGET_FLOW},
        "docs": {"recipient_id": "The recipient's UEI, resolvable through `get_entity`.", "recipient": "The recipient entity, resolved from `recipient_id`; null when it doesn't resolve.", **_BUDGET_FLOW_DOCS},
    },
    "EntityBudgetFlow": {
        "file": "budget_account.rs",
        "doc": "One budget account-year and funding office that paid an entity through contracts, with the account's budget context.\n\nReturned in pages by [`Client::get_entity_budget_flows`](crate::Client::get_entity_budget_flows), largest `contract_obligated` first.",
        "fields": {"federal_account_symbol": "str", "fiscal_year": "int", "account": "rust:BudgetFlowAccount", **_BUDGET_FLOW},
        "docs": {"federal_account_symbol": "The federal account symbol.", "fiscal_year": "The account's fiscal year.", "account": "The budget account's context; null when the account-year has no budget account row.", **_BUDGET_FLOW_DOCS},
    },
    "BudgetFlowAccount": {
        "file": "budget_account.rs",
        "doc": "The budget account behind an [`EntityBudgetFlow`].",
        "fields": {"account_title": "str", "agency_code": "str", "agency_name": "str", "bureau_name": "str", "bea_category": "str",
                   "enacted_ba": _MONEY, "obligated_total": _MONEY, "contract_share_of_obligated_capped": _MONEY},
        "docs": {
            "account_title": "The account's title.",
            "agency_code": "The agency's code.",
            "agency_name": "The agency's name.",
            "bureau_name": "The bureau's name.",
            "bea_category": "The account's BEA category.",
            "enacted_ba": "Enacted budget authority, in dollars.",
            "obligated_total": "Total obligations, in dollars.",
            "contract_share_of_obligated_capped": "Contract obligations as a share of total obligations, capped at 1.",
        },
    },
    "BudgetFlowRecipient": {
        "file": "budget_account.rs",
        "doc": "The recipient entity of a [`BudgetAccountRecipient`].",
        "fields": {"uei": "str", "legal_business_name": "str", "dba_name": "str"},
        "docs": {"uei": "The entity's UEI.", "legal_business_name": "The entity's legal business name.", "dba_name": "The entity's doing-business-as name."},
    },
    "BudgetFlowContract": {
        "file": "budget_account.rs",
        "doc": "One contract behind a [`BudgetAccountRecipient`] or [`EntityBudgetFlow`], in the minimal contract shape.",
        "fields": {"key": "str", "piid": "str", "award_date": "date", "naics_code": "str", "psc_code": "str", "obligated": _MONEY,
                   "period_of_performance": "rust:PeriodOfPerformance"},
        "docs": {
            "key": "The contract's key.",
            "piid": "The contract's PIID.",
            "award_date": "Award date.",
            "naics_code": "NAICS code.",
            "psc_code": "PSC code.",
            "obligated": "The contract's obligations, in dollars.",
            "period_of_performance": "The contract's start, current end, and ultimate completion dates.",
        },
    },
    "MetricsResponse": {
        "file": "metrics.rs",
        "doc": "Rolling-window award totals for one NAICS code, PSC code, or entity.\n\nReturned by [`Client::get_naics_metrics`](crate::Client::get_naics_metrics), [`Client::get_psc_metrics`](crate::Client::get_psc_metrics), [`Client::get_entity_metrics`](crate::Client::get_entity_metrics), and [`Client::list_metrics`](crate::Client::list_metrics).\nOne of `naics_code`, `psc_code`, and `recipient` names the owner.",
        "fields": {"count": "int", "description": "str", "warning": "str", "naics_code": "rust:CodeDescription", "psc_code": "rust:CodeDescription",
                   "recipient": "rust:AwardRecipient", "results": "rust:Vec<MetricsRow>"},
        "docs": {
            "count": "Number of rows in `results`.",
            "description": "What was aggregated: the owner, window, grouping, and granularity.",
            "warning": "Set when the API skipped part of the request, as it does rolling averages with `group_by`.",
            "naics_code": "The NAICS code, for NAICS metrics.",
            "psc_code": "The PSC code, for PSC metrics.",
            "recipient": "The entity, for entity metrics.",
            "results": "One row per period, and per `group_by` value when set, latest first.",
        },
    },
    "MetricsRow": {
        "file": "metrics.rs",
        "doc": "One period of a [`MetricsResponse`]: `year`, plus `quarter` or `month` at those granularities, and `agency` or `department` when grouped by them.",
        "fields": {"year": "int", "quarter": "int", "month": "int", "agency": "str", "department": "str", "awards_obligated": _MONEY, "awards_count": "int",
                   "subawards_obligated": _MONEY, "subawards_count": "int", "rolling_avg": _MONEY},
        "docs": {
            "year": "Calendar year, or fiscal year with `fiscal_year`.",
            "quarter": "Quarter, 1 to 4, at quarterly granularity.",
            "month": "Month, 1 to 12, at monthly granularity.",
            "agency": "Agency code, when grouped by `agency`.",
            "department": "Department code, when grouped by `department`.",
            "awards_obligated": "Award obligations in the period, in dollars.",
            "awards_count": "Number of awards in the period.",
            "subawards_obligated": "Subaward obligations in the period, in dollars; entity metrics only.",
            "subawards_count": "Number of subawards in the period; entity metrics only.",
            "rolling_avg": "Mean of this period's and the previous period's `awards_obligated`, with `rolling`.",
        },
    },
    "VersionInfo": {
        "file": "meta.rs",
        "doc": "The API's version, returned by [`Client::get_version`](crate::Client::get_version).",
        "fields": {"version": "str", "date": "datetime"},
        "docs": {"version": "The API contract version, e.g. `5.20.0`.", "date": "When the deployed build was cut; the API sends it in RFC 2822 form (`Fri, 27 Nov 2026 16:02:34 GMT`)."},
    },
    "ApiKey": {
        "file": "meta.rs",
        "doc": "One of the caller's API keys, returned by [`Client::list_api_keys`](crate::Client::list_api_keys).",
        "fields": {"name": "str", "key": "str", "created": "datetime", "is_active": "bool"},
        "docs": {"name": "The key's name.", "key": "The key itself.", "created": "When the key was created; the API sends it with no UTC offset, so it is read as UTC.", "is_active": "Whether the key is active."},
    },
    "SledCoverage": {
        "file": "sled.rs",
        "doc": "How many SLED solicitations Tango holds, overall and per state, returned by [`Client::get_sled_coverage`](crate::Client::get_sled_coverage).",
        "fields": {"generated_at": "datetime", "totals": "rust:SledCoverageTotals", "states": "rust:Vec<SledStateCoverage>"},
        "docs": {"generated_at": "When the counts were computed.", "totals": "Counts across every state.", "states": "One entry per state, alphabetical."},
    },
    "SledCoverageTotals": {
        "file": "sled.rs",
        "doc": "The corpus-wide counts in a [`SledCoverage`].",
        "fields": {"opportunities": "int", "forecasts": "int", "jurisdictions_covered": "int", "by_status": "rust:SledStatusCounts"},
        "docs": {
            "opportunities": "Number of SLED solicitations.",
            "forecasts": "Number of SLED forecasts.",
            "jurisdictions_covered": "Number of states with at least one solicitation.",
            "by_status": "Solicitations per status, every status included.",
        },
    },
    "SledStateCoverage": {
        "file": "sled.rs",
        "doc": "One state's entry in a [`SledCoverage`].",
        "fields": {"state": "str", "total_count": "int", "by_status": "rust:SledStatusCounts", "jurisdictions": "list_str", "last_change_observed_at": "datetime"},
        "docs": {
            "state": "Two-letter state or territory code.",
            "total_count": "Number of the state's solicitations.",
            "by_status": "The state's solicitations per status, every status included.",
            "jurisdictions": "The jurisdiction levels the state's solicitations come from.",
            "last_change_observed_at": "The latest scrape that saw a change in the state: a scrape date, not an amendment date.",
        },
    },
    # The API's coverage response carries every SLED status, zero or not, so the keys are fixed.
    "SledStatusCounts": {
        "file": "sled.rs",
        "doc": "Solicitations per status in a [`SledCoverageTotals`] or [`SledStateCoverage`]; the API sends every status, zero included.",
        "fields": {"open": "int", "closed": "int", "awarded": "int", "cancelled": "int", "unknown": "int"},
        "docs": {
            "open": "Solicitations whose status is `open`.",
            "closed": "Solicitations whose status is `closed`.",
            "awarded": "Solicitations whose status is `awarded`.",
            "cancelled": "Solicitations whose status is `cancelled`.",
            "unknown": "Solicitations whose status is `unknown` or missing.",
        },
    },
})
ROUTE_RECORDS = ["BudgetAccountQuarter", "BudgetAccountRecipient", "EntityBudgetFlow", "MetricsResponse", "VersionInfo", "ApiKey", "SledCoverage"]
MODEL_DOCS.update({name: LEAF_RECORDS[name]["doc"] for name in ROUTE_RECORDS})
MODEL_DOCS.update({name: LEAF_RECORDS[name]["doc"] for name in ("BudgetFlowAccount", "BudgetFlowRecipient", "BudgetFlowContract", "MetricsRow", "SledCoverageTotals", "SledStateCoverage", "SledStatusCounts")})
FILE_DOCS.update({
    "budget_account.rs": "`BudgetAccountRecord`: budget accounts at `/api/budget/accounts/`, their quarters and recipients, and an entity's budget flows.",
    "meta.rs": "`VersionInfo` and `ApiKey`: `/api/version/` and `/api/api-keys/`.",
    "metrics.rs": "`MetricsResponse`: the NAICS, PSC, and entity metrics routes.",
    "sled.rs": "State and local (SLED) records: solicitations, forecasts, and coverage under `/api/sled/`.",
})
OBSERVED_ROUTES.update({
    "contracts_transactions": "AwardTransaction", "idvs_transactions": "AwardTransaction",
    "budget-accounts_quarters": "BudgetAccountQuarter", "budget-accounts_recipients": "BudgetAccountRecipient", "entities_budget_flows": "EntityBudgetFlow",
    "naics_metrics": "MetricsRow", "psc_metrics": "MetricsRow", "entities_metrics": "MetricsRow",
    "sled-opportunities_revisions": "SledRevision",
})
