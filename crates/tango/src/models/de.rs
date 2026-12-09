//! Field decoders for the typed records.
//!
//! The API passes many values through as the source data carries them, so a scalar can arrive as another JSON type: a count as `"12"`, a code as `97`.
//!
//! These decoders accept those forms; a value of the wrong kind (an object where a number belongs) fails, and the record's `ShapedRecord` derive moves it to `extra`.
//! Dates and timestamps parse into `chrono` values, so a date the API sends compact or a timestamp it sends without an offset decodes to the same value as its ISO 8601 twin.

use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use std::collections::HashMap;

/// A record that can stand in for the bare scalar a shape leaf sends where its expand sends an object.
///
/// `set_aside` alone sends the code (`"SBA"`); `set_aside(code,description)` sends the object.
pub(crate) trait FromScalar {
    /// Build the record from the leaf's scalar value.
    fn from_scalar(value: String) -> Self;
}

fn scalar_text(value: Value) -> Result<Option<String>, String> {
    match value {
        Value::Null => Ok(None),
        Value::String(s) => Ok(Some(s)),
        Value::Number(n) => Ok(Some(n.to_string())),
        Value::Bool(b) => Ok(Some(b.to_string())),
        other => Err(format!("expected a string, got {other}")),
    }
}

/// A string, or a number or boolean rendered as one.
pub(crate) fn string<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    match Option::<Value>::deserialize(deserializer)? {
        None => Ok(None),
        Some(v) => scalar_text(v).map_err(D::Error::custom),
    }
}

/// A list of strings, each element decoded like [`string`]; null elements are dropped.
pub(crate) fn string_list<'de, D>(deserializer: D) -> Result<Option<Vec<String>>, D::Error>
where
    D: Deserializer<'de>,
{
    match Option::<Value>::deserialize(deserializer)? {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(items)) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                if let Some(s) = scalar_text(item).map_err(D::Error::custom)? {
                    out.push(s);
                }
            }
            Ok(Some(out))
        }
        Some(other) => Err(D::Error::custom(format!("expected a list, got {other}"))),
    }
}

/// A whole number from a JSON integer, an integral float, or a numeric string; `None` for null or a blank string.
#[allow(clippy::cast_possible_truncation)] // `from_float` casts only an integral value under 9e15, which `i64` holds exactly
fn whole_number(value: Value) -> Result<Option<i64>, String> {
    let from_float = |f: f64| {
        if f.is_finite() && f.fract().abs() <= 0.0 && f.abs() < 9.0e15 {
            Ok(Some(f as i64))
        } else {
            Err(format!("expected a whole number, got {f}"))
        }
    };
    match value {
        Value::Null => Ok(None),
        Value::Number(n) => match n.as_i64() {
            Some(i) => Ok(Some(i)),
            None => from_float(n.as_f64().unwrap_or(f64::NAN)),
        },
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                return Ok(None);
            }
            match t.parse::<i64>() {
                Ok(i) => Ok(Some(i)),
                Err(_) => from_float(t.parse::<f64>().map_err(|e| e.to_string())?),
            }
        }
        other => Err(format!("expected a whole number, got {other}")),
    }
}

/// A whole number, from a JSON integer, an integral float, or a numeric string.
pub(crate) fn int<'de, D>(deserializer: D) -> Result<Option<i64>, D::Error>
where
    D: Deserializer<'de>,
{
    match Option::<Value>::deserialize(deserializer)? {
        None => Ok(None),
        Some(v) => whole_number(v).map_err(D::Error::custom),
    }
}

/// An amount sent as a JSON number or as a numeric string, since the API passes these values through as the source data carries them.
pub(crate) fn float<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    match Option::<Value>::deserialize(deserializer)? {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n)) => Ok(n.as_f64()),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                return Ok(None);
            }
            t.parse::<f64>().map(Some).map_err(D::Error::custom)
        }
        Some(other) => Err(D::Error::custom(format!(
            "expected a number or numeric string, got {other}"
        ))),
    }
}

/// A date from `YYYY-MM-DD`, or the compact `YYYYMMDD` some source fields send.
pub(crate) fn parse_date(text: &str) -> Result<NaiveDate, String> {
    let t = text.trim();
    let compact = t.len() == 8 && t.bytes().all(|b| b.is_ascii_digit());
    let parsed = if compact {
        // `%Y` reads any number of digits, so the compact form is split by hand.
        let field = |range: std::ops::Range<usize>| t[range].parse::<u32>().ok();
        match (field(0..4), field(4..6), field(6..8)) {
            (Some(y), Some(m), Some(d)) => i32::try_from(y)
                .ok()
                .and_then(|y| NaiveDate::from_ymd_opt(y, m, d)),
            _ => None,
        }
    } else {
        NaiveDate::parse_from_str(t, "%Y-%m-%d").ok()
    };
    parsed.ok_or_else(|| format!("expected an ISO 8601 date, got {t:?}"))
}

/// A UTC timestamp from ISO 8601 (an offset of `Z`, `+HH:MM`, `+HHMM`, or `+HH`, or none, which the API means as UTC), or from the RFC 2822 form `/api/version/` sends.
pub(crate) fn parse_datetime(text: &str) -> Result<DateTime<Utc>, String> {
    let t = text.trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(t) {
        return Ok(dt.with_timezone(&Utc));
    }
    if let Ok(dt) = DateTime::parse_from_rfc2822(t) {
        return Ok(dt.with_timezone(&Utc));
    }
    if let Ok(dt) = DateTime::parse_from_str(t, "%Y-%m-%dT%H:%M:%S%.f%#z") {
        return Ok(dt.with_timezone(&Utc));
    }
    NaiveDateTime::parse_from_str(t, "%Y-%m-%dT%H:%M:%S%.f")
        .map(|naive| naive.and_utc())
        .map_err(|_| format!("expected an ISO 8601 timestamp, got {t:?}"))
}

/// The text of a date or timestamp field: `None` for null or a blank string, an error for anything but a string.
fn temporal_text(value: Option<Value>) -> Result<Option<String>, String> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) if s.trim().is_empty() => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        Some(other) => Err(format!("expected a date or timestamp string, got {other}")),
    }
}

/// A date, from `YYYY-MM-DD` or the compact `YYYYMMDD`; a string that is neither fails.
pub(crate) fn date<'de, D>(deserializer: D) -> Result<Option<NaiveDate>, D::Error>
where
    D: Deserializer<'de>,
{
    temporal_text(Option::<Value>::deserialize(deserializer)?)
        .and_then(|text| text.as_deref().map(parse_date).transpose())
        .map_err(D::Error::custom)
}

/// A UTC timestamp, from ISO 8601 with or without an offset, or RFC 2822; a string that is neither fails.
pub(crate) fn datetime<'de, D>(deserializer: D) -> Result<Option<DateTime<Utc>>, D::Error>
where
    D: Deserializer<'de>,
{
    temporal_text(Option::<Value>::deserialize(deserializer)?)
        .and_then(|text| text.as_deref().map(parse_datetime).transpose())
        .map_err(D::Error::custom)
}

/// A map of amounts keyed by data (fiscal years, say), each value a JSON number or a numeric string; a value that is neither, null included, fails the map.
pub(crate) fn float_map<'de, D>(deserializer: D) -> Result<Option<HashMap<String, f64>>, D::Error>
where
    D: Deserializer<'de>,
{
    match Option::<Value>::deserialize(deserializer)? {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Object(map)) => map
            .into_iter()
            .map(|(key, value)| {
                let amount = match &value {
                    Value::Number(n) => n.as_f64(),
                    Value::String(s) => s.trim().parse::<f64>().ok(),
                    _ => None,
                };
                amount.map(|a| (key.clone(), a)).ok_or_else(|| {
                    D::Error::custom(format!("{key}: expected an amount, got {value}"))
                })
            })
            .collect::<Result<HashMap<_, _>, _>>()
            .map(Some),
        Some(other) => Err(D::Error::custom(format!(
            "expected a map of amounts, got {other}"
        ))),
    }
}

/// A boolean from JSON `true`/`false`, `0`/`1`, or a flag string; `None` for null or a blank string.
fn flag(value: Value) -> Result<Option<bool>, String> {
    match value {
        Value::Null => Ok(None),
        Value::Bool(b) => Ok(Some(b)),
        Value::Number(n) => match n.as_i64() {
            Some(0) => Ok(Some(false)),
            Some(1) => Ok(Some(true)),
            _ => Err(format!("expected a boolean, got {n}")),
        },
        Value::String(s) => match s.trim().to_ascii_lowercase().as_str() {
            "" => Ok(None),
            "true" | "t" | "y" | "yes" | "1" => Ok(Some(true)),
            "false" | "f" | "n" | "no" | "0" => Ok(Some(false)),
            other => Err(format!("expected a boolean, got {other:?}")),
        },
        other => Err(format!("expected a boolean, got {other}")),
    }
}

/// A boolean, from JSON `true`/`false`, `0`/`1`, or the flag strings source systems use (`"Y"`, `"no"`, `"true"`, …).
pub(crate) fn boolean<'de, D>(deserializer: D) -> Result<Option<bool>, D::Error>
where
    D: Deserializer<'de>,
{
    match Option::<Value>::deserialize(deserializer)? {
        None => Ok(None),
        Some(v) => flag(v).map_err(D::Error::custom),
    }
}

/// An expand's object, or the bare scalar its leaf form sends.
pub(crate) fn object_or_scalar<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: FromScalar + DeserializeOwned,
{
    match Option::<Value>::deserialize(deserializer)? {
        None | Some(Value::Null) => Ok(None),
        Some(v @ Value::Object(_)) => serde_json::from_value(v)
            .map(Some)
            .map_err(D::Error::custom),
        Some(v) => Ok(scalar_text(v)
            .map_err(D::Error::custom)?
            .map(T::from_scalar)),
    }
}

/// A code/description expand, or the bare leaf where it sends the description: an opportunity's `set_aside` alone sends its label.
pub(crate) fn object_or_description<'de, D>(
    deserializer: D,
) -> Result<Option<crate::models::CodeDescription>, D::Error>
where
    D: Deserializer<'de>,
{
    match Option::<Value>::deserialize(deserializer)? {
        None | Some(Value::Null) => Ok(None),
        Some(v @ Value::Object(_)) => serde_json::from_value(v)
            .map(Some)
            .map_err(D::Error::custom),
        Some(v) => Ok(scalar_text(v)
            .map_err(D::Error::custom)?
            .map(|description| crate::models::CodeDescription {
                description: Some(description),
                ..Default::default()
            })),
    }
}

/// An object, or JSON text holding one: the vehicle `agency_details` offices arrive as text today.
pub(crate) fn object_or_json_text<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    let object = match Option::<Value>::deserialize(deserializer)? {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::String(text)) => match serde_json::from_str::<Value>(&text) {
            Ok(v @ Value::Object(_)) => v,
            _ => return Err(D::Error::custom("expected an object or JSON text of one")),
        },
        Some(v @ Value::Object(_)) => v,
        Some(other) => {
            return Err(D::Error::custom(format!(
                "expected an object or JSON text of one, got {other}"
            )))
        }
    };
    serde_json::from_value(object)
        .map(Some)
        .map_err(D::Error::custom)
}

/// A list of code records from a normalized expand (`[{code, …}]`) or a raw leaf: a list of bare codes, or a `{code: flag}` map of the codes that apply.
///
/// A map's flags read like [`boolean`]: a code applies when its flag reads as true, and a flag that doesn't read as a boolean fails the list.
pub(crate) fn code_list<'de, D, T>(deserializer: D) -> Result<Option<Vec<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: FromScalar + DeserializeOwned,
{
    let item = |v: Value| -> Result<Option<T>, D::Error> {
        match v {
            Value::Null => Ok(None),
            v @ Value::Object(_) => serde_json::from_value(v)
                .map(Some)
                .map_err(D::Error::custom),
            v => Ok(scalar_text(v)
                .map_err(D::Error::custom)?
                .map(T::from_scalar)),
        }
    };
    match Option::<Value>::deserialize(deserializer)? {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(items)) => {
            let mut out = Vec::with_capacity(items.len());
            for v in items {
                if let Some(t) = item(v)? {
                    out.push(t);
                }
            }
            Ok(Some(out))
        }
        Some(Value::Object(map)) => {
            let mut out = Vec::with_capacity(map.len());
            for (code, set) in map {
                if flag(set).map_err(D::Error::custom)? == Some(true) {
                    out.push(T::from_scalar(code));
                }
            }
            Ok(Some(out))
        }
        Some(other) => Err(D::Error::custom(format!("expected a list, got {other}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[derive(Debug, Default, Deserialize)]
    struct Code {
        #[serde(default)]
        code: Option<String>,
        #[serde(default)]
        description: Option<String>,
    }

    impl FromScalar for Code {
        fn from_scalar(value: String) -> Self {
            Self {
                code: Some(value),
                ..Self::default()
            }
        }
    }

    #[derive(Debug, Deserialize)]
    struct Row {
        #[serde(default, deserialize_with = "string")]
        s: Option<String>,
        #[serde(default, deserialize_with = "int")]
        i: Option<i64>,
        #[serde(default, deserialize_with = "float")]
        f: Option<f64>,
        #[serde(default, deserialize_with = "boolean")]
        b: Option<bool>,
        #[serde(default, deserialize_with = "string_list")]
        l: Option<Vec<String>>,
        #[serde(default, deserialize_with = "object_or_scalar")]
        o: Option<Code>,
        #[serde(default, deserialize_with = "code_list")]
        c: Option<Vec<Code>>,
    }

    fn row(v: Value) -> Row {
        serde_json::from_value(v).expect("decode")
    }

    fn fails(v: Value) -> bool {
        serde_json::from_value::<Row>(v).is_err()
    }

    fn codes(r: &Row) -> Vec<&str> {
        r.c.iter()
            .flatten()
            .filter_map(|c| c.code.as_deref())
            .collect()
    }

    #[test]
    fn absent_and_null_fields_are_none() {
        for v in [
            json!({}),
            json!({"s": null, "i": null, "f": null, "b": null, "l": null, "o": null, "c": null}),
        ] {
            let r = row(v);
            assert!(r.s.is_none() && r.i.is_none() && r.f.is_none() && r.b.is_none());
            assert!(r.l.is_none() && r.o.is_none() && r.c.is_none());
        }
    }

    #[test]
    fn string_accepts_numbers_and_booleans() {
        assert_eq!(row(json!({"s": 97})).s.as_deref(), Some("97"));
        assert_eq!(row(json!({"s": true})).s.as_deref(), Some("true"));
        assert!(fails(json!({"s": {"code": "97"}})));
    }

    #[test]
    fn int_accepts_numeric_strings_and_whole_floats() {
        assert_eq!(row(json!({"i": "12"})).i, Some(12));
        assert_eq!(row(json!({"i": 12.0})).i, Some(12));
        assert_eq!(row(json!({"i": "12.0"})).i, Some(12));
        assert_eq!(row(json!({"i": " "})).i, None);
        assert!(fails(json!({"i": 1.5})));
        assert!(fails(json!({"i": "twelve"})));
    }

    #[test]
    fn float_accepts_numeric_strings() {
        assert_eq!(row(json!({"f": "12.50"})).f, Some(12.5));
        assert_eq!(row(json!({"f": 3})).f, Some(3.0));
        assert!(fails(json!({"f": "n/a"})));
    }

    #[test]
    fn boolean_reads_flag_strings_and_zero_one() {
        for (v, want) in [
            (json!("Y"), true),
            (json!("no"), false),
            (json!("TRUE"), true),
            (json!(0), false),
            (json!(1), true),
        ] {
            assert_eq!(row(json!({ "b": v })).b, Some(want));
        }
        assert!(fails(json!({"b": "maybe"})));
        assert!(fails(json!({"b": 2})));
    }

    #[test]
    fn string_list_renders_scalars_and_drops_nulls() {
        assert_eq!(
            row(json!({"l": ["A", null, 3]})).l,
            Some(vec!["A".to_string(), "3".to_string()])
        );
        assert!(fails(json!({"l": "A"})));
    }

    #[test]
    fn object_or_scalar_takes_the_expand_or_the_bare_leaf() {
        let bare = row(json!({"o": "SBA"})).o.expect("code");
        assert_eq!(bare.code.as_deref(), Some("SBA"));
        assert_eq!(bare.description, None);
        let expanded = row(json!({"o": {"code": "SBA", "description": "Small Business"}}))
            .o
            .expect("object");
        assert_eq!(expanded.description.as_deref(), Some("Small Business"));
        assert!(fails(json!({"o": ["SBA"]})));
    }

    #[test]
    fn object_or_json_text_reads_the_object_or_its_text() {
        #[derive(Debug, Deserialize)]
        struct Held {
            #[serde(default, deserialize_with = "object_or_json_text")]
            o: Option<Code>,
        }
        let held = |v: Value| serde_json::from_value::<Held>(json!({ "o": v }));
        let text = held(json!(r#"{"code": "36C255", "description": null}"#)).expect("text");
        assert_eq!(text.o.and_then(|c| c.code).as_deref(), Some("36C255"));
        let object = held(json!({"code": "36C255"})).expect("object");
        assert_eq!(object.o.and_then(|c| c.code).as_deref(), Some("36C255"));
        assert!(held(json!("36C255")).is_err());
        assert!(held(json!(["36C255"])).is_err());
    }

    #[test]
    fn code_list_reads_objects_bare_codes_and_flag_maps() {
        let mixed = row(json!({"c": [{"code": "2X", "description": "For Profit"}, "A6", null]}));
        assert_eq!(codes(&mixed), vec!["2X", "A6"]);
        assert_eq!(
            mixed.c.as_deref().and_then(|c| c[0].description.as_deref()),
            Some("For Profit")
        );
        let flags = row(json!({"c": {"2X": true, "A6": false, "XS": "Y", "QZ": null}}));
        assert_eq!(codes(&flags), vec!["2X", "XS"]);
        assert!(fails(json!({"c": "2X"})));
    }

    #[test]
    fn code_list_flags_read_like_boolean() {
        let flags =
            row(json!({"c": {"23": "N", "27": 0, "2R": "false", "8W": " ", "A2": 1, "QF": "yes"}}));
        assert_eq!(codes(&flags), vec!["A2", "QF"]);
        assert!(fails(json!({"c": {"2X": "maybe"}})));
        assert!(fails(json!({"c": {"2X": 2}})));
        assert!(fails(json!({"c": {"2X": {"set": true}}})));
    }

    #[derive(Debug, Deserialize)]
    struct Dates {
        #[serde(default, deserialize_with = "date")]
        d: Option<NaiveDate>,
        #[serde(default, deserialize_with = "datetime")]
        t: Option<DateTime<Utc>>,
    }

    fn dates(v: Value) -> Result<Dates, serde_json::Error> {
        serde_json::from_value(v)
    }

    fn utc(text: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(text)
            .expect("rfc3339")
            .with_timezone(&Utc)
    }

    #[test]
    fn date_reads_iso_and_compact_forms() {
        let want = NaiveDate::from_ymd_opt(1998, 7, 1);
        assert_eq!(dates(json!({"d": "1998-07-01"})).expect("iso").d, want);
        assert_eq!(dates(json!({"d": "19980701"})).expect("compact").d, want);
        assert_eq!(dates(json!({"d": " "})).expect("blank").d, None);
        assert_eq!(dates(json!({"d": null})).expect("null").d, None);
    }

    #[test]
    fn date_fails_on_anything_else() {
        for bad in [
            json!("1998-07-01T00:00:00Z"),
            json!("19981301"),
            json!("July 1"),
            json!(19_980_701),
        ] {
            assert!(dates(json!({ "d": bad })).is_err(), "{bad}");
        }
    }

    #[test]
    fn datetime_reads_every_offset_form_as_utc() {
        let want = Some(utc("2026-12-09T11:58:28Z"));
        for sent in [
            "2026-12-09T11:58:28Z",
            "2026-12-09T11:58:28+00:00",
            "2026-12-09T06:58:28-05:00",
            "2026-12-09T11:58:28+00",
            "2026-12-09T11:58:28",
            "Wed, 09 Dec 2026 11:58:28 GMT",
        ] {
            assert_eq!(dates(json!({ "t": sent })).expect(sent).t, want, "{sent}");
        }
        for sent in ["2026-12-09T17:28:28+0530", "2026-12-09T06:58:28-0500"] {
            assert_eq!(dates(json!({ "t": sent })).expect(sent).t, want, "{sent}");
        }
        assert_eq!(
            dates(json!({"t": "2026-12-09T02:31:09.085+00"}))
                .expect("fraction")
                .t,
            Some(utc("2026-12-09T02:31:09.085Z"))
        );
        assert_eq!(
            dates(json!({"t": "2026-05-13T15:32:03.770077"}))
                .expect("naive fraction")
                .t,
            Some(utc("2026-05-13T15:32:03.770077Z"))
        );
    }

    #[test]
    fn datetime_fails_on_anything_else() {
        for bad in [json!("2026-12-09"), json!("noon"), json!(1_765_281_508)] {
            assert!(dates(json!({ "t": bad })).is_err(), "{bad}");
        }
    }

    #[test]
    fn dates_and_timestamps_reencode_as_iso_8601() {
        let got = dates(json!({"d": "19980701", "t": "2026-12-09T11:58:28.085"})).expect("decode");
        assert_eq!(
            serde_json::to_value(got.d).expect("date"),
            json!("1998-07-01")
        );
        assert_eq!(
            serde_json::to_value(got.t).expect("timestamp"),
            json!("2026-12-09T11:58:28.085Z")
        );
    }

    #[test]
    fn an_unparseable_date_stays_in_extra() {
        let rec: crate::models::ProtestRecord =
            serde_json::from_value(json!({"filed_date": "not a date"})).expect("decode");
        assert_eq!(rec.filed_date, None);
        assert_eq!(rec.extra.get("filed_date"), Some(&json!("not a date")));
    }

    #[test]
    fn float_map_reads_numbers_and_numeric_strings_and_fails_on_anything_else() {
        #[derive(Debug, Deserialize)]
        struct Held {
            #[serde(default, deserialize_with = "float_map")]
            m: Option<HashMap<String, f64>>,
        }
        let held = |v: Value| serde_json::from_value::<Held>(json!({ "m": v }));
        let got = held(json!({"fy2025_contribution": 12, "fy2025_internal_funding": "1250.75"}))
            .expect("decode")
            .m
            .expect("map");
        assert_eq!(got.get("fy2025_contribution"), Some(&12.0));
        assert_eq!(got.get("fy2025_internal_funding"), Some(&1250.75));
        assert!(held(json!({"fy2025_contribution": null})).is_err());
        assert!(held(json!({"fy2025_contribution": "n/a"})).is_err());
        assert!(held(json!([1.0])).is_err());
    }

    #[test]
    fn a_flag_map_with_an_unreadable_flag_stays_in_extra() {
        let sent = json!({"2X": true, "A6": "maybe"});
        let rec: crate::models::EntityRecord =
            serde_json::from_value(json!({ "business_types": sent })).expect("decode");
        assert_eq!(rec.business_types, None);
        assert_eq!(rec.extra.get("business_types"), Some(&sent));
    }
}
