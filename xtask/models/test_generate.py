"""Unit tests for how `generate.py` reads the contract's `field_types` and expand `many`; `cargo test -p xtask` runs them."""

import copy
import unittest
from collections import OrderedDict
from unittest import mock

import generate

# Excerpts of a contract that publishes response field types.
EBUY_SHAPE = {
    "fields": ["contains_cui", "title"],
    "field_types": {"contains_cui": {"type": "boolean"}, "title": {"nullable": True, "type": "string"}},
    "expands": {},
}
DIBBS_RFQ_SHAPE = {
    "fields": ["is_open", "solicitation_number"],
    "field_types": {"is_open": {"nullable": False, "type": "boolean"}, "solicitation_number": {"type": "unknown"}},
    "expands": {
        "approved_sources": {
            "fields": ["cage_code", "company_name", "part_number"],
            "field_types": {
                "cage_code": {"nullable": False, "type": "string"},
                "company_name": {"nullable": True, "type": "string"},
                "part_number": {"nullable": False, "type": "string"},
            },
            "expands": {},
            "many": True,
        },
        "organization": {
            "fields": ["agency_code", "agency_name", "office_code"],
            "field_types": {"agency_code": {"type": "unknown"}, "agency_name": {"nullable": True, "type": "string"}, "office_code": {"type": "unknown"}},
            "expands": {},
            "many": None,
        },
    },
}


def without_types(tree):
    """`tree` as a contract from before `field_types` and `many` reads it."""
    tree = copy.deepcopy(tree)
    tree.pop("field_types", None)
    tree.pop("many", None)
    for name, sub in tree["expands"].items():
        tree["expands"][name] = without_types(sub)
    return tree


def walked(top, resource, tree):
    with mock.patch.object(generate, "MODELS", OrderedDict()):
        generate.walk(top, resource, tree, top, [], {})
        return generate.MODELS


class TestContractKind(unittest.TestCase):
    def test_maps_each_known_type(self):
        cases = {
            "string": "str", "uuid": "str", "time": "str", "integer": "int", "number": "float", "decimal": "float",
            "boolean": "bool", "date": "date", "datetime": "datetime", "object": "json", "json": "json",
        }
        self.assertEqual({t: generate.contract_kind({"type": t}) for t in cases}, cases)

    def test_maps_arrays_by_element_type(self):
        self.assertEqual(generate.contract_kind({"type": "array", "items": "string"}), "list_str")
        self.assertEqual(generate.contract_kind({"type": "array", "items": "object"}), "list_json")
        self.assertIsNone(generate.contract_kind({"type": "array", "items": "unknown"}))
        self.assertIsNone(generate.contract_kind({"type": "array", "items": "integer"}))

    def test_unknown_or_absent_is_none(self):
        self.assertIsNone(generate.contract_kind({"type": "unknown"}))
        self.assertIsNone(generate.contract_kind(None))


class TestResolveScalar(unittest.TestCase):
    def test_known_type_wins_over_heuristic(self):
        path = ["contains_cui"]
        self.assertEqual(generate.resolve_scalar("EbuyRequestRecord", "EbuyRequestRecord", path, {}), ("str", "heuristic"))
        self.assertEqual(generate.resolve_scalar("EbuyRequestRecord", "EbuyRequestRecord", path, {}, {"type": "boolean"}), ("bool", "contract"))

    def test_unknown_falls_back(self):
        self.assertEqual(generate.resolve_scalar("NoticeRecord", "NoticeRecord", ["deadline_suspect"], {}, {"type": "unknown"}), ("str", "heuristic"))

    def test_spec_override_outranks_contract(self):
        entry = {"type": "integer"}
        self.assertEqual(generate.resolve_scalar("OrganizationRecord", "OrganizationSummary", ["parent", "fh_key"], {}, entry), ("str", "override"))

    def test_contract_json_keeps_a_typed_list(self):
        items = {("tags",): {"kind": "leaf", "path": ["tags"], "type": "list<str>"}}
        self.assertEqual(generate.resolve_scalar("GrantRecord", "GrantRecord", ["tags"], items, {"type": "json"}), ("list_str", "intro"))


class TestExpandKind(unittest.TestCase):
    def test_many_true_is_list(self):
        self.assertEqual(generate.expand_kind("DibbsRfqRecord", "DibbsRfqRecord", ["approved_sources"], {"many": True}, {}), "list")

    def test_many_false_outranks_shape_types(self):
        items = {("organization",): {"many": True}}
        self.assertEqual(generate.expand_kind("DibbsRfqRecord", "DibbsRfqRecord", ["organization"], {"many": False}, items), "object")

    def test_spec_kind_outranks_many(self):
        self.assertEqual(generate.expand_kind("PscRecord", "PscRecord", ["current"], {"many": True}, {}), "object")
        self.assertEqual(generate.expand_kind("SbirSolicitationRecord", "SbirSolicitationRecord", ["documents"], {"many": False}, {}), "list")

    def test_many_null_falls_back(self):
        self.assertEqual(generate.expand_kind("SbirSolicitationRecord", "SbirSolicitationRecord", ["documents"], {"many": None}, {}), "list")
        self.assertEqual(generate.expand_kind("DibbsRfqRecord", "DibbsRfqRecord", ["organization"], {"many": None}, {}), "object")


class TestWalk(unittest.TestCase):
    def test_typed_contract_types_leaves_and_lists(self):
        rfq = walked("DibbsRfqRecord", "dibbs/rfqs", DIBBS_RFQ_SHAPE)["DibbsRfqRecord"].fields
        self.assertEqual((rfq["approved_sources"].kind, rfq["approved_sources"].model), ("list", "DibbsRfqApprovedSources"))
        self.assertEqual(rfq["organization"].kind, "object")
        self.assertEqual(rfq["is_open"].scalar, "bool")
        ebuy = walked("EbuyRequestRecord", "ebuy/requests", EBUY_SHAPE)["EbuyRequestRecord"].fields
        self.assertEqual((ebuy["contains_cui"].scalar, ebuy["contains_cui"].contract), ("bool", "bool"))

    def test_contract_without_types_walks_as_before(self):
        rfq = walked("DibbsRfqRecord", "dibbs/rfqs", without_types(DIBBS_RFQ_SHAPE))["DibbsRfqRecord"].fields
        self.assertEqual(rfq["approved_sources"].kind, "object")
        self.assertEqual(rfq["is_open"].sources, [("DibbsRfqRecord", "override")])
        ebuy = walked("EbuyRequestRecord", "ebuy/requests", without_types(EBUY_SHAPE))["EbuyRequestRecord"].fields
        self.assertEqual((ebuy["contains_cui"].scalar, ebuy["contains_cui"].sources, ebuy["contains_cui"].contract), ("str", [("EbuyRequestRecord", "heuristic")], None))


if __name__ == "__main__":
    unittest.main()
