#!/usr/bin/env python3
"""Authored source-only fixtures. Never read or simulate official FOLIO rows."""
import gzip,tempfile,unittest
from common import *
from custodian import qualify,row_decode
from score import compare_formula
from runner import validate_raw

def row(story,ex,p,q,g,h,label="True",source="HybLogic"):
    return {"premises":p,"premises-FOL":g,"conclusion":q,"conclusion-FOL":h,
            "source":source,"story-id":story,"example-id":ex,"label":label}
def data(rows):return b"\n".join(canon(x)for x in rows)
class Test(unittest.TestCase):
    def toy(self,story=17,ex=101,source="HybLogic"):
        return row(story,ex,["Each quartz prism is a solid."],"Each quartz prism is a solid.",
                   ["∀x (Prism(x) → Solid(x))"],"∀x (Prism(x) → Solid(x))",source=source)
    def test_exact_and_generic(self):
        r=self.toy()
        rs,bad=qualify(data([r]),{hash_text("17")},["wild turkey"])
        self.assertFalse(bad);self.assertEqual(rs[0]["disposition"],"eligible")
        self.assertEqual(rs[0]["strict_numeric_id_disposition"],"unqualified_id_collision")
        rs,bad=qualify(data([r]),fingerprints(r["conclusion"]),["wild turkey"])
        self.assertEqual(rs[0]["disposition"],"direct_overlap")
    def test_linked_source_rights_and_known_topics(self):
        a,b=self.toy(),self.toy(18,102,"WikiLogic")
        rs,_=qualify(data([a,b]),set(),["wild turkey"])
        self.assertEqual([r["disposition"]for r in rs],["rights_unresolved"]*2)
        self.assertTrue(all(r["gold"]is None for r in rs))
        a["premises"]=["Wild turkey is an exposed topic."];a["conclusion"]="It is an exposed topic."
        rs,_=qualify(data([a]),set(),["wild turkey"])
        self.assertEqual(rs[0]["disposition"],"known_source_metadata_overlap")
    def test_private_contact_group(self):
        a,b=self.toy(),self.toy(17,103)
        a["conclusion"]="An illustrative contact is nobody@example.invalid."
        rs,bad=qualify(data([a,b]),set())
        self.assertFalse(bad)
        self.assertEqual([r["disposition"]for r in rs],["contact_like_private","linked_contact_like_private"])
        self.assertTrue(all(r["gold"]is None for r in rs))
    def test_gold_and_schema(self):
        a=self.toy();a["label"]="False"
        rs,bad=qualify(data([a]),set());self.assertEqual(rs[0]["disposition"],"gold_invalid")
        _,bad=qualify(b'{"label":"True","label":"False"}',set());self.assertEqual(bad[0]["disposition"],"malformed")
        a=self.toy();a["premises-FOL"]=["∀x ∀y Twin(x,y)"]
        rs,_=qualify(data([a]),set());self.assertEqual(rs[0]["disposition"],"gold_outside_fragment_or_budget")
    def test_runner_raw_only(self):
        a=row_decode(canon(self.toy()),1)
        validate_raw({"uid":a["uid"],"request":a["raw_request"],"request_sha256":digest(a["raw_request"])})
        with self.assertRaises(ValueError):validate_raw({"uid":a["uid"],"request":{**a["raw_request"],"gold":True},"request_sha256":"abc"})
    def test_streaming_membership(self):
        with tempfile.TemporaryDirectory()as d:
            p=Path(d)/"ledger.gz";x=hash_text("quartz");y=hash_text("unseen")
            with gzip.open(p,"wb")as f:f.write(canon({"text_sha256":[x],"id_sha256":[]}))
            self.assertEqual(ledger_matches(p,{x,y}),{x})
    def test_unicode_window_fingerprints(self):
        composed="The new Café  polished quartz prism."
        decomposed="The new Cafe\u0301 polished quartz prism."
        self.assertIn(hash_text("the new café polished quartz prism."),fingerprints(decomposed))
        self.assertIn(hash_text("thenewcafépolishedquartzprism"),fingerprints(composed))
        self.assertIn(hash_text("the new café polished quartz prism."),phrase_fingerprints(decomposed))
    def test_formula_equivalence(self):
        r={"gold_premises":["∀x (Prism(x) → Solid(x))"],"gold_conclusion":"∀x (Solid(x) ∨ ¬Solid(x))"}
        atom=lambda p:{"op":"atom","predicate":p,"args":[{"kind":"var","binder":1}]}
        pa,sa=atom("p"),atom("s")
        fa={"op":"all","binder":1,"body":{"op":"implies","left":pa,"right":sa}}
        fb={"op":"all","binder":1,"body":{"op":"or","items":[sa,{"op":"not","body":sa}]}}
        rec={"compilation":{"typed_request":{"premises":[fa],"conclusion":fb,"signature":{"predicates":{"p":1,"s":1},"constants":[]}},"symbol_readings":{"p":{"lemma":"prism"},"s":{"lemma":"solid"}}}}
        self.assertEqual(compare_formula(r,rec),"equivalent_all_sentences")
        rec["compilation"]["typed_request"]["conclusion"]=fa
        self.assertEqual(compare_formula(r,rec),"different_formula")
if __name__=="__main__":unittest.main()
