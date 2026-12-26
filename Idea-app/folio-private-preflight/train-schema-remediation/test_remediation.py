#!/usr/bin/env python3
"""Authored source-only carrier and grouping fixtures; no reserved data."""
import unittest
from remediation import *
def row(i,s,p,q,g,source="HybLogic",label="arbitrary author label"):
    return {"example_id":i,"story_id":s,"premises":p,"conclusion":q,"premises-FOL":g,"source":source,"label":label}
def data(rows):return b"\n".join(canon(x)for x in rows)
class Test(unittest.TestCase):
    def toy(self,i=1,s=101,q="Every abstract conclusion is retained.",g=None):
        return row(i,s,["Every polished quartz prism is a solid."],q,g if g is not None else ["∀x (Prism(x) → Solid(x))"])
    def test_premises_only_and_label_type_only(self):
        r=self.toy()
        rs,bad=build_rows(data([r]),set());self.assertFalse(bad)
        self.assertEqual(rs[0]["disposition"],"qualified_annotation_carrier")
        pairs=pairs_from_rows(rs);self.assertEqual(len(pairs),1)
        self.assertEqual(pairs[0]["raw"],r["premises"][0]);self.assertEqual(pairs[0]["origins"][0]["role"],"premise")
        self.assertNotIn("label",rs[0]);self.assertNotIn("gold_conclusion",rs[0])
    def test_conclusion_validation_overlap(self):
        a,b=self.toy(),self.toy(2,101,"An alternate abstract conclusion is retained.")
        rs,bad=build_rows(data([a,b]),c.fingerprints(b["conclusion"]));self.assertFalse(bad)
        self.assertEqual([x["disposition"]for x in rs],["linked_validation_overlap","validation_overlap"])
        self.assertFalse(pairs_from_rows(rs))
    def test_annotation_conflict_group(self):
        a,b=self.toy(),self.toy(2,101,g=["∀x Prism(x)","∀x Solid(x)"])
        rs,_=build_rows(data([a,b]),set());self.assertEqual([x["disposition"]for x in rs],["linked_malformed_annotation","malformed_annotation"])
    def test_story_source_conflict_and_duplicate(self):
        a,b=self.toy(),self.toy(2,101)
        b["source"]="WikiLogic"
        rs,_=build_rows(data([a,b]),set());self.assertEqual([x["disposition"]for x in rs],["source_group_conflict"]*2)
        rs,_=build_rows(data([a,a]),set());self.assertEqual([x["duplicate_example_id"]for x in rs],[True,True])
    def test_private_conclusion_and_unknown_source(self):
        a,b=self.toy(),self.toy(2,101,"Illustrative contact nobody@example.invalid.")
        rs,_=build_rows(data([a,b]),set());self.assertEqual([x["disposition"]for x in rs],["linked_contact_like_private","contact_like_private"])
        a["source"]="unrecognized authored category";rs,_=build_rows(data([a]),set())
        self.assertEqual(rs[0]["source_category"],"other_or_unrecognized");self.assertEqual(rs[0]["disposition"],"qualified_annotation_carrier")
    def test_no_invented_conclusion_gold(self):
        a=self.toy();a["conclusion-FOL"]="∀x Prism(x)"
        rs,bad=build_rows(data([a]),set());self.assertFalse(rs);self.assertEqual(len(bad),1)
if __name__=="__main__":unittest.main()
