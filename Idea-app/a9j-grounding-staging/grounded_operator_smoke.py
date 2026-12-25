#!/usr/bin/env python3
"""Authored bounded development only; never use frozen evaluation graphs."""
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
 sentence='Every dog is an animal.'
 try:
  p=session()
  proposed=api('grounded-operator-propose',sentence=sentence)
  assert proposed['status']=='syntactic_candidates_require_attestation' and proposed['candidates']
  assert proposed['selected_candidate'] is None and proposed['semantic_family_selected'] is False
  assert 'canonical_formula' not in json.dumps(proposed) and 'operator_contract' not in json.dumps(proposed)
  # This is explicit selection by the authored development harness; the
  # application itself never automatically selects a reading.
  c=proposed['candidates'][0];cid=c['construction_id'];candidate=c['candidate_id'];m=c['projection']['span_map']
  assert m['operator']['surface']=='Every' and m['restrictor_head']['surface']=='dog' and m['predicate_head']['surface']=='animal'
  for k in ('operator','restrictor_head','predicate_head','copula'):
   sp=m[k];assert sentence.encode()[sp['start_byte']:sp['end_byte']].decode()==sp['surface']
  withheld=api('grounded-operator-propose',sentence='Every poet is not a builder.')
  assert withheld['status'].startswith('abstain') and not withheld['candidates']
  def req(measure,truth,source='root-authored-a',world=None,supersedes=None,persist=True):
   r={'sentence':sentence,'candidate_id':candidate,
      'world':world or {'universe':['unit-b','unit-a'],'restrictor':['unit-a'],'scope':['unit-a'],'complete_membership':True},
      'judgment':truth,'attestation':{'source_id':source,'measurement_id':measure,
        'source_kind':'authored_development_control','interpretation_attested':True,
        'exact_raw_construction_attested':True,'restrictor_scope_membership_attested':True,'complete_world_attested':True},
      'persist_attested_evidence':persist}
   if supersedes is not None:r['supersedes_measurement_id']=supersedes
   return r
  r1=req('authored-1',True)
  prep=api('grounded-operator-prepare',request=r1)
  assert prep['human_semantics_acquired'] is False and prep['judgment_truth_verified'] is False
  assert api('grounded-operator-verify',request=r1,receipt=prep)['status']=='verified_exact_projection_and_attestation_replay'
  forged=json.loads(json.dumps(prep));forged['evidence']['judgment']=False
  api('grounded-operator-verify',ok=False,request=r1,receipt=forged)
  bad=req('authored-bad',True);bad['candidate_id']='goc-'+'a'*64;api('grounded-operator-prepare',ok=False,request=bad)
  bad=req('authored-unpermitted',True,persist=False);api('grounded-operator-record',ok=False,request=bad)
  bad=req('authored-bad-source',True);bad['attestation']['source_kind']='controlled_simulator';api('grounded-operator-prepare',ok=False,request=bad)
  bad=req('authored-incomplete',True);bad['world']['complete_membership']=False;api('grounded-operator-prepare',ok=False,request=bad)
  recorded=api('grounded-operator-record',request=r1)
  assert recorded['status']=='caller_attested_evidence_recorded' and recorded['raw_text_persisted'] is False
  assert api('grounded-operator-record',request=r1)==recorded
  assert api('grounded-operator-verify',request=r1,receipt=recorded)['persisted_record_replayed'] is True
  r2=req('authored-2',False,source='root-authored-b')
  api('grounded-operator-record',request=r2)
  status=api('grounded-operator-status',id=cid);assert status['status']=='conflicting_declared_judgments_no_binding' and len(status['potential_conflicts'])==1
  bad=req('wrong-correction',True,source='root-authored-a',supersedes='authored-2');api('grounded-operator-record',ok=False,request=bad)
  r3=req('authored-3',True,source='root-authored-b',supersedes='authored-2')
  corrected=api('grounded-operator-record',request=r3)
  r4=req('authored-4',None,source='root-authored-c',world={'universe':['unit-z','unit-y'],'restrictor':[],'scope':['unit-y'],'complete_membership':True})
  api('grounded-operator-record',request=r4)
  status=api('grounded-operator-status',id=cid)
  assert status['record_count']==4 and status['active_record_count']==3 and status['potential_conflicts']==[]
  assert status['declared_non_development_judgment_count']==0 and status['binding_activated'] is False
  assert sentence not in json.dumps(status)
  close(p);p=None
  after=audit(binary,db);assert after['records']==before['records']+5
  assert after['kinds']['IdeaGroundedOperatorConstruction']==1 and after['kinds']['IdeaGroundedOperatorEvidence']==4
  pre=files(db);p=session()
  assert api('grounded-operator-status',id=cid)==status
  assert api('grounded-operator-verify',request=r1,receipt=recorded)['persisted_record_replayed'] is True
  assert api('grounded-operator-verify',request=r3,receipt=corrected)['persisted_record_replayed'] is True
  close(p);p=None
  assert pre==files(db) and after==audit(binary,db)
  summary={'classification':'authored development control only; no human semantics','proposals':len(proposed['candidates']),
     'source_span_checks':4,'unsupported_negation_withheld':True,'negative_control_checks':6,
     'committed_records':5,'historical_judgments':4,'active_judgments':3,'conflict_and_correction':True,
     'cold_exact_replays':2,'raw_sentence_not_in_stored_history':True,'read_only_physical_unchanged':True,
     'before':{k:before[k]for k in ('records','logical_sha256')},'after':{k:after[k]for k in ('records','logical_sha256')}}
  (out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps(summary,indent=2))
 finally:
  if p is not None:
   try:close(p)
   except:p.kill()
  (out/'trace-private.json').write_text(json.dumps(trace,ensure_ascii=False,indent=2)+'\n')
if __name__=='__main__':main()
