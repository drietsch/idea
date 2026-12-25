#!/usr/bin/env python3
"""Actual IDEA procedural CLI smoke using only a fresh disposable graph.

A single opaque composed controller, direct independent Python AST replay
over the declared 340-world operational domain, concrete counterexample,
current/cold receipts, and immutable challenge/correction. No corpus, held-out
rows, frozen evaluation graph or human-language semantics.
"""
import argparse,hashlib,json,pathlib,subprocess,time

ID="a9j-dev-composed"
PROFILE="two_pass_and_failure"
SPEC={"schema":"idea-a9j-procedural-spec-v1","operator_symbol":"opaque-composed-shift",
      "closed_grammar_domain_attested":True,"operational_domain":"finite_complete_set_world_1_to_4_v1",
      "grammar_version":"a9j-complete-two-literal-set-grammar-v1"}
def world(r,s):
    return {"universe":["probe-d","probe-b","probe-a","probe-c"],"restrictor":r,"scope":s,"complete_membership":True}
WORLDS=[
    world(["probe-c","probe-b","probe-a"],["probe-b","probe-a"]),
    world(["probe-c","probe-b","probe-a"],["probe-a"]),
    world([],["probe-d"]),
    world(["probe-d","probe-a","probe-b","probe-c"],["probe-d","probe-a","probe-b","probe-c"]),
]
def compact(x):return json.dumps(x,ensure_ascii=False,separators=(",",":"))
def digest(x):return hashlib.sha256(compact(x).encode()).hexdigest()
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def oracle(w):
    flags=[x in w["scope"] for x in w["restrictor"]]
    return flags.count(True)>=2 and flags.count(False)>0
def world_pool():
    p=[]
    for n in range(1,5):
        u=[f"j{i}" for i in range(n)]
        for code in range(4**n):
            k=code;r=[];s=[]
            for x in u:
                bits=k%4;k//=4
                if bits&1:r.append(x)
                if bits&2:s.append(x)
            p.append({"universe":u,"restrictor":r,"scope":s,"complete_membership":True})
    return p
def set_eval(e,w):
    op=e["op"]
    if op=="variable":
        assert set(e)=={"op","var"} and e["var"] in ("universe","restrictor","scope")
        return set(w[e["var"]]),{"op":op,"var":e["var"]},1,1
    assert set(e)=={"op","left","right"} and op in ("union","intersection","difference")
    a,b=e["left"],e["right"];variables=("universe","restrictor","scope")
    assert a!=b and a in variables and b in variables
    x,y=set(w[a]),set(w[b])
    return {"union":x|y,"intersection":x&y,"difference":x-y}[op],{"op":op,"left":a,"right":b},3,2
def nat_eval(e,w):
    op=e["op"]
    if op=="constant":
        assert set(e)=={"op","value"} and e["value"] in (0,1,2)
        return e["value"],{"op":op,"value":e["value"]},1,1
    assert op=="cardinality" and set(e)=={"op","set"}
    x,es,n,d=set_eval(e["set"],w)
    return len(x),{"op":op,"set":es},n+1,d+1
def atom_eval(e,w):
    op=e["op"];assert op in ("equal","greater_than") and set(e)=={"op","left","right"}
    a,aa,n,dep=nat_eval(e["left"],w);b,bb,m,deep=nat_eval(e["right"],w)
    assert aa!=bb and not (aa["op"]==bb["op"]=="constant")
    return (a==b if op=="equal" else a>b),{"op":op,"left":aa,"right":bb},1+n+m,1+max(dep,deep)
def literal_eval(e,w):
    op=e["op"];assert op in ("atom","not") and set(e)=={"op","atom"}
    a,aa,n,d=atom_eval(e["atom"],w);neg=op=="not"
    return not a if neg else a,{"op":op,"atom":aa},n+neg,d+neg
def ast_eval(p,w):
    op=p["op"]
    if op=="literal":
        assert set(p)=={"op","literal"}
        a,aa,n,d=literal_eval(p["literal"],w)
        return a,{"op":op,"literal":aa},n,d
    assert op in ("and","or") and set(p)=={"op","left","right"}
    a,aa,n,d=literal_eval(p["left"],w);b,bb,m,e=literal_eval(p["right"],w)
    assert aa!=bb
    return (a and b if op=="and" else a or b),{"op":op,"left":aa,"right":bb},1+n+m,1+max(d,e)
def verify_behavior(d):
    p=d["representative_ast"];words=[0]*6;checks=0
    for i,w in enumerate(world_pool()):
        t,canonical,n,depth=ast_eval(p,w)
        assert n==d["nodes"] and depth==d["depth"] and n<=21 and depth<=6
        assert digest(canonical)==d["representative_ast_sha256"]
        if t:words[i//64]|=1<<(i%64)
        checks+=1
    h=digest("".join(f"{n:016x}" for n in words))
    assert h==d["finite_behavior_sha256"] and d["behavior_id"]=="b-"+h
    return checks
def caller(mid):return {"kind":"caller_attested","measurement_id":mid,"complete_world_attested":True}
def challenge(w,t,mid,supersedes=None):
    return {"world":w,"truth":t,"source":caller(mid),"supersedes":supersedes}
def audit(binary,db):
    a=json.loads(subprocess.run([str(binary),str(db),"snapshot-audit"],check=True,capture_output=True,text=True).stdout)
    return {"records":a["records"],"logical_sha256":a["logical_sha256"],"physical_sha256":sha(db),"kinds":a["kinds"]}
class API:
    def __init__(self,b,db,trace,phase):
        self.proc=subprocess.Popen([str(b),str(db),"serve"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,bufsize=1)
        self.trace=trace;self.phase=phase
    def call(self,op,expect_error=False,**args):
        req={"op":op,**args};self.proc.stdin.write(json.dumps(req)+"\n");self.proc.stdin.flush()
        line=self.proc.stdout.readline()
        if not line:raise RuntimeError("empty IDEA response")
        res=json.loads(line);self.trace.append({"phase":self.phase,"request":req,"response":res})
        if expect_error:
            assert not res["ok"],f"expected rejection: {op}"
            return res.get("error")
        if not res["ok"]:raise RuntimeError(f"{op}: {res.get('error')}")
        return res["result"]
    def close(self):
        if self.proc.poll() is None:self.proc.stdin.close();assert self.proc.wait()==0
    def abort(self):
        if self.proc.poll() is None:self.proc.kill();self.proc.wait()
def measurement(history,mid):
    return next(x for x in history["measurements"] if x["measurement_id"]==mid)
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--binary",required=True,type=pathlib.Path)
    p.add_argument("--expected-binary-sha256",required=True);p.add_argument("--db",required=True,type=pathlib.Path)
    p.add_argument("--out",required=True,type=pathlib.Path);a=p.parse_args()
    b=a.binary.resolve();db=a.db.resolve()
    assert not db.exists(),"fresh disposable database required"
    assert sha(b)==a.expected_binary_sha256,"wrong immutable application binary"
    a.out.mkdir(parents=True,exist_ok=False);trace=[];api=None;started=time.monotonic()
    before=audit(b,db);assert before["records"]==0
    try:
        api=API(b,db,trace,"acquire")
        catalog=api.call("procedural-catalog")
        assert catalog["complete_finite_behavior_catalog"] and catalog["finite_behavior_classes"]==17496
        assert catalog["catalog_sha256"]=="62b461f432fc01af85f8fd1a2f93855e0f5948f144ea88d424fcca69f3108ac9"
        initial=api.call("procedural-start",id=ID,spec=SPEC);assert initial["survivor_count"]==17496
        next=api.call("procedural-next",id=ID);sel=next["selection"]
        assert sel["predicted_true_count"]==sel["predicted_false_count"]==8748
        witness=api.call("procedural-counterexample",left=sel["true_witness_behavior_id"],right=sel["false_witness_behavior_id"])
        assert witness["status"]=="finite_counterexample_verified"
        ce=witness["counterexample"];w=ce["experiment"]["world"]
        assert ast_eval(witness["left"]["representative_ast"],w)[0]==ce["left_answer"]
        assert ast_eval(witness["right"]["representative_ast"],w)[0]==ce["right_answer"]
        assert ce["left_answer"]!=ce["right_answer"]
        witness_checks=verify_behavior(witness["left"])+verify_behavior(witness["right"])
        x=api.call("procedural-simulate",id=ID,spec=SPEC,profile=PROFILE)
        assert x["activated"] and x["status"]["status"]=="active"
        status=x["status"];policy=status["active_policy"];candidate=policy["candidate"]
        assert status["survivor_count"]==1 and candidate["composite"] and candidate["nodes"]==13
        assert status["event_count"]==15 and policy["finite_program_proof"]["worlds_checked"]==340
        assert not status["human_semantics_acquired"] and not status["world_commitment"]
        checks=verify_behavior(candidate)
        assert all(ast_eval(candidate["representative_ast"],w)[0]==oracle(w) for w in world_pool())
        history=api.call("procedural-history",id=ID);assert history["active_policy"]==policy
        assert len(history["measurements"])==15
        for m in history["measurements"]:
            assert m["source_kind"]=="controlled_simulator" and not m["superseded"]
            assert m["truth"]==oracle(m["world"])==ast_eval(candidate["representative_ast"],m["world"])[0]
        receipts=[]
        for w in WORLDS:
            r=api.call("procedural-apply",id=ID,world=w)
            assert r["status"]=="conditional_bounded_operational_prediction" and r["answer"]==oracle(w)
            v=api.call("procedural-verify",id=ID,world=w,receipt=r)
            assert v["verified"] and v["prediction_checked"] and v["answer"]==r["answer"];receipts.append(r)
        larger=dict(WORLDS[0],universe=WORLDS[0]["universe"]+["probe-e"])
        incomplete=dict(WORLDS[0],complete_membership=False)
        for w,expected in [(larger,"abstain_outside_verified_finite_domain"),(incomplete,"abstain_incomplete_membership")]:
            r=api.call("procedural-apply",id=ID,world=w);assert r["status"]==expected and r["answer"] is None
            assert not api.call("procedural-verify",id=ID,world=w,receipt=r)["prediction_checked"]
        api.call("procedural-verify",id=ID,world=WORLDS[0],receipt=dict(receipts[0],answer=False),expect_error=True)
        api.close();after_acquisition=audit(b,db)
        assert after_acquisition["records"]==17
        assert after_acquisition["kinds"]=={"IdeaProceduralAcquisitionInquiry":1,"IdeaProceduralAcquisitionObservation":15,"IdeaProceduralAcquisitionPolicy":1}
        api=API(b,db,trace,"cold-replay")
        assert api.call("procedural-status",id=ID)==status
        assert api.call("procedural-history",id=ID)==history
        for w,old in zip(WORLDS,receipts):
            r=api.call("procedural-apply",id=ID,world=w);assert r==old
            assert api.call("procedural-verify",id=ID,world=w,receipt=r)["verified"]
        api.close();after_read=audit(b,db);assert after_read==after_acquisition

        # A new contradictory operational observation on an unobserved exact
        # world invalidates the previously unique behavior; a later explicit
        # correction preserves it historically and requires reactivation.
        api=API(b,db,trace,"challenge-and-correction");w=WORLDS[0]
        x=api.call("procedural-challenge",id=ID,feedback=challenge(w,False,"manual-counterexample"))
        assert x["status"]=="no_surviving_behavior" and x["active_policy"] is None
        h=api.call("procedural-history",id=ID);bad=measurement(h,"manual-counterexample")["observation_key"]
        assert api.call("procedural-apply",id=ID,world=w)["status"]=="abstain_no_surviving_behavior"
        api.call("procedural-verify",id=ID,world=w,receipt=receipts[0],expect_error=True)
        x=api.call("procedural-challenge",id=ID,feedback=challenge(w,True,"manual-correct-counterexample",bad))
        assert x["status"]=="challenged" and x["eligible_for_activation"]
        x=api.call("procedural-activate",id=ID);assert x["active_policy"]["version"]==1
        second=api.call("procedural-apply",id=ID,world=w);assert second["answer"] is True
        x=api.call("procedural-challenge",id=ID,feedback=challenge(w,None,"manual-unknown"))
        unknown=measurement(api.call("procedural-history",id=ID),"manual-unknown")["observation_key"]
        assert x["status"]=="challenged"
        assert api.call("procedural-apply",id=ID,world=w)["status"]=="abstain_unknown_measurement"
        assert api.call("procedural-apply",id=ID,world=WORLDS[1])["status"]=="challenged"
        api.call("procedural-verify",id=ID,world=w,receipt=second,expect_error=True)
        api.call("procedural-challenge",id=ID,feedback=challenge(w,True,"manual-correct-unknown",unknown))
        x=api.call("procedural-activate",id=ID);assert x["active_policy"]["version"]==2
        third=api.call("procedural-apply",id=ID,world=w)
        x=api.call("procedural-challenge",id=ID,feedback=challenge(w,False,"manual-conflict"))
        conflict=measurement(api.call("procedural-history",id=ID),"manual-conflict")["observation_key"]
        assert x["status"]=="contradictory_evidence"
        api.call("procedural-activate",id=ID,expect_error=True)
        assert api.call("procedural-apply",id=ID,world=WORLDS[1])["status"]=="abstain_conflicting_measurements"
        api.call("procedural-challenge",id=ID,feedback=challenge(w,True,"manual-correct-conflict",conflict))
        current=api.call("procedural-activate",id=ID);assert current["active_policy"]["version"]==3
        last=api.call("procedural-apply",id=ID,world=w);assert last["answer"] is True
        api.call("procedural-verify",id=ID,world=w,receipt=third,expect_error=True)
        assert api.call("procedural-verify",id=ID,world=w,receipt=last)["verified"]
        final_history=api.call("procedural-history",id=ID)
        for mid,t in [("manual-counterexample",False),("manual-unknown",None),("manual-conflict",False)]:
            m=measurement(final_history,mid);assert m["truth"]==t and m["superseded"] and m["source_kind"]=="caller_attested"
        api.close();after_challenge=audit(b,db);assert after_challenge["records"]==26
        assert after_challenge["kinds"]=={"IdeaProceduralAcquisitionInquiry":1,"IdeaProceduralAcquisitionObservation":21,"IdeaProceduralAcquisitionPolicy":4}
        api=API(b,db,trace,"final-cold-replay")
        assert api.call("procedural-status",id=ID)==current
        assert api.call("procedural-history",id=ID)==final_history
        assert api.call("procedural-apply",id=ID,world=w)==last
        assert api.call("procedural-verify",id=ID,world=w,receipt=last)["verified"]
        api.close();final=audit(b,db);assert final==after_challenge
    finally:
        if api:api.abort()
        (a.out/"trace-private.json").write_text(json.dumps(trace,indent=2,sort_keys=True)+"\n")
    result={"status":"passed","authored_controlled_only":True,"new_independent_evaluation":False,
            "binary_sha256":sha(b),"catalog_sha256":catalog["catalog_sha256"],"finite_behavior_classes":catalog["finite_behavior_classes"],
            "profile":PROFILE,"opaque_symbol":SPEC["operator_symbol"],"candidate":candidate,
            "active_measurements":status["event_count"],"partition_probes":status["cumulative_partition_probes"],
            "independent_python_declared_pool_AST_checks":checks,"independent_witness_AST_behavior_checks":witness_checks,
            "independent_authored_larger_domain_checks":0,"authored_size_four_application_checks":4,"cold_replayed_application_checks":4,
            "counterexample_witness_verified":True,"challenge_correction_versions":4,"historical_values_preserved":True,
            "incomplete_outside_conflict_unknown_out_of_domain_abstentions_checked":True,"stale_forged_receipts_rejected":True,
            "before":before,"after_acquisition":after_acquisition,"after_read_only_cold_replay":after_read,
            "after_challenge":after_challenge,"final_read_only_cold_replay":final,
            "human_semantics_acquired":False,"unbounded_equivalence_claimed":False,"world_commitment":False,
            "wall_seconds":round(time.monotonic()-started,3)}
    assert result["binary_sha256"]==a.expected_binary_sha256
    (a.out/"summary.json").write_text(json.dumps(result,indent=2,sort_keys=True)+"\n");print(json.dumps(result,indent=2,sort_keys=True))

if __name__=="__main__":main()
