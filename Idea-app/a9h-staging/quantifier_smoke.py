#!/usr/bin/env python3
"""A9h controlled authored acquisition through actual IDEA serve protocol.

Use an isolated disposable graph copy, not a frozen evaluator or canonical
research database. No corpus, held-out rows, or external data are used.
"""
import argparse, hashlib, json, pathlib, subprocess, time

PROFILES = [
    ("all_pass","forall_restrictor_implies_scope","opaque-kappa"),
    ("any_pass","exists_restrictor_and_scope","opaque-lambda"),
    ("no_overlap","no_intersection","opaque-mu"),
    ("has_failed_member","exists_restrictor_and_not_scope","opaque-nu"),
    ("all_nonempty","nonempty_forall","opaque-xi"),
    ("exactly_one_pass","exactly_one_intersection","opaque-omicron"),
]
def spec(symbol):
    return {"schema":"idea-a9h-quantifier-spec-v1","operator_symbol":symbol,
            "closed_hypothesis_domain_attested":True,
            "operational_domain":"finite_complete_set_world_v1"}
def world(r,s):
    return {"universe":["lab-d","lab-b","lab-a","lab-c"],"restrictor":r,"scope":s,"complete_membership":True}
WORLDS = [
    world([],["lab-b"]),
    world(["lab-c","lab-a","lab-b"],["lab-a","lab-d"]),
    world(["lab-b","lab-a"],["lab-d","lab-a","lab-b"]),
    world(["lab-c","lab-a"],["lab-b","lab-d"]),
]
def oracle(profile,w):
    # Authored, direct Python cross-check of complete operational sets.
    # Not another independently sourced language label or evaluation corpus.
    flags=[item in w["scope"] for item in w["restrictor"]]
    return {"all_pass":lambda:all(flags),"any_pass":lambda:any(flags),
            "no_overlap":lambda:not any(flags),"has_failed_member":lambda:not all(flags),
            "all_nonempty":lambda:bool(flags) and all(flags),"exactly_one_pass":lambda:flags.count(True)==1}[profile]()
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def caller(mid):return {"kind":"caller_attested","measurement_id":mid,"complete_world_attested":True}
def challenge(w,t,mid,supersedes=None):
    return {"world":w,"truth":t,"source":caller(mid),"supersedes":supersedes}
def audit(binary,db):
    v=json.loads(subprocess.run([str(binary),str(db),"snapshot-audit"],check=True,capture_output=True,text=True).stdout)
    return {"records":v["records"],"logical_sha256":v["logical_sha256"],"kinds":v["kinds"],
            "physical_sha256":sha(db)}
def delta(a,b):
    return {k:b["kinds"].get(k,0)-a["kinds"].get(k,0)
            for k in set(a["kinds"])|set(b["kinds"]) if b["kinds"].get(k,0)!=a["kinds"].get(k,0)}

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
        if self.proc.poll() is None:
            self.proc.stdin.close()
            assert self.proc.wait()==0
    def abort(self):
        if self.proc.poll() is None:self.proc.kill();self.proc.wait()

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--binary",required=True,type=pathlib.Path)
    p.add_argument("--db",required=True,type=pathlib.Path,help="disposable copy only")
    p.add_argument("--out",required=True,type=pathlib.Path,help="fresh private receipt directory")
    a=p.parse_args();a.out.mkdir(parents=True,exist_ok=False)
    b=a.binary.resolve();db=a.db.resolve();binary_sha=sha(b);started=time.monotonic();trace=[];api=None
    before=audit(b,db);acquired=[];status_by_id={};receipts={}
    try:
        api=API(b,db,trace,"acquire")
        for i,(profile,family,symbol) in enumerate(PROFILES):
            ident=f"a9h-dev-{i}"
            v=api.call("quantifier-simulate",id=ident,spec=spec(symbol),profile=profile)
            st=v["status"];assert st["status"]=="active" and st["survivor_count"]==1
            assert st["active_policy"]["family"]==family and st["active_policy"]["version"]==0
            assert st["support"]["confirmed_empty_restrictor_worlds"]>0
            assert st["support"]["confirmed_true_worlds"]>0 and st["support"]["confirmed_false_worlds"]>0
            assert not st["human_semantics_acquired"] and not st["world_commitment"]
            status_by_id[ident]=st
            checks=[]
            for j,w in enumerate(WORLDS):
                result=api.call("quantifier-apply",id=ident,world=w)
                assert result["status"]=="conditional_operational_prediction" and result["answer"]==oracle(profile,w)
                assert not result["world_commitment"] and not result["human_semantics_acquired"]
                proof=api.call("quantifier-verify",id=ident,world=w,receipt=result)
                assert proof["verified"] and proof["prediction_checked"] and proof["answer"]==result["answer"]
                receipts[(ident,j)]=result;checks.append(result["answer"])
            acquired.append({"id":ident,"opaque_symbol":symbol,"profile":profile,"family":family,
                             "measurements":st["event_count"],"support":st["support"],"answers":checks})
            print(json.dumps(acquired[-1]),flush=True)
        incomplete=dict(WORLDS[1],complete_membership=False)
        x=api.call("quantifier-apply",id="a9h-dev-0",world=incomplete)
        assert x["status"]=="abstain_incomplete_membership" and x["answer"] is None
        assert not api.call("quantifier-verify",id="a9h-dev-0",world=incomplete,receipt=x)["prediction_checked"]
        forged=dict(receipts[("a9h-dev-0",2)],answer=False)
        api.call("quantifier-verify",id="a9h-dev-0",world=WORLDS[2],receipt=forged,expect_error=True)
        api.close();after_acquire=audit(b,db)
        n=sum(x["measurements"] for x in acquired)
        assert delta(before,after_acquire)=={"IdeaQuantifierProgramInquiry":6,"IdeaQuantifierProgramObservation":n,"IdeaQuantifierProgramPolicy":6}
        assert after_acquire["records"]==before["records"]+12+n

        # Fresh process/cold Store, exact responses. Read-only application and
        # verification must not append or change physical graph bytes.
        api=API(b,db,trace,"cold-replay")
        for ident,st in status_by_id.items():
            assert api.call("quantifier-status",id=ident)==st
            for j,w in enumerate(WORLDS):
                r=api.call("quantifier-apply",id=ident,world=w)
                assert r==receipts[(ident,j)]
                assert api.call("quantifier-verify",id=ident,world=w,receipt=r)["verified"]
        api.close();after_cold=audit(b,db);assert after_cold==after_acquire

        # Unknown/conflict evidence, immutable correction, stale-version
        # rejection, and explicit reactivation.
        api=API(b,db,trace,"challenge-and-correction")
        ident="a9h-dev-0";w=WORLDS[2];old=receipts[(ident,2)]
        x=api.call("quantifier-challenge",id=ident,feedback=challenge(w,None,"manual-unknown"))
        unknown_key=x["unresolved_measurement_worlds"][0]["unknown_measurements"][0]
        assert x["status"]=="challenged"
        assert api.call("quantifier-apply",id=ident,world=w)["status"]=="abstain_unknown_measurement"
        assert api.call("quantifier-apply",id=ident,world=WORLDS[1])["status"]=="challenged"
        api.call("quantifier-verify",id=ident,world=w,receipt=old,expect_error=True)
        x=api.call("quantifier-challenge",id=ident,feedback=challenge(w,True,"manual-known"))
        assert x["support"]["unknown_worlds"]==1
        assert api.call("quantifier-apply",id=ident,world=w)["answer"] is None
        x=api.call("quantifier-challenge",id=ident,feedback=challenge(w,True,"manual-correct-unknown",unknown_key))
        assert x["support"]["unknown_worlds"]==0 and x["status"]=="challenged"
        x=api.call("quantifier-activate",id=ident);assert x["active_policy"]["version"]==1
        second=api.call("quantifier-apply",id=ident,world=w);assert second["answer"] is True
        x=api.call("quantifier-challenge",id=ident,feedback=challenge(w,False,"manual-conflict"))
        assert x["status"]=="contradictory_evidence"
        conflict_key=x["unresolved_measurement_worlds"][0]["negative_measurements"][0]
        assert api.call("quantifier-apply",id=ident,world=WORLDS[1])["status"]=="abstain_conflicting_measurements"
        api.call("quantifier-activate",id=ident,expect_error=True)
        x=api.call("quantifier-challenge",id=ident,feedback=challenge(w,True,"manual-correct-conflict",conflict_key))
        assert x["support"]["contradictory_worlds"]==0 and x["status"]=="challenged"
        x=api.call("quantifier-activate",id=ident);assert x["active_policy"]["version"]==2
        third=api.call("quantifier-apply",id=ident,world=w);assert third["answer"] is True
        api.call("quantifier-verify",id=ident,world=w,receipt=second,expect_error=True)
        assert api.call("quantifier-verify",id=ident,world=w,receipt=third)["verified"]
        corrected_status=x
        outside="a9h-dev-outside"
        api.call("quantifier-start",id=outside,spec=spec("opaque-outside"))
        empty_a={"universe":["local-one"],"restrictor":[],"scope":[],"complete_membership":True}
        empty_b={"universe":["local-two"],"restrictor":[],"scope":[],"complete_membership":True}
        api.call("quantifier-challenge",id=outside,feedback=challenge(empty_a,True,"outside-first"))
        exhausted=api.call("quantifier-challenge",id=outside,feedback=challenge(empty_b,False,"outside-second"))
        assert exhausted["status"]=="no_surviving_program" and exhausted["support"]["contradictory_worlds"]==0
        api.call("quantifier-activate",id=outside,expect_error=True)
        assert api.call("quantifier-apply",id=outside,world=empty_a)["status"]=="abstain_no_surviving_program"
        unanswered="a9h-dev-unanswered"
        api.call("quantifier-start",id=unanswered,spec=spec("opaque-unanswered"))
        first=api.call("quantifier-next",id=unanswered)["selection"]
        q={"experiment_id":first["experiment"]["id"],"truth":None,"source":caller("no-signal")}
        waiting=api.call("quantifier-feedback",id=unanswered,feedback=q)
        assert waiting["survivor_count"]==6 and waiting["support"]["confirmed_worlds"]==0
        nxt=api.call("quantifier-next",id=unanswered)["selection"]
        assert nxt["experiment"]["id"]!=first["experiment"]["id"]
        api.call("quantifier-feedback",id=unanswered,feedback=q,expect_error=True)
        api.close();after_challenge=audit(b,db)
        assert delta(after_cold,after_challenge)=={"IdeaQuantifierProgramInquiry":2,"IdeaQuantifierProgramObservation":8,"IdeaQuantifierProgramPolicy":2}
        api=API(b,db,trace,"final-cold-replay")
        assert api.call("quantifier-status",id=ident)==corrected_status
        assert api.call("quantifier-apply",id=ident,world=w)==third
        assert api.call("quantifier-verify",id=ident,world=w,receipt=third)["verified"]
        assert api.call("quantifier-status",id=outside)==exhausted
        assert api.call("quantifier-status",id=unanswered)==waiting
        for key,value in [(unknown_key,None),(conflict_key,False)]:
            r=api.call("explain",key=key)
            assert r["record"]["value"]["truth"]==value
        api.close();final=audit(b,db);assert final==after_challenge
    finally:
        if api:api.abort()
        (a.out/"trace-private.json").write_text(json.dumps(trace,indent=2,sort_keys=True)+"\n")
    result={"status":"passed","authored_controlled_only":True,"new_independent_evaluation":False,
            "binary_sha256":binary_sha,"wall_seconds":round(time.monotonic()-started,3),
            "before":before,"after_acquisition":after_acquire,"after_read_only_cold_replay":after_cold,
            "after_challenge":after_challenge,"final_read_only_cold_replay":final,
            "learned_programs":acquired,"acquisition_measurements":n,
            "authored_larger_world_checks":24,"cold_replayed_larger_world_checks":24,
            "historical_measurements_preserved":True,"challenge_and_correction_versions":3,
            "unknown_conflict_incomplete_and_out_of_domain_abstentions_checked":True,
            "forged_stale_and_conflicting_activation_receipts_rejected":True,
            "human_semantics_acquired":False,"raw_english_mapping_acquired":False,"world_commitment":False}
    (a.out/"summary.json").write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print(json.dumps(result,indent=2,sort_keys=True))

if __name__=="__main__":main()
