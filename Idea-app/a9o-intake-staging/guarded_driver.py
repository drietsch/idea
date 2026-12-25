#!/usr/bin/env python3
"""Source-only guarded runtime start and next-selection driver. No label loader or observe operation."""
import json,pathlib,subprocess,sys
import intake,annotation_release as release
sha=intake.sha;jd=intake.jd;canon=intake.canon;raw=intake.raw

def inputs(directory,bank_file,start_file,candidate_auth,bin):
 m,e=release.verify_manifest(directory);b=intake.load(bank_file);start=intake.load(start_file);ca=intake.load(candidate_auth);sealed=intake.load(directory/'SEALED-ELIGIBLE-MANIFEST.json')
 if b!=release.bank_receipt(directory,b['construction_id']) or start!=release.start_spec(directory,b) or m!=b['eligible_manifest_sha256'] or sha(candidate_auth.read_bytes())!=sealed['authorization_sha256'] or sha(bin.read_bytes())!=ca['binary_sha256'] or ca['root_authorized_label_blind_intake']!=True or ca['labels_authorized']!=False:raise ValueError('exact eligible bank/candidate/source mismatch')
 return e,b,start,ca

# Rust sha(&struct) preserves declared struct field order; sha(Value) sorts keys.
LINEAGE_FIELDS="source_id source_kind artifact_sha256 license_sha256 row_sha256 group_sha256 scene_sha256 sentence_sha256 projection_sha256 syntax_projection_sha256 candidate_id construction_id source_custodian_receipt_sha256 source_domain_receipt_sha256 source_lineage_sha256 projection_request_sha256 projection_receipt_id".split()
BANK_ROW_FIELDS="row_sha256 group_sha256 sentence_sha256 scene_sha256 candidate_id construction_id projection_sha256 syntax_projection_sha256 source_custodian_receipt_sha256 partition".split()
ROOT_FIELDS="schema id binding_sha256 core_root_sha256 scope membership_contract max_count supplied_domain_sha256 construction_symbol_sha256 opaque_symbol_sha256 first_projection sealed_bank".split()
LINK_FIELDS="schema id ordinal measurement_id grounded_root_sha256 core_observation_sha256 previous_link_history_sha256 typed_world_sha256 projection annotation_custodian_receipt_sha256 annotation_receipt_sha256".split()
def ordered(x,fields):
 if set(x)!=set(fields):raise ValueError('runtime struct field set mismatch')
 return {k:x[k] for k in fields}
def struct_sha(x):return sha(json.dumps(x,ensure_ascii=False,separators=(',',':'),allow_nan=False).encode())
def root_sha(g):
 a=ordered(g,ROOT_FIELDS);a['first_projection']=ordered(g['first_projection'],LINEAGE_FIELDS);b=ordered(g['sealed_bank'],['eligible_manifest_sha256','bank','bank_sha256']);b['bank']=[ordered(r,BANK_ROW_FIELDS) for r in b['bank']];a['sealed_bank']=b;return struct_sha(a)
def links_sha(links):
 a=[]
 for l in links:
  x=ordered(l,LINK_FIELDS);x['projection']=ordered(l['projection'],LINEAGE_FIELDS);a.append(x)
 return struct_sha(a)

def check_status(b,s):
 g=s['grounded_root']; bank=g['sealed_bank']; links=s['grounded_links']; n=s['nat_status']
 if s['status']!='grounded_count_inquiry_replayed' or s['grounded_root_sha256']!=root_sha(g) or s['link_history_sha256']!=links_sha(links) or g['id']!=b['inquiry_id'] or g['binding_sha256']!=jd(b['binding']) or bank!={'eligible_manifest_sha256':b['eligible_manifest_sha256'],'bank':b['bank'],'bank_sha256':b['bank_sha256']} or s['linked_measurement_count']!=len(links) or n['measurement_count']!=len(links) or s['human_binding_confirmation_required']!=True or s['human_semantics_acquired']!=False or s['world_commitment']!=False:raise ValueError('runtime bank/grounded replay mismatch')
 used=set(); groups=set(); allowed={r['row_sha256']:r for r in b['bank'] if r['partition']=='acquisition'}
 for l in links:
  p=l['projection'];k=p['row_sha256'];g=p['group_sha256']
  if k not in allowed or k in used or g in groups or l['measurement_id']!='natm-'+k or g!=allowed[k]['group_sha256']:raise ValueError('runtime link outside acquisition or duplicate')
  used.add(k);groups.add(g)
 return used

def pick(e,b,used,selection):
 remaining=sorted(r['row_sha256'] for r in b['bank'] if r['partition']=='acquisition' and r['row_sha256'] not in used)
 counts=sorted({e[k]['count'] for k in remaining}); chosen=None
 if selection is not None:
  c=selection['count']; slots=[k for k in remaining if e[k]['count']==c]
  if not slots:raise ValueError('runtime selected unavailable count')
  chosen=min(slots,key=lambda k:intake.order('row:'+e[k]['id']))
 return remaining,counts,chosen

def start(directory,bank_file,start_file,candidate_auth,bin,db,auth_file,out):
 e,b,sp,ca=inputs(directory,bank_file,start_file,candidate_auth,bin);a=intake.load(auth_file)
 if a.get('schema')!='a9o-root-guarded-start-authorization-v1' or a.get('root_authorized_guarded_start')!=True or a.get('labels_authorized')!=False or a.get('candidate_auth_sha256')!=sha(candidate_auth.read_bytes()) or a.get('eligible_manifest_sha256')!=b['eligible_manifest_sha256'] or a.get('bank_receipt_sha256')!=sha(bank_file.read_bytes()) or a.get('start_spec_sha256')!=sha(start_file.read_bytes()) or a.get('inquiry_id')!=b['inquiry_id'] or intake.physical(db)!=ca['companion_sha256']:raise ValueError('unguarded/wrong clone start')
 out.mkdir(mode=0o700,parents=True,exist_ok=False);req={'op':'nat-count-grounded-start','id':b['inquiry_id'],'spec':sp['start_spec']};intake.write(out/'START-REQUEST.json',req)
 result=intake.call(bin,db,req);intake.write(out/'START-RESULT.json',result)
 if check_status(b,result):raise ValueError('fresh start not measurement-free')
 cold=intake.call(bin,db,{'op':'nat-count-grounded-status','id':b['inquiry_id']});intake.write(out/'COLD-STATUS.json',cold)
 if cold!=result or check_status(b,cold):raise ValueError('cold start replay mismatch')
 audit=json.loads(subprocess.run([str(bin),str(db),'snapshot-audit'],check=True,capture_output=True,timeout=60).stdout);intake.write(out/'SNAPSHOT-AUDIT.json',audit)
 if audit['records']!=ca['graph_records']+2:raise ValueError('unexpected start record delta')
 intake.write(out/'START-RECEIPT.json',{'schema':'a9o-private-runtime-guarded-start-receipt-v1','inquiry_id':b['inquiry_id'],'eligible_manifest_sha256':b['eligible_manifest_sha256'],'bank_sha256':b['bank_sha256'],'authorization_sha256':sha(auth_file.read_bytes()),'candidate_binary_sha256':ca['binary_sha256'],'candidate_freeze_sha256':ca['root_durable_freeze_archive_sha256'],'graph_records':audit['records'],'graph_logical_sha256':audit['logical_sha256'],'physical_companion_sha256':intake.physical(db),'measurement_count':0,'labels_seen':False,'feedback_executed':False,'files':{p.name:sha(p.read_bytes()) for p in out.iterdir()}})
 print(json.dumps({'status':'guarded_start_replayed','records':audit['records'],'labels_seen':False,'feedback_executed':False}))

def next_step(directory,bank_file,start_file,candidate_auth,bin,db,start_receipt,out):
 e,b,sp,ca=inputs(directory,bank_file,start_file,candidate_auth,bin);st=intake.load(start_receipt)
 if st.get('schema')!='a9o-private-runtime-guarded-start-receipt-v1' or st['inquiry_id']!=b['inquiry_id'] or st['eligible_manifest_sha256']!=b['eligible_manifest_sha256'] or st['bank_sha256']!=b['bank_sha256'] or st['candidate_binary_sha256']!=ca['binary_sha256']:raise ValueError('missing approved exact start')
 out.mkdir(mode=0o700,parents=True,exist_ok=False);before=intake.physical(db);status=intake.call(bin,db,{'op':'nat-count-grounded-status','id':b['inquiry_id']});used=check_status(b,status);intake.write(out/'CURRENT-STATUS.json',status)
 remaining,counts,_=pick(e,b,used,None);req={'op':'nat-count-next','id':b['inquiry_id'],'request':{'available_counts':counts}};intake.write(out/'NEXT-REQUEST.json',req)
 result=intake.call(bin,db,req);intake.write(out/'NEXT-RESULT.json',result)
 if result['id']!=b['inquiry_id'] or result['history_sha256']!=status['nat_status']['history_sha256'] or result['label_seen_by_selector']!=False or intake.physical(db)!=before:raise ValueError('runtime next replay or graph mutation mismatch')
 remaining,counts,k=pick(e,b,used,result['selection']);proposal={'schema':'a9o-private-next-acquisition-row-proposal-v1','inquiry_id':b['inquiry_id'],'candidate_auth_sha256':sha(candidate_auth.read_bytes()),'candidate_binary_sha256':ca['binary_sha256'],'candidate_freeze_sha256':ca['root_durable_freeze_archive_sha256'],'eligible_manifest_sha256':b['eligible_manifest_sha256'],'eligible_bank_receipt_sha256':sha(bank_file.read_bytes()),'bank_sha256':b['bank_sha256'],'source_artifact_sha256':intake.ART,'source_domain_receipt_sha256':intake.DOMAIN,'next_selection_receipt_sha256':sha((out/'NEXT-RESULT.json').read_bytes()),'remaining_acquisition_row_sha256':remaining,'available_counts':counts,'selected_acquisition_row_sha256':k,'expected_count':result['selection']['count'] if k is not None else None,'measurement_count':len(used),'root_authorized_label_release':False,'reserved_confirmation_labels_authorized':False,'labels_opened_by_driver':False,'feedback_executed':False,'physical_companions_unchanged':True}
 intake.write(out/'NEXT-ROW-PROPOSAL.json',proposal);print(json.dumps({'status':result['status'],'available_count_bins':len(counts),'remaining_acquisition_rows':len(remaining),'expected_count':proposal['expected_count'],'labels_opened_by_driver':False}))
if __name__=='__main__':
 if len(sys.argv)!=10 or sys.argv[1] not in ('start','next'):raise SystemExit('start|next ELIGIBLE_DIR BANK START_SPEC CANDIDATE_AUTH BIN WRITE_DB ROOT_START_AUTH|START_RECEIPT OUT')
 (start if sys.argv[1]=='start' else next_step)(*map(lambda a:pathlib.Path(a).resolve(),sys.argv[2:]))
