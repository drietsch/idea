#!/usr/bin/env python3
"""Prospectively frozen G1 partition runner. No execution at import time."""
import argparse, contextlib, fcntl, json, os, shutil, sys, tempfile
from pathlib import Path
HERE=Path(__file__).resolve().parent
FRESH=HERE.parent/"fresh"
sys.path.insert(0,str(FRESH))
import driver as base
import oracle

R=json.loads((HERE/"recipe.json").read_text())
STAGED=("recipe.json","partition.py","README.md")
req=base.require
sha=base.digest
canon=base.canon
load=lambda p:json.loads(p.read_bytes())
def durable(path,value):
    req(not path.exists(),"refusing replacement: "+str(path))
    fd,tmp=tempfile.mkstemp(prefix=".pending-",dir=path.parent)
    try:
        with os.fdopen(fd,"wb") as f:f.write(canon(value)+b"\n");f.flush();os.fsync(f.fileno())
        os.link(tmp,path)  # exclusive publish, never overwrites a completed pair
        d=os.open(path.parent,os.O_RDONLY)
        try:os.fsync(d)
        finally:os.close(d)
    finally:
        if os.path.exists(tmp):os.unlink(tmp)
def staged():
    result={f:sha(HERE/f) for f in STAGED}
    req(load(HERE/"RECIPE-FREEZE.json")["files"]==result,"partition recipe changed")
    return result
def pinned(g0,out):
    req(sha(g0)==R["g0_freeze_sha256"],"wrong actual G0 freeze")
    g=load(g0);binary=base.relative_safe(Path(g["binary"]));graph=base.relative_safe(Path(g["graph_dir"]));logs=base.relative_safe(Path(g["out_dir"]))
    req(base.freeze_data(binary,graph,logs)==g,"old actual G0 source/binary/recipe freeze drift")
    a=load(logs/"ACQUIRED.json")
    req(a["freeze_sha256"]==sha(g0) and a["audit"]["logical_sha256"]==R["g0_logical_sha256"] and a["audit"]["records"]==R["g0_records"],"G0 logical pin mismatch")
    req(base.file_manifest(graph)==a["graph"] and sha(logs/"PROGRAMS.json")==a["programs_sha256"] and sha(logs/"ACQUISITION.jsonl")==a["acquisition_log_sha256"],"G0 acquisition source changed")
    ids=load(logs/"PROGRAMS.json")["ids"]
    req(list(sorted(ids))==list(sorted(oracle.NAMES)) and len(set(ids.values()))==9,"program inventory identity mismatch")
    req(all(n==ids[n] for n in oracle.IDS),"unexpected inquiry ID")
    req(graph!=out and graph not in out.parents and out not in graph.parents and logs!=out and logs not in out.parents and out not in logs.parents,"output overlaps G0 files")
    return {"schema":"idea-g1-partitioned-actual-freeze-v1","g0_path":str(g0),"g0_sha256":sha(g0),
      "g0_acquired_sha256":sha(logs/"ACQUIRED.json"),"graph":str(graph),"graph_files":a["graph"],"audit":a["audit"],
      "programs":ids,"programs_sha256":a["programs_sha256"],"acquisition_log_sha256":a["acquisition_log_sha256"],
      "binary":str(binary),"binary_sha256":g["binary_sha256"],"source_files":g["source_files"],
      "original_staged":g["staged"],"recipe_file_sha256":sha(HERE/"RECIPE-FREEZE.json"),
      "partitioned_staged":staged(),"recipe":R,"out":str(out)}
def check_primary(f):
    graph=Path(f["graph"]);req(base.file_manifest(graph)==f["graph_files"],"original clean G0 graph changed")
def mkdir(p):
    p.mkdir(parents=True,exist_ok=True,mode=0o700);req(p.is_dir() and not p.is_symlink(),"directory unsafe")
@contextlib.contextmanager
def lock(d):
    mkdir(d);p=d/"worker.lock"
    with p.open("ab") as h:
        fcntl.flock(h,fcntl.LOCK_EX|fcntl.LOCK_NB)
        yield
def attempt(d,f):
    root=d/"attempts";mkdir(root)
    existing=[p for p in root.iterdir() if p.name.startswith("attempt-")]
    n=0 if not existing else max(int(p.name[8:]) for p in existing)+1
    a=root/f"attempt-{n:04d}";a.mkdir(mode=0o700)
    clone=a/"graph";shutil.copytree(Path(f["graph"]),clone,ignore=shutil.ignore_patterns(base.DBNAME+".idea.lock"))
    req(base.file_manifest(clone)==f["graph_files"],"exact physical G0 clone mismatch")
    audit=base.cli(Path(f["binary"]),clone/base.DBNAME,"snapshot-audit")
    req(audit==f["audit"] and base.file_manifest(clone)==f["graph_files"],"cold clone census/logical changed")
    durable(a/"START.json",{"graph":f["graph_files"],"audit":audit,"attempt":a.name})
    return a,clone,base.Client(Path(f["binary"]),clone/base.DBNAME,a/"RPC.jsonl")
def finish(a,clone,f):
    req(base.file_manifest(clone)==f["graph_files"],"query-only clone changed physically")
    audit=base.cli(Path(f["binary"]),clone/base.DBNAME,"snapshot-audit")
    req(audit==f["audit"] and base.file_manifest(clone)==f["graph_files"],"clone post-audit changed")
    check_primary(f)
    durable(a/"END.json",{"graph":f["graph_files"],"audit":audit,"rpc_sha256":sha(a/"RPC.jsonl")})
def expected_names():
    return tuple(oracle.NAMES)
def worlds():
    w=list(oracle.worlds());req(len(w)==340 and len({canon(x)for x in w})==340,"frozen world generator mismatch");return w
def pair_key(name,i):
    return f"{expected_names().index(name):02d}-{i:03d}.json"
def read_rpc(root,p):
    ap=root/p["attempt"]
    req(ap.parent==root and ap.is_dir() and not ap.is_symlink(),"invalid receipt attempt")
    raw=ap/"RPC.jsonl";offset,n=p["offset"],p["length"]
    req(isinstance(offset,int) and not isinstance(offset,bool) and offset>=0 and isinstance(n,int) and 0<n<=16*1024*1024,"receipt offset/size invalid")
    with raw.open("rb")as f:f.seek(offset);sl=f.read(n)
    req(len(sl)==n and sl.endswith(b"\n"),"incomplete RPC rows")
    lines=sl.splitlines();req(len(lines)==2,"exact apply+verify rows required")
    return [json.loads(l)for l in lines]
def exact_world(w):
    return {**w,**{k:sorted(w[k])for k in ("universe","restrictor","scope")}}
def validate_pair(pair,root,f,name,index,w,invalid=None):
    req(set(pair)=={"schema","program","index","world","invalid","attempt","offset","length","apply","verify"},
        "pair receipt keys")
    req(pair["schema"]=="idea-g1-pair-v1" and pair["program"]==name and pair["index"]==index and pair["world"]==w and pair["invalid"]==invalid,
        "pair identity/denominator mismatch")
    rows=read_rpc(root,pair)
    id=f["programs"][name];j=name in oracle.IDS;r=pair["apply"];v=pair["verify"]
    op="procedural" if j else "procedure"
    req(rows==[{"request":{"op":op+"-apply","id":id,"world":w},"reply":{"ok":True,"result":r}},
               {"request":{"op":op+"-verify","id":id,"world":w,"receipt":r},"reply":{"ok":True,"result":v}}],
        "persisted RPC request/full reply mismatch")
    req(r["canonical_world"]==exact_world(w) and (r["id"] if j else r["procedure_id"])==id,"proof request binding")
    req(r["world_commitment"] is False and r["human_semantics_acquired"] is False,"authority exceeded")
    if invalid is not None:
        req(r["status"]==invalid and r["answer"] is None and (j or r["result"] is None),"refusal mismatch")
    else:
        expected=oracle.direct(name,w)
        req(r["status"]==("conditional_bounded_operational_prediction" if j else "conditional_bounded_procedure_result"),"wrong prediction status")
        req((r["independent_operational_calculation_checked"] if j else r["independent_exact_world_substitution_checked"]) is True,"independent path absent")
        if j: req(r["calculation"]["checked_domain_world_count"]==340 and r["calculation"]["answer"] is expected and r["calculation"]["independent_direct_AST_answer"] is expected and r["calculation"]["catalog_behavior_answer"] is expected,"A9j direct/proof mismatch")
        if name=="intersection-nat":req(r["result"]=={"type":"nat","value":expected} and r["answer"] is None,"Nat mismatch")
        else:
            req(r["answer"] is expected,"Boolean mismatch")
            if not j:req(r["result"]=={"type":"bool","value":expected},"typed Bool mismatch")
    req(v["verified"] is True and v["prediction_checked"] is (invalid is None) and v["answer"]==r["answer"] and (j or v["result"]==r["result"]), "verify mismatch")
    req(v["world_commitment"] is False and v["human_semantics_acquired"] is False,"verify authority exceeded")
    req(v["status"]==("verified_exact_current_bounded_operational_receipt" if j else "verified_exact_current_bounded_procedure_receipt"),"verification status")
    return r,v
def one_pair(c,a,f,name,index,w,path,invalid=None):
    start=c.log.tell();r,v=base.call_pair(c,name,f["programs"][name],w,None if invalid else oracle.direct(name,w),invalid)
    c.log.flush();os.fsync(c.log.fileno());end=c.log.tell()
    p={"schema":"idea-g1-pair-v1","program":name,"index":index,"world":w,"invalid":invalid,"attempt":a.name,"offset":start,"length":end-start,"apply":r,"verify":v}
    validate_pair(p,a.parent,f,name,index,w,invalid)
    durable(path,p)
    return r,v
def audit_pair_dir(d,f,expected):
    pairs=d/"pairs";req(pairs.is_dir(),"pair directory missing")
    keys={key for key,_,_,_,_ in expected}
    files={p.name for p in pairs.iterdir() if p.is_file() and p.suffix==".json"}
    req(files==keys,"pair denominator incomplete/extra")
    out={}
    for key,name,i,w,invalid in expected:
        p=load(pairs/key)
        out[key]=validate_pair(p,d/"attempts",f,name,i,w,invalid)
    return out
def expected_shard(sh):
    w=worlds();lo,hi=R["shard_world_ranges"][sh]
    return [(pair_key(name,i),name,i,w[i],None) for name in expected_names() for i in range(lo,hi)]
def verify_attempts(d,f,expected):
    # Every completed pair references an attempt with a successful cold pre-audit.
    # An interrupted attempt may lack END; its already durable completed pairs stay eligible
    # only if its exact private clone remains byte-identical and cold audit was pinned.
    referenced={load(d/"pairs"/key)["attempt"]for key,*_ in expected}
    for name in referenced:
        a=d/"attempts"/name;s=load(a/"START.json")
        req(s=={"graph":f["graph_files"],"audit":f["audit"],"attempt":name},"attempt cold pre-audit mismatch")
        req(base.file_manifest(a/"graph")==f["graph_files"],"interrupted/completed clone changed")
        if (a/"END.json").exists():
            e=load(a/"END.json");req(e=={"graph":f["graph_files"],"audit":f["audit"],"rpc_sha256":sha(a/"RPC.jsonl")},"attempt final audit/log mismatch")
def shard(f,out,sh):
    req(0<=sh<10,"fixed shard index 0..9")
    d=out/f"shard-{sh:02d}";exp=expected_shard(sh);req(len(exp)==306,"shard denominator")
    with lock(d):
        mkdir(d/"pairs")
        for key,name,i,w,inv in exp:
            path=d/"pairs"/key
            if path.exists():validate_pair(load(path),d/"attempts",f,name,i,w,inv)
        if (d/"COMPLETE.json").exists():
            audit_pair_dir(d,f,exp);verify_attempts(d,f,exp);return
        missing=[x for x in exp if not (d/"pairs"/x[0]).exists()]
        if missing:
            a,clone,c=attempt(d,f)
            try:
                for key,name,i,w,inv in missing:one_pair(c,a,f,name,i,w,d/"pairs"/key,inv)
            finally:c.close()
            finish(a,clone,f)
        audit_pair_dir(d,f,exp);verify_attempts(d,f,exp);check_primary(f)
        durable(d/"COMPLETE.json",{"shard":sh,"pairs":306,"range":R["shard_world_ranges"][sh],
          "pair_hashes":{key:sha(d/"pairs"/key)for key,*_ in exp},"g0_logical_sha256":R["g0_logical_sha256"]})
        print("Completed shard",sh,"306 exact pairs",flush=True)
def controls_expected():
    ws=worlds();out=[]
    for name in expected_names():
        out.append((pair_key(name,340),name,340,{**ws[0],"complete_membership":False},"abstain_incomplete_membership"))
        out.append((pair_key(name,341),name,341,{"universe":[f"synthetic-{i}"for i in range(5)],"restrictor":[],"scope":[],"complete_membership":True},"abstain_outside_verified_finite_domain"))
        for i in R["cold_replay_indices"]:out.append((pair_key(name,i),name,i,ws[i],None))
    return out
def audit_complete_shards(f,out):
    for sh in range(10):
        d=out/f"shard-{sh:02d}";exp=expected_shard(sh)
        end=load(d/"COMPLETE.json")
        req(end=={"shard":sh,"pairs":306,"range":R["shard_world_ranges"][sh],
          "pair_hashes":{key:sha(d/"pairs"/key)for key,*_ in exp},"g0_logical_sha256":R["g0_logical_sha256"]},"completed shard commitments changed")
        audit_pair_dir(d,f,exp);verify_attempts(d,f,exp)
def controls(f,out):
    audit_complete_shards(f,out)
    d=out/"controls";exp=controls_expected();req(len(exp)==45,"control denominator")
    with lock(d):
        mkdir(d/"pairs")
        # A separate cold process per resumed attempt and restart before cold prediction group.
        for key,name,i,w,inv in exp:
            path=d/"pairs"/key
            if path.exists():validate_pair(load(path),d/"attempts",f,name,i,w,inv)
        if (d/"COMPLETE.json").exists():
            audit_pair_dir(d,f,exp);verify_attempts(d,f,exp);return
        missing=[x for x in exp if not (d/"pairs"/x[0]).exists()]
        if missing:
            a,clone,c=attempt(d,f)
            try:
                for key,name,i,w,inv in missing:
                    if inv is None:c.restart()
                    result=one_pair(c,a,f,name,i,w,d/"pairs"/key,inv)
                    if inv is None:
                        s=out/f"shard-{i//34:02d}";p=load(s/"pairs"/key)
                        req(result==validate_pair(p,s/"attempts",f,name,i,w),"cold exact receipt differs")
            finally:c.close()
            finish(a,clone,f)
        # Separate full inventory and correction control, each completed atomically in an attempt.
        # If interrupted, preserve entire attempt and regenerate from the exact clean graph.
        if not (d/"EXTRA.json").exists():
            a,clone,c=attempt(d,f)
            try:
                start=c.log.tell();inv=base.inventory(c,f["programs"]);c.log.flush();os.fsync(c.log.fileno());end=c.log.tell()
                durable(a/"INVENTORY.json",inv)
            finally:c.close()
            finish(a,clone,f)
            base.correction_clone(Path(f["binary"]),clone,a,f["programs"])
            req(base.file_manifest(clone)==f["graph_files"],"correction altered read-only clone")
            durable(d/"EXTRA.json",{"attempt":a.name,"inventory_sha256":sha(a/"INVENTORY.json"),
                "inventory_rpc_offset":start,"inventory_rpc_length":end-start,
                "correction_log_sha256":sha(a/"CORRECTION.jsonl"),"correction_graph":base.file_manifest(a/"correction-control-graph")})
        audit_controls(f,out)
        durable(d/"COMPLETE.json",{"pair_hashes":{key:sha(d/"pairs"/key)for key,*_ in exp},"extra_sha256":sha(d/"EXTRA.json"),"refusal_pairs":18,"cold_pairs":27})
        print("Controls complete: 18 refusal + 27 cold + inventory/correction",flush=True)
def audit_controls(f,out):
    d=out/"controls";exp=controls_expected()
    audit_pair_dir(d,f,exp);verify_attempts(d,f,exp)
    for key,name,i,w,iv in exp:
        if iv is None:
            v=validate_pair(load(d/"pairs"/key),d/"attempts",f,name,i,w)
            shard=out/f"shard-{i//34:02d}"
            req(v==validate_pair(load(shard/"pairs"/key),shard/"attempts",f,name,i,w),"cold receipt mismatch")
    ext=load(d/"EXTRA.json");a=d/"attempts"/ext["attempt"]
    req(a.parent==d/"attempts" and a.is_dir() and not a.is_symlink(),"invalid extra attempt")
    inv=load(a/"INVENTORY.json")
    req(sha(a/"INVENTORY.json")==ext["inventory_sha256"] and sha(a/"CORRECTION.jsonl")==ext["correction_log_sha256"] and base.file_manifest(a/"correction-control-graph")==ext["correction_graph"],"extra controls changed")
    req(base.file_manifest(a/"graph")==f["graph_files"],"extra clean clone changed")
    e=load(a/"END.json");req(e["rpc_sha256"]==sha(a/"RPC.jsonl") and e["audit"]==f["audit"] and e["graph"]==f["graph_files"],"extra inventory attempt not complete")
    with (a/"RPC.jsonl").open("rb")as h:h.seek(ext["inventory_rpc_offset"]);row=json.loads(h.read(ext["inventory_rpc_length"]))
    req(row=={"request":{"op":"a9x-procedure-inventory"},"reply":{"ok":True,"result":inv}},"inventory exact wire receipt mismatch")
    # Independent offline review of raw inventory, not merely trusting staged driver return.
    keys={("a9j:" if n in oracle.IDS else "a9l:")+i:n for n,i in f["programs"].items()}
    rows=inv["full_inventory"];ops={x["id"]:x for x in inv["operators"]}
    req(inv["complete_inventory_replayed"] is True and inv["independent_program_proofs_replayed_this_request"] is True and len(rows)==9 and set(x["id"] for x in rows)==set(keys) and len(ops)==7,"inventory denominator mismatch")
    for x in rows:
        n=keys[x["id"]]
        if n in oracle.APPLICABLE:req(x["applicable"] is True and x["full_domain_worlds"]==340 and x["table"]==oracle.table(n)==ops[x["id"]]["table"] and ops[x["id"]]["evidence_id"],"inventory formula mismatch")
        else:req(x["applicable"] is False and x["reason"]==oracle.EXCLUDED[n] and x["id"] not in ops,"inventory exclusion mismatch")
    # Correction clone's exact ordered original RPC log; verify challenge, old-receipt rejection,
    # correction linkage, activation version and restored proof, including second rejection.
    rs=[json.loads(x)for x in (a/"CORRECTION.jsonl").read_bytes().splitlines()]
    names=[x["request"]["op"]for x in rs]
    req(names==["procedural-apply","procedural-history","procedural-challenge","procedural-apply","procedural-verify","procedural-history","procedural-challenge","procedural-activate","procedural-apply","procedural-verify","procedural-history","procedural-verify"],"correction ordered RPC denominator")
    req([i for i,x in enumerate(rs)if x["reply"]["ok"] is False]==[4,11],"stale verify did not refuse exactly")
    vals=[x["reply"].get("result") for x in rs]
    q=[x["request"]for x in rs]
    req(vals[0]["answer"] is False and vals[3]["answer"] is None and vals[8]["answer"] is False and vals[9]["verified"] is True,"correction truth/proof failure")
    req(q[2]["feedback"]["truth"] is True and q[6]["feedback"]["truth"] is False and q[6]["feedback"]["supersedes"]==vals[5]["measurements"][-1]["observation_key"],"correction witness linkage mismatch")
    req(vals[7]["active_policy"]["version"]==vals[1]["active_policy"]["version"]+1 and vals[7]["active_policy"]["candidate"]["behavior_id"]==vals[1]["active_policy"]["candidate"]["behavior_id"] and vals[8]["history_sha256"]!=vals[0]["history_sha256"],"correction policy replay mismatch")
    req(len(vals[10]["measurements"])==len(vals[1]["measurements"])+2 and vals[10]["measurements"][-2]["superseded"] and vals[10]["measurements"][-1]["supersedes"]==q[6]["feedback"]["supersedes"],"correction history mismatch")
    req(q[4]["receipt"]==q[11]["receipt"]==vals[0],"wrong stale receipt checked")
def finalize(f,out,frozen):
    with lock(out/"final"):
        req(not (out/"G1-PASSED.json").exists(),"G1 final already exists")
        audit_complete_shards(f,out);audit_controls(f,out)
        d=out/"controls";exp=controls_expected();end=load(d/"COMPLETE.json")
        req(end=={"pair_hashes":{key:sha(d/"pairs"/key)for key,*_ in exp},"extra_sha256":sha(d/"EXTRA.json"),"refusal_pairs":18,"cold_pairs":27},"control commitments mismatch")
        check_primary(f)
        durable(out/"G1-PASSED.json",{"prediction_pairs":3060,"invalid_world_pairs":18,"cold_exact_pairs":27,"operators":7,"raw_inventory":9,
         "correction_control":True,"whole_audit":True,"partial_score":False,"no_clean_g0_write":True,"g0_logical_sha256":R["g0_logical_sha256"],
         "freeze_sha256":sha(frozen),"shard_commits":{str(i):sha(out/f"shard-{i:02d}"/"COMPLETE.json")for i in range(10)},
         "controls_sha256":sha(d/"COMPLETE.json"),"synthetic_only":True,"human_semantics_acquired":False,"world_commitment":False})
        print("G1 whole gate passed")
def main():
    p=argparse.ArgumentParser();p.add_argument("mode",choices=("freeze","shard","controls","finalize"))
    p.add_argument("g0_freeze",type=Path);p.add_argument("out",type=Path);p.add_argument("g1_freeze",type=Path)
    p.add_argument("--shard",type=int);p.add_argument("--execute-frozen",action="store_true");a=p.parse_args()
    g0,out,frozen=map(base.relative_safe,(a.g0_freeze,a.out,a.g1_freeze));req(out not in frozen.parents and frozen!=out,"freeze outside output")
    f=pinned(g0,out)
    if a.mode=="freeze":
        req(not out.exists() and not frozen.exists(),"not new G1 output/freeze")
        durable(frozen,f);print("Frozen partitioned G1",sha(frozen));return
    req(a.execute_frozen and load(frozen)==f,"exact frozen authorization mismatch")
    mkdir(out)
    if a.mode=="shard":req(a.shard is not None,"missing shard");shard(f,out,a.shard)
    elif a.mode=="controls":controls(f,out)
    else:finalize(f,out,frozen)
if __name__=="__main__":main()
