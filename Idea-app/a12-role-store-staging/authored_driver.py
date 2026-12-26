"""Frozen synthetic-only driver, independent explicit tuple/event teacher.
Run only against disposable cloned Store after root candidate freeze.
"""
from itertools import permutations, product
from pathlib import Path
import copy, json, subprocess, sys
P=list(permutations("abc"))
def t(x):return {"sort":"entity","id":x}
def root(name,kinds):
 return {"id":name,"frame":[{"Slot":0},{"Literal":"vex"},{"Slot":1},{"Literal":"tow"},{"Slot":2}],"slot_sorts":["entity"]*3,"concepts":[{"id":f"opaque{i}","kind":k,"roles":[{"id":f"r{j}","sort":"entity"} for j in range(3)]} for i,k in enumerate(kinds)]}
def scene(name,domain,facts,events):
 return {"scope":{"ledger":f"authored-{name}","world":name,"extent":"extent","revision":0},"domains":[{"sort":"entity","members":list(domain),"complete":True}],"event_domains":events,"facts":facts}
def fact(key,truth):return {"key":key,"truth":truth,"complete_negative":not truth}
def direct(name,targets,slots="abc"):
 facts=[fact({"Direct":{"concept":f"opaque{i}","args":list(map(t,a))}},a==target) for i,target in enumerate(targets) for a in product("abc",repeat=3)]
 return {"id":name,"scene":scene(name,"abc",facts,[]),"slots":list(map(t,slots))}
def event(name,rows,slots="abc"):
 facts=[fact({"EventRole":{"concept":"opaque0","event":f"ev{i}","position":p,"member":t(x)}},x==a[p]) for i,a in enumerate(rows) for p in range(3) for x in "abc"]
 es=[{"concept":"opaque0","event_ids":[f"ev{i}" for i in range(len(rows))],"complete":True}]
 return {"id":name,"scene":scene(name,"abc",facts,es),"slots":list(map(t,slots))}
def cases():
 dpool=[direct(f"d{i}",[p,p]) for i,p in enumerate(P)]
 epool=[event(f"e{i}",[p]) for i,p in enumerate(P)]
 epool.append(event("e6",[tuple("aab"),tuple("bba")],slots="aba"))
 return [
 ("direct",root("direct",["Direct","Direct"]),dpool,[p==P[4] for p in P],[0,1,2,3,4],[4,10],
 [("positive",direct("dpos",[P[4],P[4]]),True),("negative",direct("dneg",[P[0],P[0]]),False),("raw_disagreement",direct("damb",[P[4],P[5]]),None)]),
 ("event",root("event",["Event"]),epool,[p==P[0] for p in P]+[False],[6,0],[0],
 [("positive",event("epos",[P[0]]),True),("pooled_only",event("eneg",[tuple("aab"),tuple("bba")],slots="aba"),False)])
 ]
def main():
 binary,db,out=map(Path,sys.argv[1:]);assert not out.exists();out.mkdir(parents=True)
 log=(out/"RPC-RECORDS.jsonl").open("w")
 def run(q,ok=True):
  # Fresh process on each command: genuine Store cold open/replay.
  p=subprocess.run([binary,db,"a12-role-serve"],input=json.dumps(q)+"\n",text=True,capture_output=True,timeout=180)
  assert p.returncode==0,(p.returncode,p.stderr)
  a=json.loads(p.stdout);log.write(json.dumps({"request":q,"reply":a},sort_keys=True)+"\n");log.flush()
  assert a["ok"]==ok,(q["op"],a.get("error"))
  return a.get("result")
 def gen():return run({"op":"generation"})["generation_sha256"]
 def call(op,id,payload=None,ok=True,g=None):
  return run({"op":op,"id":id,"generation_sha256":g if g is not None else gen(),"payload":payload},ok)
 totals=[]
 for name,r,pool,labels,order,survivors,queries in cases():
  before=gen();start=call("start",name,{"root":r,"pool":pool})
  assert start["generation_sha256"]!=before and start["writes"]==1
  assert start["payload"]["learning"]["status"]=="Learning"
  assert start["payload"]["learning"]["inventory"]["alternatives"]
  first=call("apply",name,queries[0][1]);assert first["payload"]["prediction"]["answer"] is None
  observed=[]
  for wanted in order:
   status=call("next",name);info=status["payload"]["next_experiment"];idx=info["index"];assert idx==wanted
   teacher={"id":f"m{len(observed)}","experiment":idx,"label":labels[idx],"scope":info["experiment"]["scene"]["scope"],"experiment_sha256":info["experiment_sha256"],"root_sha256":status["payload"]["root_sha256"],"supersedes":None,"authored_source":"independent_authored_fixture_teacher"}
   # Stale and forged scope pin refuse without any write.
   prev=gen();call("measure",name,teacher,False,g=before);assert gen()==prev
   bad=copy.deepcopy(teacher);bad["scope"]["revision"]+=1;call("measure",name,bad,False);assert gen()==prev
   got=call("measure",name,teacher);assert got["writes"]==1 and got["generation_sha256"]!=prev
   observed.append(teacher)
  final=call("status",name)["payload"]["learning"];assert final["status"]=="ReadyConditional" and final["survivors"]==survivors and final["next"] is None
  if name=="event":
   q=copy.deepcopy(queries[-1][1]);q["id"]="unknown";q["scene"]["facts"]=[f for f in q["scene"]["facts"] if f["truth"]];queries.append(("unknown",q,None))
   q=copy.deepcopy(queries[-2][1]);q["id"]="conflict";f=copy.deepcopy(q["scene"]["facts"][0]);f["truth"]=not f["truth"];f["complete_negative"]=not f["truth"];q["scene"]["facts"].append(f);queries.append(("conflict",q,None))
  for label,q,wanted in queries:
   prev=gen();result=call("apply",name,q);assert result["payload"]["prediction"]["answer"]==wanted and gen()==prev and result["writes"]==0 and not result["world_commitment"]
   assert len(result["payload"]["typed_model_checks"])==len(survivors)
   assert call("verify",name,{"query":q,"receipt":result})["status"]=="verified_exact_current_authored_receipt"
   tamper=copy.deepcopy(result);tamper["payload"]["typed_model_checks"].pop()
   call("verify",name,{"query":q,"receipt":tamper},False);assert gen()==prev
  # Corrections replace exact effective measurement and force fresh replay,
  # never leave old ReadyConditional authority after evidence changes.
  old=next(x for x in observed if x["label"]);correction=copy.deepcopy(old);correction.update(id="correction",supersedes=old["id"],label=False)
  correction_result=call("measure",name,correction);assert correction_result["payload"]["learning"]["status"]!="ReadyConditional"
  assert call("apply",name,queries[0][1])["payload"]["prediction"]["answer"] is None
  call("verify",name,{"query":queries[-1][1],"receipt":result},False)
  totals.append({"root":name,"active_order":order,"surviving_raw_models":survivors,"query_count":len(queries),"cold_exact_verification":True,"correction_revokes":True})
 (out/"SUMMARY.json").write_text(json.dumps({"schema":"a12-role-authored-driver-v1","roots":totals,"scope":"authored_fixture_only","world_commitment":False,"human_semantics_acquired":False},indent=2)+"\n")
if __name__=="__main__":main()
