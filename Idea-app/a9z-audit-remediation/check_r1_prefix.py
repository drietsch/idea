#!/usr/bin/env python3
"""Independent offline A9z audit of an actually completed acquisition, six
streams and 24+24 physical/cold receipts followed by a truncated control run.
Only reads recorded RPCs and frozen source evidence. No Store/DB access.
"""
import argparse
import collections
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import sys

ROOT=Path(__file__).resolve().parents[2]
INDEPENDENT=ROOT/'Idea-app/a9z-staging/audit'
INTEGRATION=ROOT/'Idea-app/a9z-staging/integration'
sys.dont_write_bytecode=True
sys.path.insert(0,str(INDEPENDENT))
from evidence_audit import LedgerTranscript, InvalidEvidence, require, project
from oracle_audit import NEW,HOLD,alias_inventory,grounded_aliases,hypothesis_key,complete_signature,teacher
from store_audit import (verify_source_pin,verify_status,verify_query,verify_commitment,check_scope_claims,
    StreamAudit,verify_stream_gate,verify_fixed_observations,scene_pin)
sys.path.insert(0,str(INTEGRATION))
import audit as frozen_audit
frozen_audit.json=json
prior_path=ROOT/'Idea-app/a9y-audit-remediation/postaudit.py'
prior_spec=importlib.util.spec_from_file_location('prior_independent_audit_for_a9z_remediation',prior_path)
prior_audit=importlib.util.module_from_spec(prior_spec);prior_spec.loader.exec_module(prior_audit)


def file_sha(p):
    with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def rows(p):
    with p.open() as f:
        for i,line in enumerate(f):
            r=json.loads(line);require(r['sequence']==i,'non-contiguous actual RPC log')
            yield r

def independent_scene(ledger,request):
    return ledger.scene(request['ledger'],request['world'])

def fixed_keys(freeze):
    d={}
    for x in freeze['denominator']['fixed_actual_samples']:
        a,b=x['interval'];who=f'a9z-actual-held-{a}-{b}-{x["frame"]}-{x["index"]}'
        d[who,HOLD[x['frame']]]={'window':x['interval'],'raw':HOLD[x['frame']],'index':x['index'],'teacher':x['teacher_label']}
    return d

def run(out):
    fr=out/'FROZEN-ACTUAL.json';freeze=json.loads(fr.read_text())
    hashes={k:v for k,v in freeze['source_files'].items()if k.endswith('.py')}
    for k,v in hashes.items():require(file_sha(ROOT/k)==v,'original frozen Python source changed')
    expected=json.loads((ROOT/'Idea-app/a9z-interval-events/AUTHORED-RESULTS.json').read_text())['heldout']
    controls={(x['identity'],x['raw']):x for x in freeze['controls']['static_controls']}
    fixed=fixed_keys(freeze);require(len(fixed)==24,'prospective actual sample denominator changed')
    ledger=LedgerTranscript();inventory=pin=prior_status=old_state=active=None
    points={};point_scenes={};current={};applies=collections.defaultdict(list);physical={};physical_verify={};observed_controls={};closed=[];stream=None
    preactivation=False;refusal_counts=collections.Counter();processed=0;last=0;mutation_revisions=[];stale_receipt_refusals=[];revocation=None
    for row in rows(out/'RPC-RECORDS.jsonl'):
        i=row['sequence'];last=i;processed+=1;q=row['request'];x=row['response'];op=q['op'];r=x.get('result')
        if not x['ok']:
            refusal_counts[op]+=1
            if op=='a9z-scene' and q['ledger'] in ledger.views:
                try:independent_scene(ledger,q)
                except (InvalidEvidence,ValueError,TypeError,KeyError):pass
                else:raise AssertionError(f'actual scene refused independently valid current evidence at RPC {i}')
            elif op=='a9z-verify':
                k=q['ledger'],q['raw'];known=applies.get(k,[])
                # A stale previously valid receipt must differ from the latest
                # independently audited current new revision; a tampered receipt
                # must not be byte-for-byte identical to the current receipt.
                require(k in current and q['receipt']!=current[k],f'actual verify refused exact current receipt at {i}')
                if q['receipt'] in known:stale_receipt_refusals.append(i)
            continue
        if op=='a9x-procedure-inventory':inventory=r
        elif op=='a9z-source-pin':pin=r
        elif op=='a9x-scene':
            prior_audit.check_scene_commit(r)
            require(r['ledger']==q['ledger']and r['manifest']['world']==q['world'],'prior point scene locator mismatch')
            point_scenes[q['ledger'],q['world']]=r
        elif op=='a9y-status':
            prior_status=r;require(pin is not None and inventory is not None,'source pin missing')
            prior=verify_source_pin(pin,inventory,prior_status)
            expected_scenes=[prior_status['root_scene']]+[e['scene']for e in prior_status['events']]
            require(len(point_scenes)==len(expected_scenes) and all(point_scenes[(e['ledger'],e['manifest']['world'])]==e for e in expected_scenes),'all prior actual point-scene reads not tied to active A9y source')
            require(prior_status['root_scene']['scene_digest']==pin['root_scene_digest']and all(x['scene_digest']==point_scenes[(x['ledger'],x['world'])]['scene_digest']for x in pin['history']),'prior scene pins differ')
        elif op in ('a9x-event-apply','a9y-apply'):
            k=json.dumps(q,sort_keys=True);verify_commitment(r)
            expected_point=json.loads((out/'SOURCE-PIN-FREEZE.json').read_text())['point_regression']['a9x'if op=='a9x-event-apply'else'a9y']
            require(r==expected_point and (k not in points or points[k]==r),'old point regression receipt changed')
            points[k]=r
        elif op=='a9z-evidence-ingest':
            ledger.accept(q['ledger'],q['mutations'],r)
        elif op=='evidence-apply':
            ident=q['id'];old=ledger.scene(ident,ident)
            ledger.accept(ident,[q['mutation']],r)
            try:new=ledger.scene(ident,ident)
            except (InvalidEvidence,ValueError,TypeError,KeyError):new=None
            mutation_revisions.append({'rpc':i,'old_revision':old['revision'],'new_revision':r['revision'],'old_scene_sha256':old['scene_digest'],'new_scene_sha256':None if new is None else new['scene_digest']})
        elif op=='evidence-view':
            ledger.cold_view(q['id'],r)
        elif op=='a9z-scene':
            require(independent_scene(ledger,q)==r,f'exact actual scene projection differs at RPC {i}')
        elif op in ('a9z-start','a9z-status','a9z-next','a9z-observe','a9z-challenge','a9z-activate'):
            if r.get('status','').startswith('abstain'):
                require(r.get('answer') is None,'unverified status claimed authority');continue
            if op=='a9z-start':require(old_state is None,'unexpected second actual root')
            result=verify_status(r,inventory,ledger.views,ledger.artifacts,prior_status,old_state,allow_stale=True)
            old_state=r
            if op=='a9z-activate':
                require(result['active'],'actual activation not independently admitted')
                active=r
        elif op=='a9z-apply':
            k=q['ledger'],q['raw'];verify_commitment(r);check_scope_claims(r)
            if 'scene'in r:
                require(active is not None,'preactivation physical authority inventory')
                scene=independent_scene(ledger,q)
                answer=verify_query(r,scene,active)
                if i==1326:
                    # Independent typed reconstruction solves the frozen
                    # sorted-Value field-order bug, not changing the receipt.
                    direct=r['scene']['projected']
                    bad=frozen_audit.binding_inventory(q['raw'],direct)
                    good=frozen_audit.binding_inventory(q['raw'],scene)
                    require(good==r['binding_inventory']and bad!=good,'original typed ordering defect did not reproduce')
                    frozen_audit.audit_physical(r,q['raw'],scene,active['source_models'],active['learning']['alive'],active['operators'])
                    revocation={'rpc':i,'scene_sha256':scene['scene_digest'],'scope_pin':r['groundings'][0]['scope']['scope_pin'],
                                'actual_null_answer':answer is None,'raw_sorted_alias_hashes':[h['alias']['evidence_id']for h in bad['hits']],
                                'typed_verified_alias_hashes':[h['alias']['evidence_id']for h in good['hits']],
                                'all_member_completion_receipts_verified':True}
            else:
                answer=r.get('answer');require(answer is None,'unverified physical response claimed authority')
                if active is None:preactivation=True
                else:
                    # Invalid evidence or invalid raw bound may withhold before
                    # constructing any full groundings. A stale dependency also
                    # withholds; check active current status separately.
                    try:
                        scene=independent_scene(ledger,q)
                        alias_inventory(q['raw'],grounded_aliases(scene))
                    except (InvalidEvidence,ValueError,TypeError,KeyError):pass
                    else:require(old_state['activation']is None or r.get('status','').startswith('abstain_oversized'),'active valid bounded physical response omitted groundings')
            if k in controls and k not in observed_controls:
                require(answer is controls[k]['answer'],f'frozen static control result differs at {i}')
                observed_controls[k]=i
            if k in fixed:
                require(k not in physical,'duplicate precontrol actual heldout application')
                physical[k]=r
            current[k]=r;applies[k].append(r)
        elif op=='a9z-verify':
            k=q['ledger'],q['raw'];require(current[k]==q['receipt']and r['receipt_sha256']==q['receipt']['receipt_sha256'] and r['answer']is q['receipt']['answer'],'successful actual verify did not match current audited receipt')
            if k in fixed:physical_verify[k]=r
        elif op=='a9z-stream-open':
            require(stream is None and active is not None,'nested successful stream or no active policy')
            stream=StreamAudit(r,independent_scene(ledger,q),active)
        elif op=='a9z-stream-batch':
            require(stream is not None,'chunk without pinned manifest');stream.chunk(q['offset'],q['worlds'],r)
        elif op=='a9z-stream-close':
            require(stream is not None,'close without pinned manifest');closed.append(stream.close(r));stream=None
        else:raise AssertionError(f'unaccounted successful actual prefix RPC: {op} at {i}')
    require(processed==1327 and last==1326 and stream is None,'original interrupted R1 transcript differs')
    require(active is not None and active['event_count']==3 and preactivation,'actual acquisition incomplete')
    require(set(observed_controls)==set(controls),'static controls incomplete in R1 prefix')
    require(set(physical)==set(fixed)==set(physical_verify),'actual fixed physical/verify denominator incomplete')
    gate=verify_stream_gate(closed,expected)
    require(gate['authored_fixed_regression_gate_pass'],'complete finite authored regression failed')
    cold={};cold_ver={}
    for row in rows(out/'learned-cold/RPC-RECORDS.jsonl'):
        q=row['request'];x=row['response'];require(x['ok'],'cold actual receipt failure');r=x['result'];k=q['ledger'],q['raw']
        if q['op']=='a9z-apply':
            require(physical[k]==r and k not in cold,'cold exact physical receipt mismatch')
            cold[k]=r
        elif q['op']=='a9z-verify':
            require(cold[k]==q['receipt']and r['receipt_sha256']==q['receipt']['receipt_sha256'],'cold exact verification mismatch');cold_ver[k]=r
        else:raise AssertionError('unexpected cold replay operation')
    require(set(cold)==set(cold_ver)==set(fixed),'cold exact denominator incomplete')
    physical_rows=[dict(fixed[k],ledger=k[0],world=k[0],apply=physical[k],cold_apply=cold[k],verify=cold_ver[k])for k in sorted(fixed)]
    actual=verify_fixed_observations(physical_rows,active,expected,ledger.views,ledger.artifacts)
    require(all(x['teacher']is x['answer'] for x in actual),'actual physical finite expected result differs')
    require(revocation is not None and revocation['actual_null_answer'],'recorded dynamic witness revocation not independently verified')
    return {'schema':'a9z-independent-interrupted-prefix-audit-v1','actual_store_access':False,'disposable_db_access':False,
            'main_rpc':processed,'main_log_sha256':file_sha(out/'RPC-RECORDS.jsonl'),'cold_log_sha256':file_sha(out/'learned-cold/RPC-RECORDS.jsonl'),
            'prior_source':{k:v for k,v in prior.items()if k not in ('operators','models')},'prior_actual_point_scene_receipts':len(point_scenes),
            'actual_teacher_measurements':active['event_count'],'raw_survivors':len(active['learning']['alive']),'all_finite_groups':closed,'finite_gate':gate,
            'actual_A8_observed':len(actual),'actual_A8_correct':sum(x['teacher']is x['answer']for x in actual),'cold_exact_receipts':len(cold),
            'static_controls_independently_replayed':len(observed_controls),'static_control_rpc_sequences':[{'ledger':k[0],'raw':k[1],'rpc':i}for k,i in observed_controls.items()],
            'earlier_exact_receipt_refusals':stale_receipt_refusals,'a8_mutation_revisions':mutation_revisions,'recorded_witness_revocation':revocation,
            'refusals_by_op':dict(refusal_counts),'preactivation_refusal':preactivation,'remaining_dynamic_teacher_stale_controls_not_present':True,
            'full_actual_gate_completed':False,'independent_human_test':False}

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('out',type=Path);a=p.parse_args()
    print(json.dumps(run(a.out),sort_keys=True,indent=2))
