#!/usr/bin/env python3
"""Prospective exact 41-cohort TRAIN syntax proposal only; never labels, scenes, answer or learning."""
import collections,hashlib,json,os,pathlib,re,subprocess,sys
ROOT=pathlib.Path.cwd();HERE=pathlib.Path(__file__).resolve().parent; SOURCE=ROOT/'Idea-app/a9p-clevr-staging-v2'
sys.path.insert(0,str(SOURCE));import train_scan as src
from range_transport import H,C,sha_file,json_once,require
EXPECTED=41; PREFLIGHT='fb6936148b9ab9142ff9de63e9759500782c0961f1dfa5939c9f9472f065aff6'; COHORT='584d5855659c48e8b75192327710745557846fb75c290f138604ed896dbb22f8'; LEX='eacc7ad83157a4331cc7ce68e6c267fef0a958b5037606fcbf8fb3c5def27399'; TRANSPORT='c4f53c97e4694ccaa50d8580ebfff5e150426a9f46c2ff7a73f6948b8173ef14'; HUMAN='ea2577f8e31689132a5c24c3545de3084226f1a0939427c89b25477836889cd4'; SOURCE_SCAN='5ed62c8a613aa16b9125e21493395d172b6cb997e02af910c0fba657b9b0244c'
BINARY='7624559b424615798c1529a8d98cf4e0d0d90716140fe6a0467e86dd208504f2'; CANDIDATE='07aad85998f415f0eea374484f2ad98ddc87f04361d9e8963181cee80ab4b127'; CANDIDATE_MANIFEST='40ddfbea37fd61f336b28740a5dd9dbc681d53ff750d4f0fc2074064b70e991f'; TREE='7efc41ebc80c1cd7c42688046181c3dc470a654eae774996886c8d8d77dac94f'; LOGICAL='fb964665dac1f5af6b72289690ed63e9f49f2a7437d6e4fc2a72948483adfe34'
def load(p):return json.loads(p.read_bytes())
def jd(x):return H(C(x))
def raw(s):return H(s.encode())
def pin(p,h):require(sha_file(p)==h,'exact pin mismatch: '+p.name)
def choose_cohorts(cohorts,rows,expected=EXPECTED):
 # Recompute preregistered exact raw cohort feasibility from the sealed label-blind rows.
 c=json.loads(C(src.feasibility(rows,'exact_surface_cohort')));require(c==cohorts,'exact cohort metadata recomputation mismatch')
 eligible=[x for x in cohorts if x['minimal_multi_bin_feasible']]
 require(len(eligible)==expected and all(len(x['acquisition_count_bins'])>=2 and x['reserved_groups']>0 for x in eligible),'fixed complete cohort denominator mismatch')
 by=collections.defaultdict(list)
 for r in rows:by[r['exact_surface_cohort']].append(r)
 result=[]
 for e in sorted(eligible,key=lambda x:x['cohort_sha256']):
  k=e['cohort_sha256']; rs=[r for r in by[k] if r['partition']=='acquisition'];require(rs and all(r['question_raw_sha256']==k for r in rs),'exact surface cohort missing acquisition occurrence')
  # One acquisition occurrence supplies identical exact text; no reserve row recovery.
  r=min(rs,key=lambda x:(x['question_byte_start'],x['row_id_sha256']))
  result.append({'cohort_sha256':k,'representative_row_sha256':r['row_id_sha256'],'raw_row_sha256':r['raw_row_sha256'],'question_byte_start':r['question_byte_start'],'question_byte_end':r['question_byte_end'],'metadata_acquisition_groups':e['acquisition_groups'],'metadata_reserved_groups':e['reserved_groups'],'metadata_acquisition_count_bin_count':len(e['acquisition_count_bins']),'metadata_strong_zero_multi_bin':e['zero_and_multi_bin_feasible']})
 require(len({x['cohort_sha256'] for x in result})==expected,'duplicate exact cohort')
 return result
def recover_question(body,r):
 s,e=r['question_byte_start'],r['question_byte_end'];require(type(s)==int and type(e)==int and 0<=s<e<=len(body) and H(body[s:e])==r['raw_row_sha256'],'original exact source row byte range mismatch')
 f=src.fields(body,s,e);require('question' in f and 'answer' in f,'exact Human source fields missing')
 # ONLY question payload decoded. Answer/program/other payloads remain offsets.
 x=src.decode_selected(body,f,{'question'})['question'];require(type(x)==str and raw(x)==r['cohort_sha256'],'exact raw question surface digest mismatch')
 return {**r,'question':x}
def prepare(auth,preflight,transport,out):
 a=load(auth)
 require(a.get('schema')=='idea-a9p-root-syntax-cohort-prepare-authorization-v1' and a.get('root_authorized_exact_question_recovery') is True and a.get('answer_decode_authorized') is False and a.get('functional_program_decode_authorized') is False and a.get('model_invocation_authorized') is False and a.get('validation_test_member_access_authorized') is False and a.get('a9k_population_access_authorized') is False,'missing exact read-only question-recovery authorization')
 require(a.get('controller_sha256')==sha_file(pathlib.Path(__file__).resolve()) and a.get('protocol_sha256')==sha_file(HERE/'PROTOCOL.md') and a.get('preflight_manifest_sha256')==PREFLIGHT and a.get('transport_receipt_sha256')==TRANSPORT and a.get('source_train_scan_sha256')==SOURCE_SCAN and a.get('candidate_archive_sha256')==CANDIDATE,'source freeze/preflight/candidate pins mismatch')
 require(bool(re.fullmatch('[0-9a-f]{64}',a.get('source_only_freeze_archive_sha256',''))),'missing durable controller source freeze')
 pin(SOURCE/'train_scan.py',SOURCE_SCAN);pin(preflight/'PREFLIGHT-MANIFEST.json',PREFLIGHT);pin(preflight/'COHORT-FEASIBILITY-private.json',COHORT);pin(preflight/'LEXICAL-FEASIBILITY-private.jsonl',LEX);pin(transport/'TRAIN-MEMBER-TRANSPORT-RECEIPT.json',TRANSPORT)
 m=load(preflight/'PREFLIGHT-MANIFEST.json');require(m['answers_decoded'] is False and m['functional_programs_decoded'] is False and m['candidate_selection_executed'] is False,'preflight boundary mismatch')
 for k,h in m['files'].items():pin(preflight/k,h)
 cohort=load(preflight/'COHORT-FEASIBILITY-private.json')['exact_surface_cohort'];rows=list(map(json.loads,(preflight/'LEXICAL-FEASIBILITY-private.jsonl').open('rb')));plan=choose_cohorts(cohort,rows);tr=load(transport/'TRAIN-MEMBER-TRANSPORT-RECEIPT.json')
 require(tr['members']['human_train']['raw_member_sha256']==HUMAN and tr['answer_functional_program_decoded'] is False and tr['validation_test_member_data_read'] is False,'train-only source mismatch')
 p=transport/'human_train.json';pin(p,HUMAN);body=p.read_bytes()
 out.mkdir(mode=0o700,parents=True,exist_ok=False);json_once(out/'FIXED-COHORT-PLAN-private.json',plan)
 items=[recover_question(body,r) for r in plan];require(len(items)==EXPECTED,'full fixed input missing')
 fd=os.open(out/'INPUT-41-private.jsonl',os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
 with os.fdopen(fd,'wb') as f:
  for x in items:f.write(C(x)+b'\n')
 rec={'schema':'idea-a9p-exact-41-question-input-seal-v1','prepared_rows':len(items),'authorization_sha256':sha_file(auth),'preflight_manifest_sha256':PREFLIGHT,'transport_receipt_sha256':TRANSPORT,'candidate_archive_sha256':CANDIDATE,'source_only_freeze_archive_sha256':a['source_only_freeze_archive_sha256'],'files':{x.name:sha_file(x) for x in out.iterdir()},'answer_program_decoded':False,'model_invoked':False,'reserve_rows_recovered':False}
 json_once(out/'INPUT-SEAL.json',rec);print(json.dumps({'prepared_rows':len(items),'input_sha256':rec['files']['INPUT-41-private.jsonl'],'input_seal_sha256':sha_file(out/'INPUT-SEAL.json'),'model_invoked':False,'answer_program_decoded':False},sort_keys=True))

def physical(db):return {str(p.relative_to(db.parent)):sha_file(p) for p in db.parent.rglob('*') if p.is_file() and not p.name.endswith('.idea.lock')}
def audit(bin,db):
 x=subprocess.run([str(bin),str(db),'snapshot-audit'],capture_output=True,timeout=60,check=True)
 return json.loads(x.stdout)
def candidate_response(q,p):
 require(p.get('schema')=='idea-a9p-count-question-syntax-proposals-v1' and p.get('source_sha256')==raw(q),'proposal source/schema mismatch')
 for k,v in {'answer':None,'numeric_value_assigned':False,'answer_token_parse':False,'label_seen':False,'human_semantics_acquired':False,'whole_scene_scope_verified':False,'world_commitment':False,'raw_text_persisted':False,'selected_candidate':None,'interpretation_exhaustive':False,'query_kind_supplied_not_grounded':True}.items():require(p.get(k,object()) is v,'proposal forbidden semantics flag: '+k)
 candidates=p['candidates'];rivals=p['competing_locative_candidates'];require(type(candidates)==list and type(rivals)==list and type(p['candidate_count'])==int and p['candidate_count']==len(candidates),'proposal count shape mismatch')
 ids=set();data=q.encode()
 for c in candidates+rivals:
  pr=c['projection'];con=c['construction'];cid=c['construction_id'];id_=c['candidate_id'];require(id_ not in ids and cid=='natq-scope-'+jd(con) and id_=='natq-'+jd(pr) and pr['construction_id']==cid and pr['source_sha256']==raw(q),'proposal digest mismatch')
  ids.add(id_);require(c['source_backed_syntax_only'] is True and c['candidate_selected'] is False and c['answer'] is None and c['human_semantics_acquired'] is False and c['world_commitment'] is False and pr['answer'] is None and pr['numeric_value_assigned'] is False and pr['answer_token_parse'] is False and pr['whole_scope_independently_verified'] is False and pr['scope_requires_attestation'] is True and con['outer_numeric_semantics_supplied'] is False,'candidate semantics boundary mismatch')
  require(c['scope']==pr['scope']==con['scope'] and c['scope'] in ('whole_scene','unresolved_locative'),'candidate scope mismatch')
  for span in pr['role_spans'].values():
   if span is not None:
    a,b=span['start_byte'],span['end_byte'];require(type(a)==int and type(b)==int and 0<=a<b<=len(data) and data[a:b].decode()==span['surface'],'candidate role span mismatch')
  op=pr['role_spans']['operator_span'];require(c['opaque_symbol_sha256']==raw(op['surface'])==con['opaque_symbol_sha256'] and pr['dependency_evidence'] and pr['lexical_evidence'],'candidate source evidence missing')
 status=p['status'];require(status in ('syntax_candidates_require_attestation','abstain_ambiguous_source_backed_syntax','abstain_unresolved_or_unsupported_question','abstain_resource_limit'),'unknown proposal status')
 if status=='syntax_candidates_require_attestation':require(len(candidates)==1 and not rivals and candidates[0]['scope']=='whole_scene','unique candidate status mismatch')
 return status

def infer(auth,inputs,bin,db,candidate_manifest,out):
 a=load(auth);seal=load(inputs/'INPUT-SEAL.json');cm=load(candidate_manifest)
 require(a.get('schema')=='idea-a9p-root-exact-41-syntax-proposal-authorization-v1' and a.get('root_authorized_syntax_proposals_only') is True and a.get('answer_decode_authorized') is False and a.get('functional_program_decode_authorized') is False and a.get('projection_authorized') is False and a.get('training_authorized') is False and a.get('validation_test_member_access_authorized') is False and a.get('a9k_population_access_authorized') is False,'missing exact syntax-only runtime authorization')
 require(a.get('controller_sha256')==sha_file(pathlib.Path(__file__).resolve()) and a.get('protocol_sha256')==sha_file(HERE/'PROTOCOL.md') and a.get('candidate_archive_sha256')==CANDIDATE and a.get('candidate_manifest_sha256')==CANDIDATE_MANIFEST and a.get('binary_sha256')==BINARY and a.get('input_seal_sha256')==sha_file(inputs/'INPUT-SEAL.json') and a.get('input_sha256')==sha_file(inputs/'INPUT-41-private.jsonl'),'candidate/input authorization mismatch')
 require(seal['schema']=='idea-a9p-exact-41-question-input-seal-v1' and seal['prepared_rows']==EXPECTED and seal['model_invoked'] is False and seal['answer_program_decoded'] is False and seal['reserve_rows_recovered'] is False and seal['candidate_archive_sha256']==CANDIDATE,'input seal not label blind')
 for k,v in seal['files'].items():pin(inputs/k,v)
 pin(bin,BINARY);pin(candidate_manifest,CANDIDATE_MANIFEST);require(cm['source_tree_sha256']==TREE and cm['graph_records']==5703 and cm['graph_logical_sha256']==LOGICAL and physical(db)==cm['companion_sha256'],'wrong frozen candidate clone')
 items=list(map(json.loads,(inputs/'INPUT-41-private.jsonl').open('rb')));require(len(items)==EXPECTED and len({x['cohort_sha256'] for x in items})==EXPECTED and [x['cohort_sha256'] for x in items]==sorted(x['cohort_sha256'] for x in items),'fixed input denominator/order mismatch')
 before=audit(bin,db);require(before['records']==5703 and before['logical_sha256']==LOGICAL and physical(db)==cm['companion_sha256'],'cold graph audit mismatch');out.mkdir(mode=0o700,parents=True,exist_ok=False);json_once(out/'PRE-AUDIT-private.json',before)
 statuses=collections.Counter();errors=0
 for i,r in enumerate(items):
  q=r['question'];require(raw(q)==r['cohort_sha256'],'input surface digest mismatch');name=f'CASE-{i:03d}';req={'op':'nat-count-question-syntax-propose','question':q}
  json_once(out/(name+'-START.json'),{'index':i,'cohort_sha256':r['cohort_sha256'],'request_sha256':jd(req),'timeout_seconds':60,'no_retry':True})
  row={'index':i,'cohort_sha256':r['cohort_sha256'],'request_sha256':jd(req)}
  try:
   p=subprocess.run([str(bin),str(db),'serve'],input=C(req)+b'\n',stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=60)
   require(p.returncode==0 and len(p.stdout.splitlines())==1,'runtime execution failed')
   x=json.loads(p.stdout);require(x.get('ok') is True,'runtime refused proposal operation');row['proposal']=x['result'];status=candidate_response(q,row['proposal']);statuses[status]+=1;row['status']=status
  except Exception as ex:
   errors+=1;row['status']='terminal_protocol_or_execution_error';row['error_type']=type(ex).__name__;statuses[row['status']]+=1
  json_once(out/(name+'-FINAL-private.json'),row)
 after=audit(bin,db);require(after==before and physical(db)==cm['companion_sha256'],'read-only syntax proposal graph mutation');json_once(out/'POST-AUDIT-private.json',after)
 require(len(list(out.glob('CASE-*-FINAL-private.json')))==EXPECTED and len(list(out.glob('CASE-*-START.json')))==EXPECTED,'full fixed execution denominator missing')
 summary={'schema':'idea-a9p-41-exact-train-question-syntax-diagnostic-v1','planned':EXPECTED,'terminal_rows':EXPECTED,'valid_proposal_rows':EXPECTED-errors,'statuses':dict(sorted(statuses.items())),'unique_conditional_syntax_candidates':statuses['syntax_candidates_require_attestation'],'all_protocol_rows_valid':errors==0,'source_previously_text_exposed':True,'development_only':True,'semantic_projection_invoked':False,'answer_program_decoded':False,'scene_input_sent':False,'training_executed':False,'human_semantics_acquired':False,'physical_companions_unchanged':True,'logical_graph_unchanged':True}
 json_once(out/'SUMMARY.json',summary);json_once(out/'EXECUTION-MANIFEST.json',{'schema':'idea-a9p-exact-41-syntax-diagnostic-manifest-v1','authorization_sha256':sha_file(auth),'input_seal_sha256':sha_file(inputs/'INPUT-SEAL.json'),'candidate_binary_sha256':BINARY,'candidate_archive_sha256':CANDIDATE,'files':{x.name:sha_file(x) for x in out.iterdir()},'all_terminal':True,'answers_decoded':False,'training_executed':False})
 print(json.dumps(summary,sort_keys=True))
if __name__=='__main__':
 if len(sys.argv)==6 and sys.argv[1]=='prepare':prepare(*map(lambda x:pathlib.Path(x).resolve(),sys.argv[2:]))
 elif len(sys.argv)==8 and sys.argv[1]=='infer':infer(*map(lambda x:pathlib.Path(x).resolve(),sys.argv[2:]))
 else:raise SystemExit('prepare AUTH PREFLIGHT TRANSPORT PRIVATE_OUT | infer AUTH INPUT_DIR BIN DB CANDIDATE_MANIFEST PRIVATE_OUT')
