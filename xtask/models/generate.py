"""Generate the typed records in `crates/tango/src/models/generated/` and their decode-test fixtures from the pinned inputs in `inputs/`.

Run it through `cargo xtask models`, which formats the output with rustfmt; `python3 generate.py <repo root>` writes the same files unformatted.

- `inputs/contract.json`: the API's filter and shape contract (API 5.29.0), whose `runtime.shape` tree per resource is every field and expand a shape can name, and, in a contract that publishes response field types, each field's type (`field_types`) and whether each expand is a list (`many`), which outrank everything below but the spec's overrides.
- `inputs/shape-types.json`: the Django field type behind each shape leaf, and whether each expand is a list, per resource.
- `inputs/django-fields.json`: the Django field types of the models that nested payloads are built from.
- `inputs/default-shapes.json`: each resource's server default list shape.
- `inputs/data-dictionary/`: the public data dictionary pages, which supply field docs.
- `inputs/field-docs.json`: field docs carried over from the hand-written records these replaced.
- `inputs/observed-types.json`: the JSON types prod sends for every path of every sampled route, which settle each field's kind (`observed.py`).
- `spec.py`: record names, files, docs, and the type overrides layered on the inputs.
"""

import json
import os
import re
import sys
from collections import OrderedDict, defaultdict

import observed
import spec

HERE = os.path.dirname(os.path.abspath(__file__))
INPUTS = os.path.join(HERE, "inputs")


def load_json(name):
    with open(os.path.join(INPUTS, name), encoding="utf-8") as f:
        return json.load(f)


CONTRACT = load_json("contract.json")["resources"]
SHAPE_TYPES = load_json("shape-types.json")
DJANGO_FIELDS = load_json("django-fields.json")
DEFAULT_SHAPES = load_json("default-shapes.json")
KEPT_FIELD_DOCS = load_json("field-docs.json")

RUST_KEYWORDS = {
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in",
    "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super",
    "trait", "true", "type", "unsafe", "use", "where", "while", "async", "await", "dyn", "abstract", "become", "box",
    "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "gen",
}


def camel(s):
    return "".join(p[:1].upper() + p[1:] for p in re.split(r"[_\-/ ]+", s) if p)


def parse_data_dictionary(path):
    """Every table row naming a backticked field, as (heading, field, type, description)."""
    out = []
    heading = ""
    header = None
    with open(path, encoding="utf-8") as f:
        for line in f:
            if line.startswith("#"):
                heading = line.strip("# \n")
                header = None
                continue
            if line.startswith("| Field"):
                header = [c.strip().lower() for c in line.strip().strip("|").split("|")]
                continue
            m = re.match(r"^\|\s*`([a-zA-Z0-9_.]+)`[^|]*\|(.*)$", line)
            if not m or header is None:
                continue
            cells = [c.strip() for c in m.group(2).rstrip("\n").rstrip("|").split("|")]
            row = dict(zip(header[1:], cells))
            out.append((heading, m.group(1), row.get("type", ""), row.get("description", "")))
    return out


DD_DIR = os.path.join(INPUTS, "data-dictionary")
DATA_DICTIONARY = {fn: parse_data_dictionary(os.path.join(DD_DIR, fn)) for fn in sorted(os.listdir(DD_DIR))}


def dd_lookup(top, field):
    source = spec.DD_SOURCES.get(top)
    if not source:
        return None
    fn, kw = source
    rows = [r for r in DATA_DICTIONARY.get(fn, []) if r[1] == field]
    if kw:
        rows = [r for r in rows if kw.lower() in r[0].lower()] or rows
    return rows[0] if rows else None


def first_sentence(text):
    text = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", text)
    text = text.replace("**", "").strip()
    text = re.sub(r"\s*(—|-)\s*see below\.?$", ".", text)
    text = re.sub(r"\s*\(see below\)", "", text)
    text = text.replace("<br>", " ").replace("<br/>", " ")
    if not text:
        return ""
    m = re.match(r"(.+?[.!?])(\s|$)", text)
    s = m.group(1) if m else text
    if len(s) > 150:
        s = s[:147].rsplit(" ", 1)[0] + "…"
    if not s.endswith((".", "…", "?", "!")):
        s += "."
    return re.sub(r"\s*(—|-|;)\s*see below\.$", ".", s)


SHAPE_TYPE_KINDS = {
    "str": "str", "date": "date", "datetime": "datetime", "int": "int", "float": "float", "bool": "bool",
    "json": "json", "fk:str": "str", "fk:int": "int", "list<str>": "list_str",
    "list<float>": "list_float", "list<date>": "list_str",
}


# The contract's field type vocabulary, as record kinds; `unknown`, and an array whose elements the generator can't type, leave the field to the other sources.
CONTRACT_KINDS = {
    "string": "str", "uuid": "str", "time": "str", "integer": "int", "number": "float", "decimal": "float",
    "boolean": "bool", "date": "date", "datetime": "datetime", "object": "json", "json": "json",
}
CONTRACT_LIST_KINDS = {
    "string": "list_str", "uuid": "list_str", "time": "list_str", "date": "list_str", "datetime": "list_str",
    "object": "list_json", "json": "list_json",
}


def contract_kind(entry):
    """The record kind for a contract `field_types` entry, or None where the contract doesn't know it (or predates `field_types`)."""
    if not isinstance(entry, dict):
        return None
    if entry.get("type") == "array":
        return CONTRACT_LIST_KINDS.get(entry.get("items"))
    return CONTRACT_KINDS.get(entry.get("type"))


def prefer_contract(contract, fallback):
    """The contract's kind, except where the fallback names more than the contract can: a record (`rust:`), an expand payload, or a list or map the contract only calls JSON."""
    if contract is None or fallback.startswith(("rust:", "expand:")):
        return fallback
    if contract == "json" and fallback in ("list_str", "list_json", "map_int"):
        return fallback
    return contract


def expand_kind(top, mname, epath, node, items):
    """`list` or `object` for the expand at `epath`: the spec where it says, else the contract's `many` where it says, else `shape-types.json`."""
    e = epath[-1]
    kind = spec.KINDS.get((top, ".".join(epath))) or spec.KINDS.get((mname, e)) or spec.KINDS.get(("*", e))
    if kind is not None:
        return kind
    many = node.get("many")
    if isinstance(many, bool):
        return "list" if many else "object"
    return "list" if items.get(tuple(epath), {}).get("many") is True else "object"


def heuristic(name):
    if name.startswith(("is_", "has_")) or name in spec.BOOL_NAMES:
        return "bool"
    if name.endswith(("_date", "_at", "_on")) or name in ("date", "deadline", "response_deadline"):
        return "date"
    if name in spec.INT_NAMES or name.endswith(("_count", "_year", "_length")) or name.startswith(("n_", "number_of_")):
        return "int"
    if name in spec.FLOAT_NAMES or name.endswith(("_amount", "_obligated", "_obligations", "_value", "_pct", "_ratio", "_share")):
        return "float"
    return "str"


def shape_items(resource):
    return {tuple(i["path"]): i for i in SHAPE_TYPES[resource]}


class Field:
    def __init__(self, name):
        self.name = name
        self.kind = None  # scalar | object | list
        self.scalar = None
        self.model = None
        self.leaf_scalar = False  # the bare leaf sends a scalar (a code or an id) where the expand sends an object
        self.code_list = False
        self.contract = None  # the kind a contract `field_types` entry gave the field on some path, for the paths whose entry is `unknown`
        self.sources = []


class Model:
    def __init__(self, name):
        self.name = name
        self.fields = OrderedDict()
        self.contributors = []
        self.file = None


MODELS = OrderedDict()


def model(name):
    if name not in MODELS:
        MODELS[name] = Model(name)
    return MODELS[name]


def nested_name(top, parent_model, path, fields):
    dotted = ".".join(path)
    for key in ((top, dotted), (parent_model, path[-1]), ("*", path[-1])):
        if key in spec.NAMES:
            return spec.NAMES[key]
    if set(fields) <= {"code", "description"}:
        return "CodeDescription"
    stem = parent_model[:-6] if parent_model.endswith("Record") else parent_model
    return stem + camel(path[-1])


def resolve_scalar(top, mname, path, items, entry=None):
    """The leaf's kind and its source: a spec override, else the contract's `field_types` entry where it knows the type, else the Django field, the hint model, and the name.

    The overrides stay first because they record decisions the contract can't: a `Y`/`N` column decoded as a flag, a numeric key kept as text, a JSON column's record.
    """
    name = path[-1]
    for k in ((mname, name), (top, ".".join(path))):
        if k in spec.TYPES:
            return spec.TYPES[k], "override"
    fallback = resolve_guessed(mname, path, items)
    contract = contract_kind(entry)
    if contract is not None and prefer_contract(contract, fallback[0]) == contract:
        return contract, "contract"
    return fallback


def resolve_guessed(mname, path, items):
    name = path[-1]
    it = items.get(tuple(path))
    if it and it.get("type") in SHAPE_TYPE_KINDS:
        return SHAPE_TYPE_KINDS[it["type"]], "intro"
    for djm in spec.HINT_MODELS.get(mname, []):
        t = DJANGO_FIELDS.get(djm, {}).get(spec.HINT_ALIASES.get((mname, name), name))
        if t in SHAPE_TYPE_KINDS:
            return SHAPE_TYPE_KINDS[t], "hint"
    return heuristic(name), "heuristic"


RANK = {"override": 4, "contract": 3, "intro": 2, "hint": 1, "heuristic": 0}


def walk(top, resource, tree, mname, path, items):
    m = model(mname)
    m.contributors.append((top, ".".join(path) or "<root>"))
    for f in tree["fields"]:
        if f == "*" or f in tree["expands"]:
            continue
        t, how = resolve_scalar(top, mname, path + [f], items, tree.get("field_types", {}).get(f))
        fld = m.fields.setdefault(f, Field(f))
        if fld.kind not in (None, "scalar"):
            continue
        if fld.scalar and fld.scalar != t and RANK[how] <= RANK[fld.sources[-1][1]]:
            continue
        fld.kind = "scalar"
        fld.scalar = t
        fld.sources.append((top, how))
        if how == "contract":
            fld.contract = t
    for e, sub in tree["expands"].items():
        epath = path + [e]
        child_fields = [x for x in sub["fields"] if x != "*"] + list(sub["expands"])
        cname = nested_name(top, mname, epath, child_fields) if child_fields else "Value"
        kind = expand_kind(top, mname, epath, sub, items)
        fld = m.fields.setdefault(e, Field(e))
        fld.kind = kind
        fld.model = cname
        if e in tree["fields"]:
            leaf_t = None
            for i in SHAPE_TYPES[resource]:
                if i["kind"] == "leaf" and tuple(i["path"]) == tuple(epath):
                    leaf_t = i["type"]
            if (mname, e) in spec.CODE_LIST or ("*", e) in spec.CODE_LIST:
                fld.code_list = True
            elif leaf_t in ("str", "int") or (mname, e) in spec.LEAF_SCALAR or cname in spec.SCALAR_FIELD:
                fld.leaf_scalar = True
        if cname == "Value":
            continue
        walk(top, resource, sub, cname, epath, items)


def awardee_tree():
    """`/api/vehicles/{uuid}/awardees/` has no contract entry: its shape is the IDV shape minus `awards`, plus `orders` and per-awardee rollups."""
    idv = CONTRACT["idvs"]["runtime"]["shape"]
    return {
        "fields": sorted(set(idv["fields"]) | {"uuid", "key", "title", "order_count", "idv_obligations", "idv_contracts_value"}),
        "field_types": idv.get("field_types", {}),
        "expands": {**{k: v for k, v in idv["expands"].items() if k != "awards"}, "orders": CONTRACT["contracts"]["runtime"]["shape"]},
    }


for _top, _resource, _file in spec.TOPS:
    walk(_top, _resource, CONTRACT[_resource]["runtime"]["shape"], _top, [], shape_items(_resource))
walk("VehicleAwardeeRecord", "idvs", awardee_tree(), "VehicleAwardeeRecord", [], shape_items("idvs"))


def add_leaf_records():
    """Records for the objects tango builds under a leaf: the contract names the leaf, `spec.LEAF_RECORDS` its keys."""
    for name, record in spec.LEAF_RECORDS.items():
        m = model(name)
        m.file = record["file"]
        for fname, kind in record["fields"].items():
            fld = m.fields.setdefault(fname, Field(fname))
            fld.kind = "scalar"
            fld.scalar = kind
            fld.sources.append((name, "override"))


add_leaf_records()


def add_unlisted_fields():
    """Leaves the API sends that the contract's shape tree doesn't list (`spec.UNLISTED_FIELDS`)."""
    for (name, fname), kind in spec.UNLISTED_FIELDS.items():
        fld = MODELS[name].fields.setdefault(fname, Field(fname))
        fld.kind = "scalar"
        fld.scalar = kind
        fld.sources.append((name, "override"))


add_unlisted_fields()


def unify_choice_codes():
    """Give each FPDS choice code one type across `spec.CHOICE_CODE_RECORDS`: a text field whose name another of them types `CodeDescription` becomes one, decoding a bare code into `code`."""

    def code_description(f):
        return (f.kind == "object" and f.model == "CodeDescription") or (f.kind == "scalar" and f.scalar == spec.CODE)

    names = {f.name for r in spec.CHOICE_CODE_RECORDS for f in MODELS[r].fields.values() if code_description(f)}
    for r in spec.CHOICE_CODE_RECORDS:
        for f in MODELS[r].fields.values():
            if f.name in names and f.kind == "scalar" and f.scalar == "str":
                f.scalar = spec.CODE
                f.sources.append((r, "override"))


unify_choice_codes()


def apply_observed():
    """Settle every scalar field's kind from what prod sends for it (`observed.py`); stop where a spec override disagrees or a record can't decode what prod sends.

    Where prod sends an object keyed by data (`<map>.*` in the pin), the contract still says which keys exist: each field it names under the map takes the wildcard's type.
    A map the contract names no fields for is upstream JSON, and stays `Value`.
    """
    seen, unmodeled = observed.gather(MODELS)
    problems = [f"prod sends {p}, which no record field models" for p in unmodeled]
    for (name, key), values in list(seen.items()):
        if not key.endswith(".*"):
            continue
        f = MODELS[name].fields[key[:-2]]
        if f.kind == "object" and f.model in MODELS:
            for child in MODELS[f.model].fields.values():
                if child.kind == "scalar":
                    seen.setdefault((f.model, child.name), observed.Seen()).merge(values)
    for name, mm in MODELS.items():
        for f in mm.fields.values():
            if f.kind != "scalar" or f.scalar.startswith("rust:"):
                continue
            try:
                kind = observed.kind_for(name, f.name, f.scalar, seen.get((name, f.name)))
            except observed.Conflict as e:
                problems.append(f"{name}.{f.name}: {e}")
                continue
            if kind == f.scalar:
                continue
            if f.sources[-1][1] == "override":
                problems.append(f"{name}.{f.name}: spec.py types it {f.scalar}, but what prod sends makes it {kind}")
                continue
            f.scalar = kind
            f.sources.append((name, "observed"))
    problems += observed.check_structure(MODELS, seen)
    if problems:
        sys.exit("records that disagree with inputs/observed-types.json:\n" + "\n".join(problems))
    return seen


SEEN = apply_observed()
# Fields prod sends as JSON text holding an object on some rows, with that object's keys.
JSON_TEXT = {key: observed.json_text_keys(s) for key, s in SEEN.items() if s.json_text}


def assign_files():
    for name, mm in MODELS.items():
        mm.file = mm.file or spec.FILES.get(name)
    changed = True
    while changed:
        changed = False
        for name, mm in MODELS.items():
            if mm.file:
                continue
            owners = {MODELS[t].file for t, _ in mm.contributors if MODELS[t].file}
            parents = {pm.file for pm in MODELS.values() if pm.file for f in pm.fields.values() if f.model == name}
            candidates = parents or owners
            if len(candidates) == 1:
                mm.file = candidates.pop()
                changed = True
            elif len(candidates) > 1:
                mm.file = "common.rs"
                changed = True
    orphans = [name for name, mm in MODELS.items() if not mm.file]
    if orphans:
        sys.exit(f"no file for {orphans}: add them to spec.FILES")


assign_files()

FIELD_DOCS = dict(spec.FIELD_DOCS)
for _name, _record in spec.LEAF_RECORDS.items():
    FIELD_DOCS.update({(_name, _field): _doc for _field, _doc in _record.get("docs", {}).items()})
for _key, _doc in KEPT_FIELD_DOCS.items():
    _struct, _field = _key.split(".")
    if _struct in MODELS and _field in MODELS[_struct].fields:
        FIELD_DOCS.setdefault((_struct, _field), _doc)


RUST_SCALAR = {
    "str": ("String", "crate::models::de::string"),
    "date": ("chrono::NaiveDate", "crate::models::de::date"),
    "datetime": ("chrono::DateTime<chrono::Utc>", "crate::models::de::datetime"),
    "int": ("i64", "crate::models::de::int"),
    "float": ("f64", "crate::models::de::float"),
    "bool": ("bool", "crate::models::de::boolean"),
    "json": ("Value", None),
    "list_str": ("Vec<String>", "crate::models::de::string_list"),
    "list_json": ("Vec<Value>", None),
    "map_int": ("HashMap<String, i64>", None),
}

FORMAT_SUFFIX = {"date": "ISO 8601 date", "datetime": "ISO 8601 timestamp, read as UTC when it carries no offset"}

ACRONYMS = [
    ("uei", "UEI"), ("uri", "URI"), ("uuid", "UUID"), ("uii", "UII"), ("url", "URL"), ("id", "ID"), ("piid", "PIID"),
    ("naics", "NAICS"), ("psc", "PSC"), ("cfda", "CFDA"), ("duns", "DUNS"), ("fh", "Federal Hierarchy"), ("cgac", "CGAC"),
    ("idv", "IDV"), ("idc", "IDC"), ("ot", "OT"),
]


def humanize(name):
    s = name.replace("_", " ").strip()
    for word, spelled in ACRONYMS:
        s = re.sub(rf"\b{word}\b", spelled, s)
    return s[:1].upper() + s[1:]


def field_doc(m, f):
    """The field's doc, with a note where prod sends a date or timestamp in a form the doc's ISO 8601 doesn't suggest."""
    doc = base_field_doc(m, f)
    seen = SEEN.get((m.name, f.name))
    if f.kind != "scalar" or seen is None:
        return doc
    if f.scalar == "date" and "compact_date" in seen.kinds:
        doc += " Some rows send it in the compact `YYYYMMDD` form, which decodes the same."
    if f.scalar == "datetime" and seen.tz & {"naive", "mixed"} and "no offset" not in doc:
        doc += " The API sends it with no UTC offset, so it is read as UTC."
    if f.scalar == "datetime" and seen.hours_only:
        doc += " The API sends it with an hours-only offset (`+00`), which decodes the same."
    return doc


def base_field_doc(m, f):
    if (m.name, f.name) in FIELD_DOCS:
        return FIELD_DOCS[(m.name, f.name)]
    row = dd_lookup(m.name, f.name)
    if row and row[3]:
        s = first_sentence(re.sub(r"^Expansion:\s*", "", row[3]))
        if s and not s.lower().startswith("see "):
            return s[:1].upper() + s[1:]
    if f.kind == "object":
        return spec.GENERIC_OBJECT_DOCS.get(f.name, f"The `{f.name}` expand.")
    if f.kind == "list":
        return f"The `{f.name}` expand, one entry per item."
    suffix = FORMAT_SUFFIX.get(f.scalar)
    return f"{humanize(f.name)} ({suffix})." if suffix else f"{humanize(f.name)}."


def rust_ident(name):
    return f"r#{name}" if name in RUST_KEYWORDS else name


def rust_field_name(key):
    """The field for a JSON key: a camelCase key, as SAM.gov's exclusion blocks send them, becomes snake_case and keeps its key through `rename`."""
    return re.sub(r"(?<=[a-z0-9])([A-Z])", lambda m: "_" + m.group(1).lower(), key)


SCALAR_TARGETS = set()


def emit_field(m, f):
    lines = [f"    /// {dl}".rstrip() for dl in field_doc(m, f).split("\n")]
    attrs = ["default"]
    ident = rust_field_name(f.name)
    if ident != f.name:
        attrs.append(f'rename = "{f.name}"')
    if (m.name, f.name) in JSON_TEXT:
        attrs.append('deserialize_with = "crate::models::de::object_or_json_text"')
        ty = f"Option<{f.scalar[5:] if f.kind == 'scalar' else f.model}>"
    elif f.kind == "scalar" and f.scalar.startswith("rust:"):
        ty = f"Option<{f.scalar[5:]}>"
        if f.scalar[5:] in spec.SCALAR_FIELD:
            attrs.append('deserialize_with = "crate::models::de::object_or_scalar"')
            SCALAR_TARGETS.add(f.scalar[5:])
    elif f.kind == "scalar":
        rty, de = RUST_SCALAR[f.scalar]
        if de:
            attrs.append(f'deserialize_with = "{de}"')
        ty = f"Option<{rty}>"
    elif f.kind == "object":
        if (m.name, f.name) in spec.DESCRIPTION_LEAVES:
            attrs.append('deserialize_with = "crate::models::de::object_or_description"')
        elif f.leaf_scalar:
            attrs.append('deserialize_with = "crate::models::de::object_or_scalar"')
            SCALAR_TARGETS.add(f.model)
        ty = f"Option<{f.model}>"
    elif f.kind == "list":
        if f.code_list:
            attrs.append('deserialize_with = "crate::models::de::code_list"')
            SCALAR_TARGETS.add(f.model)
        ty = f"Option<Vec<{f.model}>>"
    else:
        raise ValueError(f"{m.name}.{f.name}: {f.kind}")
    attrs.append('skip_serializing_if = "Option::is_none"')
    lines.append(f"    #[serde({', '.join(attrs)})]")
    lines.append(f"    pub {rust_ident(ident)}: {ty},")
    return lines


def cannot_derive_eq(name, seen=None):
    """Whether the record holds an `f64`, which rules out `Eq`."""
    seen = seen or set()
    if name in seen or name not in MODELS:
        return False
    seen.add(name)
    for f in MODELS[name].fields.values():
        if f.kind == "scalar":
            if f.scalar == "float":
                return True
            if f.scalar.startswith("rust:") and any(cannot_derive_eq(t, seen) for t in re.findall(r"[A-Z]\w+", f.scalar[5:]) if t != "Vec"):
                return True
        elif f.model != "Value" and cannot_derive_eq(f.model, seen):
            return True
    return False


def refs_in(m):
    names = set()
    for f in m.fields.values():
        if f.kind in ("object", "list") and f.model != "Value":
            names.add(f.model)
        if f.kind == "scalar" and f.scalar.startswith("rust:"):
            names.update(re.findall(r"[A-Z][A-Za-z]+", f.scalar[5:]))
    return names - {"Vec", "Value"}


BY_FILE = defaultdict(list)
for _name, _mm in MODELS.items():
    BY_FILE[_mm.file].append(_mm)
FILE_REFS = {fn: set().union(*(refs_in(mm) for mm in ms)) for fn, ms in BY_FILE.items()}


def expand_doc(m):
    top, path = m.contributors[0]
    article = "an" if top[:1] in "AEIOU" else "a"
    same_scope = MODELS[top].file == m.file or top in FILE_REFS.get(m.file, set())
    link = f"[`{top}`]" if same_scope else f"[`{top}`](crate::models::{top})"
    return f"The `{path}` expand on {article} {link}."


def emit_model(m):
    out = []
    doc = spec.MODEL_DOCS.get(m.name) or expand_doc(m)
    out.extend(f"/// {dl}".rstrip() for dl in doc.split("\n"))
    eq = "" if cannot_derive_eq(m.name) else ", Eq"
    out.append(f"#[derive(Debug, Clone, Default, Serialize, ShapedRecord, PartialEq{eq})]")
    out.append(f"pub struct {m.name} {{")
    for f in sorted(m.fields.values(), key=lambda x: x.name):
        out.extend(emit_field(m, f))
        out.append("")
    out.append("    /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.")
    out.append("    #[serde(flatten)]")
    out.append("    pub extra: HashMap<String, Value>,")
    out.append("}")
    return out


GENERATED_NOTICE = "Generated by `cargo xtask models` from `xtask/models/`; edit the generator's inputs, not this file."


def emit_models(fn, ms):
    local = {mm.name for mm in ms}
    imports = sorted(FILE_REFS[fn] - local)
    lines = [f"//! {spec.FILE_DOCS[fn]}", "//!", f"//! {GENERATED_NOTICE}", ""]
    if imports:
        lines.append("use crate::models::{" + ", ".join(imports) + "};")
    lines += ["use serde::Serialize;", "use serde_json::Value;", "use std::collections::HashMap;", "use tango_derive::ShapedRecord;", ""]
    for mm in ms:
        lines.extend(emit_model(mm))
        lines.append("")
    return lines


def emit_scalar_impls(lines, ms):
    """Append the `FromScalar` impls, which need every file's fields emitted first to know which records a bare leaf decodes into."""
    for mm in ms:
        if mm.name in SCALAR_TARGETS:
            target = spec.SCALAR_FIELD.get(mm.name, "code")
            lines += [
                f"impl crate::models::de::FromScalar for {mm.name} {{",
                "    fn from_scalar(value: String) -> Self {",
                f"        Self {{ {target}: Some(value), ..Self::default() }}",
                "    }",
                "}",
                "",
            ]
    return "\n".join(lines).rstrip() + "\n"


def emit_mod():
    lines = ["//! The typed records for every shaped resource, one module per resource family.", "//!", f"//! {GENERATED_NOTICE}", ""]
    modules = sorted(fn[:-3] for fn in BY_FILE)
    lines += [f"pub mod {m};" for m in modules]
    lines.append("")
    for m in modules:
        names = sorted(mm.name for mm in BY_FILE[m + ".rs"])
        lines.append(f"pub use {m}::{{{', '.join(names)}}};")
    return "\n".join(lines) + "\n"


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


def write_models(root):
    out_dir = os.path.join(root, "crates", "tango", "src", "models", "generated")
    if os.path.isdir(out_dir):
        for old in os.listdir(out_dir):
            if old.endswith(".rs"):
                os.remove(os.path.join(out_dir, old))
    bodies = {fn: emit_models(fn, ms) for fn, ms in BY_FILE.items()}
    files = {fn: emit_scalar_impls(bodies[fn], ms) for fn, ms in BY_FILE.items()}
    for fn in sorted(files):
        write(os.path.join(out_dir, fn), files[fn])
    write(os.path.join(out_dir, "mod.rs"), emit_mod())
    return [os.path.join(out_dir, fn) for fn in ["mod.rs"] + sorted(files)]


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: generate.py <repo root>")
    root = os.path.abspath(sys.argv[1])
    import fixtures

    written = write_models(root)
    written += fixtures.write(root, sys.modules[__name__])
    for path in written:
        print(os.path.relpath(path, root))


if __name__ == "__main__":
    main()
