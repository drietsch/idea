#!/usr/bin/env python3
"""Prospectively fixed A10 prior regression and adverse setup commitments.

No A10 candidate invocation here. Read only the original SHA-pinned archived
A9x/y/z actual receipts and fully authored simulator control requests.
Never publish the assembled private fixture archive/actual receipt payloads.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import zipfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
ARCHIVES = {
    "x": ("IDEA-A9x-final-verification-private.zip", "b388c3b56d6af769e220984346553670000ddac8e7c4f178f62feb191ff1d3fe",
          "graph-tools/a9x-root/actual-eval/RPC-RECORDS.jsonl"),
    "y": ("IDEA-A9y-final-verification-private.zip", "cd94e24fd5bdea384f64b81c6a887fa0d4ce977f0eed8e78af49e3be063ae517",
          "graph-tools/a9y-root/actual/RPC-RECORDS.jsonl"),
    "z": ("IDEA-A9z-final-verification-private.zip", "fbeb448c1429d50ef6e4af1eaa5276a1b851577eced0ce3b298d0ccb3b3f2a98",
          "graph-tools/a9z-root/actual-r2/RPC-RECORDS.jsonl"),
}
# Fixed selection BEFORE A10 outputs. Cases are from previous complete verified
# physical heldouts, with a truth mix; no selection on the new interface.
SELECTED = [
 ("X1","x",109,"a9x-actual-held-0-3545",False),
 ("X2","x",122,"a9x-actual-held-1-3545",False),
 ("X3","x",131,"a9x-actual-held-2-1773",True),
 ("Y1","y",48,"a9y-actual-held-0-4",True),
 ("Y2","y",58,"a9y-actual-held-1-0",False),
 ("Y3","y",84,"a9y-actual-held-3-0",True),
 ("Z1","z",32,"a9z-actual-held-0-4-0-5",True),
 ("Z2","z",804,"a9z-actual-held-1-3-1-10",True),
 ("Z3","z",989,"a9z-actual-held-1-3-2-10",False),
 ("P1","z",1278,"a9z-control-aggregate-partial",True),
 ("P2","z",1280,"a9z-control-aggregate-partial",False),
 ("P3","z",1276,"a9z-control-aggregate-partial",None),
]
POINT = {"kind": "point_ticks", "ticks": ["t0","t1","t2"]}
ROOTS = [
    "a9x-event:a9x-actual-frame-0","a9x-event:a9x-actual-frame-1","a9x-event:a9x-actual-frame-2",
    "a9y-factor:a9y-actual-factor","a9z-interval:a9z-actual-interval",
]
AMB_SOURCE = "a9y-ambiguity-source-no-leave"
AMB_POLICY = "a9y-ambiguity-factor"


def canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",",":")).encode("utf-8")


def sha(value):
    return hashlib.sha256(canonical(value)).hexdigest()


def file_sha(path):
    with Path(path).open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def require(condition, why):
    if not condition:
        raise AssertionError(why)


def question_request(raw, ledger, extent, world=None):
    return {"question":raw,"scope":{"ledger":ledger,"world":world or ledger,"extent":extent}}


def interval(start,end,identity="watch-scope"):
    return {"kind":"interval","interval_id":identity,"start":start,"end":end}


def load_rows(z, name):
    out=[]
    with z.open(name) as f:
        for i,line in enumerate(f):
            row=json.loads(line)
            require(row["sequence"]==i,(name,i,"legacy sequence differs"))
            out.append(row)
    return out


def matching(rows, op, **fields):
    vals=[r for r in rows if r["request"]["op"]==op and all(r["request"].get(k)==v for k,v in fields.items())]
    require(bool(vals),(op,fields,"prior request unavailable"))
    return vals


def private_fixture(archives):
    # Exact original independent evidence archive identity; no downloaded
    # corpus and no current candidate output used to choose examples.
    zips={}
    for key,(filename,digest,name) in ARCHIVES.items():
        p=archives/filename
        require(file_sha(p)==digest,(filename,"prior evidence ZIP differs"))
        zips[key]=zipfile.ZipFile(p)
    # Stream huge Z log: retain only selected rows and exact control mutations.
    all_rows={}
    wanted_z={x[2] for x in SELECTED if x[1]=="z"}
    z_keep={"a9z-control-aggregate-partial","a9z-control-ambiguous-alias","a9z-control-no-unknown"}
    z_controls=[]
    with zips["z"].open(ARCHIVES["z"][2]) as f:
        for i,line in enumerate(f):
            r=json.loads(line)
            require(r["sequence"]==i,"prior Z log sequence")
            q=r["request"]
            if i in wanted_z or q.get("ledger") in z_keep or q.get("world") in z_keep or q["op"]=="a9z-challenge":
                z_controls.append(r)
    all_rows["z"]={r["sequence"]:r for r in z_controls}
    for key in ("x","y"):
        all_rows[key]={r["sequence"]:r for r in load_rows(zips[key],ARCHIVES[key][2])}
    cases=[]
    for label,source,index,ledger,want in SELECTED:
        row=all_rows[source][index]
        req,receipt=row["request"],row["response"]["result"]
        require(row["response"]["ok"] and req["ledger"]==req["world"]==ledger and receipt["answer"] is want,
                (label,"legacy expected result differs"))
        require(sha({k:v for k,v in receipt.items() if k!="receipt_sha256"})==receipt["receipt_sha256"],"legacy receipt digest differs")
        if source in ("x","y"):
            extent=copy.deepcopy(POINT)
        else:
            binding=receipt["binding_inventory"]["bindings"][0]
            a,b=binding["endpoints"]
            extent=interval(a,b,binding["interval_id"])
        applicable=([f"a9x-event:{req['id']}","a9y-factor:a9y-actual-factor"] if source=="x"
                    else ["a9y-factor:a9y-actual-factor"] if source=="y" else ["a9z-interval:a9z-actual-interval"])
        cases.append({"id":label,"source":source,"prior_archive_sha256":ARCHIVES[source][1],
                      "prior_member":ARCHIVES[source][2],"prior_sequence":index,
                      "legacy_request":req,"legacy_receipt":receipt,
                      "request":question_request(req["raw"],ledger,extent),
                      "expected_status":"conditional_executable_consensus" if want is not None else "abstain_unresolved_evidence",
                      "expected_answer":want,"expected_current_candidate_roots":applicable})
    z_ingest={}
    for ledger in sorted(z_keep):
        x=matching(z_controls,"a9z-evidence-ingest",ledger=ledger)[0]
        require(x["response"]["ok"],"prior instrument ingest was not successful")
        z_ingest[ledger]=x
    # Recreate genuine ambiguity branch with the *prior exact actual* active
    # measurement/activation commands. It was never part of clean v7s.
    amb_log=load_rows(zips["y"],"graph-tools/a9y-root/actual/model-disagreement/RPC-RECORDS.jsonl")
    setup_ops={"a9x-scene-ingest","a9x-event-start","a9x-event-observe","a9x-event-activate",
               "a9y-start","a9y-observe","a9y-activate"}
    ambiguity_setup=[r for r in amb_log if r["request"]["op"] in setup_ops]
    require(all(r["response"]["ok"] for r in ambiguity_setup),"prior actual ambiguity setup failed")
    amb_query=matching(amb_log,"a9y-apply",id=AMB_POLICY)[0]
    amb_receipt=amb_query["response"]["result"]
    require(amb_receipt["status"]=="abstain_model_disagreement" and amb_receipt["answer"] is None,"prior genuine model disagreement absent")
    first_amb=matching(amb_log,"a9x-event-observe",id=AMB_SOURCE)[0]["request"]["request"]
    amb_rev=copy.deepcopy(first_amb)
    amb_rev["supersedes"]=amb_rev["teacher"]["id"]
    amb_rev["teacher"]["id"]="a10-irrelevant-stale-source-revision"
    # Exact prior same-label X-source revision, prior actual proof challenge,
    # and contradictory Z teacher challenge.
    stale_x=matching(list(all_rows["y"].values()),"a9x-event-challenge",id="a9x-actual-frame-0")[-1]["request"]
    require(stale_x["request"].get("supersedes"),"prior source same-label supersession missing")
    proof_log=load_rows(zips["z"],"graph-tools/a9z-root/actual-r2/stale-proof-generation/RPC-RECORDS.jsonl")
    proof=matching(proof_log,"procedural-challenge",id="a9x-inq-q1")[0]["request"]
    contradiction=matching(z_controls,"a9z-challenge",id="a9z-actual-interval")
    contradiction=next(x["request"] for x in contradiction if x["response"].get("result",{}).get("status")=="contradictory_or_no_surviving_program")
    main={c["id"]:c for c in cases}
    never={"op":"a9x-event-start","id":"a10-never-activated-point-root",
           "raw":main["X1"]["request"]["question"],"ledger":main["X1"]["request"]["scope"]["ledger"],
           "world":main["X1"]["request"]["scope"]["world"]}
    amb_scope=matching(z_controls,"a9z-apply",ledger="a9z-control-ambiguous-alias")[0]
    missing_cov=matching(z_controls,"a9z-apply",ledger="a9z-control-no-unknown")[0]
    require(amb_scope["response"]["result"]["answer"] is None and missing_cov["response"]["result"]["answer"] is None,
            "prior actual adverse fixtures missing")
    bad_extent=copy.deepcopy(main["Z1"]["request"])
    bad_extent["scope"]["extent"]=interval(0,3)
    controls=[
      {"id":"C1","kind":"same_label_source_revision_relevant","branch":"stale-source",
       "setup":[stale_x,{"op":"a9x-event-activate","id":"a9x-actual-frame-0"}],"request":main["Y1"]["request"],
       "expected_status":"abstain_stale_relevant","expected_answer":None,"stale_verify":"Y1"},
      {"id":"C2","kind":"relevant_proof_generation","branch":"stale-proof","setup":[proof],
       "request":main["Z1"]["request"],"expected_status":"abstain_stale_relevant","expected_answer":None},
      {"id":"C4","kind":"new_verified_never_activated_root","branch":"never","setup":[never],
       "request":main["X1"]["request"],"expected_status":"conditional_executable_consensus","expected_answer":False},
      {"id":"C5","kind":"genuine_learned_model_conflict","branch":"ambiguity","setup":[r["request"] for r in ambiguity_setup],
       "request":question_request(amb_query["request"]["raw"],amb_query["request"]["ledger"],POINT),
       "expected_status":"abstain_conflicting_programs","expected_answer":None},
      {"id":"C3","kind":"certified_disjoint_stale_point_root","branch":"irrelevant-stale","from_branch":"ambiguity",
       "setup":[{"op":"a9x-event-challenge","id":AMB_SOURCE,"request":amb_rev},{"op":"a9x-event-activate","id":AMB_SOURCE}],
       "request":main["Z1"]["request"],"expected_status":"conditional_executable_consensus","expected_answer":True},
      {"id":"C6","kind":"contradictory_current_teacher","branch":"contradictory","setup":[contradiction],
       "request":main["Z1"]["request"],"expected_status":"abstain_contradictory_evidence","expected_answer":None},
      {"id":"C7","kind":"same_spelled_interval_alias_distinct_scopes","branch":"ambiguous-scope",
       "setup":[z_ingest["a9z-control-ambiguous-alias"]["request"]],
       "request":question_request(amb_scope["request"]["raw"],amb_scope["request"]["ledger"],None),
       "expected_status":"abstain_ambiguous_scope","expected_answer":None},
      {"id":"C8","kind":"mismatched_explicit_interval","branch":"main","setup":[],"request":bad_extent,
       "expected_status":"abstain_unresolved_evidence","expected_answer":None},
      {"id":"C9","kind":"missing_interval_coverage","branch":"missing-coverage","setup":[z_ingest["a9z-control-no-unknown"]["request"]],
       "request":question_request(missing_cov["request"]["raw"],missing_cov["request"]["ledger"],interval(10,20)),
       "expected_status":"abstain_unresolved_evidence","expected_answer":None},
      {"id":"C10","kind":"missing_ledger_manifest","branch":"main","setup":[],
       "request":question_request(main["Z1"]["request"]["question"],"a10-absent-evidence-ledger",interval(0,4)),
       "expected_status":"abstain_unresolved_evidence","expected_answer":None},
      {"id":"C11","kind":"tampered_question_receipt","branch":"main","setup":[],"receipt_from":"Y1","expected_rpc":"reject"},
      {"id":"C12","kind":"oversize_transport_and_token_bound","branch":"main","setup":[],
       "bound_recovery_case":"Y1","expected_rpc":"reject_and_recover"},
    ]
    require(len(controls)==12 and len({c["id"] for c in controls})==12,"control denominator differs")
    for z in zips.values():z.close()
    return {"schema":"a10-private-prospective-physical-regressions-v1","source_archives":ARCHIVES,
            "initial_policy_roots":ROOTS,"prior_cases":cases,
            "partial_reobserve":z_ingest["a9z-control-aggregate-partial"],"controls":controls,
            "ambiguity_prior_legacy":amb_query,"ambiguous_scope_prior_legacy":amb_scope,"missing_coverage_prior_legacy":missing_cov,
            "adverse_archive_commitments":{"ambiguity_setup_sha256":sha(ambiguity_setup),"source_revision_sha256":sha(stale_x),
                                           "proof_challenge_sha256":sha(proof),"contradiction_sha256":sha(contradiction)},
            "not_claimed":"No legitimate separate cross-policy conflict acquired in fixed domain; C5 is genuine within-policy competing models. Actual >32-root or aggregate-model bound not artificially populated; transport cap tested; model/record cap failures remain honest blockers.",
            "scope_note":"Exact point coordinate strings t0,t1,t2 from authenticated prior point manifest; explicit interval aliases use actual watch-scope ID and endpoints. C7 null extent intentionally exposes both admissible interval scopes and absent-point unresolved secondary.",
            "simulator_only":True,"independent_human_test":False,"new_corpus":False}


def freeze(archives, output):
    data=private_fixture(archives)
    with output.open("xb") as f:f.write(canonical(data))
    print("A10 fixed prospective private fixture",file_sha(output),"prior",len(data["prior_cases"]),"adverse",len(data["controls"]))


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("archive_directory",type=Path);p.add_argument("private_fixture",type=Path)
    a=p.parse_args();a.private_fixture.parent.mkdir(parents=True,exist_ok=True)
    freeze(a.archive_directory,a.private_fixture)
