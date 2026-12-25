#!/usr/bin/env python3
"""Actual CLI/protocol authored development smoke. No independent data."""
import argparse,hashlib,json,pathlib,subprocess
P=pathlib.Path
a=argparse.ArgumentParser()
a.add_argument("engine");a.add_argument("db");a.add_argument("out")
a=a.parse_args();d=P(__file__).parent
fixture=json.loads((d/"authored-fixture.json").read_text())
db=P(a.db);out=P(a.out);out.mkdir(parents=True,exist_ok=False)
def rpc(op,**kwargs):
    r=subprocess.run([a.engine,str(db),"serve"],input=json.dumps({"op":op,**kwargs},ensure_ascii=False)+"\n",
                     encoding="utf-8",capture_output=True,check=True)
    y=json.loads(r.stdout);assert y["ok"],y
    return y["result"]
def save(name,v):
    (out/(name+".json")).write_text(json.dumps(v,ensure_ascii=False,indent=2))
    return v
def physical():
    return {f.relative_to(db.parent).as_posix():hashlib.sha256(f.read_bytes()).hexdigest()
            for f in db.parent.rglob("*") if f.is_file() and not f.name.endswith(".lock")}
pid="a9k-development-policy"
train=save("trained",rpc("a9-attention-train",id=pid,spec=fixture["training"]))
assert train["policy"]["table"][0]["priority"]=="supported_useful",train
before=physical()
rt=fixture["runtime"]
passage=rt["prefix"]+"\n\n"+rt["barrier_character"]*rt["barrier_count"]+".\n\n"+rt["suffix"]
question=rt["question"]
reqs={"document":{"mode":"document","call_budget":1},"lexical":{"mode":"lexical","call_budget":1},
      "learned":{"mode":"learned","attention_policy_id":pid,"call_budget":1}}
results={}
for k,request in reqs.items():
    plan=save(k+"-plan",rpc("a9-attention-plan",passage=passage,question=question,request=request))
    assert plan["reader_calls"]==0
    v=save(k,rpc("a9-read-evidence-windows-attention",passage=passage,question=question,request=request))
    results[k]=v
    assert v["scheduled_local_calls"]==1 and v["verified_answers"]==[] and not v["globally_verified"]
assert results["document"]["evaluation_order"]==results["lexical"]["evaluation_order"]==[0,1]
v=results["learned"];assert v["evaluation_order"]==[1,0] and v["windows"][1]["attempt_sequence"]==1
assert all(not results[k]["local_evidence_candidates"] for k in ("document","lexical"))
assert v["local_evidence_candidates"][0]["answer_spans"][0]["text"]=="Oril"
w=v["windows"][1]["original_range"]
local=passage.encode()[w["start_byte"]:w["end_byte"]].decode()
direct=save("direct",rpc("a9-read-evidence",passage=local,question=question))
assert v["windows"][1]["local_receipt"]==direct
# Both windows admitted, same local candidates despite schedule order.
doc2=save("document-k2",rpc("a9-read-evidence-windows-attention",passage=passage,question=question,request={"mode":"document","call_budget":2}))
learn2=save("learned-k2",rpc("a9-read-evidence-windows-attention",passage=passage,question=question,request={"mode":"learned","attention_policy_id":pid,"call_budget":2}))
assert doc2["local_evidence_candidates"]==learn2["local_evidence_candidates"]
assert [w["local_receipt"] for w in doc2["windows"]]==[w["local_receipt"] for w in learn2["windows"]]
old=save("default-unchanged",rpc("a9-read-evidence-windows",passage=passage,question=question))
assert "attention" not in old and "evaluation_order" not in old
assert old["local_evidence_candidates"]==doc2["local_evidence_candidates"]
lp=json.loads((out/"learned-plan.json").read_text())
pool={"attestation":"complete_planned_training_feature_pool_v1","call_budget":1,
      "documents":[{"source_sha256":lp["source_sha256"],"question_sha256":lp["question_sha256"],
                    "template_family_sha256":hashlib.sha256(b"a9k-active-family").hexdigest(),
                    "windows":[{"window_id_sha256":hashlib.sha256(w["window_id"].encode()).hexdigest(),
                     "window_index":w["window_index"],"bucket":w["attention_features"]["bucket"],
                     "distinct_content_overlap":w["attention_features"]["distinct_content_overlap"]}for w in lp["windows"]]}]}
next_case=save("active-next",rpc("a9-attention-next",spec=pool))
assert next_case["status"]=="attention_measurement_requested" and next_case["reader_calls"]==0 and next_case["top_k_membership_symmetric_difference"]==2
assert physical()==before,"runtime/plan changed physical non-lock files"
challenge=save("challenged",rpc("a9-attention-challenge",id=pid,new_id=pid+"-v2",spec=fixture["challenge"]))
assert challenge["policy"]["table"][0]["unknown"]==1 and challenge["prior_withdrawn"]
new=save("cold-status",rpc("a9-attention-status",id=pid+"-v2"));assert new["status"]=="attention_policy_valid"
old=save("stale-status",rpc("a9-attention-status",id=pid));assert old["status"]=="attention_policy_stale_or_challenged"
fallback=save("stale-fallback",rpc("a9-attention-plan",passage=passage,question=question,request=reqs["learned"]))
assert fallback["attention"]["fallback_reason"]=="stale_or_challenged_attention_policy"
summary={"authored_only":True,"train_useful":train["policy"]["table"][0]["useful"],
    "window_count":len(v["windows"]),"withheld_blocks":v["withheld_block_count"],"k1":{
      k:{"order":x["evaluation_order"],"calls":x["scheduled_local_calls"],"candidate_count":len(x["local_evidence_candidates"])}
      for k,x in results.items()},"k2_exact_candidate_and_receipt_parity":True,"direct_receipt_exact":True,
    "default_output_shape_unchanged":True,"runtime_non_lock_file_bytes_unchanged":len(before),
    "challenge_cold_valid":True,"former_policy_falls_back":True,"active_top_k_membership_symmetric_difference":2,"world_commitment":False}
save("SUMMARY",summary);print(json.dumps(summary,ensure_ascii=False))
