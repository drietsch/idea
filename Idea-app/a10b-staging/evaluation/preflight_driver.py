#!/usr/bin/env python3
"""Pure driver wiring preflight; no candidate binary/Store touched.

The archived prior C7 receipt supplies only old observed shape for a local
constructed *mock* selected receipt to exercise nonvacuous tamper plumbing.
No generated mock receipt is used as actual authority or as a substitute for
an actual 54-check execution.
"""
import copy
import json
from pathlib import Path
import tempfile
from actual_gate import Gate, validate_design, load, D1_FILE,D2_FILE,SEQ_FILE,require,digest,compact
from prior import select_prior

class MockBranch:
    def __init__(self,name,db,out):self.name=name;self.db=db;self.path=out/name;self.path.mkdir();self.events=[];self.session=1
    def setup_prior(self,records,name):self.events.append(("prior",name,len(records)))
    def check_pin(self,pin):self.events.append(("pin",pin["logical_sha256"]))
    def ingest(self,ledger,s):self.events.append(("ingest",ledger,s["name"]))
    def correct(self,ledger,s):self.events.append(("correct",ledger,s["name"]))
    def close(self):self.events.append(("close",))
    def restart(self):self.session+=1;self.events.append(("restart",))
    def finish_safe(self):self.events.append(("finish",))

class WiringGate(Gate):
    def __init__(self,out,seq,prior,d1,d2):
        super().__init__(None,None,out,seq,prior,d1,d2);self.branches={};self.seen=[]
    def clone(self,name,source=None):
        b=MockBranch(name,Path("not-a-real-store"),self.out);self.branches[name]=b;return b
    def seen_index(self,b,i):
        require(i not in self.rows,"duplicate check")
        require(b.name==self.seq[i]["group"],("group mismatch",b.name,i))
        self.rows[i]={**self.seq[i],"passed":True};self.seen.append(i)
    def call(self,b,i,q,checker,raw=None):self.seen_index(b,i)
    def clarify(self,b,i,*args,**kwargs):self.seen_index(b,i)
    def select(self,b,i,*args,**kwargs):self.seen_index(b,i)
    def refuse_select(self,b,i,*args,**kwargs):self.seen_index(b,i)
    def verify(self,b,i,*args,**kwargs):self.seen_index(b,i)

def main():
    prior=select_prior();d1=load(D1_FILE);d2=load(D2_FILE);seq=load(SEQ_FILE)["checks"]
    validate_design(prior,d1,d2,seq)
    with tempfile.TemporaryDirectory() as tmp:
        g=WiringGate(Path(tmp),seq,prior,d1,d2)
        rows=g.run()
        assert g.seen==list(range(1,55)) and all(x["passed"] for x in rows)
        assert [x[2] for x in g.branches["D1_new_authored"].events if x[0] in ("ingest","correct")]==[s["name"] for s in d1["D1"]["stages"]]
        assert [x[2] for x in g.branches["D2_valid_scope_change"].events if x[0] in ("ingest","correct")]==[s["name"] for s in d2["controls"][-1]["stages"]]
    # Exercise exact 51/52 mutation code against constructed mock wrapping
    # actual *old* C7 diagnostic grounding, not any new candidate output.
    with tempfile.TemporaryDirectory() as tmp:
        g=Gate(None,None,Path(tmp),seq,prior,d1,d2)
        b=MockBranch("transport_issuance",Path("not-a-real-store"),Path(tmp))
        full=prior["c7"]["question_rpc"]["response"]["result"]
        z=full["probes"][-1]["probe"];gr=z["authority"]["groundings"][1]
        assert gr["scope"]["interval_id"]=="window-scope" and gr["scope"]["objects"][0]["witnesses"]
        mock={"schema":"authored-preflight-mock-not-actual-receipt","partition":[{"disjoint_row_indices":[0,1,2,3],
              "selected_grounding":copy.deepcopy(gr)}],"status":"mock","answer":True}
        mock["receipt_sha256"]=digest(mock)
        g.receipts["C7-late"]={"request":full["request"],"selected_extent":{"kind":"interval","interval_id":"window-scope","start":10,"end":20},"receipt":mock}
        seen={}
        def intercept(branch,i,q,checker,raw=None):seen[i]=q
        g.call=intercept
        g.verify(b,51,"C7-late",False,tamper="disjoint");g.verify(b,52,"C7-late",False,tamper="witness")
        assert mock["partition"][0]["disjoint_row_indices"]==[0,1,2,3]
        assert seen[51]["receipt"]["partition"][0]["disjoint_row_indices"]==[0,1,2]
        before=mock["partition"][0]["selected_grounding"]["scope"]["objects"][0]["witnesses"][0]["id"]
        after=seen[52]["receipt"]["partition"][0]["selected_grounding"]["scope"]["objects"][0]["witnesses"][0]["id"]
        assert before!=after
        assert all(x["receipt"]["receipt_sha256"]==digest({k:v for k,v in x["receipt"].items() if k!="receipt_sha256"}) for x in seen.values())
        logs=[json.loads(line) for line in (b.path/"TAMPER-COMMITMENTS.jsonl").read_bytes().splitlines()]
        assert [x["check_index"] for x in logs]==[51,52] and all(x["nonvacuous"] for x in logs)
    print(json.dumps({"schema":"a10b-pure-driver-plumbing-preflight-v1","actual_store_invoked":False,"candidate_predictions_accessed":False,
                      "mock_sequence_indexes":54,"exact_order_and_group":True,
                      "mock_tamper_nonvacuity":2,"actual_gate_verified":False},sort_keys=True))

if __name__=="__main__":main()
