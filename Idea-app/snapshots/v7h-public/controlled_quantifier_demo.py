#!/usr/bin/env python3
"""Authored controlled operational acquisition, not English gold or a world fact.
Run only on a fresh intended working graph copy; never a frozen evaluation DB."""
import hashlib,json,pathlib,subprocess,sys
P=pathlib.Path
engine,db,out=map(P,sys.argv[1:]);assert not out.exists()
spec=lambda name: {'schema':'idea-a9h-quantifier-spec-v1','operator_symbol':name,'closed_hypothesis_domain_attested':True,'operational_domain':'finite_complete_set_world_v1'}
profiles=[('a9h-opaque-a','operator-a','all_pass','forall_restrictor_implies_scope'),('a9h-opaque-b','operator-b','any_pass','exists_restrictor_and_scope'),('a9h-opaque-c','operator-c','no_overlap','no_intersection'),('a9h-opaque-d','operator-d','has_failed_member','exists_restrictor_and_not_scope')]
worlds=[
 {'universe':['a','b'],'restrictor':['a','b'],'scope':['a'],'complete_membership':True},
 {'universe':['a','b'],'restrictor':[],'scope':['a'],'complete_membership':True},
 {'universe':['a','b'],'restrictor':['a'],'scope':['a'],'complete_membership':False}
]
def call(proc,op,**kw):
 proc.stdin.write(json.dumps({'op':op,**kw},ensure_ascii=False)+'\n');proc.stdin.flush()
 raw=proc.stdout.readline();assert raw
 r=json.loads(raw);assert r['ok'],r
 return r['result']
def session():return subprocess.Popen([str(engine.resolve()),str(db.resolve()),'serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def close(proc):
 proc.stdin.close();assert proc.wait(timeout=120)==0
p=session();history=[]
try:
 for id,symbol,profile,family in profiles:
  r=call(p,'quantifier-simulate',id=id,spec=spec(symbol),profile=profile)
  s=r['status'];assert s['status']=='active' and s['survivor_count']==1,(id,s)
  assert s['human_semantics_acquired'] is False and s['world_commitment'] is False
  assert s['surviving_programs']==[family],(id,s['surviving_programs'],family)
  history.append({'id':id,'profile':profile,'result':r})
finally:close(p)
# Fresh process, exact same persisted graph. All subsequent requests read-only.
def digest_files():
 return {str(f.relative_to(db.parent)):hashlib.sha256(f.read_bytes()).hexdigest() for f in db.parent.rglob('*') if f.is_file() and not f.name.endswith('.idea.lock')}
before=digest_files();p=session();pred=[]
expected=[[False,True,None],[True,False,None],[False,True,None],[True,False,None]]
try:
 for (id,symbol,profile,family),es in zip(profiles,expected):
  s=call(p,'quantifier-status',id=id);assert s['status']=='active'
  for w,e in zip(worlds,es):
   r=call(p,'quantifier-apply',id=id,world=w)
   assert r['answer'] is e and r['world_commitment'] is False,(id,r,e)
   v=call(p,'quantifier-verify',id=id,world=w,receipt=r)
   assert v['verified'] is True and v['answer'] is e
   if e is None:assert r['status']=='abstain_incomplete_membership'
   else:assert r['status']=='conditional_operational_prediction'
   pred.append({'id':id,'world':w,'apply':r,'verification':v})
finally:close(p)
after=digest_files();assert before==after,'read-only physical graph changed'
out.write_text(json.dumps({'classification':'authored controlled operational development, not acquired human-language reference','simulations':history,'cold_predictions':pred,'physical_unchanged_during_replay':True},indent=2)+'\n')
print(json.dumps({'active_programs':len(history),'cold_predictions_and_replays':len(pred),'physical_readonly':True}))
