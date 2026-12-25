#!/usr/bin/env python3
"""Authored controlled operational acquisition exclusively on restored reviewed v7h-public copy. Never use private or frozen evaluation graphs.
"""
import json,hashlib,pathlib,subprocess,sys
P=pathlib.Path
engine,db,out=map(P,sys.argv[1:]);assert not out.exists()
def files():return {str(p.relative_to(db.parent)):hashlib.sha256(p.read_bytes()).hexdigest()for p in db.parent.rglob('*')if p.is_file()and not p.name.endswith('.idea.lock')}
def audit():
 d=json.loads(subprocess.run([str(engine.resolve()),str(db.resolve()),'snapshot-audit'],check=True,capture_output=True,text=True).stdout)
 return {k:d[k] for k in ('records','logical_sha256','kinds')}
def session():return subprocess.Popen([str(engine.resolve()),str(db.resolve()),'serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,bufsize=1)
trace=[]
def call(p,op,**kw):
 q={'op':op,**kw};p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());trace.append({'request':q,'response':res});assert res['ok'],res;return res['result']
def close(p):p.stdin.close();assert p.wait(timeout=120)==0
def spec(symbol):return {'schema':'idea-a9j-procedural-spec-v1','operator_symbol':symbol,'closed_grammar_domain_attested':True,'operational_domain':'finite_complete_set_world_1_to_4_v1','grammar_version':'a9j-complete-two-literal-set-grammar-v1'}
def answer(profile,w):
 r=set(w['restrictor']);s=set(w['scope'])
 return len(r&s)>=2 and bool(r-s) if profile=='two_pass_and_failure' else bool(r&s) and bool(s-r)
profiles=[('a9j-public-comp-a','opaque-public-a','two_pass_and_failure'),('a9j-public-comp-b','opaque-public-b','both_overlap_and_external_scope')]
worlds=[
 {'universe':['unit-d','unit-a','unit-b','unit-c'],'restrictor':['unit-a','unit-b','unit-c'],'scope':['unit-a','unit-b','unit-d'],'complete_membership':True},
 {'universe':['unit-a','unit-b','unit-c'],'restrictor':['unit-a','unit-b'],'scope':['unit-a','unit-b'],'complete_membership':True},
 {'universe':['unit-a','unit-b'],'restrictor':[],'scope':['unit-a'],'complete_membership':True}]
before=audit();assert before['records']==2293 and before['logical_sha256']=='1aefcc740211fd7489ae0f8279f6055a538ef0234465ef5efe91fcd9dbba8181';p=session();learned=[]
try:
 for id,symbol,profile in profiles:
  res=call(p,'procedural-simulate',id=id,spec=spec(symbol),profile=profile);s=res['status']
  assert s['status']=='active' and s['active_policy']['candidate']['composite'] is True
  assert s['human_semantics_acquired'] is False
  learned.append({'id':id,'profile':profile,'measurements':s['event_count'],'candidate':s['active_policy']['candidate']})
finally:close(p)
after=audit();assert after['records']==before['records']+sum(x['measurements']+2 for x in learned)
pre=files();p=session();n=0
try:
 for id,_,profile in profiles:
  for w in worlds:
   r=call(p,'procedural-apply',id=id,world=w)
   assert r['answer'] is answer(profile,w) and r['status']=='conditional_bounded_operational_prediction'
   assert call(p,'procedural-verify',id=id,world=w,receipt=r)['verified'] is True
   n+=1
finally:close(p)
assert pre==files() and after==audit()
out.mkdir(parents=True)
summary={'classification':'authored controlled procedural development; no human semantics','programs':learned,'predictions_and_cold_receipts':n,'before':{k:before[k]for k in('records','logical_sha256')},'after':{k:after[k]for k in('records','logical_sha256')},'read_only_physical_unchanged':True}
(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');(out/'trace-private.json').write_text(json.dumps(trace,indent=2)+'\n')
print(json.dumps(summary,indent=2))
