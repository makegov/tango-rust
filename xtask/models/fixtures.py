"""Build `crates/tango/tests/fixtures/records.json` and `crates/tango/tests/records.rs`, the decode tests for every generated record.

A record's `sent` row is what the API sends: it walks the contract's shape tree for the resource, plus `spec.UNLISTED_FIELDS`, and each leaf gets a value of the kind the API sends for it, from the first source that names one: `inputs/observed-types.json` (what prod sent on that path, else on that record field anywhere), the spec's type override, the Django field type behind the leaf (on this path, or on the record's own resource when it is nested), the data dictionary, `spec.WIRE_KINDS`, else text.
A leaf prod sends as JSON text holding an object (`json_object` in the pin) goes out as that text, with the object's keys from the pin, and a data-keyed map as a map of the kind prod sends.
It reads a record's field type only to pick which string of the kind prod sends a leaf gets (`"12"` for a count prod sends as digits, `"Y"` for a flag it sends as text), so a record whose type disagrees with what those sources say the API sends fails its test.
The `decoded` row is what the record re-encodes to: `sent` with the lenient decoders' normalizations applied (a number in a text field comes back as text, a bare leaf as its object, an integer in an amount as a float, a compact date as `YYYY-MM-DD`, a timestamp as UTC with `Z`, a null as an absent key).
"""

import copy
import datetime
import json
import math
import os
import re

import observed
import spec

UUID = "4c3a9f1e-6b2d-4f0a-9c1e-2d7b8a5e3f10"

# Override types that name a record with no shape subtree in the contract: a payload of that record as the API sends it.
WIRE_OBJECTS = {
    "CodeDescription": {"code": "A", "description": "Sample description"},
    "OrganizationOfficePayload": {
        "organization_id": UUID,
        "office_code": "36C255",
        "office_name": "NETWORK CONTRACT OFFICE 15",
        "agency_code": "3600",
        "agency_name": "VETERANS AFFAIRS, DEPARTMENT OF",
        "department_code": "036",
        "department_name": "VETERANS AFFAIRS, DEPARTMENT OF",
    },
    "AssistanceRecipientOwner": {"uei": "OWNER1UEI000", "duns": "080037478", "legal_business_name": "OWNER HOLDINGS", "legal_business_name_raw": "Owner Holdings"},
    "BudgetSourceAnomaly": {
        "code": "contract_exceeds_obligations",
        "field": "contract_obligated",
        "bound_field": "obligated_total",
        "action": "capped",
        "reported_value": 73470455401.8,
        "served_value": 4748670061.77,
        "likely_cause": "unit error",
        "affected_fields": ["contract_obligated", "contract_share_of_obligated_capped"],
        "message": "reported contracts exceed obligations",
        "source": {
            "dataset": "file_c",
            "fiscal_year": 2025,
            "rows": [{"fiscal_period": 6, "piid": "P1", "tas": "020-2025/2025-4159", "reporting_agency_id": "020", "transaction_obligated_amount": 68721785340.03, "file_c_source": "award_financial"}],
        },
    },
}

SHAPE_TYPE_KINDS = {
    "str": "str", "date": "date", "datetime": "datetime", "int": "int", "float": "float", "bool": "bool",
    "json": "json", "fk:str": "str", "fk:int": "int", "list<str>": "list_str", "list<date>": "list_str",
}
DD_KINDS = {
    "string": "str", "string or null": "str", "uuid": "str", "url": "str", "text": "str", "date": "date", "datetime": "datetime",
    "integer": "int", "number": "float", "decimal": "float", "float": "float", "boolean": "bool", "boolean or null": "bool",
    "object": "json", "array of strings": "list_str", "array of string": "list_str",
}


def text_value(name):
    if name == "uei" or name.endswith("_uei"):
        return "ZQGGHJH74DW7"
    if name in ("uuid", "organization_id") or name.endswith("_uuid"):
        return UUID
    if name == "code" or name.endswith("_code"):
        return "097"
    if name in ("url", "link") or name.endswith(("_url", "_link")):
        return f"https://www.example.gov/{name}"
    if name.endswith("_date") or name == "date":
        return "2024-03-31"
    if name == "email" or name.endswith("_email"):
        return "contracting.officer@agency.gov"
    if name == "phone" or name.endswith("_phone"):
        return "202-555-0143"
    return "Sample " + name.replace("_", " ")


def scalar_value(kind, name):
    if kind == "str":
        return text_value(name)
    if kind == "date":
        return "2024-03-31"
    if kind == "datetime":
        return "2024-03-31T14:05:09+00:00"
    if kind == "int":
        return 2024 if "year" in name else 12
    if kind == "float":
        return 1250.75
    if kind == "bool":
        return True
    if kind == "json":
        return {"source_key": "source value"}
    if kind == "list_str":
        return ["541511", "541512"] if "code" in name or "naics" in name else ["First", "Second"]
    if kind == "list_json":
        return [{"source_key": "source value"}]
    if kind == "map_int":
        return {"open": 12, "closed": 3}
    if kind == "map_float":
        return {"fy2025_contribution": 1250.75, "fy2025_internal_funding": 12}
    if kind == "digits":
        return "12"
    if kind == "whole_float":
        return 12.0
    if kind == "decimal":
        return "1250.75"
    if kind == "compact_date":
        return "20240331"
    if kind == "naive_datetime":
        return "2024-03-31T14:05:09"
    if kind == "flag_text":
        return "Y"
    raise ValueError(f"{name}: no sample for kind {kind}")


class Builder:
    def __init__(self, gen):
        self.gen = gen
        self.models = gen.MODELS
        self.examples = {}
        self.mismatches = []
        self.top_resources = {top: resource for top, resource, _ in spec.TOPS}

    def observed_path(self, top, path):
        """`path` as `observed-types.json` writes it, with `[]` after each list, or None where it leaves the generated records."""
        out, mname = [], top
        for seg in path[:-1]:
            m = self.models.get(mname)
            f = m.fields.get(seg) if m else None
            if f is None:
                return None
            target = f.scalar[5:] if f.kind == "scalar" and f.scalar.startswith("rust:") else None
            many = f.kind == "list" or bool(target and target.startswith("Vec<"))
            out.append(seg + ("[]" if many else ""))
            mname = f.model if f.kind in ("object", "list") else (re.sub(r"^Vec<(\w+)>$", r"\1", target) if target else None)
        return ".".join(out + [path[-1]])

    def seen(self, top, mname, path):
        """What prod sent for a leaf: on this exact path of the record's own route, else on this record field anywhere."""
        resource = self.top_resources.get(top)
        dotted = self.observed_path(top, path)
        info = observed.RESOURCES.get(resource, {}).get(dotted) if dotted else None
        if info is not None:
            exact = observed.Seen()
            exact.add(resource, dotted, info)
            return exact
        return self.gen.SEEN.get((mname, path[-1]))

    def observed_kind(self, top, mname, path):
        """The kind of value prod sent for a scalar leaf, or None where it sent only nulls, a structure, or plain text."""
        seen = self.seen(top, mname, path)
        if seen is None or not seen.types or not seen.types <= observed.SCALAR_TYPES:
            return None
        field = self.models[mname].fields.get(path[-1]) if mname in self.models else None
        kind = field.scalar if field is not None and field.kind == "scalar" else None
        types = seen.types
        if "number" in types:
            return "whole_float" if seen.all_whole else "float"
        if "integer" in types:
            return "int"
        if types == {"boolean"}:
            return "bool"
        if kind == "bool":
            return "flag_text"
        if seen.kinds and seen.kinds <= {"digits"} and kind in ("int", "float"):
            return "digits"
        if seen.kinds and seen.kinds <= {"digits", "decimal"} and kind == "float":
            return "decimal"
        if seen.kinds == {"compact_date"}:
            return "compact_date"
        if seen.kinds and seen.kinds <= {"date", "compact_date"}:
            return "date"
        if seen.kinds == {"datetime"}:
            return "naive_datetime" if seen.tz == {"naive"} else "datetime"
        return None

    def wire_kind(self, top, mname, path, items):
        """The kind of value the API sends for a leaf, from the sources the module docstring lists in order."""
        name = path[-1]
        sent = self.observed_kind(top, mname, path)
        if sent is not None:
            return sent
        for key in ((mname, name), (top, ".".join(path))):
            if key in spec.TYPES:
                return spec.TYPES[key]
        it = items.get(tuple(path))
        if not (it and it.get("type") in SHAPE_TYPE_KINDS) and mname in self.top_resources:
            it = self.gen.shape_items(self.top_resources[mname]).get((name,))
        row = self.gen.dd_lookup(mname, name)
        dd_kind = row[2].strip().lower() if row else ""
        if it and it.get("type") in SHAPE_TYPE_KINDS:
            kind = SHAPE_TYPE_KINDS[it["type"]]
            return "list_json" if kind == "json" and dd_kind.startswith("array") else kind
        for djm in spec.HINT_MODELS.get(mname, []):
            t = self.gen.DJANGO_FIELDS.get(djm, {}).get(spec.HINT_ALIASES.get((mname, name), name))
            if t in SHAPE_TYPE_KINDS:
                return SHAPE_TYPE_KINDS[t]
        if dd_kind in DD_KINDS:
            return DD_KINDS[dd_kind]
        return spec.WIRE_KINDS.get((mname, name), "str")

    def typed_value(self, kind, name):
        if kind.startswith("expand:"):
            return self.expand_payload(kind[len("expand:"):])
        if not kind.startswith("rust:"):
            return scalar_value(kind, name)
        target = kind[5:]
        m = re.fullmatch(r"Vec<(\w+)>", target)
        if m:
            return [self.record_value(m.group(1))]
        return self.record_value(target)

    def expand_payload(self, where):
        """The payload of the expand at `<resource>.<path>`, for a leaf that sends it whole."""
        resource, dotted = where.split(".", 1)
        path = dotted.split(".")
        top = next(t for t, r, _ in spec.TOPS if r == resource)
        tree, mname = self.gen.CONTRACT[resource]["runtime"]["shape"], top
        for i, e in enumerate(path):
            sub = tree["expands"][e]
            child_fields = [x for x in sub["fields"] if x != "*"] + list(sub["expands"])
            mname, tree = self.gen.nested_name(top, mname, path[: i + 1], child_fields), sub
        items = self.gen.shape_items(resource)
        child = self.sent(top, tree, mname, path, items)
        kind = spec.KINDS.get((top, dotted)) or spec.KINDS.get(("*", path[-1]))
        return [child] if kind == "list" or items.get(tuple(path), {}).get("many") is True else child

    def record_value(self, name):
        """A payload of `name` as the API sends it: its wire object, a leaf record's fields at the kinds prod sends, or a full row's payload of a shaped record."""
        if name in WIRE_OBJECTS:
            return copy.deepcopy(WIRE_OBJECTS[name])
        if name in spec.LEAF_RECORDS:
            fields = spec.LEAF_RECORDS[name]["fields"]
            return {f: self.typed_value(self.observed_kind(None, name, [f]) or kind, f) for f, kind in fields.items()}
        if name in self.examples:
            return copy.deepcopy(self.examples[name][0])
        raise SystemExit(f"no payload of {name} to send")

    def sent(self, top, tree, mname, path, items):
        row = {}
        unlisted = [f for (m, f) in spec.UNLISTED_FIELDS if m == mname]
        for f in [*tree["fields"], *unlisted]:
            if f == "*" or f in tree["expands"]:
                continue
            row[f] = self.typed_value(self.wire_kind(top, mname, path + [f], items), f)
            if (mname, f) in self.gen.JSON_TEXT:
                payload = row[f]
                row[f] = json.dumps({k: payload.get(k) for k in self.gen.JSON_TEXT[(mname, f)]})
        for e, sub in tree["expands"].items():
            epath = path + [e]
            field = self.models[mname].fields.get(e) if mname in self.models else None
            if field is not None and field.kind == "scalar" and field.scalar.startswith("map_"):
                # An expand keyed by data is a map: it sends the values the pin types, not the keys the contract lists.
                row[e] = scalar_value(field.scalar, e)
                continue
            child_fields = [x for x in sub["fields"] if x != "*"] + list(sub["expands"])
            it = items.get(tuple(epath), {})
            kind = spec.KINDS.get((top, ".".join(epath))) or spec.KINDS.get((mname, e)) or spec.KINDS.get(("*", e))
            if kind is None:
                kind = "list" if it.get("many") is True else "object"
            if child_fields:
                child = self.sent(top, sub, self.gen.nested_name(top, mname, epath, child_fields), epath, items)
            else:
                child = {"source_key": "source value"}
            row[e] = [child] if kind == "list" else child
        return row

    def bare_leaf(self, mname, name, expanded, path):
        """The scalar the API sends for an expand named without parentheses, or None when it sends the object."""
        field = self.models[mname].fields[name]
        target = "description" if (mname, name) in spec.DESCRIPTION_LEAVES else spec.SCALAR_FIELD.get(field.model)
        if target is None or not isinstance(expanded, dict):
            return None
        leaf_type = next((i["type"] for i in self.gen.SHAPE_TYPES[self.resource] if i["kind"] == "leaf" and tuple(i["path"]) == tuple(path)), None)
        if leaf_type in ("str", "int", "fk:str", "fk:int") or (mname, name) in spec.LEAF_SCALAR:
            value = expanded.get(target, text_value(target))
            return int(value) if leaf_type in ("int", "fk:int") and str(value).isdigit() else value
        return None

    def text_as_objects(self, mname, row):
        """`row` with its JSON-text leaves as objects: a bare expand in a default shape renders them that way."""
        if not isinstance(row, dict) or not any((mname, k) in self.gen.JSON_TEXT for k in row):
            return row
        out = dict(row)
        for k in out:
            if (mname, k) in self.gen.JSON_TEXT:
                out[k] = self.typed_value(spec.TYPES[(mname, k)], k)
        return out

    def project(self, mname, shape, sent, path):
        row = {}
        for item in split_top(shape):
            m = re.fullmatch(r"(\w+)(?:::\w+)?\((.*)\)", item)
            name = m.group(1) if m else item
            if name not in sent:
                raise SystemExit(f"default shape names {mname}.{name}, which the contract's shape tree lacks")
            value = sent[name]
            field = self.models.get(mname).fields.get(name) if mname in self.models else None
            if m and m.group(2).strip() != "*" and field is not None and field.kind in ("object", "list"):
                if isinstance(value, list):
                    value = [self.project(field.model, m.group(2), v, path + [name]) for v in value]
                else:
                    value = self.project(field.model, m.group(2), value, path + [name])
            elif not m and field is not None and field.kind == "object":
                bare = self.bare_leaf(mname, name, value, path + [name])
                if bare is not None:
                    value = bare
                else:
                    value = self.text_as_objects(field.model, value)
            row[name] = value
        return row

    def normalize(self, mname, sent):
        if mname not in self.models:
            return copy.deepcopy(sent)
        out = {}
        for key, value in sent.items():
            field = self.models[mname].fields.get(key)
            if (mname, key) in self.gen.JSON_TEXT and isinstance(value, str):
                value = json.loads(value)
            try:
                decoded = copy.deepcopy(value) if field is None else self.normalize_field(mname, field, value)
            except ValueError as e:
                self.mismatches.append(f"{mname}.{key}: {e}")
                continue
            if decoded is not None:
                out[key] = decoded
        self.examples.setdefault(mname, (sent, out))
        return out

    def normalize_field(self, owner, f, value):
        """The field's re-encoded value, or `ValueError` where its decoder rejects `value` and the record would keep it in `extra`."""
        if value is None:
            return None
        if f.kind == "scalar" and not f.scalar.startswith("rust:"):
            return normalize_scalar(f.scalar, value)
        if f.kind == "scalar":
            target = f.scalar[5:]
            m = re.fullmatch(r"Vec<(\w+)>", target)
            if m:
                return [self.normalize(m.group(1), expect_object(v)) for v in expect_list(value)]
            if target in spec.SCALAR_FIELD and is_scalar(value):
                return {spec.SCALAR_FIELD[target]: text(value)}
            return self.normalize(target, expect_object(value))
        if f.model == "Value":
            return copy.deepcopy(value)
        scalar_target = spec.SCALAR_FIELD.get(f.model, "code")
        if f.kind == "object":
            if f.leaf_scalar and is_scalar(value):
                return {"description" if (owner, f.name) in spec.DESCRIPTION_LEAVES else scalar_target: text(value)}
            return self.normalize(f.model, expect_object(value))
        if f.code_list and isinstance(value, dict):
            return [{scalar_target: code} for code, set_flag in value.items() if flag_is_set(set_flag)]
        out = []
        for v in expect_list(value):
            if v is None and f.code_list:
                continue
            out.append({scalar_target: text(v)} if f.code_list and is_scalar(v) else self.normalize(f.model, expect_object(v)))
        return out


def is_scalar(value):
    return isinstance(value, (str, int, float, bool))


def expect_object(value):
    if not isinstance(value, dict):
        raise ValueError(f"expected an object, got {value!r}")
    return value


def expect_list(value):
    if not isinstance(value, list):
        raise ValueError(f"expected a list, got {value!r}")
    return value


def text(value):
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, float):
        return repr(value)
    return str(value)


def whole(value):
    if isinstance(value, bool):
        raise ValueError(f"not a whole number: {value!r}")
    if isinstance(value, int):
        return value
    if isinstance(value, float) and value.is_integer():
        return int(value)
    if isinstance(value, str):
        t = value.strip()
        if not t:
            return None
        try:
            return int(t)
        except ValueError:
            return whole(float(t))
    raise ValueError(f"not a whole number: {value!r}")


def number(value):
    if isinstance(value, (int, float)) and not isinstance(value, bool):
        return float(value)
    if isinstance(value, str) and value.strip():
        f = float(value.strip())
        if math.isfinite(f):
            return f
    raise ValueError(f"not a number: {value!r}")


FLAG_STRINGS = {"true": True, "t": True, "y": True, "yes": True, "1": True, "false": False, "f": False, "n": False, "no": False, "0": False}


def flag(value):
    if isinstance(value, bool):
        return value
    if isinstance(value, int) and value in (0, 1):
        return bool(value)
    if isinstance(value, str) and value.strip().lower() in FLAG_STRINGS:
        return FLAG_STRINGS[value.strip().lower()]
    raise ValueError(f"not a flag: {value!r}")


def flag_is_set(value):
    return value is not None and flag(value)


def iso_date(value):
    """A date as `chrono::NaiveDate` re-encodes it: `YYYY-MM-DD`, from that or the compact `YYYYMMDD`."""
    if not isinstance(value, str):
        raise ValueError(f"not a date: {value!r}")
    t = value.strip()
    m = re.fullmatch(r"(\d{4})-?(\d{2})-?(\d{2})", t)
    if not m or ("-" in t) != (len(t) == 10):
        raise ValueError(f"not a date: {value!r}")
    return datetime.date(*map(int, m.groups())).isoformat()


def utc_timestamp(value):
    """A timestamp as `chrono::DateTime<Utc>` re-encodes it: UTC, with `Z`, and the fraction only when it is non-zero, in 3, 6, or 9 digits."""
    if not isinstance(value, str):
        raise ValueError(f"not a timestamp: {value!r}")
    t = value.strip().replace("Z", "+00:00")
    if "T" not in t:
        raise ValueError(f"not a timestamp: {value!r}")
    t = re.sub(r"([+-]\d{2})$", r"\1:00", t)
    try:
        parsed = datetime.datetime.fromisoformat(t)
    except ValueError:
        raise ValueError(f"not a timestamp: {value!r}") from None
    if parsed.tzinfo is not None:
        parsed = parsed.astimezone(datetime.timezone.utc).replace(tzinfo=None)
    micros = parsed.microsecond
    fraction = "" if micros == 0 else f".{micros // 1000:03d}" if micros % 1000 == 0 else f".{micros:06d}"
    return parsed.replace(microsecond=0).isoformat() + fraction + "Z"


def normalize_scalar(kind, value):
    if kind == "str":
        return text(value)
    if kind == "date":
        return iso_date(value)
    if kind == "datetime":
        return utc_timestamp(value)
    if kind == "int":
        return whole(value)
    if kind == "float":
        return number(value)
    if kind == "bool":
        return flag(value)
    if kind == "list_str":
        return [text(v) for v in value if v is not None]
    if kind == "map_float":
        return {k: number(v) for k, v in value.items()}
    return copy.deepcopy(value)


def split_top(shape):
    out, depth, cur = [], 0, ""
    for ch in shape:
        if ch == "," and depth == 0:
            out.append(cur)
            cur = ""
            continue
        depth += ch == "("
        depth -= ch == ")"
        cur += ch
    if cur:
        out.append(cur)
    return [x.strip() for x in out if x.strip()]


def snake(name):
    s = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", name)
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", s)
    return s.lower()


TEST_HEADER = '''//! Decode tests for every generated record, against rows built from the API's shape contract for its resource (`fixtures/records.json`).
//!
//! Each row comes in two forms: `sent`, what the API sends, with each leaf's value of the kind the API sends for it; and `decoded`, what the record re-encodes to once the lenient decoders have normalized it (a number in a text field comes back as text, a bare leaf as its object, an integer in an amount as a float, a compact date as `YYYY-MM-DD`, a timestamp as UTC with `Z`, a null as an absent key).
//! A top-level record has a `full` row (every field and expand of the contract's shape tree) and a `default` row (the resource's server default shape); a nested record's row is the first payload of it in a `full` row, and an unshaped route's record has one row of every field it types.
//!
//! Generated by `cargo xtask models` from `xtask/models/`; edit the generator, not this file.

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::OnceLock;

fn fixtures() -> &'static Value {
    static FIXTURES: OnceLock<Value> = OnceLock::new();
    FIXTURES.get_or_init(|| {
        serde_json::from_str(include_str!("fixtures/records.json")).expect("fixtures parse")
    })
}

fn row(model: &str, which: &str, form: &str) -> Value {
    let row = fixtures()[model][which][form].clone();
    assert!(row.is_object(), "no {which} {form} row for {model}");
    row
}

trait Extra {
    fn extra(&self) -> &HashMap<String, Value>;
}

fn decode<T: DeserializeOwned>(model: &str, row: Value) -> T {
    serde_json::from_value(row).unwrap_or_else(|e| panic!("{model}: {e}"))
}

fn sent_row_decodes_typed_and_reencodes_normalized<T: DeserializeOwned + Serialize + Extra>(
    model: &str,
    which: &str,
) {
    let rec: T = decode(model, row(model, which, "sent"));
    assert!(
        rec.extra().is_empty(),
        "{model} left {which} keys untyped: {:?}",
        rec.extra().keys().collect::<Vec<_>>()
    );
    assert_eq!(
        serde_json::to_value(&rec).expect("encode"),
        row(model, which, "decoded"),
        "{model} {which}"
    );
}

fn unknown_key_lands_in_extra<T: DeserializeOwned + Serialize + Extra>(model: &str) {
    let mut row = row(model, "default", "sent");
    let unknown = json!({"nested": [1, 2], "flag": true});
    row["zz_not_in_the_contract"] = unknown.clone();
    let rec: T = decode(model, row);
    assert_eq!(rec.extra().get("zz_not_in_the_contract"), Some(&unknown), "{model}");
    assert_eq!(
        serde_json::to_value(&rec).expect("encode")["zz_not_in_the_contract"],
        unknown,
        "{model}"
    );
}

fn mistyped_values_land_in_extra<T: DeserializeOwned + Serialize + Extra>(model: &str) {
    let full = row(model, "full", "sent");
    let wrong = json!([[1]]);
    for key in full.as_object().expect("object").keys() {
        let mut row = full.clone();
        row[key] = wrong.clone();
        let rec: T = decode(model, row);
        let typed = serde_json::to_value(&rec).expect("encode")[key] == wrong;
        assert!(
            typed || rec.extra().get(key) == Some(&wrong),
            "{model}.{key} dropped a mistyped value"
        );
        assert!(
            rec.extra().keys().all(|k| k == key),
            "{model}.{key} pushed other keys into extra: {:?}",
            rec.extra().keys().collect::<Vec<_>>()
        );
    }
}

macro_rules! records {
    ($($module:ident: $ty:ident),* $(,)?) => {$(
        impl Extra for tango::models::$ty {
            fn extra(&self) -> &HashMap<String, Value> {
                &self.extra
            }
        }

        mod $module {
            #[test]
            fn full_row_decodes_typed_and_reencodes_normalized() {
                super::sent_row_decodes_typed_and_reencodes_normalized::<tango::models::$ty>(stringify!($ty), "full");
            }

            #[test]
            fn mistyped_values_land_in_extra() {
                super::mistyped_values_land_in_extra::<tango::models::$ty>(stringify!($ty));
            }
        }
    )*};
}

macro_rules! top_records {
    ($($module:ident: $ty:ident),* $(,)?) => {$(
        impl Extra for tango::models::$ty {
            fn extra(&self) -> &HashMap<String, Value> {
                &self.extra
            }
        }

        mod $module {
            #[test]
            fn full_row_decodes_typed_and_reencodes_normalized() {
                super::sent_row_decodes_typed_and_reencodes_normalized::<tango::models::$ty>(stringify!($ty), "full");
            }

            #[test]
            fn default_row_decodes_typed_and_reencodes_normalized() {
                super::sent_row_decodes_typed_and_reencodes_normalized::<tango::models::$ty>(stringify!($ty), "default");
            }

            #[test]
            fn mistyped_values_land_in_extra() {
                super::mistyped_values_land_in_extra::<tango::models::$ty>(stringify!($ty));
            }

            #[test]
            fn unknown_key_lands_in_extra() {
                super::unknown_key_lands_in_extra::<tango::models::$ty>(stringify!($ty));
            }
        }
    )*};
}
'''

TEST_FOOTER = '''#[test]
fn every_record_has_a_fixture() {
    let models = fixtures().as_object().expect("object");
    assert!(models.len() >= 100, "only {} fixtures", models.len());
    assert!(models.contains_key("ContractRecord"));
    assert!(models.contains_key("OrganizationOfficePayload"));
}
'''

AWARDEE_DEFAULT_SHAPE = "uuid,key,piid,award_date,title,order_count,idv_obligations,idv_contracts_value,recipient(display_name,uei)"


def write(root, gen):
    builder = Builder(gen)
    tops = [(top, resource, gen.CONTRACT[resource]["runtime"]["shape"], gen.DEFAULT_SHAPES[resource]) for top, resource, _ in spec.TOPS]
    tops.append(("VehicleAwardeeRecord", "idvs", gen.awardee_tree(), AWARDEE_DEFAULT_SHAPE))

    fixtures = {}
    for top, resource, tree, default_shape in tops:
        builder.resource = resource
        items = gen.shape_items(resource)
        sent = builder.sent(top, tree, top, [], items)
        default = builder.project(top, default_shape, sent, [])
        fixtures[top] = {
            "full": {"sent": sent, "decoded": builder.normalize(top, sent)},
            "default": {"sent": default, "decoded": builder.normalize(top, default)},
        }
    for name in spec.ROUTE_RECORDS:
        sent = builder.record_value(name)
        fixtures[name] = {"full": {"sent": sent, "decoded": builder.normalize(name, sent)}}
    if builder.mismatches:
        raise SystemExit("records whose field type rejects what the API sends:\n" + "\n".join(sorted(set(builder.mismatches))))
    nested = [name for name in gen.MODELS if name not in fixtures]
    missing = [name for name in nested if name not in builder.examples]
    if missing:
        raise SystemExit(f"no payload of {missing} in any full row")
    for name in nested:
        sent, decoded = builder.examples[name]
        fixtures[name] = {"full": {"sent": sent, "decoded": decoded}}

    tests_dir = os.path.join(root, "crates", "tango", "tests")
    fixtures_path = os.path.join(tests_dir, "fixtures", "records.json")
    os.makedirs(os.path.dirname(fixtures_path), exist_ok=True)
    with open(fixtures_path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(fixtures, f, indent=1, sort_keys=True, ensure_ascii=False)
        f.write("\n")

    top_names = [top for top, *_ in tops]
    lines = [TEST_HEADER, "top_records! {"]
    lines += [f"    {snake(m)}: {m}," for m in top_names]
    lines += ["}", "", "records! {"]
    lines += [f"    {snake(m)}: {m}," for m in [*spec.ROUTE_RECORDS, *nested]]
    lines += ["}", "", TEST_FOOTER]
    tests_path = os.path.join(tests_dir, "records.rs")
    with open(tests_path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines))
    return [fixtures_path, tests_path]
