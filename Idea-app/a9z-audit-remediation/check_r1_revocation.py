#!/usr/bin/env python3
"""Independent offline check of actual R1 dynamic witness revocation."""
import argparse
import hashlib
import json
from pathlib import Path
import sys
ROOT=Path(__file__).resolve().parents[2]
sys.dont_write_bytecode=True
sys.path.insert(0,str(ROOT/'Idea-app/a9z-staging/integration'))
import audit
audit.json=json
sys.path.insert(0,str(ROOT/'Idea-app/a9z-staging/audit'))
from evidence_audit import LedgerTranscript, require
from store_audit import verify_query

def sha(p):
    with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def check(out):
    active=json.loads((out/'ACQUISITION-FREEZE.json').read_text())['active']
    ledger=LedgerTranscript();target='a9z-control-point_excursion_unknown';focus=None;raw_scene=None;correction=None
    applies=[]
    path=out/'RPC-RECORDS.jsonl'
    for i,line in enumerate(path.open()):
        r=json.loads(line);q=r['request'];x=r['response'];s=x.get('result',{});op=q['op']
        require(i==r['sequence'],'RPC sequence gap')
        if not x['ok']:continue
        if op=='a9z-evidence-ingest'and q['ledger']==target:ledger.accept(target,q['mutations'],s)
        elif op=='evidence-apply'and q['id']==target:
            prior=ledger.scene(target,target);ledger.accept(target,[q['mutation']],s);after=ledger.scene(target,target)
            require(i==1324 and prior['revision']==11 and after['revision']==13,'unexpected actual correction identity/revision')
            correction={'rpc':i,'old_revision':prior['revision'],'old_scene_sha256':prior['scene_digest'],'new_revision':after['revision'],'new_scene_sha256':after['scene_digest'],
                        'superseded_record':q['mutation']['old'],'replacement_record':next(r['Supersession']['replacement']for r in s['records']if r.get('Supersession',{}).get('old')==q['mutation']['old']),
                        'negative_witness_records':[(w['time'],w['record']['record_id'])for v in after['objects'].values()for w in v['negative_transitions']]}
        elif op=='a9z-scene'and q['ledger']==target:
            require(ledger.scene(target,target)==s,'actual full scene differs from independent ledger reconstruction')
            if i==1325:raw_scene=s
        elif op=='a9z-apply'and q['ledger']==target:
            result=verify_query(s,ledger.scene(target,target),active)
            applies.append({'rpc':i,'revision':s['scene_revision'],'answer':result,'scope_pin':s['groundings'][0]['scope']['scope_pin']})
            if i==1326:focus=s
    require(i==1326 and focus is not None and raw_scene is not None and correction is not None,'expected immutable R1 prefix missing')
    typed=ledger.scene(target,target);require(typed==raw_scene,'typed scene value differs')
    try:audit.audit_physical(focus,focus['raw'],raw_scene,active['source_models'],active['learning']['alive'],active['operators'])
    except AssertionError:original_failed=True
    else:raise AssertionError('original frozen sorted-key defect did not reproduce')
    wrong=audit.binding_inventory(focus['raw'],raw_scene);right=audit.binding_inventory(focus['raw'],typed)
    require(wrong!=right==focus['binding_inventory'],'typed alias inventory not equal exact actual receipt')
    audit.audit_physical(focus,focus['raw'],typed,active['source_models'],active['learning']['alive'],active['operators'])
    models=focus['groundings'][0]['evaluation']['interpretation_evaluations']
    require(len(models)==4 and all(m['answer']is None and m['completion']=={'answer':None,'known_true':0,'outcomes':[False,True],'possible_counts':[0,1],'restrictor':1,'unknown':1} and len(m['members'])==1 and m['members'][0]['value']is None and m['members'][0]['supporting_coverage']is None and len(m['members'][0]['supporting_witnesses'])==1 for m in models),'actual null answer/member count evidence differs')
    return {'schema':'a9z-r1-revocation-audit-only-order-defect-v1','actual_store_access':False,'disposable_db_access':False,
        'rpc_log_sha256':sha(path),'frozen_audit_sha256':sha(ROOT/'Idea-app/a9z-staging/integration/audit.py'),
        'original_failure_reproduced':original_failed,'raw_sorted_root_fields':list(raw_scene['evidence'][0]),'typed_root_fields':list(typed['evidence'][0]),
        'actual_alias_hashes':[x['alias']['evidence_id']for x in right['hits']],'incorrect_sorted_value_alias_hashes':[x['alias']['evidence_id']for x in wrong['hits']],
        'correction':correction,'target_applies':applies,'actual_scope_pin':focus['groundings'][0]['scope']['scope_pin'],
        'all_four_raw_model_member_and_count_receipts_verified':True,'current_return_value':focus['answer'],
        'frozen_verifier_accepts_independent_typed_projection':True,'full_actual_gate_completed':False}

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('out',type=Path);a=p.parse_args()
    print(json.dumps(check(a.out),sort_keys=True,indent=2))
