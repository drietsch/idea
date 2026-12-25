#!/usr/bin/env python3
"""Actual append-only source-policy challenge in a separate disposable copy."""
import json,hashlib,pathlib,subprocess,sys
P=pathlib.Path
engine,db,canonical_summary,old_receipts,out=map(P,sys.argv[1:]);assert not out.exists()
s=json.load(canonical_summary.open());old=json.load(old_receipts.open())
defs=[s['promoted'],s['wrapper'],s['transitive_wrapper']]
ids=[d['procedure_id']for d in defs]
source=s['source_inquiries'][0]
def files():return {str(p.relative_to(db.parent)):hashlib.sha256(p.read_bytes()).hexdigest()for p in db.parent.rglob('*')if p.is_file()and not p.name.endswith('.idea.lock')}
def audit():
 d=json.loads(subprocess.run([str(engine.resolve()),str(db.resolve()),'snapshot-audit'],check=True,capture_output=True,text=True).stdout)
 return {k:d[k]for k in('records','logical_sha256')}
def session():return subprocess.Popen([str(engine.resolve()),str(db.resolve()),'serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,bufsize=1)
trace=[]
def call(p,op,ok=True,**kw):
 q={'op':op,**kw};p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());trace.append({'request':q,'response':r});assert r['ok']==ok,(op,r.get('error'));return r.get('result')
def close(p):p.stdin.close();assert p.wait(timeout=120)==0
before=audit();p=session()
try:
 h=call(p,'procedural-history',id=source)
 m=next(x for x in h['measurements']if not x['superseded']and x['truth']is not None)
 world=m['world'];original=m['truth']
 changed=call(p,'procedural-challenge',id=source,feedback={'world':world,'truth':None,'source':{'kind':'caller_attested','measurement_id':'a9l-stale-unknown','complete_world_attested':True}})
 assert changed['active_policy']is None
 stale=[]
 for id in ids:
  v=call(p,'procedure-status',id=id);assert v['current_valid'] is False and v['status']=='stale_source_or_dependency'
  r=call(p,'procedure-apply',id=id,world=world);assert r['status']=='abstain_stale_source_or_dependency' and r['result']is None
  q=next(x for x in old if x['id']==id)
  call(p,'procedure-verify',ok=False,id=id,world=q['world'],receipt=q['receipt'])
  stale.append(v)
 call(p,'procedure-compose',ok=False,request={'expression':{'op':'ref','id':ids[0]}})
 # Explicitly supersede the authored unknown challenge, reacquire current
 # source policy, and prove that old library definitions do not silently revive.
 updated=call(p,'procedural-history',id=source)
 key=next(x['observation_key']for x in updated['measurements']if x['measurement_id']=='a9l-stale-unknown')
 call(p,'procedural-challenge',id=source,feedback={'world':world,'truth':original,'source':{'kind':'caller_attested','measurement_id':'a9l-stale-correction','complete_world_attested':True},'supersedes':key})
 a=call(p,'procedural-activate',id=source);assert a['status']=='active'
 for id in ids:assert call(p,'procedure-status',id=id)['current_valid'] is False
 d=call(p,'procedure-discover',inquiry_ids=s['source_inquiries'])
 c=next(x for x in d['candidates']if x['typed_expression']==defs[0]['expanded_ast'])
 fresh=call(p,'procedure-promote',request={'inquiry_ids':s['source_inquiries'],'candidate_id':c['candidate_id']})
 assert fresh['current_valid'] is True and fresh['procedure_id']!=ids[0]
finally:close(p)
after=audit();pre=files();p=session()
try:
 for id in ids:assert call(p,'procedure-status',id=id)['current_valid'] is False
 assert call(p,'procedure-status',id=fresh['procedure_id'])==fresh
finally:close(p)
assert pre==files() and after==audit()
out.mkdir(parents=True);summary={'classification':'authored disposable source-version invalidation control','prior_definition_count':3,'transitive_stale_count':3,'stale_receipt_rejections':3,'stale_compose_rejection':True,'source_reactivation_does_not_revive_old_definitions':True,'explicit_repromotion_new_id':fresh['procedure_id'],'fresh_status':fresh,'before':before,'after':after,'cold_read_only_unchanged':True}
(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');(out/'trace-private.json').write_text(json.dumps(trace,indent=2)+'\n');print(json.dumps({k:v for k,v in summary.items()if k!='fresh_status'},indent=2))
