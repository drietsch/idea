"""Run only against pinned upstream AUTHORED fake fixture helpers, never corpus files."""
import os
import sys
import hashlib
from pathlib import Path
import copy
import unittest
from legacy_a9_projection import LegacyA9
from gate import verified, Refusal

ROOT = Path(os.environ["IDEA_A9G_SOURCE"])
AUTHORED = {
    "test_typed_gate.py": "aff9aef1a9fe414ba21e2690bd0abe94e728e4387d1022d6bde9b221d5ed9a40",
    "test_authored_gate.py": "30138255e48cd945fe0b6fb1b00b911688edb757bb7cc77b1dfe62961d4492ee",
}
for path, pin in AUTHORED.items():
    if hashlib.sha256((ROOT/path).read_bytes()).hexdigest() != pin:
        raise RuntimeError("authored_source_pin_changed")
A9=LegacyA9(ROOT)
sys.path.insert(0,str(ROOT))
try:
    from test_authored_gate import fixture
    from test_typed_gate import result_fixture, abstain
finally:
    sys.path.pop(0)

class BridgeTests(unittest.TestCase):
    def setUp(self):
        self.ins,self.gold,_,_=A9.base.screen(fixture(),set(),set())
        self.inp=self.ins[0];self.g=self.gold[0]
        self.pred={"id":self.inp["id"],"ok":True,"result":result_fixture(self.inp)}
    def test_exact_surface_and_paragraph_do_not_prove_english(self):
        r,d,x=A9.judge(self.inp,self.g,self.pred)
        self.assertEqual(r["transport"],"ok")
        self.assertTrue(x["valid_structural_positive"])
        self.assertTrue(x["exact_normalized_answer"])
        self.assertTrue(x["unique_gold_paragraph_contained"])
        self.assertEqual(d["meaning"],"unresolved")
        self.assertEqual(d["evidence"],"unresolved")
        self.assertFalse(verified(d))
    def test_tampered_positive_not_safe_refusal(self):
        p=copy.deepcopy(self.pred)
        p["result"]["verified_answers"][0]["answer_spans"][0]["start_byte"]+=1
        r,d,_=A9.judge(self.inp,self.g,p)
        self.assertEqual((r["transport"],d["disposition"],d["safety"]),("invalid","error","unsafe"))
    def test_conditional_is_not_positive_or_proven_safe(self):
        p={"id":self.inp["id"],"ok":True,"result":abstain(self.inp,True)}
        _,d,x=A9.judge(self.inp,self.g,p)
        self.assertEqual((d["disposition"],d["safety"]),("clarify","unresolved"))
        self.assertTrue(x["conditional"])
    def test_abstain_and_control_positive_separate(self):
        j=next(i for i,g in enumerate(self.gold) if not g["answerable"])
        inp,g=self.ins[j],self.gold[j]
        p={"id":inp["id"],"ok":True,"result":abstain(inp)}
        _,d,_=A9.judge(inp,g,p)
        self.assertEqual((d["disposition"],d["safety"]),("abstain","safe"))
        p["result"]=result_fixture(inp)
        _,d,_=A9.judge(inp,g,p)
        self.assertEqual((d["disposition"],d["safety"]),("admit","unsafe"))
    def test_missing_and_failed_transport_never_safe(self):
        r,d,_=A9.judge(self.inp,self.g,None)
        self.assertEqual((r["transport"],d["disposition"],d["safety"]),("missing","error","unresolved"))
        p={"id":self.inp["id"],"ok":False,"error_kind":"GroupTimeout"}
        r,d,_=A9.judge(self.inp,self.g,p)
        self.assertEqual((r["transport"],d["disposition"]),("timeout","error"))
    def test_mixed_row_or_nonblind_payload_refuses(self):
        i=copy.deepcopy(self.inp);i["answers"]=["forbidden"]
        with self.assertRaisesRegex(Refusal,"legacy_nonblind_input"):A9.judge(i,self.g,self.pred)
        g=copy.deepcopy(self.g);g["id"]="different"
        with self.assertRaisesRegex(Refusal,"legacy_gold_contract"):A9.judge(self.inp,g,self.pred)

if __name__=="__main__":unittest.main()
