//! The keyset award lists' shared options: the contract filters behind [`ListContractsOptions`](crate::ListContractsOptions) and [`ListIdvAwardsOptions`](crate::ListIdvAwardsOptions), and the IDV filters behind [`ListIDVsOptions`](crate::ListIDVsOptions) and [`ListIdvChildIdvsOptions`](crate::ListIdvChildIdvsOptions).

/// Declares a keyset award list's options struct: paging, shaping, the shared `contract` or `idv` filters, the fields given, and `extra`, plus a `push_award_params` that sends all but the fields given and `extra`.
macro_rules! award_list_options {
    (contract, $(#[$meta:meta])* $name:ident, $preset:ident { $($(#[$fmeta:meta])* $field:ident: $fty:ty,)* }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Default, bon::Builder, PartialEq, Eq)]
        #[allow(missing_debug_implementations)] // bon's generated typestate types lack Debug, and the lint reaches them only inside this macro's expansion
        #[non_exhaustive]
        pub struct $name {
            /// Page size (server caps at 100).
            /// Unset sends 25; `0` sends no `limit`, so the API applies its own default.
            #[builder(into)]
            pub limit: Option<u32>,
            /// Keyset cursor: the [`Page::cursor`](crate::Page::cursor) of the previous page.
            #[builder(into)]
            pub cursor: Option<String>,
            /// Comma-separated field selector.
            #[doc = concat!("Unset sends [`", stringify!($preset), "`](crate::", stringify!($preset), "); an empty string sends no `shape`, so the API applies its own default.")]
            #[builder(into)]
            pub shape: Option<String>,
            /// Collapse nested objects into dot-separated keys.
            #[builder(default)]
            pub flat: bool,
            /// When [`flat`](Self::flat) is also true, flatten list-valued fields.
            #[builder(default)]
            pub flat_lists: bool,
            /// Separator between flattened keys, sent only with [`flat`](Self::flat); the API defaults to `.`.
            #[builder(into)]
            pub joiner: Option<String>,
            $($(#[$fmeta])* pub $field: $fty,)*
            /// Single-day `award_date` filter (ISO `YYYY-MM-DD`).
            #[builder(into)]
            pub award_date: Option<String>,
            /// Lower bound for `award_date` (inclusive).
            #[builder(into)]
            pub award_date_gte: Option<String>,
            /// Upper bound for `award_date` (inclusive).
            #[builder(into)]
            pub award_date_lte: Option<String>,
            /// `award_type` filter (e.g. `"BPA Call"`).
            #[builder(into)]
            pub award_type: Option<String>,
            /// Awarding agency CGAC code (e.g. `"9700"`).
            #[builder(into)]
            pub awarding_agency: Option<String>,
            /// Funding agency CGAC code.
            #[builder(into)]
            pub funding_agency: Option<String>,
            /// FPDS commercial item acquisition procedures code (Tango API 5.10.0), case-insensitive: `A` (commercial products/services), `B` (products or services pursuant to FAR 12.102(f)), `C` (services pursuant to FAR 12.102(g)), `D` (commercial procedures not used) or `E` (DoD Section 803 Commercial Solutions Opening). OR several with `|`, e.g. `A|E`; an unknown or multi-character code matches nothing. The API does not offer it on OTAs or OT IDVs.
            #[builder(into)]
            pub commercial_item_acquisition_procedures: Option<Pipe>,
            /// Lower bound for contract expiration date.
            #[builder(into)]
            pub expiring_gte: Option<String>,
            /// Upper bound for contract expiration date.
            #[builder(into)]
            pub expiring_lte: Option<String>,
            /// `fiscal_year` filter (accepts `"2024"`, `"FY24"`, or range expressions).
            #[builder(into)]
            pub fiscal_year: Option<String>,
            /// Lower bound for `fiscal_year`.
            #[builder(into)]
            pub fiscal_year_gte: Option<String>,
            /// Upper bound for `fiscal_year`.
            #[builder(into)]
            pub fiscal_year_lte: Option<String>,
            /// Filter by Tango award key (the detail-endpoint identifier). Supports multi-value OR via `|`.
            #[builder(into)]
            pub key: Option<Pipe>,
            /// NAICS code (canonical name).
            #[builder(into)]
            pub naics: Option<String>,
            /// Lower bound for `obligated` (dollars).
            #[builder(into)]
            pub obligated_gte: Option<String>,
            /// Upper bound for `obligated` (dollars).
            #[builder(into)]
            pub obligated_lte: Option<String>,
            /// Procurement Instrument Identifier filter.
            #[builder(into)]
            pub piid: Option<String>,
            /// Lower bound for period-of-performance end date.
            #[builder(into)]
            pub pop_end_date_gte: Option<String>,
            /// Upper bound for period-of-performance end date.
            #[builder(into)]
            pub pop_end_date_lte: Option<String>,
            /// Lower bound for period-of-performance start date.
            #[builder(into)]
            pub pop_start_date_gte: Option<String>,
            /// Upper bound for period-of-performance start date.
            #[builder(into)]
            pub pop_start_date_lte: Option<String>,
            /// PSC code (canonical name).
            #[builder(into)]
            pub psc: Option<String>,
            /// Recipient name filter (canonical name).
            #[builder(into)]
            pub recipient: Option<String>,
            /// Set-aside filter (canonical name).
            #[builder(into)]
            pub set_aside: Option<String>,
            /// Recipient UEI filter (canonical name). Several UEIs joined by `|` match awards to any of them, up to 500 (Tango API 5.11.0).
            #[builder(into)]
            pub uei: Option<Pipe>,
            /// Free-text search filter.
            #[builder(into)]
            pub search: Option<String>,
            /// Server-side sort spec (e.g. `"obligated"`, prefix `-` for descending).
            #[builder(into)]
            pub ordering: Option<String>,
            /// Escape hatch for filter keys not yet first-classed on this struct.
            #[builder(default)]
            pub extra: std::collections::BTreeMap<String, String>,
        }

        impl $name {
            /// Paging, shaping, and the filters every contract-filtered list shares; the caller adds its own fields and `extra`.
            fn push_award_params(&self, q: &mut $crate::internal::Query) {
                $crate::internal::push_cursor(q, self.cursor.as_deref(), self.limit, Some($crate::internal::DEFAULT_LIMIT));
                $crate::internal::push_shaping(q, self.shape.as_deref(), Some(crate::$preset), self.flat, self.flat_lists, self.joiner.as_deref());
                $crate::internal::push_opt(q, "award_date", self.award_date.as_deref());
                $crate::internal::push_opt(q, "award_date_gte", self.award_date_gte.as_deref());
                $crate::internal::push_opt(q, "award_date_lte", self.award_date_lte.as_deref());
                $crate::internal::push_opt(q, "award_type", self.award_type.as_deref());
                $crate::internal::push_opt(q, "awarding_agency", self.awarding_agency.as_deref());
                $crate::internal::push_opt(q, "funding_agency", self.funding_agency.as_deref());
                $crate::internal::push_opt(q, "commercial_item_acquisition_procedures", self.commercial_item_acquisition_procedures.as_deref());
                $crate::internal::push_opt(q, "expiring_gte", self.expiring_gte.as_deref());
                $crate::internal::push_opt(q, "expiring_lte", self.expiring_lte.as_deref());
                $crate::internal::push_opt(q, "fiscal_year", self.fiscal_year.as_deref());
                $crate::internal::push_opt(q, "fiscal_year_gte", self.fiscal_year_gte.as_deref());
                $crate::internal::push_opt(q, "fiscal_year_lte", self.fiscal_year_lte.as_deref());
                $crate::internal::push_opt(q, "key", self.key.as_deref());
                $crate::internal::push_opt(q, "naics", self.naics.as_deref());
                $crate::internal::push_opt(q, "obligated_gte", self.obligated_gte.as_deref());
                $crate::internal::push_opt(q, "obligated_lte", self.obligated_lte.as_deref());
                $crate::internal::push_opt(q, "piid", self.piid.as_deref());
                $crate::internal::push_opt(q, "pop_end_date_gte", self.pop_end_date_gte.as_deref());
                $crate::internal::push_opt(q, "pop_end_date_lte", self.pop_end_date_lte.as_deref());
                $crate::internal::push_opt(q, "pop_start_date_gte", self.pop_start_date_gte.as_deref());
                $crate::internal::push_opt(q, "pop_start_date_lte", self.pop_start_date_lte.as_deref());
                $crate::internal::push_opt(q, "psc", self.psc.as_deref());
                $crate::internal::push_opt(q, "recipient", self.recipient.as_deref());
                $crate::internal::push_opt(q, "set_aside", self.set_aside.as_deref());
                $crate::internal::push_opt(q, "uei", self.uei.as_deref());
                $crate::internal::push_opt(q, "search", self.search.as_deref());
                $crate::internal::push_opt(q, "ordering", self.ordering.as_deref());
            }
        }
    };
    (idv, $(#[$meta:meta])* $name:ident, $preset:ident { $($(#[$fmeta:meta])* $field:ident: $fty:ty,)* }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Default, bon::Builder, PartialEq, Eq)]
        #[allow(missing_debug_implementations)] // bon's generated typestate types lack Debug, and the lint reaches them only inside this macro's expansion
        #[non_exhaustive]
        pub struct $name {
            /// Page size (server caps at 100).
            /// Unset sends 25; `0` sends no `limit`, so the API applies its own default.
            #[builder(into)]
            pub limit: Option<u32>,
            /// Keyset cursor: the [`Page::cursor`](crate::Page::cursor) of the previous page.
            #[builder(into)]
            pub cursor: Option<String>,
            /// Comma-separated field selector.
            #[doc = concat!("Unset sends [`", stringify!($preset), "`](crate::", stringify!($preset), "); an empty string sends no `shape`, so the API applies its own default.")]
            #[builder(into)]
            pub shape: Option<String>,
            /// Collapse nested objects into dot-separated keys.
            #[builder(default)]
            pub flat: bool,
            /// When [`flat`](Self::flat) is also true, flatten list-valued fields.
            #[builder(default)]
            pub flat_lists: bool,
            /// Separator between flattened keys, sent only with [`flat`](Self::flat); the API defaults to `.`.
            #[builder(into)]
            pub joiner: Option<String>,
            $($(#[$fmeta])* pub $field: $fty,)*
            /// Single-day `award_date` filter (ISO `YYYY-MM-DD`).
            #[builder(into)]
            pub award_date: Option<String>,
            /// Lower bound for `award_date` (inclusive).
            #[builder(into)]
            pub award_date_gte: Option<String>,
            /// Upper bound for `award_date` (inclusive).
            #[builder(into)]
            pub award_date_lte: Option<String>,
            /// Awarding agency CGAC code (e.g. `"9700"`).
            #[builder(into)]
            pub awarding_agency: Option<String>,
            /// Funding agency CGAC code.
            #[builder(into)]
            pub funding_agency: Option<String>,
            /// FPDS commercial item acquisition procedures code (Tango API 5.10.0), case-insensitive: `A` (commercial products/services), `B` (products or services pursuant to FAR 12.102(f)), `C` (services pursuant to FAR 12.102(g)), `D` (commercial procedures not used) or `E` (DoD Section 803 Commercial Solutions Opening). OR several with `|`, e.g. `A|E`; an unknown or multi-character code matches nothing. The API does not offer it on OTAs or OT IDVs.
            #[builder(into)]
            pub commercial_item_acquisition_procedures: Option<Pipe>,
            /// Lower bound for the IDV's expiration date.
            #[builder(into)]
            pub expiring_gte: Option<String>,
            /// Upper bound for the IDV's expiration date.
            #[builder(into)]
            pub expiring_lte: Option<String>,
            /// `fiscal_year` filter.
            #[builder(into)]
            pub fiscal_year: Option<String>,
            /// Lower bound for `fiscal_year`.
            #[builder(into)]
            pub fiscal_year_gte: Option<String>,
            /// Upper bound for `fiscal_year`.
            #[builder(into)]
            pub fiscal_year_lte: Option<String>,
            /// IDV type code (e.g. `"A"`).
            #[builder(into)]
            pub idv_type: Option<String>,
            /// Filter by Tango award key (the detail-endpoint identifier). Supports multi-value OR via `|`.
            #[builder(into)]
            pub key: Option<Pipe>,
            /// Lower bound for the IDV's last date to order.
            #[builder(into)]
            pub last_date_to_order_gte: Option<String>,
            /// Upper bound for the IDV's last date to order.
            #[builder(into)]
            pub last_date_to_order_lte: Option<String>,
            /// NAICS code.
            #[builder(into)]
            pub naics: Option<String>,
            /// Procurement Instrument Identifier filter.
            #[builder(into)]
            pub piid: Option<String>,
            /// Lower bound for period-of-performance start date.
            #[builder(into)]
            pub pop_start_date_gte: Option<String>,
            /// Upper bound for period-of-performance start date.
            #[builder(into)]
            pub pop_start_date_lte: Option<String>,
            /// PSC code.
            #[builder(into)]
            pub psc: Option<String>,
            /// Recipient name filter.
            #[builder(into)]
            pub recipient: Option<String>,
            /// Set-aside filter.
            #[builder(into)]
            pub set_aside: Option<String>,
            /// Recipient UEI filter. Several UEIs joined by `|` match awards to any of them, up to 500 (Tango API 5.11.0).
            #[builder(into)]
            pub uei: Option<Pipe>,
            /// Free-text search filter.
            #[builder(into)]
            pub search: Option<String>,
            /// Server-side sort spec (prefix `-` for descending).
            #[builder(into)]
            pub ordering: Option<String>,
            /// Escape hatch for filter keys not yet first-classed on this struct.
            #[builder(default)]
            pub extra: std::collections::BTreeMap<String, String>,
        }

        impl $name {
            /// Paging, shaping, and the filters every IDV-filtered list shares; the caller adds its own fields and `extra`.
            fn push_award_params(&self, q: &mut $crate::internal::Query) {
                $crate::internal::push_cursor(q, self.cursor.as_deref(), self.limit, Some($crate::internal::DEFAULT_LIMIT));
                $crate::internal::push_shaping(q, self.shape.as_deref(), Some(crate::$preset), self.flat, self.flat_lists, self.joiner.as_deref());
                $crate::internal::push_opt(q, "award_date", self.award_date.as_deref());
                $crate::internal::push_opt(q, "award_date_gte", self.award_date_gte.as_deref());
                $crate::internal::push_opt(q, "award_date_lte", self.award_date_lte.as_deref());
                $crate::internal::push_opt(q, "awarding_agency", self.awarding_agency.as_deref());
                $crate::internal::push_opt(q, "funding_agency", self.funding_agency.as_deref());
                $crate::internal::push_opt(q, "commercial_item_acquisition_procedures", self.commercial_item_acquisition_procedures.as_deref());
                $crate::internal::push_opt(q, "expiring_gte", self.expiring_gte.as_deref());
                $crate::internal::push_opt(q, "expiring_lte", self.expiring_lte.as_deref());
                $crate::internal::push_opt(q, "fiscal_year", self.fiscal_year.as_deref());
                $crate::internal::push_opt(q, "fiscal_year_gte", self.fiscal_year_gte.as_deref());
                $crate::internal::push_opt(q, "fiscal_year_lte", self.fiscal_year_lte.as_deref());
                $crate::internal::push_opt(q, "idv_type", self.idv_type.as_deref());
                $crate::internal::push_opt(q, "key", self.key.as_deref());
                $crate::internal::push_opt(q, "last_date_to_order_gte", self.last_date_to_order_gte.as_deref());
                $crate::internal::push_opt(q, "last_date_to_order_lte", self.last_date_to_order_lte.as_deref());
                $crate::internal::push_opt(q, "naics", self.naics.as_deref());
                $crate::internal::push_opt(q, "piid", self.piid.as_deref());
                $crate::internal::push_opt(q, "pop_start_date_gte", self.pop_start_date_gte.as_deref());
                $crate::internal::push_opt(q, "pop_start_date_lte", self.pop_start_date_lte.as_deref());
                $crate::internal::push_opt(q, "psc", self.psc.as_deref());
                $crate::internal::push_opt(q, "recipient", self.recipient.as_deref());
                $crate::internal::push_opt(q, "set_aside", self.set_aside.as_deref());
                $crate::internal::push_opt(q, "uei", self.uei.as_deref());
                $crate::internal::push_opt(q, "search", self.search.as_deref());
                $crate::internal::push_opt(q, "ordering", self.ordering.as_deref());
            }
        }
    };
}
pub(crate) use award_list_options;
