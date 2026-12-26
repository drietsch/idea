#!/usr/bin/env python3
"""Authored source-only tests; no official train/validation bytes read."""
import unittest
from train_driver import *
def sample(p,q,g,h,label="True"):return {"premises":p,"premises-FOL":g,"conclusion":q,"conclusion-FOL":h,"label":label}
def data(rows):return b"\n".join(canon(x)for x in rows)
def pair(group,raw,f):
    return {"receipt_id":digest([group,raw,f]),"group":group,"raw":raw,"formula":f,"origins":[{"row_uid":"authored_fixture","position":0,"role":"premise"}]}
class Test(unittest.TestCase):
    def test_validation_closure_even_malformed_annotation(self):
        a=sample(["Every polished quartz prism is a solid."],"Every abstract premise is retained.",["∀x Prism(x)"],"∀x Prism(x)",label="UnsupportedLabel")
        b=sample(["Every abstract premise is retained."],"Another abstract conclusion is retained.",["∀x Solid(x)"],"∀x Solid(x)")
        rows,bad=build_rows(data([a,b]),c.fingerprints(a["premises"][0]))
        self.assertFalse(bad)
        self.assertEqual([x["disposition"]for x in rows],["validation_overlap","linked_validation_overlap"])
        self.assertEqual(rows[0]["annotation_reason"],"unknown_label")
        self.assertFalse(pairs_from_rows(rows))
    def test_unavailable_gold_no_label_forwarding(self):
        a=sample(["Every polished quartz prism is a solid."],"Every abstract premise is retained.",["∀x Prism(x)","∀x Solid(x)"],"∀x Prism(x)")
        rows,_=build_rows(data([a]),set())
        self.assertEqual(rows[0]["disposition"],"malformed_annotation");self.assertFalse(pairs_from_rows(rows))
        a["premises-FOL"]=["∀x Prism(x)"];rows,_=build_rows(data([a]),set())
        out=pairs_from_rows(rows);self.assertEqual(len(out),2)
        self.assertTrue(all(set(x)=={"receipt_id","group","raw","formula","origins"}for x in out))
    def test_privacy_group(self):
        a=sample(["Every polished quartz prism is a solid."],"An illustrative contact nobody@example.invalid.",["∀x Prism(x)"],"∀x Prism(x)")
        b=sample(a["premises"],"Every abstract premise is retained.",["∀x Prism(x)"],"∀x Prism(x)")
        rows,_=build_rows(data([a,b]),set())
        self.assertEqual([x["disposition"]for x in rows],["contact_like_private","linked_contact_like_private"])
    def test_independent_replay_and_conflict(self):
        ex=[pair("g1","Every prism is solid.","∀x (Prism(x) → Solid(x))"),pair("g2","Every lantern is bright.","∀y (Lantern(y) → Bright(y))")]
        result=acquire_inventory(ex);self.assertEqual(result["confirmed_rules"],1)
        self.assertTrue(result["independent_train_replay_complete"])
        self.assertEqual(result["aligned"],2)
        result=acquire_inventory(ex+[pair("g3","Every lantern is solid.","∃x (Lantern(x) ∧ Solid(x))")])
        self.assertEqual(result["confirmed_rules"],0);self.assertEqual(result["rule_counts"],{"conflict":1})
    def test_applicable_unknown_gold_blocks(self):
        ex=[pair("g1","Every prism is solid.","∀x (Prism(x) → Solid(x))"),pair("g2","Every lantern is bright.","∀y (Lantern(y) → Bright(y))"),pair("g3","Every lantern is solid.","∀x (Object(x) → Solid(x))")]
        result=acquire_inventory(ex);self.assertEqual(result["confirmed_rules"],0)
        self.assertEqual(result["rule_counts"],{"blocked_applicable_counterevidence":1})
    def test_malformed_raw_blocks_group_universe(self):
        a=sample(["Every polished quartz prism is a solid."],"Every abstract premise is retained.",["∀x Prism(x)"],"∀x Prism(x)")
        rows,bad=build_rows(data([a,{}]),set())
        self.assertEqual(len(bad),1);self.assertEqual(rows[0]["disposition"],"malformed_raw_linkage_unresolved")
if __name__=="__main__":unittest.main()
