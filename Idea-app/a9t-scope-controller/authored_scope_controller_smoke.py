#!/usr/bin/env python3
"""Authored actual disposable Store RPC, no independent human/source claim."""
import pathlib, sys, json, argparse, datetime, time
sys.path.insert(0,str(pathlib.Path(__file__).resolve().parents[1]/"a9s-scope-evidence-staging"))
from authored_scope_evidence_smoke import Session,need,canon,h,save,filehash
TEACHER="a9t-scope-teacher-authored-rpc"
CONSTRUCTION="opaque-authored-control"
W="w"; T="t"; O="observer"
PACKET="idea-a9s-scope-neutral-observation-packet-v1"
LABEL="a9t-scope-teacher-observation-v1"
P=pathlib.Path

def source(s,ledger,identity):
    s.call("evidence-apply",id=ledger,mutation={"op":"source","source":{"id":identity,"world":W,"attestation":"authored development source only"}})
def observe(s,ledger,event,src,artifact,loc,payload,old=None):
    text=canon(payload).decode();digest=h(text.encode());obs={"source":src,"artifact":artifact,"artifact_digest":digest,"evidence_locator":loc,"event":event,"truth":"Positive","extent":"WitnessedOccurrence"}
    a={"payload":text,"digest":digest}
    m={"op":"observe","observation":obs,"artifact":a} if old is None else {"op":"correct","old":old,"replacement":obs,"artifact":a,"reason":"authored correction"}
    return s.call("evidence-apply",id=ledger,mutation=m)["revision"]-1

def add_scene(s,name,cells,group,amb=False):
    ledger="a9s-scope-"+name;s.call("evidence-init",id=ledger);source(s,ledger,"scene-source")
    items=["obj-"+str(i) for i in range(len(cells))]
    layout={"object_ids":items,"box_ids":["left","right"]}
    ctx=h("context");sh=h(canon(layout));g=h(group);row=h(name)
    req={"ledger":ledger,"world":W,"scene_id":name,"observer_id":O,"time_id":T,"context_sha256":ctx,"raw_scene_sha256":sh,"literal":{"shape":"circle","color":"Black"}}
    p={"schema":PACKET,**{k:req[k] for k in ("world","scene_id","observer_id","time_id","context_sha256","raw_scene_sha256")},
       "lineage":{"source_id":"scene-source","source_kind":"authored_development_control","artifact_sha256":h("scene-artifact"),"license_sha256":h("authored"),"row_sha256":row,"group_sha256":g,"authority_receipt_sha256":h("authored authority")},
       "layout":{"kind":"explicit_identities",**layout},"inventory":{"complete":True,"present_ids":items},
       "objects":[{"object_id":items[i],"exists":True,"shape":"circle","color":"Black","visible":v,"box_assignment":{"kind":"box","id":"left" if b else "right"}} for i,(b,_,v) in enumerate(cells)],
       "groups":[{"group_id":"g","complete_member_ids":[items[i] for i,(_,g,_) in enumerate(cells) if g],"memberships":[]}],"complete_box_catalog":["left","right"],
       "box_reference":{"complete":True,"candidates":["left","right"] if amb else ["left"]},
       "group_reference":{"complete":True,"candidates":["g"]}}
    event={"world":W,"predicate":"a9s-scope-neutral-scene-observation","agent":name,"theme":"context-"+ctx,"time":T,"recipient":O}
    observe(s,ledger,event,"scene-source",PACKET,"a9s-scope-row-"+row,p)
    return req

def teach(s,req,answer,row,old=None,mode="count"):
    scene=s.call("scope-neutral-scene-project",request=req)
    g=scene["source_groups"][0][1]; row=h(row)
    p={"schema":LABEL,"source_id":"teacher","source_kind":"authored_development_control","construction_id":CONSTRUCTION,"mode":mode,
       "scene_request_sha256":scene["request_sha256"],"scene_receipt_id":scene["receipt_id"],"answer":answer,
       "artifact_sha256":h("teacher-artifact"),"license_sha256":h("authored"),"row_sha256":row,"group_sha256":g,"authority_receipt_sha256":h("teacher authored")}
    event={"world":W,"predicate":"a9t-scope-teacher-response","agent":CONSTRUCTION,"theme":"scene-"+scene["request_sha256"],"time":T,"recipient":O}
    return observe(s,TEACHER,event,"teacher",LABEL,"a9t-teacher-row-"+row,p,old)
def request(training,pool,application=None):
    return {"construction_id":CONSTRUCTION,"mode":"count","teacher_ledger":TEACHER,"training":training,"pool":pool,"application":application}
def run(s,q):
    r=s.call("scope-controller-run",request=q)
    need(r["source_authentication_independently_verified"] is False and r["teacher_response_authenticity_authenticated"] is False and r["semantic_scope_resolved"] is False and r["human_semantics_acquired"] is False and r["graph_written"] is False,"claim boundary")
    return r
def main():
    a=argparse.ArgumentParser();a.add_argument("--binary",required=True,type=P);a.add_argument("--binary-sha256",required=True);a.add_argument("--output",required=True,type=P);a.add_argument("--deadline-utc",required=True);a.add_argument("--root-authorized-authored-smoke",action="store_true");args=a.parse_args()
    need(args.root_authorized_authored_smoke,"root authorization required")
    b=args.binary.resolve();need(filehash(b)==args.binary_sha256,"wrong exact binary")
    d=datetime.datetime.fromisoformat(args.deadline_utc);need(d.tzinfo is not None,"timezone required")
    deadline=min(time.monotonic()+d.timestamp()-time.time(),time.monotonic()+300);need(time.monotonic()<deadline,"deadline closed")
    out=args.output.resolve();out.mkdir(parents=True,exist_ok=False);(out/"db").mkdir();db=out/"db"/"idea.grafeo"
    save(out/"START.json",{"classification":"authored actual conditional finite scope development; no independent corpus or human semantics","binary_sha256":args.binary_sha256,"driver_sha256":filehash(P(__file__))})
    sessions=[];start=time.monotonic()
    with (out/"RPC-EVIDENCE.jsonl").open("wb") as ev:
        try:
            s=Session(b,db,out,"first",deadline,ev);sessions.append(s)
            s.call("evidence-init",id=TEACHER);source(s,TEACHER,"teacher")
            z=add_scene(s,"zero",[],"a")
            tw=add_scene(s,"two",[(True,False,False),(False,True,True)],"b")
            on=add_scene(s,"one",[(False,False,False)],"c")
            app=add_scene(s,"apply",[(True,True,True),(False,False,False),(False,False,True)],"d",True)
            dup=add_scene(s,"dup",[(False,True,True)],"c")
            s.call("scope-controller-run",expected_ok=False,request=request([], [on,dup]))
            s.call("scope-controller-run",expected_ok=False,request=request([], [app]))
            q=request([], [z,tw,on]);r=run(s,q);need(r["catalogue_program_count"]==6 and r["next"]["pool_index"]==1 and r["pool"][1]["scene"]["counts"]==[2,1,1,0,1,1] and r["pool"][1]["worst_case_elimination"]==2,"exact initial discrimination")
            teach(s,z,0,"zero");teach(s,tw,2,"two")
            r=run(s,request([z,tw],[on]));need(len(r["remaining_programs"])==1 and not r["policy_ready"] and r["next"]["pool_index"]==0 and r["pool"][0]["corroboration_priority"]==2,"exact corroboration")
            old=teach(s,on,1,"one")
            q=request([z,tw,on],[],app);before=s.call("evidence-view",id=TEACHER);r=run(s,q)
            need(r["policy_ready"] and r["remaining_programs"][0]["scope_candidate"]=="whole_existing" and r["application"]["conditional_answer"]==3,"unique finite conditional policy")
            need(s.call("evidence-view",id=TEACHER)==before,"read-only graph")
            s.call("scope-controller-verify",request=q,receipt=r)
            tampered=json.loads(json.dumps(r));tampered["application"]["conditional_answer"]=2
            s.call("scope-controller-verify",expected_ok=False,request=q,receipt=tampered)
            s.close()
            s=Session(b,db,out,"cold",deadline,ev);sessions.append(s)
            need(run(s,q)==r,"exact cold receipt")
            s.call("scope-controller-verify",request=q,receipt=r)
            teach(s,on,0,"one-correct",old)
            need(not run(s,q)["policy_ready"],"correction invalidates old policy")
            s.call("scope-controller-verify",expected_ok=False,request=q,receipt=r)
            teach(s,on,1,"one-conflict")
            need(run(s,q)["status"]=="abstain_unresolved_or_conflicting_teacher_response","contradiction refusal")
            s.close()
        finally:
            for x in sessions:
                if x.p.poll() is None:x.abort()
    save(out/"SUMMARY.json",{"status":"pass","classification":"authored actual disposable source/teacher packet replay only","calls":sum(s.calls for s in sessions),"seconds":time.monotonic()-start,"binary_sha256":args.binary_sha256,"cold_exact_receipt":True,"correction_conflict_group_ambiguity_refused":True,"human_semantics_acquired":False,"source_authentication_independently_verified":False})
if __name__=="__main__":main()
