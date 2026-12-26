#!/usr/bin/env python3
"""Independent full actual output audit. Read-only logs/private Book exports.
No learner/Store imports; no access to disposable graph or mutation routes.
Exit nonzero on any missed denominator, unknown full result or discrepancy.
"""
import argparse,json,math,hashlib
from pathlib import Path
from query_audit import QueryAudit,require,digest,load_json,census

def rows(path):
    rr=[json.loads(line)for line in path.read_text().splitlines()]
    require([x['sequence']for x in rr]==list(range(len(rr))),'RPC sequence gap: '+str(path))
    return rr
def file_sha(p):
    h=hashlib.sha256()
    with p.open('rb') as f:
        for chunk in iter(lambda:f.read(1024**2),b''):h.update(chunk)
    return h.hexdigest()
def audit(out):
    fixture=load_json(out/'PRIVATE-FIXTURE.json');main={c['id']:c for c in fixture['prior_cases']};ctrl={c['id']:c for c in fixture['controls']};branches={'main'}|{x['branch']for x in ctrl.values()}
    require(len(ctrl)==12,'prospective control denominator mismatch');m={};allnum=[];verified=[];qanswers={};work=[];logs={}
    warm_times=[];cold_times=[];rss=[]
    for name in sorted(branches,key=lambda n:(n!='main',n)):
        p=out/name;pin=load_json(p/'BOOK-PIN.json');bookpath=out/pin['file'];require(file_sha(bookpath)==pin['sha256'],'exact private Book export file bytes differ')
        generation=pin['logical_sha256']
        if generation not in m:m[generation]=QueryAudit(load_json(bookpath))
        a=m[generation];require(a.book.logical_sha256==generation and a.book.record_count==pin['record_count']and list(a.book.roots)==pin['roots'],'private Book pin census mismatch')
        check=load_json(p/'READ-ONLY-CHECK.json');require(check['exact_no_write']and check['logical_sha256']==generation and check['records']==a.book.record_count and check['book_export']==pin,'graph read-only check missing or mismatched')
        log=rows(p/'RPC-RECORDS.jsonl');logs[name]=log
        for r in log:
            allnum.append(r['measured_a10_request']);rss.append(r['service_peak_rss_kib'])
            q=r['request'];z=r['response'];case=r['case'];phase=r['phase']
            if q['op']=='question-inventory':
                require(z['ok']is True and z['result']['roots']==a.expected and z['result']['logical_sha256']==generation and z['result']['record_count']==a.book.record_count,'dedicated census differs from complete exact Book');continue
            if q['op']=='verify-question':
                if phase=='stale-receipt'or case=='C11':require(z['ok']is False,'stale/tampered full receipt accepted');verified.append((case,phase,'refused'));continue
                old=qanswers[case];require(q['receipt']==old and z['ok']is True,'exact current receipt verification mismatched')
                actual=z['result'];require(actual['status']=='verified_exact_current_unified_question_receipt'and actual['proposal_status']==old['status']and actual['answer']==old['answer']and actual['receipt_sha256']==old['receipt_sha256']and actual['generation_sha256']==generation,'verify-question wrong pinned result');verified.append((case,phase,'verified'));continue
            require(q['op']=='question','unexpected A10 route')
            if phase in ('oversize','token-bound'):require(z['ok']is False,'oversized input accepted');verified.append((case,phase,'refused'));continue
            require(z['ok']is True,'actual question RPC refused unexpectedly '+str(case));rct=z['result']
            expected=main[case]if case in main else ctrl[case]
            if phase=='recover':expected=main[ctrl[case]['bound_recovery_case']]
            require(q['request']==expected['request'],'non-precommitted measured question')
            result=a.query(rct,q['request']);require(result['verified'],'full independent authority audit not completed for '+str(case))
            require(rct['status']==expected['expected_status']and rct['answer']==expected['expected_answer'],'actual result differs from precommitted status/answer '+str(case))
            if phase=='cold-replay':
                require(rct==qanswers[case],'fresh-process exact receipt differs');cold_times.append(r['elapsed_seconds'])
            elif phase=='recover':require(rct==qanswers[ctrl[case]['bound_recovery_case']],'bounded transport recovery changed receipt')
            elif phase in ('warm','cold-first'):
                require(case not in qanswers,'duplicate prior warm case');qanswers[case]=rct
                if phase=='warm':warm_times.append(r['elapsed_seconds'])
            verified.append((case,phase,result));work.append(rct['work'])
        if name=='main':
            for phase in ('BEFORE','AFTER'):
                rr=rows(p/f'LEGACY-{phase}.jsonl');require(len(rr)==len(main),'prior legacy exact denominator changed')
                for r,c in zip(rr,main.values()):
                    require(r['request']==c['legacy_request']and r['response']['ok']and r['response']['result']==c['legacy_receipt'],'prior exact legacy replay differs '+c['id'])
        else:
            c=next(x for x in ctrl.values()if x['branch']==name)
            sr=rows(p/'SETUP-RPC-RECORDS.jsonl')
            require([x['request']for x in sr]==c['setup']and all(x['response']['ok']for x in sr),'actual adverse branch setup differs')
            if c['id']in ('C5','C7','C9'):
                legacy='LEGACY-AMBIGUITY'if c['id']=='C5'else'LEGACY-ADVERSE'
                key={'C5':'ambiguity_prior_legacy','C7':'ambiguous_scope_prior_legacy','C9':'missing_coverage_prior_legacy'}[c['id']]
                prior=fixture[key];rr=rows(p/(legacy+'.jsonl'))
                require(len(rr)==1 and rr[0]['request']==prior['request']and rr[0]['response']==prior['response'],'old adverse independent replay differs')
    require(set(qanswers)==set(main)and len(cold_times)==len(main),'incomplete warm/cold prior question denominator')
    require(sorted(allnum)==list(range(1,len(allnum)+1))and len(allnum)<=64,'actual measured request denominator/cap differs')
    for c in main:require(sum(x[0]==c and x[1]=='verify'and x[2]=='verified'for x in verified)==1,'missing exact verify control')
    for c in ctrl:require(any(x[0]==c for x in verified),'missing prospective adverse control '+c)
    first=next(x['elapsed_seconds']for x in logs['main']if x['phase']=='cold-first')
    p95=sorted(warm_times)[math.ceil(.95*len(warm_times))-1]if warm_times else None
    perf={'warm_requests':len(warm_times),'p95_seconds':p95,'first_cold_seconds':first,'cold_process_first_seconds':cold_times[0],'max_peak_RSS_KiB':max(rss),'measured_requests':len(allnum)}
    perf['passed']=p95 is not None and p95<=5 and max(first,cold_times[0])<=30 and 0<max(rss)<=768*1024
    return {'schema':'a10-independent-full-audit-v1','full_actual_gate_completed':True,'exact_book_generations':len(m),'prior_legacy_exact_before_after':2*len(main),'cold_exact_question_receipts':len(main),'exact_current_question_verifications':len(main),'adverse_cases':12,'complete_receipts_audited':len(work),'audited_requests':verified,'performance':perf,'all_gates_passed':bool(perf['passed']),'human_semantics_acquired':False,'world_commitment':False}
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('output',type=Path);args=p.parse_args()
    print(json.dumps(audit(args.output),sort_keys=True,ensure_ascii=False,indent=2))
