#!/usr/bin/env python3
"""Independent read-only Python replay of authored A9l library provenance.

Only library records and their exact pinned controlled A9j source policies
are opened, plus aggregate graph integrity checks. No new measurements,
corpus, held-out rows, or unrelated inquiry content.
"""
import argparse,json,pathlib,time
from procedure_library_smoke import API,IDS,audit,digest,ordered,pool,replay

VAR_ORDER=["universe","restrictor","scope"]
def sortvalue(x):
    if isinstance(x,dict):return {k:sortvalue(v) for k,v in sorted(x.items())}
    if isinstance(x,list):return [sortvalue(v) for v in x]
    return x
def fields(x,keys):return {k:x[k] for k in keys}
def domain_order(x):
    return fields(x,["source_grammar_version","source_operational_domain","source_grammar_sha256","source_catalog_sha256",
        "experiment_pool_sha256","world_count","membership_signature_count","universe_min","universe_max",
        "complete_membership_required","wrapper_grammar_version","wrapper_grammar_sha256"])
def sig_order(x):return fields(x,["return_type","free_world_sets"])
def source_pin_order(x):
    return fields(x,["inquiry_id","operator_symbol","policy_key","policy_version","policy_value_sha256","policy_history_sha256",
        "active_evidence_sha256","through_events","catalog_sha256","behavior_id","representative_ast_sha256","source_ast_value_sha256",
        "source_path","exact_subtree_sha256"])
def dependency_order(x):
    return fields(x,["procedure_id","record_sha256","expanded_ast_sha256","signature_sha256","domain_sha256","proof_sha256"])
def core_order(c):
    return {"schema":c["schema"],"kind":c["kind"],"domain":domain_order(c["domain"]),"signature":sig_order(c["signature"]),
            "compact_ast":ordered(c["compact_ast"]),"expanded_ast":ordered(c["expanded_ast"]),
            "exact_source_subtree":sortvalue(c["exact_source_subtree"]),"source_pins":[source_pin_order(x) for x in c["source_pins"]],
            "direct_dependencies":[dependency_order(x) for x in c["direct_dependencies"]],
            "transitive_dependencies":[dependency_order(x) for x in c["transitive_dependencies"]]}
def proof_order(x):
    return fields(x,["schema","domain_sha256","source_grammar_sha256","source_catalog_sha256","experiment_pool_sha256",
        "wrapper_grammar_sha256","signature_sha256","compact_ast_sha256","expanded_ast_sha256","source_pins_sha256",
        "dependency_closure_sha256","finite_result_values_sha256","worlds_checked","membership_signature_count","compact_nodes",
        "expanded_nodes","reference_count","direct_eval_steps","independent_eval_steps","independent_substitution_checked",
        "unbounded_equivalence_claimed","search_benefit_claimed"])
def definition_order(v):
    return {"procedure_id":v["procedure_id"],"core":core_order(v["core"]),"proof":proof_order(v["proof"])}
def dep_pin(v):
    c=v["core"]
    return {"procedure_id":v["procedure_id"],"record_sha256":digest(definition_order(v)),
            "expanded_ast_sha256":digest(ordered(c["expanded_ast"])),"signature_sha256":digest(sig_order(c["signature"])),
            "domain_sha256":digest(domain_order(c["domain"])),"proof_sha256":digest(proof_order(v["proof"]))}
def pointer(x,path):
    assert path.startswith("/") and path!="/"
    for k in path.split("/")[1:]:x=x[k.replace("~1","/").replace("~0","~")]
    return x
def translate(src):
    op=src["op"]
    if op in ("literal","atom"):return translate(src[op])
    if op=="variable":return {"op":op,"var":src["var"]}
    if op=="constant":return {"op":op,"value":src["value"]}
    if op=="cardinality":return {"op":op,"set":translate(src["set"])}
    if op=="not":return {"op":op,"arg":translate(src["atom"])}
    if op in ("intersection","union","difference"):
        return {"op":op,"left":{"op":"variable","var":src["left"]},"right":{"op":"variable","var":src["right"]}}
    assert op in ("equal","greater_than","and","or")
    return {"op":op,"left":translate(src["left"]),"right":translate(src["right"])}
def children(e):
    op=e["op"]
    if op in ("variable","constant","ref"):return []
    if op=="cardinality":return [e["set"]]
    if op=="not":return [e["arg"]]
    return [e["left"],e["right"]]
def count(e):return 1+sum(count(x) for x in children(e))
def refs(e):
    if e["op"]=="ref":return [e["id"]]
    return [i for x in children(e) for i in refs(x)]
def infer(e,defs):
    op=e["op"]
    if op=="variable":return "set",{e["var"]}
    if op=="constant":assert e["value"] in (0,1,2);return "nat",set()
    if op=="ref":
        s=defs[e["id"]]["core"]["signature"];return s["return_type"],set(s["free_world_sets"])
    w=[infer(x,defs) for x in children(e)];types=[t for t,_ in w]
    free=set().union(*(v for _,v in w))
    expected={
        "cardinality":(["set"],"nat"),"not":(["bool"],"bool"),
        "intersection":(["set","set"],"set"),"union":(["set","set"],"set"),"difference":(["set","set"],"set"),
        "equal":(["nat","nat"],"bool"),"greater_than":(["nat","nat"],"bool"),
        "and":(["bool","bool"],"bool"),"or":(["bool","bool"],"bool"),
    }
    assert types==expected[op][0];return expected[op][1],free
def signature(e,defs):
    t,free=infer(e,defs);return {"return_type":t,"free_world_sets":[x for x in VAR_ORDER if x in free]}
def expand(e,defs):
    op=e["op"]
    if op=="ref":return ordered(defs[e["id"]]["core"]["expanded_ast"])
    if op in ("variable","constant"):return ordered(e)
    if op=="cardinality":return {"op":op,"set":expand(e["set"],defs)}
    if op=="not":return {"op":op,"arg":expand(e["arg"],defs)}
    return {"op":op,"left":expand(e["left"],defs),"right":expand(e["right"],defs)}
def source_check(api,pin,subtree,cache):
    i=pin["inquiry_id"];assert i in IDS
    if i not in cache:
        s=api.call("procedural-status",id=i);h=api.call("procedural-history",id=i)
        assert s["independent_acquisition_replay"] and h["independent_acquisition_replay"] and s["history_sha256"]==h["history_sha256"]
        assert s["active_policy"]==h["active_policy"];cache[i]=(s,h)
    s,h=cache[i]
    assert pin["operator_symbol"]==s["operator_symbol"] and pin["catalog_sha256"]==s["catalog_sha256"]
    pk=f"procedural-acquisition:{i}:policy:{pin['policy_version']:08}"
    assert pk==pin["policy_key"]
    r=api.call("explain",key=pk)["record"];pol=r["value"];assert r["kind"]=="IdeaProceduralAcquisitionPolicy"
    assert digest(sortvalue(pol))==pin["policy_value_sha256"]
    assert pol["version"]==pin["policy_version"] and pol["through_events"]==pin["through_events"]
    assert pol["history_sha256"]==pin["policy_history_sha256"] and pol["active_evidence_sha256"]==pin["active_evidence_sha256"]
    candidate=pol["candidate"];ast=candidate["representative_ast"]
    assert candidate["behavior_id"]==pin["behavior_id"] and candidate["representative_ast_sha256"]==pin["representative_ast_sha256"]
    assert digest(sortvalue(ast))==pin["source_ast_value_sha256"]
    assert pointer(ast,pin["source_path"])==subtree and digest(sortvalue(subtree))==pin["exact_subtree_sha256"]
    assert translate(subtree)!=translate(ast)
    return s["status"]=="active" and s["active_policy"]==pol and s["history_sha256"]==pin["policy_history_sha256"]
def wrapper_contract():
    return {"version":"a9l-typed-reference-wrapper-v1","types":["set","nat","bool"],"world_parameters":VAR_ORDER,
        "primitives":["set_variable","intersection","union","difference","cardinality","constant_0_1_2","equal_nat","greater_than_nat","and","or","not","typed_ref"],
        "max_compact_nodes":32,"max_compact_depth":8,"max_expanded_nodes":128,"max_expanded_depth":16,
        "max_direct_dependencies":8,"max_transitive_dependencies":16,"max_dependency_depth":8,
        "universe_min":1,"universe_max":4,"complete_membership_required":True,"finite_only":True}
def check_domain(d,catalog,p):
    assert d["source_grammar_version"]==catalog["grammar"]["grammar_version"]
    assert d["source_operational_domain"]==catalog["grammar"]["behavior_scope"]
    assert d["source_grammar_sha256"]==catalog["grammar_sha256"] and d["source_catalog_sha256"]==catalog["catalog_sha256"]
    assert d["experiment_pool_sha256"]==catalog["experiment_pool_sha256"]==digest(p)
    assert d["world_count"]==340 and d["membership_signature_count"]==69
    assert d["universe_min"]==1 and d["universe_max"]==4 and d["complete_membership_required"]
    assert d["wrapper_grammar_version"]==wrapper_contract()["version"]
    assert d["wrapper_grammar_sha256"]==digest(sortvalue(wrapper_contract()))
def verify_def(api,i,catalog,p,defs,valid,cache,visiting,counts):
    if i in defs:return
    assert i not in visiting;visiting.add(i)
    r=api.call("explain",key="procedure-library:"+i)["record"];v=r["value"];c=v["core"];proof=v["proof"]
    assert r["kind"]=="IdeaReusableProcedureDefinition" and v["procedure_id"]==i
    assert i=="proc-"+digest(core_order(c));check_domain(c["domain"],catalog,p)
    assert c["schema"]=="idea-a9l-procedure-core-v1"
    links={};active=True
    if c["kind"]=="promoted":
        assert not c["direct_dependencies"] and not c["transitive_dependencies"] and not refs(c["compact_ast"])
        subtree=c["exact_source_subtree"];assert translate(subtree)==c["compact_ast"]==c["expanded_ast"]
        pins=c["source_pins"]
        assert len({x["inquiry_id"] for x in pins})>=2 and len({x["behavior_id"] for x in pins})>=2
        assert subtree["op"] not in ("variable","constant","literal","atom") and count(c["compact_ast"])>=2
        for j,pin in enumerate(pins):
            links[f"SOURCE_POLICY_{j:03}"]=pin["policy_key"]
            active=source_check(api,pin,subtree,cache) and active;counts["source_occurrence_pins"]+=1
    else:
        assert c["kind"]=="wrapper" and not c["source_pins"] and c["exact_source_subtree"] is None
        ids=sorted(set(refs(c["compact_ast"])));assert ids and len(ids)<=8
        closure={}
        for j,k in enumerate(ids):
            verify_def(api,k,catalog,p,defs,valid,cache,visiting,counts)
            pin=dep_pin(defs[k]);assert c["direct_dependencies"][j]==pin
            links[f"DEPENDS_ON_{j:03}"]="procedure-library:"+k
            for d in [pin]+defs[k]["core"]["transitive_dependencies"]:
                old=closure.setdefault(d["procedure_id"],d);assert old==d
            active=valid[k] and active;counts["direct_dependency_pins"]+=1
        assert c["transitive_dependencies"]==[closure[k] for k in sorted(closure)]
        counts["transitive_dependency_pins"]+=len(closure)
        assert expand(c["compact_ast"],defs)==c["expanded_ast"]
    assert r["links"]==links and not refs(c["expanded_ast"])
    assert signature(c["compact_ast"],defs)==signature(c["expanded_ast"],{})==c["signature"]
    assert proof["schema"]=="idea-a9l-substitution-proof-v1"
    assert proof["domain_sha256"]==digest(domain_order(c["domain"]))
    assert proof["source_grammar_sha256"]==c["domain"]["source_grammar_sha256"] and proof["source_catalog_sha256"]==c["domain"]["source_catalog_sha256"]
    assert proof["wrapper_grammar_sha256"]==c["domain"]["wrapper_grammar_sha256"]
    assert proof["signature_sha256"]==digest(sig_order(c["signature"]))
    assert proof["source_pins_sha256"]==digest([source_pin_order(x) for x in c["source_pins"]])
    assert proof["dependency_closure_sha256"]==digest([dependency_order(x) for x in c["transitive_dependencies"]])
    assert proof["compact_nodes"]==count(c["compact_ast"]) and proof["expanded_nodes"]==count(c["expanded_ast"])
    assert proof["reference_count"]==len(refs(c["compact_ast"])) and proof["membership_signature_count"]==69
    s={"compact_ast":c["compact_ast"],"expanded_ast":c["expanded_ast"],"domain":c["domain"],"substitution_proof":proof}
    replay(s,{k:x["core"] for k,x in defs.items()},p);counts["independent_finite_substitution_worlds"]+=340
    actual=api.call("procedure-status",id=i)
    assert actual["record_sha256"]==digest(definition_order(v)) and actual["proof_sha256"]==digest(proof_order(proof))
    assert actual["current_valid"]==active and actual["status"]==("active" if active else "stale_source_or_dependency")
    assert actual["signature"]==c["signature"] and actual["compact_ast"]==c["compact_ast"] and actual["expanded_ast"]==c["expanded_ast"]
    defs[i]=v;valid[i]=active;visiting.remove(i)
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--binary",required=True,type=pathlib.Path)
    p.add_argument("--db",required=True,type=pathlib.Path);p.add_argument("--out",required=True,type=pathlib.Path)
    a=p.parse_args();a.out.mkdir(parents=True,exist_ok=False);b=a.binary.resolve();db=a.db.resolve()
    before=audit(b,db);trace=[];started=time.monotonic();api=API(b,db,trace,"independent-library-provenance-replay");p=pool()
    try:
        inv=api.call("procedure-list");catalog=api.call("procedural-catalog")
        defs={};valid={};cache={};counts={"source_occurrence_pins":0,"direct_dependency_pins":0,"transitive_dependency_pins":0,"independent_finite_substitution_worlds":0}
        assert inv["total_procedures"]==5 and not inv["truncated"]
        for s in inv["procedures"]:verify_def(api,s["procedure_id"],catalog,p,defs,valid,cache,set(),counts)
        assert len(defs)==5 and sum(valid.values())==1
        assert counts["independent_finite_substitution_worlds"]==1700
        api.close()
    finally:
        api.abort();(a.out/"provenance-trace-private.json").write_text(json.dumps(trace,indent=2,sort_keys=True)+"\n")
    after=audit(b,db);assert before==after
    report={"status":"passed","independent_python_content_address_source_dependency_and_substitution_replay":True,
        "procedure_records":len(defs),"current_valid_procedures":sum(valid.values()),"stale_procedures":len(defs)-sum(valid.values()),
        "counts":counts,"exact_source_inquiries":sorted(cache),"logical_and_physical_graph_unchanged":True,
        "graph":after,"new_independent_evaluation":False,"wall_seconds":round(time.monotonic()-started,3)}
    (a.out/"provenance-summary.json").write_text(json.dumps(report,indent=2,sort_keys=True)+"\n");print(json.dumps(report,indent=2))
if __name__=="__main__":main()
