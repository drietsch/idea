#!/usr/bin/env python3
"""Authored synthetic schema-only fixtures; no reserved data access."""
import unittest
from remediation import *
def row(p, q, gp=None, gq=None, label="True"):
    gp=gp or ["∀x (Prism(x) → Solid(x))"]*len(p)
    gq=gq or "∀x (Prism(x) → Solid(x))"
    return {"premises":p,"premises-FOL":gp,"conclusion":q,"conclusion-FOL":gq,"label":label}
def data(rows):return b"\n".join(canon(x)for x in rows)
def qualify_toy(rows,hits=None,topics=(),meta=None):return qualify_data(data(rows),hits or set(),topics,meta or set())
class Test(unittest.TestCase):
    def test_exact_five_fields(self):
        r=row(["Every polished quartz prism is a solid."],"Every polished quartz prism is a solid.")
        records,bad=qualify_toy([r]);self.assertFalse(bad)
        self.assertEqual(records[0]["disposition"],"eligible")
        self.assertNotIn("story",records[0]);self.assertNotIn("source",records[0])
        self.assertEqual(records[0]["strict_numeric_id_disposition"],"not_applicable_no_source_ids")
        _,bad=qualify_toy([{**r,"story-id":1}]);self.assertEqual(len(bad),1)
    def test_order_and_component(self):
        p=["Every polished quartz prism is a solid.","Each icy crystal casts shadows."]
        a=row(p,"No invented record is used.")
        b=row(list(reversed(p)),"Another abstract theorem is tested.")
        rs,bad=qualify_toy([a,b]);self.assertFalse(bad)
        self.assertEqual(rs[0]["premise_group_proxy"],rs[1]["premise_group_proxy"])
        self.assertEqual(rs[0]["component"],rs[1]["component"])
        rs,bad=qualify_toy([a,b],c.fingerprints(b["conclusion"]))
        self.assertEqual([x["disposition"]for x in rs],["linked_overlap","direct_overlap"])
        self.assertTrue(all(x["gold"]is None for x in rs))
    def test_transitive_privacy(self):
        a=row(["Every polished quartz prism is a solid."],"Each icy crystal casts shadows.")
        b=row(["Each icy crystal casts shadows."],"Visible abstract conclusions remain.")
        d=row(["Visible abstract conclusions remain."],"Illustrative contact nobody@example.invalid.")
        rs,bad=qualify_toy([a,b,d]);self.assertFalse(bad)
        self.assertEqual([x["disposition"]for x in rs],["linked_contact_like_private","linked_contact_like_private","contact_like_private"])
        self.assertTrue(all(x["gold"]is None for x in rs))
    def test_duplicate_and_invalid_gold(self):
        a=row(["Each polished quartz prism is a solid."],"Every abstract premise is retained.")
        rs,_=qualify_toy([a,a]);self.assertEqual([x["disposition"]for x in rs],["duplicate_query_group"]*2)
        b=row(a["premises"],"Another abstract conclusion is retained.",label="False")
        rs,_=qualify_toy([a,b]);self.assertEqual([x["disposition"]for x in rs],["linked_gold_invalid","gold_invalid"])
    def test_partial_topic(self):
        a=row(["Every polished quartz prism is a solid."],"Every abstract premise is retained.")
        rs,_=qualify_toy([a],meta=c.fingerprints("polished quartz prism is a solid."))
        self.assertEqual(rs[0]["disposition"],"known_source_metadata_overlap")
        rs,_=qualify_toy([a],topics=["quartz prism"])
        self.assertEqual(rs[0]["disposition"],"known_source_metadata_overlap")
    def test_malformed_fail_closed(self):
        a=row(["Every polished quartz prism is a solid."],"Every abstract premise is retained.")
        rs,bad=qualify_toy([a,{}]);self.assertEqual(len(bad),1)
        self.assertEqual(rs[0]["disposition"],"malformed_linkage_unresolved")
        self.assertIsNone(rs[0]["gold"])
if __name__=="__main__":unittest.main()
