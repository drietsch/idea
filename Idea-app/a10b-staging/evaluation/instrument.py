#!/usr/bin/env python3
"""Prospectively fixed A8 scene mutations for A10b. No Store access."""
import copy
import hashlib
import json
from pathlib import Path
import sys

APP = Path(__file__).resolve().parents[2]
# Do not import this module through the old same-named module path; use the
# prior independent projector as a distinct module.
import importlib.util
old_dir = APP / "a9z-staging/integration"
sys.path.insert(0, str(old_dir))
spec = importlib.util.spec_from_file_location("a9z_independent_instrument", old_dir / "instrument.py")
prior = importlib.util.module_from_spec(spec)
spec.loader.exec_module(prior)
from teacher import teacher, canonical, sha

PLAN = APP / "a10b-clarification-actual-plan/AUTHORED-SCENE-PLAN.json"
D1 = json.loads(PLAN.read_bytes())["new_authored_D1"]

def manifest(identity, aliases=None):
    d = D1
    m = {"ledger":identity, "world":identity,
         "objects":[o["id"] for o in d["objects"]], "classes":[d["class"]["id"]],
         "places":[d["sites"][1]["id"],d["sites"][0]["id"]],
         "clock":d["clock"],
         "intervals":[{k:i[k] for k in ("id","start","end")} for i in d["intervals"]],
         "aliases":[{"kind":"class","id":d["class"]["id"],"text":d["class"]["alias"]}] +
             [{"kind":"place","id":s["id"],"text":s["alias"]} for s in d["sites"]] +
             [{"kind":"interval","id":i["id"],"text":i["alias"]} for i in d["intervals"]]}
    if aliases is not None:
        m["aliases"] = aliases
    return m

def init(identity):
    d = D1
    r = prior.LedgerRecipe(identity)
    m = manifest(identity)
    mid = r.append({"schema":prior.MANIFEST,"manifest":m})
    obj = d["objects"][0]["id"]
    klass = d["class"]["id"]
    yard = d["sites"][0]["id"]
    r.append({"schema":prior.MEMBER,"world":identity,"object":obj,"class":klass,"member":True})
    samples, transitions, certs = {}, {}, {}
    for t, actual_site in d["boundary_samples"]:
        for s in m["places"]:
            samples[t,s] = r.append({"schema":prior.SAMPLE,"world":identity,"object":obj,
                                    "site":s,"time":t,"present":s==actual_site})
    for t, frm, to in d["initial_transitions"]:
        transitions[t] = r.append({"schema":prior.TRANSITION,"world":identity,"object":obj,"from":frm,"to":to,"time":t})
    for scope in m["intervals"]:
        a,b = scope["start"],scope["end"]
        ts = next(x["times"] for x in d["initial_full_coverage"] if x["interval"] == scope["id"])
        certs[scope["id"]] = r.append({"schema":prior.COVERAGE,"world":identity,"object":obj,
            "places":m["places"],"interval":scope["id"],"start":a,"end":b,
            "start_site":yard,"end_site":yard,"start_sample_record":samples[a,yard],
            "end_sample_record":samples[b,yard],"transition_records":[transitions[t] for t in ts]})
    r.meta = {"manifest":mid, "membership":2,
              "boundary_samples":{f"{t}:{s}":i for (t,s),i in samples.items()},
              "transitions":transitions,"certificates":certs}
    return r

def independent_teacher(times):
    # Complete latent ground truth is compared independently but never sent in
    # A8 mutations. A discrete simulator, not human or real-world truth.
    yard = D1["sites"][0]["id"]; site = yard; states=[]
    for t in range(D1["clock"][0],D1["clock"][1]+1):
        for tt, frm, to in times:
            if tt == t:
                assert site == frm
                site = to
        states.append(site == yard)
    rows = ({"member":True,"states":states},)
    return [teacher(D1["question"],rows,i["start"],i["end"]) for i in D1["intervals"]]

def scope_choices(scene):
    # Only visible descriptors; deliberately exclude scene digest, record IDs,
    # provenance, truth, candidate ordering, and policy identity.
    m = scene["manifest"]
    choices = [(a["text"],i["start"],i["end"]) for a in m["aliases"] if a["kind"]=="interval"
               for i in m["intervals"] if a["id"]==i["id"]]
    return sorted(choices)

def snapshot(name, r, since, labels, invalid=False):
    data = {"name":name, "mutations":copy.deepcopy(r.mutations[since:]),
            "mutation_sha256":sha(r.mutations[since:]),
            "cumulative_view":copy.deepcopy(r.expected_view()),
            "teacher":labels, "valid_projection":not invalid}
    try:
        scene = prior.project_independent(r)
    except AssertionError as e:
        assert invalid and str(e)=="coverage witness inventory differs", (name,str(e))
        data["invalidity"] = str(e)
    else:
        assert not invalid, name
        got = [prior.directed_member(scene,D1["objects"][0]["id"],("away","toward"),
                                     D1["sites"][0]["id"],i["id"]) for i in D1["intervals"]]
        assert [x[0] for x in got] == labels
        data.update(projected_scene=scene,scope_choices=scope_choices(scene),
                    independent_directed_member=got)
    return data

def recipe():
    r = init(D1["ledger_and_world"])
    full = independent_teacher(D1["initial_transitions"])
    early = independent_teacher(D1["initial_transitions"][:2])
    assert full == D1["direct_teacher_before"] == [True,True]
    assert early == D1["direct_teacher_after"] == [True,False]
    stages=[snapshot("D1-before",r,0,full)]
    old_ids=copy.deepcopy(r.meta)
    replacements={}
    since=len(r.mutations)
    for t in (12,17):
        rid=r.meta["transitions"][t]
        p=r.payload(rid); p["schema"]=prior.ABSENT
        replacements[str(t)]={"old":rid,"replacement":r.correct(rid,p,f"authored explicit absence at directed tick {t}")}
        stages.append(snapshot(f"D1-after-absence-{t}",r,since,None,invalid=True))
        since=len(r.mutations)
    rid=r.meta["certificates"]["late-window"]
    p=r.payload(rid); p["transition_records"]=[]
    replacements["late-coverage"]={"old":rid,"replacement":r.correct(rid,p,"authored exact empty late interval complete coverage")}
    stages.append(snapshot("D1-after-certificate",r,since,early))
    a,b=stages[0]["projected_scene"],stages[-1]["projected_scene"]
    assert a["scene_digest"]!=b["scene_digest"] and a["revision_digest"]!=b["revision_digest"]
    assert scope_choices(a)==scope_choices(b)==[("window",0,10),("window",10,20)]
    def record_ids(scene,key):
        return [x["record"]["record_id"] for x in scene["objects"]["member-0"][key]]
    assert record_ids(a,"samples")==record_ids(b,"samples")
    assert record_ids(a,"witnesses")[:2]==record_ids(b,"witnesses")
    assert record_ids(a,"certificates")[0]==record_ids(b,"certificates")[0]

    # D2 separate branch, complete before/after; only the manifest alias
    # ordering is corrected, not geometry, endpoint or transition evidence.
    perm = init("a10b-authored-alias-permutation")
    perm_stages=[snapshot("D2-perm-before",perm,0,full)]
    since=len(perm.mutations); old=perm.meta["manifest"]
    p=perm.payload(old)
    p["manifest"]["aliases"].reverse()
    replacement=perm.correct(old,p,"authored alias inventory order permutation; same descriptors")
    perm_stages.append(snapshot("D2-perm-after",perm,since,full))
    assert perm_stages[0]["scope_choices"]==perm_stages[1]["scope_choices"]
    assert perm_stages[0]["projected_scene"]["scene_digest"]!=perm_stages[1]["projected_scene"]["scene_digest"]
    return {"schema":"a10b-independent-a8-instrument-recipe-v1",
            "actual_store_invoked":False,"candidate_predictions_accessed":False,
            "authored_discrete_simulator_only":True,"plan_sha256":hashlib.sha256(PLAN.read_bytes()).hexdigest(),
            "question":D1["question"],"D1":{"ledger":r.identity,"initial_record_ids":old_ids,
              "corrections":replacements,"stages":stages},
            "D2_alias_permutation":{"ledger":perm.identity,"old_manifest":old,"replacement":replacement,"stages":perm_stages}}

if __name__ == "__main__":
    print(json.dumps(recipe(), indent=2, sort_keys=True))
