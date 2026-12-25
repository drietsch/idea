#!/usr/bin/env python3
"""Actual sealed-bank route smoke on existing invented scenes/labels only."""
import argparse,copy,hashlib,json,pathlib,subprocess
P=pathlib.Path
ap=argparse.ArgumentParser();ap.add_argument("engine");ap.add_argument("db");ap.add_argument("out");a=ap.parse_args()
out=P(a.out);out.mkdir(parents=True,exist_ok=False)
db=P(a.db);f=json.loads((P(__file__).parent/"authored-fixture.json").read_text())
def canon(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False)
def raw(s):return hashlib.sha256(s.encode()).hexdigest()
def sha(v):return raw(canon(v))
def rpc(op,ok=True,**kw):
    r=subprocess.run([a.engine,str(db),"serve"],input=canon({"op":op,**kw})+'\n',
        encoding="utf-8",capture_output=True,check=True)
    y=json.loads(r.stdout);assert y["ok"]==ok,(op,y)
    return y.get("result") if ok else y.get("error")
def save(n,v):
    (out/(n+'.json')).write_text(json.dumps(v,ensure_ascii=False,indent=2))
    return v
def audit():
    r=subprocess.run([a.engine,str(db),"snapshot-audit"],encoding="utf-8",capture_output=True,check=True)
    return json.loads(r.stdout)
def physical():
    return {p.relative_to(db.parent).as_posix():hashlib.sha256(p.read_bytes()).hexdigest() for p in db.parent.rglob('*') if p.is_file() and not p.name.endswith('.lock')}
sentence=f['sentence'];id=f['inquiry_id'];domain=raw(f['domain_custodian_receipt_text'])
syn=save('syntax',rpc('nat-count-syntax-propose',sentence=sentence))
assert syn['status']=='syntax_candidates_require_attestation' and len(syn['candidates'])==1,syn
candidate=syn['candidates'][0]
def projection(row):
    sc=row['structured_rep'];s={'source_id':f['source_id'],'source_kind':f['source_kind'],
        'artifact_sha256':raw(f['artifact_receipt_text']),'license_sha256':raw(f['license_receipt_text']),
        'row_sha256':raw(row['row_id']),'group_sha256':raw(row['presentation_group_id']),'sentence_sha256':raw(sentence),
        'scene_sha256':sha(sc),'candidate_id':candidate['candidate_id'],'construction_id':candidate['construction_id'],
        'scope':'whole_scene','membership_contract':'nlvr_literal_shape_color_v1','complete_scene_attested':True,
        'whole_scene_scope_attested':True,'literal_membership_attested':True,
        'attestation_sha256':raw(f['projection_custodian_receipt_prefix']+row['row_id'])}
    req={'sentence':sentence,'candidate_id':candidate['candidate_id'],'structured_rep':sc,'source':s}
    # No label fields reach projection. Only this call verifies complete IDs.
    p=rpc('nat-count-scene-project',request=req);assert p['status']=='conditional_complete_count_world_verified',p
    return req,p
def observe(row,req,p):
    s=req['source']
    aa={'source_id':s['source_id'],'source_kind':s['source_kind'],'artifact_sha256':s['artifact_sha256'],'license_sha256':s['license_sha256'],
        'row_sha256':s['row_sha256'],'group_sha256':s['group_sha256'],'scene_sha256':p['scene_sha256'],'projection_sha256':sha(p),
        'syntax_projection_sha256':p['syntax_projection_sha256'],'sentence_sha256':p['source_sha256'],'candidate_id':p['candidate_id'],
        'construction_id':p['construction_id'],'source_custodian_receipt_sha256':s['attestation_sha256'],'source_domain_receipt_sha256':domain,
        'annotation_custodian_receipt_sha256':raw(f['annotation_custodian_receipt_prefix']+row['row_id']),
        'truth':row['invented_truth'],'attestation':'caller_attested_grounded_count_annotation_v1'}
    return {'measurement_id':row['measurement_id'],'projection_request':req,'projection_receipt':p,
        'row_id':row['row_id'],'presentation_group_id':row['presentation_group_id'],
        'annotation_receipt':aa,'annotation_receipt_sha256':sha(aa),'persist_measurement':True}
before=audit()
rows=f['rows']
projected=[projection(row) for row in rows]
def bank_row(req,p,partition):
    s=req['source']
    return {'row_sha256':s['row_sha256'],'group_sha256':s['group_sha256'],
        'sentence_sha256':p['source_sha256'],'scene_sha256':p['scene_sha256'],
        'candidate_id':p['candidate_id'],'construction_id':p['construction_id'],
        'projection_sha256':sha(p),'syntax_projection_sha256':p['syntax_projection_sha256'],
        'source_custodian_receipt_sha256':s['attestation_sha256'],'partition':partition}
bank=sorted([bank_row(req,p,'reserved_confirmation' if i==4 else 'acquisition') for i,(req,p) in enumerate(projected)],key=lambda r:r['row_sha256'])
req,p=projected[0]
start={'projection_request':req,'projection_receipt':p,'row_id':rows[0]['row_id'],
       'presentation_group_id':rows[0]['presentation_group_id'],'source_domain_receipt_sha256':domain,'persist_inquiry':True,
       'eligible_manifest_sha256':sha(bank),'bank':bank,'bank_sha256':sha(bank)}
bad=copy.deepcopy(start);bad['bank_sha256']='0'*64
rpc('nat-count-grounded-start',ok=False,id=id,spec=bad)
bad=copy.deepcopy(start);bad['bank']=list(reversed(bank));bad['bank_sha256']=sha(bad['bank'])
rpc('nat-count-grounded-start',ok=False,id=id,spec=bad)
bad=copy.deepcopy(start);bad['projection_request'],bad['projection_receipt']=projected[4]
bad['row_id']=rows[4]['row_id'];bad['presentation_group_id']=rows[4]['presentation_group_id']
rpc('nat-count-grounded-start',ok=False,id=id,spec=bad)
assert audit()==before
rt=save('root',rpc('nat-count-grounded-start',id=id,spec=start));assert rt['grounded_root']['sealed_bank']['bank_sha256']==sha(bank)
before_measure=audit()
req,p=projected[4];reserved=observe(rows[4],req,p)
rpc('nat-count-grounded-observe',ok=False,id=id,request=reserved)
# Changing the partition outside the sealed graph cannot make a row admissible.
assert audit()==before_measure
receipts=[]
for i,(row,(req,p)) in enumerate(zip(rows[:4],projected[:4])):
    m=observe(row,req,p)
    r=rpc('nat-count-grounded-observe',id=id,request=m)
    receipts.append((m,r['measurement_receipt']))
    save(f'observe-{i}',r)
    assert r['records_appended']==2
status=save('status',rpc('nat-count-grounded-status',id=id))
assert status['linked_measurement_count']==4 and status['nat_status']['remaining_count']==1
assert status['nat_status']['status']=='ready_for_activation'
activated=save('activate',rpc('nat-count-activate',id=id));assert activated['human_binding_confirmation_required']
after=audit();phys=physical()
for i,(m,r) in enumerate(receipts):
    v=save(f'verify-{i}',rpc('nat-count-grounded-verify',id=id,request=m,receipt=r))
    assert v['status']=='verified_exact_historical_grounded_measurement_receipt'
rpc('nat-count-grounded-observe',ok=False,id=id,request=reserved)
assert audit()==after and physical()==phys
summary={'scope':'synthetic authored control only','sealed_bank_rows':len(bank),'acquisition_rows':4,
         'reserved_rows':1,'reserved_measurement_refused':True,'exact_historical_replays':len(receipts),
         'appended_records':after['records']-before['records'],'non_lock_files_read_only_unchanged':len(phys),
         'world_commitment':False,'human_binding_confirmation_required':True}
save('SUMMARY',summary);print(canon(summary))
