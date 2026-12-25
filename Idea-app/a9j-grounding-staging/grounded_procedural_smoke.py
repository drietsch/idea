#!/usr/bin/env python3
"""Actual closed-loop source-backed development test; no human judgments."""
import argparse,hashlib,json,pathlib,subprocess
P=pathlib.Path
def hash_file(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def files(db):return {str(p.relative_to(db.parent)):hash_file(p) for p in db.parent.rglob('*') if p.is_file() and not p.name.endswith('.idea.lock')}
def audit(binary,db):
 d=json.loads(subprocess.run([str(binary),str(db),'snapshot-audit'],check=True,capture_output=True,text=True).stdout)
 return {k:d[k] for k in ('records','logical_sha256','kinds')}
def main():
 a=argparse.ArgumentParser(description=__doc__);a.add_argument('--binary',type=P,required=True);a.add_argument('--db',type=P,required=True);a.add_argument('--out',type=P,required=True);a=a.parse_args()
 binary=a.binary.resolve();db=a.db.resolve();out=a.out;out.mkdir(parents=True,exist_ok=False)
 before=audit(binary,db);trace=[];p=None
 def session():return subprocess.Popen([str(binary),str(db),'serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,bufsize=1)
 def close(p):
  p.stdin.close();assert p.wait(timeout=120)==0
 def api(op,ok=True,**kw):
  q={'op':op,**kw};p.stdin.write(json.dumps(q,ensure_ascii=False)+'\n');p.stdin.flush();line=p.stdout.readline();assert line
  r=json.loads(line);trace.append({'request':q,'response':r});assert r['ok']==ok,(op,r.get('error'))
  return r.get('result')
 text='Every dog is an animal.'
 def toy_controller(w):
  # Independent imperative authored controller; no learner AST, candidate
  # semantics, or provided formula consulted.
  for x in w['restrictor']:
   if x not in w['scope']:return False
  return True
 def label(measure,w,truth,source='root-grounded-development',supersedes=None):
  r={'sentence':text,'candidate_id':candidate,'world':w,'judgment':truth,
     'attestation':{'source_id':source,'measurement_id':measure,'source_kind':'authored_development_control',
         'interpretation_attested':True,'exact_raw_construction_attested':True,'restrictor_scope_membership_attested':True,
         'complete_world_attested':True},'persist_attested_evidence':True}
  if supersedes is not None:r['supersedes_measurement_id']=supersedes
  return r
 def app(w,mode='controlled_development'):
  return {'sentence':text,'candidate_id':candidate,'world':w,'interpretation_attested':True,
          'restrictor_scope_membership_attested':True,'complete_world_attested':True,'mode':mode}
 try:
  p=session()
  proposed=api('grounded-operator-propose',sentence=text)
  assert proposed['status']=='syntactic_candidates_require_attestation' and proposed['candidates']
  c=proposed['candidates'][0];cid=c['construction_id'];candidate=c['candidate_id']
  assert proposed['selected_candidate'] is None and 'canonical_formula' not in json.dumps(proposed)
  start={'sentence':text,'candidate_id':candidate,'closed_grammar_domain_attested':True,'persist_construction':True}
  state=api('grounded-procedural-start',request=start)
  assert state['status']=='inquiry_no_active_operational_program' and state['active_operational_program'] is False
  observations=[]
  for i in range(1,65):
   nxt=api('grounded-procedural-next',id=cid)['operational_next']
   s=nxt.get('selection')
   if s is None:
    assert nxt['status'] in ('ready_for_activation','active'),nxt['status'];break
   exp=s['experiment'];w=exp['world'];truth=toy_controller(w);req=label('gdev-%02d'%i,w,truth)
   if i==1:
    api('grounded-procedural-observe',ok=False,id=cid,experiment_id='wrong-experiment',request=req)
   state=api('grounded-procedural-observe',id=cid,experiment_id=exp['id'],request=req)
   assert state['operational_history_exactly_grounded'] is True and not state['unlinked_operational_measurements']
   observations.append((req,exp['id']))
   print('grounded development experiment',i,'linked',flush=True)
  else:raise AssertionError('operational active learner did not terminate within authored budget')
  assert observations
  state=api('grounded-procedural-activate',id=cid)
  assert state['status']=='conditional_development_binding_only' and state['human_semantics_acquired'] is False
  assert state['active_authored_development_judgments']==len(observations)
  tests=[
   {'universe':['unit-d','unit-a','unit-b','unit-c'],'restrictor':['unit-c','unit-b'],'scope':['unit-a','unit-c'],'complete_membership':True},
   {'universe':['unit-a','unit-b'],'restrictor':[],'scope':['unit-a'],'complete_membership':True},
   {'universe':['unit-a','unit-b'],'restrictor':['unit-a','unit-b'],'scope':['unit-a','unit-b'],'complete_membership':True}
  ];receipts=[]
  for w in tests:
   request=app(w);r=api('grounded-procedural-apply',request=request)
   assert r['status']=='conditional_development_prediction' and r['answer'] is toy_controller(w) and r['human_semantics_acquired'] is False
   v=api('grounded-procedural-verify',request=request,receipt=r);assert v['operational_verification']['verified'] is True
   receipts.append((request,r))
  withheld=api('grounded-procedural-apply',request=app(tests[0],'caller_attested_scoped'))
  assert withheld['status']=='abstain_unverified_binding' and withheld['answer'] is None
  # Contradict a recorded authored observation and then explicitly correct
  # the contradictory judgment; old receipts must not silently remain current.
  w=observations[0][0]['world'];truth=toy_controller(w)
  challenge=label('gdev-challenge',w,not truth)
  c=api('grounded-procedural-challenge',id=cid,request=challenge)
  assert c['status']=='withheld_unlinked_or_conflicting_evidence' and c['potential_judgment_conflicts']>0
  withheld=api('grounded-procedural-apply',request=app(tests[0]))
  assert withheld['answer'] is None
  api('grounded-procedural-verify',ok=False,request=receipts[0][0],receipt=receipts[0][1])
  correction=label('gdev-correction',w,truth,supersedes='gdev-challenge')
  c=api('grounded-procedural-challenge',id=cid,request=correction)
  assert c['operational_history_exactly_grounded'] is True
  final=api('grounded-procedural-activate',id=cid)
  assert final['status']=='conditional_development_binding_only' and final['human_semantics_acquired'] is False
  latest=api('grounded-procedural-apply',request=app(tests[0]))
  assert latest['answer'] is toy_controller(tests[0])
  api('grounded-procedural-verify',ok=False,request=receipts[0][0],receipt=receipts[0][1])
  close(p);p=None
  after=audit(binary,db);assert after['records']>before['records']
  pre=files(db);p=session()
  assert api('grounded-procedural-status',id=cid)==final
  assert api('grounded-procedural-verify',request=app(tests[0]),receipt=latest)['operational_verification']['verified'] is True
  close(p);p=None
  assert pre==files(db) and after==audit(binary,db)
  summary={'classification':'authored finite operator development; no independently observed human semantics','opaque_program_id':cid,
     'active_experiments':len(observations),'exactly_linked_grounded_measurements':len(observations)+2,'initial_application_checks':len(tests),
     'development_only_mode_enforced':True,'wrong_experiment_rejected':True,'challenge_correction_and_stale_receipt':True,
     'cold_exact_replay':True,'read_only_physical_unchanged':True,
     'before':{k:before[k]for k in ('records','logical_sha256')},'after':{k:after[k]for k in ('records','logical_sha256')}}
  (out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps(summary,indent=2),flush=True)
 finally:
  if p is not None:
   try:close(p)
   except:p.kill()
  (out/'trace-private.json').write_text(json.dumps(trace,ensure_ascii=False,indent=2)+'\n')
if __name__=='__main__':main()
