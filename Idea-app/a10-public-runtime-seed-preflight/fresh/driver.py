#!/usr/bin/env python3
"""Prospectively staged G0/G1; no execution during authoring. Fail closed."""
import argparse, hashlib, json, os, selectors, shutil, stat, subprocess, sys
from pathlib import Path
import teacher, oracle

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
FILES=("recipe.json","teacher.py","oracle.py","driver.py","README.md")
RECIPE=json.loads((HERE/"recipe.json").read_text())
DBNAME=RECIPE["fresh_graph_filename"]
CAP=RECIPE["active_measurement_cap_per_inquiry"]
FIXED=set(teacher.IDS)
def require(cond,msg):
    if not cond: raise RuntimeError(msg)
def canon(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(",",":"),allow_nan=False).encode()
def digest(p):
    with p.open("rb") as f:return hashlib.file_digest(f,"sha256").hexdigest()
def save(p,v):
    with p.open("xb") as f:f.write(canon(v)+b"\n")
def relative_safe(p):
    # All caller paths pinned and must not be symlinks or existing output destinations.
    raw=p.absolute()
    require(raw.resolve()==raw,"path must be canonical, no symlinks")
    return raw
def sources():
    rust=ROOT/"Rust-Research"
    paths=[rust/"Cargo.toml",rust/"Cargo.lock"]
    for folder in ("src","tests","crates"):
        paths += [p for p in (rust/folder).rglob("*") if p.is_file() and "target" not in p.parts
                  and p.suffix in (".rs",".toml",".lock",".lean",".html",".css",".js",".json")]
    return {str(p.relative_to(ROOT)):digest(p) for p in sorted(set(paths))}
def freeze_data(binary,graph,out):
    require(binary.is_file() and not binary.is_symlink(),"missing pinned actual binary")
    staged={f:digest(HERE/f) for f in FILES}
    require(staged==json.loads((HERE/"RECIPE-FREEZE.json").read_text())["files"],"staged recipe changed")
    return {"schema":"idea-public-synthetic-g0-g1-actual-freeze-v1","binary":str(binary),
            "binary_sha256":digest(binary),"graph_dir":str(graph),"out_dir":str(out),
            "recipe_sha256":digest(HERE/"RECIPE-FREEZE.json"),"staged":staged,"source_files":sources(),
            "recipe":RECIPE,"synthetic_only":True,"new_corpus":False,"independent_human_test":False}
def file_manifest(d):
    require(d.is_dir() and not d.is_symlink(),"graph dir absent or symlink")
    result={}
    for p in sorted(d.iterdir()):
        require(not p.is_symlink() and p.is_file(),"unexpected graph companion")
        if p.name==DBNAME+".idea.lock":
            require(p.stat().st_size==0,"nonempty cooperative lock");continue
        require(p.name==DBNAME,"unexpected graph file "+p.name)
        result[p.name]=[digest(p),stat.S_IMODE(p.stat().st_mode)]
    require(set(result)=={DBNAME},"graph file missing")
    return result
def cli(binary,db,op):
    p=subprocess.run([str(binary),str(db),op],stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=RECIPE["max_rpc_seconds"])
    require(p.returncode==0,f"{op} failed: {p.stderr.decode(errors='replace')}")
    return json.loads(p.stdout)
class Client:
    def __init__(self,binary,db,log):
        self.binary,self.db=binary,db
        self.log=log.open("xb")
        self.err=log.with_suffix(".stderr").open("xb")
        self.open()
    def open(self):
        self.p=subprocess.Popen([str(self.binary),str(self.db),"serve"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=self.err)
    def restart(self):
        self.stop();self.open()
    def stop(self):
        self.p.stdin.close()
        try: rc=self.p.wait(timeout=RECIPE["max_rpc_seconds"])
        except subprocess.TimeoutExpired: self.p.kill();self.p.wait();raise
        require(rc==0,"RPC client failed")
    def close(self):
        try:self.stop()
        finally:self.log.close();self.err.close()
    def call(self,op,expected_ok=True,**args):
        q={"op":op,**args};raw=canon(q)+b"\n"
        require(len(raw)<=RECIPE["max_rpc_request_bytes"],"RPC size cap")
        self.p.stdin.write(raw);self.p.stdin.flush()
        with selectors.DefaultSelector() as sel:
            sel.register(self.p.stdout,selectors.EVENT_READ)
            if not sel.select(RECIPE["max_rpc_seconds"]):
                self.p.kill();self.p.wait();raise TimeoutError(op)
        line=self.p.stdout.readline();require(bool(line),"RPC terminated "+op)
        r=json.loads(line)
        self.log.write(canon({"request":q,"reply":r})+b"\n");self.log.flush()
        require(r.get("ok") is expected_ok, f"unexpected {op} status: {r.get('error',r.get('result',{}).get('status'))}")
        return r["result"] if expected_ok else r["error"]
def check_activation(s):
    require(s["status"]=="active" and s["independent_acquisition_replay"] is True,"activation not current/replayed")
    p=s["active_policy"];proof=p["finite_program_proof"]
    require(proof["worlds_checked"]==340 and proof["complete_frozen_domain_equivalence"] is True and proof["unbounded_equivalence_claimed"] is False,"invalid finite proof")
    return p
def acquisition(c,out):
    statuses={}
    for id in teacher.IDS:
        spec={**teacher.SPEC,"operator_symbol":id}
        if id in teacher.PROFILES:
            simulated=c.call("procedural-simulate",id=id,spec=spec,profile=teacher.PROFILES[id])
            require(simulated["activated"] is True and simulated["controlled_simulator_profile"]==teacher.PROFILES[id],"simulator failed")
            status=simulated["status"]
        else:
            c.call("procedural-start",id=id,spec=spec)
            for i in range(CAP+1):
                nxt=c.call("procedural-next",id=id)
                require(nxt["independent_selection_replay"] is True,"selection replay absent")
                selection=nxt["selection"]
                if selection is None:break
                require(i<CAP,"active measurement limit")
                exp=selection["experiment"];w=exp["world"]
                feedback={"experiment_id":exp["id"],"truth":teacher.selected_label(id,w),
                    "source":{"kind":"caller_attested","measurement_id":f"seed-synthetic-{id}-{i:02}","complete_world_attested":True}}
                c.call("procedural-observe",id=id,feedback=feedback)
            status=c.call("procedural-activate",id=id)
        p=check_activation(status);statuses[id]=status
        h=c.call("procedural-history",id=id)
        require(h["independent_acquisition_replay"] is True and h["history_sha256"]==status["history_sha256"] and h["active_policy"]==p,"history pin mismatch")
        ms=h["measurements"];require(0<len(ms)<=CAP and all(not x["superseded"] and x["supersedes"] is None for x in ms),"unexpected clean acquisition history")
        require({x["truth"] for x in ms}=={False,True},"missing both measured outcomes")
        for i,m in enumerate(ms):
            kind="controlled_simulator" if id in teacher.PROFILES else "caller_attested"
            mid=f"sim-{i:08}" if id in teacher.PROFILES else f"seed-synthetic-{id}-{i:02}"
            require(m["source_kind"]==kind and m["measurement_id"]==mid and m["truth"] is oracle.direct(id,m["world"]),"independent synthetic history disagreement")
        save(out/(id+"-history.json"),h)
    require(len({s["active_policy"]["candidate"]["behavior_id"] for s in statuses.values()})==6,"six distinct finite behaviors required")
    # Exact repeated subtree; no invented AST supplied to A9j.
    qs=teacher.IDS[:2]
    d=c.call("procedure-discover",inquiry_ids=list(qs))
    subtree={"op":"cardinality","set":{"op":"intersection","left":{"op":"variable","var":"restrictor"},"right":{"op":"variable","var":"scope"}}}
    matches=[p for p in d["candidates"] if p["typed_expression"]==subtree and p["signature"]["return_type"]=="nat" and p["distinct_inquiries"]==p["distinct_behaviors"]==2]
    require(len(matches)==1,"exact reusable Nat subtree not uniquely discovered")
    n=c.call("procedure-promote",request={"inquiry_ids":list(qs),"candidate_id":matches[0]["candidate_id"]})
    e={"op":"greater_than","left":{"op":"ref","id":n["procedure_id"]},"right":{"op":"constant","value":0}}
    yes=c.call("procedure-compose",request={"expression":e})
    no=c.call("procedure-compose",request={"expression":{"op":"not","arg":{"op":"ref","id":yes["procedure_id"]}}})
    definitions=dict(zip(oracle.NAMES[6:],(n,yes,no)))
    for name,p in definitions.items():
        require(p["current_valid"] is True and p["independent_source_and_proof_replay"] is True and p["substitution_proof"]["worlds_checked"]==340 and p["substitution_proof"]["independent_substitution_checked"] is True,"invalid reusable proof")
        require(p["signature"]["return_type"]==("nat" if name.endswith("-nat") else "bool"),"type mismatch")
    ids={**{id:id for id in teacher.IDS},**{name:r["procedure_id"] for name,r in definitions.items()}}
    require(len(set(ids.values()))==9,"nonunique program IDs")
    save(out/"PROGRAMS.json",{"ids":ids,"inquiries":statuses,"definitions":definitions})
    return ids

def call_pair(c,name,id,w,expected=None,invalid=None):
    j=name in FIXED; apply="procedural-apply" if j else "procedure-apply";verify="procedural-verify" if j else "procedure-verify"
    r=c.call(apply,id=id,world=w)
    if invalid is not None:
        require(r["status"]==invalid and r["answer"] is None and (j or r["result"] is None),"refusal mismatch")
    else:
        status="conditional_bounded_operational_prediction" if j else "conditional_bounded_procedure_result"
        require(r["status"]==status and (r["independent_operational_calculation_checked"] if j else r["independent_exact_world_substitution_checked"]) is True,"proof path not executed")
        if name=="intersection-nat":
            require(r["result"]=={"type":"nat","value":expected} and r["answer"] is None,"Nat mismatch")
        else: require(r["answer"] is expected,"Boolean mismatch")
    v=c.call(verify,id=id,world=w,receipt=r)
    require(v["verified"] is True and v["prediction_checked"] is (invalid is None),"verification mismatch")
    require(v["answer"]==r["answer"] and (j or v["result"]==r["result"]),"verification result mismatch")
    return r,v
def inventory(c,ids):
    r=c.call("a9x-procedure-inventory")
    keys={("a9j:" if n in FIXED else "a9l:")+i:n for n,i in ids.items()}
    require(r["complete_inventory_replayed"] and r["independent_program_proofs_replayed_this_request"],"cold complete proofs not replayed")
    rows=r["full_inventory"];require(len(rows)==9 and set(x["id"] for x in rows)==set(keys),"raw inventory mismatch")
    active={x["id"]:x for x in r["operators"]}
    require(len(active)==7,"applicable operator count")
    for x in rows:
        n=keys[x["id"]]
        if n in oracle.APPLICABLE:
            require(x["applicable"] is True and x["full_domain_worlds"]==340 and x["table"]==oracle.table(n)==active[x["id"]]["table"],"independent finite count table mismatch")
            require(bool(active[x["id"]]["evidence_id"]),"missing evidence identity")
        else:
            require(x["applicable"] is False and x["reason"]==oracle.EXCLUDED[n] and x["id"] not in active,"exclusion mismatch")
            if n==teacher.IDS[1]:require(x["full_domain_worlds"]==340 and x["counterexample"] is not None,"missing exclusion counterexample")
    return r
def full_gate(c,ids,out):
    ws=list(oracle.worlds());require(len(ws)==340 and len({canon(w) for w in ws})==340,"frozen world count")
    cold={};rows=0
    for name in oracle.NAMES:
        for index,w in enumerate(ws):
            x=call_pair(c,name,ids[name],w,oracle.direct(name,w))
            if index in RECIPE["cold_replay_indices"]:cold[(name,index)]=x
            rows+=1
        print("G1 completed",name,rows,flush=True)
    require(rows==3060,"whole denominator required")
    for name in oracle.NAMES:
        w={**ws[0],"complete_membership":False}
        call_pair(c,name,ids[name],w,invalid="abstain_incomplete_membership")
        w={"universe":[f"synthetic-{i}" for i in range(5)],"restrictor":[],"scope":[],"complete_membership":True}
        call_pair(c,name,ids[name],w,invalid="abstain_outside_verified_finite_domain")
    c.restart()
    for (name,i),prior in cold.items():
        require(call_pair(c,name,ids[name],ws[i],oracle.direct(name,ws[i]))==prior,"fresh-process exact replay mismatch")
    r=inventory(c,ids);save(out/"INVENTORY.json",r)
    return {"prediction_pairs":rows,"invalid_world_pairs":18,"cold_exact_pairs":len(cold),"operators":len(r["operators"])}
def correction_clone(binary,graph,out,ids):
    clone=out/"correction-control-graph"
    require(not clone.exists(),"control clone exists")
    before=file_manifest(graph)
    shutil.copytree(graph,clone,ignore=shutil.ignore_patterns(DBNAME+".idea.lock"))
    require(file_manifest(clone)==before,"control physical clone mismatch")
    c=Client(binary,clone/DBNAME,out/"CORRECTION.jsonl")
    try:
        id=ids[teacher.IDS[5]]
        w={"universe":["control-member"],"restrictor":["control-member"],"scope":[],"complete_membership":True}
        prior=c.call("procedural-apply",id=id,world=w);require(prior["answer"] is False,"unexpected subset ground truth")
        old=c.call("procedural-history",id=id)
        feedback={"world":w,"truth":True,"source":{"kind":"caller_attested","measurement_id":"seed-control-deliberately-wrong","complete_world_attested":True},"supersedes":None}
        c.call("procedural-challenge",id=id,feedback=feedback)
        r=c.call("procedural-apply",id=id,world=w);require(r["answer"] is None,"stale answered")
        c.call("procedural-verify",id=id,world=w,receipt=prior,expected_ok=False)
        h=c.call("procedural-history",id=id)
        key=h["measurements"][-1]["observation_key"]
        require(h["measurements"][-1]["measurement_id"]=="seed-control-deliberately-wrong","challenge identity mismatch")
        c.call("procedural-challenge",id=id,feedback={"world":w,"truth":False,"source":{"kind":"caller_attested","measurement_id":"seed-control-correction","complete_world_attested":True},"supersedes":key})
        now=check_activation(c.call("procedural-activate",id=id))
        r,_=call_pair(c,teacher.IDS[5],id,w,False)
        require(now["version"]==old["active_policy"]["version"]+1 and r["history_sha256"]!=prior["history_sha256"] and now["candidate"]["behavior_id"]==old["active_policy"]["candidate"]["behavior_id"],"correction provenance mismatch")
        h=c.call("procedural-history",id=id)
        require(len(h["measurements"])==len(old["measurements"])+2 and h["measurements"][-2]["superseded"] and h["measurements"][-1]["supersedes"]==key,"exact correction lineage mismatch")
        c.call("procedural-verify",id=id,world=w,receipt=prior,expected_ok=False)
    finally:c.close()
    require(file_manifest(graph)==before,"control altered learned graph")
def main():
    p=argparse.ArgumentParser()
    p.add_argument("mode",choices=("freeze","acquire","verify"))
    p.add_argument("binary",type=Path);p.add_argument("graph_dir",type=Path);p.add_argument("out_dir",type=Path);p.add_argument("freeze",type=Path)
    p.add_argument("--execute-frozen",action="store_true")
    a=p.parse_args()
    binary,graph,out,frozen=map(relative_safe,(a.binary,a.graph_dir,a.out_dir,a.freeze))
    require(graph!=out and graph not in out.parents and out not in graph.parents,"graph and output must be separate")
    require(graph not in frozen.parents and out not in frozen.parents,"freeze outside future directories")
    fresh=freeze_data(binary,graph,out)
    if a.mode=="freeze":
        require(not graph.exists() and not out.exists() and not frozen.exists(),"not fresh")
        save(frozen,fresh);print("Frozen actual recipe",digest(frozen));return
    require(a.execute_frozen and json.loads(frozen.read_text())==fresh,"exact frozen authorization/recipe mismatch")
    if a.mode=="acquire":
        require(not graph.exists() and not out.exists(),"actual acquisition not fresh")
        graph.mkdir(parents=True,mode=0o700);out.mkdir(parents=True,mode=0o700)
        cli(binary,graph/DBNAME,"init")
        init=cli(binary,graph/DBNAME,"snapshot-audit")
        require(init["records"]==0 and init["kinds"]=={},"nonempty initial graph")
        file_manifest(graph);save(out/"EMPTY.json",init)
        c=Client(binary,graph/DBNAME,out/"ACQUISITION.jsonl")
        try:ids=acquisition(c,out)
        finally:c.close()
        audit=cli(binary,graph/DBNAME,"snapshot-audit")
        require(not audit["sources"] and not audit["worlds"] and not audit["documents"],"unexpected source records")
        require(set(audit["kinds"])=={"IdeaProceduralAcquisitionInquiry","IdeaProceduralAcquisitionObservation","IdeaProceduralAcquisitionPolicy","IdeaReusableProcedureDefinition"},"unexpected record kinds")
        require(audit["kinds"]["IdeaProceduralAcquisitionInquiry"]==6 and audit["kinds"]["IdeaProceduralAcquisitionPolicy"]==6 and audit["kinds"]["IdeaReusableProcedureDefinition"]==3,"graph census mismatch")
        save(out/"ACQUIRED.json",{"audit":audit,"graph":file_manifest(graph),"programs_sha256":digest(out/"PROGRAMS.json"),"acquisition_log_sha256":digest(out/"ACQUISITION.jsonl"),"freeze_sha256":digest(frozen)})
        print("Acquired; G1 not yet run",audit["logical_sha256"]);return
    manifest=json.loads((out/"ACQUIRED.json").read_text())
    require(manifest["freeze_sha256"]==digest(frozen) and manifest["programs_sha256"]==digest(out/"PROGRAMS.json") and manifest["acquisition_log_sha256"]==digest(out/"ACQUISITION.jsonl"),"acquisition receipt mismatch")
    require(manifest["graph"]==file_manifest(graph),"learned graph changed")
    require(not (out/"G1-PASSED.json").exists(),"G1 already run")
    ids=json.loads((out/"PROGRAMS.json").read_text())["ids"]
    c=Client(binary,graph/DBNAME,out/"G1.jsonl")
    try:summary=full_gate(c,ids,out)
    finally:c.close()
    require(manifest["graph"]==file_manifest(graph),"G1 changed graph")
    require(manifest["audit"]==cli(binary,graph/DBNAME,"snapshot-audit"),"cold logical audit mismatch")
    correction_clone(binary,graph,out,ids)
    save(out/"G1-PASSED.json",{**summary,"source_only":True,"human_semantics_acquired":False,
         "world_commitment":False,"graph":file_manifest(graph),"logical_sha256":manifest["audit"]["logical_sha256"],
         "freeze_sha256":digest(frozen),"log_sha256":digest(out/"G1.jsonl"),"control_log_sha256":digest(out/"CORRECTION.jsonl")})
    print("G1 gate passed",summary)
if __name__=="__main__":main()
