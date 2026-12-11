//! Decode tests for `#[derive(ShapedRecord)]`: fitting values decode, and a mistyped value or an unknown key lands in `extra`.

use serde::de::Error as _;
use serde::{Deserialize, Deserializer};
use serde_json::{json, Value};
use std::collections::HashMap;
use tango_derive::ShapedRecord;

fn count<'de, D>(deserializer: D) -> Result<Option<i64>, D::Error>
where
    D: Deserializer<'de>,
{
    match Option::<Value>::deserialize(deserializer)? {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => s.parse().map(Some).map_err(D::Error::custom),
        Some(v) => v
            .as_i64()
            .map(Some)
            .ok_or_else(|| D::Error::custom("not a count")),
    }
}

#[derive(Debug, ShapedRecord)]
struct Inner {
    #[serde(default)]
    name: Option<String>,
    #[serde(flatten)]
    extra: HashMap<String, Value>,
}

#[derive(Debug, ShapedRecord)]
struct Outer {
    #[serde(default)]
    r#type: Option<String>,
    #[serde(default, rename = "total", deserialize_with = "count")]
    count: Option<i64>,
    #[serde(default)]
    inner: Option<Inner>,
    #[serde(flatten, default)]
    extra: HashMap<String, Value>,
}

fn outer(v: Value) -> Outer {
    serde_json::from_value(v).expect("decode")
}

fn extra(pairs: Value) -> HashMap<String, Value> {
    serde_json::from_value(pairs).expect("map")
}

#[test]
fn fitting_values_decode_and_unknown_keys_land_in_extra() {
    let rec = outer(json!({"type": "A", "total": "12", "inner": {"name": "n"}, "zz": 1}));
    assert_eq!(rec.r#type.as_deref(), Some("A"));
    assert_eq!(rec.count, Some(12));
    let inner = rec.inner.expect("inner");
    assert_eq!(inner.name.as_deref(), Some("n"));
    assert!(inner.extra.is_empty());
    assert_eq!(rec.extra, extra(json!({"zz": 1})));
}

#[test]
fn a_mistyped_value_lands_in_extra_under_its_json_key() {
    let rec = outer(json!({"type": {"code": "A"}, "total": "twelve", "inner": "n"}));
    assert_eq!((rec.r#type, rec.count), (None, None));
    assert!(rec.inner.is_none());
    assert_eq!(
        rec.extra,
        extra(json!({"type": {"code": "A"}, "total": "twelve", "inner": "n"}))
    );
}

#[test]
fn a_nested_record_keeps_its_own_mistyped_value() {
    let rec = outer(json!({"inner": {"name": 5}}));
    let inner = rec.inner.expect("inner");
    assert_eq!(inner.name, None);
    assert_eq!(inner.extra, extra(json!({"name": 5})));
    assert!(rec.extra.is_empty());
}

#[test]
fn missing_and_null_keys_fall_back_to_the_default() {
    let rec = outer(json!({"type": null, "total": null}));
    assert_eq!((rec.r#type, rec.count), (None, None));
    assert!(rec.inner.is_none());
    assert!(rec.extra.is_empty());
}

#[test]
fn input_that_is_not_an_object_fails() {
    assert!(serde_json::from_value::<Outer>(json!(["A"])).is_err());
    assert!(serde_json::from_str::<Outer>("\"A\"").is_err());
}
