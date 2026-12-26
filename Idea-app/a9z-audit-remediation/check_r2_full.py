#!/usr/bin/env python3
"""Independent complete offline A9z actual audit, including six streams,
24+24 physical/cold receipts and all recorded adversarial controls.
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
from oracle_audit import NEW,HOLD,alias_inventory,grounded_aliases,hypothesis_key,complete_signature,teacher,digest,trace_tables,op_tables,finite_prediction
from store_audit import (verify_source_pin,verify_operator_inventory,verify_status,verify_query,verify_commitment,check_scope_claims,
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

def verify_dynamic_controls(rows,mutations,queries,views,states,initial,active,stream_rows,stale_rejections,prior_status,points,point_counts):
    controls={}
    def mark(name,ok):
        require(bool(ok),'recorded control incomplete/incorrect: '+name);controls[name]=True
    def select(op,**kw):
        return [r for r in rows if r['request']['op']==op and all(r['request'].get(k)==v for k,v in kw.items())]
    def answer_rows(ident):
        return [r for r in select('a9z-apply',ledger=ident) if r['response']['ok']]
    def is_refusal(r):return not r['response']['ok']or r['response']['result'].get('answer')is None
    def result(r):return r['response']['result']
    e='a9z-control-point_excursion_unknown';s='a9z-control-point_stay_unknown'
    e_rows=answer_rows(e);s_rows=answer_rows(s)
    e_trace=[(result(r).get('scene_revision'),result(r)['answer'])for r in e_rows]
    s_trace=[(result(r).get('scene_revision'),result(r)['answer'])for r in s_rows]
    mark('identical_samples_then_witness_or_coverage_revision',(9,None)in e_trace and (11,True)in e_trace and (9,None)in s_trace and (10,False)in s_trace and any(r['sequence']in stale_rejections for r in select('a9z-verify',ledger=e))and any(r['sequence']in stale_rejections for r in select('a9z-verify',ledger=s)))
    er=[(i,x,old,new)for i,(x,old,new)in mutations.items()if x['op']=='correct'and x['replacement']['event']['world']==e]
    mark('positive_witness_revoked_no_false_without_coverage',len(er)==1 and er[0][2]['revision']==11 and er[0][3]['revision']==13 and (13,None)in e_trace and any(r['sequence']>er[0][0] and r['sequence']in stale_rejections for r in select('a9z-verify',ledger=e)))
    sr=[(i,x,old,new)for i,(x,old,new)in mutations.items()if x['op']=='correct'and x['replacement']['event']['world']==s]
    mark('same_label_endpoint_revision_invalidates_and_rechecks_coverage',len(sr)==2 and sr[0][2]['revision']==10 and sr[0][3] is None and sr[1][2]is None and sr[1][3]['revision']==14 and (14,False)in s_trace and any(r['sequence']>sr[0][0] and r['sequence']<sr[1][0] and is_refusal(r)for r in select('a9z-scene',ledger=s))and any(r['sequence']>sr[0][0] and r['sequence']in stale_rejections for r in select('a9z-verify',ledger=s)))
    ident='a9z-control-artifact-hash';attempts=select('evidence-apply',id=ident);vv=select('evidence-view',id=ident)
    bad=[r for r in attempts if not r['response']['ok']]
    good=[r for r in attempts if r['response']['ok']]
    mark('artifact_hash_tamper_atomic',len(bad)==1 and len(vv)==2 and vv[0]['sequence']<bad[0]['sequence']<vv[1]['sequence'] and result(vv[0])==result(vv[1]) and hashlib.sha256(bad[0]['request']['mutation']['artifact']['payload'].encode()).hexdigest()!=bad[0]['request']['mutation']['artifact']['digest'])
    mark('typed_payload_event_mismatch',len(good)==1 and good[0]['sequence']in mutations and mutations[good[0]['sequence']][2]is None and any(r['sequence']>good[0]['sequence'] and not r['response']['ok']for r in select('a9z-scene',ledger=ident))and any(r['sequence']>good[0]['sequence'] and is_refusal(r)for r in answer_rows(ident)))
    tamper=[r for r in select('a9z-verify',ledger='a9z-control-complete-excursion')if not r['response']['ok']]
    mark('physical_query_receipt_tamper',len(tamper)==1 and tamper[0]['request']['receipt']['receipt_sha256'] != __import__('oracle_audit').digest({k:v for k,v in tamper[0]['request']['receipt'].items()if k!='receipt_sha256'}))
    # Exact unsuccessful pinned stream operations must not advance offset.
    require(len(stream_rows)==10,'recorded control stream RPC denominator differs')
    ss=stream_rows
    mark('stream_identity_offset_order_and_size',[x['op']for x in ss[:4]]==['a9z-stream-batch']*4 and all(not x['accepted']and x['offset_before']==0 for x in ss[:4])and ss[0]['request']['stream_id']=='0'*64 and ss[1]['request']['offset']==1 and ss[2]['request']['offset']==0 and ss[3]['request']['offset']==0 and len(ss[3]['request']['worlds'])==4097)
    mark('incomplete_close_no_authority',ss[4]['op']==ss[8]['op']=='a9z-stream-close'and not ss[4]['accepted']and not ss[8]['accepted']and ss[4]['offset_before']==0 and ss[8]['offset_before']==1 and ss[9]['op']=='reopened_apply'and ss[9]['accepted']and ss[9]['answer']is not None)
    mark('read_only_mutation_refused',ss[5]['op']=='evidence-apply' and not ss[5]['accepted']and ss[5]['offset_before']==0 and ss[6]['accepted']and ss[6]['receipt']['offset']==0 and ss[6]['receipt']['next_offset']==1)
    mark('stream_duplicate_slice_refused',ss[7]['op']=='a9z-stream-batch'and not ss[7]['accepted']and ss[7]['offset_before']==1 and ss[7]['request']==ss[6]['request'])
    tr={r['request']['request']['teacher']['id']:r for r in select('a9z-challenge')}
    bad=tr['a9z-bad-teacher'];conf=tr['a9z-conflicting-teacher'];corr=tr['a9z-explicit-teacher-correction']
    br=bad['request']['request'];before=[r for r in select('a9z-apply')if r['sequence']<bad['sequence']];after=[r for r in select('a9z-apply')if bad['sequence']<r['sequence']<conf['sequence']]
    mark('teacher_payload_tamper',not bad['response']['ok']and hashlib.sha256(br['teacher']['payload'].encode()).hexdigest()!=br['teacher']['sha256']and before and after and before[-1]['request']==after[0]['request']and before[-1]['response']==after[0]['response'])
    mark('conflicting_teacher_withheld',result(conf)['status']=='contradictory_or_no_surviving_program'and result(conf)['activation']is None and any(conf['sequence']<r['sequence']<corr['sequence'] and is_refusal(r)for r in select('a9z-apply')))
    new=result(corr)
    activations=select('a9z-activate');require(len(activations)==1,'actual corrected reactivation count')
    a=activations[0];nov=[r for r in select('a9z-apply')if r['sequence']>a['sequence']]
    mark('explicit_teacher_supersession_and_reactivation',corr['request']['request']['supersedes']==conf['request']['request']['teacher']['id']and new['status']=='eligible_for_activation'and new['activation']is None and result(a)==active and active['activation']['version']==initial['activation']['version']+1 and nov and result(nov[0])['answer']is result(before[-1])['answer']and any(r['sequence']>a['sequence'] and r['sequence']in stale_rejections for r in select('a9z-verify')))
    require(len(points)==2 and set(point_counts.values())=={2},'old point/composed-point regression receipts not repeated exactly')
    return controls

def verify_stale_branches(out,clean,initial,inventory,pin,prior_status):
    result={}
    for name in ('teaching-scene','source-policy','proof-generation'):
        rs=list(rows(out/f'stale-{name}/RPC-RECORDS.jsonl'));end=rs[-1]
        require(end['request']['op']=='a9z-apply'and end['response']['ok']and end['response']['result']['answer']is None,'stale dependency branch retained authority')
        verify_commitment(end['response']['result'])
        require('scene'not in end['response']['result'],'stale dependency branch returned live interpretation inventory')
        if name=='teaching-scene':
            require(len(rs)==4 and all(x['response']['ok']for x in rs),'actual teaching correction branch denominator')
            independent=copy.deepcopy(clean);changed=None
            for r in rs[:-1]:
                q=r['request'];x=r['response']['result']
                if q['op']=='evidence-apply':
                    ident=q['id'];require(ident.startswith('a9z-actual-teach-'),'stale branch corrected unrelated ledger')
                    independent.accept(ident,[q['mutation']],x);changed=ident
                elif q['op']=='a9z-scene':
                    s=independent.scene(q['ledger'],q['world']);require(s==x and s['scene_digest']!=clean.scene(changed,changed)['scene_digest'],'actual teaching scene amendment did not change pinned observation hash')
                else:raise AssertionError('unexpected stale teaching branch operation')
        elif name=='source-policy':
            require(len(rs)==5 and all(x['response']['ok']for x in rs),'actual source policy stale branch denominator')
            scene,challenge,activation,newpin=rs[:4]
            prior_audit.check_scene_commit(scene['response']['result'])
            h=pin['history'][0];require(scene['response']['result']['scene_digest']==h['scene_digest'],'stale source teacher scene differs')
            q=challenge['request']['request'];require(q['supersedes']==h['teacher_id']and q['label']==h['label']and q['raw']==h['raw'],'stale source challenge changed measured label/scope')
            new=newpin['response']['result'];activate=activation['response']['result'];check=verify_source_pin(new,inventory,activate)
            require(new['activation_record_sha256']!=pin['activation_record_sha256']and new['activation_version']==pin['activation_version']+1 and new['models']==pin['models']and check['previous_full_A9y_receipt_compared'],'source policy did not really version equivalent current meanings')
        else:
            require(len(rs)==4 and all(x['response']['ok']for x in rs),'actual stale proof branch denominator')
            before,challenge,after=rs[:3];old_inv=before['response']['result'];new_inv=after['response']['result']
            old_ops=verify_operator_inventory(old_inv);new_ops=verify_operator_inventory(new_inv)
            opid='a9j:'+challenge['request']['id']
            require(old_inv['dependency_record_generation_sha256']!=new_inv['dependency_record_generation_sha256']and opid in {x['id']for x in old_ops}and opid not in {x['id']for x in new_ops}and not({x['evidence_id']for x in old_ops}&{x['evidence_id']for x in new_ops}),'actual operative proof generation did not change exact evidence pins')
        result[name]={'rpc_calls':len(rs),'refused':True,'rpc_sha256':file_sha(out/f'stale-{name}/RPC-RECORDS.jsonl')}
    return result

def run(out):
    fr=out/'FROZEN-ACTUAL.json';freeze=json.loads(fr.read_text())
    hashes=freeze['source_files']
    require(digest(hashes)==freeze['source_tree_sha256'],'original frozen source tree commitment mismatch')
    for k,v in hashes.items():require(file_sha(ROOT/k)==v,'original frozen source changed: '+k)
    binary=out.parent/'idea-a9z-final'
    require(binary.is_file()and file_sha(binary)==freeze['binary_sha256'],'original frozen binary bytes changed')
    expected=json.loads((ROOT/'Idea-app/a9z-interval-events/AUTHORED-RESULTS.json').read_text())['heldout']
    controls={(x['identity'],x['raw']):x for x in freeze['controls']['static_controls']}
    fixed=fixed_keys(freeze);require(len(fixed)==24,'prospective actual sample denominator changed')
    ledger=LedgerTranscript();inventory=pin=prior_status=old_state=active=None
    points={};point_counts=collections.Counter();point_scenes={};current={};applies=collections.defaultdict(list);physical={};physical_verify={};observed_controls={};closed=[];stream=None;control_stream=False;control_stream_rows=[];active_initial=None;clean_ledger=None;all_rows=[];mutation_records={};status_by_sequence={};query_by_sequence={};view_by_sequence={}
    preactivation=False;preactivation_ambiguity=False;static_mutations=set();refusal_counts=collections.Counter();processed=0;last=0;mutation_revisions=[];stale_receipt_refusals=[];revocation=None
    for row in rows(out/'RPC-RECORDS.jsonl'):
        i=row['sequence'];last=i;processed+=1;q=row['request'];x=row['response'];op=q['op'];r=x.get('result')
        if len(closed)==6 and op!='a9z-stream-batch':all_rows.append(row)
        if not x['ok']:
            refusal_counts[op]+=1
            if control_stream and op in ('a9z-stream-batch','a9z-stream-close','evidence-apply'):
                control_stream_rows.append({'rpc':i,'op':op,'request':q,'error':x.get('error'),'offset_before':stream.offset,'accepted':False})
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
            points[k]=r;point_counts[k]+=1
        elif op=='a9z-evidence-ingest':
            if q['ledger']not in ledger.views:
                relevant=[v for (k,_),v in controls.items()if k==q['ledger']]
                if relevant:
                    require(all(v['mutation_count']==len(q['mutations'])and v['mutations_sha256']==digest(q['mutations'])for v in relevant),'actual static control input differs from frozen mutations')
                    static_mutations.add(q['ledger'])
            ledger.accept(q['ledger'],q['mutations'],r)
        elif op=='evidence-apply':
            ident=q['id'];old_revision=ledger.views[ident]['revision']
            try:old=ledger.scene(ident,ident)
            except (InvalidEvidence,ValueError,TypeError,KeyError):old=None
            ledger.accept(ident,[q['mutation']],r)
            try:new=ledger.scene(ident,ident)
            except (InvalidEvidence,ValueError,TypeError,KeyError):new=None
            mutation_revisions.append({'rpc':i,'ledger':ident,'old_revision':old_revision,'new_revision':r['revision'],'old_scene_sha256':None if old is None else old['scene_digest'],'new_scene_sha256':None if new is None else new['scene_digest']});mutation_records[i]=(q['mutation'],old,new)
        elif op=='evidence-view':
            ledger.cold_view(q['id'],r);view_by_sequence[i]=r
        elif op=='a9z-scene':
            require(independent_scene(ledger,q)==r,f'exact actual scene projection differs at RPC {i}')
        elif op in ('a9z-start','a9z-status','a9z-next','a9z-observe','a9z-challenge','a9z-activate'):
            if r.get('status','').startswith('abstain'):
                require(r.get('answer') is None,'unverified status claimed authority');continue
            if op=='a9z-start':require(old_state is None,'unexpected second actual root')
            result=verify_status(r,inventory,ledger.views,ledger.artifacts,prior_status,old_state,allow_stale=True)
            old_state=r;status_by_sequence[i]=r
            if op=='a9z-start':
                w=tuple(r['initial_signature'])
                require(list(w)==freeze['denominator']['initial_grounding_signature'],'actual root signature differs from frozen disagreement fixture')
                tab=op_tables(r['operators']);trace=trace_tables(4,0,3)
                vals={finite_prediction(w,oid,p,tab,trace,4)for _,oid,_,p in result['hypotheses']}
                preactivation_ambiguity=vals=={True,False}
            if op=='a9z-activate':
                require(result['active'],'actual activation not independently admitted')
                active=r
                if active_initial is None:active_initial=r
        elif op=='a9z-apply':
            k=q['ledger'],q['raw'];verify_commitment(r);check_scope_claims(r)
            if control_stream:
                # The driver EOF-aborted the non-completed read-only stream and
                # reopened the service before this query. No success-close was emitted.
                require(stream is not None and stream.offset==1 and len(control_stream_rows)==9,'incomplete control stream abort state differs')
                control_stream_rows.append({'rpc':i,'op':'reopened_apply','answer':r.get('answer'),'accepted':True,'offset_before':stream.offset})
                stream=None;control_stream=False
            if 'scene'in r:
                require(active is not None,'preactivation physical authority inventory')
                scene=independent_scene(ledger,q)
                answer=verify_query(r,scene,active)
                if q['ledger']=='a9z-control-point_excursion_unknown' and scene['revision']==13:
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
            if k in fixed and len(closed)<6:
                require(k not in physical,'duplicate precontrol actual heldout application')
                physical[k]=r
            current[k]=r;applies[k].append(r);query_by_sequence[i]=r
        elif op=='a9z-verify':
            k=q['ledger'],q['raw'];require(current[k]==q['receipt']and r['receipt_sha256']==q['receipt']['receipt_sha256'] and r['answer']is q['receipt']['answer'],'successful actual verify did not match current audited receipt')
            if k in fixed and len(closed)<6:physical_verify[k]=r
        elif op=='a9z-stream-open':
            require(stream is None and active is not None,'nested successful stream or no active policy')
            stream=StreamAudit(r,independent_scene(ledger,q),active)
            if len(closed)==6:control_stream=True
        elif op=='a9z-stream-batch':
            require(stream is not None,'chunk without pinned manifest')
            if control_stream:control_stream_rows.append({'rpc':i,'op':op,'request':q,'offset_before':stream.offset,'accepted':True,'receipt':r})
            stream.chunk(q['offset'],q['worlds'],r)
        elif op=='a9z-stream-close':
            require(stream is not None and not control_stream,'unexpected successful incomplete control close')
            closed.append(stream.close(r));stream=None
            if len(closed)==6:clean_ledger=copy.deepcopy(ledger)
        else:raise AssertionError(f'unaccounted successful actual prefix RPC: {op} at {i}')
    require(stream is None and not control_stream and clean_ledger is not None,'full actual stream lifecycle incomplete')
    require(active_initial is not None and active_initial['event_count']==3 and preactivation and preactivation_ambiguity,'actual acquisition or preactivation ambiguity control incomplete')
    require(active is not None and active['activation']['version']==active_initial['activation']['version']+1,'teacher revision/reactivation absent')
    require(set(observed_controls)==set(controls)and static_mutations=={k for k,_ in controls},'static control input/answer denominator incomplete')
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
    actual=verify_fixed_observations(physical_rows,active_initial,expected,clean_ledger.views,clean_ledger.artifacts)
    require(all(x['teacher']is x['answer'] for x in actual),'actual physical finite expected result differs')
    require(revocation is not None and revocation['actual_null_answer'],'recorded dynamic witness revocation not independently verified')
    dynamic=verify_dynamic_controls(all_rows,mutation_records,query_by_sequence,view_by_sequence,status_by_sequence,active_initial,active,control_stream_rows,stale_receipt_refusals,prior_status,points,point_counts)
    stale=verify_stale_branches(out,clean_ledger,active_initial,inventory,pin,prior_status)
    reported=json.loads((out/'SUMMARY.json').read_text())
    require(reported['finite_denominator']==gate['total'] and reported['finite_correct']==gate['correct']and reported['finite_answered']==gate['answered']and reported['finite_wrong_answered']==gate['wrong_answered']and reported['actual_A8_heldout_count']==len(actual)and reported['actual_A8_heldout_correct']==len(actual),'actual driver aggregate differs from independently replayed denominator')
    require(set(reported['actual_controls'])==set([x['name']for x in freeze['controls']['static_controls']]+list(dynamic)), 'named actual driver controls differ from frozen static and independently checked dynamic controls')
    control_count=len(observed_controls)+len(dynamic)+len(stale)+2
    require(control_count==reported['actual_control_count'],'total actual control denominator differs')
    prior_run=out.parent/'actual-r1';prefix_equal=None;prefix_rows=0;prefix_sha=None;cold_equal=None;logical_equal=None
    if (prior_run/'RPC-RECORDS.jsonl').is_file():
        hh=hashlib.sha256();prefix_equal=True
        with (prior_run/'RPC-RECORDS.jsonl').open('rb') as previous,(out/'RPC-RECORDS.jsonl').open('rb')as resumed:
            for a in previous:
                b=resumed.readline();require(bool(b),'R2 shorter than already observed R1 immutable prefix')
                prefix_rows+=1;hh.update(a);prefix_equal &= a==b
        prefix_sha=hh.hexdigest();require(prefix_rows==1327 and prefix_equal,'R2 changed previously observed R1 RPC outputs')
        cold_equal=file_sha(prior_run/'learned-cold/RPC-RECORDS.jsonl')==file_sha(out/'learned-cold/RPC-RECORDS.jsonl')
        require(cold_equal,'R2 changed exact previous cold receipts')
        old_snapshot=json.loads((prior_run/'LEARNED-SNAPSHOT-AUDIT.json').read_text());new_snapshot=json.loads((out/'LEARNED-SNAPSHOT-AUDIT.json').read_text())
        logical_equal=(old_snapshot['logical_sha256'],old_snapshot['records'])==(new_snapshot['logical_sha256'],new_snapshot['records'])
        require(logical_equal,'R2 learned-clean logical graph differs from previous R1')
    return {'schema':'a9z-independent-complete-actual-audit-v1','actual_store_access':False,'disposable_db_access':False,
            'full_source_files_exact':len(hashes),'frozen_binary_exact':True,'main_rpc':processed,'main_log_sha256':file_sha(out/'RPC-RECORDS.jsonl'),'cold_log_sha256':file_sha(out/'learned-cold/RPC-RECORDS.jsonl'),
            'prior_source':{k:v for k,v in prior.items()if k not in ('operators','models')},'prior_actual_point_scene_receipts':len(point_scenes),
            'actual_teacher_measurements':active_initial['event_count'],'raw_survivors':len(active_initial['learning']['alive']),'all_finite_groups':closed,'finite_gate':gate,'all_finite_rows':gate['total'],'finite_correct':gate['correct'],'finite_answered':gate['answered'],'finite_wrong_answered':gate['wrong_answered'],
            'actual_A8_observed':len(actual),'actual_A8_correct':sum(x['teacher']is x['answer']for x in actual),'cold_exact_receipts':len(cold),
            'static_controls_independently_replayed':len(observed_controls),'static_control_rpc_sequences':[{'ledger':k[0],'raw':k[1],'rpc':i}for k,i in observed_controls.items()],
            'earlier_exact_receipt_refusals':stale_receipt_refusals,'a8_mutation_revisions':mutation_revisions,'recorded_witness_revocation':revocation,
            'refusals_by_op':dict(refusal_counts),'preactivation_refusal':preactivation,'preactivation_actual_model_disagreement':preactivation_ambiguity,'dynamic_teacher_stream_controls':dynamic,'stale_branches':stale,'actual_control_count':control_count,
            'full_actual_gate_completed':True,'independent_human_test':False,'original_R1_prefix_byte_equal':prefix_equal,'original_R1_prefix_rows':prefix_rows,'original_R1_prefix_sha256':prefix_sha,'original_R1_cold_byte_equal':cold_equal,'original_R1_clean_graph_logical_equal':logical_equal}

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('out',type=Path);a=p.parse_args()
    print(json.dumps(run(a.out),sort_keys=True,indent=2))
