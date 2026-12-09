//! `GET /api/vehicles/{uuid}/awardees/` and
//! `GET /api/vehicles/{uuid}/orders/` — list and stream the awardees
//! (child-IDV-holding entities) and task orders for a contracting vehicle.

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{
    deprecated_ignored_setters, push_opt, push_page, push_shaping, Paging, DEFAULT_LIMIT,
};
use crate::models::{ContractRecord, VehicleAwardeeRecord};
use crate::pagination::{FetchFn, Page, PageStream};
use crate::resources::agencies::urlencoding;
use bon::Builder;
use std::sync::Arc;

/// Options for [`Client::list_vehicle_awardees`] and
/// [`Client::iterate_vehicle_awardees`].
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListVehicleAwardeesOptions {
    /// 1-based page number.
    #[builder(into)]
    pub page: Option<u32>,
    /// Page size (server caps at 100).
    /// Unset sends 25; `0` sends no `limit`, so the API applies its own default.
    #[builder(into)]
    pub limit: Option<u32>,
    /// Not sent: the route is page-numbered, so a cursor is ignored. Use [`page`](Self::page).
    #[deprecated(
        note = "ignored and never sent; the route is page-numbered. Removed in the next major version."
    )]
    #[builder(into, setters(vis = "", name = cursor_internal))]
    pub cursor: Option<String>,
    /// Comma-separated field selector. Use a [`SHAPE_*`](crate::shapes)
    /// constant or roll your own.
    /// Unset sends [`SHAPE_VEHICLE_AWARDEES_MINIMAL`](crate::SHAPE_VEHICLE_AWARDEES_MINIMAL); an empty string sends no `shape`, so the API applies its own default.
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
    /// Entity-aware full-text search across the awardees' IDV fields.
    #[builder(into)]
    pub search: Option<String>,
}

deprecated_ignored_setters!(ListVehicleAwardeesOptionsBuilder, list_vehicle_awardees_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

impl ListVehicleAwardeesOptions {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        push_shaping(
            &mut q,
            self.shape.as_deref(),
            Some(crate::SHAPE_VEHICLE_AWARDEES_MINIMAL),
            self.flat,
            self.flat_lists,
            self.joiner.as_deref(),
        );
        push_opt(&mut q, "search", self.search.as_deref());
        q
    }
}

/// Options for [`Client::list_vehicle_orders`] and
/// [`Client::iterate_vehicle_orders`].
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListVehicleOrdersOptions {
    /// 1-based page number.
    #[builder(into)]
    pub page: Option<u32>,
    /// Page size (server caps at 100).
    /// Unset sends 25; `0` sends no `limit`, so the API applies its own default.
    #[builder(into)]
    pub limit: Option<u32>,
    /// Not sent: the route is page-numbered, so a cursor is ignored. Use [`page`](Self::page).
    #[deprecated(
        note = "ignored and never sent; the route is page-numbered. Removed in the next major version."
    )]
    #[builder(into, setters(vis = "", name = cursor_internal))]
    pub cursor: Option<String>,
    /// Comma-separated field selector.
    /// Unset sends [`SHAPE_VEHICLE_ORDERS_MINIMAL`](crate::SHAPE_VEHICLE_ORDERS_MINIMAL); an empty string sends no `shape`, so the API applies its own default.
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
    /// Server-side sort: `award_date` (the default, as `-award_date`), `obligated` or `total_contract_value`, prefixed with `-` for descending.
    #[builder(into)]
    pub ordering: Option<String>,
}

deprecated_ignored_setters!(ListVehicleOrdersOptionsBuilder, list_vehicle_orders_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

impl ListVehicleOrdersOptions {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        push_shaping(
            &mut q,
            self.shape.as_deref(),
            Some(crate::SHAPE_VEHICLE_ORDERS_MINIMAL),
            self.flat,
            self.flat_lists,
            self.joiner.as_deref(),
        );
        push_opt(&mut q, "ordering", self.ordering.as_deref());
        q
    }
}

impl Client {
    /// `GET /api/vehicles/{uuid}/awardees/` — entities holding child IDVs
    /// under this contracting vehicle.
    pub async fn list_vehicle_awardees(
        &self,
        uuid: &str,
        opts: ListVehicleAwardeesOptions,
    ) -> Result<Page<VehicleAwardeeRecord>> {
        list_vehicle_awardees_inner(self, uuid, opts).await
    }

    /// `GET /api/vehicles/{uuid}/orders/` — task orders placed under this
    /// vehicle's child IDVs.
    pub async fn list_vehicle_orders(
        &self,
        uuid: &str,
        opts: ListVehicleOrdersOptions,
    ) -> Result<Page<ContractRecord>> {
        list_vehicle_orders_inner(self, uuid, opts).await
    }

    /// Stream every awardee under this contracting vehicle.
    pub fn iterate_vehicle_awardees(
        &self,
        uuid: &str,
        opts: ListVehicleAwardeesOptions,
    ) -> PageStream<VehicleAwardeeRecord> {
        let opts = Arc::new(opts);
        let uuid = Arc::new(uuid.to_string());
        let fetch: FetchFn<VehicleAwardeeRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            let uuid = uuid.clone();
            Box::pin(async move { list_vehicle_awardees_inner(&client, &uuid, next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// Stream every task order placed under this contracting vehicle.
    pub fn iterate_vehicle_orders(
        &self,
        uuid: &str,
        opts: ListVehicleOrdersOptions,
    ) -> PageStream<ContractRecord> {
        let opts = Arc::new(opts);
        let uuid = Arc::new(uuid.to_string());
        let fetch: FetchFn<ContractRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            let uuid = uuid.clone();
            Box::pin(async move { list_vehicle_orders_inner(&client, &uuid, next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }
}

async fn list_vehicle_awardees_inner(
    client: &Client,
    uuid: &str,
    opts: ListVehicleAwardeesOptions,
) -> Result<Page<VehicleAwardeeRecord>> {
    if uuid.is_empty() {
        return Err(Error::Validation {
            message: "list_vehicle_awardees: uuid is required".into(),
            response: None,
        });
    }
    let q = opts.to_query();
    let path = format!("/api/vehicles/{}/awardees/", urlencoding(uuid));
    client.get_page(&path, &q).await
}

async fn list_vehicle_orders_inner(
    client: &Client,
    uuid: &str,
    opts: ListVehicleOrdersOptions,
) -> Result<Page<ContractRecord>> {
    if uuid.is_empty() {
        return Err(Error::Validation {
            message: "list_vehicle_orders: uuid is required".into(),
            response: None,
        });
    }
    let q = opts.to_query();
    let path = format!("/api/vehicles/{}/orders/", urlencoding(uuid));
    client.get_page(&path, &q).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn awardees_opts_emit_pagination() {
        let opts = ListVehicleAwardeesOptions::builder()
            .page(2u32)
            .limit(25u32)
            .shape("vehicle_awardees(minimal)")
            .build();
        let q = opts.to_query();
        assert!(q.contains(&("page".into(), "2".into())));
        assert!(q.contains(&("limit".into(), "25".into())));
        assert!(q.contains(&("shape".into(), "vehicle_awardees(minimal)".into())));
    }

    #[test]
    fn awardees_search_and_orders_ordering_emit() {
        let q = ListVehicleAwardeesOptions::builder()
            .search("cyber")
            .build()
            .to_query();
        assert!(q.contains(&("search".into(), "cyber".into())));
        let q = ListVehicleOrdersOptions::builder()
            .ordering("-obligated")
            .build()
            .to_query();
        assert!(q.contains(&("ordering".into(), "-obligated".into())));
    }

    #[test]
    fn orders_opts_emit_flat() {
        let opts = ListVehicleOrdersOptions::builder()
            .flat(true)
            .flat_lists(true)
            .build();
        let q = opts.to_query();
        assert!(q.contains(&("flat".into(), "true".into())));
        assert!(q.contains(&("flat_lists".into(), "true".into())));
    }

    #[tokio::test]
    async fn list_vehicle_awardees_empty_uuid_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client
            .list_vehicle_awardees("", ListVehicleAwardeesOptions::default())
            .await
            .expect_err("must error");
        match err {
            Error::Validation { message, .. } => {
                assert!(message.contains("uuid"));
            }
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn list_vehicle_orders_empty_uuid_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client
            .list_vehicle_orders("", ListVehicleOrdersOptions::default())
            .await
            .expect_err("must error");
        match err {
            Error::Validation { message, .. } => {
                assert!(message.contains("uuid"));
            }
            other => panic!("expected Validation, got {other:?}"),
        }
    }
}
