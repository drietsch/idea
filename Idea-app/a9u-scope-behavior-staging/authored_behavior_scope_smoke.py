#!/usr/bin/env python3
"""Authored actual disposable scope behavior quotient controls, no new corpus."""
import pathlib,sys,argparse,datetime,time,json,itertools,collections
P=pathlib.Path
sys.path.insert(0,str(P(__file__).resolve().parents[1]/"a9t-scope-controller"))
from authored_scope_controller_smoke import Session,need,canon,h,save,filehash,source,add_scene,teach,request,TEACHER
SCOPES=["whole_existing","whole_visible","referenced_box_existing","referenced_box_visible","referenced_group_existing","referenced_group_visible"]

def independently_expected_domain():
    rows=set()
    for n in range(5):
        for cells in itertools.combinations_with_replacement(range(8),n):
            rows.add(tuple(cells.count(i) for i in range(8)))
    return sorted(rows)

def expected_count(c,scope):
    # Expand original cell multiplicities, then independently count objects
    # satisfying the candidate area and visibility predicates.
    objects=[(i>=4,i%4>=2,i%2==1) for i,n in enumerate(c) for _ in range(n)]
    return sum((True,v,b,b and v,g,g and v)[scope] for b,g,v in objects)

def response(c,program):
    n=expected_count(c,SCOPES.index(program["scope_candidate"]))
    ast=program["numeric"];op=ast["op"];k=ast.get("arg")
    if op=="count":return n
    truth={"const":set(range(5)) if k is True else set(),
           "eq":{k},"lt":{i for i in range(5) if i<k} if type(k) is int else set(),
           "le":{i for i in range(5) if i<=k} if type(k) is int else set(),
           "gt":{i for i in range(5) if i>k} if type(k) is int else set(),
           "ge":{i for i in range(5) if i>=k} if type(k) is int else set()}[op]
    return n in truth

def independent_check(proof,mode,n,k):
    ds=independently_expected_domain()
    need(proof["domain"]==[list(c) for c in ds] and len(ds)==495,"independent domain")
    need(proof["catalogue_program_count"]==n and proof["behavior_class_count"]==k,"exact catalogue denominators")
    domain_sha=h(canon(proof["domain"]));need(proof["domain_sha256"]==domain_sha,"domain digest")
    expected=collections.defaultdict(list);ids=set()
    # Check every raw program against its declared full signature and class ID.
    for p in proof["programs"]:
        pid=h(canon({"domain_version":proof["domain_version"],"program":p["program"]}))
        need(p["program_id"]=="a9u-program-"+pid and pid not in ids,"raw program identity")
        ids.add(pid)
        sig=[response(c,p["program"]) for c in ds]
        sig_sha=h(canon(sig));need(sig_sha==p["signature_sha256"],"independent signature")
        cid="a9u-class-"+h(canon({"domain_sha256":domain_sha,"signature":sig}))
        need(cid==p["class_id"],"class identity")
        expected[cid].append((p["program_id"],sig))
    actual={}
    for c in proof["classes"]:
        need(c["class_id"] not in actual,"duplicate class")
        actual[c["class_id"]]=c
    need(actual.keys()==expected.keys(),"all classes retained")
    for cid,members in expected.items():
        sig=members[0][1]
        need(all(m[1]==sig for m in members),"exact class equivalence")
        need(actual[cid]["signature"]==sig and actual[cid]["program_ids"]==sorted(m[0] for m in members),"complete class partition")
    sizes=sorted(len(c["program_ids"]) for c in proof["classes"])
    need(sizes==([1]*6 if mode=="count" else [1]*66+[6,6]),"class sizes")
    return n*len(ds)

def run(s,q):
    r=s.call("scope-behavior-controller-run",request=q)
    need(r["source_authentication_independently_verified"] is False and r["teacher_response_authenticity_authenticated"] is False and r["semantic_scope_resolved"] is False and r["human_semantics_acquired"] is False and r["graph_written"] is False,"claim boundary")
    need(r["allocation_unit"]=="exact_finite_behavior_class" and r["activation_unit"]=="original_raw_program","allocation vs activation")
    return r
def spec(training,pool,application=None):
    q=request(training,pool,application);q["mode"]="joint_bool";return q

def main():
    a=argparse.ArgumentParser();a.add_argument("--binary",required=True,type=P);a.add_argument("--binary-sha256",required=True);a.add_argument("--output",required=True,type=P);a.add_argument("--deadline-utc",required=True);a.add_argument("--root-authorized-authored-smoke",action="store_true");args=a.parse_args()
    need(args.root_authorized_authored_smoke,"root authorization required")
    b=args.binary.resolve();need(filehash(b)==args.binary_sha256,"wrong exact binary")
    d=datetime.datetime.fromisoformat(args.deadline_utc);need(d.tzinfo is not None,"timezone required")
    deadline=min(time.monotonic()+d.timestamp()-time.time(),time.monotonic()+300);need(time.monotonic()<deadline,"deadline closed")
    out=args.output.resolve();out.mkdir(parents=True,exist_ok=False);(out/"db").mkdir();db=out/"db"/"idea.grafeo"
    save(out/"START.json",{"classification":"authored actual conditional finite behavior quotient development; no independent corpus or human semantics","binary_sha256":args.binary_sha256,"driver_sha256":filehash(P(__file__))})
    sessions=[];start=time.monotonic();comparisons=0
    with (out/"RPC-EVIDENCE.jsonl").open("wb") as ev:
        try:
            s=Session(b,db,out,"first",deadline,ev);sessions.append(s)
            for mode,n,k in [("count",6,6),("joint_bool",78,68)]:
                proof=s.call("scope-behavior-catalog",mode=mode)
                comparisons+=independent_check(proof,mode,n,k)
                s.call("scope-behavior-catalog-verify",receipt=proof)
                bad=json.loads(json.dumps(proof));bad["classes"][0]["program_ids"].pop()
                s.call("scope-behavior-catalog-verify",expected_ok=False,receipt=bad)
            s.call("evidence-init",id=TEACHER);source(s,TEACHER,"teacher")
            z=add_scene(s,"quotient-zero",[],"zero-group")
            p=add_scene(s,"quotient-p",[(True,True,True)]*2,"p-group")
            q=add_scene(s,"quotient-q",[(True,True,True)]*2+[(True,True,False)],"q-group")
            teach(s,z,True,"quotient-zero",mode="joint_bool")
            a=spec([z],[p,q]);before=s.call("evidence-view",id=TEACHER);r=run(s,a)
            need(len(r["remaining_programs"])==30 and r["remaining_behavior_class_count"]==25 and not r["policy_ready"],"surviving raw/class partition")
            need([x["scene"]["counts"] for x in r["pool"]]==[[2,2,2,2,2,2],[3,2,3,2,3,2]],"source count vectors")
            need([x["raw_program_worst_case_elimination"] for x in r["pool"]]==[12,15] and [x["worst_case_elimination"] for x in r["pool"]]==[12,10],"counterexample allocations")
            expected=[{True:(18,13),False:(12,12)},{True:(15,10),False:(15,15)}]
            for i,bucket in enumerate(r["pool"]):
                got={x["answer"]:(x["programs"],x["behavior_classes"]) for x in bucket["partitions"]}
                need(got==expected[i],"exact response buckets")
            need(r["next"]["pool_index"]==0 and run(s,spec([z],[q,p]))["next"]["pool_index"]==1,"class-count selection independent of pool order")
            need(s.call("evidence-view",id=TEACHER)==before,"read-only graph")
            s.call("scope-behavior-controller-verify",request=a,receipt=r)
            bad=json.loads(json.dumps(r));bad["pool"][0]["worst_case_elimination"]=15
            s.call("scope-behavior-controller-verify",expected_ok=False,request=a,receipt=bad)
            s.close()
            s=Session(b,db,out,"cold",deadline,ev);sessions.append(s)
            need(run(s,a)==r,"exact cold receipt")
            s.call("scope-behavior-controller-verify",request=a,receipt=r)
            # All count values true for all six selectors leaves constant-true
            # one extensional class with six original scopes. No activation.
            scenes=[z]
            for n in range(1,5):
                x=add_scene(s,"constant-"+str(n),[(True,True,True)]*n,"const-"+str(n))
                teach(s,x,True,"constant-"+str(n),mode="joint_bool");scenes.append(x)
            s.call("scope-behavior-controller-verify",expected_ok=False,request=a,receipt=r)
            c=run(s,spec(scenes,[]))
            need(c["remaining_behavior_class_count"]==1 and len(c["remaining_program_ids"])==6 and not c["policy_ready"] and c["status"]=="abstain_behavior_identified_but_raw_scope_underdetermined","extensional class not unique scope")
            # Same vector but opposite teacher labels, distinct source groups.
            x=add_scene(s,"conflict-one",[(True,False,True)],"cx")
            y=add_scene(s,"conflict-two",[(True,False,True)],"cy")
            teach(s,x,True,"conflict-one",mode="joint_bool");teach(s,y,False,"conflict-two",mode="joint_bool")
            c=run(s,spec([x,y],[]));need(c["same_cell_vector_conflict"] and not c["policy_ready"],"same-vector conflict refusal")
            unknown=add_scene(s,"unknown-case",[(True,True,True)],"unknown")
            c=run(s,spec([unknown],[]));need(c["status"]=="abstain_unresolved_or_conflicting_teacher_response" and len(c["remaining_program_ids"])==78,"unknown group preserved")
            s.close()
        finally:
            for x in sessions:
                if x.p.poll() is None:x.abort()
    save(out/"SUMMARY.json",{"status":"pass","classification":"authored actual disposable source/teacher packet replay only","calls":sum(s.calls for s in sessions),"independent_python_program_vector_checks":comparisons,
      "domain_count":495,"count_programs":6,"count_classes":6,"joint_programs":78,"joint_classes":68,
      "counterexample_raw_elimination":[12,15],"counterexample_behavior_elimination":[12,10],
      "seconds":time.monotonic()-start,"binary_sha256":args.binary_sha256,"cold_exact_receipt":True,"one_behavior_class_never_activates_raw_scope":True,"human_semantics_acquired":False,"source_authentication_independently_verified":False})
if __name__=="__main__":main()
