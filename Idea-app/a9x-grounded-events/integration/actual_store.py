#!/usr/bin/env python3
"""Frozen independent authored A9x integration driver.
Runs actual CLI/JSON-lines Store acquisition on a disposable pre-acquired clone.
No external corpus or human test, and no authority claim for simulated scenes.
"""
import argparse,hashlib,json,pathlib,subprocess,sys,resource,copy,shutil,stat
from teacher import FRAMES,HELDOUT_FRAMES,TRAIN,TEST,scene,teacher,canonical,digest,pool_manifest
from audit import IndependentAudit
P=pathlib.Path

def need(condition,message):
    if not condition:raise AssertionError(message)

def sha_bytes(p):return hashlib.sha256(p).hexdigest()

class Client:
    def __init__(self,binary,db,out):
        self.binary=binary;self.db=db;self.out=out;self.rows=[];self.p=None;self.open()
    def open(self):
        self.p=subprocess.Popen([str(self.binary),str(self.db),'a9x-serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,bufsize=1,stderr=(self.out/'service-stderr.log').open('a'))
    def close(self):
        if self.p is not None:
            self.p.stdin.close();code=self.p.wait(timeout=300);need(code==0,f'CLI serve exited {code}');self.p=None
    def restart(self):self.close();self.open()
    def call(self,op,expect='ok',**kw):
        q={'op':op,**kw};self.p.stdin.write(canonical(q).decode()+'\n');self.p.stdin.flush()
        line=self.p.stdout.readline();need(bool(line),f'no response {op}');out=json.loads(line)
        n=len(self.rows);qb=canonical(q);logged_q=q if len(qb)<=4*1024*1024 else {'op':op,'oversize_request_sha256':sha_bytes(qb),'oversize_request_bytes':len(qb)};r={'sequence':n,'request':logged_q,'response':out}
        with (self.out/'RPC-RECORDS.jsonl').open('ab') as log:log.write(canonical(r)+b'\n')
        self.rows.append({'op':op,'ok':out.get('ok',False)})
        if expect=='ok':need(out.get('ok') is True,f'{op} failed {out.get("error")}')
        elif expect=='reject':need(out.get('ok') is False or refusal(out.get('result')) is True,f'{op} did not refuse')
        return out.get('result') if out.get('ok') else out

def refusal(x):
    if not isinstance(x,dict):return False
    return x.get('ok') is False or str(x.get('status','')).startswith(('abstain','refus','unresolv','stale','conflict')) or ('answer' in x and x['answer'] is None)

def ingest(c,bits,identity,unseen=False,alter=None):
    sc=scene(bits,identity,unseen)
    if alter:alter(sc)
    s=c.call('a9x-scene-ingest',ledger=identity,request=sc)
    return sc,s

def measurement(raw,identity,sc,s,y):
    payload={'schema':'a9x-simulator-label-v1','ledger':identity,'world':identity,'raw':raw,'label':y,'scene_artifact_sha256':s['scene_digest']}
    encoded=canonical(payload).decode()
    return {'ledger':identity,'world':identity,'raw':raw,'label':y,'teacher':{'id':identity+'-teacher','payload':encoded,'sha256':sha_bytes(encoded.encode())}}

def operator_inventory(status):
    ops=status.get('operators');need(isinstance(ops,list)and ops,'missing exact executable operator inventory')
    need(all(x.get('evidence_id') for x in ops),'operator receipt evidence missing');return ops

def learning(status):
    l=status.get('learning',status);need(isinstance(l,dict)and 'alive' in l,'missing acquisition state');return l

def validate_state(status,audit):
    l=learning(status);expected=audit.choice();idx=expected['index']if expected else None
    need(l['next']==idx,('next',l['next'],idx))
    actual={(tuple(x['mask']),x['operator_id']) for x in l['alive']}
    need(actual==set(audit.alive),'exact survivor inventory disagrees')
    need(l['raw_candidates']==len(audit.all),'initial candidate denominator differs')
    need(l['behavior_classes']==len(set(audit.vectors[c] for c in audit.alive)),'behavior quotient differs')
    need(l['measured']==len(audit.rows),'measurement denominator differs')

def answer(result):return result.get('answer') if isinstance(result,dict) else None

def main():
    p=argparse.ArgumentParser();p.add_argument('binary',type=P);p.add_argument('db',type=P);p.add_argument('out',type=P);p.add_argument('--batch-size',type=int,default=3546);p.add_argument('--learned-copy',type=P,required=True);a=p.parse_args()
    a.out.mkdir(parents=True,exist_ok=False);(a.out/'FROZEN-DENOMINATOR.json').write_bytes(canonical(pool_manifest()))
    need(1<=a.batch_size<=3546,'batch size outside frozen complete denominator')
    c=Client(a.binary.resolve(),a.db.resolve(),a.out);report={'schema':'a9x-actual-store-authored-evaluation-v1','new_corpus':False,'independent_human_test':False,'teacher_scope':'independent authored simulator only','frames':[]}
    first_training=None;frame_states=[]
    try:
        for f,raw in enumerate(FRAMES):
            id=f'a9x-actual-frame-{f}';initial=f'a9x-actual-init-{f}'
            sc,s=ingest(c,TRAIN[0],initial)
            status=c.call('a9x-event-start',id=id,raw=raw,ledger=initial,world=initial)
            if 'operators' not in status:status=c.call('a9x-event-status',id=id)
            ops=operator_inventory(status);audit=IndependentAudit(ops);validate_state(status,audit)
            while (expected:=audit.choice())is not None:
                need(len(audit.rows)<64,'active label cap')
                proposal=c.call('a9x-event-next',id=id)
                idx=learning(proposal)['next']
                need(idx==expected['index'],('active next index',idx,expected['index']))
                need(tuple(proposal['next_world'])==expected['world'],'selected world differs')
                world=f'a9x-actual-teach-{f}-{idx}';sc,s=ingest(c,expected['world'],world)
                y=teacher(raw,sc['manifest'],sc['cells']);need(type(y)is bool,'teacher incomplete label on complete scene')
                data=measurement(raw,world,sc,s,y)
                status=c.call('a9x-event-observe',id=id,request=data)
                audit.observe(idx,y)
                if 'learning' not in status and 'alive' not in status:status=c.call('a9x-event-status',id=id)
                validate_state(status,audit)
                if first_training is None:first_training=(id,raw,world,sc,s)
            status=c.call('a9x-event-status',id=id);validate_state(status,audit)
            activated=c.call('a9x-event-activate',id=id)
            pretest={'id':id,'raw':raw,'operators':ops,'state':status,'activation':activated,'independent':audit.seal()}
            # Freeze every actual learning antecedent before generating heldout labels.
            (a.out/f'FRAME-{f}-ACQUISITION-FREEZE.json').write_bytes(canonical(pretest))
            print('acquired',f,len(audit.rows),len(audit.alive),flush=True)
            frame_states.append((id,audit,pretest))
        # Never use held-out truth while acquiring any frame.
        for f,(id,audit,pretest)in enumerate(frame_states):
            checked=answered=correct=wrong=0;rows=[]
            for i in range(0,len(TEST),a.batch_size):
                block=TEST[i:i+a.batch_size];batch=c.call('a9x-event-batch',id=id,worlds=[list(w) for w in block])
                results=batch.get('results',batch.get('answers'));need(isinstance(results,list)and len(results)==len(block),'batch denominator differs')
                for j,(w,r) in enumerate(zip(block,results)):
                    if isinstance(r,dict):
                        if 'world' in r:need(tuple(r['world'])==w,'ordered world receipt mismatch')
                        actual=r.get('answer')
                    else:actual=r
                    expected=audit.predict(w);need(actual==expected,('independent heldout exact replay',f,i+j,actual,expected))
                    s=scene(w,'oracle',True);y=teacher(HELDOUT_FRAMES[f],s['manifest'],s['cells']);need(type(y)is bool,'heldout teacher incomplete')
                    checked+=1;answered+=actual is not None;correct+=actual==y;wrong+=actual is not None and actual!=y;rows.append((w,y,actual))
            need(checked==len(TEST),'heldout world denominator incomplete')
            # Independently grounded actual A8 scenes and raw unseen aliases at prespecified indices.
            physical=[]
            for n in (0,len(TEST)//2,len(TEST)-1):
                ident=f'a9x-actual-held-{f}-{n}';sc,s=ingest(c,TEST[n],ident,True)
                expected=teacher(HELDOUT_FRAMES[f],sc['manifest'],sc['cells']);r=c.call('a9x-event-apply',id=id,ledger=ident,world=ident,raw=HELDOUT_FRAMES[f])
                c.restart();cold=c.call('a9x-event-apply',id=id,ledger=ident,world=ident,raw=HELDOUT_FRAMES[f]);need(cold==r,'cold receipt differs')
                c.call('a9x-event-verify',id=id,ledger=ident,world=ident,raw=HELDOUT_FRAMES[f],receipt=r)
                physical.append({'index':n,'ledger':ident,'scene_digest':s.get('scene_digest'),'answer':answer(r),'teacher_label':expected,'receipt_sha256':r.get('receipt_sha256')})
            report['frames'].append({'raw':FRAMES[f],'unseen_alias_raw':HELDOUT_FRAMES[f],'acquisition_freeze_sha256':digest(pretest),'actual_A8_teaching_labels':len(audit.rows),'raw_final_candidates':len(audit.alive),'raw_initial_candidates':len(audit.all),'behavior_classes_after':audit.seal()['behavior_classes_after'],'batch_finite_signature_denominator':checked,'batch_answered':answered,'batch_correct':correct,'batch_wrong_answered':wrong,'batch_gate_pass':wrong==0 and answered>=.9*checked,'batch_results_sha256':digest(rows),'actual_A8_unseen_alias_scenes':physical,'actual_A8_heldout_count':len(physical),'actual_A8_heldout_correct':sum(x['answer']==x['teacher_label'] for x in physical)})
        # Before any adversarial/stale mutation, preserve the complete actual
        # learned Store and all exact companions, without cooperative lock.
        c.close();dest=a.learned_copy.resolve();need(not dest.exists(),'learned graph path already exists')
        def graph_files(root):
            return {p.relative_to(root).as_posix():[hashlib.file_digest(p.open('rb'),'sha256').hexdigest(),stat.S_IMODE(p.stat().st_mode)] for p in root.rglob('*') if p.is_file()and not p.name.endswith('.idea.lock')}
        before=graph_files(c.db.parent);shutil.copytree(c.db.parent,dest,ignore=shutil.ignore_patterns('*.idea.lock'))
        need(graph_files(dest)==before,'exact learned graph byte/mode recovery mismatch')
        ldb=dest/c.db.name
        audit_process=subprocess.run([str(c.binary),str(ldb),'snapshot-audit'],capture_output=True,check=True,timeout=300)
        logical=json.loads(audit_process.stdout);(a.out/'LEARNED-SNAPSHOT-AUDIT.json').write_bytes(canonical(logical))
        # Independently cold-read all three activated raw frames on the copy.
        learned_log=a.out/'learned-cold';learned_log.mkdir();lc=Client(c.binary,ldb,learned_log)
        try:
            for f,fr in enumerate(report['frames']):
                row=fr['actual_A8_unseen_alias_scenes'][-1]
                actual=lc.call('a9x-event-apply',id=frame_states[f][0],ledger=row['ledger'],world=row['ledger'],raw=HELDOUT_FRAMES[f])
                need(actual.get('receipt_sha256')==row['receipt_sha256'],'learned copy cold receipt mismatch')
        finally:lc.close()
        need(graph_files(dest)==before,'cold learned graph check mutated nonlock files')
        (a.out/'LEARNED-GRAPH-MANIFEST.json').write_bytes(canonical(before))
        report['learned_private_copy']={'logical_sha256':logical['logical_sha256'],'records':logical['records'],'nonlock_files':len(before),'exact_recovered_receipts':3,'cold_rpc_calls':len(lc.rows),'physical_manifest_sha256':digest(before)}
        c.open()
        # Control cases are actual scene evidence, not merely table calls.
        f=0;id=frame_states[f][0];raw=FRAMES[f]
        sc,s=ingest(c,(13,),'a9x-control-valid')
        r=c.call('a9x-event-apply',id=id,ledger='a9x-control-valid',world='a9x-control-valid',raw=raw);need(answer(r)is True,'positive control')
        sc,s=ingest(c,(15,),'a9x-control-noncounter');r=c.call('a9x-event-apply',id=id,ledger='a9x-control-noncounter',world='a9x-control-noncounter',raw=raw);need(answer(r)is False,'counterexample control')
        for msg in (raw.replace('yard','unknown site'),raw.replace('return','reappear'),raw.replace('each','not each')):
            c.call('a9x-event-apply',expect='reject',id=id,ledger='a9x-control-valid',world='a9x-control-valid',raw=msg)
        sc,s=ingest(c,(13,),'a9x-control-ambiguous',alter=lambda x:x['manifest']['aliases'].append({'kind':'place','id':x['manifest']['places'][1],'text':'yard'}));c.call('a9x-event-apply',expect='reject',id=id,ledger='a9x-control-ambiguous',world='a9x-control-ambiguous',raw=raw)
        sc,s=ingest(c,(1,),'a9x-control-empty');c.call('a9x-event-apply',expect='reject',id=id,ledger='a9x-control-empty',world='a9x-control-empty',raw=raw)
        sc,s=ingest(c,(13,),'a9x-control-partial',alter=lambda x:x['cells'].pop());c.call('a9x-event-apply',expect='reject',id=id,ledger='a9x-control-partial',world='a9x-control-partial',raw=raw)
        # Tamper actual application receipt, requiring exact receipt replay.
        rr=c.call('a9x-event-apply',id=id,ledger='a9x-control-valid',world='a9x-control-valid',raw=raw);bad=copy.deepcopy(rr);bad['answer']=not rr['answer'];c.call('a9x-event-verify',expect='reject',id=id,ledger='a9x-control-valid',world='a9x-control-valid',raw=raw,receipt=bad)
        # Contradict one actual observation without supersession; conflict must refuse.
        ident='a9x-control-conflict';sc,s=ingest(c,(13,),ident)
        old=next(e for e in s['evidence'] if e['event']['predicate']=='a9x-class-member')
        truth='Negative'if old['truth']=='Positive'else 'Positive';extent='FullNegativeCoverage'if truth=='Negative'else 'WitnessedOccurrence'
        payload=canonical({'schema':'a9x-cell-v1','event':old['event'],'truth':truth,'extent':extent}).decode();hh=sha_bytes(payload.encode())
        replacement={'source':old['source'],'artifact':'a9x-cell-v1','artifact_digest':hh,'evidence_locator':'cell','event':old['event'],'truth':truth,'extent':extent}
        c.call('evidence-apply',id=ident,mutation={'op':'observe','observation':replacement,'artifact':{'payload':payload,'digest':hh}})
        c.call('a9x-event-apply',expect='reject',id=id,ledger=ident,world=ident,raw=raw)
        # Teacher measurement supersession with new independent provenance but
        # unchanged actual scene and label, requiring activation revision.
        sid,sraw,world,sc,s=first_training
        old_label=teacher(sraw,sc['manifest'],sc['cells'])
        prior=c.call('a9x-event-apply',id=sid,ledger='a9x-control-valid',world='a9x-control-valid',raw=sraw)
        fresh=measurement(sraw,world,sc,s,old_label);fresh['supersedes']=fresh['teacher']['id'];fresh['teacher']['id']+='-revision'
        changed=c.call('a9x-event-challenge',id=sid,request=fresh)
        need(changed.get('status')=='eligible_for_activation' and changed.get('activation') is None,'old activation survived teacher supersession')
        c.call('a9x-event-apply',expect='reject',id=sid,ledger='a9x-control-valid',world='a9x-control-valid',raw=sraw)
        reactivated=c.call('a9x-event-activate',id=sid);need(reactivated.get('status')=='active_conditional_behavior','teacher correction could not reactivate')
        current=c.call('a9x-event-apply',id=sid,ledger='a9x-control-valid',world='a9x-control-valid',raw=sraw)
        need(current.get('answer')==prior.get('answer') and current.get('activation_version')==prior.get('activation_version')+1,'teacher supersession changed semantics or failed to version')
        c.call('a9x-event-verify',expect='reject',id=sid,ledger='a9x-control-valid',world='a9x-control-valid',raw=sraw,receipt=prior)
        report['teacher_supersession_versioned']=True
        # Explicit source correction of a training class observation; no later-wins.
        sid,sraw,world,sc,s=first_training
        old=next(e for e in s['evidence'] if e['event']['predicate']=='a9x-class-member')
        truth='Negative'if old['truth']=='Positive'else 'Positive';extent='FullNegativeCoverage'if truth=='Negative'else 'WitnessedOccurrence'
        payload=canonical({'schema':'a9x-cell-v1','event':old['event'],'truth':truth,'extent':extent}).decode();hh=sha_bytes(payload.encode())
        replacement={'source':old['source'],'artifact':'a9x-cell-v1','artifact_digest':hh,'evidence_locator':'cell','event':old['event'],'truth':truth,'extent':extent}
        c.call('evidence-apply',id=world,mutation={'op':'correct','old':old['record_id'],'replacement':replacement,'artifact':{'payload':payload,'digest':hh},'reason':'authored independent instrument correction after frozen evaluation'})
        c.call('a9x-event-apply',expect='reject',id=sid,ledger='a9x-control-valid',world='a9x-control-valid',raw=sraw)
        c.call('inspect',expect='reject')
        c.call('a9x-event-status',expect='reject',id=frame_states[1][0],padding='x'*(4*1024*1024+8192))
        after=c.call('a9x-event-status',id=frame_states[1][0]);need(after.get('status')=='active_conditional_behavior','bounded oversized request framing lost following active status')
        report['strict_service_controls_passed']=True
        report['actual_controls_passed']=14;report['rpc_calls']=len(c.rows);report['peak_child_rss_kib']=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
        report['batch_signature_denominator']=sum(f['batch_finite_signature_denominator']for f in report['frames']);report['batch_correct']=sum(f['batch_correct']for f in report['frames']);report['batch_answered']=sum(f['batch_answered']for f in report['frames']);report['actual_A8_heldout_scenes']=sum(f['actual_A8_heldout_count']for f in report['frames']);report['actual_A8_teaching_labels']=sum(f['actual_A8_teaching_labels']for f in report['frames']);report['batch_wrong_answered']=sum(f['batch_wrong_answered']for f in report['frames']);report['authored_pilot_gate_pass']=all(f['batch_gate_pass']and f['actual_A8_heldout_correct']==f['actual_A8_heldout_count']for f in report['frames'])
        (a.out/'SUMMARY.json').write_bytes(canonical(report));print(json.dumps(report,indent=2,sort_keys=True),flush=True)
    finally:c.close()
if __name__=='__main__':main()
