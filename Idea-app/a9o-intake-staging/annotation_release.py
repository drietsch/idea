#!/usr/bin/env python3
"""Separate source-only HUMAN bank and exact row annotation release adapter.
Never run release without root explicit authorization of immutable eligible bank and selected acquisition rows.
No runtime write: emits private guarded requests only. No reserved label access.
"""
import hashlib,json,os,pathlib,re,sys
import intake,scan
sha=intake.sha; jd=intake.jd; raw=intake.raw; canon=intake.canon; ART=intake.ART; LIC=intake.LIC; DOMAIN=intake.DOMAIN

def verify_manifest(directory):
 manifest_path=directory/'SEALED-ELIGIBLE-MANIFEST.json'; m=intake.load(manifest_path)
 if m.get('schema')!='a9o-private-label-blind-projection-manifest-v1' or m.get('source_domain_receipt_sha256')!=DOMAIN or m.get('labels_seen')!=False or m.get('feedback_executed')!=False:raise ValueError('not completed label-blind manifest')
 actual={f.name for f in directory.iterdir() if f.is_file() and f.name!='SEALED-ELIGIBLE-MANIFEST.json'}
 if set(m['files'])!=actual:raise ValueError('sealed exact file inventory mismatch')
 for name,h in m['files'].items():intake.pinned(directory/name,h)
 summary=intake.load(directory/'SUMMARY.json')
 if summary.get('projection_completion')!=True or summary.get('physical_companions_unchanged')!=True or summary.get('labels_seen')!=False or summary.get('feedback_executed')!=False:raise ValueError('incomplete or mutated candidate')
 eligible={}
 for r in map(json.loads,(directory/'ALL-PROJECTION-RECEIPTS-private.jsonl').open('rb')):
  if not r['eligible']:continue
  k=raw(r['id']); q=r['projection_request'];p=r['projection_receipt'];s=r['source_custodian_receipt'];v=r['projection_verify']
  if k in eligible or r['partition'] not in ('acquisition','reserved_confirmation') or q['source']['row_sha256']!=k or q['source']['group_sha256']!=raw(r['group']) or q['source']['attestation_sha256']!=jd(s) or s['raw_source_line_sha256']=='' or p['request_sha256']!=jd(q) or v['status']!='verified_exact_conditional_count_projection' or v['receipt_id']!=p['receipt_id'] or p['status']!='conditional_complete_count_world_verified' or p['label_seen']!=False:raise ValueError('eligible row mismatch')
  eligible[k]=r
 mm={x['row_sha256']:x for x in m['eligible_rows']}
 if len(mm)!=len(m['eligible_rows']) or set(mm)!=set(eligible):raise ValueError('eligible inventory mismatch')
 for k,r in eligible.items():
  if mm[k]!={'row_sha256':k,'group_sha256':raw(r['group']),'partition':r['partition'],'construction_id':r['construction_id'],'projection_sha256':jd(r['projection_receipt']),'source_custodian_receipt_sha256':jd(r['source_custodian_receipt'])}:raise ValueError('eligible manifest row receipt mismatch')
 return sha(manifest_path.read_bytes()),eligible

def bank_row(r):
 p=r['projection_receipt'];q=r['projection_request'];s=r['source_custodian_receipt']
 return {'row_sha256':raw(r['id']),'group_sha256':raw(r['group']),'sentence_sha256':p['source_sha256'],'scene_sha256':p['scene_sha256'],'candidate_id':p['candidate_id'],'construction_id':r['construction_id'],'projection_sha256':jd(p),'syntax_projection_sha256':p['syntax_projection_sha256'],'source_custodian_receipt_sha256':jd(s),'partition':r['partition']}
def build_bank(eligible,cid):
 rows=sorted((bank_row(r) for r in eligible.values() if r['construction_id']==cid),key=lambda x:x['row_sha256'])
 if not rows or len(rows)>36 or len({r['group_sha256'] for r in rows})!=len(rows) or len({r['row_sha256'] for r in rows})!=len(rows) or {r['partition'] for r in rows}!={'acquisition','reserved_confirmation'}:raise ValueError('invalid whole inquiry bank')
 return rows

def bank_receipt(directory,cid):
 h,e=verify_manifest(directory);bank=build_bank(e,cid);first=next(r for r in bank if r['partition']=='acquisition');r=e[first['row_sha256']];p=r['projection_receipt'];s=r['projection_request']['source'];binding={'construction_id':cid,'scope':'whole_scene','membership_contract':'nlvr_literal_shape_color_v1','max_count':24,'supplied_domain_sha256':p['domain_receipt']['domain_sha256'],'source_domain_receipt_sha256':DOMAIN,**{k:s[k] for k in ('source_id','source_kind','artifact_sha256','license_sha256')}}
 return {'schema':'a9o-external-custodian-eligible-bank-v1','eligible_manifest_sha256':h,'construction_id':cid,'inquiry_id':'natg-'+jd(binding),'binding':binding,'bank':bank,'bank_sha256':jd(bank),'source_domain_receipt_sha256':DOMAIN,'labels_seen':False}
def start_spec(directory,b):
 if b!=bank_receipt(directory,b['construction_id']):raise ValueError('bank receipt mismatch')
 _,e=verify_manifest(directory);first=next(r for r in b['bank'] if r['partition']=='acquisition');r=e[first['row_sha256']]
 return {'inquiry_id':b['inquiry_id'],'start_spec':{'projection_request':r['projection_request'],'projection_receipt':r['projection_receipt'],'row_id':r['id'],'presentation_group_id':r['group'],'source_domain_receipt_sha256':DOMAIN,'persist_inquiry':True,'eligible_manifest_sha256':b['eligible_manifest_sha256'],'bank':b['bank'],'bank_sha256':b['bank_sha256']}}

def label_column(line):
 # Only invoke for exact approved selected row after raw line digest verified.
 # Decode ONLY label field; evals/sentence/objects remain opaque.
 i=scan.ws(line,0); assert line[i]==123;i+=1;seen=set();found=None
 while True:
  i=scan.ws(line,i)
  if line[i]==125:break
  j=scan.string_end(line,i);k=json.loads(line[i:j]);i=scan.ws(line,j)
  if k in seen or line[i]!=58:raise ValueError('invalid exact row schema')
  seen.add(k);i=scan.ws(line,i+1);j=scan.value_end(line,i)
  if k=='label':
   x=json.loads(line[i:j]);
   if type(x)==bool or x is None:found=(x,sha(line[i:j]))
   elif type(x)==str and x in ('true','false'):found=(x=='true',sha(line[i:j]))
   else:raise ValueError('unsupported original label transport')
  i=scan.ws(line,j)
  if line[i]==44:i+=1;continue
  if line[i]==125:break
  raise ValueError('invalid row delimiter')
 if seen!=scan.ROW_KEYS or found is None:raise ValueError('label source schema mismatch')
 return found

def release(directory,bank_file,candidate_auth_file,next_file,auth_file,out):
 # Authorization must explicitly name exact manifest SHA and exact bank, exact
 # inquiry and approved acquisition row digest(s). No broad/unbounded release.
 m,e=verify_manifest(directory); b=intake.load(bank_file); a=intake.load(auth_file); ca=intake.load(candidate_auth_file); next_receipt=intake.load(next_file); sealed=intake.load(directory/'SEALED-ELIGIBLE-MANIFEST.json')
 if sealed['authorization_sha256']!=sha(candidate_auth_file.read_bytes()) or a.get('candidate_auth_sha256')!=sealed['authorization_sha256'] or a.get('candidate_binary_sha256')!=ca['binary_sha256'] or a.get('candidate_freeze_sha256')!=ca['root_durable_freeze_archive_sha256'] or a.get('next_selection_receipt_sha256')!=sha(next_file.read_bytes()):raise ValueError('candidate/selection authorization mismatch')
 if a.get('inquiry_id')!=b.get('inquiry_id') or next_receipt.get('id')!=a.get('inquiry_id') or next_receipt.get('status')!='distinguishing_count_available' or next_receipt.get('label_seen_by_selector')!=False or not isinstance(next_receipt.get('selection'),dict) or next_receipt['selection'].get('count')!=a.get('expected_count'):raise ValueError('must be exact current runtime informative selection')
 if a.get('schema')!='a9o-root-exact-acquisition-row-label-release-v1' or a.get('root_authorized_label_release')!=True or a.get('reserved_confirmation_labels_authorized')!=False or a.get('eligible_manifest_sha256')!=m or a.get('eligible_bank_receipt_sha256')!=sha(bank_file.read_bytes()) or a.get('bank_sha256')!=b['bank_sha256'] or a.get('source_artifact_sha256')!=ART or a.get('source_domain_receipt_sha256')!=DOMAIN or b!=bank_receipt(directory,b['construction_id']):raise ValueError('missing exact root label release authorization')
 authorized=a.get('approved_acquisition_row_sha256',[])
 if len(authorized)!=1 or a.get('phase')!='acquisition':raise ValueError('one exact acquisition row authorization required')
 if any(k not in e or e[k]['partition']!='acquisition' or e[k]['construction_id']!=b['construction_id'] for k in authorized):raise ValueError('unauthorized or reserved row')
 if e[authorized[0]]['count']!=a['expected_count'] or e[authorized[0]]['projection_receipt']['count']!=a['expected_count']:raise ValueError('selected count mismatch')
 remaining=a.get('remaining_acquisition_row_sha256',[])
 if not remaining or len(remaining)!=len(set(remaining)) or any(k not in e or e[k]['partition']!='acquisition' or e[k]['construction_id']!=b['construction_id'] for k in remaining):raise ValueError('invalid remaining acquisition set')
 at_count=[k for k in remaining if e[k]['count']==a['expected_count']]
 if not at_count or authorized[0]!=min(at_count,key=lambda k:intake.order('row:'+e[k]['id'])):raise ValueError('non-deterministic selected row')
 if out.exists():raise ValueError('refuse overwrite')
 train=intake.ROOT/'Phase40-preflight/train.json';intake.pinned(train,ART);intake.pinned(intake.ROOT/'Phase40-preflight/LICENSE-source.md',LIC)
 byline={e[k]['source_custodian_receipt']['raw_source_line_sha256']:k for k in authorized}
 if len(byline)!=len(authorized):raise ValueError('duplicate label row source')
 # Reads byte transport and matches SHA only for unselected rows.
 labels={}
 with train.open('rb') as f:
  for line in f:
   h=sha(line)
   if h not in byline:continue
   k=byline[h]
   if k in labels:raise ValueError('duplicate exact source line')
   r=e[k]; x=scan.select_row(line)
   if x['identifier']!=r['id'] or jd(x['structured_rep'])!=r['projection_receipt']['scene_sha256']:raise ValueError('selected source row identity mismatch')
   labels[k]=label_column(line)
 if set(labels)!=set(authorized):raise ValueError('exact selected source labels missing')
 out.mkdir(mode=0o700,parents=True)
 for k in authorized:
  r=e[k]; p=r['projection_receipt'];q=r['projection_request'];s=q['source'];v,z=labels[k]
  cust={'schema':'a9o-external-custodian-exact-row-annotation-v1','eligible_manifest_sha256':m,'bank_sha256':b['bank_sha256'],'bank_receipt_sha256':sha(bank_file.read_bytes()),'authorization_sha256':sha(auth_file.read_bytes()),'candidate_binary_sha256':a['candidate_binary_sha256'],'candidate_freeze_sha256':a['candidate_freeze_sha256'],'next_selection_receipt_sha256':sha(next_file.read_bytes()),'expected_count':a['expected_count'],'source_artifact_sha256':ART,'license_sha256':LIC,'raw_source_line_sha256':r['source_custodian_receipt']['raw_source_line_sha256'],'raw_label_transport_sha256':z,'row_sha256':k,'group_sha256':raw(r['group']),'sentence_sha256':p['source_sha256'],'scene_sha256':p['scene_sha256'],'candidate_id':p['candidate_id'],'construction_id':r['construction_id'],'projection_sha256':jd(p),'syntax_projection_sha256':p['syntax_projection_sha256'],'source_custodian_receipt_sha256':s['attestation_sha256'],'source_domain_receipt_sha256':DOMAIN,'truth':v,'partition':'acquisition'}
  ann={k:s[k] for k in ('source_id','source_kind','artifact_sha256','license_sha256','row_sha256','group_sha256','scene_sha256','sentence_sha256','candidate_id','construction_id')};ann.update({'projection_sha256':jd(p),'syntax_projection_sha256':p['syntax_projection_sha256'],'source_custodian_receipt_sha256':s['attestation_sha256'],'source_domain_receipt_sha256':DOMAIN,'annotation_custodian_receipt_sha256':jd(cust),'truth':v,'attestation':'caller_attested_grounded_count_annotation_v1'})
  req={'measurement_id':'natm-'+k,'projection_request':q,'projection_receipt':p,'row_id':r['id'],'presentation_group_id':r['group'],'annotation_receipt':ann,'annotation_receipt_sha256':jd(ann),'persist_measurement':True}
  intake.write(out/('ANNOTATION-'+k+'.json'),{'inquiry_id':a['inquiry_id'],'annotation_custodian_receipt':cust,'guarded_observe_request':req})
 intake.write(out/'RELEASE-RECEIPT.json',{'schema':'a9o-private-exact-row-label-release-v1','eligible_manifest_sha256':m,'bank_sha256':b['bank_sha256'],'authorization_sha256':sha(auth_file.read_bytes()),'released_count':len(authorized),'authorized_row_sha256':authorized,'reserved_labels_seen':False,'feedback_executed':False,'files':{p.name:sha(p.read_bytes()) for p in out.iterdir()}})
 print(json.dumps({'released_count':len(authorized),'reserved_labels_seen':False,'feedback_executed':False}))
if __name__=='__main__':
 mode=sys.argv[1]
 if mode=='bank' and len(sys.argv)==5:intake.write(pathlib.Path(sys.argv[4]),bank_receipt(pathlib.Path(sys.argv[2]),sys.argv[3]))
 elif mode=='start' and len(sys.argv)==5:intake.write(pathlib.Path(sys.argv[4]),start_spec(pathlib.Path(sys.argv[2]),intake.load(pathlib.Path(sys.argv[3]))))
 elif mode=='release' and len(sys.argv)==8:release(*map(pathlib.Path,sys.argv[2:]))
 else:raise SystemExit('bank ELIGIBLE_DIR CONSTRUCTION_ID OUT | start ELIGIBLE_DIR BANK_RECEIPT OUT | release ELIGIBLE_DIR BANK_RECEIPT CANDIDATE_AUTH NEXT_RECEIPT ROOT_ROW_AUTH PRIVATE_OUT')
