#!/usr/bin/env python3
"""Independent envelope/paired authored receipt audit; not natural-language accuracy."""
import argparse,json,hashlib,pathlib,collections
P=pathlib.Path;H=lambda b:hashlib.sha256(b).hexdigest();C=lambda x:json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()
def main():
 p=argparse.ArgumentParser();p.add_argument('out',type=P);a=p.parse_args();d=a.out;summary=json.load((d/'SUMMARY.json').open());proto=P('Idea-app/a9r-application-staging/AUTHORED-ACTUAL-PROBE-PROTOCOL.json');assert H(proto.read_bytes())==summary['exact_prior_protocol_sha256']=='072c72a4dc633391af428570874ebe55d51386448e82b2c9dc254357d6ee4389';questions=json.load(proto.open())['questions'];proposals={n:[]for n in ('a9t','a9u')};replays={n:[]for n in proposals};negative=0
 for f in sorted(d.glob('[0-9][0-9][0-9]-a9?-compose-*.json')):
  if f.name.endswith('.transport.json'):continue
  q=json.load(f.open());v=q.get('result');name=f.name.split('-')[1]
  if not q['ok']:
   assert name=='a9u' and ('replay' in f.name or 'propose' in f.name);negative+=1;continue
  if 'propose' in f.name:proposals[name].append(v)
  elif 'replay' in f.name:replays[name].append(v)
 assert len(questions)==8 and all(len(proposals[n])==len(replays[n])==8 for n in proposals) and negative==3
 acc={};joint=0;trace=0
 def normal(v):
  # Both are frozen path schemas; exact diagnostic proof sets are sorted canonical
  # trees with compatible placement IDs, class evidence, and admitting subset.
  return sorted(C({k:y for k,y in x.items()if k!='candidate_id'})for x in v['parser']['candidates'])
 for name in proposals:
  complete=admitted=0;statuses=collections.Counter();paths=0
  for text,v,replay,row in zip(questions,proposals[name],replays[name],summary['authored_queries']):
   assert v['source_sha256']==H(text.encode())==row['question_sha256'];assert H(C({k:x for k,x in v.items()if k!='receipt_sha256'}))==v['receipt_sha256'];assert replay['receipt_sha256']==v['receipt_sha256'] and replay['status']=='verified_exact_current_compositional_receipt';assert not any(v[k]for k in ('human_semantics_acquired','human_parse_attested','scope_verified','world_commitment','measurement_written','classic_weights','lexical_semantic_equivalence_claimed'))
   statuses[v['status']]+=1;assert row['pair'][name]['status']==v['status'] and row['pair'][name]['admitted']==v['syntax_candidate_admitted']
   if 'parser' not in v:assert v['status']=='abstain_application_receipt_limit' and not v['syntax_candidate_admitted'];continue
   parser=v['parser'];check=v['independent_verification'];assert H(C({k:x for k,x in check.items()if k!='verification_sha256'}))==check['verification_sha256'];assert check['parser_result_sha256']==H(C(parser));assert parser['source_sha256']==v['source_sha256'];assert check['wrapper_catalog_sha256']==parser['wrapper_catalog_sha256'] and check['star_catalog_sha256']==parser['star_catalog_sha256'];assert parser['limits']=={'max_tokens':16,'max_classes_per_span':8,'max_instances':4096,'max_states':65536,'max_candidates':128,'max_proof_edges':4096}
   lattice=v['lexical_class_lattice'];source=lattice['source_lattice'];assert len(lattice['tokens'])==len(source['tokens']);
   for s,t in zip(source['tokens'],lattice['tokens']):
    assert (s['start'],s['end'],s['text'])==(t['start'],t['end'],t['text']);assert sorted(x['id']for x in s['readings'])==sorted(i for x in t['classes']for i in x['member_ids']);assert len({i for x in t['classes']for i in x['member_ids']})==len(s['readings'])
   if not parser['complete_search']:
    assert not parser['candidates'] and not parser['path_inventory'] and not v['syntax_candidate_admitted']
    if name=='a9u':assert not parser['path_problems'] and not parser['propagation_proofs'] and not check.get('propagation_trace_soundness_verified',False)
   else:
    complete+=1;assert parser['path_count']==len(parser['path_inventory']);paths+=parser['path_count']
    if check['complete_independent_enumeration']:assert check['verified_candidate_count']==len(parser['candidates'])
   if name=='a9u' and check.get('propagation_trace_soundness_verified'):trace+=1
   if v['syntax_candidate_admitted']:
    admitted+=1;assert parser['complete_search'] and len(parser['candidates'])==1 and check['complete_independent_enumeration'] and check['candidate_soundness_and_completeness_verified'] and check['uniqueness_verified_within_bounded_catalogue']
    if name=='a9u':assert check['propagation_trace_soundness_verified']
  acc[name]={'complete_producer_searches':complete,'admitted_syntax':admitted,'reported_exact_component_paths':paths,'status_counts':dict(statuses)}
 for old,new in zip(proposals['a9t'],proposals['a9u']):
  if old.get('parser',{}).get('complete_search') and new.get('parser',{}).get('complete_search') and old['independent_verification']['complete_independent_enumeration'] and new['independent_verification']['complete_independent_enumeration']:
   assert normal(old)==normal(new);joint+=1
 report={'schema':'a9u-authored-paired-receipt-audit-v1','whole_authored_denominator':8,'exact_replays_verified':16,'tampered_receipt_and_source_refused':True,'paired':acc,'joint_complete_independent_sets_exact_equal':joint,'a9u_propagation_trace_soundness_verified_count':trace,'independent_human_test':False};print(json.dumps(report,indent=2,sort_keys=True))
if __name__=='__main__':main()
