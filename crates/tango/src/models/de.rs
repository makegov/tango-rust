//! Field decoders for the typed records.
//!
//! The API passes many values through as the source data carries them, so a scalar can arrive as another JSON type: a count as `"12"`, a code as `97`.
//!
//! These decoders accept those forms; a value of the wrong kind (an object where a number belongs) fails, and [`shaped_record`] moves it to `extra`.

use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};

/// A shaped record: its `Deserialize` leaves a field `None` and keeps the raw value in `extra` when the key's value doesn't fit the field's type.
///
/// Declare the struct with an `extra` field and no `Deserialize` derive; a private copy derives it from the same `#[serde]` attributes for [`shaped`].
macro_rules! shaped_record {
    (
        $(#[$attr:meta])*
        $vis:vis struct $name:ident {
            $(
                $(#[$field_attr:meta])*
                $field_vis:vis $field:ident: $ty:ty
            ),+ $(,)?
        }
    ) => {
        $(#[$attr])*
        $vis struct $name {
            $(
                $(#[$field_attr])*
                $field_vis $field: $ty,
            )+
        }

        const _: () = {
            #[derive(::serde::Deserialize)]
            struct Fields {
                $(
                    $(#[$field_attr])*
                    $field: $ty,
                )+
            }

            impl<'de> ::serde::Deserialize<'de> for $name {
                #[allow(deprecated)]
                fn deserialize<D>(deserializer: D) -> ::core::result::Result<Self, D::Error>
                where
                    D: ::serde::Deserializer<'de>,
                {
                    let (fields, mismatched) = $crate::models::de::shaped::<D, Fields>(deserializer)?;
                    let mut record = Self {
                        $($field: fields.$field,)+
                    };
                    record.extra.extend(mismatched);
                    Ok(record)
                }
            }
        };
    };
}
pub(crate) use shaped_record;

/// Decode an object with `F`, a [`shaped_record`]'s derived copy, and return beside it the entries whose values don't fit their fields.
///
/// One pass decodes the object; only if it fails does each key decode alone, so a mistyped value moves to the returned map instead of failing it.
pub(crate) fn shaped<'de, D, F>(deserializer: D) -> Result<(F, Map<String, Value>), D::Error>
where
    D: Deserializer<'de>,
    F: DeserializeOwned,
{
    let mut object = Value::Object(Map::deserialize(deserializer)?);
    if let Ok(fields) = F::deserialize(&object) {
        return Ok((fields, Map::new()));
    }
    let mut mismatched = Map::new();
    if let Value::Object(fitting) = &mut object {
        for entry in std::mem::take(fitting) {
            let probe = Value::Object([entry].into_iter().collect());
            let fits = F::deserialize(&probe).is_ok();
            if let Value::Object(entry) = probe {
                if fits {
                    fitting.extend(entry);
                } else {
                    mismatched.extend(entry);
                }
            }
        }
    }
    F::deserialize(object)
        .map(|fields| (fields, mismatched))
        .map_err(D::Error::custom)
}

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

/// A whole number, from a JSON integer, an integral float, or a numeric string.
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn int<'de, D>(deserializer: D) -> Result<Option<i64>, D::Error>
where
    D: Deserializer<'de>,
{
    let parse_float = |f: f64| {
        if f.is_finite() && f.fract().abs() <= 0.0 && f.abs() < 9.0e15 {
            Ok(Some(f as i64))
        } else {
            Err(D::Error::custom(format!(
                "expected a whole number, got {f}"
            )))
        }
    };
    match Option::<Value>::deserialize(deserializer)? {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n)) => match n.as_i64() {
            Some(i) => Ok(Some(i)),
            None => parse_float(n.as_f64().unwrap_or(f64::NAN)),
        },
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                return Ok(None);
            }
            match t.parse::<i64>() {
                Ok(i) => Ok(Some(i)),
                Err(_) => parse_float(t.parse::<f64>().map_err(D::Error::custom)?),
            }
        }
        Some(other) => Err(D::Error::custom(format!(
            "expected a whole number, got {other}"
        ))),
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

/// A boolean, from JSON `true`/`false`, `0`/`1`, or the flag strings source systems use (`"Y"`, `"no"`, `"true"`, …).
pub(crate) fn boolean<'de, D>(deserializer: D) -> Result<Option<bool>, D::Error>
where
    D: Deserializer<'de>,
{
    match Option::<Value>::deserialize(deserializer)? {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(b)),
        Some(Value::Number(n)) => match n.as_i64() {
            Some(0) => Ok(Some(false)),
            Some(1) => Ok(Some(true)),
            _ => Err(D::Error::custom(format!("expected a boolean, got {n}"))),
        },
        Some(Value::String(s)) => match s.trim().to_ascii_lowercase().as_str() {
            "" => Ok(None),
            "true" | "t" | "y" | "yes" | "1" => Ok(Some(true)),
            "false" | "f" | "n" | "no" | "0" => Ok(Some(false)),
            other => Err(D::Error::custom(format!(
                "expected a boolean, got {other:?}"
            ))),
        },
        Some(other) => Err(D::Error::custom(format!("expected a boolean, got {other}"))),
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

/// A list of code records from a normalized expand (`[{code, …}]`) or a raw leaf: a list of bare codes, or a `{code: flag}` map of the codes that apply.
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
        Some(Value::Object(map)) => Ok(Some(
            map.into_iter()
                .filter(|(_, flag)| !matches!(flag, Value::Null | Value::Bool(false)))
                .map(|(code, _)| T::from_scalar(code))
                .collect(),
        )),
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
}
