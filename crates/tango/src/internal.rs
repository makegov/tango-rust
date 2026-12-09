//! Internal helpers shared across resource modules.
//!
//! [`ListOptions`] is the shared pagination/shaping field set every list
//! endpoint accepts. Resource-specific option types compose it via the
//! `#[serde(flatten)] pagination: ListOptions` pattern, so callers don't have
//! to repeat `page` / `limit` / `cursor` per resource.

use bon::Builder;
use std::collections::BTreeMap;

/// Pagination, shape, and flattening options common to every list endpoint.
///
/// Resource-specific option builders compose this via a `pagination` field.
/// Constructing one directly is rarely useful; use the resource builder
/// (e.g. `ListContractsOptions::builder()`) and call `.page(...)`,
/// `.limit(...)`, `.cursor(...)`, `.shape(...)`, etc. on it.
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListOptions {
    /// 1-based page number for offset-paginated endpoints. Mutually exclusive
    /// with [`cursor`](Self::cursor); when both are set, the cursor wins.
    #[builder(into)]
    pub page: Option<u32>,

    /// Page size. The server caps this at 100 on most endpoints.
    #[builder(into)]
    pub limit: Option<u32>,

    /// Keyset cursor for cursor-paginated endpoints. Pass the `cursor` field
    /// from the previous [`Page`](crate::Page).
    #[builder(into)]
    pub cursor: Option<String>,

    /// Comma-separated field selector for dynamic response shaping. Use one of
    /// the `SHAPE_*` constants or roll your own.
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

impl ListOptions {
    /// Apply this option set to a query-pair list. Resource methods call this
    /// then layer their resource-specific filters on top.
    pub(crate) fn apply(&self, q: &mut Vec<(String, String)>) {
        apply_pagination(
            q,
            self.page,
            self.limit,
            self.cursor.as_deref(),
            self.shape.as_deref(),
            self.flat,
            self.flat_lists,
        );
    }
}

/// Apply pagination + shape + flat fields to a query-pair list. Used by every
/// resource module that flattens those fields onto its options builder.
pub(crate) fn apply_pagination(
    q: &mut Vec<(String, String)>,
    page: Option<u32>,
    limit: Option<u32>,
    cursor: Option<&str>,
    shape: Option<&str>,
    flat: bool,
    flat_lists: bool,
) {
    if let Some(c) = cursor.filter(|s| !s.is_empty()) {
        q.push(("cursor".into(), c.into()));
    } else if let Some(p) = page.filter(|p| *p > 0) {
        q.push(("page".into(), p.to_string()));
    }
    if let Some(l) = limit.filter(|l| *l > 0) {
        q.push(("limit".into(), l.to_string()));
    }
    if let Some(s) = shape.filter(|s| !s.is_empty()) {
        q.push(("shape".into(), s.into()));
    }
    if flat {
        q.push(("flat".into(), "true".into()));
    }
    if flat_lists {
        q.push(("flat_lists".into(), "true".into()));
    }
}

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

/// Paging params for a page-numbered list: `page` when > 0, then `limit` as [`push_limit`] sends it.
pub(crate) fn push_page(
    q: &mut Vec<(String, String)>,
    page: Option<u32>,
    limit: Option<u32>,
    default_limit: Option<u32>,
) {
    if let Some(p) = page.filter(|p| *p > 0) {
        q.push(("page".into(), p.to_string()));
    }
    push_limit(q, limit, default_limit);
}

/// Paging params for a keyset list: `cursor` when non-empty, then `limit` as [`push_limit`] sends it.
pub(crate) fn push_cursor(
    q: &mut Vec<(String, String)>,
    cursor: Option<&str>,
    limit: Option<u32>,
    default_limit: Option<u32>,
) {
    push_opt(q, "cursor", cursor);
    push_limit(q, limit, default_limit);
}

/// Shaping params: `shape` (`default_shape` when unset, nothing when empty), `flat`, `flat_lists`, and `joiner`, which goes only with `flat`.
pub(crate) fn push_shaping(
    q: &mut Vec<(String, String)>,
    shape: Option<&str>,
    default_shape: Option<&str>,
    flat: bool,
    flat_lists: bool,
    joiner: Option<&str>,
) {
    push_opt(q, "shape", shape.or(default_shape));
    if flat {
        q.push(("flat".into(), "true".into()));
        push_opt(q, "joiner", joiner);
    }
    if flat_lists {
        q.push(("flat_lists".into(), "true".into()));
    }
}

/// A public options struct for a shaped detail route: `shape`, `flat`, `flat_lists`, and `joiner`, with a `to_query(default_shape)` the method calls.
macro_rules! shape_options {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Default, bon::Builder, PartialEq, Eq)]
        #[allow(missing_debug_implementations)]
        #[non_exhaustive]
        pub struct $name {
            /// Comma-separated field selector. Unset sends the method's default shape; an empty string sends none, so the API applies its own default.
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
            pub(crate) fn to_query(&self, default_shape: Option<&str>) -> Vec<(String, String)> {
                let mut q = Vec::new();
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

/// Append the caller's `extra` pairs, each replacing any first-class pair with the same key so no key is sent twice.
pub(crate) fn apply_extra(q: &mut Vec<(String, String)>, extra: &BTreeMap<String, String>) {
    for (k, v) in extra.iter().filter(|(_, v)| !v.is_empty()) {
        q.retain(|(existing, _)| existing != k);
        q.push((k.clone(), v.clone()));
    }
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

/// Public, `#[deprecated]` setters for a builder member that is never sent.
///
/// `bon` does not carry a field's `#[deprecated]` onto the setters it generates, so the member hides its own (`#[builder(into, setters(vis = "", name = <field>_internal))]`) and this macro re-exposes `<field>` and `maybe_<field>` with the warning. The setter's argument type defaults to `impl Into<String>`; pass another (`impl Into<u32>`, `bool`) before the note.
macro_rules! deprecated_ignored_setters {
    ($builder:ident, $state:ident :: $set:ident, $member:ident, $name:ident / $maybe:ident => $internal:ident / $maybe_internal:ident, $note:literal) => {
        $crate::internal::deprecated_ignored_setters!($builder, $state::$set, $member, $name / $maybe => $internal / $maybe_internal, impl Into<String>, $note);
    };
    ($builder:ident, $state:ident :: $set:ident, $member:ident, $name:ident / $maybe:ident => $internal:ident / $maybe_internal:ident, $ty:ty, $note:literal) => {
        impl<S: $state::State> $builder<S> {
            #[doc = concat!("Deprecated: ", $note)]
            #[deprecated(note = $note)]
            pub fn $name(self, value: $ty) -> $builder<$state::$set<S>>
            where
                S::$member: $state::IsUnset,
            {
                self.$internal(value)
            }

            #[doc = concat!("Deprecated: ", $note)]
            #[deprecated(note = $note)]
            pub fn $maybe(self, value: Option<$ty>) -> $builder<$state::$set<S>>
            where
                S::$member: $state::IsUnset,
            {
                self.$maybe_internal(value)
            }
        }
    };
}
pub(crate) use deprecated_ignored_setters;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_options_cursor_wins_over_page() {
        let opts = ListOptions::builder()
            .page(2u32)
            .cursor("abc".to_string())
            .build();
        let mut q = Vec::new();
        opts.apply(&mut q);
        assert!(q.contains(&("cursor".into(), "abc".into())));
        assert!(!q.iter().any(|(k, _)| k == "page"));
    }

    #[test]
    fn list_options_only_emits_set_fields() {
        let opts = ListOptions::builder().limit(25u32).build();
        let mut q = Vec::new();
        opts.apply(&mut q);
        assert_eq!(q, vec![("limit".to_string(), "25".to_string())]);
    }

    #[test]
    fn list_options_flat_emits_string() {
        let opts = ListOptions::builder().flat(true).flat_lists(true).build();
        let mut q = Vec::new();
        opts.apply(&mut q);
        assert!(q.contains(&("flat".into(), "true".into())));
        assert!(q.contains(&("flat_lists".into(), "true".into())));
    }

    #[test]
    fn limit_default_unset_and_zero() {
        let mut q = Vec::new();
        push_page(&mut q, Some(2), None, Some(25));
        assert_eq!(
            q,
            vec![("page".into(), "2".into()), ("limit".into(), "25".into())]
        );
        let mut q = Vec::new();
        push_cursor(&mut q, Some("abc"), Some(0), Some(25));
        assert_eq!(q, vec![("cursor".to_string(), "abc".to_string())]);
        let mut q = Vec::new();
        push_page(&mut q, Some(0), Some(50), None);
        assert_eq!(q, vec![("limit".to_string(), "50".to_string())]);
    }

    #[test]
    fn shaping_default_empty_and_joiner_only_with_flat() {
        let mut q = Vec::new();
        push_shaping(&mut q, None, Some("key"), false, false, Some("__"));
        assert_eq!(q, vec![("shape".to_string(), "key".to_string())]);
        let mut q = Vec::new();
        push_shaping(&mut q, Some(""), Some("key"), true, true, Some("__"));
        assert_eq!(
            q,
            vec![
                ("flat".to_string(), "true".to_string()),
                ("joiner".to_string(), "__".to_string()),
                ("flat_lists".to_string(), "true".to_string()),
            ]
        );
    }

    #[test]
    fn extra_replaces_a_first_class_key() {
        let mut q = vec![
            ("limit".to_string(), "25".to_string()),
            ("shape".to_string(), "key".to_string()),
        ];
        let mut extra = BTreeMap::new();
        extra.insert("shape".to_string(), "key,piid".to_string());
        extra.insert("new_filter".to_string(), "x".to_string());
        extra.insert("limit".to_string(), String::new());
        apply_extra(&mut q, &extra);
        assert_eq!(
            q,
            vec![
                ("limit".to_string(), "25".to_string()),
                ("new_filter".to_string(), "x".to_string()),
                ("shape".to_string(), "key,piid".to_string()),
            ]
        );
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
