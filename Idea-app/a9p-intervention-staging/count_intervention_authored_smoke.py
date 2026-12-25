"""Read-only authored exact binary smoke for A9p intervention generation.
Never reads corpus, source labels, human bank or A9k population. Use disposable
registered-prior clone. Existing authored probe deliberately unused as number.
"""
import argparse, copy, hashlib, json, pathlib, subprocess, time
SCHEMA='idea-a9p-count-intervention-v1'
SENTENCE='There are two blue circles.'
BOX_RELATIVE='There are two blue circles in each box.'
COUNTS=[0,7,24]
SEED='a9p-cli-authored-seed-primary'
SEED_OTHER='a9p-cli-authored-seed-alternate'

def raw(s):return hashlib.sha256(s.encode()).hexdigest()
def canon(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'))
def digest(x):return raw(canon(x))
def fp(path):return {str(p.relative_to(path.parent)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(path.parent.rglob('*')) if p.is_file() and p.relative_to(path.parent).parts[0].startswith(path.name.split('.')[0]+'.') and not p.name.endswith('.lock')}
def request(proposal,n,seed=SEED,sentence=SENTENCE,scope='whole_scene'):
 c=proposal['candidates'][0] if proposal['status']=='syntax_candidates_require_attestation' and len(proposal['candidates'])==1 else {}
 return {'sentence':sentence,'candidate_id':c.get('candidate_id','natc-'+raw('a9p-cli-authored-unresolved-candidate')),'construction_id':c.get('construction_id','natc-scope-'+raw('a9p-cli-authored-unresolved-construction')),'scope':scope,'requested_count':n,'seed_sha256':raw(seed),'count_witness_sha256':raw(f'a9p-cli-authored-explicit-count-witness-{n}')}
def reconstruct(scene,filter_):
 assert len(scene)==3;u=[];m=[];totals=[];counts=[];offsets=set()
 for b,box in enumerate(scene):
  assert 1<=len(box)<=8;coords=set();totals.append(len(box));count=0
  for i,obj in enumerate(box):
   assert set(obj)=={'type','color','size','x_loc','y_loc'};x,y,s=obj['x_loc'],obj['y_loc'],obj['size'];offsets.add(x%34)
   assert obj['type'] in ('circle','square','triangle') and obj['color'] in ('Black','Yellow','#0099ff') and s in (10,20,30) and 0<=x<=100-s and 0<=y<=100-s and (x,y) not in coords;coords.add((x,y))
   for prior in box[:i]:assert x>=prior['x_loc']+prior['size'] or prior['x_loc']>=x+s or y>=prior['y_loc']+prior['size'] or prior['y_loc']>=y+s
   oid=f'box-{b}-object-{i}';u.append(oid)
   if obj['type']==filter_['shape'] and (filter_['color'] is None or obj['color']==filter_['color']):m.append(oid);count+=1
  counts.append(count)
 assert len(offsets)==1 and len(u)==len(set(u)) and len(u)<=24 and set(m)<=set(u)
 return {'world':{'scope':'whole_scene','complete_ids':sorted(u),'members':sorted(m),'complete_membership':True},'box_total_counts':totals,'box_member_counts':counts,'nonmember_count':len(u)-len(m),'coordinates_in_bounds':True,'nonoverlapping_bounding_boxes':True},next(iter(offsets))
def audit(req,proposal,out):
 assert out['schema']==SCHEMA and out['request_sha256']==digest(req) and out['source_sha256']==raw(req['sentence']) and out['requested_count']==req['requested_count']
 core=dict(out);got=core.pop('intervention_id');assert got=='a9p-intervention-'+digest(core)
 for flag in ['count_witness_independently_verified','count_witness_selected_here','teacher_judgment_acquired','teacher_label_inferred','target_program_selected','numeral_interpreted','human_semantics_acquired','human_source_authenticated','world_commitment','measurement_written','graph_written']:assert out[flag] is False
 assert out['seed_sha256']==req['seed_sha256'] and out['count_witness_sha256']==req['count_witness_sha256'] and out['generator_domain_sha256']==digest(out['generator_domain'])==out['synthetic_source_artifact_sha256']
 if out['status']!='authored_count_intervention_ready_for_separate_teacher':assert out['variants']==[] and out['distinct_scene_variants']==0 and out['teacher_judgment_required'] is False;return
 assert out['syntax_envelope_sha256']==digest(proposal) and out['independent_mathematical_membership_checked'] and out['distinct_scene_variants']==3 and out['synthetic_presentation_groups']==1 and out['independent_human_groups']==0 and out['variants_are_correlated_one_group'] and out['teacher_judgment_required'] is True
 candidate=proposal['candidates'][0];attrs={x['kind']:x['value'] for x in candidate['projection']['restrictor_attributes']};f={'shape':attrs['shape'],'color':attrs.get('color')};assert out['filter']==f
 group='a9p-group-'+digest([SCHEMA,req['construction_id'],req['scope'],req['requested_count']]);assert out['presentation_group_id']==group
 seen=set();offsets=set();witness=digest([SCHEMA,req['count_witness_sha256'],req['construction_id'],req['scope'],req['requested_count'],group]);artifact=out['synthetic_source_artifact_sha256']
 for i,v in enumerate(out['variants']):
  assert v['variant_index']==i and v['presentation_group_id']==group and v['count_witness_lineage_sha256']==witness and v['requested_count']==req['requested_count'] and v['teacher_judgment_required'] is True and not v['teacher_judgment_present'] and not v['human_source_claim'] and not v['measurement_written']
  q=v['projection_request'];sc=q['structured_rep'];assert q['sentence']==req['sentence'] and q['candidate_id']==req['candidate_id'];m,offset=reconstruct(sc,f);offsets.add(offset);assert len(m['world']['members'])==req['requested_count'] and m==v['independent_mathematical_membership'];assert v['independent_mathematical_membership_sha256']==digest(m)
  scene_hash=digest(sc);assert scene_hash==v['scene_sha256'];seen.add(scene_hash)
  seed=digest([SCHEMA,req['seed_sha256'],req['requested_count'],i]);assert seed==v['generation_seed_sha256'];row='a9p-row-'+digest([SCHEMA,group,seed,i,scene_hash]);assert row==v['row_id']
  plan=digest([SCHEMA,i,seed,m['world']['members'],len(m['world']['complete_ids']),scene_hash,digest(m)]);assert plan==v['generator_plan_sha256'];att=digest([SCHEMA,'authored_constructed_complete_scene_stipulated_scope',artifact,group,row,plan,witness,req['candidate_id'],raw(req['sentence'])]);src=q['source'];assert src['attestation_sha256']==att and src['source_kind']=='authored_development_control' and src['source_id']=='a9p-procedural-authored-scene' and src['artifact_sha256']==artifact and src['license_sha256']==raw('a9p-procedural-authored-scenes-v1:no-external-corpus-no-human-source-no-teacher-judgment') and src['row_sha256']==raw(row) and src['group_sha256']==raw(group) and src['scene_sha256']==scene_hash and src['sentence_sha256']==raw(req['sentence']) and src['candidate_id']==req['candidate_id'] and src['construction_id']==req['construction_id']
  p=v['projection_receipt'];assert p['world']==m['world'] and p['count']==req['requested_count'] and p['box_member_counts']==m['box_member_counts'] and p['box_total_counts']==m['box_total_counts'];assert p['request_sha256']==digest(q) and p['source_lineage_sha256']==digest(src) and p['scene_sha256']==scene_hash and p['numeral_interpreted'] is False
  core=dict(p);rid=core.pop('receipt_id');assert rid=='natcs-'+digest(core);assert v['projection_verification']['status']=='verified_exact_conditional_count_projection' and v['projection_verification']['receipt_id']==rid
  core=dict(v);vid=core.pop('variant_id');assert vid=='a9p-variant-'+digest(core)
 assert len(seen)==len(offsets)==3

def main():
 p=argparse.ArgumentParser();p.add_argument('binary',type=pathlib.Path);p.add_argument('db',type=pathlib.Path);p.add_argument('output',type=pathlib.Path);a=p.parse_args();a.output.mkdir(exist_ok=False,parents=True);trace=[];start=time.perf_counter()
 def call(op,*args,ok=True):
  cli=[str(a.binary.resolve()),str(a.db.resolve()),op];rs=[]
  for i,x in enumerate(args):
   if isinstance(x,dict):
    path=a.output/f'request-{len(trace):03}-{i}.json';path.write_text(canon(x));cli.append(str(path.resolve()));rs.append(x)
   else:cli.append(str(x));rs.append(x)
  r=subprocess.run(cli,capture_output=True,text=True,timeout=240);out=json.loads(r.stdout) if r.returncode==0 else None;trace.append({'op':op,'request':rs,'result':out,'exit':r.returncode,'stderr':r.stderr});assert (r.returncode==0)==ok,(op,r.stderr);return out
 before=call('snapshot-audit');physical=fp(a.db);proposal=call('nat-count-syntax-propose',SENTENCE);results={};ready=0
 for n in COUNTS:
  req=request(proposal,n);out=call('nat-count-intervention-generate',req);audit(req,proposal,out);results[n]=(req,out);ready+=out['status']=='authored_count_intervention_ready_for_separate_teacher'
 req,out=results[7];assert call('nat-count-intervention-verify',req,out)['status']==('verified_exact_authored_count_intervention' if out['variants'] else 'verified_exact_count_intervention_refusal')
 changed=copy.deepcopy(out);changed['requested_count']=8;call('nat-count-intervention-verify',req,changed,ok=False)
 wrong=copy.deepcopy(req);wrong['label']=True;call('nat-count-intervention-generate',wrong,ok=False)
 wrong=copy.deepcopy(req);wrong['requested_count']=25;refusal=call('nat-count-intervention-generate',wrong);audit(wrong,proposal,refusal);assert refusal['status']=='abstain_outside_declared_count_domain' and call('nat-count-intervention-verify',wrong,refusal)['refusal_is_not_false']
 wrong=copy.deepcopy(req);wrong['scope']='box_relative';refusal=call('nat-count-intervention-generate',wrong);audit(wrong,proposal,refusal);assert refusal['status']=='abstain_unsupported_or_unresolved_scope'
 box=call('nat-count-syntax-propose',BOX_RELATIVE);r=request(box,7,sentence=BOX_RELATIVE);refusal=call('nat-count-intervention-generate',r);audit(r,box,refusal);assert not refusal['variants']
 alt=request(proposal,7,seed=SEED_OTHER);alt_out=call('nat-count-intervention-generate',alt);audit(alt,proposal,alt_out)
 if out['variants'] and alt_out['variants']:
  assert out['presentation_group_id']==alt_out['presentation_group_id'];assert {v['scene_sha256'] for v in out['variants']}.isdisjoint({v['scene_sha256'] for v in alt_out['variants']})
 after=call('snapshot-audit');assert after==before and fp(a.db)==physical
 summary={'schema':'a9p-authored-count-intervention-smoke-v1','binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest(),'elapsed_seconds':time.perf_counter()-start,'requested_counts':COUNTS,'ready_count_requests':ready,'complete_scene_variants':sum(len(v['variants']) for _,v in results.values()),'actual_exact_receipt_replay':True,'changed_receipt_rejected':True,'label_field_rejected':True,'out_of_range_refused':True,'box_scope_refused':True,'same_count_multiple_seed_group_preserved':bool(out['variants'] and alt_out['variants']),'additional_seed_variants':len(alt_out['variants']),'physical_files_unchanged':len(physical),'logical_sha256':before['logical_sha256'],'canonical_graph_mutation':False,'corpus_rows_read':0,'human_labels_seen':0,'teacher_judgments_acquired':0}
 (a.output/'trace.json').write_text(json.dumps(trace,ensure_ascii=False,indent=2));(a.output/'summary.json').write_text(json.dumps(summary,indent=2));print(json.dumps(summary,indent=2))
if __name__=='__main__':main()
