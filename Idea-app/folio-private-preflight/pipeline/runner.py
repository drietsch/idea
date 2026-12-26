#!/usr/bin/env python3
"""Raw-only runner: imports no custodian/gold/oracle, receives no gold path."""
import argparse,subprocess,tempfile,time
from common import *
CAP_SECONDS=300
MAX_RECEIPT=32*1024*1024
def cli(binary,graph,command,args=()):
    start=time.monotonic()
    try:
        proc=subprocess.run([str(binary),str(graph/"idea.grafeo"),command,*map(str,args)],
                            capture_output=True,timeout=CAP_SECONDS,check=False)
        row={"seconds":time.monotonic()-start,"returncode":proc.returncode,"stdout_sha256":hashlib.sha256(proc.stdout).hexdigest(),"stderr_sha256":hashlib.sha256(proc.stderr).hexdigest()}
        if proc.returncode!=0:
            row.update(status="cli_refusal_or_error",stderr=proc.stderr.decode("utf8","replace")[:32768])
        elif len(proc.stdout)>MAX_RECEIPT:
            row.update(status="receipt_over_budget")
        else:
            try:row.update(status="ok",result=strict_json(proc.stdout))
            except (ValueError,TypeError):row.update(status="invalid_json_receipt")
        return row
    except subprocess.TimeoutExpired:
        return {"status":"timeout","seconds":time.monotonic()-start}
def validate_raw(x):
    require(set(x)=={"uid","request","request_sha256"}and isinstance(x["uid"],str),"raw_row_schema")
    q=x["request"];require(set(q)=={"premises","conclusion","mode"}and q["mode"]=="controlled_literal_v1","raw_contract")
    require(isinstance(q["premises"],list)and all(isinstance(s,str)for s in q["premises"])and isinstance(q["conclusion"],str),"raw_field_type")
    require(digest(q)==x["request_sha256"],"raw_payload_digest")
def check_receipt(v):
    require(v["schema"]=="idea-a9e-english-inference-v1"and v["mode"]=="controlled_literal_v1","receipt_schema")
    require(v["world_commitment"]is False and v["asserted_world_fact"]is False and v["raw_text_persisted"]is False and v["complete_english_understanding"]is False,"receipt_claimed_world_truth")
    c=v["compilation"]
    require(c["world_commitment"]is False and c["asserted_world_fact"]is False and c["semantic_correctness_verified"]is False,"compilation_claimed_truth")
    # Resource-limit preflight may have no source pins; any admitted typed
    # calculation must carry both independently qualified TRAIN source pins.
    if v["status"]in ANSWER:
        require(v["formal_status"]==ANSWER[v["status"]]and v["formal_result"]["formal_status"]==v["formal_status"],"formal_status_disagrees")
        require(c["status"]=="conditional_typed_candidate"and c["source_pins"]["syntax"]["split"]==c["source_pins"]["lexical"]["split"]=="train","missing_train_provenance")
        require(c["typed_request"] is not None,"missing_typed_candidate")
    else:
        require(v["status"] in ("abstain","unknown_resource_limit"),"unexpected_inference_status")
def evaluate_one(binary,graph,row,folder):
    validate_raw(row);q=row["request"]
    p=folder/"REQUEST.json";put(p,q)
    a=cli(binary,graph,"a9e-logic-infer",(p,))
    log={"uid":row["uid"],"request_sha256":row["request_sha256"],"infer":a,"replay":None,"verify":None,"status":"transport_or_cli_refusal"}
    if a["status"]!="ok":return log
    v=a["result"]
    try:check_receipt(v)
    except (ValueError,KeyError,TypeError):log["status"]="invalid_receipt";return log
    rp=folder/"RECEIPT.json";put(rp,v)
    check=cli(binary,graph,"a9e-logic-verify-english",(p,rp));log["verify"]=check
    cold=cli(binary,graph,"a9e-logic-infer",(p,));log["replay"]=cold
    if check["status"]!="ok"or cold["status"]!="ok"or cold["result"]!=v:
        log["status"]="replay_failure";return log
    verified=check["result"]
    if verified.get("schema")!="idea-a9e-english-verification-v1"or verified.get("status")!="verified_exact_candidate_replay"or verified.get("compilation_replayed")is not True or verified.get("semantic_correctness_proven")is not False or verified.get("world_commitment")is not False:
        log["status"]="replay_failure";return log
    log["status"]="verified_answer"if v["status"]in ANSWER else "verified_abstention"
    return log
def main():
    a=argparse.ArgumentParser()
    for x in ("f0","f2","raw_only","binary","graph","output"):a.add_argument(x,type=Path)
    a.add_argument("--start",type=int,required=True);a.add_argument("--count",type=int,required=True)
    p=a.parse_args();f=verify_f0(p.f0);s=read(p.f2)
    require(s["schema"]=="folio-private-f2-v1"and s["f0_sha256"]==sha(p.f0)and s["raw_only_sha256"]==sha(p.raw_only)and s["candidate_outputs_accessed"]is False,"raw_qualification_seal")
    rows=read(p.raw_only);require([x["uid"]for x in rows]==s["eligible_ids"],"raw_order_or_population")
    require(0<=p.start<len(rows)and 1<=p.count<=20 and p.start+p.count<=len(rows),"shard_range")
    for x in rows:validate_raw(x)
    pin=read(BASE/"SOURCE-ONLY-PIN.json");verify_candidate(pin,p.binary,p.graph);physical=file_manifest(p.graph)
    private_dir(p.output)
    before=cli(p.binary,p.graph,"snapshot-audit")
    require(before["status"]=="ok"and before["result"]["logical_sha256"]==f["graph_logical_sha256"]and before["result"]["records"]==f["graph_records"],"graph_logical_generation")
    put(p.output/"INPUT.json",{"f0_sha256":sha(p.f0),"f2_sha256":sha(p.f2),"ids":[r["uid"]for r in rows[p.start:p.start+p.count]],"physical":physical,"before":before})
    counts={}
    for i,row in enumerate(rows[p.start:p.start+p.count],p.start):
        folder=p.output/f"row-{i:04d}";private_dir(folder)
        r=evaluate_one(p.binary,p.graph,row,folder);put(folder/"RPC.json",r)
        counts[r["status"]]=counts.get(r["status"],0)+1
    after=cli(p.binary,p.graph,"snapshot-audit")
    require(after["status"]=="ok"and after["result"]["logical_sha256"]==f["graph_logical_sha256"]and after["result"]["records"]==f["graph_records"]and file_manifest(p.graph)==physical,"graph_mutated")
    seal={"schema":"folio-private-raw-shard-v1","f0_sha256":sha(p.f0),"f2_sha256":sha(p.f2),"start":p.start,"count":p.count,
       "ids":[x["uid"]for x in rows[p.start:p.start+p.count]],"counts":counts,"no_graph_write":True,"after":after,
       "rpc_sha256":{f"row-{i:04d}/RPC.json":sha(p.output/f"row-{i:04d}"/"RPC.json")for i in range(p.start,p.start+p.count)}}
    put(p.output/"SEALED.json",seal);print(canon({"start":p.start,"count":p.count,"status_counts":counts}).decode())
if __name__=="__main__":main()
