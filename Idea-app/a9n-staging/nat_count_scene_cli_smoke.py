"""Authored-only exact application count-scene smoke; no corpus/labels.
Run with root-pinned binary and fresh isolated snapshot clone, not canonical DB.
The --sentence argument must be a predeclared authored development probe;
if real prior withholds, record refusal rather than select or invent support.
"""
import argparse, hashlib, json, pathlib, subprocess, time

def raw(s):return hashlib.sha256(s.encode()).hexdigest()
def canon(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'))
def digest(x):return raw(canon(x))
def objects(members,totals,attrs=()):
 # Authored development only: use attested literal restrictor to construct
 # matching/nonmatching objects; NEVER inspect numeral or truth label.
 vals={a['kind']:a['value'] for a in attrs};shape=vals.get('shape','circle');color=vals.get('color','Yellow');other=next(x for x in ('circle','triangle','square') if x!=shape)
 return [[{'type':shape if i<m else other,'color':color,'size':10,'x_loc':i*10,'y_loc':0} for i in range(t)] for m,t in zip(members,totals)]
def ref(scene,attrs):
 u=[];m=[]
 for b,box in enumerate(scene):
  for i,obj in enumerate(box):
   ident=f'box-{b}-object-{i}';u.append(ident)
   if all(obj['type' if a['kind']=='shape' else 'color']==a['value'] for a in attrs):m.append(ident)
 return {'scope':'whole_scene','complete_ids':sorted(u),'members':sorted(m),'complete_membership':True}
def request(sentence,proposal,scene,suffix):
 c=proposal['candidates'][0] if proposal['status']=='syntax_candidates_require_attestation' and len(proposal['candidates'])==1 else {}
 cid=c.get('candidate_id','unresolved-a9n-authored-control');con=c.get('construction_id','unresolved-a9n-authored-construction')
 src={'source_id':'a9n-scene-cli-authored','source_kind':'authored_development_control','artifact_sha256':raw('a9n-scene-cli-authored-artifact'),'license_sha256':raw('a9n-scene-cli-authored-license'),'row_sha256':raw(f'a9n-scene-cli-authored-row-{suffix}'),'group_sha256':raw(f'a9n-scene-cli-authored-group-{suffix}'),'sentence_sha256':raw(sentence),'scene_sha256':digest(scene),'candidate_id':cid,'construction_id':con,'scope':'whole_scene','membership_contract':'nlvr_literal_shape_color_v1','complete_scene_attested':True,'whole_scene_scope_attested':True,'literal_membership_attested':True,'attestation_sha256':raw(f'a9n-scene-cli-authored-attestation-{suffix}')}
 return {'sentence':sentence,'candidate_id':cid,'structured_rep':scene,'source':src}
def audit_receipt(req,proposal,out):
 assert out['request_sha256']==digest(req) and out['source_sha256']==raw(req['sentence'])
 assert out['scene_sha256']==digest(req['structured_rep']) and out['source_lineage_sha256']==digest(req['source'])
 assert out['syntax_envelope_sha256']==digest(proposal) and out['candidate_id']==req['candidate_id']
 assert out['domain_receipt']['domain_sha256']==digest(out['domain_receipt']['domain'])
 core=dict(out);got=core.pop('receipt_id');assert got=='natcs-'+digest(core)
 for flag in ['label_seen','target_program_selected','numeral_interpreted','source_identity_independently_verified','source_completeness_independently_verified','human_scope_verified','human_membership_semantics_verified','human_semantics_acquired','world_commitment','measurement_written']: assert out[flag] is False
 if out['status']=='conditional_complete_count_world_verified':
  c=proposal['candidates'][0];assert out['syntax_projection_sha256']==digest(c['projection']);assert out['construction_id']==c['construction_id'];assert out['construction_symbol_sha256']==raw(c['construction_id']);assert out['opaque_symbol_sha256']==c['opaque_symbol_sha256'];assert out['independent_membership_replay']
 else:assert out['world'] is None and out['count'] is None and not out['independent_membership_replay']
def fp(path):return {str(p.relative_to(path.parent)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(path.parent.rglob('*')) if p.is_file() and p.relative_to(path.parent).parts[0].startswith(path.name.split('.')[0]+'.') and not p.name.endswith('.lock')}
def main():
 p=argparse.ArgumentParser();p.add_argument('binary',type=pathlib.Path);p.add_argument('db',type=pathlib.Path);p.add_argument('output',type=pathlib.Path);p.add_argument('--sentence',required=True);p.add_argument('--box-relative-sentence',required=True);a=p.parse_args();a.output.mkdir(exist_ok=False,parents=True);trace=[];begin=time.perf_counter()
 def call(op,*args,ok=True):
  cli=[str(a.binary.resolve()),str(a.db.resolve()),op];req=[]
  for i,x in enumerate(args):
   if isinstance(x,dict):
    path=a.output/f'request-{len(trace):03}-{i}.json';path.write_text(canon(x));cli.append(str(path.resolve()));req.append(x)
   else:cli.append(str(x));req.append(x)
  r=subprocess.run(cli,capture_output=True,text=True,timeout=120);out=json.loads(r.stdout) if r.returncode==0 else None;trace.append({'op':op,'request':req,'result':out,'exit':r.returncode,'stderr':r.stderr});assert (r.returncode==0)==ok,(op,r.stderr);return out
 before=call('snapshot-audit');physical=fp(a.db)
 candidate=call('nat-count-syntax-propose',a.sentence);attrs=candidate['candidates'][0]['projection']['restrictor_attributes'] if candidate['status']=='syntax_candidates_require_attestation' and len(candidate['candidates'])==1 else [];sc=objects([8,3,7],[8,8,8],attrs);r=request(a.sentence,candidate,sc,'24');out=call('nat-count-scene-project',r);audit_receipt(r,candidate,out)
 admitted=out['status']=='conditional_complete_count_world_verified'
 if admitted:
  c=candidate['candidates'][0];expected=ref(sc,c['projection']['restrictor_attributes']);assert out['world']==expected and out['count']==len(expected['members']);assert len(expected['complete_ids'])==24 and len(expected['members'])==18
 else:assert out['world'] is None and out['count'] is None
 verified=call('nat-count-scene-verify',r,out);assert verified['independent_membership_replay']==admitted
 changed=json.loads(canon(r));changed['source']['row_sha256']=raw('a9n-scene-cli-forged-row');call('nat-count-scene-verify',changed,out,ok=False)
 changed=json.loads(canon(r));changed['truth']=True;call('nat-count-scene-project',changed,ok=False)
 bad=call('nat-count-syntax-propose',a.box_relative_sentence);assert bad['status']!='syntax_candidates_require_attestation'
 rbox=request(a.box_relative_sentence,bad,objects([1,1,0],[4,4,4]),'scope');b=call('nat-count-scene-project',rbox);audit_receipt(rbox,bad,b);assert b['world'] is None and b['count'] is None;assert call('nat-count-scene-verify',rbox,b)['refusal_is_not_false']
 if admitted:
  changed=json.loads(canon(r));changed['source']['whole_scene_scope_attested']=False;x=call('nat-count-scene-project',changed);assert x['status']=='abstain_missing_complete_source_scope_membership_attestation'
  changed=json.loads(canon(r));changed['structured_rep'][0].append({'type':'circle','color':'Yellow','size':10,'x_loc':80,'y_loc':0});changed['source']['scene_sha256']=digest(changed['structured_rep']);x=call('nat-count-scene-project',changed);assert x['status']=='abstain_outside_complete_domain'
  # Deliberately invalid authored historical source declarations, never real rows.
  for suffix,counts,totals in [('impossible-empty',[1,0,1],[1,0,1]),('impossible-large',[8,3,7],[8,7,7])]:
   forged=request(a.sentence,candidate,objects(counts,totals,attrs),suffix);forged['source'].update({'source_kind':'caller_attested_grounded_count_observation','source_id':'cornell-nlvr-v1-train','artifact_sha256':'4232e234aa1a9765206c578e60b370230d9ec07517a2b0d8973acc0176c399e2','license_sha256':'2cf54308df8230bd3e9f61c479416445c4775f26dd751906a29f0de170a95adf'});x=call('nat-count-scene-project',forged);audit_receipt(forged,candidate,x);assert x['status']=='abstain_outside_observed_historical_source_bounds';assert call('nat-count-scene-verify',forged,x)['refusal_is_not_false']
  # Root-provided same-total/different-box authored distribution, full 12 objects.
  for i,counts in enumerate([[1,1,0],[2,0,0],[1,1,1],[2,1,0],[3,0,0],[3,2,0]]):
   sc=objects(counts,[4,4,4],attrs);g=request(a.sentence,candidate,sc,f'guard-{i+1}');x=call('nat-count-scene-project',g);audit_receipt(g,candidate,x);expected=ref(sc,candidate['candidates'][0]['projection']['restrictor_attributes']);assert x['world']==expected and x['count']==len(expected['members']);assert x['box_total_counts']==[4,4,4] and x['box_member_counts']==counts and x['count']==sum(counts)
 after=call('snapshot-audit');assert after==before and fp(a.db)==physical
 summary={'schema':'a9n-scene-authored-cli-smoke-v1','binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest(),'elapsed_seconds':time.perf_counter()-begin,'unique_syntax_candidate':candidate['status']=='syntax_candidates_require_attestation','admitted_complete_24_object_projection':admitted,'projection_status':out['status'],'independent_receipt_replay':True,'source_lineage_tamper_rejected':True,'unexpected_label_field_rejected':True,'explicit_box_scope_refused':True,'scope_guard_vectors_checked':6 if admitted else 0,'historical_source_impossible_bounds_refused':2 if admitted else 0,'physical_files_unchanged':len(physical),'logical_sha256':before['logical_sha256'],'source_graph_unchanged':True,'corpus_rows_read':0,'human_labels_seen':0}
 (a.output/'trace.json').write_text(json.dumps(trace,indent=2));(a.output/'summary.json').write_text(json.dumps(summary,indent=2));print(json.dumps(summary,indent=2))
if __name__=='__main__':main()
