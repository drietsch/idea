#!/usr/bin/env python3
"""Actual A9l CLI smoke on a disposable v7i copy; no corpus/held-out access.

Promote exact shared Set/Nat subtrees from two existing current independently
replayed A9j inquiries; compose a two-level typed wrapper; independently
replay compact references and expanded values on all 340 finite worlds.
Then challenge/correct one source, verify transitive staleness and cold replay.
"""
import argparse,hashlib,json,pathlib,subprocess,time

IDS=["a9j-canonical-comp-a","a9j-canonical-comp-b"]
def compact(x):return json.dumps(x,ensure_ascii=False,separators=(",",":"))
def digest(x):return hashlib.sha256(compact(x).encode()).hexdigest()
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def w4():
    return {"universe":["lib-d","lib-b","lib-a","lib-c"],"restrictor":["lib-b","lib-a"],"scope":["lib-a"],"complete_membership":True}
def w5():return dict(w4(),universe=w4()["universe"]+["lib-e"])
def variable(v):return {"op":"variable","var":v}
def ref(i):return {"op":"ref","id":i}
def cardinality(s):return {"op":"cardinality","set":s}
def difference(a,b):return {"op":"difference","left":a,"right":b}
def gt(a,n):return {"op":"greater_than","left":a,"right":{"op":"constant","value":n}}
def p_expr(set_id):return gt(cardinality({"op":"union","left":ref(set_id),"right":difference(variable("restrictor"),variable("scope"))}),1)
def q_expr(p_id):return {"op":"and","left":ref(p_id),"right":{"op":"not","arg":gt(cardinality(difference(variable("universe"),variable("restrictor"))),2)}}
def pool():
    result=[]
    for n in range(1,5):
        u=[f"j{i}" for i in range(n)]
        for code in range(4**n):
            k=code;r=[];s=[]
            for x in u:
                bits=k%4;k//=4
                if bits&1:r.append(x)
                if bits&2:s.append(x)
            w={"universe":u,"restrictor":r,"scope":s,"complete_membership":True}
            result.append({"id":"astworld-"+digest(w)[:32],"world":w})
    return result
def typed(v):
    if isinstance(v,bool):return {"type":"bool","value":v}
    if isinstance(v,int):return {"type":"nat","value":v}
    if isinstance(v,set):return {"type":"set","members":sorted(v)}
    raise ValueError("unexpected typed value")
def ordered(e):
    op=e["op"]
    if op=="variable":
        assert set(e)=={"op","var"} and e["var"] in ("universe","restrictor","scope")
        return {"op":op,"var":e["var"]}
    if op=="constant":
        assert set(e)=={"op","value"} and e["value"] in (0,1,2)
        return {"op":op,"value":e["value"]}
    if op=="ref":
        assert set(e)=={"op","id"};return {"op":op,"id":e["id"]}
    if op=="cardinality":
        assert set(e)=={"op","set"};return {"op":op,"set":ordered(e["set"])}
    if op=="not":
        assert set(e)=={"op","arg"};return {"op":op,"arg":ordered(e["arg"])}
    assert op in ("intersection","union","difference","equal","greater_than","and","or") and set(e)=={"op","left","right"}
    return {"op":op,"left":ordered(e["left"]),"right":ordered(e["right"])}
def evaluate(e,w,refs):
    """Direct Python typed evaluation returns value and actual visited nodes."""
    op=e["op"]
    if op=="variable":return set(w[e["var"]]),1
    if op=="constant":return e["value"],1
    if op=="ref":
        v,n=evaluate(refs[e["id"]],w,refs);return v,n+1
    if op=="cardinality":
        a,n=evaluate(e["set"],w,refs);assert isinstance(a,set);return len(a),n+1
    if op=="not":
        a,n=evaluate(e["arg"],w,refs);assert isinstance(a,bool);return not a,n+1
    a,n=evaluate(e["left"],w,refs);b,m=evaluate(e["right"],w,refs)
    if op in ("intersection","union","difference"):
        assert isinstance(a,set) and isinstance(b,set)
        v={"intersection":a&b,"union":a|b,"difference":a-b}[op]
    elif op in ("equal","greater_than"):
        assert type(a)==type(b)==int;v=a==b if op=="equal" else a>b
    else:
        assert op in ("and","or") and type(a)==type(b)==bool;v=a and b if op=="and" else a or b
    return v,1+n+m
def replay(s,definitions,p):
    compact_ast=ordered(s["compact_ast"]);expanded_ast=ordered(s["expanded_ast"])
    proof=s["substitution_proof"]
    assert digest(compact_ast)==proof["compact_ast_sha256"] and digest(expanded_ast)==proof["expanded_ast_sha256"]
    assert s["domain"]["experiment_pool_sha256"]==digest(p) and proof["experiment_pool_sha256"]==digest(p)
    refs={k:v["compact_ast"] for k,v in definitions.items()}
    vals=[];direct=independent=0
    for item in p:
        w=item["world"]
        a,n=evaluate(compact_ast,w,refs);b,m=evaluate(expanded_ast,w,{})
        assert typed(a)==typed(b);vals.append(typed(a));direct+=n;independent+=m
    assert digest(vals)==proof["finite_result_values_sha256"]
    assert direct==proof["direct_eval_steps"] and independent==proof["independent_eval_steps"]
    assert proof["worlds_checked"]==340 and proof["independent_substitution_checked"]
    assert not proof["unbounded_equivalence_claimed"] and not proof["search_benefit_claimed"]
    return vals
def find_candidate(d,ty,op):
    return next(c for c in d["candidates"] if c["signature"]["return_type"]==ty and c["exact_source_subtree"]["op"]==op and
                (c["exact_source_subtree"]["set"]["op"]=="intersection" if op=="cardinality" else
                 c["exact_source_subtree"]["left"]=="restrictor" and c["exact_source_subtree"]["right"]=="scope"))
def caller(mid):return {"kind":"caller_attested","measurement_id":mid,"complete_world_attested":True}
def audit(b,db):
    r=json.loads(subprocess.run([str(b),str(db),"snapshot-audit"],check=True,capture_output=True,text=True).stdout)
    return {"records":r["records"],"logical_sha256":r["logical_sha256"],"physical_sha256":sha(db),"kinds":r["kinds"]}
def delta(a,b):
    return {k:b["kinds"].get(k,0)-a["kinds"].get(k,0) for k in set(a["kinds"])|set(b["kinds"]) if b["kinds"].get(k,0)!=a["kinds"].get(k,0)}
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
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--binary",required=True,type=pathlib.Path)
    p.add_argument("--expected-binary-sha256",required=True);p.add_argument("--db",required=True,type=pathlib.Path)
    p.add_argument("--out",required=True,type=pathlib.Path);a=p.parse_args()
    b=a.binary.resolve();db=a.db.resolve();assert sha(b)==a.expected_binary_sha256
    a.out.mkdir(parents=True,exist_ok=False);trace=[];api=None;started=time.monotonic()
    before=audit(b,db);assert before["records"]==5693 and not before["kinds"].get("IdeaReusableProcedureDefinition",0)
    worlds=pool();defs={};receipts={}
    try:
        api=API(b,db,trace,"discover-promote-compose")
        inv=api.call("procedure-inquiries")
        available={r["inquiry_id"]:r for r in inv["inquiries"]}
        assert all(available[i]["current_active"] for i in IDS)
        assert available[IDS[0]]["behavior_id"]!=available[IDS[1]]["behavior_id"]
        discovered=api.call("procedure-discover",inquiry_ids=IDS)
        set_c=find_candidate(discovered,"set","intersection");nat_c=find_candidate(discovered,"nat","cardinality")
        for c in (set_c,nat_c):
            assert c["distinct_inquiries"]>=2 and c["distinct_behaviors"]>=2
            assert all(p["source_path"] for p in c["source_pins"])
        set_def=api.call("procedure-promote",request={"inquiry_ids":IDS,"candidate_id":set_c["candidate_id"]})
        nat_def=api.call("procedure-promote",request={"inquiry_ids":IDS,"candidate_id":nat_c["candidate_id"]})
        sid=set_def["procedure_id"];nid=nat_def["procedure_id"];defs[sid]=set_def;defs[nid]=nat_def
        p=api.call("procedure-compose",request={"expression":p_expr(sid)});pid=p["procedure_id"];defs[pid]=p
        q=api.call("procedure-compose",request={"expression":q_expr(pid)});qid=q["procedure_id"];defs[qid]=q
        assert len(q["transitive_dependencies"])==2 and q["dependency_depth"]==2
        assert p["expanded_nodes"]>p["compact_nodes"] and q["expanded_nodes"]>q["compact_nodes"]
        assert not q["search_benefit_claimed"]
        values={i:replay(s,defs,worlds) for i,s in defs.items()}
        assert values[pid]==values[qid]
        assert p["substitution_proof"]["finite_result_values_sha256"]==q["substitution_proof"]["finite_result_values_sha256"]
        # Exact Dreamer-authored counterexample: evaluate the two expanded
        # expressions on a size-five world only in this test oracle, never
        # as an application proof. API must refuse every such application.
        outside=w5()
        assert evaluate(p["expanded_ast"],outside,{})[0] is True and evaluate(q["expanded_ast"],outside,{})[0] is False
        for i,s in defs.items():
            r=api.call("procedure-apply",id=i,world=w4())
            expected=typed(evaluate(s["compact_ast"],w4(),{k:v["compact_ast"] for k,v in defs.items()})[0])
            assert r["status"]=="conditional_bounded_procedure_result" and r["result"]==expected
            assert api.call("procedure-verify",id=i,world=w4(),receipt=r)["prediction_checked"];receipts[i]=r
            withheld=api.call("procedure-apply",id=i,world=outside)
            assert withheld["status"]=="abstain_outside_verified_finite_domain" and withheld["result"] is None
            assert not api.call("procedure-verify",id=i,world=outside,receipt=withheld)["prediction_checked"]
        incomplete=dict(w4(),complete_membership=False)
        assert api.call("procedure-apply",id=qid,world=incomplete)["status"]=="abstain_incomplete_membership"
        api.call("procedure-verify",id=qid,world=w4(),receipt=dict(receipts[qid],answer=False),expect_error=True)
        api.call("procedure-compose",request={"expression":cardinality(ref(qid))},expect_error=True)
        inv=api.call("procedure-list");assert inv["total_procedures"]==4 and all(x["current_valid"] for x in inv["procedures"])
        api.close();after_acquire=audit(b,db)
        assert delta(before,after_acquire)=={"IdeaReusableProcedureDefinition":4}
        api=API(b,db,trace,"cold-replay")
        for i,s in defs.items():
            assert api.call("procedure-status",id=i)==s
            r=api.call("procedure-apply",id=i,world=w4());assert r==receipts[i]
            assert api.call("procedure-verify",id=i,world=w4(),receipt=r)["verified"]
        api.close();after_cold=audit(b,db);assert after_cold==after_acquire

        # Mutate only the disposable source inquiry. A9j policy version
        # changes; old definitions and all transitive wrappers must stale.
        api=API(b,db,trace,"source-challenge-correction")
        src=IDS[0];old_version=available[src]["policy_version"]
        x=api.call("procedural-challenge",id=src,feedback={"world":w4(),"truth":None,
            "source":caller("library-smoke-source-unknown"),"supersedes":None})
        assert x["active_policy"] is None
        h=api.call("procedural-history",id=src)
        unknown=next(m["observation_key"] for m in h["measurements"] if m["measurement_id"]=="library-smoke-source-unknown")
        for i in defs:
            s=api.call("procedure-status",id=i);assert not s["current_valid"] and s["status"]=="stale_source_or_dependency"
            assert api.call("procedure-apply",id=i,world=w4())["status"]=="abstain_stale_source_or_dependency"
        api.call("procedure-verify",id=qid,world=w4(),receipt=receipts[qid],expect_error=True)
        api.call("procedure-compose",request={"expression":ref(qid)},expect_error=True)
        api.call("procedure-discover",inquiry_ids=IDS,expect_error=True)
        # This specific authored world has one pass and one failure; the
        # two_pass_and_failure source controller's correct label is false.
        api.call("procedural-challenge",id=src,feedback={"world":w4(),"truth":False,
            "source":caller("library-smoke-source-correction"),"supersedes":unknown})
        x=api.call("procedural-activate",id=src);assert x["active_policy"]["version"]==old_version+1
        assert not api.call("procedure-status",id=qid)["current_valid"]
        new=api.call("procedure-discover",inquiry_ids=IDS);new_c=find_candidate(new,"set","intersection")
        new_set=api.call("procedure-promote",request={"inquiry_ids":IDS,"candidate_id":new_c["candidate_id"]})
        assert new_set["procedure_id"]!=sid and new_set["current_valid"]
        stale={i:api.call("procedure-status",id=i) for i in defs}
        api.close();after_challenge=audit(b,db)
        assert delta(after_cold,after_challenge)=={"IdeaProceduralAcquisitionObservation":2,"IdeaProceduralAcquisitionPolicy":1,"IdeaReusableProcedureDefinition":1}
        api=API(b,db,trace,"final-cold-replay")
        for i,s in stale.items():assert api.call("procedure-status",id=i)==s
        assert api.call("procedure-status",id=new_set["procedure_id"])==new_set
        new_r=api.call("procedure-apply",id=new_set["procedure_id"],world=w4())
        assert new_r["result"]=={"type":"set","members":["lib-a"]}
        assert api.call("procedure-verify",id=new_set["procedure_id"],world=w4(),receipt=new_r)["verified"]
        api.close();final=audit(b,db);assert final==after_challenge
    finally:
        if api:api.abort()
        (a.out/"trace-private.json").write_text(json.dumps(trace,indent=2,sort_keys=True)+"\n")
    result={"status":"passed","authored_development_only":True,"new_independent_evaluation":False,
            "binary_sha256":sha(b),"source_inquiry_ids":IDS,"distinct_behavior_ids":[available[i]["behavior_id"] for i in IDS],
            "promoted_proper_typed_subtrees":[set_def["exact_source_subtree"],nat_def["exact_source_subtree"]],
            "definitions":[{"id":i,"kind":s["kind"],"signature":s["signature"],"compact_nodes":s["compact_nodes"],
                            "expanded_nodes":s["expanded_nodes"],"proof_sha256":s["proof_sha256"],
                            "finite_result_values_sha256":s["substitution_proof"]["finite_result_values_sha256"]} for i,s in defs.items()],
            "independent_python_compact_expanded_world_checks":4*340,"cold_exact_receipt_replays":4,
            "guardrail_P_Q_same_finite_domain":True,"authored_size5_direct_counterexample":True,
            "size5_API_refusals_including_transitive_wrapper":4,"transitive_source_staleness_checked":True,
            "new_source_policy_version":old_version+1,"new_promotion_distinct_id":new_set["procedure_id"],
            "before":before,"after_acquisition":after_acquire,"after_read_only_cold_replay":after_cold,
            "after_challenge":after_challenge,"final_read_only_cold_replay":final,
            "search_benefit_claimed":False,"human_semantics_acquired":False,"unbounded_equivalence_claimed":False,"world_commitment":False,
            "wall_seconds":round(time.monotonic()-started,3)}
    assert result["binary_sha256"]==a.expected_binary_sha256
    (a.out/"summary.json").write_text(json.dumps(result,indent=2,sort_keys=True)+"\n");print(json.dumps(result,indent=2,sort_keys=True))
if __name__=="__main__":main()
