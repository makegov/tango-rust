//! Metrics endpoints — rolling-window metrics keyed by NAICS code,
//! PSC code, or entity UEI.
//!
//! Three owner-scoped paths share a shape:
//!   - `GET /api/naics/{code}/metrics/{months}/{period_grouping}/`
//!   - `GET /api/psc/{code}/metrics/{months}/{period_grouping}/`
//!   - `GET /api/entities/{uei}/metrics/{months}/{period_grouping}/`
//!
//! The entity flavour is defined in [`super::entity_subresources`]; this
//! module provides the NAICS and PSC flavours plus a [`Client::list_metrics`]
//! dispatcher that routes to whichever one the caller wants.

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::push_opt_bool;
use crate::resources::agencies::urlencoding;
use crate::Record;
use bon::Builder;

/// Owner-type discriminant for [`ListMetricsOptions::owner_type`].
pub const METRICS_OWNER_NAICS: &str = "naics";
/// Owner-type discriminant for [`ListMetricsOptions::owner_type`].
pub const METRICS_OWNER_PSC: &str = "psc";
/// Owner-type discriminant for [`ListMetricsOptions::owner_type`].
pub const METRICS_OWNER_ENTITY: &str = "entity";

/// Options for the [`Client::list_metrics`] dispatcher.
///
/// `owner_type` must be one of [`METRICS_OWNER_NAICS`], [`METRICS_OWNER_PSC`],
/// or [`METRICS_OWNER_ENTITY`]. `owner_id` is the NAICS code, PSC code, or
/// entity UEI; `months` is the rolling-window length (must be > 0);
/// `period_grouping` is the aggregation granularity (typically `"month"`,
/// `"quarter"`, or `"year"`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListMetricsOptions {
    /// One of [`METRICS_OWNER_NAICS`], [`METRICS_OWNER_PSC`], or
    /// [`METRICS_OWNER_ENTITY`].
    pub owner_type: String,
    /// The NAICS code, PSC code, or entity UEI.
    pub owner_id: String,
    /// Rolling-window length in months. Must be > 0.
    pub months: u32,
    /// Aggregation granularity (e.g. `"month"`, `"quarter"`, `"year"`).
    pub period_grouping: String,
    /// `Some(true)` buckets by federal fiscal year rather than calendar year. Unset sends nothing.
    pub fiscal_year: Option<bool>,
    /// Fields to break the metrics down by, sent comma-joined as `group_by`; the API rejects a field it doesn't group by with a 400.
    pub group_by: Vec<String>,
    /// `Some(true)` adds rolling averages. The API skips them, with a warning, when `group_by` is set.
    pub rolling: Option<bool>,
}

/// Options for [`Client::get_naics_metrics`], [`Client::get_psc_metrics`], and [`Client::get_entity_metrics`]; the default sends nothing.
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct MetricsOptions {
    /// `Some(true)` buckets by federal fiscal year rather than calendar year. Unset sends nothing.
    pub fiscal_year: Option<bool>,
    /// Fields to break the metrics down by, sent comma-joined as `group_by`; the API rejects a field it doesn't group by with a 400.
    #[builder(default, with = |fields: impl IntoIterator<Item = impl Into<String>>| fields.into_iter().map(Into::into).collect())]
    pub group_by: Vec<String>,
    /// `Some(true)` adds rolling averages. The API skips them, with a warning, when `group_by` is set.
    pub rolling: Option<bool>,
}

impl MetricsOptions {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_opt_bool(&mut q, "fiscal_year", self.fiscal_year);
        let group_by: Vec<&str> = self
            .group_by
            .iter()
            .map(String::as_str)
            .filter(|f| !f.is_empty())
            .collect();
        if !group_by.is_empty() {
            q.push(("group_by".into(), group_by.join(",")));
        }
        push_opt_bool(&mut q, "rolling", self.rolling);
        q
    }
}

impl ListMetricsOptions {
    /// Convenience constructor.
    #[must_use]
    pub fn new(
        owner_type: impl Into<String>,
        owner_id: impl Into<String>,
        months: u32,
        period_grouping: impl Into<String>,
    ) -> Self {
        Self {
            owner_type: owner_type.into(),
            owner_id: owner_id.into(),
            months,
            period_grouping: period_grouping.into(),
            fiscal_year: None,
            group_by: Vec::new(),
            rolling: None,
        }
    }

    /// Bucket by federal fiscal year (`true`) or calendar year (`false`).
    #[must_use]
    pub fn fiscal_year(mut self, fiscal_year: bool) -> Self {
        self.fiscal_year = Some(fiscal_year);
        self
    }

    /// Break the metrics down by these fields.
    #[must_use]
    pub fn group_by(mut self, fields: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.group_by = fields.into_iter().map(Into::into).collect();
        self
    }

    /// Add rolling averages (`true`) or leave them off (`false`).
    #[must_use]
    pub fn rolling(mut self, rolling: bool) -> Self {
        self.rolling = Some(rolling);
        self
    }

    fn to_query(&self) -> Vec<(String, String)> {
        MetricsOptions {
            fiscal_year: self.fiscal_year,
            group_by: self.group_by.clone(),
            rolling: self.rolling,
        }
        .to_query()
    }
}

impl Client {
    /// `GET /api/naics/{code}/metrics/{months}/{period_grouping}/`
    ///
    /// Rolling-window metrics keyed by NAICS code; `opts` carries `fiscal_year`, `group_by`, and `rolling`.
    pub async fn get_naics_metrics(
        &self,
        code: &str,
        months: u32,
        period_grouping: &str,
        opts: Option<MetricsOptions>,
    ) -> Result<Record> {
        if code.is_empty() {
            return Err(Error::Validation {
                message: "get_naics_metrics: NAICS code is required".into(),
                response: None,
            });
        }
        if months == 0 {
            return Err(Error::Validation {
                message: "get_naics_metrics: months must be > 0".into(),
                response: None,
            });
        }
        if period_grouping.is_empty() {
            return Err(Error::Validation {
                message: "get_naics_metrics: period_grouping is required".into(),
                response: None,
            });
        }
        let path = format!(
            "/api/naics/{}/metrics/{}/{}/",
            urlencoding(code),
            months,
            urlencoding(period_grouping),
        );
        let q = opts.unwrap_or_default().to_query();
        self.get_json::<Record>(&path, &q).await
    }

    /// `GET /api/psc/{code}/metrics/{months}/{period_grouping}/`
    ///
    /// Rolling-window metrics keyed by PSC code; `opts` carries `fiscal_year`, `group_by`, and `rolling`.
    pub async fn get_psc_metrics(
        &self,
        code: &str,
        months: u32,
        period_grouping: &str,
        opts: Option<MetricsOptions>,
    ) -> Result<Record> {
        if code.is_empty() {
            return Err(Error::Validation {
                message: "get_psc_metrics: PSC code is required".into(),
                response: None,
            });
        }
        if months == 0 {
            return Err(Error::Validation {
                message: "get_psc_metrics: months must be > 0".into(),
                response: None,
            });
        }
        if period_grouping.is_empty() {
            return Err(Error::Validation {
                message: "get_psc_metrics: period_grouping is required".into(),
                response: None,
            });
        }
        let path = format!(
            "/api/psc/{}/metrics/{}/{}/",
            urlencoding(code),
            months,
            urlencoding(period_grouping),
        );
        let q = opts.unwrap_or_default().to_query();
        self.get_json::<Record>(&path, &q).await
    }

    /// Convenience dispatcher: route to NAICS / PSC / entity metrics based
    /// on [`ListMetricsOptions::owner_type`], sending its `fiscal_year`, `group_by`, and `rolling`.
    ///
    /// Returns [`Error::Validation`] when:
    /// - `owner_id` is empty,
    /// - `months == 0`,
    /// - `period_grouping` is empty, or
    /// - `owner_type` isn't one of the three known discriminants.
    pub async fn list_metrics(&self, opts: ListMetricsOptions) -> Result<Record> {
        if opts.owner_id.is_empty() {
            return Err(Error::Validation {
                message: "list_metrics: owner_id is required".into(),
                response: None,
            });
        }
        if opts.months == 0 {
            return Err(Error::Validation {
                message: "list_metrics: months must be > 0".into(),
                response: None,
            });
        }
        if opts.period_grouping.is_empty() {
            return Err(Error::Validation {
                message: "list_metrics: period_grouping is required".into(),
                response: None,
            });
        }
        let segment = match opts.owner_type.as_str() {
            METRICS_OWNER_NAICS => "naics",
            METRICS_OWNER_PSC => "psc",
            METRICS_OWNER_ENTITY => "entities",
            _ => {
                return Err(Error::Validation {
                    message: "list_metrics: owner_type must be one of: naics, psc, entity".into(),
                    response: None,
                })
            }
        };
        let path = format!(
            "/api/{segment}/{}/metrics/{}/{}/",
            urlencoding(&opts.owner_id),
            opts.months,
            urlencoding(&opts.period_grouping),
        );
        self.get_json::<Record>(&path, &opts.to_query()).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn naics_metrics_empty_code_is_validation() {
        let c = Client::builder().api_key("k").build().expect("client");
        let err = c
            .get_naics_metrics("", 12, "month", None)
            .await
            .expect_err("must error");
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn naics_metrics_zero_months_is_validation() {
        let c = Client::builder().api_key("k").build().expect("client");
        let err = c
            .get_naics_metrics("541512", 0, "month", None)
            .await
            .expect_err("must error");
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn naics_metrics_empty_grouping_is_validation() {
        let c = Client::builder().api_key("k").build().expect("client");
        let err = c
            .get_naics_metrics("541512", 12, "", None)
            .await
            .expect_err("must error");
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn psc_metrics_empty_code_is_validation() {
        let c = Client::builder().api_key("k").build().expect("client");
        let err = c
            .get_psc_metrics("", 12, "month", None)
            .await
            .expect_err("must error");
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn psc_metrics_zero_months_is_validation() {
        let c = Client::builder().api_key("k").build().expect("client");
        let err = c
            .get_psc_metrics("D302", 0, "month", None)
            .await
            .expect_err("must error");
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn list_metrics_empty_owner_id_is_validation() {
        let c = Client::builder().api_key("k").build().expect("client");
        let opts = ListMetricsOptions::new(METRICS_OWNER_NAICS, "", 12, "month");
        let err = c.list_metrics(opts).await.expect_err("must error");
        let msg = match &err {
            Error::Validation { message, .. } => message.clone(),
            other => panic!("expected Validation, got {other:?}"),
        };
        assert!(msg.contains("owner_id"), "got: {msg}");
    }

    #[tokio::test]
    async fn list_metrics_zero_months_is_validation() {
        let c = Client::builder().api_key("k").build().expect("client");
        let opts = ListMetricsOptions::new(METRICS_OWNER_NAICS, "541512", 0, "month");
        let err = c.list_metrics(opts).await.expect_err("must error");
        let msg = match &err {
            Error::Validation { message, .. } => message.clone(),
            other => panic!("expected Validation, got {other:?}"),
        };
        assert!(msg.contains("months"), "got: {msg}");
    }

    #[tokio::test]
    async fn list_metrics_empty_grouping_is_validation() {
        let c = Client::builder().api_key("k").build().expect("client");
        let opts = ListMetricsOptions::new(METRICS_OWNER_NAICS, "541512", 12, "");
        let err = c.list_metrics(opts).await.expect_err("must error");
        let msg = match &err {
            Error::Validation { message, .. } => message.clone(),
            other => panic!("expected Validation, got {other:?}"),
        };
        assert!(msg.contains("period_grouping"), "got: {msg}");
    }

    #[tokio::test]
    async fn list_metrics_unknown_owner_is_validation() {
        let c = Client::builder().api_key("k").build().expect("client");
        let opts = ListMetricsOptions::new("bogus", "541512", 12, "month");
        let err = c.list_metrics(opts).await.expect_err("must error");
        let msg = match &err {
            Error::Validation { message, .. } => message.clone(),
            other => panic!("expected Validation, got {other:?}"),
        };
        assert!(msg.contains("owner_type"), "got: {msg}");
    }
}
