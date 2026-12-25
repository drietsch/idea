"""Read-only actual A9q bridge smoke on a disposable v7l clone with an
already taught authored question grammar and actual EWT/WordNet companions.
No grammar mutation, corpus/human labels, previous 41-question source or A9k.
Fixed authored probe sets only; cannot choose or change grammar/query by result.
"""
import argparse, copy, hashlib, json, pathlib, subprocess, time
P=pathlib.Path
SCHEMA='idea-a9q-acquired-question-candidates-v1'
QUICK=[('candidate','How many blue cubes are there?'),('candidate','How many yellow cylinders are there?'),('blocked','How many blue cubes are there in a box?'),('blocked','How many blue cubes can you see?'),('blocked','How many blue cubes are not there?')]
FULL=QUICK+[('candidate','How many red spheres are there?'),('candidate','How many blue triangles are there?'),('blocked','How many a9qzzunattestedform are there?')]
def raw(s):return hashlib.sha256(s.encode() if isinstance(s,str) else s).hexdigest()
def canon(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False)
def digest(x):return raw(canon(x))
def prefixed(v,key,prefix):
 c=dict(v);got=c.pop(key);assert got==prefix+digest(c),(key,got);return got
def fp(path):return {str(p.relative_to(path.parent)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(path.parent.rglob('*')) if p.is_file() and p.relative_to(path.parent).parts[0].startswith(path.name.split('.')[0]+'.') and not p.name.endswith('.lock')}
def spans(text,tokens):
 b=text.encode();end=0
 for t in tokens:
  s=t['span'];a,z=s['start_byte'],s['end_byte'];assert end<=a<z<=len(b) and b[a:z]==s['surface'].encode() and not b[end:a].decode().strip();end=z
 assert not b[end:].decode().strip()
def typed_lattice(tokens):
 out=[]
 for token in tokens:
  readings={}
  for option in token['typed_role_options']:
   for e in option['evidence']:
    r=e['reading'];key=(r['lemma'],r['upos'],r['xpos'],tuple(sorted(r['feats'].items())));readings.setdefault(key,[]).append(e)
  bank=[]
  for (lemma,upos,xpos,feats),ev in sorted(readings.items()):
   bank.append(dict(lemma=lemma,upos=upos,xpos=xpos,feats=dict(feats),evidence={'schema':'idea-a9q-typed-lexical-evidence-v1','reading_evidence':ev,'source_attested_exact_form':any(x['source_attested_exact_form'] and not x['derived_procedure'] for x in ev),'includes_derived_lexical_procedure':any(x['derived_procedure'] for x in ev),'sense_resolved':False,'scope_or_word_meaning_verified':False}))
  out.append({'span':token['span'],'readings':bank})
 return {'tokens':out}
def audit(req,v):
 assert v['schema']==SCHEMA and v['request_sha256']==digest(req) and v['source_sha256']==raw(req['question']) and v['grammar_inquiry_id']==req['grammar_inquiry_id'];prefixed(v,'receipt_id','a9q-question-receipt-')
 assert v['selected_candidate'] is None and v['answer'] is None
 for flag in ['human_scope_verified','human_semantics_acquired','numeric_value_assigned','label_seen','scene_projected','world_commitment','measurement_written','graph_written']:assert v[flag] is False,flag
 if 'token_evidence' not in v:return 0
 ts=v['token_evidence'];spans(req['question'],ts);derived=0
 for t in ts:
  for e in t['exact_or_case_variant_reusable_observations']:
   assert e['support']['document_count']>=2 and e['derived_procedure'] is False
   if e['source_attested_exact_form']:assert e['provenance_kind']=='observed_ewt_train_exact_surface' and e['form']==t['span']['surface']
   else:assert e['provenance_kind']=='observed_ewt_train_case_variant'
  m=t.get('derived_morphology')
  if m and m['used_as_derived_typed_reading']:
   derived+=1;assert not t['exact_or_case_variant_reusable_observations'];assert m['status']=='derived_noun_plural_candidate_requires_attestation' and m['verification']['status']=='verified_exact_derived_morphology_receipt' and m['source_attested_exact_form'] is False
   e=m['admitted_typed_procedure_proof'];assert e['source_attested_exact_form'] is False and e['derived_procedure'] is True and e['raw_source_span']==t['span'];assert e['local_morphology_span']=={'start_byte':0,'end_byte':len(t['span']['surface'].encode()),'surface':t['span']['surface']};assert e['morphology_receipt_id']==m['receipt_id'] and e['morphology_receipt_sha256']==m['receipt_sha256'];assert e['procedure_evidence'] and all(x['deterministic_support_application_replay_verified'] and not x['universal_inflection_proven'] for x in e['procedure_evidence'])
 if 'typed_lexical_lattice_sha256' not in v:return derived
 l=typed_lattice(ts);assert digest(l)==v['typed_lexical_lattice_sha256']
 g=v.get('grammar_receipt')
 if not g:return derived
 assert digest(g)==v['grammar_envelope_sha256'] and g['history_sha256']==v['grammar_history_sha256'] and g['grammar_sha256']==v['grammar_sha256'];prefixed(g,'proposal_sha256','');assert g['lexical_evidence_origin']=='conditional_external_lexical_evidence' and not g['human_semantics_acquired']
 grammar_candidates={c['candidate_id']:c for c in g['candidates']}
 for cid,c in grammar_candidates.items():assert cid=='qgc-'+digest(c['candidate_core']) and c['candidate_core']['interpretation']==c['interpretation']
 for c in v['candidates']:
  p=c['projection'];assert c['candidate_id']=='a9q-question-candidate-'+digest(p) and c['construction_id']=='a9q-count-construction-'+digest(c['construction'])==p['construction_id'];assert not c['candidate_selected'] and not c['human_semantics_acquired'];assert p['grammar_candidate_id'] in grammar_candidates and p['grammar_interpretation']==grammar_candidates[p['grammar_candidate_id']]['interpretation'];assert p['grammar_sha256']==g['grammar_sha256'] and p['grammar_history_sha256']==g['history_sha256'];assert p['source_sha256']==raw(req['question']) and p['lexical_lattice_sha256']==digest(l) and p['scope']=='whole_scene' and p['scope_requires_attestation'] and not p['human_scope_verified'];assert p['output_role']=='conditional_count_requested' and p['output_role_supplied_not_grounded'] and p['literal_membership_contract_supplied'] and p['interpretation_exhaustive'] is False and not p['derived_morphology_is_exact_observation']
  assert len(p['role_spans'])==len(ts);spans(req['question'],p['role_spans']);for_count=0
  for s in p['role_spans']:
   t=l['tokens'][s['index']];assert t['span']==s['span'];matching=[r for r in t['readings'] if all(r[k]==s['reading'][k] for k in ('lemma','upos','xpos','feats'))];assert len(matching)==1 and matching[0]['evidence']==s['lexical_evidence'];for_count+=matching[0]['evidence']['includes_derived_lexical_procedure']
  assert for_count==p['derived_morphology_reading_count']
  for a in p['unselected_scope_lexical_alternatives']:assert a['offered_lexical_reading'] in l['tokens'][a['index']]['readings'] and a['scope_requires_attestation'] and a['not_ruled_out_by_unmatched_learned_layout']
 if v['blocked_alternative_count']:assert v['status']!='conditional_acquired_question_candidate_requires_attestation'
 return derived

def main():
 p=argparse.ArgumentParser();p.add_argument('binary',type=P);p.add_argument('db',type=P);p.add_argument('output',type=P);p.add_argument('--grammar-inquiry-id',required=True);p.add_argument('--full',action='store_true');a=p.parse_args();a.output.mkdir(exist_ok=False,parents=True);trace=[];start=time.perf_counter()
 def call(op,*args,ok=True):
  cli=[str(a.binary.resolve()),str(a.db.resolve()),op];rs=[]
  for i,x in enumerate(args):
   if isinstance(x,dict):
    path=a.output/f'request-{len(trace):03}-{i}.json';path.write_text(canon(x));cli.append(str(path.resolve()));rs.append(x)
   else:cli.append(str(x));rs.append(x)
  r=subprocess.run(cli,capture_output=True,text=True,timeout=300);out=json.loads(r.stdout) if r.returncode==0 else None;trace.append({'op':op,'request':rs,'result':out,'exit':r.returncode,'stderr':r.stderr});assert (r.returncode==0)==ok,(op,r.stderr);return out
 before=call('snapshot-audit');physical=fp(a.db);gs=call('question-grammar-status',a.grammar_inquiry_id);assert gs['mode']=='authored_teaching' and gs['reusable_layout_count']>=1, 'this smoke requires a separately taught authored grammar, never human TRAIN source'
 cases=FULL if a.full else QUICK;results=[];first=None
 for kind,q in cases:
  req={'question':q,'grammar_inquiry_id':a.grammar_inquiry_id};v=call('a9q-question-candidate-propose',req);derived=audit(req,v);check=call('a9q-question-candidate-verify',req,v);assert check['current_exact_replay'] and check['world_commitment'] is False and check['human_semantics_acquired'] is False
  admitted=v['status']=='conditional_acquired_question_candidate_requires_attestation';assert check['refusal_is_not_false']==(not admitted)
  if kind=='blocked':assert not admitted,(q,v['status'])
  results.append({'question':q,'expected_kind':kind,'status':v['status'],'candidate_count':v['candidate_count'],'derived_lexical_spans':derived,'grammar_runtime_replayed':v.get('grammar_runtime_replayed',False),'blocked_alternative_count':v.get('blocked_alternative_count',0),'exact_replay':True})
  if first is None:first=(req,v)
 req,v=first;changed=copy.deepcopy(v);changed['source_sha256']=raw('a9q-authored-tampered-source');call('a9q-question-candidate-verify',req,changed,ok=False);changed=dict(req,truth=True);call('a9q-question-candidate-propose',changed,ok=False)
 after=call('snapshot-audit');assert after==before and fp(a.db)==physical
 summary={'schema':'a9q-acquired-question-authored-bridge-smoke-v1','classification':'previously authored grammar teaching + current actual EWT/WordNet lexical/morphology evidence; not independent English understanding','binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest(),'elapsed_seconds':time.perf_counter()-start,'grammar_inquiry_id':a.grammar_inquiry_id,'grammar_sha256':gs['grammar_sha256'],'history_sha256':gs['history_sha256'],'results':results,'conditional_admissions':sum(x['status']=='conditional_acquired_question_candidate_requires_attestation' for x in results),'derived_lexical_span_count':sum(x['derived_lexical_spans'] for x in results),'exact_receipt_replays':len(results),'changed_source_receipt_rejected':True,'label_field_rejected':True,'physical_files_unchanged':len(physical),'logical_sha256':before['logical_sha256'],'graph_unchanged':True,'corpus_rows_read':0,'human_labels_seen':0,'scene_projections':0,'answers':0}
 (a.output/'trace.json').write_text(json.dumps(trace,ensure_ascii=False,indent=2));(a.output/'summary.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2));print(json.dumps(summary,indent=2))
if __name__=='__main__':main()
