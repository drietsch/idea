#!/usr/bin/env python3
"""Read-only descriptor audit of the already-exposed frozen A10 C7 receipt.
No Store invocation, no new prediction, no new scene, no graph write.
Run from research root with the archived private C7 RPC record materialized.
"""
from pathlib import Path
import hashlib,json,sys
def sha(x):return hashlib.sha256(x).hexdigest()
def enc(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()
p=Path(sys.argv[1] if len(sys.argv)>1 else 'graph-tools/a10-root/actual/ambiguous-scope/RPC-RECORDS.jsonl')
b=p.read_bytes()
assert sha(b)=='175413552a03571d3bfe8a575316609e0b8ebddf59354b55b77f2574eb4c6cda'
records=[json.loads(line)for line in b.splitlines()]
assert len(records)==1 and records[0]['case']=='C7'
r=records[0]['response']['result']
assert r['status']=='abstain_ambiguous_scope' and r['answer']is None and r['root_count']==5 and r['candidate_count']==8 and r['live_candidate_count']==0 and r['scope_count']==2
assert r['inventory']['manifest_catalogue']['point']['status']=='verified_absent_manifest'
assert r['inventory']['manifest_catalogue']['interval']['status']=='verified'
point=[]
for p in r['probes'][:-1]:
 q=p['probe'];a=q['authority']['historical_descriptor']
 assert q['disposition']=='unresolved' and q['reason']=='unresolved_query_scene' and not q['rows']
 assert (a.get('historical_descriptor_replayed') is True or a.get('historical_raw_structure_replayed')is True)
 point.append({'family':p['root_key'].split(':')[0],'historical_descriptor_schema':a['schema'],'original_disposition':q['disposition'],'original_reason':q['reason']})
q=r['probes'][-1]['probe']; a=q['authority']; inv=a['binding_inventory']
assert q['disposition']=='unresolved' and q['reason']=='ambiguous_missing_or_extra_interval_alias_cover'
assert len(inv['hits'])==4 and len(inv['bindings'])==2
kind=lambda k:[h for h in inv['hits']if h['alias']['kind']==k]
c=kind('class');p=kind('place');i=kind('interval')
assert len(c)==len(p)==1 and len(i)==2
assert len({(tuple(h['token_span']),tuple(h['byte_span']),h['alias']['phrase'])for h in i})==1
bindings=inv['bindings']
assert all(bindings[0][k]==bindings[1][k]for k in ('before_class','between_class_place','tail','class_alias','place_alias','class_id','place_id'))
assert {tuple(x['endpoints'])for x in bindings}=={(0,10),(10,20)}
assert all(x['interval_alias']['phrase']=='window'for x in bindings)
assert len(a['groundings'])==2 and len(a['active_raw_hypotheses'])==4
keys=[];scope_rows=[]
for g in a['groundings']:
 k=g['binding_index']; interp=g['interpretation_inventory'];scope=g['scope']
 assert g['refusal']is None and len(interp)==4 and all(x['refusal']is None for x in interp)
 assert g['evaluation']['scope_pin']==scope['scope_pin']
 ids=[x['hypothesis']['source_model_index']for x in interp];assert sorted(ids)==[0,1,2,3]
 keys.append(sorted(enc(x)for x in interp))
 assert len({(x['operator_id'],x['operator_evidence_id'],tuple(x['hypothesis']['program']['steps']))for x in interp})==1
 assert all(x['hypothesis']['program']['steps']==['away','toward']for x in interp)
 vals=[x['answer']for x in g['evaluation']['interpretation_evaluations']]
 witnesses=[len(o['witnesses'])for o in scope['objects']if o['member']]
 coverages=[o['coverage'] is not None for o in scope['objects']if o['member']]
 scope_rows.append(dict(interval=bindings[k]['endpoints'],raw_models=len(interp),recorded_existing_answers=vals,witness_counts=witnesses,coverage_present=coverages))
assert keys[0]==keys[1]
assert [s['recorded_existing_answers']for s in scope_rows]==[[None]*4,[True]*4]
print(json.dumps({
 'schema':'a10b-c7-existing-descriptor-audit-v1','new_prediction':False,'actual_store_invoked':False,'human_english':False,
 'frozen_c7_rpc_sha256':sha(b),'c7_existing_generation_sha256':r['generation_sha256'],'record_count':r['work']['book_records'],
 'original_status':r['status'],'original_causes':r['causes'],'original_root_count':r['root_count'],
 'point_manifest_status':'verified_absent_manifest','point_family_blockers':point,
 'complete_binding_count':len(bindings),'complete_alias_hits':len(inv['hits']),
 'class_hit_count':len(c),'place_hit_count':len(p),'interval_hit_count':len(i),
 'shared_interval_raw_token_span':i[0]['token_span'],'shared_interval_raw_byte_span':i[0]['byte_span'],
 'shared_interval_alias_label':i[0]['alias']['phrase'],'same_non_interval_residual_and_alias_witnesses':True,
 'same_raw_interpretation_multiset_per_scope':True,'raw_interpretation_multiset_sha256':sha(b'\n'.join(keys[0])),
 'raw_model_count_per_scope':4,'raw_model_rows_total':8,'distinct_executable_pair_per_scope':1,
 'existing_recorded_scope_rows':scope_rows,
 'clarification_claim':'descriptor fits prospective same-span interval-choice subset; original unresolved point-family blockers still require explicit user extent and current independent disjointness replay'
 },indent=2,sort_keys=True))
