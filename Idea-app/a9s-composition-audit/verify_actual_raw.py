#!/usr/bin/env python3
"""Independent exact post-run checker for the eight EXPOSED authored A9s probes.
Only reads completed private emitted app JSON and the pinned old authored protocol.
No runtime call, corpus, new fixture generation, answer, gold, or score.
"""
import argparse,collections,hashlib,json,pathlib,statistics
P=pathlib.Path
BASE_SHA='072c72a4dc633391af428570874ebe55d51386448e82b2c9dc254357d6ee4389'
FIELDS=('start','end','surface','lemma','lemma_sha256','upos','xpos','feats')
FALSE=('human_parse_attested','human_semantics_acquired','scope_verified','world_commitment','measurement_written','classic_weights','lexical_semantic_equivalence_claimed')

def C(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False).encode()
def H(b):return hashlib.sha256(b).hexdigest()
def digest(x):return H(C(x))
def require(ok,msg):
 if not ok:raise ValueError(msg)
def read(p):return json.loads(p.read_bytes())
def seal(v,field,prefix=''):
 require(v[field]==prefix+digest({k:x for k,x in v.items() if k!=field}),f'{field} canonical binding mismatch')

def expected_partition(text,l):
 require(l['schema']=='idea-a9s-class-lattice-v1' and l['text_sha256']==H(text.encode()),'class lattice raw/schema mismatch')
 seal(l,'receipt_id','a9s-lattice-');src=l['source_lattice'];seal(src,'receipt_id','a9r-lattice-')
 require(src['schema']=='idea-a9r-raw-lexical-lattice-v1' and src['text_sha256']==l['text_sha256'] and l['source_lattice_receipt_id']==src['receipt_id'] and l['source_lattice_sha256']==digest(src) and l['source_artifact_sha256']==src['source_artifact_sha256'],'embedded exact source lineage mismatch')
 require(not any(l[k] for k in ('classic_weights','human_semantics_acquired','world_commitment','semantic_equivalence_claimed','sense_resolved')) and not any(src[k] for k in ('classic_weights','human_semantics_acquired','world_commitment')),'lattice claims outside syntax')
 complete=src['status']=='lexical_lattice_candidates';require(l['source_lattice_complete']==complete and l['status']==('lexical_class_lattice_candidates' if complete else 'abstain_source_lexical_lattice') and l['fixed_class_cap']==8,'complete source/cap/status mismatch')
 require(complete or not src['tokens'],'partial source tokens on source refusal')
 replay={'status':'verified_exact_lexical_lattice_receipt','receipt_id':src['receipt_id'],'text_sha256':src['text_sha256'],'source_artifact_sha256':src['source_artifact_sha256'],'exact_source_replay_verified':True,'complete_lattice':complete,'world_commitment':False,'human_semantics_acquired':False}
 require(l['source_replay']==replay,'source replay envelope mismatch')
 require(len(src['tokens'])==len(l['tokens']),'source span inventory changed')
 b=text.encode();seen=set();bases=[];prev=None;counts=[0]*6;stats=[]
 for st,qt in zip(src['tokens'],l['tokens']):
  a,z=st['start'],st['end'];require(type(a)==type(z)==int and 0<=a<z<=len(b) and b[a:z].decode()==st['text'] and not any(c.isspace() for c in st['text']) and (prev is None or prev<(a,z)),'invalid exact raw span')
  prev=(a,z)
  if st['orthographic']:bases.append((a,z))
  require(all(st[k]==qt[k] for k in ('start','end','text','kind','orthographic')) and qt['morphology_receipt_sha256']==digest(st['morphology']),'changed raw token/morphology receipt')
  groups=collections.defaultdict(list)
  for r in st['readings']:
   seal(r,'id','a9r-read-');require(r['id'] not in seen and (r['start'],r['end'],r['surface'])==(a,z,st['text']) and r['lemma_sha256']==H(r['lemma'].encode()) and type(r['admitted']) is bool,'invalid original source member')
   seen.add(r['id']);groups[C({k:r[k] for k in FIELDS})].append(r)
  expected=[]
  for key,rs in groups.items():
   mids=sorted(r['id'] for r in rs);aids=sorted(r['id'] for r in rs if r['admitted'])
   expected.append(json.loads(key)|{'class_id':'a9s-class-'+H(key),'member_ids':mids,'admitted_member_ids':aids,'admitted':bool(aids)})
  expected.sort(key=lambda c:c['class_id']);require(qt['classes']==expected,'exact syntax class/member/admission partition differs')
  wrapper_refs=[]
  for w in st['wrappers']:
   seal(w,'id','a9r-wrapper-');require((w['start'],w['end'],w['surface'])==(a,z,st['text']),'invalid wrapper raw span');wrapper_refs.append({k:w[k] for k in ('id','reusable','admitted','exact_component_alignment')})
  require(qt['wrappers']==wrapper_refs,'original wrapper refs changed/lost')
  v=[len(st['readings']),len(expected),sum(len(c['admitted_member_ids']) for c in expected),sum(c['admitted'] for c in expected),sum(w['reusable'] for w in wrapper_refs),sum(not w['reusable'] for w in wrapper_refs)]
  counts=[x+y for x,y in zip(counts,v)];stats.append({'span':[a,z],'source_members':v[0],'syntax_classes':v[1],'admitted_members':v[2],'admitted_classes':v[3],'wrappers':v[4]+v[5]})
 if complete:
  cursor=0
  for a,z in bases:require(a>=cursor and all(c.isspace() for c in b[cursor:a].decode()),'base token partition missing raw bytes');cursor=z
  require(all(c.isspace() for c in b[cursor:].decode()),'base token partition missing suffix')
  for st in src['tokens']:
   if not st['orthographic']:
    cursor=st['start']
    for a,z in bases:
     if st['start']<=a<st['end']:
      require(cursor==a and z<=st['end'],'merged span misalignment');cursor=z
    require(cursor==st['end'] and bool(st['readings'] or st['wrappers']),'unjustified merged span')
 keys=('provenance_member_count','syntax_class_count','admitted_member_count','admitted_class_count','reusable_wrapper_count','weak_wrapper_count')
 cap=complete and all(x['syntax_classes']<=8 for x in stats)
 require([l[k] for k in keys]==counts and l['fixed_class_cap_satisfied']==cap,'class aggregate/cap changed')
 return dict(zip(keys,counts))|{'span_stats':stats,'complete_source_lattice':complete,'fixed_class_cap_satisfied':cap}

def verify_proposal(q,r):
 require(r['schema']=='idea-a9s-app-syntax-receipt-v1' and r['source_sha256']==H(q.encode()) and not any(r[k] for k in FALSE),'wrong source or semantic/world/measurement claim');seal(r,'receipt_sha256')
 if r['status']=='abstain_application_receipt_limit':
  require(not r['syntax_candidate_admitted'] and r['receipt_byte_limit']==3*1024*1024 and r['unsealed_receipt_bytes']>r['receipt_byte_limit'] and 'lexical_class_lattice' not in r and 'parser' not in r and 'independent_verification' not in r,'receipt-size refusal leaks partial proof or claims admission')
  return {'status':r['status'],'partition_available':False,'admitted':False,'complete_search':False}
 l=r['lexical_class_lattice'];stats=expected_partition(q,l);parser=r['parser'];iv=r['independent_verification'];pv=r['class_partition_verification']
 require(r['status']!='abstain_no_registered_validated_fragment_index' and pv['status']=='verified_exact_syntax_partition' and pv['receipt_id']==l['receipt_id'] and pv['all_original_members_preserved'] and pv['all_wrapper_alternatives_preserved'],'partition receipt not verified')
 require(parser['lattice_receipt_id']==l['receipt_id'] and parser['source_lattice_receipt_id']==l['source_lattice_receipt_id'] and parser['source_sha256']==l['text_sha256'],'parser class/source receipt mismatch')
 require(iv['lattice_receipt_id']==l['receipt_id'] and iv['source_lattice_receipt_id']==l['source_lattice_receipt_id'] and iv['source_sha256']==l['text_sha256'],'independent checker source/partition receipt mismatch')
 require(parser['limits']=={'max_tokens':16,'max_classes_per_span':8,'max_instances':4096,'max_states':65536,'max_candidates':128,'max_proof_edges':4096},'fixed composition limits changed')
 seal(iv,'verification_sha256');require(iv['parser_result_sha256']==digest(parser),'independent checker parser-result digest mismatch')
 for c in parser['candidates']:
  tree=c['tree'];require(len(tree['span_indices'])==len(tree['class_ids'])==len(c['class_evidence']),'candidate evidence incomplete')
  for i,cid,e in zip(tree['span_indices'],tree['class_ids'],c['class_evidence']):
   cls=next(k for k in l['tokens'][i]['classes'] if k['class_id']==cid)
   require(e=={'span_index':i,'class_id':cid,'member_ids':cls['member_ids'],'admitted_member_ids':cls['admitted_member_ids']},'candidate class provenance/admission members altered')
 if not parser['complete_search']:
  require(not parser['candidates'] and iv['status']=='verified_parser_refusal_no_uniqueness' and not iv['uniqueness_verified_within_bounded_catalogue'] and not r['syntax_candidate_admitted'],'incomplete parser positive leak')
 if iv['status']=='verification_resource_abstention':require(not r['syntax_candidate_admitted'] and not iv['uniqueness_verified_within_bounded_catalogue'],'checker resource refusal claimed uniqueness')
 if iv['status']=='verified_complete_candidate_set':require(parser['complete_search'] and iv['candidate_soundness_and_completeness_verified'] and iv['verified_candidate_count']==len(parser['candidates']),'independent complete set mismatch')
 unique=parser['status']=='syntax_candidate_requires_independent_verification' and parser['complete_search'] and len(parser['candidates'])==1 and iv['status']=='verified_complete_candidate_set' and iv['candidate_soundness_and_completeness_verified'] and iv['uniqueness_verified_within_bounded_catalogue'] and iv['verified_candidate_count']==1
 require(r['syntax_candidate_admitted']==unique and (r['status']=='syntax_candidate_requires_attestation')==unique,'unsupported admission/uniqueness')
 return {'status':r['status'],'parser_status':parser['status'],'checker_status':iv['status'],'partition_available':True,'admitted':unique,'complete_search':parser['complete_search'],'candidate_count':len(parser['candidates']),**stats}

def check_directory(out,protocol):
 require(H(protocol.read_bytes())==BASE_SHA,'fixed raw protocol fingerprint');qs=read(protocol)['questions'];require(len(qs)==8,'raw protocol denominator mismatch')
 summary=read(out/'SUMMARY.json');require(summary['exact_prior_protocol_sha256']==BASE_SHA and summary['independent_human_test'] is False and summary['all_read_only_bytes_unchanged'] is True and len(summary['authored_queries'])==8,'whole completed administrative summary required')
 def files(op):return sorted(out.glob(f'*-{op}.json'),key=lambda p:int(p.name.split('-',1)[0]))
 def request(f,v):require(f.with_suffix('.request-sha256.txt').read_text().strip()==digest(v),'exact persisted request fingerprint mismatch')
 def result(f):v=read(f);require(v['ok'] is True,'positive transport not successful');return v['result']
 proposals=files('a9s-compose-propose');replays=files('a9s-compose-replay')
 register_control='unregistered_graph' in summary['negative_cache_controls'];require(len(proposals)==9+int(register_control) and len(replays)==9,'complete proposal/replay inventory mismatch')
 controls=[proposals[0]]+(proposals[-1:] if register_control else [])
 for p in controls:
  request(p,{'op':'a9s-compose-propose','text':qs[0]});r=result(p);seal(r,'receipt_sha256');require(r['status']=='abstain_no_registered_validated_fragment_index' and not r['syntax_candidate_admitted'] and 'lexical_class_lattice' not in r and not any(r[k] for k in FALSE),'administrative pre-index/source-refusal mismatch')
 rows=[];times=[]
 actual_replays=[replays[0]]+replays[2:]
 for i,(q,p,v) in enumerate(zip(qs,proposals[1:9],actual_replays)):
  request(p,{'op':'a9s-compose-propose','text':q});r=result(p);stats=verify_proposal(q,r)
  request(v,{'op':'a9s-compose-replay','text':q,'receipt':r});replay=result(v)
  require(replay['status']=='verified_exact_current_compositional_receipt' and replay['receipt_sha256']==r['receipt_sha256'] and replay['proposal_status']==r['status'] and replay['syntax_candidate_admitted']==r['syntax_candidate_admitted'] and not any(replay[k] for k in FALSE if k!='classic_weights'),'exact replay mismatch')
  if i==0:
   tam=copy_dict(r);tam['receipt_sha256']='0'*64;request(replays[1],{'op':'a9s-compose-replay','text':q,'receipt':tam});require(read(replays[1])['ok'] is False,'tampered app receipt accepted')
  t=read(p.with_suffix('.transport.json'));require(t['exit']==0,'failed proposal transport');times.append(t['elapsed_s']);stats['position']=i+1;rows.append(stats)
 require(len(rows)==8,'incomplete raw denominator')
 # Summary carries prior fixed abstention unchanged and matches exact replay.
 for q,row,s in zip(qs,rows,summary['authored_queries']):require(s['question']==q and s['A9r_prior_status']=='abstain_resource_limit' and s['status']==row['status'] and s['admitted']==row['admitted'] and s['exact_replay'] is True,'summary omitted or changed comparator row')
 return {'schema':'idea-a9s-independent-authored-raw-receipt-audit-v1','whole_authored_denominator':8,'actual_replay_verified':8,'administrative_no_index_refusals':len(controls),'tampered_replay_refusal_verified':True,'prior_a9r_resource_refusals':8,'prior_a9r_admitted':0,'partition_available_count':sum(r['partition_available'] for r in rows),'actual_status_counts':dict(collections.Counter(r['status'] for r in rows)),'actual_admitted_count':sum(r['admitted'] for r in rows),'complete_search_count':sum(r['complete_search'] for r in rows),'median_cold_proposal_s':statistics.median(times),'rows':rows,'independent_human_test':False,'semantic_score':None}

def copy_dict(d):return json.loads(C(d))
def main():
 a=argparse.ArgumentParser();a.add_argument('--out',type=P,required=True);a.add_argument('--protocol',type=P,required=True);a.add_argument('--receipt',type=P,required=True);x=a.parse_args();v=check_directory(x.out,x.protocol)
 with x.receipt.open('xb') as f:f.write(C(v)+b'\n')
 print(json.dumps({k:y for k,y in v.items() if k!='rows'},sort_keys=True))
if __name__=='__main__':main()
