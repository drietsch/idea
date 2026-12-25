"""Authored-only exact app Nat count smoke; no corpus or external model.
Run with an immutable root-built IDEA binary and an empty disposable directory.
"""
import argparse, hashlib, json, pathlib, subprocess, time

def sha(s): return hashlib.sha256(s.encode()).hexdigest()
def world(n,total=12):
    ids=[f"object-{i:02}" for i in range(total)]
    return {"scope":"whole_scene","complete_ids":ids,"members":ids[:n],"complete_membership":True}
def source(group,truth):
    tf="None" if truth is None else f"Some({str(truth).lower()})"
    return {"source_id":"authored-nat-source","source_kind":"authored_development_control","artifact_sha256":sha("authored-nat-source-artifact"),"license_sha256":sha("authored-source-license"),"row_sha256":sha(group),"group_sha256":sha(group),"scene_sha256":sha(f"scene-{group}"),"projection_sha256":sha(f"project-{group}"),"annotation_sha256":sha(tf),"complete_world_attested":True,"interpretation_attested":True}
def feedback(mid,group,n,truth):return {"measurement_id":mid,"world":world(n),"truth":truth,"source":source(group,truth),"persist_measurement":True}
def check_catalog(result,m):
    cat=result["catalog"];assert cat["generated_asts"]==2+5*(m+1);observed={tuple(x["behavior"]) for x in cat["candidates"]}
    expected={(False,)*(m+1),(True,)*(m+1)}
    for k in range(m+1):
        for f in [lambda n:n==k,lambda n:n<k,lambda n:n<=k,lambda n:n>k,lambda n:n>=k]:expected.add(tuple(f(n) for n in range(m+1)))
    assert observed==expected and len(observed)==3*m+1
    assert sum(x["equivalent_ast_count"] for x in cat["candidates"])==cat["generated_asts"]
    for x in cat["candidates"]:
        a=x["ast"];fn=(lambda n:a["value"]) if a["kind"]=="constant" else {"eq":lambda n:n==a["k"],"lt":lambda n:n<a["k"],"le":lambda n:n<=a["k"],"gt":lambda n:n>a["k"],"ge":lambda n:n>=a["k"]}[a["op"]]
        assert x["behavior"]==[fn(n) for n in range(m+1)]
    return len(expected)
def main():
    p=argparse.ArgumentParser();p.add_argument("binary",type=pathlib.Path);p.add_argument("output",type=pathlib.Path);a=p.parse_args();a.output.mkdir(exist_ok=False,parents=True);db=a.output/"nat.grafeo";binary=a.binary.resolve();trace=[];begin=time.perf_counter()
    def run(op,*args,ok=True):
        cli=[str(binary),str(db.resolve()),op];req=[]
        for i,v in enumerate(args):
            if isinstance(v,dict):
                path=a.output/f"request-{len(trace):03}-{i}.json";path.write_text(json.dumps(v));cli.append(str(path.resolve()));req.append(v)
            else:cli.append(str(v));req.append(v)
        r=subprocess.run(cli,capture_output=True,text=True,timeout=60);out=json.loads(r.stdout) if r.returncode==0 else None;trace.append({"op":op,"request":req,"result":out,"exit":r.returncode,"stderr":r.stderr});assert (r.returncode==0)==ok,(op,r.stderr);return out
    before=run("snapshot-audit");n12=check_catalog(run("nat-count-catalog",12),12);n24=check_catalog(run("nat-count-catalog",24),24)
    spec={"opaque_symbol":"opaque-zeta","max_count":12,"scope":"whole_scene","declared_domain_receipt_sha256":sha("authored-domain-0-12"),"persist_inquiry":True}
    st=run("nat-count-start","lab",spec);assert st["remaining_count"]==n12
    assert run("nat-count-next","lab",{"available_counts":[12,5,0,1]})==run("nat-count-next","lab",{"available_counts":[0,1,5,12,5]})
    assert run("nat-count-observe","lab",feedback("unknown","unknown-group",3,None))["remaining_count"]==n12
    for mid,g,n,t in [("m0","g0",0,False),("m5","g5",5,True),("m4","g4",4,False),("m6","g6",6,False)]: st=run("nat-count-observe","lab",feedback(mid,g,n,t))
    assert st["status"]=="ready_for_activation";dup=feedback("duplicate","g5",5,True);dup["source"]["source_id"]="laundered-source-id";run("nat-count-observe","lab",dup,ok=False)
    active=run("nat-count-activate","lab");assert active["human_binding_confirmation_required"] is True
    predictions=[run("nat-count-apply","lab",world(n)) for n in range(13)];assert [x["answer"] for x in predictions]==[n==5 for n in range(13)];receipt=predictions[5];run("nat-count-verify","lab",world(5),receipt)
    refusal=run("nat-count-apply","lab",world(5,13));assert refusal["answer"] is None;assert run("nat-count-verify","lab",world(5,13),refusal)["status"]=="verified_exact_current_finite_count_refusal";run("nat-count-verify","lab",world(5,14),refusal,ok=False)
    st=run("nat-count-observe","lab",feedback("conflict","conflict-group",5,False));assert st["status"]=="conflicting_observations";run("nat-count-verify","lab",world(5),receipt,ok=False)
    c=feedback("correction","conflict-group",5,True);c["supersedes_measurement_id"]="conflict";st=run("nat-count-challenge","lab",c);assert st["status"]=="ready_for_activation";run("nat-count-activate","lab");latest=run("nat-count-apply","lab",world(5));assert latest["answer"] is True and latest["policy_sha256"]!=receipt["policy_sha256"]
    after=run("snapshot-audit");physical=hashlib.sha256(db.read_bytes()).hexdigest();run("nat-count-verify","lab",world(5),receipt,ok=False);assert run("nat-count-verify","lab",world(5),latest)["status"]=="verified_exact_current_finite_count_receipt";assert run("snapshot-audit")==after and hashlib.sha256(db.read_bytes()).hexdigest()==physical
    summary={"schema":"authored-opaque-count-cli-smoke-v1","elapsed_seconds":time.perf_counter()-begin,"binary_sha256":hashlib.sha256(binary.read_bytes()).hexdigest(),"catalog_behavior_counts":[n12,n24],"full_declared_count_predictions":13,"unknown_measurements":1,"before_records":before["records"],"after_records":after["records"],"logical_sha256":after["logical_sha256"],"physical_sha256":physical,"cold_graph_unchanged":True,"human_labels_seen":0,"corpus_rows_read":0}
    (a.output/"trace.json").write_text(json.dumps(trace,indent=2));(a.output/"summary.json").write_text(json.dumps(summary,indent=2));print(json.dumps(summary,indent=2))

if __name__=="__main__":main()
