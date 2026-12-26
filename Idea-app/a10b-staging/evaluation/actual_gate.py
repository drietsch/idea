#!/usr/bin/env python3
"""Prospectively fixed 54-request actual A10b interaction gate.

Does not execute without an exact freeze. Queries run in persistent read-only
sessions; setup/corrections use separate named native processes. Private raw
logs retain every input/output. Never fabricate downstream handles/receipts if
a required earlier response is absent. No human language gate is asserted.
"""
import argparse, copy, hashlib, importlib.util, json, os, re, subprocess, sys, time
from pathlib import Path
from prior import select_prior, digest, compact, fhash
HERE=Path(__file__).resolve().parent
APP=HERE.parents[1]
ROOT=APP.parent
LEGACY=APP/"a10-staging/evaluation"
sys.path.insert(0,str(LEGACY))
sp=importlib.util.spec_from_file_location("a10_eval_helpers",LEGACY/"actual_gate.py")
old=importlib.util.module_from_spec(sp);sp.loader.exec_module(old)
sys.path.remove(str(LEGACY))
PLAN=APP/"a10b-clarification-actual-plan"
D1_FILE=HERE/"AUTHORED-INSTRUMENT-RECIPES.json"
D2_FILE=HERE/"AUTHORED-D2-RECIPES.json"
SEQ_FILE=PLAN/"CHECK-SEQUENCE.json"
MAX_LINE=4*1024*1024
MAX_RECEIPT=2*1024*1024
MAX_REQUESTS=64
NEITHER="Neither / not sure"

def load(p): return json.loads(p.read_bytes())
def require(x,msg): 
    if not x: raise AssertionError(msg)
def append(p,v):
    with p.open("ab") as f:f.write(compact(v)+b"\n")
def write(p,v):
    with p.open("xb") as f:f.write(compact(v))
def label(a,b):return f"window (ticks {a} < t ≤ {b})"
def prompt(intervals=((0,10),(10,20))):return {"question":"Which logged interval do you mean?","labels":[label(*ab) for ab in intervals]+[NEITHER]}
def raw_request(ledger):
    return {"question":"Did any moss token leave and return to the yard during the window?",
            "scope":{"ledger":ledger,"world":ledger,"extent":None}}
def explicit(q,id,a,b):
    v=copy.deepcopy(q);v["scope"]["extent"]={"kind":"interval","interval_id":id,"start":a,"end":b};return v

class Gate:
    def __init__(self,binary,db,out,seq,prior,d1,d2):
        self.binary,self.db,self.out=binary,db,out
        self.seq={x["index"]:x for x in seq};self.rows={};self.req_count=0;self.peak_kib=0
        self.prior,self.d1,self.d2=prior,d1,d2
        self.receipts={};self.handles={};self.cleanup=[]

    def blocked(self,i,reason):
        require(i not in self.rows,"duplicate check")
        self.rows[i]={**self.seq[i],"passed":False,"attempted":False,"blocker":str(reason)}

    def block_group(self,group,error):
        for i,s in self.seq.items():
            if s["group"]==group and i not in self.rows:self.blocked(i,error)

    def clone(self,name,source=None):
        d=self.out/name;d.mkdir()
        return Branch(self,name,old.clone_graph(source or self.db,d/"graph"))

    def run(self):
        # C7 exact prior reconstructed generation, then later transport controls
        # on byte-identical fresh clone preserving original semantic receipt.
        c7=None
        try:
            c7=self.clone("C7_exposed")
            c7.setup_prior(self.prior["c7"]["setup"],"C7 prior exact physical setup")
            c7.check_pin(self.prior["c7"]["book_pin"])
            self.run_c7(c7)
        except Exception as e:self.block_group("C7_exposed",e)
        finally:
            if c7:
                try:c7.close()
                except Exception as e:self.cleanup.append({"branch":c7.name,"close_failure":str(e)})
        for name,run in [("D1_new_authored",self.run_d1),("D2_alias_permutation",self.run_perm)]:
            b=None
            try:b=self.clone(name);run(b)
            except Exception as e:self.block_group(name,e)
            finally:
                if b:b.finish_safe()
        for control in self.d2["controls"]:
            group="D2_"+control["name"];b=None
            try:b=self.clone(group);self.run_d2(b,control)
            except Exception as e:self.block_group(group,e)
            finally:
                if b:b.finish_safe()
        group_by_index={39:"A10_exposed_stale_source",40:"A10_exposed_ungrounded_relevant",
                        41:"A10_exposed_contradiction",42:"A10_exposed_same_scope_semantic_ambiguity"}
        for ctrl in self.prior["adverse"]:
            group=group_by_index[ctrl["index"]];b=None
            try:
                b=self.clone(group);b.setup_prior(ctrl["prior_setup"],ctrl["source_control"])
                b.check_pin(ctrl["prior_book_pin"])
                self.clarify(b,ctrl["index"],ctrl["clarify_request"],None,expect_choice=False,expected_cause=ctrl["prior_question_rpc"]["response"]["result"]["status"])
            except Exception as e:self.block_group(group,e)
            finally:
                if b:b.finish_safe()
        t=None
        try:
            require(c7 is not None,"exact C7 branch unavailable")
            c7.check_pin(self.prior["c7"]["book_pin"])
            t=self.clone("transport_issuance",c7.db);self.run_transport(t)
        except Exception as e:self.block_group("transport_issuance",e)
        finally:
            if t:t.finish_safe()
            if c7:c7.finish_safe()
        for i in range(1,55):
            if i not in self.rows:self.blocked(i,"unexecuted required row")
        return [self.rows[i] for i in range(1,55)]

    def call(self,b,i,q,checker,raw=None):
        require(i not in self.rows,"duplicate check")
        before_count=self.req_count
        try:
            r,elapsed=b.call(i,q,raw=raw)
        except Exception as e:
            self.rows[i]={**self.seq[i],"passed":False,"attempted":self.req_count>before_count,"blocker":str(e)}
            return None
        try:
            details=checker(r)
            require(isinstance(details,dict),"checker must return non-secret aggregate details")
            passed=True
        except (AssertionError,KeyError,IndexError,TypeError,ValueError) as e:
            details={"failure":str(e)};passed=False
        self.rows[i]={**self.seq[i],"passed":passed,"attempted":True,
                      "elapsed_seconds":elapsed,"response_ok":r.get("ok"),**details}
        print("A10b",i,self.seq[i]["operation"],"pass" if passed else "FAIL",round(elapsed,3),flush=True)
        return r.get("result") if r.get("ok") else None

    def clarify(self,b,i,q,issuance,expected_prompt=None,expect_choice=True,expected_hits=None,expected_cause=None):
        expected_prompt=prompt() if expected_prompt is None else expected_prompt
        def check(r):
            require(r.get("ok") is True,"clarification service refused complete request")
            result=r["result"]; public=result["public"];private=result["private_receipt"]
            require(set(public)=={"issuance_id","presentation","option_handles"},"unexpected public data")
            if not expect_choice:
                require(public["issuance_id"] is None and public["option_handles"]==[],"refusal has selectable handles")
                pp=public["presentation"]
                require(pp is None or (set(pp)=={"question","labels"} and pp["labels"]==[]),"refusal rendered selectable/extra fields")
                cr=private.get("clarification_receipt",private)
                require(cr.get("mode") in ("withhold","rephrase_referent","request_observation","no_clarification"),
                        "unrecognized refusal mode")
                require(cr.get("writes")==0 and cr.get("world_commitment") is False,"refusal claims writes/truth")
                a=cr["authority_receipt"]
                require(not cr.get("compact_refusal") and not a.get("compact_refusal") and a["answer"] is None,
                        "incomplete authority refusal does not establish exact control")
                require(a["generation_sha256"]==b.pin["logical_sha256"] and a["request"]==q,
                        "refusal exact generation/request mismatch")
                if expected_cause is not None:
                    require(expected_cause in a["causes"],"expected exposed active blocker absent")
                if expected_hits is not None:
                    roots=[p["probe"]["authority"]["binding_inventory"]["hits"] for p in a["probes"]
                           if p["root_key"].startswith("a9z-")]
                    require(len(roots)==1,"full exact authored alias-hit inventory unavailable")
                    actual=[{"kind":h["alias"]["kind"],"id":h["alias"]["identity"],"text":h["alias"]["phrase"],
                             "token_span":h["token_span"],"byte_span":h["byte_span"]} for h in roots[0]]
                    require(sorted(actual,key=compact)==sorted(expected_hits,key=compact),"actual alias inventory differs")
                return {"mode":cr["mode"],"choice_count":0,"authority_status":a["status"]}
            require(public["presentation"]==expected_prompt,"visible answer-blind prompt differs")
            require(re.fullmatch(r"[a-f0-9]{64}",public["issuance_id"]) is not None,"invalid issuance handle")
            hs=public["option_handles"]
            require([h["label"] for h in hs]==expected_prompt["labels"] and all(set(h)=={"label","option_handle"} for h in hs),"invalid visible option map")
            require(all(re.fullmatch(r"[a-f0-9]{64}",h["option_handle"]) for h in hs) and len({h["option_handle"] for h in hs})==len(hs),"invalid option handles")
            require(all(public["issuance_id"]!=x["public"]["issuance_id"] for x in self.handles.values()),"issuance reuse")
            cr=private["clarification_receipt"];a=cr["authority_receipt"]
            require(cr["presentation"]==expected_prompt and cr["mode"]=="choose_extent","private prompt mismatch")
            require(cr["conditional_unresolved_point_roots"]==[x for x in a["root_keys"] if not x.startswith("a9z-")],"incomplete conditional point roots")
            require(a["generation_sha256"]==b.pin["logical_sha256"] and a["request"]==q,"issuance generation/request mismatch")
            require(a["candidate_count"]==8 and a["live_candidate_count"]==0 and a["scope_count"]==2,"full original inventory differs")
            require(len(compact(private))<=MAX_RECEIPT,"private issuance exceeded cap")
            return {"mode":cr["mode"],"choice_count":2,"public_prompt_sha256":digest(public["presentation"]),
                    "generation_sha256":a["generation_sha256"],"raw_candidates":a["candidate_count"]}
        result=self.call(b,i,{"op":"clarify-question","request":q},check)
        if expect_choice and issuance and result is not None and self.rows[i]["passed"]:
            self.handles[issuance]={"public":result["public"],"private":result["private_receipt"],"request":q,
                                    "issued_session":b.session}

    def selection_request(self,issuance,choice,foreign=None,tamper=False):
        source=self.handles[issuance]["public"]
        token_source=self.handles[foreign]["public"] if foreign else source
        target=NEITHER if choice=="neither" else label(*choice)
        handle=next(x["option_handle"] for x in token_source["option_handles"] if x["label"]==target)
        if tamper:handle=("0" if handle[0]!="0" else "1")+handle[1:]
        return {"op":"select-question","issuance_id":source["issuance_id"],"option_handle":handle}

    def refuse_select(self,b,i,issuance,choice,expected,foreign=None,tamper=False,extra=False,duplicate=False):
        try:q=self.selection_request(issuance,choice,foreign,tamper)
        except (KeyError,StopIteration) as e:self.blocked(i,f"missing genuine issued handle: {e}");return
        raw=None
        if extra:q["truth"]=True
        if duplicate:
            # Exact duplicate raw JSON key. Never normalize before sending.
            raw=compact(q)[:-1]+b',"option_handle":'+compact(q["option_handle"])+b'}'
        def check(r):
            if expected=="transport":
                require(r.get("ok") is False,"malformed transport was accepted")
                return {"status":"transport_refusal"}
            require(r.get("ok") is True,"semantic refusal did not return exact selection result")
            x=r["result"]
            require(x.get("status")==expected and x.get("fresh_request") is None and x.get("fresh_result") is None,
                    "refusal granted selection/result")
            require(x.get("writes")==0 and x.get("learning") is False and x.get("world_commitment") is False,
                    "refusal claims writes/learning/truth")
            return {"status":expected}
        self.call(b,i,q,check,raw=raw)

    def select(self,b,i,issuance,choice,answer,interval_id,receipt_name=None,need_observation=False):
        try:q=self.selection_request(issuance,choice)
        except (KeyError,StopIteration) as e:self.blocked(i,f"missing genuine issued handle: {e}");return
        original=self.handles[issuance]["request"]
        expected_request=explicit(original,interval_id,*choice)
        def check(r):
            require(r.get("ok") is True,"valid selected request refused")
            x=r["result"];s=x["fresh_result"]
            require(x["status"]=="fresh_question" and x["fresh_request"]==expected_request,"selected request mismatch")
            require(x["writes"]==0 and x["learning"] is False and x["world_commitment"] is False,"selection claims writes/world truth")
            require(s["schema"]=="idea-a10b-scoped-selection-receipt-v1","selected receipt schema")
            require(s["request"]==original and s["selected_request"]==expected_request,"selected original/extent differs")
            require(s["status"]==("abstain_unresolved_evidence" if answer is None else "conditional_executable_consensus") and s["answer"] is answer,
                    "selected semantics differs from predeclared teacher")
            require(s["receipt_sha256"]==digest({k:v for k,v in s.items() if k!="receipt_sha256"}),"selected receipt hash mismatch")
            a=s["current_authority"];require(a["generation_sha256"]==b.pin["logical_sha256"] and a["request"]==original,"selected current generation mismatch")
            require(a["root_keys"]==b.pin["roots"] and a["candidate_count"]==8,"incomplete original candidates")
            require(len(s["partition"])==1,"unexpected interval root partition count")
            p=s["partition"][0];root=next(z["probe"] for z in a["probes"] if z["root_key"]==p["root_key"])
            selected=p["selected_row_indices"];disjoint=p["disjoint_row_indices"];rows=root["rows"]
            require(len(selected)==len(disjoint)==4 and sorted(selected+disjoint)==list(range(8)) and len(rows)==8,
                    "selected/disjoint raw row partition not complete")
            require(all(rows[j]["scope"]["interval_id"]==interval_id for j in selected) and all(rows[j]["scope"]["interval_id"]!=interval_id for j in disjoint),"partition referent mismatch")
            require([p["root_key"] for p in s["scoped_probes"]]==a["root_keys"],"scope census incomplete")
            disjoint_points=[p for p in s["scoped_probes"] if not p["root_key"].startswith("a9z-")]
            require(len(disjoint_points)==4 and all(p["probe"]["disposition"]=="excluded" and
                    p["probe"]["reason"]=="incompatible_extent_family" and not p["probe"]["rows"] for p in disjoint_points),
                    "point families were not freshly verified disjoint")
            require(s["selected_row_count"]==s["disjoint_row_count"]==4 and s["raw_row_count"]==8,
                    "aggregate partition denominator mismatch")
            require(len(compact(s))<=MAX_RECEIPT,"selected full receipt exceeded cap")
            if need_observation:
                obs=s["observation_request"];require(obs["kind"]=="complete_transition_coverage" and obs["scope"]["start"]==choice[0] and obs["scope"]["end"]==choice[1],
                        "missing exact typed observation gap")
                require(obs["required"]==["start_occupancy","all_ordered_transition_witnesses","end_occupancy","complete_interval_attestation"] and obs["request_only"] is True and obs["writes"]==0,
                        "observation request does not require independent complete log")
                require("complete transition log" in s["presentation"]["question"] and s["presentation"]["labels"]==[],"observation question missing exact neutral scope")
            else:require(s["observation_request"] is None,"spurious observation request on definite answer")
            return {"semantic_status":s["status"],"answer":s["answer"],"generation_sha256":a["generation_sha256"],
                    "selected_raw_rows":len(selected),"disjoint_raw_rows":len(disjoint),"receipt_sha256":s["receipt_sha256"]}
        result=self.call(b,i,q,check)
        if receipt_name and result is not None and self.rows[i]["passed"]:
            self.receipts[receipt_name]={"request":original,"selected_extent":expected_request["scope"]["extent"],"receipt":result["fresh_result"]}

    def verify(self,b,i,name,expected=True,tamper=None):
        if name not in self.receipts:self.blocked(i,"missing genuine earlier selected receipt");return
        q={"op":"verify-selected-question",**copy.deepcopy(self.receipts[name])}
        if tamper:
            s=q["receipt"];p=s["partition"][0]
            if tamper=="disjoint":
                require(len(p["disjoint_row_indices"])==4,"no genuine disjoint row to omit")
                removed=p["disjoint_row_indices"].pop()
                evidence={"kind":tamper,"removed_disjoint_row_index":removed}
            elif tamper=="witness":
                # Choose a genuine positive selected witness pin, not a
                # fabricated field or nonexistent path. Mutate its content
                # rather than changing the public answer.
                objs=p["selected_grounding"]["scope"]["objects"]
                found=None
                for ob in objs:
                    ws=ob.get("witnesses",[])
                    if ws:
                        for k in ("id","record_id","artifact_digest","record_sha256","evidence_id"):
                            w=ws[0]
                            for container in [w,w.get("record",{})]:
                                if k in container:
                                    found=(container,k);break
                            if found:break
                    if found:break
                require(found is not None,"no genuine witness pin available for tamper")
                obj,k=found;before=obj[k]
                obj[k]=before+1 if type(before)is int else ("0" if before[0]!="0" else "1")+before[1:]
                require(obj[k]!=before,"witness tamper was vacuous")
                evidence={"kind":tamper,"field":k,"before":before,"after":obj[k]}
            s["receipt_sha256"]=digest({k:v for k,v in s.items() if k!="receipt_sha256"})
            append(b.path/"TAMPER-COMMITMENTS.jsonl",{"check_index":i,"original_receipt_sha256":self.receipts[name]["receipt"]["receipt_sha256"],
                    "tampered_receipt_sha256":s["receipt_sha256"],"nonvacuous":True,**evidence})
        def check(r):
            if not expected:
                require(r.get("ok") is False,"stale/tampered current receipt accepted")
                return {"status":"rejected"}
            require(r.get("ok") is True,"cold semantic verification refused")
            x=r["result"];s=q["receipt"]
            require(x["status"]=="verified_exact_current_selected_question_receipt","unexpected semantic verification status")
            require(x["receipt_sha256"]==s["receipt_sha256"] and x["proposal_status"]==s["status"] and x["semantic_receipt_only"] is True and x["generation_sha256"]==b.pin["logical_sha256"],
                    "cold current semantic receipt differs")
            return {"status":x["status"],"answer":s["answer"],"generation_sha256":x["generation_sha256"]}
        self.call(b,i,q,check)

    def run_c7(self,b):
        oldrpc=self.prior["c7"]["question_rpc"]
        q=oldrpc["request"]["request"]
        self.call(b,1,oldrpc["request"],lambda r: exact_old(r,oldrpc["response"]))
        self.clarify(b,2,q,"C7-early")
        self.select(b,3,"C7-early",(0,10),None,"second-window","C7-early",True)
        self.clarify(b,4,q,"C7-late")
        self.select(b,5,"C7-late",(10,20),True,"window-scope","C7-late")
        self.clarify(b,6,q,"C7-neither")
        self.refuse_select(b,7,"C7-neither","neither","no_scope_selected")
        for i,interval,scope in [(8,(0,10),"second-window"),(9,(10,20),"window-scope")]:
            def check(r):
                require(r.get("ok") is True,"ordinary exact strict receipt missing")
                x=r["result"]; z=next(p["probe"] for p in x["probes"] if p["root_key"].startswith("a9z-"))
                require(x["answer"] is None and z["reason"]=="explicit_interval_extent_disagrees_with_raw_binding" and len(z["rows"])==8,
                        "ordinary A10 extent was silently filtered")
                return {"status":x["status"],"strict_reason":z["reason"],"raw_rows":len(z["rows"])}
            self.call(b,i,{"op":"question","request":explicit(q,scope,*interval)},check)
        self.clarify(b,10,q,"C7-restart")
        b.restart()
        self.refuse_select(b,11,"C7-restart",(10,20),"invalid_selection")
        self.verify(b,12,"C7-early")
        self.verify(b,13,"C7-late")

    def run_d1(self,b):
        d=self.d1["D1"];q=raw_request(d["ledger"]);st=d["stages"];b.ingest(d["ledger"],st[0])
        self.clarify(b,14,q,"D1-before-early")
        self.select(b,15,"D1-before-early",(0,10),True,"early-window","D1-before-early")
        self.clarify(b,16,q,"D1-before-late")
        self.select(b,17,"D1-before-late",(10,20),True,"late-window","D1-before-late")
        self.clarify(b,18,q,"D1-hold-early")
        self.clarify(b,19,q,"D1-hold-late")
        self.clarify(b,20,q,"D1-hold-intermediate")
        b.correct(d["ledger"],st[1])
        self.refuse_select(b,21,"D1-hold-intermediate",(10,20),"stale_scope_selection")
        b.correct(d["ledger"],st[2]);b.correct(d["ledger"],st[3])
        self.clarify(b,22,q,"D1-fresh-late")
        self.select(b,23,"D1-hold-early",(0,10),True,"early-window","D1-hold-early")
        self.select(b,24,"D1-hold-late",(10,20),False,"late-window","D1-hold-late")
        self.select(b,25,"D1-fresh-late",(10,20),False,"late-window","D1-fresh-late")
        b.restart()
        self.verify(b,26,"D1-hold-early")
        self.verify(b,27,"D1-hold-late")
        self.verify(b,28,"D1-before-early",False)

    def run_perm(self,b):
        d=self.d1["D2_alias_permutation"];q=raw_request(d["ledger"]);st=d["stages"]
        b.ingest(d["ledger"],st[0]);self.clarify(b,29,q,"PERM-held")
        b.correct(d["ledger"],st[1]);self.clarify(b,30,q,"PERM-fresh")
        self.select(b,31,"PERM-held",(10,20),True,"late-window","PERM-held")

    def run_d2(self,b,d):
        q=raw_request(d["ledger"]);st=d["stages"];b.ingest(d["ledger"],st[0])
        name=d["name"]
        if name=="valid_scope_change":
            self.clarify(b,36,q,"SCOPE-held");b.correct(d["ledger"],st[1])
            self.refuse_select(b,37,"SCOPE-held",(0,10),"stale_scope_selection")
            self.clarify(b,38,q,"SCOPE-fresh",expected_prompt=prompt(((0,9),(10,20))))
        else:
            i={"hidden_class_hit":32,"competing_place_hit":33,"distinct_interval_span":34,"duplicate_display":35}[name]
            self.clarify(b,i,q,None,expect_choice=False,expected_hits=st[0]["literal_alias_hits"])

    def run_transport(self,b):
        q=self.prior["c7"]["question_rpc"]["request"]["request"]
        self.clarify(b,43,q,"T1");self.clarify(b,44,q,"T2")
        self.refuse_select(b,45,"T1",(10,20),"invalid_selection",foreign="T2")
        self.refuse_select(b,46,"T1",(10,20),"transport",extra=True)
        self.refuse_select(b,47,"T1",(10,20),"transport",duplicate=True)
        self.refuse_select(b,48,"T1",(10,20),"invalid_selection",tamper=True)
        self.refuse_select(b,49,"T1","neither","no_scope_selected")
        self.refuse_select(b,50,"T1",(10,20),"invalid_selection")
        for i,tamper in [(51,"disjoint"),(52,"witness")]:
            try:self.verify(b,i,"C7-late",False,tamper=tamper)
            except (KeyError,IndexError,TypeError,ValueError,AssertionError) as e:
                if i not in self.rows:self.blocked(i,f"genuine receipt tamper unavailable: {e}")
        too_big=copy.deepcopy(q);too_big["question"]="x"*(MAX_LINE+8192)
        def reject(r):require(r.get("ok") is False,"oversize accepted");return {"status":"transport_refusal"}
        self.call(b,53,{"op":"clarify-question","request":too_big},reject)
        self.clarify(b,54,q,"T3")

def exact_old(r,old):
    require(r==old,"prior exact ordinary A10 receipt changed")
    return {"status":r["result"]["status"],"receipt_sha256":r["result"]["receipt_sha256"]}

class Branch:
    def __init__(self,gate,name,db):
        self.gate,self.name,self.db=gate,name,db
        self.path=gate.out/name;self.proc=None;self.err=None;self.session=0;self.pin=None
        self.capture("initial_clone")
    def capture(self,event):
        before,pin,book=old.physical_checkpoint(self.gate.binary,self.db,self.gate.out);self.pin=pin
        append(self.path/"GENERATION-CHECKPOINTS.jsonl",{"event":event,"physical":before,"physical_sha256":digest(before),"book":pin})
        return before,pin
    def check_pin(self,pin):
        require(self.pin["logical_sha256"]==pin["logical_sha256"] and self.pin["record_count"]==pin["record_count"] and self.pin["roots"]==pin["roots"],
                "restored prior Book differs")
    def setup_prior(self,records,name):
        if not records:return
        r=old.RPC(self.gate.binary,self.db,self.path,"SETUP-RPC-RECORDS","serve")
        try:
            for x in records:
                out=r.ok(x["request"],case=name);require(out==x["response"]["result"],"exact prior setup result differs")
        finally:r.close()
        self.capture(name)
    def setup(self,q,stage,expect):
        rpc=old.RPC(self.gate.binary,self.db,self.path,"SETUP-RPC-RECORDS","serve")
        try:r=rpc.ok(q,case=stage)
        finally:rpc.close()
        require(r==expect,"actual A8 ledger differs from independent exact cumulative view")
        self.capture(stage)
    def ingest(self,ledger,s):
        self.setup({"op":"a9z-evidence-ingest","ledger":ledger,"mutations":s["mutations"]},s["name"],s["cumulative_view"])
    def correct(self,ledger,s):
        require(len(s["mutations"])==1,"one exact authorized correction per stage")
        self.setup({"op":"evidence-apply","id":ledger,"mutation":s["mutations"][0]},s["name"],s["cumulative_view"])
    def open(self):
        require(self.proc is None,"session already open")
        self.session+=1;self.err=(self.path/"RPC-RECORDS-stderr.log").open("ab")
        self.proc=subprocess.Popen([str(self.gate.binary),str(self.db),"a10b-serve"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=self.err)
        append(self.path/"SESSION-EVENTS.jsonl",{"event":"open","session":self.session,"pid":self.proc.pid})
    def close(self):
        if self.proc is None:return
        pid=self.proc.pid;self.proc.stdin.close()
        try:exitcode=self.proc.wait(timeout=300)
        finally:self.proc=None;self.err.close();self.err=None
        append(self.path/"SESSION-EVENTS.jsonl",{"event":"close","session":self.session,"pid":pid,"exitcode":exitcode})
        require(exitcode==0,"clarification service exit failure")
    def restart(self):
        self.close();self.open()
    def finish(self):
        self.close();self.capture("final_before_cleanup")
        self.gate.cleanup.append(old.remove_completed_disposable_graph(self.db,self.gate.out,self.name))
    def finish_safe(self):
        try:self.finish()
        except Exception as e:
            self.gate.cleanup.append({"branch":self.name,"removed_only_private_disposable_graph":False,"cleanup_failure":str(e)})
    def call(self,i,query,raw=None):
        if self.proc is None:self.open()
        before,pin=self.capture(f"before-{i}")
        self.gate.req_count+=1;require(self.gate.req_count<=MAX_REQUESTS,"measured cap exceeded")
        data=compact(query) if raw is None else raw
        start=time.perf_counter_ns()
        self.proc.stdin.write(data+b"\n");self.proc.stdin.flush()
        line=self.proc.stdout.readline();elapsed=(time.perf_counter_ns()-start)/1e9
        require(line,"no response to measured request")
        r=json.loads(line)
        try:
            info=Path(f"/proc/{self.proc.pid}/status").read_text();peak=int(re.search(r"^VmHWM:\s+(\d+)\s+kB",info,re.M)[1]);self.gate.peak_kib=max(self.gate.peak_kib,peak)
        except (OSError,TypeError):peak=None
        rec={"check_index":i,"group":self.gate.seq[i]["group"],"operation":self.gate.seq[i]["operation"],"session":self.session,
             "elapsed_seconds":elapsed,"service_peak_rss_kib":peak,"request_sha256":hashlib.sha256(data).hexdigest(),
             "request_bytes":len(data),"request":query if len(data)<=MAX_LINE else {"op":query["op"],"oversize_sha256":hashlib.sha256(data).hexdigest(),"bytes":len(data)},
             "raw_request_utf8":data.decode() if len(data)<=MAX_LINE else None,"response":r,
             "response_sha256":hashlib.sha256(line).hexdigest(),"response_raw_utf8":line.decode(),
             "book_generation_sha256":pin["logical_sha256"]}
        append(self.path/"RPC-RECORDS.jsonl",rec)
        # Exact byte/mode comparison plus independent actual Book export after
        # each measured row (including malformed transport); same session.
        after,ap=self.capture(f"after-{i}")
        passed=after==before and pin==ap
        append(self.path/"READ-ONLY-CHECKS.jsonl",{"check_index":i,"before":before,"after":after,
              "before_book":pin,"after_book":ap,"exact_no_write":passed})
        require(passed,"read-only request wrote graph or altered logical generation")
        return r,elapsed

def validate_design(prior,d1,d2,seq):
    require([x["index"] for x in seq]==list(range(1,55)),"precommitted 54 index sequence")
    require(d1["actual_store_invoked"] is d2["actual_store_invoked"] is prior["actual_store_invoked"] is False,"not prospective fixtures")
    require([s["teacher"] for s in d1["D1"]["stages"]]==[[True,True],None,None,[True,False]],"D1 teacher mismatch")
    require(len(d2["controls"])==5 and len(prior["adverse"])==4,"fixed branch denominator")
    require(prior["c7"]["book_pin"]["logical_sha256"]=="807cb2676a57b9c68d2d183c9e0c2a0e6a535ef372709442a593406496f8a1e6","C7 historical generation")
    require(all(c["prior_question_rpc"]["request"]["request"]["scope"]["extent"] is not None for c in prior["adverse"]),
            "prior adverse source receipt altered")
    return True

def main():
    p=argparse.ArgumentParser()
    p.add_argument("binary",type=Path);p.add_argument("learned_db",type=Path);p.add_argument("out",type=Path)
    p.add_argument("--prior-dir",type=Path,required=True);p.add_argument("--clean-graph-manifest",type=Path,required=True)
    p.add_argument("--freeze",type=Path,required=True);p.add_argument("--execute-frozen",action="store_true")
    args=p.parse_args()
    require(args.execute_frozen,"no explicit prospectively frozen actual gate")
    from freeze_a10b import manifest
    binary,db,out=(v.resolve() for v in (args.binary,args.learned_db,args.out))
    expected=load(args.freeze);actual=manifest(binary,db,args.prior_dir,args.clean_graph_manifest)
    require(expected==actual,"binary/source/fixture or graph freeze differs")
    require(not out.exists() and db.parent not in out.parents and db.parent!=out,"unsafe existing output")
    prior=select_prior(args.prior_dir);d1=load(D1_FILE);d2=load(D2_FILE);seq=load(SEQ_FILE)["checks"]
    validate_design(prior,d1,d2,seq)
    out.mkdir(parents=True);write(out/"FROZEN-ACTUAL.json",expected);write(out/"PRIVATE-PRIOR.json",prior)
    base=old.clone_graph(db,out/"base-graph")
    gate=Gate(binary,base,out,seq,prior,d1,d2)
    # Base partial observation archived exact prior A10 setup. No A10b outputs yet.
    bout=out/"base-setup";bout.mkdir()
    r=old.RPC(binary,base,bout,"SETUP-RPC-RECORDS","serve")
    try:
        for x in prior["base_partial"]:
            require(r.ok(x["request"],case="exact_prior_partial")==x["response"]["result"],"base prior partial restoration differs")
    finally:r.close()
    base_before,base_pin,_=old.physical_checkpoint(binary,base,out)
    require(base_pin["logical_sha256"]==prior["base_book_pin"]["logical_sha256"] and base_pin["record_count"]==prior["base_book_pin"]["record_count"],"base prior A10 generation differs")
    write(bout/"BOOK-PIN.json",base_pin)
    rows=gate.run()
    require(old.graph_files(db.parent)==expected["graph_physical"],"original clean graph family changed")
    require(old.graph_files(base.parent)==base_before,"base disposable graph changed unexpectedly")
    report={"schema":"a10b-actual-clarification-gate-v1","actual_store_invoked":True,"independent_human_test":False,
            "human_semantics_acquired":False,"checks":rows,"planned":54,"attempted":gate.req_count,
            "passed_count":sum(x["passed"] for x in rows),"all_passed":all(x["passed"] for x in rows) and gate.req_count==54 and all(x.get("removed_only_private_disposable_graph") for x in gate.cleanup),
            "max_measured_service_peak_rss_kib":gate.peak_kib,"original_clean_graph_unchanged":True,
            "completed_disposable_graph_cleanup":gate.cleanup,
            "not_claimed":["actual aggregate-overflow gate beyond genuine oversized transport","human language competence","Rust coding competence"]}
    write(out/"SUMMARY.json",report)
    print(json.dumps({k:v for k,v in report.items() if k not in ("checks","completed_disposable_graph_cleanup")},indent=2))
if __name__=="__main__":main()
