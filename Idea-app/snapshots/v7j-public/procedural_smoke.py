#!/usr/bin/env python3
"""Read-only helper functions used by independent public procedural provenance replay.

A single opaque composed controller, direct independent Python AST replay
over the declared 340-world operational domain, concrete counterexample,
current/cold receipts, and immutable challenge/correction. No corpus, held-out
rows, frozen evaluation graph or human-language semantics.
"""
import argparse,hashlib,json,pathlib,subprocess,time

ID="a9j-dev-composed"
PROFILE="two_pass_and_failure"
SPEC={"schema":"idea-a9j-procedural-spec-v1","operator_symbol":"opaque-composed-shift",
      "closed_grammar_domain_attested":True,"operational_domain":"finite_complete_set_world_1_to_4_v1",
      "grammar_version":"a9j-complete-two-literal-set-grammar-v1"}
def world(r,s):
    return {"universe":["probe-d","probe-b","probe-a","probe-c"],"restrictor":r,"scope":s,"complete_membership":True}
WORLDS=[
    world(["probe-c","probe-b","probe-a"],["probe-b","probe-a"]),
    world(["probe-c","probe-b","probe-a"],["probe-a"]),
    world([],["probe-d"]),
    world(["probe-d","probe-a","probe-b","probe-c"],["probe-d","probe-a","probe-b","probe-c"]),
]
def compact(x):return json.dumps(x,ensure_ascii=False,separators=(",",":"))
def digest(x):return hashlib.sha256(compact(x).encode()).hexdigest()
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def oracle(w):
    flags=[x in w["scope"] for x in w["restrictor"]]
    return flags.count(True)>=2 and flags.count(False)>0
def world_pool():
    p=[]
    for n in range(1,5):
        u=[f"j{i}" for i in range(n)]
        for code in range(4**n):
            k=code;r=[];s=[]
            for x in u:
                bits=k%4;k//=4
                if bits&1:r.append(x)
                if bits&2:s.append(x)
            p.append({"universe":u,"restrictor":r,"scope":s,"complete_membership":True})
    return p
def set_eval(e,w):
    op=e["op"]
    if op=="variable":
        assert set(e)=={"op","var"} and e["var"] in ("universe","restrictor","scope")
        return set(w[e["var"]]),{"op":op,"var":e["var"]},1,1
    assert set(e)=={"op","left","right"} and op in ("union","intersection","difference")
    a,b=e["left"],e["right"];variables=("universe","restrictor","scope")
    assert a!=b and a in variables and b in variables
    x,y=set(w[a]),set(w[b])
    return {"union":x|y,"intersection":x&y,"difference":x-y}[op],{"op":op,"left":a,"right":b},3,2
def nat_eval(e,w):
    op=e["op"]
    if op=="constant":
        assert set(e)=={"op","value"} and e["value"] in (0,1,2)
        return e["value"],{"op":op,"value":e["value"]},1,1
    assert op=="cardinality" and set(e)=={"op","set"}
    x,es,n,d=set_eval(e["set"],w)
    return len(x),{"op":op,"set":es},n+1,d+1
def atom_eval(e,w):
    op=e["op"];assert op in ("equal","greater_than") and set(e)=={"op","left","right"}
    a,aa,n,dep=nat_eval(e["left"],w);b,bb,m,deep=nat_eval(e["right"],w)
    assert aa!=bb and not (aa["op"]==bb["op"]=="constant")
    return (a==b if op=="equal" else a>b),{"op":op,"left":aa,"right":bb},1+n+m,1+max(dep,deep)
def literal_eval(e,w):
    op=e["op"];assert op in ("atom","not") and set(e)=={"op","atom"}
    a,aa,n,d=atom_eval(e["atom"],w);neg=op=="not"
    return not a if neg else a,{"op":op,"atom":aa},n+neg,d+neg
def ast_eval(p,w):
    op=p["op"]
    if op=="literal":
        assert set(p)=={"op","literal"}
        a,aa,n,d=literal_eval(p["literal"],w)
        return a,{"op":op,"literal":aa},n,d
    assert op in ("and","or") and set(p)=={"op","left","right"}
    a,aa,n,d=literal_eval(p["left"],w);b,bb,m,e=literal_eval(p["right"],w)
    assert aa!=bb
    return (a and b if op=="and" else a or b),{"op":op,"left":aa,"right":bb},1+n+m,1+max(d,e)
def verify_behavior(d):
    p=d["representative_ast"];words=[0]*6;checks=0
    for i,w in enumerate(world_pool()):
        t,canonical,n,depth=ast_eval(p,w)
        assert n==d["nodes"] and depth==d["depth"] and n<=21 and depth<=6
        assert digest(canonical)==d["representative_ast_sha256"]
        if t:words[i//64]|=1<<(i%64)
        checks+=1
    h=digest("".join(f"{n:016x}" for n in words))
    assert h==d["finite_behavior_sha256"] and d["behavior_id"]=="b-"+h
    return checks
def caller(mid):return {"kind":"caller_attested","measurement_id":mid,"complete_world_attested":True}
def challenge(w,t,mid,supersedes=None):
    return {"world":w,"truth":t,"source":caller(mid),"supersedes":supersedes}
def audit(binary,db):
    a=json.loads(subprocess.run([str(binary),str(db),"snapshot-audit"],check=True,capture_output=True,text=True).stdout)
    return {"records":a["records"],"logical_sha256":a["logical_sha256"],"physical_sha256":sha(db),"kinds":a["kinds"]}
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
        if self.proc.poll() is None:self.proc.stdin.close();assert self.proc.wait()==0
    def abort(self):
        if self.proc.poll() is None:self.proc.kill();self.proc.wait()
def measurement(history,mid):
    return next(x for x in history["measurements"] if x["measurement_id"]==mid)
