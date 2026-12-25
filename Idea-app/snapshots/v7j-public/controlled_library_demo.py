#!/usr/bin/env python3
"""Actual promotion and typed wrapper replay exclusively on the v7h-public-derived authored procedural graph copy."""
import json,hashlib,pathlib,subprocess,sys
P=pathlib.Path
engine,db,out=map(P,sys.argv[1:]);assert not out.exists()
def files():return {str(p.relative_to(db.parent)):hashlib.sha256(p.read_bytes()).hexdigest()for p in db.parent.rglob('*')if p.is_file()and not p.name.endswith('.idea.lock')}
def audit():
 d=json.loads(subprocess.run([str(engine.resolve()),str(db.resolve()),'snapshot-audit'],check=True,capture_output=True,text=True).stdout)
 return {k:d[k] for k in ('records','logical_sha256','kinds')}
def session():return subprocess.Popen([str(engine.resolve()),str(db.resolve()),'serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,bufsize=1)
trace=[]
def call(p,op,ok=True,**kw):
 q={'op':op,**kw};p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());trace.append({'request':q,'response':res});assert res['ok']==ok,(op,res.get('error'));return res.get('result')
def close(p):p.stdin.close();assert p.wait(timeout=120)==0
sources=['a9j-public-comp-a','a9j-public-comp-b']
worlds=[
 {'universe':['unit-d','unit-a','unit-b','unit-c'],'restrictor':['unit-c','unit-b'],'scope':['unit-a','unit-c'],'complete_membership':True},
 {'universe':['unit-a','unit-b'],'restrictor':[],'scope':['unit-a'],'complete_membership':True},
 {'universe':['unit-a','unit-b','unit-c'],'restrictor':['unit-a','unit-b'],'scope':['unit-a','unit-b'],'complete_membership':True}]
outside={'universe':['guard-a','guard-b','guard-c','guard-d','guard-e'],'restrictor':['guard-a','guard-b'],'scope':['guard-a'],'complete_membership':True}
before=audit();assert before['records']==2293+15+2+14+2, before
p=session();defs=[]
try:
 disc=call(p,'procedure-discover',inquiry_ids=sources)
 assert disc['status']=='repeated_exact_typed_subtrees' and len(disc['candidates'])>0
 eligible=[x for x in disc['candidates'] if x['typed_expression']['op']=='cardinality' and x['typed_expression']['set']['op']=='intersection']
 assert eligible, 'actual canonical programs did not expose shared Nat cardinality(intersection)'
 c=eligible[0];assert c['distinct_inquiries']>=2 and c['distinct_behaviors']>=2 and c['signature']['return_type']=='nat'
 call(p,'procedure-promote',ok=False,request={'inquiry_ids':sources,'candidate_id':'pc-'+'0'*64})
 root=call(p,'procedure-promote',request={'inquiry_ids':sources,'candidate_id':c['candidate_id']});rid=root['procedure_id']
 assert root['current_valid'] is True and root['kind']=='promoted' and root['substitution_proof']['worlds_checked']==340
 assert root['search_benefit_claimed'] is False
 assert call(p,'procedure-promote',request={'inquiry_ids':sources,'candidate_id':c['candidate_id']})==root
 first=call(p,'procedure-compose',request={'expression':{'op':'greater_than','left':{'op':'ref','id':rid},'right':{'op':'constant','value':0}}});fid=first['procedure_id']
 assert first['signature']['return_type']=='bool' and first['compact_nodes']<first['expanded_nodes'] and first['dependency_depth']>=1
 second=call(p,'procedure-compose',request={'expression':{'op':'not','arg':{'op':'ref','id':fid}}});sid=second['procedure_id']
 assert second['signature']['return_type']=='bool' and second['compact_nodes']<second['expanded_nodes'] and second['dependency_depth']>=2
 assert len(second['transitive_dependencies'])==2
 call(p,'procedure-compose',ok=False,request={'expression':{'op':'cardinality','set':{'op':'ref','id':rid}}})
 call(p,'procedure-compose',ok=False,request={'expression':{'op':'ref','id':'proc-'+'0'*64}})
 defs=[root,first,second]
finally:close(p)
after=audit();assert after['records']==before['records']+3 and after['kinds']['IdeaReusableProcedureDefinition']==3
pre=files();p=session();receipts=[];tests=0;outside_tests=0
try:
 for i,d in enumerate(defs):
  id=d['procedure_id'];assert call(p,'procedure-status',id=id)==d
  for w in worlds:
   k=len(set(w['restrictor'])&set(w['scope']));expected=[{'type':'nat','value':k},{'type':'bool','value':k>0},{'type':'bool','value':k==0}][i]
   r=call(p,'procedure-apply',id=id,world=w)
   assert r['status']=='conditional_bounded_procedure_result' and r['result']==expected and r['search_benefit_claimed'] is False
   assert call(p,'procedure-verify',id=id,world=w,receipt=r)['verified'] is True
   receipts.append({'id':id,'world':w,'receipt':r});tests+=1
  r=call(p,'procedure-apply',id=id,world=outside)
  assert r['status']=='abstain_outside_verified_finite_domain' and r['result'] is None
  assert call(p,'procedure-verify',id=id,world=outside,receipt=r)['verified'] is True
  outside_tests+=1
finally:close(p)
assert pre==files() and audit()==after
out.mkdir(parents=True)
summary={'classification':'authored development structural promotion/reuse, not measured search benefit or human meaning',
 'source_inquiries':sources,'discovered_candidate_count':len(disc['candidates']),
 'promoted':root,'wrapper':first,'transitive_wrapper':second,'actual_cold_typed_results':tests,
 'outside_domain_abstentions_and_receipts':outside_tests,'negative_controls':3,'read_only_physical_unchanged':True,
 'before':{k:before[k]for k in('records','logical_sha256')},'after':{k:after[k]for k in('records','logical_sha256')}}
(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');(out/'trace-private.json').write_text(json.dumps(trace,indent=2)+'\n');(out/'old-receipts-private.json').write_text(json.dumps(receipts,indent=2)+'\n')
print(json.dumps({'candidate_count':len(disc['candidates']),'definitions':[(d['kind'],d['signature']['return_type'],d['compact_nodes'],d['expanded_nodes'],d['dependency_depth'])for d in defs],'actual_cold_typed_results':tests,'outside_domain_abstentions':outside_tests,'graph_after':summary['after']},indent=2))
