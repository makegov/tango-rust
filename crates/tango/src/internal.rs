//! Internal helpers shared across resource modules: per-route paging and shaping params, `extra` passthrough, and the shape-options macro.

use crate::error::{Error, Result};
use crate::shapes::DefaultShapeMode;
use std::collections::BTreeMap;

// The derives on a deprecated struct reference it, so the allow has to cover the module they expand into.
#[allow(deprecated)]
mod list_options {
    use bon::Builder;

    /// Deprecated: no method takes it. Each route has its own options type carrying only the paging and shaping params that route reads.
    #[deprecated(
        note = "no method takes it; use the route's own options type. Removed in the next major version."
    )]
    #[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
    #[non_exhaustive]
    pub struct ListOptions {
        /// 1-based page number.
        #[builder(into)]
        pub page: Option<u32>,

        /// Page size.
        #[builder(into)]
        pub limit: Option<u32>,

        /// Keyset cursor.
        #[builder(into)]
        pub cursor: Option<String>,

        /// Comma-separated field selector.
        #[builder(into)]
        pub shape: Option<String>,

        /// When `true`, collapse nested objects into dot-separated keys.
        #[builder(default)]
        pub flat: bool,

        /// When `true` (and [`flat`](Self::flat) is also `true`), flatten
        /// list-valued nested fields as well.
        #[builder(default)]
        pub flat_lists: bool,
    }
}
#[allow(deprecated)]
pub use list_options::ListOptions;

/// The `limit` the SDK sends on a paged list when the caller sets none.
pub(crate) const DEFAULT_LIMIT: u32 = 25;
/// The `limit` the SDK sends on the transaction lists when the caller sets none.
pub(crate) const TRANSACTIONS_DEFAULT_LIMIT: u32 = 100;
/// The `limit` the SDK sends on the assistance award listings sub-routes when the caller sets none.
pub(crate) const LISTINGS_DEFAULT_LIMIT: u32 = 10;

/// Push `limit`: the caller's value, `default_limit` when unset, nothing when set to 0 (the API applies its own default).
fn push_limit(q: &mut Vec<(String, String)>, limit: Option<u32>, default_limit: Option<u32>) {
    match limit {
        Some(0) => {}
        Some(n) => q.push(("limit".into(), n.to_string())),
        None => {
            if let Some(d) = default_limit {
                q.push(("limit".into(), d.to_string()));
            }
        }
    }
}

/// How a route pages, for an options type shared between keyset and page-numbered routes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Paging {
    /// `page` and `limit`.
    Page,
    /// `cursor` and `limit`.
    Cursor,
}

/// Paging params for a page-numbered list: `page` when > 0, then `limit` as [`push_limit`] sends it.
pub(crate) fn push_page(
    q: &mut Query,
    page: Option<u32>,
    limit: Option<u32>,
    default_limit: Option<u32>,
) {
    q.paging_keys = &["page", "limit"];
    if let Some(p) = page.filter(|p| *p > 0) {
        q.push(("page".into(), p.to_string()));
    }
    push_limit(q, limit, default_limit);
}

/// Paging params for a keyset list: `cursor` when non-empty, then `limit` as [`push_limit`] sends it.
pub(crate) fn push_cursor(
    q: &mut Query,
    cursor: Option<&str>,
    limit: Option<u32>,
    default_limit: Option<u32>,
) {
    q.paging_keys = &["cursor", "limit"];
    push_opt(q, "cursor", cursor);
    push_limit(q, limit, default_limit);
}

/// A request's query pairs, and beside them the route's default-shape preset, which the request builder sends as `shape` per the client's [`DefaultShapeMode`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Query {
    pairs: Vec<(String, String)>,
    default_shape: Option<&'static str>,
    paging_keys: &'static [&'static str],
}

impl Query {
    /// The route's preset, set only when the caller named no `shape`.
    pub(crate) fn default_shape(&self) -> Option<&'static str> {
        self.default_shape
    }
}

impl std::ops::Deref for Query {
    type Target = Vec<(String, String)>;

    fn deref(&self) -> &Self::Target {
        &self.pairs
    }
}

impl std::ops::DerefMut for Query {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.pairs
    }
}

impl From<Vec<(String, String)>> for Query {
    fn from(pairs: Vec<(String, String)>) -> Self {
        Self {
            pairs,
            ..Self::default()
        }
    }
}

/// Compares the pairs alone; tests check [`Query::default_shape`] on its own.
impl PartialEq<Vec<(String, String)>> for Query {
    fn eq(&self, other: &Vec<(String, String)>) -> bool {
        self.pairs == *other
    }
}

/// Shaping params: `shape` (nothing when empty; when unset, `default_shape` becomes the query's preset), `flat`, `flat_lists`, and `joiner`, which goes only with `flat`.
pub(crate) fn push_shaping(
    q: &mut Query,
    shape: Option<&str>,
    default_shape: Option<&'static str>,
    flat: bool,
    flat_lists: bool,
    joiner: Option<&str>,
) {
    match shape {
        Some(s) => push_opt(q, "shape", Some(s)),
        None => q.default_shape = default_shape,
    }
    if flat {
        q.push(("flat".into(), "true".into()));
        push_opt(q, "joiner", joiner);
    }
    if flat_lists {
        q.push(("flat_lists".into(), "true".into()));
    }
}

/// The pairs a request sends: `pairs`, plus `default_shape` as `shape` under [`DefaultShapeMode::Minimal`] when `pairs` names no `shape` of its own.
pub(crate) fn wire_pairs<'a>(
    pairs: &'a [(String, String)],
    default_shape: Option<&'a str>,
    mode: DefaultShapeMode,
) -> impl Iterator<Item = (&'a str, &'a str)> {
    let preset = default_shape
        .filter(|_| mode == DefaultShapeMode::Minimal && !pairs.iter().any(|(k, _)| k == "shape"));
    pairs
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .chain(preset.map(|s| ("shape", s)))
}

/// A public options struct for a shaped detail route: `shape`, `flat`, `flat_lists`, and `joiner`, with a `to_query(default_shape)` the method calls.
macro_rules! shape_options {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Default, bon::Builder, PartialEq, Eq)]
        #[allow(missing_debug_implementations)]
        #[non_exhaustive]
        pub struct $name {
            /// Comma-separated field selector. Unset sends the method's default shape, or none under [`DefaultShapeMode::ApiDefault`](crate::DefaultShapeMode::ApiDefault); an empty string sends none, so the API applies its own default.
            #[builder(into)]
            pub shape: Option<String>,
            /// Collapse nested objects into dot-separated keys.
            #[builder(default)]
            pub flat: bool,
            /// When `flat` is also true, flatten list-valued fields.
            #[builder(default)]
            pub flat_lists: bool,
            /// Separator between flattened keys, sent only with `flat`; the API defaults to `.`.
            #[builder(into)]
            pub joiner: Option<String>,
        }

        impl $name {
            pub(crate) fn to_query(&self, default_shape: Option<&'static str>) -> $crate::internal::Query {
                let mut q = $crate::internal::Query::default();
                $crate::internal::push_shaping(
                    &mut q,
                    self.shape.as_deref(),
                    default_shape,
                    self.flat,
                    self.flat_lists,
                    self.joiner.as_deref(),
                );
                q
            }
        }
    };
}
pub(crate) use shape_options;

/// Append the caller's `extra` pairs, each replacing any typed pair with the same key so no key is sent twice.
///
/// A key the query's paging already sends (`page` or `cursor`, and `limit`) is an error naming the typed option to use instead: an `iterate_*` stream overwrites that option on every fetch, so an `extra` copy would pin every request to one page.
pub(crate) fn apply_extra(q: &mut Query, extra: &BTreeMap<String, String>) -> Result<()> {
    if let Some(key) = extra.keys().find(|k| q.paging_keys.contains(&k.as_str())) {
        return Err(Error::Validation {
            message: format!(
                "extra[\"{key}\"] sets the route's paging param; use the `{key}` option instead"
            ),
            response: None,
        });
    }
    for (k, v) in extra.iter().filter(|(_, v)| !v.is_empty()) {
        q.retain(|(existing, _)| existing != k);
        q.push((k.clone(), v.clone()));
    }
    Ok(())
}

/// Push a `(key, value)` pair when `value` is `Some` and non-empty.
pub(crate) fn push_opt(q: &mut Vec<(String, String)>, key: &str, value: Option<&str>) {
    if let Some(v) = value.filter(|v| !v.is_empty()) {
        q.push((key.into(), v.into()));
    }
}

/// Push a `(key, value)` pair when `value` is `Some(true|false)`.
pub(crate) fn push_opt_bool(q: &mut Vec<(String, String)>, key: &str, value: Option<bool>) {
    if let Some(v) = value {
        q.push((key.into(), v.to_string()));
    }
}

/// Push a `(key, value)` pair when `value` is `Some(n)` and non-zero.
pub(crate) fn push_opt_u32(q: &mut Vec<(String, String)>, key: &str, value: Option<u32>) {
    if let Some(v) = value.filter(|n| *n > 0) {
        q.push((key.into(), v.to_string()));
    }
}

/// Pick the first non-empty string from a slice of optional borrows.
pub(crate) fn first_non_empty<'a>(values: &[Option<&'a str>]) -> Option<&'a str> {
    values.iter().copied().flatten().find(|s| !s.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limit_default_unset_and_zero() {
        let mut q = Query::default();
        push_page(&mut q, Some(2), None, Some(25));
        assert_eq!(
            q,
            vec![("page".into(), "2".into()), ("limit".into(), "25".into())]
        );
        let mut q = Query::default();
        push_cursor(&mut q, Some("abc"), Some(0), Some(25));
        assert_eq!(q, vec![("cursor".to_string(), "abc".to_string())]);
        let mut q = Query::default();
        push_page(&mut q, Some(0), Some(50), None);
        assert_eq!(q, vec![("limit".to_string(), "50".to_string())]);
    }

    #[test]
    fn shaping_default_empty_and_joiner_only_with_flat() {
        let mut q = Query::default();
        push_shaping(&mut q, None, Some("key"), false, false, Some("__"));
        assert!(q.is_empty());
        assert_eq!(q.default_shape(), Some("key"));
        let mut q = Query::default();
        push_shaping(&mut q, Some(""), Some("key"), true, true, Some("__"));
        assert_eq!(q.default_shape(), None);
        assert_eq!(
            q,
            vec![
                ("flat".to_string(), "true".to_string()),
                ("joiner".to_string(), "__".to_string()),
                ("flat_lists".to_string(), "true".to_string()),
            ]
        );
    }

    fn wire(q: &Query, mode: DefaultShapeMode) -> Vec<(String, String)> {
        wire_pairs(q, q.default_shape(), mode)
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn sdk_default_shape_is_sent_as_shape_only_in_minimal_mode() {
        let mut q = Query::default();
        push_page(&mut q, None, None, Some(25));
        push_shaping(&mut q, None, Some("key"), false, false, None);
        assert_eq!(
            wire(&q, DefaultShapeMode::Minimal),
            vec![
                ("limit".to_string(), "25".to_string()),
                ("shape".to_string(), "key".to_string()),
            ]
        );
        assert_eq!(
            wire(&q, DefaultShapeMode::ApiDefault),
            vec![("limit".to_string(), "25".to_string())]
        );
    }

    #[test]
    fn explicit_shape_wins_over_the_sdk_default_in_every_mode() {
        let mut explicit = Query::default();
        push_shaping(&mut explicit, Some("piid"), Some("key"), false, false, None);
        let mut api_default = Query::default();
        push_shaping(&mut api_default, Some(""), Some("key"), false, false, None);
        let mut extra_shape = Query::default();
        push_shaping(&mut extra_shape, None, Some("key"), false, false, None);
        apply_extra(
            &mut extra_shape,
            &BTreeMap::from([("shape".to_string(), "uei".to_string())]),
        )
        .expect("shape is not a paging param");
        for mode in [DefaultShapeMode::Minimal, DefaultShapeMode::ApiDefault] {
            assert_eq!(
                wire(&explicit, mode),
                vec![("shape".to_string(), "piid".to_string())]
            );
            assert_eq!(wire(&api_default, mode), vec![]);
            assert_eq!(
                wire(&extra_shape, mode),
                vec![("shape".to_string(), "uei".to_string())]
            );
        }
    }

    #[test]
    fn extra_replaces_a_typed_key() {
        let mut q = Query::default();
        push_shaping(&mut q, Some("key"), None, false, false, None);
        let mut extra = BTreeMap::new();
        extra.insert("shape".to_string(), "key,piid".to_string());
        extra.insert("new_filter".to_string(), "x".to_string());
        apply_extra(&mut q, &extra).expect("no paging key");
        assert_eq!(
            q,
            vec![
                ("new_filter".to_string(), "x".to_string()),
                ("shape".to_string(), "key,piid".to_string()),
            ]
        );
    }

    #[test]
    fn extra_cannot_set_the_routes_paging_params() {
        for (paging, key) in [
            (Paging::Page, "page"),
            (Paging::Page, "limit"),
            (Paging::Cursor, "cursor"),
            (Paging::Cursor, "limit"),
        ] {
            let mut q = Query::default();
            match paging {
                Paging::Page => push_page(&mut q, None, None, Some(25)),
                Paging::Cursor => push_cursor(&mut q, None, None, Some(25)),
            }
            let extra = BTreeMap::from([(key.to_string(), "2".to_string())]);
            match apply_extra(&mut q, &extra) {
                Err(Error::Validation { message, .. }) => {
                    assert!(message.contains(&format!("`{key}` option")), "{message}");
                }
                other => panic!("{key}: expected a validation error, got {other:?}"),
            }
        }
        let mut q = Query::default();
        push_cursor(&mut q, None, None, Some(25));
        let extra = BTreeMap::from([("page".to_string(), "2".to_string())]);
        apply_extra(&mut q, &extra).expect("a keyset route reads no page param");
        assert_eq!(get(&q, "page"), Some("2"));
    }

    fn get<'a>(q: &'a Query, key: &str) -> Option<&'a str> {
        q.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    #[test]
    fn first_non_empty_skips_empties() {
        assert_eq!(
            first_non_empty(&[Some(""), Some("a"), Some("b")]),
            Some("a")
        );
        assert_eq!(first_non_empty(&[None, None]), None);
        assert_eq!(first_non_empty(&[Some("")]), None);
    }
}
