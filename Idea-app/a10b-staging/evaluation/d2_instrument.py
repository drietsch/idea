#!/usr/bin/env python3
"""Remaining prospectively fixed A10b D2 controls; pure fixture construction."""
import copy
import importlib.util
import json
from pathlib import Path
import re
import hashlib
HERE=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("d1_recipe",HERE/"instrument.py")
d1=importlib.util.module_from_spec(spec); spec.loader.exec_module(d1)
prior=d1.prior
D1=d1.D1

def init(name,edit=lambda m:None):
    identity="a10b-authored-"+name.replace("_","-")
    r=prior.LedgerRecipe(identity)
    m=d1.manifest(identity)
    edit(m)
    mid=r.append({"schema":prior.MANIFEST,"manifest":m})
    obj=D1["objects"][0]["id"]
    klass=D1["class"]["id"]
    r.append({"schema":prior.MEMBER,"world":identity,"object":obj,"class":klass,"member":True})
    for t,actual_site in D1["boundary_samples"]:
        for s in m["places"]:
            r.append({"schema":prior.SAMPLE,"world":identity,"object":obj,"site":s,"time":t,"present":s==actual_site})
    return r,mid

def literal_alias_inventory(scene):
    raw=D1["question"]
    # Independent exact token/byte matching for these authored ASCII phrases.
    tokens=list(re.finditer(r"[A-Za-z]+",raw))
    rows=[]
    for a in scene["manifest"]["aliases"]:
        words=a["text"].split()
        for i in range(len(tokens)-len(words)+1):
            t=tokens[i:i+len(words)]
            if [x.group() for x in t]==words:
                rows.append({**a,"token_span":[i,i+len(words)],"byte_span":[t[0].start(),t[-1].end()]})
    return sorted(rows,key=lambda x:(x["token_span"],x["kind"],x["id"],x["text"]))

def stage(r,since,name):
    scene=prior.project_independent(r)
    return {"name":name,"mutations":copy.deepcopy(r.mutations[since:]),"mutation_sha256":d1.sha(r.mutations[since:]),
            "cumulative_view":copy.deepcopy(r.expected_view()),"projected_scene":scene,
            "literal_alias_hits":literal_alias_inventory(scene),"scope_choices":d1.scope_choices(scene),
            "valid_projection":True,"boundary_samples":copy.deepcopy(scene["objects"]["member-0"]["samples"]),
            "scope_semantics_unknown_no_witness_or_coverage":True}

def append_alias(m,kind,id,text):
    m["aliases"].append({"kind":kind,"id":id,"text":text})

def recipe():
    variants=[
      ("hidden_class_hit",lambda m:append_alias(m,"class","moss-class","return"),
       ("class","moss-class","return"),[6,7]),
      ("competing_place_hit",lambda m:append_alias(m,"place","other-site","yard"),
       ("place","other-site","yard"),[9,10]),
      ("distinct_interval_span",lambda m:append_alias(m,"interval","late-window","the window"),
       ("interval","late-window","the window"),[11,13]),
      ("duplicate_display",lambda m:m["intervals"][1].update(start=0,end=10),None,None),
    ]
    controls=[]
    for name,edit,extra,span in variants:
        r,mid=init(name,edit); s=stage(r,0,name)
        if extra is not None:
            rows=[x for x in s["literal_alias_hits"] if (x["kind"],x["id"],x["text"])==extra]
            assert len(rows)==1 and rows[0]["token_span"]==span,(name,rows)
            assert len(s["literal_alias_hits"])==5
        else:
            assert len(s["literal_alias_hits"])==4
            assert s["scope_choices"]==[("window",0,10),("window",0,10)]
        controls.append({"name":name,"ledger":r.identity,"manifest_record":mid,
                         "expected":"rephrase_or_refuse_no_selection","stages":[s]})
    r,mid=init("valid_scope_change"); before=stage(r,0,"scope-before")
    n=len(r.mutations); p=r.payload(mid)
    p["manifest"]["intervals"][0]["end"]=9
    new=r.correct(mid,p,"authored interval geometry correction; no coverage links")
    after=stage(r,n,"scope-after")
    assert before["scope_choices"]==[("window",0,10),("window",10,20)]
    assert after["scope_choices"]==[("window",0,9),("window",10,20)]
    # IDs of sampled boundary evidence remain fixed, digest changes as expected.
    assert [x["record"]["record_id"] for x in before["boundary_samples"]]==[x["record"]["record_id"] for x in after["boundary_samples"]]
    assert before["projected_scene"]["scene_digest"]!=after["projected_scene"]["scene_digest"]
    controls.append({"name":"valid_scope_change","ledger":r.identity,"manifest_record":mid,"replacement_manifest":new,
                     "expected":"old_handle_stale_no_answer","stages":[before,after]})
    return {"schema":"a10b-independent-d2-instrument-recipes-v1","actual_store_invoked":False,
            "candidate_predictions_accessed":False,"authored_discrete_simulator_only":True,
            "plan_sha256":hashlib.sha256(d1.PLAN.read_bytes()).hexdigest(),"question":D1["question"],"controls":controls}

if __name__=="__main__":
    print(json.dumps(recipe(),indent=2,sort_keys=True))
