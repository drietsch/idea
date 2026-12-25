#!/usr/bin/env python3
"""Independent read-only Python replay of authored A9h smoke record provenance.

Only the eight named A9h smoke inquiries are opened. No new experiments or
observations, no source corpus and no other graph records are examined.
"""
import argparse, hashlib, json, pathlib, time
from quantifier_smoke import API, audit

FAMILIES=["forall_restrictor_implies_scope","exists_restrictor_and_scope","no_intersection",
          "exists_restrictor_and_not_scope","nonempty_forall","exactly_one_intersection"]
PROFILES=["all_pass","any_pass","no_overlap","has_failed_member","all_nonempty","exactly_one_pass"]
def compact(x):return json.dumps(x,ensure_ascii=False,separators=(",",":"))
def digest(x):return hashlib.sha256(compact(x).encode()).hexdigest()
def sortvalue(x):
    if isinstance(x,dict):return {k:sortvalue(v) for k,v in sorted(x.items())}
    if isinstance(x,list):return [sortvalue(v) for v in x]
    return x
def world(x):
    return {"universe":sorted(x["universe"]),"restrictor":sorted(x["restrictor"]),
            "scope":sorted(x["scope"]),"complete_membership":x["complete_membership"]}
def source(x):
    y={k:x[k] for k in ["kind","measurement_id","complete_world_attested"]}
    if x["kind"]=="controlled_simulator":y["profile"]=x["profile"]
    return y
def experiment(x):return {"id":x["id"],"world":world(x["world"])}
def selection(x):
    if x is None:return None
    return {"kind":x["kind"],"experiment":experiment(x["experiment"]),
            "guaranteed_elimination":x["guaranteed_elimination"],"predicted_true":x["predicted_true"],
            "predicted_false":x["predicted_false"],"surviving_space_sha256":x["surviving_space_sha256"],
            "active_evidence_sha256":x["active_evidence_sha256"]}
def ordered_entry(x):
    # Rust serializes typed struct fields in declaration order, while its
    # serde_json Value objects have lexically ordered keys.
    return {"key":x["key"],"mode":x["mode"],"request":sortvalue(x["request"]),
            "request_sha256":x["request_sha256"],"previous_history_sha256":x["previous_history_sha256"],
            "world":world(x["world"]),"world_sha256":x["world_sha256"],"truth":x["truth"],
            "source":source(x["source"]),"supersedes":x["supersedes"],"selection":selection(x["selection"])}
def pool():
    p=[]
    for n in range(1,4):
        u=[f"q{i}" for i in range(n)]
        for code in range(4**n):
            k=code;r=[];s=[]
            for x in u:
                bits=k%4;k//=4
                if bits&1:r.append(x)
                if bits&2:s.append(x)
            w=world({"universe":u,"restrictor":r,"scope":s,"complete_membership":True})
            p.append({"id":"setworld-"+digest(w)[:32],"world":w})
    return p
def direct(f,w):
    flags=[x in w["scope"] for x in w["restrictor"]]
    # Third implementation, direct Python list predicates.
    return [all(flags),any(flags),not any(flags),not all(flags),bool(flags) and all(flags),flags.count(True)==1][FAMILIES.index(f)]
def active(entries):
    superseded={x["supersedes"] for x in entries if x["supersedes"] is not None}
    return [x for x in entries if x["key"] not in superseded]
def analysis(entries):
    a=active(entries);groups={}
    for e in a:
        key=compact(world(e["world"]))
        groups.setdefault(key,[]).append(e["truth"])
    confirmed={}
    conflicts=unknowns=0
    for k,labels in groups.items():
        if True in labels and False in labels:conflicts+=1
        if None in labels:unknowns+=1
        if None not in labels and not (True in labels and False in labels):
            confirmed[k]=labels[0]
    survivors=[f for f in FAMILIES if all(direct(f,json.loads(k))==v for k,v in confirmed.items())]
    support={"confirmed_worlds":len(confirmed),
             "confirmed_true_worlds":list(confirmed.values()).count(True),
             "confirmed_false_worlds":list(confirmed.values()).count(False),
             "confirmed_empty_restrictor_worlds":sum(not json.loads(k)["restrictor"] for k in confirmed),
             "unknown_worlds":unknowns,"contradictory_worlds":conflicts}
    eligible=(len(survivors)==1 and len(confirmed)>=2 and support["confirmed_true_worlds"]>0
              and support["confirmed_false_worlds"]>0 and support["confirmed_empty_restrictor_worlds"]>0 and not conflicts)
    return survivors,support,groups,eligible,digest([ordered_entry(e) for e in a])
def choose(entries,p):
    fs,support,groups,eligible,evidence=analysis(entries)
    if eligible or not fs or support["contradictory_worlds"]:return None
    if len(fs)>1:kind="distinguish"
    elif not support["confirmed_empty_restrictor_worlds"]:kind="confirm_empty_restrictor"
    elif not support["confirmed_true_worlds"] or not support["confirmed_false_worlds"]:kind="confirm_both_outcomes"
    else:kind="confirm_distinct_worlds"
    best=None
    for e in p:
        if compact(e["world"]) in groups:continue
        yes=[f for f in fs if direct(f,e["world"])];no=[f for f in fs if f not in yes]
        g=min(len(yes),len(no))
        useful={"distinguish":g>0,"confirm_empty_restrictor":not e["world"]["restrictor"],
                "confirm_both_outcomes":((not support["confirmed_true_worlds"] and bool(yes)) or
                                         (not support["confirmed_false_worlds"] and bool(no))),
                "confirm_distinct_worlds":True}[kind]
        if useful and (best is None or g>best["guaranteed_elimination"]):
            best={"kind":kind,"experiment":e,"guaranteed_elimination":g,"predicted_true":yes,"predicted_false":no,
                  "surviving_space_sha256":digest(fs),"active_evidence_sha256":evidence}
    return best
def verify_inquiry(api,ident,p):
    root=f"quantifier-program:{ident}"
    status=api.call("quantifier-status",id=ident)
    r=api.call("explain",key=root)["record"];meta=r["value"]
    assert r["kind"]=="IdeaQuantifierProgramInquiry" and not r["links"]
    assert meta["experiment_count"]==len(p)==84 and meta["experiment_pool_sha256"]==digest(p)
    assert meta["hypothesis_domain_version"]=="a9h-six-set-programs-v1"
    assert [x["family"] for x in meta["candidate_definitions"]]==FAMILIES
    assert meta["candidate_domain_sha256"]==digest(sortvalue(meta["candidate_definitions"]))
    assert meta["spec"]["closed_hypothesis_domain_attested"] and not meta["human_semantics_acquired"]
    entries=[];active_checks=oracle_checks=corrections=0
    for i in range(status["event_count"]):
        key=f"{root}:obs:{i:08}";r=api.call("explain",key=key)["record"];e=r["value"]
        assert r["kind"]=="IdeaQuantifierProgramObservation" and e["key"]==key
        links={"IN_QUANTIFIER_INQUIRY":root}
        if i:links["PREVIOUS_OBSERVATION"]=f"{root}:obs:{i-1:08}"
        if e["supersedes"] is not None:
            target=next(x for x in active(entries) if x["key"]==e["supersedes"])
            assert world(target["world"])==world(e["world"])
            links["SUPERSEDES_MEASUREMENT"]=target["key"];corrections+=1
        assert r["links"]==links
        req=e["request"];assert "truth" in req and req["truth"]==e["truth"] and req["source"]==e["source"]
        assert e["request_sha256"]==digest(sortvalue(req))
        assert e["previous_history_sha256"]==digest([ordered_entry(x) for x in entries])
        assert e["world_sha256"]==digest(world(e["world"]))
        assert e["world"]==world(e["world"]) and e["world"]["complete_membership"]
        assert len(set(e["world"]["universe"]))==len(e["world"]["universe"])
        assert set(e["world"]["restrictor"])<=set(e["world"]["universe"]) and set(e["world"]["scope"])<=set(e["world"]["universe"])
        assert e["source"]["complete_world_attested"]
        assert all(x["source"]["measurement_id"]!=e["source"]["measurement_id"] for x in entries)
        if e["source"]["kind"]=="controlled_simulator":
            f=FAMILIES[PROFILES.index(e["source"]["profile"])]
            assert direct(f,e["world"])==e["truth"];oracle_checks+=1
        else:assert e["source"]["kind"]=="caller_attested"
        if e["mode"]=="active":
            chosen=choose(entries,p)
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
        assert r["kind"]=="IdeaQuantifierProgramPolicy" and v["version"]==i
        n=v["through_events"];assert last<n<=len(entries);last=n
        fs,support,_,eligible,active_hash=analysis(entries[:n])
        assert eligible and fs==[v["family"]] and support==v["support"]
        assert v["history_sha256"]==digest([ordered_entry(x) for x in entries[:n]]) and v["active_evidence_sha256"]==active_hash
        assert v["program"]==next(x for x in meta["candidate_definitions"] if x["family"]==v["family"])
        assert v["program_sha256"]==digest(sortvalue(v["program"])) and not v["human_semantics_acquired"]
        links={"ACQUIRED_FROM_INQUIRY":root,"LAST_ACTIVATION_OBSERVATION":f"{root}:obs:{n-1:08}"}
        if i:links["REPLACES_POLICY"]=f"{root}:policy:{i-1:08}"
        assert r["links"]==links
    fs,support,_,eligible,active_hash=analysis(entries)
    assert status["surviving_programs"]==fs and status["support"]==support
    assert status["eligible_for_activation"]==eligible and status["active_evidence_sha256"]==active_hash
    assert status["history_sha256"]==digest([ordered_entry(x) for x in entries])
    return {"id":ident,"events":len(entries),"active_selection_replays":active_checks,"simulator_label_replays":oracle_checks,
            "supersession_replays":corrections,"policy_prefix_replays":status["historical_policy_count"],
            "status":status["status"],"surviving_families":fs}
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--binary",required=True,type=pathlib.Path)
    p.add_argument("--db",required=True,type=pathlib.Path);p.add_argument("--out",required=True,type=pathlib.Path)
    a=p.parse_args();a.out.mkdir(parents=True,exist_ok=False);b=a.binary.resolve();db=a.db.resolve()
    before=audit(b,db);trace=[];started=time.monotonic();api=API(b,db,trace,"independent-provenance-replay");p=pool()
    try:
        results=[verify_inquiry(api,i,p) for i in [f"a9h-dev-{i}" for i in range(6)]+["a9h-dev-outside","a9h-dev-unanswered"]]
        api.close()
    finally:
        api.abort();(a.out/"provenance-trace-private.json").write_text(json.dumps(trace,indent=2,sort_keys=True)+"\n")
    after=audit(b,db);assert before==after
    totals={k:sum(r[k] for r in results) for k in ["events","active_selection_replays","simulator_label_replays","supersession_replays","policy_prefix_replays"]}
    assert totals=={"events":28,"active_selection_replays":21,"simulator_label_replays":20,"supersession_replays":2,"policy_prefix_replays":8}
    result={"status":"passed","independent_python_provenance_replay":True,"new_independent_evaluation":False,
            "experiment_pool_count":len(p),"experiment_pool_sha256":digest(p),"root_records":len(results),
            "totals":totals,"results":results,"logical_and_physical_graph_unchanged":True,
            "records":before["records"],"logical_sha256":before["logical_sha256"],"physical_sha256":before["physical_sha256"],
            "wall_seconds":round(time.monotonic()-started,3)}
    (a.out/"provenance-summary.json").write_text(json.dumps(result,indent=2,sort_keys=True)+"\n");print(json.dumps(result,indent=2))
if __name__=="__main__":main()
