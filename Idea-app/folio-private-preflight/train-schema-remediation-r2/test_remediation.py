#!/usr/bin/env python3
"""Authored bounded carrier repair fixtures; no reserved train data."""
import unittest
from remediation import *
def row(i,s,p,q="An abstract conclusion remains.",g=None):
    return {"example_id":i,"story_id":s,"premises":p,"conclusion":q,"premises-FOL":g or ["∀x Prism(x)"]*len(p),"source":"HybLogic","label":"arbitrary"}
def data(rows):return b"\n".join(canon(x)for x in rows)
P=["Each polished prism is solid.","Each abstract premise is retained.","Every independent sample is recorded.","Each quiet lantern casts shadows.","Every rounded crystal reflects light.",""]
class Test(unittest.TestCase):
    def test_exact_blank_preserved_quarantined(self):
        a=row(1,101,P)
        rs,bad=build_rows(data([a]),set());self.assertFalse(bad)
        self.assertEqual(rs[0]["premises"],P)
        self.assertTrue(rs[0]["witnessed_blank_carrier"])
        self.assertEqual(rs[0]["annotation_reason"],"blank_premise_carrier")
        self.assertEqual(rs[0]["disposition"],"malformed_annotation")
        self.assertIsNone(rs[0]["gold_premises"])
        self.assertFalse(r1.pairs_from_rows(rs))
    def test_linked_story_quarantine_and_unrelated_eligible(self):
        a=row(1,101,P);b=row(2,101,P[:-1]);d=row(3,202,["Every violet fragment is visible."],"A separate violet arrangement is noted.")
        rs,bad=build_rows(data([a,b,d]),set());self.assertFalse(bad)
        self.assertEqual([x["disposition"]for x in rs],["malformed_annotation","linked_malformed_annotation","qualified_annotation_carrier"])
        self.assertEqual(len(r1.pairs_from_rows(rs)),1)
    def test_linked_validation_and_contact_authority(self):
        a=row(1,101,P);b=row(2,101,P[:-1],"A distinct abstract conclusion remains.")
        rs,bad=build_rows(data([a,b]),c.fingerprints(b["conclusion"]));self.assertFalse(bad)
        self.assertEqual([x["disposition"]for x in rs],["linked_validation_overlap","validation_overlap"])
        b["conclusion"]="An illustrative contact nobody@example.invalid."
        rs,bad=build_rows(data([a,b]),set());self.assertFalse(bad)
        self.assertEqual([x["disposition"]for x in rs],["linked_contact_like_private","contact_like_private"])
    def test_other_malformed_still_global(self):
        a=row(1,101,P[:-2]+["",""]);b=row(2,202,["An unrelated abstract sentence."])
        rs,bad=build_rows(data([a,b]),set());self.assertEqual(len(bad),1)
        self.assertEqual(rs[0]["disposition"],"malformed_raw_linkage_unresolved")
    def test_nonstring_and_wrong_count_not_witnessed(self):
        for p in (P[:-1]+[None],P[:-2]+[""]):
            rs,bad=build_rows(data([row(1,101,p)]),set());self.assertFalse(rs);self.assertEqual(len(bad),1)
if __name__=="__main__":unittest.main()
