#!/usr/bin/env python3
"""Read only prior private A10 archives, bind fixed exposed regressions."""
import copy
import hashlib
import json
from pathlib import Path
HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
A10=ROOT/"graph-tools/a10-root/actual"
def fhash(p):
    with p.open("rb") as f:return hashlib.file_digest(f,"sha256").hexdigest()
def load(p):return json.loads(p.read_bytes())
def rows(p):return [json.loads(x) for x in p.read_bytes().splitlines()]
def compact(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(",",":")).encode()
def digest(v):return hashlib.sha256(compact(v)).hexdigest()

def select_prior(base=A10):
    files={}
    def read(rel,line=False):
        p=base/rel;files[rel]=fhash(p);return rows(p) if line else load(p)
    fixture=read("PRIVATE-FIXTURE.json")
    c7=read("ambiguous-scope/RPC-RECORDS.jsonl",True)[0]
    assert files["ambiguous-scope/RPC-RECORDS.jsonl"]=="175413552a03571d3bfe8a575316609e0b8ebddf59354b55b77f2574eb4c6cda"
    c7setup=read("ambiguous-scope/SETUP-RPC-RECORDS.jsonl",True)
    assert files["ambiguous-scope/SETUP-RPC-RECORDS.jsonl"]=="b50cd602f5830eab20617b45d575df0afeb9c3087a7b482dea03279132191ab8"
    c7pin=read("ambiguous-scope/BOOK-PIN.json")
    assert files["ambiguous-scope/BOOK-PIN.json"]=="60d782d7add63549d163f23990bcde70dbe2b22a88f58a71dc9446c444b7f4eb"
    assert c7pin["logical_sha256"]=="807cb2676a57b9c68d2d183c9e0c2a0e6a535ef372709442a593406496f8a1e6"
    assert c7["response"]["result"]["generation_sha256"]==c7pin["logical_sha256"]
    c7book=read(c7pin["file"]);assert c7book["record_count"]==11288 and c7book["logical_sha256"]==c7pin["logical_sha256"]
    assert files[c7pin["file"]]==c7pin["sha256"]
    partial=read("main/SETUP-RPC-RECORDS.jsonl",True)
    assert len(partial)==1 and partial[0]["request"]==fixture["partial_reobserve"]["request"]
    assert partial[0]["response"]["result"]==fixture["partial_reobserve"]["response"]["result"]
    mainpin=read("main/BOOK-PIN.json")
    mainbook=read(mainpin["file"]);assert mainbook["logical_sha256"]==mainpin["logical_sha256"] and files[mainpin["file"]]==mainpin["sha256"]
    controls=[]
    for check,id_,branch in [(39,"C1","stale-source"),(40,"C10","main"),(41,"C6","contradictory"),(42,"C5","ambiguity")]:
        prior=next(r for r in read(branch+"/RPC-RECORDS.jsonl",True) if r["case"]==id_ and r["request"]["op"]=="question")
        setup=[] if branch=="main" else read(branch+"/SETUP-RPC-RECORDS.jsonl",True)
        control=next(c for c in fixture["controls"] if c["id"]==id_)
        assert [x["request"] for x in setup]==control["setup"] and prior["request"]["request"]==control["request"]
        pin=read(branch+"/BOOK-PIN.json")
        branchbook=read(pin["file"]);assert branchbook["logical_sha256"]==pin["logical_sha256"] and files[pin["file"]]==pin["sha256"]
        assert prior["response"]["result"]["generation_sha256"]==pin["logical_sha256"]
        unscoped=copy.deepcopy(control["request"]);unscoped["scope"]["extent"]=None
        controls.append({"index":check,"source_control":id_,"branch":branch,"prior_setup":setup,
                         "prior_book_pin":pin,"prior_question_rpc":prior,"clarify_request":unscoped})
    return {"schema":"a10b-private-exposed-regressions-v1","source_hashes":files,
            "base_partial":partial,"base_book_pin":mainpin,"c7":{"setup":c7setup,"question_rpc":c7,"book_pin":c7pin},
            "adverse":controls,"independent_human_test":False,"actual_store_invoked":False}
if __name__=="__main__":
 print(json.dumps(select_prior(),sort_keys=True,separators=(",",":"),ensure_ascii=False))
