#!/usr/bin/env python3
"""Independent read-only authored A9j catalog/graph provenance replay.

Only the two public authored controlled inquiries are opened, plus aggregate graph integrity
checks. Reconstructs every literal behavior, representative composition,
catalog/hash, active selection, and policy prefix. No new measurements,
corpus, held-out rows, or other inquiry content.
"""
import argparse,hashlib,itertools,json,pathlib,time
from procedural_smoke import API,ID,ast_eval,audit,compact,digest,oracle,world_pool

VARS=["universe","restrictor","scope"]
def sortvalue(x):
    if isinstance(x,dict):return {k:sortvalue(v) for k,v in sorted(x.items())}
    if isinstance(x,list):return [sortvalue(v) for v in x]
    return x
def set_key(e):
    op=e["op"]
    if op=="variable":return (0,VARS.index(e["var"]))
    return (["variable","intersection","union","difference"].index(op),VARS.index(e["left"]),VARS.index(e["right"]))
def nat_key(e):return (0,set_key(e["set"])) if e["op"]=="cardinality" else (1,e["value"])
def atom_key(e):return (0 if e["op"]=="equal" else 1,nat_key(e["left"]),nat_key(e["right"]))
def literal_key(e):return (0 if e["op"]=="atom" else 1,atom_key(e["atom"]))
def bitkey(b):return tuple((b>>(64*i))&((1<<64)-1) for i in range(6))
def bithex(b):return "".join(f"{n:016x}" for n in bitkey(b))
def bit(b,i):return bool((b>>i)&1)
def world(x):
    return {"universe":sorted(x["universe"]),"restrictor":sorted(x["restrictor"]),
            "scope":sorted(x["scope"]),"complete_membership":x["complete_membership"]}
def signature(w):
    u,r,s=set(w["universe"]),set(w["restrictor"]),set(w["scope"])
    return (len(u-(r|s)),len(r-s),len(s-r),len(r&s))
def experiment(x):return {"id":x["id"],"world":world(x["world"])}
def source(x):
    y={k:x[k] for k in ["kind","measurement_id","complete_world_attested"]}
    if x["kind"]=="controlled_simulator":y["profile"]=x["profile"]
    return y
def selection(x):
    if x is None:return None
    fields=["kind","experiment","predicted_true_count","predicted_false_count",
            "true_witness_behavior_id","false_witness_behavior_id","guaranteed_elimination","guarantee_condition",
            "partition_probes","cumulative_partition_probes_after","surviving_catalog_indices_sha256","active_evidence_sha256"]
    return {k:experiment(x[k]) if k=="experiment" else x[k] for k in fields}
def ordered_entry(x):
    return {"key":x["key"],"mode":x["mode"],"request":sortvalue(x["request"]),
            "request_sha256":x["request_sha256"],"previous_history_sha256":x["previous_history_sha256"],
            "world":world(x["world"]),"world_sha256":x["world_sha256"],"truth":x["truth"],
            "source":source(x["source"]),"supersedes":x["supersedes"],"selection":selection(x["selection"])}
def put(m,b,ast,n,d):
    order=compact(ast);member=digest(ast)
    if b not in m:m[b]={"rep":ast,"n":n,"d":d,"order":order,"members":[member]}
    else:
        x=m[b];x["members"].append(member)
        if (n,order)<(x["n"],x["order"]):x.update(rep=ast,n=n,d=d,order=order)
def reconstruct():
    worlds=world_pool();p=[{"id":"astworld-"+digest(w)[:32],"world":w} for w in worlds]
    groups={}
    for i,w in enumerate(worlds):groups.setdefault(signature(w),[]).append(i)
    sets=[{"op":"variable","var":v} for v in VARS]
    for a,b in itertools.combinations(VARS,2):
        for op in ["intersection","union","difference"]:sets.append({"op":op,"left":a,"right":b})
        sets.append({"op":"difference","left":b,"right":a})
    terms=[{"op":"cardinality","set":s} for s in sets]+[{"op":"constant","value":x} for x in range(3)]
    terms.sort(key=nat_key);lclasses={};programs={};literals=0;node_steps=0
    for a,b in itertools.combinations(terms,2):
        if a["op"]==b["op"]=="constant":continue
        atoms=[{"op":"equal","left":a,"right":b},{"op":"greater_than","left":a,"right":b},{"op":"greater_than","left":b,"right":a}]
        for atom in atoms:
            for op in ["atom","not"]:
                l={"op":op,"atom":atom};prog={"op":"literal","literal":l};bits=0;literals+=1
                for i,w in enumerate(worlds):
                    t,ordered,n,d=ast_eval(prog,w);assert ordered==prog
                    bits|=int(t)<<i;node_steps+=n
                for indices in groups.values():assert all(bit(bits,i)==bit(bits,indices[0]) for i in indices)
                put(lclasses,bits,l,n,d);put(programs,bits,prog,n,d)
    assert literals==900 and len(lclasses)==182 and node_steps==2_423_520
    lit_receipts=[]
    for bits in sorted(lclasses,key=bitkey):
        v=lclasses[bits]
        lit_receipts.append({"finite_behavior":bithex(bits),"representative":v["rep"],"literal_members":len(v["members"]),
                             "literal_members_sha256":digest(sorted(v["members"]))})
    composites=0
    for a,b in itertools.combinations(sorted(lclasses,key=bitkey),2):
        x,y=lclasses[a],lclasses[b]
        if literal_key(x["rep"])>literal_key(y["rep"]):x,y=y,x
        for op,bits in [("and",a&b),("or",a|b)]:
            prog={"op":op,"left":x["rep"],"right":y["rep"]}
            put(programs,bits,prog,1+x["n"]+y["n"],1+max(x["d"],y["d"]));composites+=1
    assert composites==32942 and len(programs)==17496
    candidates=[];receipts=[]
    for bits in sorted(programs,key=bitkey):
        x=programs[bits];members=sorted(x["members"]);assert len(members)==len(set(members))
        bh=digest(bithex(bits));d={"behavior_id":"b-"+bh,"representative_ast":x["rep"],
            "representative_ast_sha256":digest(x["rep"]),"nodes":x["n"],"depth":x["d"],
            "composite":x["rep"]["op"]!="literal","generated_equivalent_representative_forms":len(members),
            "equivalent_generated_forms_sha256":digest(members),"finite_behavior_sha256":bh}
        candidates.append((bits,d));receipts.append({"candidate":d,"finite_behavior":bithex(bits)})
    return p,groups,candidates,digest(sortvalue(receipts)),digest(sortvalue(lit_receipts))
def active(entries):
    stale={e["supersedes"] for e in entries if e["supersedes"] is not None}
    return [e for e in entries if e["key"] not in stale]
def analysis(entries,p,groups,candidates):
    a=active(entries);buckets={}
    for e in a:buckets.setdefault(compact(world(e["world"])),[]).append(e["truth"])
    confirmed={};conflicts=unknowns=0
    for k,labels in buckets.items():
        if True in labels and False in labels:conflicts+=1
        if None in labels:unknowns+=1
        if None not in labels and not (True in labels and False in labels):confirmed[k]=labels[0]
    constraints=[(groups[signature(json.loads(k))][0],v) for k,v in confirmed.items()]
    survivors=[i for i,(b,_) in enumerate(candidates) if all(bit(b,j)==t for j,t in constraints)]
    support={"confirmed_worlds":len(confirmed),"confirmed_true_worlds":list(confirmed.values()).count(True),
             "confirmed_false_worlds":list(confirmed.values()).count(False),
             "confirmed_empty_restrictor_worlds":sum(not json.loads(k)["restrictor"] for k in confirmed),
             "unknown_worlds":unknowns,"contradictory_worlds":conflicts}
    eligible=(len(survivors)==1 and len(confirmed)>=2 and support["confirmed_true_worlds"]>0
              and support["confirmed_false_worlds"]>0 and support["confirmed_empty_restrictor_worlds"]>0 and not conflicts)
    active_hash=digest([ordered_entry(e) for e in a])
    return survivors,support,buckets,eligible,active_hash
def choose(entries,p,groups,candidates):
    fs,support,buckets,eligible,active_hash=analysis(entries,p,groups,candidates)
    if eligible or not fs or support["contradictory_worlds"]:return None
    if len(fs)>1:kind="distinguish"
    elif not support["confirmed_empty_restrictor_worlds"]:kind="confirm_empty_restrictor"
    elif not support["confirmed_true_worlds"] or not support["confirmed_false_worlds"]:kind="confirm_both_outcomes"
    else:kind="confirm_distinct_worlds"
    avail=sorted(i for group in groups.values() for i in [next((i for i in group if compact(p[i]["world"]) not in buckets),None)] if i is not None)
    spent=sum(e["selection"]["partition_probes"] for e in entries if e["selection"] is not None)
    needed=len(avail)*len(fs)
    if spent+needed>5_000_000:return None
    best=None
    for j in avail:
        yes=[i for i in fs if bit(candidates[i][0],j)];no=[i for i in fs if not bit(candidates[i][0],j)]
        g=min(len(yes),len(no))
        useful={"distinguish":g>0,"confirm_empty_restrictor":not p[j]["world"]["restrictor"],
                "confirm_both_outcomes":((not support["confirmed_true_worlds"] and bool(yes)) or
                                         (not support["confirmed_false_worlds"] and bool(no))),
                "confirm_distinct_worlds":True}[kind]
        if useful and (best is None or g>best["guaranteed_elimination"]):
            best={"kind":kind,"experiment":p[j],"predicted_true_count":len(yes),"predicted_false_count":len(no),
                  "true_witness_behavior_id":candidates[yes[0]][1]["behavior_id"] if yes else None,
                  "false_witness_behavior_id":candidates[no[0]][1]["behavior_id"] if no else None,
                  "guaranteed_elimination":g,"guarantee_condition":"resolved_boolean_feedback_only",
                  "partition_probes":needed,"cumulative_partition_probes_after":spent+needed,
                  "surviving_catalog_indices_sha256":digest(fs),"active_evidence_sha256":active_hash}
    return best
def replay(api,p,groups,candidates,catalog_hash,lit_hash,ID,profile):
    root=f"procedural-acquisition:{ID}";status=api.call("procedural-status",id=ID)
    r=api.call("explain",key=root)["record"];meta=r["value"]["catalog"]
    assert r["kind"]=="IdeaProceduralAcquisitionInquiry" and not r["links"]
    assert meta["catalog_sha256"]==catalog_hash and meta["literal_equivalence_receipt_sha256"]==lit_hash
    assert meta["experiment_pool_sha256"]==digest(p) and meta["complete_finite_behavior_catalog"]
    assert meta["finite_behavior_classes"]==len(candidates)==17496
    entries=[];active_checks=oracle_checks=corrections=0
    for i in range(status["event_count"]):
        key=f"{root}:obs:{i:08}";r=api.call("explain",key=key)["record"];e=r["value"]
        assert r["kind"]=="IdeaProceduralAcquisitionObservation" and e["key"]==key
        links={"IN_PROCEDURAL_INQUIRY":root}
        if i:links["PREVIOUS_OBSERVATION"]=f"{root}:obs:{i-1:08}"
        if e["supersedes"] is not None:
            target=next(x for x in active(entries) if x["key"]==e["supersedes"])
            assert world(target["world"])==world(e["world"])
            links["SUPERSEDES_MEASUREMENT"]=target["key"];corrections+=1
        assert r["links"]==links
        req=e["request"];assert "truth" in req and req["truth"]==e["truth"] and req["source"]==e["source"]
        assert e["request_sha256"]==digest(sortvalue(req))
        assert e["previous_history_sha256"]==digest([ordered_entry(x) for x in entries])
        assert e["world_sha256"]==digest(world(e["world"])) and e["world"]==world(e["world"])
        assert e["source"]["complete_world_attested"]
        assert all(x["source"]["measurement_id"]!=e["source"]["measurement_id"] for x in entries)
        if e["source"]["kind"]=="controlled_simulator":
            assert e["source"]["profile"]==profile
            assert (oracle(e["world"]) if profile=="two_pass_and_failure" else bool(set(e["world"]["restrictor"])&set(e["world"]["scope"])) and bool(set(e["world"]["scope"])-set(e["world"]["restrictor"])))==e["truth"];oracle_checks+=1
        else:raise AssertionError("only controlled authored simulator source allowed")
        if e["mode"]=="active":
            chosen=choose(entries,p,groups,candidates)
            assert chosen==e["selection"] and req["experiment_id"]==chosen["experiment"]["id"]
            assert chosen["experiment"]["world"]==world(e["world"]) and e["supersedes"] is None
            active_checks+=1
        else:
            assert e["mode"]=="challenge" and e["selection"] is None
            assert world(req["world"])==world(e["world"]) and req.get("supersedes")==e["supersedes"]
        entries.append(e)
    last=0
    for i in range(status["historical_policy_count"]):
        key=f"{root}:policy:{i:08}";r=api.call("explain",key=key)["record"];v=r["value"]
        assert r["kind"]=="IdeaProceduralAcquisitionPolicy" and v["version"]==i
        n=v["through_events"];assert last<n<=len(entries);last=n
        fs,support,_,eligible,active_hash=analysis(entries[:n],p,groups,candidates)
        assert eligible and len(fs)==1 and candidates[fs[0]][1]==v["candidate"] and support==v["support"]
        assert v["catalog_sha256"]==catalog_hash and v["history_sha256"]==digest([ordered_entry(x) for x in entries[:n]])
        assert v["active_evidence_sha256"]==active_hash and not v["human_semantics_acquired"]
        assert v["cumulative_partition_probes"]==sum(e["selection"]["partition_probes"] for e in entries[:n] if e["selection"] is not None)
        proof=v["finite_program_proof"];d=v["candidate"]
        assert proof["worlds_checked"]==340 and proof["direct_and_learner_ast_node_steps"]==2*d["nodes"]*340
        assert proof["representative_ast_sha256"]==d["representative_ast_sha256"] and proof["finite_behavior_sha256"]==d["finite_behavior_sha256"]
        links={"ACQUIRED_FROM_INQUIRY":root,"LAST_ACTIVATION_OBSERVATION":f"{root}:obs:{n-1:08}"}
        if i:links["REPLACES_POLICY"]=f"{root}:policy:{i-1:08}"
        assert r["links"]==links
    fs,support,_,eligible,active_hash=analysis(entries,p,groups,candidates)
    assert status["survivor_count"]==len(fs) and status["surviving_catalog_indices_sha256"]==digest(fs)
    assert status["support"]==support and status["eligible_for_activation"]==eligible
    assert status["active_evidence_sha256"]==active_hash and status["history_sha256"]==digest([ordered_entry(x) for x in entries])
    return {"root_records":1,"events":len(entries),"active_selection_replays":active_checks,"simulator_label_replays":oracle_checks,
            "supersession_replays":corrections,"policy_prefix_replays":status["historical_policy_count"],"final_status":status["status"]}
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--binary",required=True,type=pathlib.Path)
    p.add_argument("--db",required=True,type=pathlib.Path);p.add_argument("--out",required=True,type=pathlib.Path)
    a=p.parse_args();a.out.mkdir(parents=True,exist_ok=False);b=a.binary.resolve();db=a.db.resolve()
    before=audit(b,db);trace=[];started=time.monotonic();api=API(b,db,trace,"independent-provenance-replay")
    try:
        p,groups,candidates,ch,lh=reconstruct();actual=api.call("procedural-catalog")
        assert actual["catalog_sha256"]==ch and actual["literal_equivalence_receipt_sha256"]==lh
        result={id:replay(api,p,groups,candidates,ch,lh,id,profile) for id,profile in [("a9j-public-comp-a","two_pass_and_failure"),("a9j-public-comp-b","both_overlap_and_external_scope")]};api.close()
    finally:
        api.abort();(a.out/"provenance-trace-private.json").write_text(json.dumps(trace,indent=2,sort_keys=True)+"\n")
    after=audit(b,db);assert before==after
    assert result=={id:{"root_records":1,"events":n,"active_selection_replays":n,"simulator_label_replays":n,"supersession_replays":0,"policy_prefix_replays":1,"final_status":"active"} for id,n in [("a9j-public-comp-a",15),("a9j-public-comp-b",14)]}
    report={"status":"passed","independent_python_complete_catalog_and_provenance_replay":True,
            "catalog_sha256":ch,"literal_equivalence_receipt_sha256":lh,"experiment_pool_sha256":digest(p),
            "finite_behavior_classes":len(candidates),"literal_behavior_classes":182,"experiment_worlds":len(p),
            "replayed":result,"logical_and_physical_graph_unchanged":True,"graph":after,
            "new_independent_evaluation":False,"wall_seconds":round(time.monotonic()-started,3)}
    (a.out/"provenance-summary.json").write_text(json.dumps(report,indent=2,sort_keys=True)+"\n");print(json.dumps(report,indent=2))
if __name__=="__main__":main()
