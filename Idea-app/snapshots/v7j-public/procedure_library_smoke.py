#!/usr/bin/env python3
"""Read-only helper functions used by independent public library provenance replay.

Promote exact shared Set/Nat subtrees from two existing current independently
replayed A9j inquiries; compose a two-level typed wrapper; independently
replay compact references and expanded values on all 340 finite worlds.
Then challenge/correct one source, verify transitive staleness and cold replay.
"""
import argparse,hashlib,json,pathlib,subprocess,time

IDS=["a9j-public-comp-a","a9j-public-comp-b"]
def compact(x):return json.dumps(x,ensure_ascii=False,separators=(",",":"))
def digest(x):return hashlib.sha256(compact(x).encode()).hexdigest()
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def w4():
    return {"universe":["lib-d","lib-b","lib-a","lib-c"],"restrictor":["lib-b","lib-a"],"scope":["lib-a"],"complete_membership":True}
def w5():return dict(w4(),universe=w4()["universe"]+["lib-e"])
def variable(v):return {"op":"variable","var":v}
def ref(i):return {"op":"ref","id":i}
def cardinality(s):return {"op":"cardinality","set":s}
def difference(a,b):return {"op":"difference","left":a,"right":b}
def gt(a,n):return {"op":"greater_than","left":a,"right":{"op":"constant","value":n}}
def p_expr(set_id):return gt(cardinality({"op":"union","left":ref(set_id),"right":difference(variable("restrictor"),variable("scope"))}),1)
def q_expr(p_id):return {"op":"and","left":ref(p_id),"right":{"op":"not","arg":gt(cardinality(difference(variable("universe"),variable("restrictor"))),2)}}
def pool():
    result=[]
    for n in range(1,5):
        u=[f"j{i}" for i in range(n)]
        for code in range(4**n):
            k=code;r=[];s=[]
            for x in u:
                bits=k%4;k//=4
                if bits&1:r.append(x)
                if bits&2:s.append(x)
            w={"universe":u,"restrictor":r,"scope":s,"complete_membership":True}
            result.append({"id":"astworld-"+digest(w)[:32],"world":w})
    return result
def typed(v):
    if isinstance(v,bool):return {"type":"bool","value":v}
    if isinstance(v,int):return {"type":"nat","value":v}
    if isinstance(v,set):return {"type":"set","members":sorted(v)}
    raise ValueError("unexpected typed value")
def ordered(e):
    op=e["op"]
    if op=="variable":
        assert set(e)=={"op","var"} and e["var"] in ("universe","restrictor","scope")
        return {"op":op,"var":e["var"]}
    if op=="constant":
        assert set(e)=={"op","value"} and e["value"] in (0,1,2)
        return {"op":op,"value":e["value"]}
    if op=="ref":
        assert set(e)=={"op","id"};return {"op":op,"id":e["id"]}
    if op=="cardinality":
        assert set(e)=={"op","set"};return {"op":op,"set":ordered(e["set"])}
    if op=="not":
        assert set(e)=={"op","arg"};return {"op":op,"arg":ordered(e["arg"])}
    assert op in ("intersection","union","difference","equal","greater_than","and","or") and set(e)=={"op","left","right"}
    return {"op":op,"left":ordered(e["left"]),"right":ordered(e["right"])}
def evaluate(e,w,refs):
    """Direct Python typed evaluation returns value and actual visited nodes."""
    op=e["op"]
    if op=="variable":return set(w[e["var"]]),1
    if op=="constant":return e["value"],1
    if op=="ref":
        v,n=evaluate(refs[e["id"]],w,refs);return v,n+1
    if op=="cardinality":
        a,n=evaluate(e["set"],w,refs);assert isinstance(a,set);return len(a),n+1
    if op=="not":
        a,n=evaluate(e["arg"],w,refs);assert isinstance(a,bool);return not a,n+1
    a,n=evaluate(e["left"],w,refs);b,m=evaluate(e["right"],w,refs)
    if op in ("intersection","union","difference"):
        assert isinstance(a,set) and isinstance(b,set)
        v={"intersection":a&b,"union":a|b,"difference":a-b}[op]
    elif op in ("equal","greater_than"):
        assert type(a)==type(b)==int;v=a==b if op=="equal" else a>b
    else:
        assert op in ("and","or") and type(a)==type(b)==bool;v=a and b if op=="and" else a or b
    return v,1+n+m
def replay(s,definitions,p):
    compact_ast=ordered(s["compact_ast"]);expanded_ast=ordered(s["expanded_ast"])
    proof=s["substitution_proof"]
    assert digest(compact_ast)==proof["compact_ast_sha256"] and digest(expanded_ast)==proof["expanded_ast_sha256"]
    assert s["domain"]["experiment_pool_sha256"]==digest(p) and proof["experiment_pool_sha256"]==digest(p)
    refs={k:v["compact_ast"] for k,v in definitions.items()}
    vals=[];direct=independent=0
    for item in p:
        w=item["world"]
        a,n=evaluate(compact_ast,w,refs);b,m=evaluate(expanded_ast,w,{})
        assert typed(a)==typed(b);vals.append(typed(a));direct+=n;independent+=m
    assert digest(vals)==proof["finite_result_values_sha256"]
    assert direct==proof["direct_eval_steps"] and independent==proof["independent_eval_steps"]
    assert proof["worlds_checked"]==340 and proof["independent_substitution_checked"]
    assert not proof["unbounded_equivalence_claimed"] and not proof["search_benefit_claimed"]
    return vals
def find_candidate(d,ty,op):
    return next(c for c in d["candidates"] if c["signature"]["return_type"]==ty and c["exact_source_subtree"]["op"]==op and
                (c["exact_source_subtree"]["set"]["op"]=="intersection" if op=="cardinality" else
                 c["exact_source_subtree"]["left"]=="restrictor" and c["exact_source_subtree"]["right"]=="scope"))
def caller(mid):return {"kind":"caller_attested","measurement_id":mid,"complete_world_attested":True}
def audit(b,db):
    r=json.loads(subprocess.run([str(b),str(db),"snapshot-audit"],check=True,capture_output=True,text=True).stdout)
    return {"records":r["records"],"logical_sha256":r["logical_sha256"],"physical_sha256":sha(db),"kinds":r["kinds"]}
def delta(a,b):
    return {k:b["kinds"].get(k,0)-a["kinds"].get(k,0) for k in set(a["kinds"])|set(b["kinds"]) if b["kinds"].get(k,0)!=a["kinds"].get(k,0)}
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
