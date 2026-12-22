"""What prod sends for each record field, from the pinned `inputs/observed-types.json`, and the field kind that follows from it.

`observed-types.json` lists, for every path of every sampled route, the JSON types prod sent (`null` included), how many rows carried a value, and for strings what they looked like (`date`, `compact_date`, `datetime`, `decimal`, `digits`, `json_object`, `other`). It holds types only, no values; `pin.py` copies it in byte for byte from the file the four SDKs share.
A string of `json_object` text has its parsed keys typed as inner paths, and an object keyed by data (fiscal years, RINs, URLs) collapses to one `<map>.*` path typed as the union of its values.

`spec.OBSERVED_ROUTES` names the record a route's rows decode into, and each path walks the records' fields from there, so a field gathers what every route serving it sent.
A concept keeps one kind on every record, decoded leniently from every form prod sends it in:

- A code or identifier is text, even where prod sends it as a number: a number can't carry a leading zero.
- A count, rank, year, or index is a whole number, even where prod sends it as a digit string.
- An amount or ratio is `f64`, whether prod sends a number, a whole number, or a numeric string.
- A flag is a boolean; a field that also sends other values (`"E"`) stays text, since a boolean would drop them.
- A date is a `chrono::NaiveDate`, read from `YYYY-MM-DD` or the compact `YYYYMMDD`; a timestamp is a UTC `chrono::DateTime`, read as UTC when it carries no offset.
- An object prod sometimes sends as JSON text decodes from either form, and each field the contract names inside an object keyed by data takes the type of the map's values.

Where prod sent only nulls, the kind is the one the API's model field gives.
"""

import json
import os
import re

import spec

HERE = os.path.dirname(os.path.abspath(__file__))

with open(os.path.join(HERE, "inputs", "observed-types.json"), encoding="utf-8") as _f:
    RESOURCES = json.load(_f)["resources"]

SCALAR_TYPES = {"string", "integer", "number", "boolean"}


class Seen:
    """What prod sent for one record field, merged across every path and route that reaches it."""

    def __init__(self):
        self.types = set()
        self.kinds = set()
        self.tz = set()
        self.all_whole = True
        self.naive = False
        self.hours_only = False
        self.paths = []

    def add(self, resource, path, info):
        self.types.update(t for t in info["types"] if t != "null")
        kind = info.get("string_kind")
        if kind:
            self.kinds.update(kind if isinstance(kind, list) else [kind])
        if info.get("empty_strings"):
            self.kinds.add("other")
        if info.get("datetime_tz"):
            self.tz.add(info["datetime_tz"])
        if "number" in info["types"] and not info.get("number_all_whole"):
            self.all_whole = False
        self.naive = self.naive or bool(info.get("naive_datetime"))
        self.hours_only = self.hours_only or bool(info.get("hours_only_offset"))
        self.paths.append(f"{resource}:{path}")

    def merge(self, other):
        """Fold in what another `Seen` gathered, as a field named inside a data-keyed map takes the map's values."""
        self.types |= other.types
        self.kinds |= other.kinds
        self.tz |= other.tz
        self.all_whole = self.all_whole and other.all_whole
        self.naive = self.naive or other.naive
        self.hours_only = self.hours_only or other.hours_only
        self.paths += other.paths

    @property
    def json_text(self):
        """Whether prod sends the field, an object, as JSON text on some rows."""
        return "json_object" in self.kinds


class Conflict(Exception):
    pass


def tokens(name):
    return set(name.split("_"))


def is_count(name):
    return name.endswith(("_count", "_counts")) or name.startswith(("n_", "number_of_"))


def is_code(record, name):
    """A code or identifier: a `*_code`, a `*_number` or `*_identifier`, a NAICS, PSC, UEI, or CAGE value, or an agency or department code."""
    if (record, name) in spec.CODES:
        return True
    if is_count(name):
        return False
    if name == "code" or name.endswith(("_code", "_codes", "_number", "_identifier")):
        return True
    if name.split("_")[-1] in ("naics", "psc", "uei", "cage"):
        return True
    return name in ("agency_id", "department_id")


def is_amount(name):
    """An amount or ratio by its name: money, a percentage, or a share."""
    return name in ("obligated", "outlayed") or name.endswith(("_amount", "_obligated", "_outlayed", "_value", "_price", "_pct", "_ratio", "_share")) or "percent" in tokens(name)


def kind_for(record, name, base, seen):
    """The scalar kind of `record.name`: what prod sent (`seen`, or None where it sent only nulls) read through the concept its name gives it, with `base`, the kind the API's model field gives it, breaking ties.

    Raises `Conflict` where no kind decodes every form prod sent.
    """
    if base in ("json", "list_json", "map_int"):
        return base
    if base == "list_str":
        return base
    if is_code(record, name):
        return "str"
    if seen is None or not seen.types:
        return base
    types = seen.types
    if not types <= SCALAR_TYPES:
        raise Conflict(f"prod sends {sorted(types)}, not a scalar")
    if types == {"boolean"}:
        return "bool"
    if types <= {"integer", "number"}:
        if base == "float" or is_amount(name) or ("number" in types and not seen.all_whole):
            return "float"
        return "int"
    if types == {"string"}:
        kinds = seen.kinds
        if base == "bool":
            if (record, name) in spec.FLAG_TEXT:
                return "bool"
            return "str"
        if base == "int":
            if kinds <= {"digits"}:
                return "int"
            raise Conflict(f"a count, but prod sends {sorted(kinds)} strings")
        if base == "float" or is_amount(name):
            if kinds <= {"digits", "decimal"}:
                return "float"
            if base == "float":
                raise Conflict(f"an amount, but prod sends {sorted(kinds)} strings")
        if kinds and kinds <= {"date", "compact_date"}:
            return "date"
        if kinds and kinds <= {"datetime"}:
            return "datetime"
        if base in ("date", "datetime"):
            raise Conflict(f"a {base}, but prod sends {sorted(kinds)} strings, which don't parse as one")
        return "str"
    raise Conflict(f"prod sends {sorted(types)}")


def check_structure(models, seen):
    """Every place prod sends a value a record field's decoder rejects, outside the scalars `kind_for` settles."""
    problems = []
    for (record, key), s in sorted(seen.items()):
        if not s.types or key.endswith(".*"):
            continue
        many = key.endswith("[]")
        f = models[record].fields[key[:-2] if many else key]
        target = f.scalar[5:] if f.kind == "scalar" and f.scalar.startswith("rust:") else None
        if many:
            if f.kind == "list":
                allowed = {"object"} | (SCALAR_TYPES if f.code_list else set())
            elif target and target.startswith("Vec<"):
                allowed = {"object"}
            elif f.kind == "scalar" and f.scalar == "list_str":
                allowed = SCALAR_TYPES
            elif f.kind == "scalar" and f.scalar in ("json", "list_json"):
                continue
            else:
                problems.append(f"{record}.{key}: prod sends a list to a {f.kind} field")
                continue
        elif f.kind == "object":
            bare = f.leaf_scalar or (record, f.name) in spec.DESCRIPTION_LEAVES or s.json_text
            allowed = {"object"} | (SCALAR_TYPES if bare else set())
        elif f.kind == "list":
            allowed = {"array"} | ({"object"} if f.code_list else set())
        elif target:
            if target.startswith("Vec<"):
                allowed = {"array"}
            else:
                bare = target in spec.SCALAR_FIELD or s.json_text
                allowed = {"object"} | (SCALAR_TYPES if bare else set())
        elif f.scalar in ("list_str", "list_json"):
            allowed = {"array"}
        elif f.scalar == "map_int":
            allowed = {"object"}
        else:
            continue
        if not s.types <= allowed:
            problems.append(f"{record}.{key}: prod sends {sorted(s.types)}, which the field's decoder rejects ({', '.join(s.paths[:2])})")
    return problems


def resolve(models, record, field):
    """The record a field's value decodes into, or None where it is a scalar or upstream JSON the SDK doesn't model."""
    f = models[record].fields[field]
    if f.kind in ("object", "list"):
        return None if f.model == "Value" else f.model
    if f.kind == "scalar" and f.scalar.startswith("rust:"):
        names = re.findall(r"[A-Z]\w+", f.scalar[5:])
        names = [n for n in names if n != "Vec"]
        return names[0] if names else None
    return None


def json_text_keys(seen):
    """The keys of the object a JSON-text field holds, from the inner paths `observed-types.json` types under it."""
    keys = set()
    for where in seen.paths:
        resource, path = where.split(":", 1)
        for inner in RESOURCES[resource]:
            rest = inner[len(path) + 1:] if inner.startswith(path + ".") else ""
            if rest and "." not in rest:
                keys.add(rest)
    return sorted(keys)


def gather(models):
    """Map each `(record, field)` to what prod sent for it, `(record, field + "[]")` to a list's elements, and `(record, field + ".*")` to a data-keyed map's values; return them with the paths no record field models."""
    seen = {}
    unmodeled = []
    for resource, record in sorted(spec.OBSERVED_ROUTES.items()):
        if resource not in RESOURCES:
            raise SystemExit(f"spec.OBSERVED_ROUTES names {resource}, which observed-types.json lacks")
        for path, info in RESOURCES[resource].items():
            current, parent = record, None
            segments = path.split(".")
            for i, segment in enumerate(segments):
                many = segment.endswith("[]")
                name = segment[:-2] if many else segment
                if current is None:
                    break
                if name == "*":
                    if i == len(segments) - 1 and parent is not None:
                        seen.setdefault((parent[0], parent[1] + ".*"), Seen()).add(resource, path, info)
                    break
                model = models.get(current)
                if model is None:
                    raise SystemExit(f"{resource}:{path} reaches {current}, which no generated record is")
                if name not in model.fields:
                    unmodeled.append(f"{resource}:{path} ({current}.{name})")
                    break
                last = i == len(segments) - 1
                if last:
                    seen.setdefault((current, name + ("[]" if many else "")), Seen()).add(resource, path, info)
                    break
                parent = (current, name)
                current = resolve(models, current, name)
    return seen, unmodeled
