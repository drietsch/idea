#!/usr/bin/env python3
"""Independent authored operational receipt audit. Not an English score."""
import argparse,json,hashlib,pathlib,re,collections
P=pathlib.Path;H=lambda b:hashlib.sha256(b).hexdigest();C=lambda x:json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()
def main():
 p=argparse.ArgumentParser();p.add_argument('out',type=P);a=p.parse_args();d=a.out;summary=json.load((d/'SUMMARY.json').open());proto=P('Idea-app/a9r-application-staging/AUTHORED-ACTUAL-PROBE-PROTOCOL.json');assert H(proto.read_bytes())==summary['exact_prior_protocol_sha256']=='072c72a4dc633391af428570874ebe55d51386448e82b2c9dc254357d6ee4389';questions=json.load(proto.open())['questions'];proposals=[];replays=[];negative=0
 for f in sorted(d.glob('[0-9][0-9][0-9]-a9t-compose-*.json')):
  if f.name.endswith('.transport.json'):continue
  q=json.load(f.open());v=q.get('result')
  if not q['ok']:
   assert 'replay' in f.name;negative+=1;continue
  if 'propose' in f.name:
   if 'parser' not in v and v['status']=='abstain_no_registered_wrapper_catalog':continue
   proposals.append(v)
  elif 'replay' in f.name:replays.append(v)
 assert len(questions)==len(proposals)==len(replays)==8 and negative==1
 complete=admitted=0;statuses=collections.Counter();paths=0
 for text,v,replay,row in zip(questions,proposals,replays,summary['authored_queries']):
  assert v['source_sha256']==H(text.encode())==row['question_sha256'];assert H(C({k:x for k,x in v.items()if k!='receipt_sha256'}))==v['receipt_sha256'];assert replay['receipt_sha256']==v['receipt_sha256'] and replay['status']=='verified_exact_current_compositional_receipt';assert not any(v[k]for k in ('human_semantics_acquired','human_parse_attested','scope_verified','world_commitment','measurement_written','classic_weights','lexical_semantic_equivalence_claimed'))
  statuses[v['status']]+=1;assert row['status']==v['status'] and row['admitted']==v['syntax_candidate_admitted']
  if 'parser' not in v:assert v['status']=='abstain_application_receipt_limit' and not v['syntax_candidate_admitted'];continue
  parser=v['parser'];check=v['independent_verification'];assert H(C({k:x for k,x in check.items()if k!='verification_sha256'}))==check['verification_sha256'];assert check['parser_result_sha256']==H(C(parser));assert parser['source_sha256']==v['source_sha256'];assert check['wrapper_catalog_sha256']==parser['wrapper_catalog_sha256'] and check['star_catalog_sha256']==parser['star_catalog_sha256'];assert parser['limits']=={'max_tokens':16,'max_classes_per_span':8,'max_instances':4096,'max_states':65536,'max_candidates':128,'max_proof_edges':4096}
  lattice=v['lexical_class_lattice'];source=lattice['source_lattice'];assert len(lattice['tokens'])==len(source['tokens']);
  for s,t in zip(source['tokens'],lattice['tokens']):
   assert (s['start'],s['end'],s['text'])==(t['start'],t['end'],t['text']);assert sorted(x['id']for x in s['readings'])==sorted(i for x in t['classes']for i in x['member_ids']);assert len({i for x in t['classes']for i in x['member_ids']})==len(s['readings'])
  if not parser['complete_search']:assert not parser['candidates'] and not parser['path_inventory'] and not v['syntax_candidate_admitted']
  else:
   complete+=1;assert parser['path_count']==len(parser['path_inventory']);paths+=parser['path_count']
   if check['complete_independent_enumeration']:assert check['verified_candidate_count']==len(parser['candidates'])
  if v['syntax_candidate_admitted']:
   admitted+=1;assert parser['complete_search'] and len(parser['candidates'])==1 and check['complete_independent_enumeration'] and check['candidate_soundness_and_completeness_verified'] and check['uniqueness_verified_within_bounded_catalogue']
 report={'schema':'a9t-authored-receipt-audit-v1','whole_authored_denominator':8,'exact_replays_verified':8,'tampered_receipt_refused':True,'complete_producer_searches':complete,'admitted_syntax':admitted,'reported_exact_component_paths':paths,'status_counts':dict(statuses),'independent_human_test':False};print(json.dumps(report,indent=2,sort_keys=True))
if __name__=='__main__':main()
