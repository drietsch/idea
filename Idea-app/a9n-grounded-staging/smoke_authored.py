#!/usr/bin/env python3
"""Actual linked Nat acquisition smoke on invented scenes/labels only."""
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
rows=f['rows'];req,p=projection(rows[0]);save('projection-0',p)
start={'projection_request':req,'projection_receipt':p,'row_id':rows[0]['row_id'],
       'presentation_group_id':rows[0]['presentation_group_id'],'source_domain_receipt_sha256':domain,'persist_inquiry':True}
root=save('start',rpc('nat-count-grounded-start',id=id,spec=start))
assert root['linked_measurement_count']==0 and root['nat_status']['root']['opaque_symbol_sha256']==p['construction_symbol_sha256']
assert audit()['records']==before['records']+2
m0=observe(rows[0],req,p)
bad=copy.deepcopy(m0);bad['annotation_receipt']['truth']=True
fail=rpc('nat-count-grounded-observe',ok=False,id=id,request=bad)
assert 'annotation packet digest mismatch' in fail,fail
bad=copy.deepcopy(m0);bad['annotation_receipt']['candidate_id']='natc-'+raw('fabricated-candidate');bad['annotation_receipt_sha256']=sha(bad['annotation_receipt'])
rpc('nat-count-grounded-observe',ok=False,id=id,request=bad)
rpc('nat-count-observe',ok=False,id=id,request={})
assert audit()['records']==before['records']+2
r0=save('observe-0',rpc('nat-count-grounded-observe',id=id,request=m0))
assert r0['records_appended']==2
save('verify-0',rpc('nat-count-grounded-verify',id=id,request=m0,receipt=r0['measurement_receipt']))
rpc('nat-count-grounded-verify',ok=False,id=id,request=m0,receipt=r0)
forged=copy.deepcopy(r0['measurement_receipt']);forged['nat_status']={'status':'human_meaning_claimed'}
rpc('nat-count-grounded-verify',ok=False,id=id,request=m0,receipt=forged)
rpc('nat-count-grounded-observe',ok=False,id=id,request=m0)
for i,row in enumerate(rows[1:],1):
    req,p=projection(row);save(f'projection-{i}',p)
    r=save(f'observe-{i}',rpc('nat-count-grounded-observe',id=id,request=observe(row,req,p)))
    assert r['records_appended']==2
st=save('linked-status',rpc('nat-count-grounded-status',id=id))
assert st['linked_measurement_count']==5 and st['nat_status']['remaining_count']==1
assert st['nat_status']['active_unknown_measurements']==1 and st['nat_status']['status']=='ready_for_activation'
assert audit()['records']==before['records']+2+10
activated=save('activate',rpc('nat-count-activate',id=id));assert activated['human_binding_confirmation_required'] and not activated['human_semantics_acquired']
after=audit();phys=physical()
cold=save('cold-status',rpc('nat-count-grounded-status',id=id))
assert cold['stored_link_replay_verified'] and cold['nat_status']['status']=='active_finite_count_program'
hist=save('historical-verify',rpc('nat-count-grounded-verify',id=id,request=m0,receipt=r0['measurement_receipt']))
assert hist['projection_receipt_replayed'] and hist['stored_link_replay_verified'] and hist['human_binding_confirmation_required']
assert audit()==after and physical()==phys
summary={'scope':'synthetic authored control only','root_records':2,'measurement_records':10,
 'known_groups':st['nat_status']['active_known_groups'],'unknown':st['nat_status']['active_unknown_measurements'],
 'remaining_programs':st['nat_status']['remaining_count'],'provisional_finite_activation':True,
 'stored_link_replay_verified':True,'historical_projection_receipt_replayed':True,
 'source_graph_records_before':before['records'],'source_graph_records_after':after['records'],
 'non_lock_files_read_only_unchanged':len(phys),'world_commitment':False,'human_binding_confirmation_required':True}
save('SUMMARY',summary);print(canon(summary))
