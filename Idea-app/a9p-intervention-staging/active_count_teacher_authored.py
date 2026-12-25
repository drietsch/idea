#!/usr/bin/env python3
"""Authored development loop only. No human annotations, corpus, or independent targets.
The fictional teacher equality at 7 deliberately does not define the English numeral in the syntax carrier.
Actual Rust planner chooses additional counts. At most five measurements, no retry.
"""
import argparse,hashlib,json,pathlib,subprocess
P=pathlib.Path
canon=lambda x:json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False).encode()
raw=lambda x:hashlib.sha256(x.encode() if isinstance(x,str) else x).hexdigest()
jd=lambda x:raw(canon(x))
class Runtime:
 def __init__(self,b,db,out):self.bin=str(b.resolve());self.db=str(db.resolve());self.out=out;self.i=0;out.mkdir(parents=True,exist_ok=False)
 def call(self,op,**kw):
  self.i+=1;p=self.out/f'{self.i:03}-{op}.json';req={'op':op,**kw};p.with_suffix('.request.json').write_bytes(canon(req));r=subprocess.run([self.bin,self.db,'serve'],input=canon(req)+b'\n',capture_output=True,timeout=240);assert r.returncode==0 and len(r.stdout.splitlines())==1,(op,'transport failure');d=json.loads(r.stdout);p.write_bytes(canon(d));assert d['ok'],(op,d.get('error'));return d['result']
 def audit(self):return json.loads(subprocess.check_output([self.bin,self.db,'snapshot-audit'],timeout=60))
def teacher(n):return n==7 # Explicit synthetic fixture, not a human annotation or English spelling map.
def run(b,db,out):
 rt=Runtime(b,db,out);before=rt.audit();sentence='There are two blue circles.'; inquiry='a9p-fictional-intervention-inquiry-v1';syntax=rt.call('nat-count-syntax-propose',sentence=sentence);assert syntax['status']=='syntax_candidates_require_attestation' and len(syntax['candidates'])==1;c=syntax['candidates'][0]
 domain=raw('a9p-fictional-count-domain-0-24');root=rt.call('nat-count-start',id=inquiry,spec={'opaque_symbol':'a9p-fictional-opaque-binding-not-English','max_count':24,'scope':'whole_scene','declared_domain_receipt_sha256':domain,'persist_inquiry':True});assert root['remaining_count']==73
 records=[];requested=set();current=7;witness=raw('a9p-authored-first-count-7-design-not-human-semantics');reasons=[]
 for step in range(5):
  assert current not in requested;requested.add(current);req={'sentence':sentence,'candidate_id':c['candidate_id'],'construction_id':c['construction_id'],'scope':'whole_scene','requested_count':current,'seed_sha256':raw(f'a9p-fictional-seed-v1-{step}'),'count_witness_sha256':witness}
  g=rt.call('nat-count-intervention-generate',request=req);assert g['status']=='authored_count_intervention_ready_for_separate_teacher' and len(g['variants'])==3 and g['synthetic_presentation_groups']==1 and g['teacher_label_inferred']==False and g['measurement_written']==False
  replay=rt.call('nat-count-intervention-verify',request=req,receipt=g);assert replay['measurement_written']==False and replay['human_semantics_acquired']==False
  v=g['variants'][0];p=v['projection_receipt'];s=v['projection_request']['source'];assert p['count']==current and p['label_seen']==False and p['world']['complete_membership']==True and p['independent_membership_replay']==True
  teacher_receipt={'schema':'a9p-declared-fictional-teacher-v1','classification':'synthetic authored control only; not human semantics','opaque_binding':'a9p-fictional-opaque-binding-not-English','input_count':current,'truth':teacher(current),'generator_receipt_id':g['intervention_id'],'projection_receipt_sha256':jd(p),'group_sha256':s['group_sha256']};(out/f'{step:02}-separate-synthetic-teacher.json').write_bytes(canon(teacher_receipt))
  source={k:s[k] for k in ('source_id','source_kind','artifact_sha256','license_sha256','row_sha256','group_sha256','scene_sha256')};source.update(projection_sha256=jd(p),annotation_sha256=jd(teacher_receipt),complete_world_attested=True,interpretation_attested=True)
  feedback={'measurement_id':f'a9p-authored-measurement-{step}','world':p['world'],'truth':teacher(current),'source':source,'persist_measurement':True};state=rt.call('nat-count-observe',id=inquiry,request=feedback);assert state['measurement_count']==step+1 and state['human_semantics_acquired']==False;records.append({'count':current,'remaining':state['remaining_count'],'status':state['status'],'synthetic_groups':1})
  # The entire currently available authored pool is empty: no unmeasured scene exists yet.
  avail={'mode':'authored_conditional','acquisition_groups':[],'reserve_groups':[]};f=rt.call('nat-count-feasibility',id=inquiry,request=avail);vr=rt.call('nat-count-feasibility-verify',id=inquiry,request=avail,receipt=f);assert vr['status']=='verified_exact_read_only_count_feasibility_certificate' and f['remaining_behavior_count']==state['remaining_count'] and f['measurement_written']==False and vr['reserve_counts_consulted']==False
  if state['status']=='ready_for_activation':break
  w=f['selected_missing_count_witness']
  if w is not None:
   assert w['independent_ast_witness_verified'] and w['agrees_on_every_permitted_count'] and w['missing_count'] not in requested;current=w['missing_count'];witness=w['witness_sha256'];reasons.append({'count':current,'reason':'runtime missing count witness','certificate_sha256':f['certificate_sha256'],'witness_sha256':witness})
  elif state['remaining_count']==1 and 0 not in requested:
   current=0;witness=raw('a9p-explicit-zero-support-gate-not-label');reasons.append({'count':0,'reason':'explicit zero-support gate, no missing pair','certificate_sha256':f['certificate_sha256']})
  else:raise RuntimeError('teacher fixture underdetermined: no further certified count')
 else:raise RuntimeError('authored measurement budget exhausted; no activation')
 assert state['remaining_count']==1 and state['known_true'] and state['known_false'] and state['known_zero'];active=rt.call('nat-count-activate',id=inquiry);assert active['status']=='active_finite_count_program' and active['human_semantics_acquired']==False
 for n in range(25):
  world={'scope':'whole_scene','complete_ids':[f'x{i:02}' for i in range(24)],'members':[f'x{i:02}' for i in range(n)],'complete_membership':True};result=rt.call('nat-count-apply',id=inquiry,world=world);assert result['status']=='conditional_finite_count_prediction' and result['answer']==teacher(n) and result['human_semantics_acquired']==False;v=rt.call('nat-count-verify',id=inquiry,world=world,receipt=result);assert v['status']=='verified_exact_current_finite_count_receipt'
 after=rt.audit();cold=rt.call('nat-count-status',id=inquiry);assert cold==active;after2=rt.audit();assert after==after2
 report={'schema':'a9p-active-count-authored-v1','classification':'authored synthetic fixture, not human or heldout English evaluation','records':records,'runtime_missing_count_requests':reasons,'verified_complete_domain_predictions':25,'cold_exact':True,'graph_records_before':before['records'],'graph_records_after':after['records'],'graph_logical_after':after['logical_sha256'],'human_semantics_acquired':False,'human_labels_seen':False,'separate_synthetic_teacher':True};(out/'SUMMARY.json').write_bytes(canon(report));print(json.dumps(report))
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('binary',type=P);p.add_argument('db',type=P);p.add_argument('out',type=P);a=p.parse_args();run(a.binary,a.db,a.out)
