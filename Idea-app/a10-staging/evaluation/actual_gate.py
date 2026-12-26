#!/usr/bin/env python3
"""Prospectively fixed A10 actual Store gate. No new corpus or learning claims.

Only runs after the exact candidate/binary/fixture/base graph freeze. Separate
disposable graph families for every adverse mutation, exact private committed
Book exports for independent audit, complete raw RPC logs, actual wall-time
and service RSS, no physical query writes. Prior legacy calls are separately
logged and not counted as A10 scoped measured requests.
"""
import argparse
import copy
import hashlib
import json
import math
from pathlib import Path
import re
import resource
import shutil
import stat
import subprocess
import time

from design import HERE, ROOTS, canonical, sha, file_sha, require
MAX_A10_REQUESTS=64
MAX_LINE=4*1024*1024


def graph_files(path):
    path=Path(path)
    return {p.relative_to(path).as_posix():[file_sha(p),stat.S_IMODE(p.stat().st_mode)]
            for p in sorted(path.rglob("*")) if p.is_file() and not p.name.endswith(".idea.lock")}


def write_json(path,v):
    with path.open("xb") as f:f.write(canonical(v))


def native(binary,db,command,timeout=300):
    r=subprocess.run([str(binary),str(db),command],capture_output=True,check=True,timeout=timeout)
    return json.loads(r.stdout),r.stdout


def percentile(values,fraction):
    return sorted(values)[max(0,math.ceil(len(values)*fraction)-1)] if values else None


class Counter:
    def __init__(self):self.n=0
    def add(self):
        require(self.n<MAX_A10_REQUESTS,"prospective measured A10 request cap reached")
        self.n+=1;return self.n


class RPC:
    def __init__(self,binary,db,out,name,command,counter=None):
        self.binary,self.db,self.out,self.name,self.command=binary,db,out,name,command
        self.counter=counter
        self.out.mkdir(parents=True,exist_ok=True)
        self.p=None;self.stderr=None;self.sequence=0;self.peak_kib=0
        self.open()

    def open(self):
        require(self.p is None,"service already open")
        self.stderr=(self.out/(self.name+"-stderr.log")).open("a")
        self.p=subprocess.Popen([str(self.binary),str(self.db),self.command],stdin=subprocess.PIPE,stdout=subprocess.PIPE,
                                stderr=self.stderr,text=True,bufsize=1)

    def peak(self):
        if self.p is not None:
            try:
                status=Path(f"/proc/{self.p.pid}/status").read_text()
                m=re.search(r"^VmHWM:\s+(\d+)\s+kB",status,re.M)
                if m:self.peak_kib=max(self.peak_kib,int(m.group(1)))
            except OSError:pass

    def close(self):
        if self.p is None:return
        self.peak();self.p.stdin.close()
        try:exitcode=self.p.wait(timeout=300)
        finally:self.p=None;self.stderr.close();self.stderr=None
        require(exitcode==0,f"service {self.command} exited {exitcode}")

    def call(self,q,case=None,phase=None):
        measured=self.counter.add() if self.counter else None
        b=canonical(q)
        start=time.perf_counter_ns()
        self.p.stdin.write(b.decode()+"\n");self.p.stdin.flush()
        line=self.p.stdout.readline()
        elapsed=(time.perf_counter_ns()-start)/1e9
        require(bool(line),f"no response {q.get('op')} {case}")
        reply=json.loads(line)
        self.peak()
        logged=q if len(b)<=MAX_LINE else {"op":q["op"],"oversize_request_sha256":hashlib.sha256(b).hexdigest(),
                                           "oversize_request_bytes":len(b)}
        with (self.out/(self.name+".jsonl")).open("ab") as f:
            f.write(canonical({"sequence":self.sequence,"case":case,"phase":phase,"measured_a10_request":measured,
                               "elapsed_seconds":elapsed,"service_peak_rss_kib":self.peak_kib,
                               "request":logged,"response":reply})+b"\n")
        self.sequence+=1
        return reply,elapsed

    def ok(self,q,case=None):
        r,t=self.call(q,case=case)
        require(r.get("ok") is True,(case,q.get("op"),r.get("error")))
        return r["result"]


def clone_graph(src_db,dest):
    require(not dest.exists(),"disposable branch path already exists")
    before=graph_files(src_db.parent)
    shutil.copytree(src_db.parent,dest,ignore=shutil.ignore_patterns("*.idea.lock"))
    require(graph_files(dest)==before,"cloned graph family differs in bytes/modes")
    return dest/src_db.name


def record_roots(book):
    roots={}
    namespaces={"a9x-event":"IdeaA9xEventFrame","a9y-factor":"IdeaA9yFactor","a9z-interval":"IdeaA9zInterval"}
    children={}
    for x in book["records"]:
        key,record=x["key"],x["record"];parts=key.split(":");ns=parts[0]
        if ns not in namespaces:
            require(not any(record["kind"].startswith(prefix)for prefix in namespaces.values()),"semantic kind under wrong namespace")
            continue
        require(len(parts)in (2,4),"malformed semantic key")
        root=":".join(parts[:2]);prefix=namespaces[ns]
        if len(parts)==2:
            require(record["kind"]==prefix+"Inquiry" and root not in roots,"malformed/duplicate semantic root")
            roots[root]=record
        else:
            require(parts[2]in ("obs","activation")and len(parts[3])==8 and parts[3].isdigit(),"malformed semantic child")
            kind=prefix+("Measurement" if parts[2]=="obs" else "Activation")
            require(record["kind"]==kind and root in record["links"].values(),"wrong child kind/root edge")
            children.setdefault(root,{}).setdefault(parts[2],[]).append(int(parts[3]))
    for key,bykind in children.items():
        require(key in roots,"orphan child")
        require(all(sorted(indices)==list(range(len(indices)))for indices in bykind.values()),"child numbering gaps")
    return sorted(roots)


def book_export(binary,db,out):
    obj,raw=native(binary,db,"question-book",timeout=300)
    require(obj["schema"]=="idea-a10-private-book-export-v1" and obj["record_count"]==len(obj["records"]),"invalid full Book export")
    require(len({x["key"]for x in obj["records"]})==obj["record_count"],"duplicate committed records")
    dest=out/"books"/("BOOK-"+obj["logical_sha256"]+".json")
    dest.parent.mkdir(parents=True,exist_ok=True)
    if dest.exists():
        require(json.loads(dest.read_bytes())==obj,"same logical generation differs across exports")
    else:
        dest.write_bytes(raw)
    return obj,{"file":str(dest.relative_to(out)),"sha256":file_sha(dest),"logical_sha256":obj["logical_sha256"],
                "record_count":obj["record_count"],"roots":record_roots(obj)}


def physical_checkpoint(binary,db,out):
    before=graph_files(db.parent)
    book,export=book_export(binary,db,out)
    require(graph_files(db.parent)==before,"read-only Book export altered nonlock files")
    return before,export,book


def assert_unchanged(binary,db,out,before,export):
    after_files=graph_files(db.parent)
    require(after_files==before,"A10 query generation mutated nonlock graph/sidecars")
    book,again=book_export(binary,db,out)
    require(again["logical_sha256"]==export["logical_sha256"] and again["record_count"]==export["record_count"]
            and again["roots"]==export["roots"],"A10 query changed logical generation")
    require(graph_files(db.parent)==before,"cold query check changed bytes")
    return {"nonlock_files":len(before),"physical_manifest_sha256":sha(before),"logical_sha256":export["logical_sha256"],
            "records":export["record_count"],"book_export":export,"exact_no_write":True}


def receipt_shape(result,request,book,expected_roots=None):
    """Complete census+probe count independently checked against Book keys.
    Full typed adapter/proof/scope verification is the separate auditor's job."""
    require(result["receipt_sha256"]==sha({k:v for k,v in result.items() if k!="receipt_sha256"}),"question receipt hash differs")
    require(result["generation_sha256"]==book["logical_sha256"],"wrong pinned generation")
    require(result["human_semantics_acquired"] is False and result["world_commitment"] is False,"overclaim outside bounded authority")
    if result.get("compact_refusal"):
        require(result["status"]=="abstain_incomplete_inventory" and result["answer"] is None
                and result.get("complete_receipt_sha256") and result.get("complete_receipt_bytes",0)>2*1024*1024,
                "compact result granted authority")
        return {"actual_root_keys":None,"candidate_roots":None,"compact_refusal":True}
    roots=record_roots(book)
    require(result["root_keys"]==roots and result["root_count"]==len(roots),"root census incomplete")
    require([p["root_key"]for p in result["probes"]]==roots,"root probe inventory omitted or reordered")
    require(result["request"]==request and result["inventory"]["logical_sha256"]==book["logical_sha256"]
            and result["inventory"]["record_count"]==book["record_count"],"question request/generation differs")
    probes={p["root_key"]:p["probe"] for p in result["probes"]}
    candidate_roots=sorted(k for k,p in probes.items() if p["disposition"]=="candidate")
    if expected_roots is not None and result["status"] in ("conditional_executable_consensus","abstain_unresolved_evidence"):
        # A partial valid scope with unknown members still has complete
        # executable rows. A capped/blocked query is a gate failure, not
        # an excuse to claim matching census by inferring absent rows.
        require(candidate_roots==sorted(expected_roots),("expected candidate root overlap differs",candidate_roots,expected_roots))
    return {"actual_root_keys":roots,"candidate_roots":candidate_roots,"compact_refusal":False,
            "dispositions":{k:p["disposition"] for k,p in probes.items()}}


def evaluate(rpc,case,book,phase,expected_roots=None):
    q={"op":"question","request":case["request"]}
    response,elapsed=rpc.call(q,case=case["id"],phase=phase)
    if not response.get("ok"):
        return {"id":case["id"],"elapsed_seconds":elapsed,"rpc_ok":False,"expected":False,"error":response.get("error")},None
    actual=response["result"]
    expect_answer=case["expected_answer"]
    expect_status=case["expected_status"]
    try:
        shape=receipt_shape(actual,case["request"],book,expected_roots)
        integrity=True
    except (AssertionError, KeyError, TypeError, ValueError) as e:
        # Keep every fixed response for independent audit even when its
        # claimed shape/authority does not satisfy the gate.
        shape={"independent_shape_error":str(e)}
        integrity=False
    passed=integrity and actual["status"]==expect_status and actual["answer"] is expect_answer
    row={"id":case["id"],"elapsed_seconds":elapsed,"rpc_ok":True,"expected":passed,"status":actual["status"],"answer":actual["answer"],
         "expected_status":expect_status,"expected_answer":expect_answer,"receipt_sha256":actual["receipt_sha256"],
         "work":actual["work"],**shape}
    print("A10",phase,case["id"],actual["status"],actual["answer"],"expected",expect_status,expect_answer,
          "seconds",round(elapsed,3),flush=True)
    return row,actual


def prior_regression(binary,db,out,fixture,phase):
    rpc=RPC(binary,db,out,f"LEGACY-{phase}","a9z-serve")
    results=[]
    try:
        for c in fixture["prior_cases"]:
            r=rpc.ok(c["legacy_request"],case=c["id"])
            results.append({"id":c["id"],"exact":r==c["legacy_receipt"],"receipt_sha256":r.get("receipt_sha256"),
                            "prior_receipt_sha256":c["legacy_receipt"]["receipt_sha256"]})
    finally:rpc.close()
    return results


def setup_branch(binary,db,out,requests,name):
    rpc=RPC(binary,db,out,"SETUP-RPC-RECORDS","serve")
    try:
        results=[rpc.ok(q,case=name) for q in requests]
    finally:rpc.close()
    return results


def verify_current(rpc,case,receipt,phase="verify"):
    if receipt is None:return False
    r,t=rpc.call({"op":"verify-question","request":case["request"],"receipt":receipt},case=case["id"],phase=phase)
    if not r.get("ok"):return False
    result=r["result"]
    return (result["status"]=="verified_exact_current_unified_question_receipt"
            and result["proposal_status"]==receipt["status"] and result["receipt_sha256"]==receipt["receipt_sha256"]
            and result["answer"] is receipt["answer"] and result["generation_sha256"]==receipt["generation_sha256"])


def controls_on_main(rpc,fixture,book,receipts):
    main_cases={c["id"]:c for c in fixture["prior_cases"]}
    rows=[]
    for c in fixture["controls"]:
        if c["branch"]!="main":continue
        if c["id"] in ("C8","C10"):
            row,receipt=evaluate(rpc,c,book,"adverse")
            rows.append(row)
        elif c["id"]=="C11":
            original=receipts.get(c["receipt_from"])
            if original is None:
                rows.append({"id":c["id"],"expected":False,"status":"blocked_no_actual_prior_receipt"})
                continue
            tampered=copy.deepcopy(original)
            tampered["answer"]=not original["answer"] if type(original["answer"])is bool else True
            response,_=rpc.call({"op":"verify-question","request":main_cases[c["receipt_from"]]["request"],"receipt":tampered},
                                case=c["id"],phase="adverse")
            rows.append({"id":c["id"],"expected":not response.get("ok"),"status":"rejected" if not response.get("ok") else "unexpected_accept"})
        elif c["id"]=="C12":
            base=main_cases[c["bound_recovery_case"]]
            oversized=copy.deepcopy(base["request"]);oversized["question"]="x"*(MAX_LINE+8192)
            result,_=rpc.call({"op":"question","request":oversized},case=c["id"],phase="oversize")
            overtoken=copy.deepcopy(base["request"]);overtoken["question"]=" ".join(["word"]*17)
            result2,_=rpc.call({"op":"question","request":overtoken},case=c["id"],phase="token-bound")
            recovered,_=rpc.call({"op":"question","request":base["request"]},case=c["id"],phase="recover")
            passed=(not result.get("ok") and not result2.get("ok") and recovered.get("ok") and recovered.get("result")==receipts.get(base["id"]))
            rows.append({"id":c["id"],"expected":bool(passed),"status":"reject_and_recover" if passed else "transport_control_failed"})
    return rows


def remove_completed_disposable_graph(db,out,name):
    graph=db.parent
    require(graph.name=="graph" and graph==out/name/"graph" and not graph.is_symlink() and graph.parent.parent==out,
            "refuse unsafe disposable graph cleanup")
    manifest=graph_files(graph)
    shutil.rmtree(graph)
    require(not graph.exists(),"completed disposable graph cleanup did not finish")
    return {"branch":name,"removed_only_private_disposable_graph":True,"nonlock_files":len(manifest),
            "physical_manifest_sha256_before_removal":sha(manifest)}


def adverse_branches(binary,db,out,fixture,counter,main_receipts):
    rows=[];branches={};cleanup=[]
    future_parents={c["from_branch"] for c in fixture["controls"] if "from_branch" in c}
    for c in fixture["controls"]:
        if c["branch"]=="main":continue
        name=c["branch"];branch=out/name;branch.mkdir()
        from_db=branches[c["from_branch"]] if "from_branch" in c else db
        clone=clone_graph(from_db,branch/"graph")
        branches[name]=clone
        setup=setup_branch(binary,clone,branch,c["setup"],c["id"])
        # Exact prior ambiguity model disagreement is replayed with legacy
        # route on the recreated branch, without supplying any hint to A10.
        if c["id"]=="C5":
            rpc=RPC(binary,clone,branch,"LEGACY-AMBIGUITY","serve")
            try:
                old=rpc.ok(fixture["ambiguity_prior_legacy"]["request"],case=c["id"])
                require(old==fixture["ambiguity_prior_legacy"]["response"]["result"],"recreated prior genuine ambiguity receipt differs")
            finally:rpc.close()
        if c["id"]=="C6":
            require(setup[-1]["status"]=="contradictory_or_no_surviving_program","actual teacher conflict not established")
        if c["id"]=="C4":
            require(setup[-1]["activation"] is None and setup[-1]["event_count"]==0,"never activated root accidentally acquired authority")
        if c["id"] in ("C7","C9"):
            prior=fixture["ambiguous_scope_prior_legacy"] if c["id"]=="C7" else fixture["missing_coverage_prior_legacy"]
            rpc=RPC(binary,clone,branch,"LEGACY-ADVERSE","serve")
            try:require(rpc.ok(prior["request"],case=c["id"])==prior["response"]["result"],"prior adverse fixture replay differs")
            finally:rpc.close()
        before,export,book=physical_checkpoint(binary,clone,out)
        write_json(branch/"BOOK-PIN.json",export)
        rpc=RPC(binary,clone,branch,"RPC-RECORDS","question-serve",counter)
        try:
            row,receipt=evaluate(rpc,c,book,"adverse")
            if c["id"]=="C1":
                prior=next(x for x in fixture["prior_cases"] if x["id"]==c["stale_verify"])
                original=main_receipts.get(prior["id"])
                if original is not None:
                    r,_=rpc.call({"op":"verify-question","request":prior["request"],"receipt":original},
                                 case=c["id"],phase="stale-receipt")
                    row["stale_receipt_refused"]=not r.get("ok")
                else:
                    row["stale_receipt_refused"]=False
                row["expected"] &= row["stale_receipt_refused"]
            if receipt is not None and not receipt.get("compact_refusal"):
                probes={x["root_key"]:x["probe"] for x in receipt.get("probes",[])}
                if set(probes)!=set(record_roots(book)):
                    row["expected"]=False
                    probes={}
                if c["id"]=="C5" and "a9y-factor:a9y-ambiguity-factor" in probes:
                    probe=probes["a9y-factor:a9y-ambiguity-factor"]
                    polarities={x["answer"] for x in probe["rows"]}
                    row["actual_competing_model_polarities"]=sorted(polarities,key=lambda x:(x is None,str(x)))
                    row["actual_competing_raw_rows"]=len(probe["rows"])
                    row["expected"] &= polarities=={False,True} and len(probe["rows"])==8
                if c["id"]=="C3" and probes:
                    point=probes["a9y-factor:a9y-ambiguity-factor"]
                    source=probes["a9x-event:a9y-ambiguity-source-no-leave"]
                    row["stale_point_policy_dispositions"]=[point["disposition"],source["disposition"]]
                    row["expected"] &= point["disposition"]==source["disposition"]=="excluded"
                if c["id"]=="C4" and probes:
                    never=probes["a9x-event:a10-never-activated-point-root"]
                    row["never_activated_root_disposition"]=never["disposition"]
                    row["never_activated_reason"]=never["reason"]
                    row["expected"] &= never["disposition"]=="excluded" and never["reason"]=="verified_never_activated_inquiry" and not never["rows"]
                if c["id"]=="C1" and probes:
                    row["relevant_y_disposition"]=probes["a9y-factor:a9y-actual-factor"]["disposition"]
                    row["expected"] &= row["relevant_y_disposition"]=="stale"
                if c["id"]=="C2" and probes:
                    row["relevant_z_disposition"]=probes["a9z-interval:a9z-actual-interval"]["disposition"]
                    row["expected"] &= row["relevant_z_disposition"]=="stale"
                if c["id"]=="C6" and probes:
                    z=probes["a9z-interval:a9z-actual-interval"]
                    row["actual_contradictory_reason"]=z["reason"]
                    row["expected"] &= z["reason"]=="contradictory_active_evidence"
                if c["id"]=="C7" and probes:
                    scope_set={(s.get("interval_id"),s.get("start"),s.get("end"))for s in receipt["scope_inventory"] if s.get("kind")=="interval"}
                    row["actual_ambiguous_intervals"]=sorted(scope_set)
                    row["expected"] &= scope_set=={("window-scope",10,20),("second-window",0,10)}
            row["service_peak_rss_kib"]=rpc.peak_kib
        finally:rpc.close()
        no_write=assert_unchanged(binary,clone,out,before,export)
        row["branch"]=name;row["read_only_check"]=no_write
        write_json(branch/"READ-ONLY-CHECK.json",no_write)
        rows.append(row)
        # Exact private Book and raw RPC logs are durable; remove only our
        # completed disposable graph family after the physical/logical check.
        # The ambiguity parent is retained until its stale child is cloned,
        # checked, and independently exported. Never delete the main base
        # or original clean learned graph family.
        if name not in future_parents:
            cleanup.append(remove_completed_disposable_graph(clone,out,name))
        if "from_branch" in c:
            parent=c["from_branch"]
            cleanup.append(remove_completed_disposable_graph(branches[parent],out,parent))
            future_parents.remove(parent)
    return rows,cleanup


def verify_freeze(a,fixture,graph_manifest):
    expected=json.loads(a.freeze.read_text())
    require(expected["binary_sha256"]==file_sha(a.binary),"actual candidate binary changed")
    require(expected["private_fixture_sha256"]==file_sha(a.fixture),"fixed private fixture changed")
    require(expected["clean_graph_manifest_sha256"]==file_sha(a.clean_graph_manifest),"clean graph manifest changed")
    require(expected["graph_physical"]==graph_manifest,"graph freeze mismatch")
    # Freeze utility also pins authored source and canonical overlay files.
    from freeze import source_files
    require(expected["source_files"]==source_files(),"candidate/source/mutator changed after freeze")
    require(fixture["schema"]=="a10-private-prospective-physical-regressions-v1","fixture schema")
    return expected


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("binary",type=Path);parser.add_argument("learned_db",type=Path);parser.add_argument("out",type=Path)
    parser.add_argument("--fixture",required=True,type=Path);parser.add_argument("--clean-graph-manifest",required=True,type=Path)
    parser.add_argument("--freeze",required=True,type=Path);parser.add_argument("--execute-frozen",action="store_true")
    a=parser.parse_args()
    require(a.execute_frozen,"no explicit prospectively frozen actual gate")
    binary,learned_db,out=(x.resolve() for x in (a.binary,a.learned_db,a.out));require(not out.exists(),"actual output exists")
    require(learned_db.name=="idea.grafeo" and learned_db.parent not in out.parents and learned_db.parent!=out,"must be a separate branch")
    graph_manifest=json.loads(a.clean_graph_manifest.read_text())
    require(graph_files(learned_db.parent)==graph_manifest,"clean original graph does not match exact prior learned state")
    fixture=json.loads(a.fixture.read_text());freeze=verify_freeze(a,fixture,graph_manifest)
    out.mkdir(parents=True);write_json(out/"FROZEN-ACTUAL.json",freeze)
    # Private selected archived requests/receipts are necessary for the independent
    # auditor but must never become public source or a public graph snapshot.
    shutil.copy2(a.fixture,out/"PRIVATE-FIXTURE.json")
    db=clone_graph(learned_db,out/"base-graph")
    main_out=out/"main";main_out.mkdir()
    partial=fixture["partial_reobserve"]
    setup=setup_branch(binary,db,main_out,[partial["request"]],"partial-reobserve")
    require(setup[0]==partial["response"]["result"],"exact prior partial A8 ledger reconstruction differs")
    old_before=prior_regression(binary,db,main_out,fixture,"BEFORE")
    before,export,book=physical_checkpoint(binary,db,out)
    require(export["roots"]==sorted(fixture["initial_policy_roots"]),"unexpected initial policy census; prospective gate cannot silently adapt")
    write_json(main_out/"BOOK-PIN.json",export)
    counter=Counter();rpc=RPC(binary,db,main_out,"RPC-RECORDS","question-serve",counter)
    warm=[];cold=[];receipts={};verify_results=[]
    try:
        # First scoped question is genuinely cold: no preliminary inventory
        # request warms the source catalog. Census compared immediately after.
        for i,c in enumerate(fixture["prior_cases"]):
            row,result=evaluate(rpc,c,book,"cold-first" if i==0 else "warm",c["expected_current_candidate_roots"])
            warm.append(row);receipts[c["id"]]=result
            if i==0:
                inv=rpc.ok({"op":"question-inventory"},case="census")
                require([x["root_key"]for x in inv["roots"]]==export["roots"] and inv["logical_sha256"]==book["logical_sha256"],
                        "actual dedicated complete census differs from private Book")
        for c in fixture["prior_cases"]:
            verify_results.append({"id":c["id"],"verified":verify_current(rpc,c,receipts[c["id"]])})
        rpc.close();rpc.open()
        for c in fixture["prior_cases"]:
            row,result=evaluate(rpc,c,book,"cold-replay",c["expected_current_candidate_roots"])
            cold.append({**row,"exact_receipt":result is not None and result==receipts[c["id"]]})
        main_controls=controls_on_main(rpc,fixture,book,receipts)
        peak=rpc.peak_kib
    finally:rpc.close()
    unchanged=assert_unchanged(binary,db,out,before,export)
    # Legacy after call also checks that no old endpoint behavior was changed.
    old_after=prior_regression(binary,db,main_out,fixture,"AFTER")
    require(graph_files(db.parent)==before,"legacy regression mutated graph unexpectedly")
    write_json(main_out/"READ-ONLY-CHECK.json",unchanged)
    # Every setup branch is isolated from this unchanged main probe generation.
    other,cleanup=adverse_branches(binary,db,out,fixture,counter,receipts)
    require(graph_files(learned_db.parent)==graph_manifest,"original clean learned graph changed")
    adverse=sorted(main_controls+other,key=lambda x:int(x["id"][1:]))
    require(len(adverse)==12,"adverse control denominator incomplete")
    warm_times=[r["elapsed_seconds"] for r in warm[1:]]
    p95=percentile(warm_times,.95)
    max_peak=max([peak]+[x.get("service_peak_rss_kib",0)for x in other])
    perf={"warm_scoped_requests":len(warm_times),"p95_warm_seconds":p95,"first_cold_seconds":warm[0]["elapsed_seconds"],
          "fresh_process_first_seconds":cold[0]["elapsed_seconds"],"max_measured_service_peak_rss_kib":max_peak,
          "measured_A10_requests":counter.n,"cap_requests":MAX_A10_REQUESTS}
    perf["passed"]=bool(p95 is not None and p95<=5 and max(warm[0]["elapsed_seconds"],cold[0]["elapsed_seconds"])<=30
                        and max_peak>0 and max_peak<=768*1024 and counter.n<=MAX_A10_REQUESTS)
    report={"schema":"a10-actual-scoped-question-gate-v1","actual_store":True,"new_corpus":False,"independent_human_test":False,
            "prior_fixture_sha256":file_sha(a.fixture),"candidate_freeze_sha256":file_sha(a.freeze),"main_no_write":unchanged,
            "prior_questions":warm,"prior_verified":verify_results,"cold_replay":cold,"legacy_before":old_before,"legacy_after":old_after,
            "adverse_controls":adverse,"performance":perf,"complete_root_inventory":export["roots"],
            "completed_disposable_graph_cleanup":cleanup,
            "original_clean_graph_unchanged":True,"separately_unproved":fixture["not_claimed"],
            "prior_gate_pass":all(x["expected"] for x in warm) and all(x["verified"] for x in verify_results)
                             and all(x["exact_receipt"] and x["expected"] for x in cold)
                             and all(x["exact"] for x in old_before+old_after),
            "adverse_gate_pass":all(x["expected"] for x in adverse),"performance_gate_pass":perf["passed"]}
    write_json(out/"SUMMARY.json",report)
    print(json.dumps({k:v for k,v in report.items()if k in ("schema","prior_gate_pass","adverse_gate_pass","performance_gate_pass","performance")},indent=2))


if __name__=="__main__":main()
