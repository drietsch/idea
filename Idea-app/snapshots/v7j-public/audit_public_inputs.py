#!/usr/bin/env python3
"""Verify exactly the reviewed new authored records (reject any unreviewed string)."""
import argparse,json,pathlib,re,hashlib
PROFILES={'a9j-public-comp-a':('opaque-public-a','two_pass_and_failure',15),'a9j-public-comp-b':('opaque-public-b','both_overlap_and_external_scope',14)}
PROCS={'proc-485d6364886936caf1295d6126c4b981d693cf46976a1e31de6c95be11b0eebc':('promoted','nat',4,4),
 'proc-0187a5039399b4c326c5dd2139190e962ddc4da475c0bd721f5bbc82581b93b8':('wrapper','bool',3,6),
 'proc-ca17f4aa0a4a6e734ff00be2b94b7bffe901437cf88ee04a40744e7f89430740':('wrapper','bool',2,7)}
WORDS=set("""IdeaProceduralAcquisitionInquiry
IdeaProceduralAcquisitionObservation
IdeaProceduralAcquisitionPolicy
IdeaReusableProcedureDefinition
U,R,S or one union/intersection over distinct unordered variables or one directed difference over distinct variables
a9j-complete-two-literal-set-grammar-v1
a9j-public-comp-a
a9j-public-comp-b
a9l-typed-reference-wrapper-v1
active
and
at_least_two_distinct_confirmed_worlds
atom
atom or one logical not of atom
bool
both_overlap_and_external_scope
both_truth_outcomes
caller attests operational behavior is within complete frozen finite grammar-domain; no human meaning or unbounded equivalence
cardinality
cardinality of a set term or literal 0,1,2
confirmed_empty_restrictor
constant
controlled_simulator
difference
distinguish
enumerate all literal ASTs; independently evaluate every world; quotient exact finite literals; compose every unordered pair of distinct literal behaviors with and/or; same behavior pair is idempotent and already covered
equal over distinct canonically ordered terms or directed greater-than over distinct terms; at least one cardinality term
finite_complete_set_world_1_to_4_v1
greater_than
idea-a9j-procedural-catalog-v1
idea-a9j-procedural-spec-v1
idea-a9l-procedure-core-v1
idea-a9l-substitution-proof-v1
independent_direct_AST_behavior_replay
intersection
j0
j1
j2
j3
nat
no_unresolved_same_world_conflict
not
one literal or conjunction/disjunction of two distinct literals; commutative operands canonical
opaque-public-a
opaque-public-b
promoted
ref
resolved_boolean_feedback_only
restrictor
scope
two_pass_and_failure
typed structural canonicalization; minimum nodes then canonical JSON lexical representative
unique_finite_behavior_class
variable
wrapper
/left/atom/left""".splitlines())
TOKEN_RE=re.compile(r'(?:[a-f0-9]{64}|astworld-[a-f0-9]{32}|(?:proc-|b-|pc-)[a-f0-9]{64}|sim-[0-9]{8})')
RISK=re.compile(r'(?i)https?://|www\.|[\w.+-]+@[\w.-]+\.[a-z]{2,}|\b(?:api[_-]?key|password|credential|private.key|secret|bearer)\b|(?:^|\W)(?:\+\d[\d ()-]{7,}\d)(?:$|\W)|(?:/home/|/workspace/|/Users/)')
def walk(v):
 if isinstance(v,str):yield v
 elif isinstance(v,dict):
  for w in v.values():yield from walk(w)
 elif isinstance(v,list):
  for w in v:yield from walk(w)
def sha(p):return hashlib.sha256(pathlib.Path(p).read_bytes()).hexdigest()
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('diff',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args()
 d=json.loads(a.diff.read_text());r=d['added_records'];expected=set()
 assert d['base']['records']==2293 and d['base']['logical_sha256']=='1aefcc740211fd7489ae0f8279f6055a538ef0234465ef5efe91fcd9dbba8181'
 assert d['final']['records']==2329 and d['final']['logical_sha256']=='1013bd8ec722546843120e1d95489d1fe96545a25abc220fb34a9df892276135'
 assert all(d[k] is True for k in ('all_prior_committed_payloads_equal','all_prior_committed_raw_payload_bytes_equal','all_physical_record_nodes_committed','all_provenance_edges_exact'))
 assert d['added_record_count']==36
 for id,(symbol,profile,n) in PROFILES.items():
  root='procedural-acquisition:'+id;expected.add(root)
  q=r[root];assert q['kind']=='IdeaProceduralAcquisitionInquiry' and q['links']=={}
  v=q['value'];assert v['spec']['operator_symbol']==symbol and v['spec']['closed_grammar_domain_attested'] is True
  assert all(v[f] is False for f in ('human_semantics_acquired','raw_english_mapping_acquired','world_commitment'))
  for i in range(n):
   key=f'{root}:obs:{i:08}';expected.add(key);x=r[key];v=x['value'];w=v['world'];u,rs,ss=(set(w[k]) for k in ('universe','restrictor','scope'))
   assert x['kind']=='IdeaProceduralAcquisitionObservation' and v['key']==key and v['mode']=='active' and v['supersedes'] is None
   assert v['source']=={'kind':'controlled_simulator','measurement_id':f'sim-{i:08}','complete_world_attested':True,'profile':profile}
   assert v['request']['source']==v['source'] and v['request']['truth']==v['truth']
   assert 1<=len(u)<=4 and u<=set(('j0','j1','j2','j3')) and rs<=u and ss<=u and w['complete_membership'] is True
   truth=len(rs&ss)>=2 and bool(rs-ss) if profile=='two_pass_and_failure' else bool(rs&ss) and bool(ss-rs)
   assert v['truth'] is truth and v['selection']['experiment']['world']==w
  key=f'{root}:policy:00000000';expected.add(key);x=r[key];v=x['value']
  assert x['kind']=='IdeaProceduralAcquisitionPolicy' and v['through_events']==n and v['version']==0 and v['finite_program_proof']['worlds_checked']==340
  assert v['candidate']['composite'] is True and v['human_semantics_acquired'] is False
 for id,(kind,typ,comp,exp) in PROCS.items():
  key='procedure-library:'+id;expected.add(key);x=r[key];v=x['value'];c=v['core'];proof=v['proof']
  assert x['kind']=='IdeaReusableProcedureDefinition' and v['procedure_id']==id and c['kind']==kind and c['signature']['return_type']==typ
  assert proof['compact_nodes']==comp and proof['expanded_nodes']==exp and proof['worlds_checked']==340 and proof['search_benefit_claimed'] is False and proof['unbounded_equivalence_claimed'] is False
  assert all(p['inquiry_id'] in PROFILES for p in c['source_pins']) and all(p['procedure_id'] in PROCS for p in c['transitive_dependencies'])
 assert set(r)==expected
 vals=list(walk(r));unique=set(vals)
 for s in unique:
  assert s in WORDS or s in expected or TOKEN_RE.fullmatch(s),f'unreviewed string: {s}'
  assert not RISK.search(s),f'risk match: {s}'
 summary={'status':'passed','base_prior_records_unchanged':2293,'base_prior_raw_payload_bytes_equal':True,'new_record_count':36,'new_kinds':d['added_record_kinds'],'new_unique_value_strings':len(unique),'new_value_string_occurrences':len(vals),'new_unreviewed_risk_matches':0,'exact_new_records_source_simulator_labels_replayed':29,'exact_committed_physical_and_provenance_checks':True,'base_provenance_edges':d['base']['provenance_edges'],'final_provenance_edges':d['final']['provenance_edges'],'public_logical_main_graph':d['final'],'raw_corpora_or_private_graph_input':False,'new_independent_evaluation':False,'diff_receipt_sha256':sha(a.diff),'private_diff_receipt_included':False}
 with a.out.open('x') as out:out.write(json.dumps(summary,indent=2)+'\n')
 print(json.dumps(summary,indent=2))
if __name__=='__main__':main()
