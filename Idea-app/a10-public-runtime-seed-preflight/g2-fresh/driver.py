#!/usr/bin/env python3
"""Prospectively frozen fresh synthetic G2 acquisition, one resumable stage.
No old graph/records; no heldout or adversarial mutation in clean stage copies.
Actual CLI is only invoked with --execute-frozen and exact G1/source binding.
"""
import argparse,copy,hashlib,importlib.util,itertools as it,json,shutil,subprocess,sys,time
from pathlib import Path
import teacher as t
import freeze as f
ROOT=f.ROOT
def need(v,m):
    if not v:raise AssertionError(m)
def persist(p,v):
    with Path(p).open("xb")as o:o.write(t.canonical(v))
def load_module(name,rel):
    spec=importlib.util.spec_from_file_location(name,ROOT/rel)
    m=importlib.util.module_from_spec(spec);sys.modules[name]=m;spec.loader.exec_module(m);return m
# Borrow explicitly frozen authored independent auditors (NOT learner).
# Only replace teacher function in private module instance to evaluate new
# raw synthetic aliases; generic candidate/ledger/proof checks unchanged.
ya=load_module("seed_g2_point_audit",f.BORROWED[0]);ya.teacher=t.point_label
ins=load_module("instrument",f.BORROWED[1])
za=load_module("seed_g2_interval_audit",f.BORROWED[2])

class Client:
    def __init__(self,binary,db,out,command):
        self.binary,self.db,self.out,self.command=binary,db,out,command;self.count=0;self.p=None;self.open()
    def open(self):
        self.err=(self.out/"SERVICE.stderr").open("a")
        self.p=subprocess.Popen([str(self.binary),str(self.db),self.command],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,bufsize=1,stderr=self.err)
    def close(self):
        if self.p is not None:
            self.p.stdin.close();code=self.p.wait(timeout=300);self.err.close();self.p=None;need(code==0,"actual service failed")
    def switch(self,command):
        self.close();self.command=command;self.open()
    def call(self,op,expect="ok",**args):
        q={"op":op,**args};b=t.canonical(q);need(len(b)<=4*1024*1024,"frozen request bound")
        start=time.monotonic();self.p.stdin.write(b.decode()+"\n");self.p.stdin.flush();line=self.p.stdout.readline();need(line,"actual Store no response")
        r=json.loads(line);v=r.get("result")if r.get("ok")else r
        row={"sequence":self.count,"elapsed_seconds":time.monotonic()-start,"service":self.command,"request":q,"response":r}
        with(self.out/"RPC-RECORDS.jsonl").open("ab")as o:o.write(t.canonical(row)+b"\n")
        self.count+=1
        if expect=="ok":need(r.get("ok")is True,f"{op}: {r.get('error')}")
        else:need(r.get("ok")is False or isinstance(v,dict)and("answer"in v and v["answer"]is None or str(v.get("status","")).startswith(("abstain","refus","unresolv","stale","contradict"))),f"{op} did not refuse")
        return v

def read_native(binary,db,command):
    r=subprocess.run([str(binary),str(db),command],capture_output=True,check=True,timeout=300)
    return json.loads(r.stdout)
def inventory(c,freeze):
    inv=c.call("a9x-procedure-inventory")
    tables,ex=ya.check_inventory(inv)
    need(len(inv["full_inventory"])==9 and len(inv["operators"])==7,"fresh exact 7/9 raw operator inventory")
    need({x["id"]:x["table"]for x in inv["operators"]}==freeze["expected_applicable_tables"],"fresh proof-linked table identity/semantics differ from frozen G1 teacher")
    need({x["id"]:x["reason"]for x in inv["full_inventory"]if not x["applicable"]}==freeze["expected_exclusions"],"fresh nonboolean/noninvariant exclusion inventory differs")
    need(inv["complete_inventory_replayed"]is True,"incomplete proof replay")
    return inv,tables

def point_ingest(c,w,identity,unseen=False):
    sc=t.point_scene(w,identity,unseen)
    s=c.call("a9x-scene-ingest",ledger=identity,request=sc);ya.check_scene_commit(s,sc)
    return sc,s

def measurement(raw,s,label,schema,identity):
    m={"schema":schema,"ledger":identity,"world":identity,"raw":raw,"label":label,"scene_artifact_sha256":s["scene_digest"]}
    p=t.canonical(m);return {"ledger":identity,"world":identity,"raw":raw,"label":label,"teacher":{"id":identity+"-teacher","payload":p.decode(),"sha256":hashlib.sha256(p).hexdigest()}}

class XAttention:
    def __init__(self,tables):
        self.all=[(oid,mask)for mask in it.product((-1,0,1),repeat=3)for oid in sorted(tables)]
        self.vec={x:tuple(ya.predict(x,w,tables)for w in t.TRAIN)for x in self.all};self.alive=list(self.all);self.seen=set();self.rows=[]
    def next(self):
        groups={self.vec[x]for x in self.alive};best=(0,None)
        for i in range(len(t.TRAIN)):
            if i in self.seen:continue
            yes=sum(v[i]for v in groups);score=min(yes,len(groups)-yes)
            if score>best[0]:best=(score,i)
        return best[1]
    def verify(self,s):
        l=s["learning"];need([ya.candidate(x)for x in l["alive"]]==self.alive,"X raw program survivor order")
        need(l["raw_candidates"]==len(self.all)and l["measured"]==len(self.rows)and l["behavior_classes"]==len({self.vec[x]for x in self.alive})and l["next"]==self.next(),"X independent complete attention")
        if self.next()is not None:need(tuple(s["next_world"])==t.TRAIN[self.next()],"X selected world")
    def add(self,i,y):
        need(i==self.next()and type(y)is bool,"X teacher selection mismatch")
        self.seen.add(i);self.alive=[x for x in self.alive if self.vec[x][i]==y];need(bool(self.alive),"X all programs contradicted")
        self.rows.append({"index":i,"label":y,"remaining":len(self.alive)})
def acquire_x(c,phase,freeze):
    fidx=int(phase[-1]);root=t.X_IDS[fidx];raw=t.BASE[fidx]
    inv,tables=inventory(c,freeze);a=XAttention(tables)
    ident=root+"-init";sc,s=point_ingest(c,t.TRAIN[0],ident)
    state=c.call("a9x-event-start",id=root,raw=raw,ledger=ident,world=ident);a.verify(state)
    need(state["operators"]==inv["operators"],"X source inventory differs")
    while (idx:=a.next())is not None:
        need(len(a.rows)<64,"X active cap");ident=f"{root}-teach-{idx}";sc,s=point_ingest(c,t.TRAIN[idx],ident)
        y=t.point_teacher(raw,sc["manifest"],sc["cells"]);need(y is t.point_label(raw,t.TRAIN[idx]),"X independent observed teacher")
        req=measurement(raw,s,y,"a9x-simulator-label-v1",ident)
        state=c.call("a9x-event-observe",id=root,request=req);a.add(idx,y);a.verify(state)
    state=c.call("a9x-event-activate",id=root);a.verify(state);need(state["status"]=="active_conditional_behavior"and len(a.alive)==1,"X exact active raw program required")
    c.switch("a9y-serve");pin=c.call("a9y-source-pin",id=root)
    audit=ya.prior_pin_replay(pin,inv["operators"],tables);need(pin["raw"]==raw and audit["survivors"]==1,"X cold source replay")
    return {"phase":phase,"id":root,"operators":inv["operators"],"operator_inventory_sha256":inv["inventory_sha256"],"status":state,"pin":pin,"history":a.rows,"independent_pin_audit":audit}

def x_pins(c,ops,tables):
    out=[]
    for root,raw in zip(t.X_IDS,t.BASE):
        p=c.call("a9y-source-pin",id=root);r=ya.prior_pin_replay(p,ops,tables)
        need(p["id"]==root and p["raw"]==raw and r["survivors"]==1,"fresh prior raw X source not unique/replayed")
        out.append(p)
    return out

def y_replay(status,pins,ops,tables):
    structures,models=ya.structural(pins,tables);regions=ya.split_frame(status["frame"]);ex=ya.extension(models,regions,tables)
    need(ex is not None,"Y no complete extension inventory")
    need([ya.wire_alt(x)for x in status["structural"]["alternatives"]]==structures and
         [ya.wire_model(x)for x in status["structural"]["models"]]==models and
         [ya.wire_extension(x)for x in status["extension"]]==ex,"Y raw structural/role/extension inventory differs")
    need(status["source_pins"]==pins and status["operators"]==ops,"Y current source/ops differ")
    vs=ya.VersionSpace(ex,regions,tables)
    for e in status["events"]:
        q=e["request"];i=e["index"];y=q["label"];need(not e["challenge"] and q["raw"]==t.EXT and tuple(e["world_signature"])==t.TRAIN[i] and y is t.point_label(t.EXT,t.TRAIN[i]),"Y fresh active history/teacher")
        vs.add(i,y,q["teacher"]["id"])
    ya.check_serialized_models(status["learning"],vs)
    need(ya.typed_digest(ya.typed_root(status,list(t.X_IDS)))==status["root_sha256"],"Y exact root digest")
    need(ya.typed_digest([ya.typed_entry(e)for e in status["events"]])==status["history_sha256"],"Y exact history digest")
    return vs

def acquire_y(c,freeze):
    inv,tables=inventory(c,freeze);ops=inv["operators"];pins=x_pins(c,ops,tables)
    ident=t.Y_ID+"-init";sc,s=point_ingest(c,t.TRAIN[0],ident)
    state=c.call("a9y-start",id=t.Y_ID,source_ids=list(t.X_IDS),raw=t.EXT,ledger=ident,world=ident)
    ya.check_binding_inventory(state["root_binding_inventory"],t.EXT,s)
    vs=y_replay(state,pins,ops,tables)
    while (idx:=vs.reconstruct()[1])is not None:
        need(len(vs.events)<64 and tuple(state["next_world"])==t.TRAIN[idx],"Y active bound/selection")
        ident=f"{t.Y_ID}-teach-{idx}";sc,s=point_ingest(c,t.TRAIN[idx],ident)
        y=t.point_teacher(t.EXT,sc["manifest"],sc["cells"]);need(type(y)is bool and y is t.point_label(t.EXT,t.TRAIN[idx]),"Y observed teacher")
        q=measurement(t.EXT,s,y,"a9y-simulator-label-v1",ident);state=c.call("a9y-observe",id=t.Y_ID,request=q)
        vs.add(idx,y,q["teacher"]["id"]);ya.check_serialized_models(state["learning"],vs)
        e=state["events"][-1];need(e["request"]["teacher"]==q["teacher"]and e["scene"]==s,"Y actual teaching receipt")
    state=c.call("a9y-activate",id=t.Y_ID);vs=y_replay(state,pins,ops,tables)
    need(state["status"]=="active_conditional_behavior"and len(state["learning"]["alive"])==4,"Y expected four structural raw models")
    c.switch("a9z-serve");pin=c.call("a9z-source-pin",id=t.Y_ID)
    need(pin["alive"]==state["learning"]["alive"]and pin["operators"]==ops and pin["source_pins"]==pins,"Y cold exact active source pin")
    return {"phase":"y","id":t.Y_ID,"status":state,"pin":pin,"history":vs.events,"operator_inventory_sha256":inv["inventory_sha256"]}

def interval_recipe(w,length,identity,window,unseen=False,complete=True):
    # Freshly instantiate every immutable artifact via prior independently
    # authored LedgerRecipe protocol. Do not copy any old record or fixture.
    people=t.trajectories(w,length);a,b=window;r=ins.LedgerRecipe(identity)
    klass="seed-ivory-class"if unseen else "seed-amber-class"
    inside="seed-east-site"if unseen else "seed-garden-site";outside="seed-other-site"
    scope_id="seed-watch-scope"if unseen else "seed-window-scope"
    objects=[f"{identity}-o{i}"for i in range(len(w))]
    r.manifest={"ledger":identity,"world":identity,"objects":objects,"classes":[klass],"places":[outside,inside],"clock":[0,length-1],
     "intervals":[{"id":scope_id,"start":a,"end":b}],"aliases":[{"kind":"class","id":klass,"text":"ivory tile"if unseen else "amber disk"},
     {"kind":"place","id":inside,"text":"east hall"if unseen else "garden court"},{"kind":"place","id":outside,"text":"west hall"if unseen else "stone yard"},
     {"kind":"interval","id":scope_id,"text":"watch"if unseen else "window"}]}
    r.scope=scope_id;r.inside,r.outside=inside,outside;r.members={};r.samples={};r.transitions={};r.coverage={}
    r.append({"schema":ins.MANIFEST,"manifest":r.manifest})
    for obj,person in zip(objects,people):
        states=person["states"];r.members[obj]=r.append({"schema":ins.MEMBER,"world":identity,"object":obj,"class":klass,"member":person["member"]})
        for i,v in enumerate(states):
            if not complete and i not in (0,a,b):continue
            for site,at in ((outside,False),(inside,True)):
                r.samples[obj,i,site]=r.append({"schema":ins.SAMPLE,"world":identity,"object":obj,"site":site,"time":i,"present":v is at})
        if complete:
            for i in range(1,length):
                if states[i-1]!=states[i]:r.transitions[obj,i]=r.append({"schema":ins.TRANSITION,"world":identity,"object":obj,"from":inside if states[i-1]else outside,"to":inside if states[i]else outside,"time":i})
            sa,sb=(inside if states[i]else outside for i in (a,b))
            r.coverage[obj]=r.append({"schema":ins.COVERAGE,"world":identity,"object":obj,"places":[outside,inside],"interval":scope_id,
                "start":a,"end":b,"start_site":sa,"end_site":sb,"start_sample_record":r.samples[obj,a,sa],"end_sample_record":r.samples[obj,b,sb],
                "transition_records":[r.transitions[obj,i]for i in range(a+1,b+1)if (obj,i)in r.transitions]})
    return r
def z_ingest(c,r):
    need(0<len(r.mutations)<=128,"Z frozen instrument mutation bound")
    v=c.call("a9z-evidence-ingest",ledger=r.identity,mutations=r.mutations);r.compare_actual_view(v)
    s=c.call("a9z-scene",ledger=r.identity,world=r.identity);return ins.compare_actual_scene(r,s)
def acquire_z(c,freeze):
    inv,tables=inventory(c,freeze);ops=inv["operators"]
    pin=c.call("a9z-source-pin",id=t.Y_ID);ys=c.call("a9y-status",id=t.Y_ID)
    pins=pin["source_pins"];need([p["id"]for p in pins]==list(t.X_IDS),"Z source exact fresh X roots")
    for p,raw in zip(pins,t.BASE):need(p["raw"]==raw and ya.prior_pin_replay(p,ops,tables)["survivors"]==1,"Z prior X cold replay")
    vs=y_replay(ys,pins,ops,tables)
    need(ys["status"]=="active_conditional_behavior"and pin["alive"]==ys["learning"]["alive"]and pin["operators"]==ops,"Z exact Y source pin")
    models=pin["models"];need(models==[h["model"]for h in pin["alive"]]and len(models)==4,"Z complete actual source model identities")
    w=(21,);r=interval_recipe(w,4,t.Z_ID+"-init",t.TRAIN_WINDOW);s=z_ingest(c,r)
    state=c.call("a9z-start",id=t.Z_ID,source_id=t.Y_ID,raw=t.NEW,ledger=r.identity,world=r.identity)
    invb=za.binding_inventory(t.NEW,s);need(invb==state["root_binding_inventory"]and invb["bindings"][0]==state["binding"],"Z independent complete binding")
    need(za.scope_objects(s,state["binding"])==state["root_scope"]and state["root_scene"]["projected"]==s,"Z initial physical scope")
    hs=za.hypotheses(models,state["binding"],ops);need(hs==state["hypotheses"]and state["source_pin"]==pin,"Z complete raw hypothesis product")
    attention=za.Attention(models,ops,hs);attention.verify(state)
    pool=tuple(t.worlds(4,(1,2,3)))
    while (idx:=attention.next())is not None:
        need(len(attention.rows)<64 and state["learning"]["next"]==idx,"Z exact attention bound")
        w=pool[idx];r=interval_recipe(w,4,f"{t.Z_ID}-teach-{idx}",t.TRAIN_WINDOW);s=z_ingest(c,r)
        y=t.interval_teacher(t.NEW,t.trajectories(w,4),*t.TRAIN_WINDOW)
        need(type(y)is bool and y is t.signature_label(t.NEW,w,4,*t.TRAIN_WINDOW),"Z independent complete trajectory label")
        q=measurement(t.NEW,s,y,"a9z-simulator-label-v1",r.identity)
        state=c.call("a9z-observe",id=t.Z_ID,request=q);attention.observe(idx,y);attention.verify(state)
        e=state["events"][-1];need(e["request"]["teacher"]==q["teacher"]and e["scene"]["projected"]==s,"Z exact current observation/teacher receipt")
    state=c.call("a9z-activate",id=t.Z_ID);attention.verify(state)
    need(state["status"]=="active_conditional_behavior"and len(state["learning"]["alive"])==4,"Z exact current four raw interval model identities")
    c.switch("a9z-serve");cold=c.call("a9z-status",id=t.Z_ID);need(cold==state,"Z exact cold status")
    return {"phase":"z","id":t.Z_ID,"status":state,"history":attention.rows,"operator_inventory_sha256":inv["inventory_sha256"]}

def verify_freeze(req,binary,g1,programs):
    ids,tables=f.g1check(g1,programs)
    need(req["schema"]=="seed-g2-fresh-actual-freeze-v1"and req["binary_sha256"]==f.file_sha(binary)and req["sources"]==f.source_files()and req["source_tree_sha256"]==t.sha(req["sources"]),"G2 frozen source/binary changed")
    need(req["current_raw_ids"]==ids and req["expected_applicable_tables"]==tables and req["phase_order"]==list(f.PHASES),"G2 frozen proof/phase inventory differs")
    # Frozen denominator is generated before actual outputs. Source hash pins
    # exact teacher; independently verify shape and fixed pool commitments here.
    d=req["denominator"];need(d["point_train_sha256"]==t.sha(t.TRAIN)and d["point_hold_sha256"]==t.sha(t.TEST)and d["interval_total"]==4284720,"G2 denominator drift")
    need(req["g1_passed_sha256"]==f.G1_SHA and req["g0_logical_sha256"]==f.G0_LOGICAL and req["programs_sha256"]==f.PROGRAMS_SHA,"G2 input freeze changed")
def main():
    a=argparse.ArgumentParser()
    for x in ("binary","freeze","g1","programs","prior","out"):a.add_argument(x,type=Path)
    a.add_argument("--phase",required=True,choices=f.PHASES);a.add_argument("--execute-frozen",action="store_true");p=a.parse_args()
    need(p.execute_frozen,"no actual execution without explicit frozen gate")
    binary,prior,out=p.binary.resolve(),p.prior.resolve(),p.out.resolve();need(not out.exists()and out!=prior and prior not in out.parents,"new independent output required")
    frozen=json.loads(p.freeze.read_text());verify_freeze(frozen,binary,p.g1,p.programs)
    freeze_sha=f.file_sha(p.freeze);idx=f.PHASES.index(p.phase)
    if idx==0:
        base=prior;need(f.graph_files(base)==frozen["g0_physical"],"clean exact G0 physical graph")
        expected_logical=f.G0_LOGICAL;expected_count=119;prev=None
    else:
        seal_path=prior/"STAGE-SEALED.json";seal=json.loads(seal_path.read_text())
        need(seal["phase"]==f.PHASES[idx-1]and seal["freeze_sha256"]==freeze_sha,"prior sealed G2 phase mismatch")
        need(seal["rpc_log_sha256"]==f.file_sha(prior/"RPC-RECORDS.jsonl")and seal["book_export_sha256"]==f.file_sha(prior/"BOOK.json")and seal["status_sha256"]==f.file_sha(prior/"STATUS.json"),"prior sealed evidence differs")
        base=prior/"graph";need(f.graph_files(base)==seal["physical"],"prior sealed clean graph differs")
        expected_logical=seal["logical_sha256"];expected_count=seal["records"];prev=f.file_sha(seal_path)
    audit=read_native(binary,base/"idea.grafeo","snapshot-audit")
    need(audit["logical_sha256"]==expected_logical and audit["records"]==expected_count,"actual exact prior clean synthetic snapshot")
    old=f.graph_files(base);out.mkdir(parents=True)
    graph=out/"graph";shutil.copytree(base,graph,ignore=shutil.ignore_patterns("*.idea.lock"))
    need(f.graph_files(graph)==old,"exact clean stage copy")
    persist(out/"INPUT-COMMIT.json",{"phase":p.phase,"freeze_sha256":freeze_sha,"previous_stage_seal_sha256":prev,"logical_sha256":expected_logical,"records":expected_count,"physical":old})
    cmd="a9x-serve"if idx<3 else("a9y-serve"if idx==3 else"a9z-serve");c=Client(binary,graph/"idea.grafeo",out,cmd)
    try:status=acquire_x(c,p.phase,frozen)if idx<3 else(acquire_y(c,frozen)if idx==3 else acquire_z(c,frozen))
    finally:c.close()
    need(f.graph_files(base)==old,"prior clean synthetic graph was mutated")
    persist(out/"STATUS.json",status);db=graph/"idea.grafeo";logical=read_native(binary,db,"snapshot-audit")
    # Actual private read-only audit export; only authored graph ever read.
    before=f.graph_files(graph);book=read_native(binary,db,"question-book")
    need(book["logical_sha256"]==logical["logical_sha256"]and book["record_count"]==logical["records"]and f.graph_files(graph)==before,"exact cold Book provenance export")
    persist(out/"BOOK.json",book)
    seal={"schema":"seed-g2-fresh-clean-stage-seal-v1","phase":p.phase,"freeze_sha256":freeze_sha,"previous_stage_seal_sha256":prev,
          "logical_sha256":logical["logical_sha256"],"records":logical["records"],"physical":before,
          "rpc_log_sha256":f.file_sha(out/"RPC-RECORDS.jsonl"),"book_export_sha256":f.file_sha(out/"BOOK.json"),
          "status_sha256":f.file_sha(out/"STATUS.json"),"rpc_count":c.count,"acquisition_only":True,"no_prior_write":True,"synthetic_only":True}
    persist(out/"STAGE-SEALED.json",seal);print(json.dumps(seal,sort_keys=True),flush=True)
if __name__=="__main__":main()
