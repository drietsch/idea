#!/usr/bin/env python3
"""A9o label-blind development intake, exact historical train only. No label loader."""
import collections, hashlib, json, os, pathlib, re, shutil, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
ROOT=pathlib.Path.cwd(); STAGE=ROOT/'Idea-app/a9o-intake-staging'; META=ROOT/'Idea-app/a9n-scene-metadata-private'
sys.path.insert(0,str(ROOT/'Idea-app/a9n-scene-metadata-staging'))
import scan
ART=scan.PINS['Phase40-preflight/train.json']; LIC=scan.PINS['Phase40-preflight/LICENSE-source.md']; DOMAIN='5ef1ef9c29fa1e92ca796f4bfe418d98d7b69b7debb237992ff5768b4da7e7df'; AUDIT='06fcc932faa46b859cf55d1ae273b6fbf162cd17f0ce6f3d2478fac2a0e5cc1d'
SENTENCES=ROOT/'Idea-app/a9j-human-skeleton-private-recovered/TRAIN-SENTENCES-private.jsonl'; SENTENCES_SHA='bf512366911cf2539b339d7339e10879dd7fbc808d3bd7aef557d73d6e1d093e'; SCENE_REGISTRY='586b3e7e6d90dc8c0ca9aee7a9510d77022f49e6f6541c2b5e871ff7a012ac67'
SALT='idea-a9o-train-development-2026-12-25-v1'; MAX_SENTENCES=256; MAX_CONSTRUCTIONS=4; MAX_GROUPS=36; RESERVE_MOD=5; TIMEOUT=60
sha=scan.sha; canon=scan.canon; jd=lambda x:sha(canon(x)); raw=lambda x:sha(x.encode())
# Pure surface over-approximation, opaque single Unicode alphanumeric middle token.
# No numeral dictionary/aliases. Optional terminal period and surrounding whitespace.
PAT=re.compile(r'^\s*there\s+(?:is|are)\s+([^\W_]+)\s+(?:(black|yellow|blue)\s+)?(circles?|squares?|triangles?)\s*\.?\s*$',re.I)
# A9n parser alphanumeric rule; finite present BE agreement is checked by actual EWT.
SHAPES={'circle':'circle','circles':'circle','square':'square','squares':'square','triangle':'triangle','triangles':'triangle'}; COLORS={'black':'Black','yellow':'Yellow','blue':'#0099ff'}
def lex(s):
 m=PAT.fullmatch(s)
 if not m or not m.group(1).isalnum():return None
 token,color,shape=m.groups()
 if shape.lower() not in SHAPES or (color and color.lower() not in COLORS):return None
 return {'opaque_token_sha256':raw(token),'attributes':[{'kind':'shape','value':SHAPES[shape.lower()]}]+([{'kind':'color','value':COLORS[color.lower()]}] if color else [])}
def order(x):return raw(SALT+'\x00'+x)
def reservation(g):return int(order('reserve:'+g),16)%RESERVE_MOD==0
def physical(db):
 # Exact clean dedicated clone dir, including separate WordNet companions; lock excludes only.
 return {str(p.relative_to(db.parent)):sha(p.read_bytes()) for p in sorted(db.parent.rglob('*')) if p.is_file() and not p.name.endswith('.idea.lock')}
def write(p,x):
 fd=os.open(p,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
 with os.fdopen(fd,'wb') as f:f.write(canon(x)+b'\n')
def jsonl(p,rows):
 fd=os.open(p,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
 with os.fdopen(fd,'wb') as f:
  for x in rows:f.write(canon(x)+b'\n')
def load(p):return json.loads(p.read_bytes())
def pinned(path,digest):
 if sha(path.read_bytes())!=digest:raise ValueError('pinned source mismatch: '+path.name)
def authorized(freeze,bin,db):
 f=load(freeze)
 if f.get('root_authorized_label_blind_intake')!=True or f.get('labels_authorized')!=False or f.get('schema')!='idea-a9o-integrated-candidate-intake-authorization-v1':raise ValueError('missing explicit integrated frozen candidate authorization')
 if f.get('binary_sha256')!=sha(bin.read_bytes()) or f.get('companion_sha256')!=physical(db) or f.get('intake_source_sha256')!=sha(pathlib.Path(__file__).read_bytes()) or f.get('protocol_sha256')!=sha((STAGE/'PROTOCOL.md').read_bytes()) or f.get('scene_scanner_sha256')!=sha(pathlib.Path(scan.__file__).read_bytes()) or f.get('source_domain_receipt_sha256')!=DOMAIN:raise ValueError('candidate/source/DB freeze mismatch')
 if not re.fullmatch('[0-9a-f]{64}',f.get('candidate_source_tree_sha256','')) or not re.fullmatch('[0-9a-f]{64}',f.get('root_durable_freeze_archive_sha256','')):raise ValueError('missing exact durable root freeze pin')
 if f.get('raw_train_sha256')!=ART or f.get('sentence_stream_sha256')!=SENTENCES_SHA:raise ValueError('wrong source authorization')
 return f

def independent_world(scene,attributes):
 scan.verify_scene(scene); u=set();members=set();s=set();c=set(); totals=[]
 for b,box in enumerate(scene):
  totals.append(len(box))
  for i,obj in enumerate(box):
   ident=f'box-{b}-object-{i}';u.add(ident)
   for a in attributes:
    if a['kind']=='shape' and obj['type']==a['value']:s.add(ident)
    if a['kind']=='color' and obj['color']==a['value']:c.add(ident)
 members=s if len(attributes)==1 else s&c
 counts=[sum(x.startswith(f'box-{b}-') for x in members) for b in range(3)]
 return {'scope':'whole_scene','complete_ids':sorted(u),'members':sorted(members),'complete_membership':True},totals,counts

def validate_proposal(sentence,l,p):
 if p.get('schema')!='idea-a9n-count-syntax-proposals-v1' or p.get('source_sha256')!=raw(sentence):raise ValueError('proposal source mismatch')
 c=p.get('candidates',[])
 if p.get('status')!='syntax_candidates_require_attestation' or len(c)!=1:return None
 a=c[0]; pr=a['projection']; con=a['construction']
 if a['candidate_id']!='natc-'+jd(pr) or a['construction_id']!='natc-scope-'+jd(con) or a['scope']!='whole_scene' or con['scope']!='whole_scene' or pr['scope']!='whole_scene' or a['opaque_symbol_sha256']!=l['opaque_token_sha256'] or pr['restrictor_attributes']!=l['attributes'] or pr['scope_requires_attestation']!=True or pr['numeric_value_assigned']!=False or con['outer_numeric_semantics_supplied']!=False or a['semantic_family'] is not None or not a['source_backed_syntax_only'] or a['world_commitment'] is not False or pr['local_membership_contract_supplied'] is not True:raise ValueError('proposal digest/opaque semantics mismatch')
 data=sentence.encode()
 for span in pr['role_spans'].values():
  if span is not None and (not 0<=span['start_byte']<span['end_byte']<=len(data) or data[span['start_byte']:span['end_byte']].decode()!=span['surface']):raise ValueError('exact role span mismatch')
 if raw(pr['role_spans']['operator_span']['surface'])!=l['opaque_token_sha256'] or not pr['dependency_evidence'] or not pr['lexical_evidence']:raise ValueError('missing exact syntax witness')
 return a

def selection(items):
 # One representative per actual presentation globally per inquiry; choose
 # deterministic round-robin across counts, then independently reserve group role.
 by=collections.defaultdict(list)
 for r in items:by[r['construction_id']].append(r)
 ranking=sorted(by,key=lambda k:(-len({r['count'] for r in by[k]}),-len({r['group'] for r in by[k]}),order('construction:'+k)))[:MAX_CONSTRUCTIONS]
 selected=[]
 for cid in ranking:
  rows=by[cid]; slots=collections.defaultdict(list)
  for r in sorted(rows,key=lambda x:order('row:'+x['id'])):slots[(reservation(r['group']),r['count'])].append(r)
  # First select confirmation groups (cap 7 of 36), then training groups (remaining 29);
  # globally group role predetermined, no label or receipt-dependent refill.
  used=set()
  for role,cap in ((True,7),(False,29)):
   buckets=[k for k in sorted(slots,key=lambda k:(k[1],k[0])) if k[0]==role]
   count=0
   while count<cap and any(slots[k] for k in buckets):
    for k in buckets:
     while slots[k] and slots[k][0]['group'] in used:slots[k].pop(0)
     if not slots[k] or count>=cap:continue
     r=dict(slots[k].pop(0));used.add(r['group']);r['partition']='reserved_confirmation' if role else 'acquisition';selected.append(r);count+=1
 return selected,ranking

def call(bin,db,req):
 # Each exact local CLI request closes Store before receipt; no request includes label/eval.
 r=subprocess.run([str(bin),str(db),'serve'],input=canon(req)+b'\n',stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=TIMEOUT)
 if r.returncode or len(r.stdout.splitlines())!=1:raise RuntimeError('candidate execution failed')
 x=json.loads(r.stdout)
 if x.get('ok')!=True:raise RuntimeError('candidate refused operation')
 return x['result']

def make_request(r,a,auth):
 source={'schema':'a9o-source-custodian-row-attestation-v1','source_artifact_sha256':ART,'license_sha256':LIC,'raw_source_line_sha256':r['raw_line_sha256'],'row_sha256':raw(r['id']),'group_sha256':raw(r['group']),'sentence_sha256':raw(r['sentence']),'scene_sha256':jd(r['scene']),'candidate_id':a['candidate_id'],'construction_id':a['construction_id'],'syntax_projection_sha256':jd(a['projection']),'domain_metadata_sha256':DOMAIN,'independent_metadata_audit_sha256':AUDIT,'candidate_freeze_sha256':auth['root_durable_freeze_archive_sha256'],'scope':'whole_scene_supplied_development_hypothesis','label_seen':False}
 req={'sentence':r['sentence'],'candidate_id':a['candidate_id'],'structured_rep':r['scene'],'source':{'source_id':'cornell-nlvr-v1-train','source_kind':'caller_attested_grounded_count_observation','artifact_sha256':ART,'license_sha256':LIC,'row_sha256':raw(r['id']),'group_sha256':raw(r['group']),'sentence_sha256':raw(r['sentence']),'scene_sha256':jd(r['scene']),'candidate_id':a['candidate_id'],'construction_id':a['construction_id'],'scope':'whole_scene','membership_contract':'nlvr_literal_shape_color_v1','complete_scene_attested':True,'whole_scene_scope_attested':True,'literal_membership_attested':True,'attestation_sha256':jd(source)}}
 return req,source

def validate_projection(r,a,req,receipt,v):
 w,totals,counts=independent_world(r['scene'],a['projection']['restrictor_attributes'])
 if receipt['status']!='conditional_complete_count_world_verified':return False
 core=dict(receipt);rid=core.pop('receipt_id');d=receipt['domain_receipt'];
 if rid!='natcs-'+jd(core) or receipt['request_sha256']!=jd(req) or receipt['syntax_projection_sha256']!=jd(a['projection']) or receipt['source_lineage_sha256']!=jd(req['source']) or receipt['scene_sha256']!=jd(r['scene']) or receipt['source_sha256']!=raw(r['sentence']) or receipt['opaque_symbol_sha256']!=a['opaque_symbol_sha256'] or receipt['construction_id']!=a['construction_id'] or receipt['candidate_id']!=a['candidate_id'] or d['domain_sha256']!=jd(d['domain']) or d['domain']['historical_train_label_blind_metadata']['metadata_summary_sha256']!=DOMAIN or receipt['world']!=w or receipt['box_total_counts']!=totals or receipt['box_member_counts']!=counts or receipt['count']!=len(w['members']) or receipt['label_seen']!=False or receipt['world_commitment']!=False or receipt['measurement_written']!=False or receipt['numeral_interpreted']!=False or receipt['independent_membership_replay']!=True:raise ValueError('projection independent verification mismatch')
 if v.get('status')!='verified_exact_conditional_count_projection' or v.get('receipt_id')!=rid or v.get('request_sha256')!=jd(req) or v.get('independent_membership_replay')!=True or v.get('measurement_written')!=False:raise ValueError('runtime verification mismatch')
 return True

def intake(freeze,bin,db,out):
 auth=authorized(freeze,bin,db) # BEFORE raw sentence access or selection
 if out.exists():raise ValueError('output already exists, not overwritten')
 out.mkdir(mode=0o700,parents=True)
 for p,h in scan.PINS.items():pinned(ROOT/p,h)
 pinned(SENTENCES,SENTENCES_SHA);pinned(META/'METADATA-SUMMARY.json',DOMAIN);pinned(META/'INDEPENDENT-AUDIT.json',AUDIT);pinned(META/'SCENE-REGISTRY-private.jsonl',SCENE_REGISTRY)
 registry={r['identifier']:r for r in map(json.loads,(ROOT/'Idea-app/a9j-human-intake-private/ALL-SOURCE-REGISTRY-private.jsonl').open('rb'))}
 rows=[]; reason=collections.Counter(); observed=set(); sr={}
 with SENTENCES.open('rb') as txt,(ROOT/'Phase40-preflight/train.json').open('rb') as scenes,(META/'SCENE-REGISTRY-private.jsonl').open('rb') as scene_reg:
  for sline,line,rline in zip(txt,scenes,scene_reg,strict=True):
   s=json.loads(sline); scene=scan.select_row(line); r=json.loads(rline); i=s['identifier'];g=s['presentation_group'];sentence=s['sentence'];rep=scene['structured_rep']
   if i in observed or i!=scene['identifier'] or registry[i]['presentation_group']!=g or raw(sentence)!=registry[i]['source_sentence_sha256'] or r['identifier_sha256']!=raw(i) or r['presentation_sha256']!=raw(g) or r['scene_sha256']!=jd(rep):raise ValueError('exact row/scene/sentence join mismatch')
   observed.add(i); l=lex(sentence); reason['lexically_eligible' if l else 'lexically_ineligible']+=1
   sr[i]={'id_sha256':raw(i),'group_sha256':raw(g),'sentence_sha256':raw(sentence),'raw_source_line_sha256':sha(line),'scene_sha256':jd(rep),'lexical_eligible':l is not None}
   if l:rows.append({'id':i,'group':g,'sentence':sentence,'scene':rep,'raw_line_sha256':sha(line),'lex':l})
 if len(observed)!=12410 or observed!=set(registry):raise ValueError('source denominator mismatch')
 jsonl(out/'ALL-SOURCE-ELIGIBILITY-private.jsonl',sr.values())
 sentences=sorted({r['sentence'] for r in rows},key=lambda s:order('sentence:'+s)); tested=sentences[:MAX_SENTENCES];proposals={}; accepted={}; errors=0
 for s in tested:
  try:
   p=call(bin,db,{'op':'nat-count-syntax-propose','sentence':s}); a=validate_proposal(s,lex(s),p);proposals[s]={'proposal':p,'accepted':a is not None};
   if a:accepted[s]=a
  except Exception as e:proposals[s]={'error_kind':type(e).__name__};errors+=1
 jsonl(out/'UNIQUE-SENTENCE-PROPOSALS-private.jsonl',({'sentence_sha256':raw(s),**p} for s,p in proposals.items()))
 candidates=[]
 for r in rows:
  a=accepted.get(r['sentence'])
  if a:
   w,totals,counts=independent_world(r['scene'],a['projection']['restrictor_attributes']);candidates.append({**r,'construction_id':a['construction_id'],'count':len(w['members'])})
 selected,ranked=selection(candidates)
 # Seal complete label-blind selected partition/order BEFORE any candidate projection.
 jsonl(out/'SELECTED-PREPROJECTION-private.jsonl',selected)
 report={'schema':'a9o-label-blind-train-intake-v1','source_rows':len(observed),'lexical_rows':len(rows),'lexical_groups':len({r['group'] for r in rows}),'lexical_unique_sentences':len(sentences),'syntax_proposed_unique_sentences':len(tested),'syntax_unattempted_unique_sentences':len(sentences)-len(tested),'syntax_accepted_unique_sentences':len(accepted),'syntax_errors':errors,'syntax_admitted_rows':len(candidates),'construction_count':len({r['construction_id'] for r in candidates}),'ranked_construction_count':len(ranked),'selected_rows':len(selected),'selected_acquisition':sum(r['partition']=='acquisition' for r in selected),'selected_reserved':sum(r['partition']=='reserved_confirmation' for r in selected),'labels_seen':False,'feedback_executed':False,'projection_completion':False}
 write(out/'PREPROJECTION-SUMMARY.json',report)
 outcomes=[]
 for r in selected:
  a=accepted[r['sentence']]; req,source=make_request(r,a,auth); line={'id':r['id'],'group':r['group'],'partition':r['partition'],'count':r['count'],'construction_id':r['construction_id'],'projection_request':req,'source_custodian_receipt':source}
  try:
   p=call(bin,db,{'op':'nat-count-scene-project','request':req});line['projection_receipt']=p
   v=call(bin,db,{'op':'nat-count-scene-verify','request':req,'receipt':p});line['projection_verify']=v;line['eligible']=validate_projection(r,a,req,p,v)
  except Exception as e:line['eligible']=False;line['error_kind']=type(e).__name__
  outcomes.append(line)
  # durable atomic per-row file, never partial re-response or refill
  write(out/('ROW-'+raw(r['id'])+'.json'),line)
 if physical(db)!=auth['companion_sha256']:raise ValueError('read-only graph changed')
 jsonl(out/'ALL-PROJECTION-RECEIPTS-private.jsonl',outcomes)
 report.update({'projected_rows':len(outcomes),'eligible_projected_rows':sum(r['eligible'] for r in outcomes),'eligible_acquisition':sum(r['eligible'] and r['partition']=='acquisition' for r in outcomes),'eligible_reserved':sum(r['eligible'] and r['partition']=='reserved_confirmation' for r in outcomes),'projection_completion':True,'physical_companions_unchanged':True})
 write(out/'SUMMARY.json',report);write(out/'SEALED-ELIGIBLE-MANIFEST.json',{'schema':'a9o-private-label-blind-projection-manifest-v1','authorization_sha256':sha(freeze.read_bytes()),'source_domain_receipt_sha256':DOMAIN,'files':{p.name:sha(p.read_bytes()) for p in sorted(out.iterdir()) if p.is_file()},'eligible_rows':[{'row_sha256':raw(r['id']),'group_sha256':raw(r['group']),'partition':r['partition'],'construction_id':r['construction_id'],'projection_sha256':jd(r['projection_receipt']),'source_custodian_receipt_sha256':jd(r['source_custodian_receipt'])} for r in outcomes if r['eligible']],'labels_seen':False,'feedback_executed':False})
 print(json.dumps(report,sort_keys=True))
if __name__=='__main__':
 if len(sys.argv)!=5:raise SystemExit('intake.py ROOT-AUTH.json EXACT-BINARY DISPOSABLE-DB PRIVATE-OUT')
 intake(*map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:]))
