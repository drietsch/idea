#!/usr/bin/env python3
"""Prospectively fixed G2 heldout verification on disposable copies only.
One resumable independent group per invocation. Clean stage remains exact.
Full 10,638 X, 17,730 Y, 4,284,720 Z authored signature regressions; separate
9/20/24 actual A8 heldout scenes and fresh dependency/refusal controls.
"""
import argparse,json,shutil,itertools as it
from pathlib import Path
import teacher as t,freeze as f
from driver import (Client,need,persist,read_native,inventory,point_ingest,x_pins,y_replay,
                    interval_recipe,z_ingest,ya,za)
GROUPS=tuple([f"x{i}"for i in range(3)]+[f"y{i}"for i in range(5)]+[f"z{i}"for i in range(6)]+["controls"])
def z_models(c,ops,tables):
    pin=c.call("a9z-source-pin",id=t.Y_ID);ys=c.call("a9y-status",id=t.Y_ID)
    pins=pin["source_pins"];need([p["id"]for p in pins]==list(t.X_IDS),"cold fresh point root census")
    for p,raw in zip(pins,t.BASE):need(p["raw"]==raw and ya.prior_pin_replay(p,ops,tables)["survivors"]==1,"cold fresh X policy proof")
    y_replay(ys,pins,ops,tables)
    need(ys["status"]=="active_conditional_behavior"and pin["alive"]==ys["learning"]["alive"]and pin["models"]==[x["model"]for x in pin["alive"]],"cold fresh Y pin")
    zs=c.call("a9z-status",id=t.Z_ID);need(zs["status"]=="active_conditional_interval_policy" or zs["status"]=="active_conditional_behavior","cold active Z policy")
    za.verify_state_hashes(zs)
    need(zs["source_pin"]==pin and zs["source_models"]==pin["models"]and zs["operators"]==ops,"cold fresh Z source/proof")
    return pins,ys,zs,pin["models"]

def x_group(c,i,freeze,ops,tables):
    root,raw=t.X_IDS[i],t.X_HOLD[i]
    c.switch("a9y-serve");pin=c.call("a9y-source-pin",id=root);ya.prior_pin_replay(pin,ops,tables)
    cand=[ya.candidate(x)for x in pin["alive"]];need(len(cand)==1,"X exact unique raw executable")
    c.switch("a9x-serve")
    batch=c.call("a9x-event-batch",id=root,worlds=t.TEST);rows=batch["results"]
    need(len(rows)==len(t.TEST),"X complete ordered denominator")
    correct=answered=0;truth_rows=[]
    for w,row in zip(t.TEST,rows):
        need(tuple(row["world"])==w,"X ordered world mismatch")
        y=t.point_label(raw,w);a=row["answer"];need(a is ya.predict(cand[0],w,tables),"X independent executable finite replay")
        correct+=a is y;answered+=a is not None;truth_rows.append((w,y,a))
    physical=[]
    for j in freeze["denominator"]["x_fixed_indices"]:
        w=t.TEST[j];ident=f"seed-g2-verify-x{i}-{j}";sc,s=point_ingest(c,w,ident,True)
        y=t.point_teacher(raw,sc["manifest"],sc["cells"]);r=c.call("a9x-event-apply",id=root,ledger=ident,world=ident,raw=raw)
        ya.check_receipt(r);ya.check_binding_inventory(r["binding_inventory"],raw,s)
        need(tuple(r["world_signature"])==w and r["answer"]is y,"X actual heldout scene")
        c.switch("a9x-serve");cold=c.call("a9x-event-apply",id=root,ledger=ident,world=ident,raw=raw)
        need(cold==r,"X actual cold receipt differs");c.call("a9x-event-verify",id=root,ledger=ident,world=ident,raw=raw,receipt=r)
        physical.append({"index":j,"receipt_sha256":r["receipt_sha256"],"label":y})
    need(correct==answered==len(t.TEST),"X full authored accuracy gate")
    return {"denominator":len(t.TEST),"correct":correct,"answered":answered,"actual_observed":physical,"results_sha256":t.sha(truth_rows)}

def y_group(c,i,freeze,ops,tables):
    raw=t.Y_HOLD[i];c.switch("a9y-serve");pins=x_pins(c,ops,tables);state=c.call("a9y-status",id=t.Y_ID)
    y_replay(state,pins,ops,tables)
    models=[ya.wire_model(x["model"])for x in state["learning"]["alive"]]
    physical=[];anchor=None
    for j in freeze["denominator"]["y_fixed_indices"][i]:
        w=t.TEST[j];ident=f"seed-g2-verify-y{i}-{j}";sc,s=point_ingest(c,w,ident,True)
        residual=ya.raw_residual(raw,sc["manifest"]["aliases"]);need(residual is not None,"Y independent alias residual")
        expected=ya.consensus(models,residual[0],w,tables);y=t.point_teacher(raw,sc["manifest"],sc["cells"])
        r=c.call("a9y-apply",id=t.Y_ID,ledger=ident,world=ident,raw=raw);ya.check_receipt(r);ya.check_binding_inventory(r["binding_inventory"],raw,s)
        need(r["model_inventory"]==[x["model"]for x in state["learning"]["alive"]]and r["answer"]is expected is y,"Y full raw model/teacher actual scene")
        need([ya.candidate(x)for x in r["candidate_inventory"]]==[ya.decode_model(m,residual[0])for m in models],"Y current raw interpretation inventory")
        c.switch("a9y-serve");cold=c.call("a9y-apply",id=t.Y_ID,ledger=ident,world=ident,raw=raw)
        need(cold==r,"Y actual cold receipt differs");c.call("a9y-verify",id=t.Y_ID,ledger=ident,world=ident,raw=raw,receipt=r)
        physical.append({"index":j,"label":y,"receipt_sha256":r["receipt_sha256"]})
        if anchor is None:anchor=(ident,residual[0])
    need(len(physical)==4 and sum(x["label"]for x in physical)==2,"Y actual fixed polarity denominator")
    batch=c.call("a9y-batch",id=t.Y_ID,ledger=anchor[0],world=anchor[0],raw=raw,worlds=t.TEST)
    rows=batch["results"];need(len(rows)==len(t.TEST),"Y complete finite denominator")
    correct=answered=0;truth_rows=[]
    for w,row in zip(t.TEST,rows):
        need(tuple(row["world"])==w,"Y ordered world")
        y=t.point_label(raw,w);a=row["answer"];need(a is ya.consensus(models,anchor[1],w,tables),"Y independent finite raw model prediction")
        correct+=a is y;answered+=a is not None;truth_rows.append((w,y,a))
    need(correct==answered==len(t.TEST),"Y full authored accuracy gate")
    return {"denominator":len(t.TEST),"correct":correct,"answered":answered,"actual_observed":physical,"results_sha256":t.sha(truth_rows)}

def z_group(c,i,freeze,ops,tables):
    d=freeze["denominator"];g=d["interval_hold_groups"][i];raw=g["raw"];window=tuple(g["interval"])
    c.switch("a9z-serve");_,_,state,models=z_models(c,ops,tables);alive=state["learning"]["alive"]
    physical=[];anchor=None;byidx={}
    for sample in g["samples"]:
        j=sample["index"];w=tuple(sample["world"]);ident=f"seed-g2-verify-z{i}-{j}"
        r=interval_recipe(w,5,ident,window,True);s=z_ingest(c,r);y=t.interval_teacher(raw,t.trajectories(w,5),*window)
        need(y is sample["label"],"Z fixed independent sample label")
        receipt=c.call("a9z-apply",id=t.Z_ID,ledger=ident,world=ident,raw=raw)
        need(za.audit_physical(receipt,raw,s,models,alive,ops)is y,"Z actual independent physical/model receipt")
        c.switch("a9z-serve");cold=c.call("a9z-apply",id=t.Z_ID,ledger=ident,world=ident,raw=raw)
        need(cold==receipt,"Z exact cold actual physical receipt");c.call("a9z-verify",id=t.Z_ID,ledger=ident,world=ident,raw=raw,receipt=receipt)
        physical.append({"index":j,"label":y,"receipt_sha256":receipt["receipt_sha256"]});byidx[j]=y
        if anchor is None:anchor=(ident,s)
    need(len(physical)==4 and sum(x["label"]for x in physical)==2,"Z fixed actual polarity denominator")
    manifest=c.call("a9z-stream-open",id=t.Z_ID,ledger=anchor[0],world=anchor[0],raw=raw)
    audit=za.StreamAudit(manifest,raw,anchor[1],models,alive,ops,d)
    pool=iter(t.worlds(5,(4,)))
    while block:=list(it.islice(pool,4096)):
        offset=audit.offset;result=c.call("a9z-stream-batch",stream_id=manifest["stream_id"],offset=offset,worlds=block)
        audit.check_chunk(block,result)
        for j,y in byidx.items():
            if offset<=j<audit.offset:need(result["answers"][j-offset]is y,"Z typed/physical same signature")
    close=c.call("a9z-stream-close",stream_id=manifest["stream_id"]);r=audit.finish(close)
    need(r["denominator"]==r["answered"]==r["correct"]==g["denominator"]and r["wrong_answered"]==0 and
         r["teacher_expected_digest"]==g["teacher_expected_digest"]and r["teacher_positive"]==g["expected_positive"],"Z full fixed typed group gate")
    r["actual_observed"]=physical;return r

def controls(c,freeze,ops,tables):
    # Fresh fixture-only operational refusal checks, never mutate clean seed.
    names=[]
    def mark(n):names.append(n)
    c.switch("a9z-serve");_,_,state,models=z_models(c,ops,tables);alive=state["learning"]["alive"]
    for raw,root,world,op in [(t.BASE[0].replace("return","reappear"),t.X_IDS[0],t.X_IDS[0]+"-init","a9x-event-apply"),
      (t.EXT.replace("no","most"),t.Y_ID,t.Y_ID+"-init","a9y-apply"),
      (t.NEW.replace("window","unknown span"),t.Z_ID,t.Z_ID+"-init","a9z-apply")]:
        c.call(op,expect="reject",id=root,ledger=world,world=world,raw=raw);mark(op+"-unknown")
    for w,complete,expected,name in [((21,),False,None,"point_samples_not_interval"),((21,),True,True,"complete_positive"),((31,),True,False,"complete_empty_negative")]:
        ident="seed-g2-control-"+name;r=interval_recipe(w,4,ident,t.TRAIN_WINDOW,complete=complete);s=z_ingest(c,r)
        receipt=c.call("a9z-apply",id=t.Z_ID,ledger=ident,world=ident,raw=t.NEW)
        need(za.audit_physical(receipt,t.NEW,s,models,alive,ops)is expected,"Z typed evidence control "+name);mark(name)
    # Exact same-label dependency challenge on independent clone; all learned
    # policies bind complete program generation, not selected leaf only.
    c.switch("serve")
    q={"world":{"universe":["k0"],"restrictor":["k0"],"scope":[],"complete_membership":True},"truth":False,
       "source":{"kind":"caller_attested","measurement_id":"seed-g2-control-procedure-challenge","complete_world_attested":True},"supersedes":None}
    changed=c.call("procedural-challenge",id="seed-sim-03",feedback=q)
    need(changed["status"]!="active","fresh procedure challenge must stale proof")
    for root,raw,op in [(t.X_IDS[0],t.BASE[0],"a9x-event-apply"),(t.Y_ID,t.EXT,"a9y-apply"),(t.Z_ID,t.NEW,"a9z-apply")]:
        c.call(op,expect="reject",id=root,ledger=root+"-init",world=root+"-init",raw=raw);mark(op+"-stale-complete-generation")
    return {"controls":names,"count":len(names),"whole_clone_only":True}

def main():
    a=argparse.ArgumentParser()
    for x in ("binary","freeze","clean_stage","out"):a.add_argument(x,type=Path)
    a.add_argument("--group",choices=GROUPS,required=True);a.add_argument("--execute-frozen",action="store_true");p=a.parse_args()
    need(p.execute_frozen,"no actual output before freeze")
    binary,clean,out=p.binary.resolve(),p.clean_stage.resolve(),p.out.resolve();need(not out.exists()and clean not in out.parents,"independent group path")
    freeze=json.loads(p.freeze.read_text());seal=json.loads((clean/"STAGE-SEALED.json").read_text())
    need(freeze["binary_sha256"]==f.file_sha(binary)and freeze["sources"]==f.source_files()and seal["phase"]=="z"and seal["freeze_sha256"]==f.file_sha(p.freeze),"exact frozen final clean G2 stage")
    need(seal["status_sha256"]==f.file_sha(clean/"STATUS.json")and seal["book_export_sha256"]==f.file_sha(clean/"BOOK.json")and seal["rpc_log_sha256"]==f.file_sha(clean/"RPC-RECORDS.jsonl"),"sealed clean evidence differs")
    base=clean/"graph";before=f.graph_files(base);need(before==seal["physical"],"sealed clean physical graph")
    out.mkdir(parents=True);graph=out/"graph";shutil.copytree(base,graph,ignore=shutil.ignore_patterns("*.idea.lock"))
    need(f.graph_files(graph)==before,"verification disposable clone exact")
    c=Client(binary,graph/"idea.grafeo",out,"a9z-serve")
    try:
        inv,tables=inventory(c,freeze);ops=inv["operators"]
        if p.group=="controls":result=controls(c,freeze,ops,tables)
        elif p.group[0]=="x":result=x_group(c,int(p.group[1:]),freeze,ops,tables)
        elif p.group[0]=="y":result=y_group(c,int(p.group[1:]),freeze,ops,tables)
        else:result=z_group(c,int(p.group[1:]),freeze,ops,tables)
    finally:c.close()
    need(f.graph_files(base)==before,"clean candidate mutated by regression")
    persist(out/"SUMMARY.json",{"schema":"seed-g2-fresh-regression-group-v1","group":p.group,"freeze_sha256":f.file_sha(p.freeze),
       "clean_stage_seal_sha256":f.file_sha(clean/"STAGE-SEALED.json"),"clean_graph_unchanged":True,"rpc_count":c.count,
       "rpc_log_sha256":f.file_sha(out/"RPC-RECORDS.jsonl"),"result":result,"synthetic_only":True,"human_semantics_acquired":False})
    print(json.dumps(result,sort_keys=True),flush=True)
if __name__=="__main__":main()
