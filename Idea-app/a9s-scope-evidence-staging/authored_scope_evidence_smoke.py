#!/usr/bin/env python3
"""Authored-only A9s actual CLI smoke, new empty A8 DB, one live child.
No external source, no heldout, no target semantic label, no retry.
Requires root resource clearance and exact final binary hash.
"""
from __future__ import annotations
import argparse, datetime, hashlib, json, os, pathlib, select, subprocess, time
P=pathlib.Path
PACKET="idea-a9s-scope-neutral-observation-packet-v1"
LEDGER="a9s-scope-authored-cli"
WORLD="authored-cli-world"
OBSERVER="authored-cli-observer"
TIME="authored-cli-time"
CTX=hashlib.sha256(b"authored-cli-context").hexdigest()
SOURCE_A="authored-cli-source-a"
SOURCE_B="authored-cli-source-b"

def need(x,msg):
    if not x: raise RuntimeError(msg)
def canon(x): return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(",",":"),allow_nan=False).encode()
def h(x): return hashlib.sha256(x.encode() if isinstance(x,str) else x).hexdigest()
def filehash(p): return h(p.read_bytes())
def strict_pairs(pairs):
    out={}
    for k,v in pairs:
        if k in out: raise ValueError("duplicate JSON field")
        out[k]=v
    return out
def strict_load(b): return json.loads(b,object_pairs_hook=strict_pairs,parse_constant=lambda _:(_ for _ in ()).throw(ValueError("nonfinite JSON")))
def save(p,obj):
    tmp=p.with_suffix(p.suffix+".tmp");tmp.write_bytes(canon(obj)+b"\n");os.replace(tmp,p)
class Session:
    def __init__(self,b,db,out,label,deadline,evidence):
        self.err_path=out/(label+"-stderr.log");self.err=self.err_path.open("wb")
        self.p=subprocess.Popen([str(b),str(db),"serve"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=self.err,bufsize=0)
        self.label=label;self.deadline=deadline;self.evidence=evidence;self.calls=0
        os.set_blocking(self.p.stdin.fileno(),False);os.set_blocking(self.p.stdout.fileno(),False)
    def call(self,op,expected_ok=True,**kw):
        start=time.monotonic();end=min(start+60,self.deadline)
        need(start<end,"administrative deadline before new RPC")
        self.calls+=1;req={"op":op,**kw};data=canon(req)+b"\n";need(len(data)<3*1024*1024,"RPC bound")
        fi=self.p.stdin.fileno();fo=self.p.stdout.fileno();offset=0
        while offset<len(data):
            delay=end-time.monotonic();need(delay>0,"request write deadline")
            _,ready,_=select.select([], [fi], [], delay);need(ready,"request write timeout")
            try:n=os.write(fi,data[offset:])
            except BlockingIOError:continue
            need(n>0,"short zero request write");offset+=n
        reply=bytearray()
        while b"\n" not in reply:
            delay=end-time.monotonic();need(delay>0,"response deadline")
            ready,_,_=select.select([fo],[],[],delay);need(ready,"response timeout")
            try:part=os.read(fo,65536)
            except BlockingIOError:continue
            need(part,"premature response EOF");reply.extend(part)
            need(len(reply)<=3*1024*1024,"RPC response bound")
            need(self.err_path.stat().st_size<=128*1024,"stderr bound")
        line,extra=reply.split(b"\n",1);need(not extra,"unexpected extra stdout")
        res=strict_load(line);need(type(res) is dict and type(res.get("ok")) is bool,"RPC envelope invalid")
        self.evidence.write(canon({"session":self.label,"call":self.calls,"request":req,"response":res,"seconds":time.monotonic()-start})+b"\n");self.evidence.flush();os.fsync(self.evidence.fileno())
        need(res["ok"] is expected_ok,"unexpected RPC terminal status: "+op)
        if expected_ok:need("result" in res and "error" not in res,"RPC success shape");return res["result"]
        need(isinstance(res.get("error"),str) and "result" not in res,"RPC refusal shape");return res["error"]
    def close(self):
        try:
            self.p.stdin.close()
            try:rc=self.p.wait(timeout=10)
            except subprocess.TimeoutExpired:
                self.p.kill();self.p.wait();raise RuntimeError("verified process close timeout")
            need(rc==0,"RPC nonzero close")
            extra=self.p.stdout.read();need(not extra,"unexpected trailing stdout")
        finally:
            self.p.stdout.close();self.err.close()
    def abort(self):
        if self.p.poll() is None:self.p.kill()
        self.p.wait();self.p.stdin.close();self.p.stdout.close();self.err.close()

def raw_layout(layout):
    if layout["kind"]=="nlvr_box_position":return layout["structured_rep"]
    if layout["kind"]=="clevr_flat_position":return layout["objects"]
    return {"object_ids":layout["object_ids"],"box_ids":layout["box_ids"]}
def request(scene,layout,shape="circle",color="Black"):
    return {"ledger":LEDGER,"world":WORLD,"scene_id":scene,"observer_id":OBSERVER,"time_id":TIME,
        "context_sha256":CTX,"raw_scene_sha256":h(canon(raw_layout(layout))),"literal":{"shape":shape,"color":color}}
def event(r):return {"world":r["world"],"predicate":"a9s-scope-neutral-scene-observation","agent":r["scene_id"],"theme":"context-"+r["context_sha256"],"time":r["time_id"],"recipient":r["observer_id"]}
def packet(r,layout,source,row):
    return {"schema":PACKET,**{k:r[k] for k in ("world","scene_id","observer_id","time_id","context_sha256","raw_scene_sha256")},
        "lineage":{"source_id":source,"source_kind":"authored_development_control","artifact_sha256":h("authored-cli-artifact"),"license_sha256":h("authored-cli-only"),"row_sha256":h(row),"group_sha256":h("authored-cli-scene-group"),"authority_receipt_sha256":h("authored-cli-conditional-authority")},
        "layout":layout,"inventory":None,"objects":[],"groups":[],"complete_box_catalog":None,"box_reference":None,"group_reference":None}
def object_claim(i,exists,visible,box=None):
    return {"object_id":i,"exists":exists,"shape":"circle","color":"Black","visible":visible,"box_assignment":None if box is None else {"kind":"box","id":box}}
def full_packet(r,layout,source,row):
    p=packet(r,layout,source,row)
    p.update(inventory={"complete":True,"present_ids":["a","b"]},objects=[object_claim("a",True,True,"left"),object_claim("b",True,False,"right"),object_claim("c",False,False)],
        groups=[{"group_id":"g","complete_member_ids":["b"],"memberships":[]}],complete_box_catalog=["left","right"],box_reference={"complete":True,"candidates":["left"]},group_reference={"complete":True,"candidates":["g"]})
    return p
def mutation(r,p,old=None):
    payload=canon(p).decode();digest=h(payload);observation={"source":p["lineage"]["source_id"],"artifact":PACKET,"artifact_digest":digest,"evidence_locator":"a9s-scope-row-"+p["lineage"]["row_sha256"],"event":event(r),"truth":"Positive","extent":"WitnessedOccurrence"}
    artifact={"payload":payload,"digest":digest}
    if old is None:return {"op":"observe","observation":observation,"artifact":artifact}
    return {"op":"correct","old":old,"replacement":observation,"artifact":artifact,"reason":"explicit authored CLI source correction"}
def observe(s,r,p,old=None):
    return s.call("evidence-apply",id=LEDGER,mutation=mutation(r,p,old))["revision"]-1
def project(s,r):return s.call("scope-neutral-scene-project",request=r)
def verify(s,r,out,expected_ok=True):
    v=s.call("scope-neutral-scene-verify",expected_ok=expected_ok,request=r,receipt=out)
    if expected_ok:
        need(v["status"]=="verified_exact_current_scope_neutral_evidence_receipt" and v["receipt_id"]==out["receipt_id"] and v["graph_written"] is False and v["human_semantics_acquired"] is False and v["source_authentication_independently_verified"] is False,"exact verify envelope")
    return v
def guard(out):
    need(out["source_authentication_independently_verified"] is False and out["source_completeness_independently_verified"] is False,"source claim promoted")
    need(out["semantic_scope_resolved"] is False and out["target_binding"] is None and out["answer"] is None and out["human_semantics_acquired"] is False and out["world_commitment"] is False and out["graph_written"] is False,"semantic/graph claim promoted")
def main():
    a=argparse.ArgumentParser();a.add_argument("--binary",required=True,type=P);a.add_argument("--binary-sha256",required=True);a.add_argument("--output",required=True,type=P);a.add_argument("--deadline-utc",required=True);a.add_argument("--root-authorized-authored-smoke",action="store_true");args=a.parse_args()
    need(args.root_authorized_authored_smoke,"separate root authorization required")
    b=args.binary.resolve();need(filehash(b)==args.binary_sha256,"wrong exact binary")
    d=datetime.datetime.fromisoformat(args.deadline_utc);need(d.tzinfo is not None,"deadline timezone required")
    deadline=min(time.monotonic()+d.timestamp()-time.time(),time.monotonic()+300);need(time.monotonic()<deadline,"deadline closed")
    out=args.output.resolve();out.mkdir(parents=True,exist_ok=False);(out/"db").mkdir();db=out/"db"/"idea.grafeo"
    save(out/"START.json",{"classification":"authored actual disposable source-neutral scope smoke; no independent corpus/source auth","binary_sha256":args.binary_sha256,"driver_sha256":filehash(P(__file__)),"deadline_utc":args.deadline_utc,"max_live_children":1})
    evidence=(out/"RPC-EVIDENCE.jsonl").open("xb");s=None;calls=0;started=time.monotonic()
    try:
        s=Session(b,db,out,"first",deadline,evidence)
        need(s.call("inspect")["records"]==0,"expected brand new graph")
        s.call("evidence-init",id=LEDGER)
        for src in (SOURCE_A,SOURCE_B):s.call("evidence-apply",id=LEDGER,mutation={"op":"source","source":{"id":src,"world":WORLD,"attestation":"explicit authored CLI fixture, not independently authenticated"}})
        layout={"kind":"explicit_identities","object_ids":["a","b","c"],"box_ids":["left","right"]}
        r=request("authored-cli-main-scene",layout)
        v=project(s,r);guard(v);need(v["status"]=="abstain_no_current_scope_observation","unknown packet status")
        i=observe(s,r,full_packet(r,layout,SOURCE_A,"authored-cli-row-a"))
        before=s.call("inspect");before_view=s.call("evidence-view",id=LEDGER)
        q=project(s,r);guard(q);p=q["projection"]
        need(q["status"]=="conditional_scope_neutral_literal_evidence_ready" and q["active_positive_observation_indices"]==[i],"ready exact witness")
        need(p["present_ids"]==["a","b"] and p["absent_ids"]==["c"] and p["literal_member_ids"]==["a","b"] and p["visible_present_ids"]==["a"] and p["hidden_present_ids"]==["b"],"existence/visibility literal split")
        need(p["groups"]["g"]["known_member_ids"]==["b"] and p["box_members"]["left"]==["a"] and all(p["conditional_candidate_evidence_ready"].values()),"group/box distinct")
        verify(s,r,q);need(s.call("inspect")==before and s.call("evidence-view",id=LEDGER)==before_view,"read-only graph/evidence")
        bad=json.loads(canon(q));bad["projection"]["literal_member_ids"]=["a","c"];verify(s,r,bad,False)
        badreq={**r,"scope":"whole_scene"};s.call("scope-neutral-scene-project",expected_ok=False,request=badreq)
        c=packet(r,layout,SOURCE_B,"authored-cli-conflict-row");c["objects"]=[object_claim("b",None,True)]
        j=observe(s,r,c);conflict=project(s,r);guard(conflict)
        need(conflict["status"]=="abstain_conflicting_scope_neutral_evidence" and not any(conflict["projection"]["conditional_candidate_evidence_ready"].values()),"current field contradiction not withheld")
        verify(s,r,q,False);c["objects"][0]["visible"]=False;s.call("evidence-apply",id=LEDGER,mutation=mutation(r,c,j))
        fixed=project(s,r);guard(fixed);verify(s,r,fixed);need(fixed["status"]=="conditional_scope_neutral_literal_evidence_ready" and j not in fixed["active_positive_observation_indices"],"correction replay")
        verify(s,r,conflict,False)
        u=request("authored-cli-partial-scene",layout);p=full_packet(u,layout,SOURCE_A,"authored-cli-partial-row");p["objects"][1]["visible"]=None
        p["groups"].append({"group_id":"h","complete_member_ids":["b"],"memberships":[]});p["group_reference"]={"complete":True,"candidates":["g","h"]}
        observe(s,u,p);partial=project(s,u);guard(partial);f=partial["projection"]["conditional_candidate_evidence_ready"]
        need(f["whole_existing"] and not f["whole_visible"] and not f["referenced_group_existing"] and partial["projection"]["group_reference"]["status"]=="ambiguous","missing visibility or group ambiguity not preserved");verify(s,u,partial)
        nlvr={"kind":"nlvr_box_position","structured_rep":[[{"type":"circle","color":"Black","size":10,"x_loc":0,"y_loc":0}],[{"type":"circle","color":"Black","size":10,"x_loc":0,"y_loc":0}],[]]}
        n=request("authored-cli-box-layout",nlvr);p=packet(n,nlvr,SOURCE_A,"authored-cli-box-row");p["inventory"]={"complete":True,"present_ids":["box-0-object-0","box-1-object-0"]};p["box_reference"]={"complete":True,"candidates":["box-0"]}
        observe(s,n,p);a9n=project(s,n);guard(a9n);need(a9n["projection"]["literal_member_ids"]==["box-0-object-0","box-1-object-0"] and a9n["projection"]["box_members"]["box-0"]==["box-0-object-0"] and a9n["projection"]["conditional_candidate_evidence_ready"]["referenced_box_existing"],"A9n exact raw IDs");verify(s,n,a9n)
        clevr={"kind":"clevr_flat_position","objects":[{"shape":"cube","color":"blue","size":"small","material":"rubber"}]}
        z=request("authored-cli-flat-layout",clevr,"cube","blue");p=packet(z,clevr,SOURCE_A,"authored-cli-flat-row");p["inventory"]={"complete":True,"present_ids":["object-00"]}
        observe(s,z,p);a9p=project(s,z);guard(a9p);need(a9p["projection"]["literal_member_ids"]==["object-00"] and a9p["projection"]["unknown_box_ids"]==["object-00"] and not a9p["projection"]["conditional_candidate_evidence_ready"]["referenced_box_existing"],"A9p flat source cannot imply box");verify(s,z,a9p)
        n=request("authored-cli-negative-occurrence",layout);payload="explicit authored refutation of observation occurrence";digest=h(payload)
        s.call("evidence-apply",id=LEDGER,mutation={"op":"observe","observation":{"source":SOURCE_A,"artifact":"authored-cli-negative","artifact_digest":digest,"evidence_locator":"authored-cli-negative","event":event(n),"truth":"Negative","extent":"FullNegativeCoverage"},"artifact":{"payload":payload,"digest":digest}})
        negative=project(s,n);guard(negative);need(negative["status"]=="abstain_scope_observation_refuted" and negative["projection"] is None,"negative occurrence not object false")
        # Re-read main fixed policy after ledger changed: new revision binds.
        last=project(s,r);guard(last);verify(s,r,last);verify(s,r,fixed,False)
        stable=s.call("inspect");stable_view=s.call("evidence-view",id=LEDGER)
        s.close();calls+=s.calls;s=None
        s=Session(b,db,out,"cold",deadline,evidence)
        need(project(s,r)==last,"cold exact scope receipt");verify(s,r,last)
        need(s.call("inspect")==stable and s.call("evidence-view",id=LEDGER)==stable_view,"cold graph unchanged")
        s.close();calls+=s.calls;s=None
        save(out/"SUMMARY.json",{"classification":"authored actual A8 CLI smoke, no human inference","status":"pass","calls":calls,"elapsed_seconds":time.monotonic()-started,"binary_sha256":args.binary_sha256,"max_live_children":1,"cold_receipt_exact":True,"graph_inspect_and_evidence_view_unchanged":True,"human_semantics_acquired":False,"source_authentication_independently_verified":False,"final_graph_records":stable["records"],"final_receipt_sha256":h(canon(last))})
        print((out/"SUMMARY.json").read_text(),flush=True)
    except BaseException as e:
        if s is not None:
            calls+=s.calls
            try:s.abort()
            except BaseException:pass
        save(out/"SUMMARY.json",{"status":"terminal_failure","error_type":type(e).__name__,"detail":str(e),"calls":calls,"no_retry":True});raise
    finally:evidence.close()
if __name__=="__main__":main()
