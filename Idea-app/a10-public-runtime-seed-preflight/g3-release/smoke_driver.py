"""Fresh runtime seed A10/A10b smoke gate. Only disposable graph copies."""
import argparse,copy,subprocess,shutil,time,os,sys,math
from smoke_recipe import *
sys.path.insert(0,str(ROOT/'Idea-app/a10b-staging/audit'))
sys.path.insert(0,str(ROOT/'Idea-app/a10-audit-remediation'))
from query_audit import QueryAudit,CAP
from semantic_audit import verify_issue,verify_selected

HERE=Path(__file__).resolve().parent
def canonical(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
def persist(p,x):Path(p).write_bytes(canonical(x))
def source_hashes():
    dirs=[HERE,ROOT/'Idea-app/a10-staging/audit',ROOT/'Idea-app/a10-audit-remediation',ROOT/'Idea-app/a10b-staging/audit',ROOT/'Idea-app/a9z-staging/integration',ROOT/'Idea-app/a9z-staging/audit',ROOT/'Idea-app/a9y-audit-remediation']
    return {p.relative_to(ROOT).as_posix():sha_file(p)for d in dirs for p in sorted(d.rglob('*.py'))}
def fixtures():
    cases,f,q=design()
    return {'main':[{'ledger':x.id,'mutations':x.mutations,'request':r,'expected_answer':a,'expected_status':s}for x,r,a,s in cases],
            'ambiguity':{'ledger':f.id,'mutations':f.mutations,'request':q},'cold_main':12,'adverse_controls':12,'same_label_source_revision_control':True,'query_evidence_correction_control':corrected_transition(f)[1],
            'choice_expected':[{'interval':'seed-g3-early','answer':None,'required_observation':True},{'interval':'seed-g3-late','answer':True,'required_observation':False},{'neither':True}]}
def freeze_manifest(binary,run,closure_path):
    c=load(closure_path);z=run/'z';se=load(z/'STAGE-SEALED.json')
    require(c['whole_clean_acquisition_chain']and c['final_stage_seal_sha256']==sha_file(z/'STAGE-SEALED.json')and c['final_graph']==se['physical']==physical_manifest(z/'graph'),'independent whole clean graph closure missing')
    g2=load(run/'FROZEN-ACTUAL.json');require(g2['binary_sha256']==sha_file(binary),'binary differs from exact G2 freeze')
    src=source_hashes()
    return {'schema':'g3-fresh-synthetic-smoke-freeze-v1','binary_sha256':sha_file(binary),'g2_freeze_sha256':sha_file(run/'FROZEN-ACTUAL.json'),'g2_z_seal_sha256':sha_file(z/'STAGE-SEALED.json'),'g2_closure_report_sha256':sha_file(closure_path),'physical':se['physical'],'logical_sha256':se['logical_sha256'],'record_count':se['records'],'sources':src,'fixture_sha256':digest(fixtures()),'design':fixtures(),'cold_restore_before_query':True,'source_only_synthetic':True,'synthetic_smoke_not_full_human_english_gate':True}

def native(b,db,cmd):
    r=subprocess.run([str(b),str(db),cmd],capture_output=True,check=True,timeout=300)
    return json.loads(r.stdout)
def snapshot(b,db):
    a=physical_manifest(db.parent);book=native(b,db,'question-book');require(physical_manifest(db.parent)==a,'native Book export writes');return a,book
def clone(source,dest):
    old=physical_manifest(source);shutil.copytree(source,dest,ignore=shutil.ignore_patterns('*.idea.lock'));require(physical_manifest(dest)==old,'cold byte/mode mismatch');return dest/'idea.grafeo'
class Service:
    def __init__(self,b,db,output,cmd):
        self.binary=b;self.db=db;self.output=output;self.cmd=cmd;self.n=0;self.open()
    def open(self):
        self.err=(self.output/(self.cmd+'.stderr')).open('a');self.p=subprocess.Popen([str(self.binary),str(self.db),self.cmd],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=self.err);self.n+=1
    def close(self):
        self.p.stdin.close();r=self.p.wait(timeout=300);self.err.close();require(r==0,'native service failed')
    def restart(self):
        self.close();self.open()
    def call(self,q,name,readonly=True,raw=None):
        before=physical_manifest(self.db.parent);data=canonical(q)if raw is None else raw;start=time.monotonic()
        self.p.stdin.write(data+b'\n');self.p.stdin.flush();line=self.p.stdout.readline();require(bool(line),'native RPC missing')
        response=json.loads(line);elapsed=time.monotonic()-start;after=physical_manifest(self.db.parent)
        peak=int(re.search(r'^VmHWM:\s+(\d+)\s+kB',Path(f'/proc/{self.p.pid}/status').read_text(),re.M)[1]);require(peak<=786432 if readonly else True,'query service peak RSS exceeds 768 MiB')
        # Exact byte/mode no-write on each operation; logical export before/after
        # whole unchanged-generation groups separately.
        row={'name':name,'session':self.n,'route':self.cmd,'request':q,'request_raw':data.decode(),'response':response,'response_raw':line.decode(),'elapsed_seconds':elapsed,'service_peak_rss_kib':peak,'before':before,'after':after,'readonly':readonly}
        with(self.output/'RPC-RECORDS.jsonl').open('ab')as f:f.write(canonical(row)+b'\n')
        require(not readonly or before==after,'semantic/read-only native route altered graph')
        require(elapsed<30 if readonly else elapsed<120,'bounded cold service timeout')
        return response
def ok(x):require(x.get('ok')is True,'actual Store semantic request refused');return x['result']
def query(c,a,q,name,answer,status=None):
    r=ok(c.call({'op':'question','request':q},name));v=a.query(r,q)
    require(v['verified'] and r['answer']is answer and(status is None or r['status']==status),'actual complete native semantic prediction differs from prospective author')
    require(len(canonical(r))<=2*1024**2 and all(r['work'][k]<=lim for k,lim in CAP.items()),'query bound exceeded')
    return r
def verify(c,q,r,name):
    v=ok(c.call({'op':'verify-question','request':q,'receipt':r},name));require(v['status']=='verified_exact_current_unified_question_receipt'and v['proposal_status']==r['status']and v['receipt_sha256']==r['receipt_sha256']and v['answer']is r['answer']and v['generation_sha256']==r['generation_sha256'],'exact native verification differs')
def no(c,q,name,raw=None):
    v=c.call(q,name,raw=raw);require(v.get('ok')is False,'invalid request or exact tamper accepted')
def setup(c,f):
    if hasattr(f,'request'):return ok(c.call({'op':'a9x-scene-ingest','ledger':f.id,'request':f.request},f.id,False))
    return ok(c.call({'op':'a9z-evidence-ingest','ledger':f.id,'mutations':f.mutations},f.id,False))
def verify_fixture_book(base,after,fs):
    b=BookAudit(base);a=BookAudit(after);exp=set(b.book)
    require(all(a.book.get(k)==r for k,r in b.book.items()),'source-trained clean seed changed by query fixture setup')
    for f in fs:
        f.check(a);prefix='evidence:'+f.id
        exp.add(prefix);exp.update(f'{prefix}:r:{i:08d}'for i in range(len(f.records)));exp.update(prefix+':artifact:'+d for d in f.artifacts)
    require(exp==set(a.book),'unexpected new non-fixture Book records')
    return QueryAudit(after)
def main_execute(binary,run,closure_path,fp,out):
    expected=load(fp);require(expected==freeze_manifest(binary,run,closure_path),'G3 prospective freeze changed')
    require(not out.exists(),'already used G3 output path')
    out.mkdir(parents=True);persist(out/'FREEZE.json',expected)
    src=run/'z/graph';pristine=physical_manifest(src);db=clone(src,out/'cold-restore-graph')
    bphys,base=snapshot(binary,db);require(base==load(run/'z/BOOK.json')and bphys==pristine and base['logical_sha256']==expected['logical_sha256'],'independent cold source-only restoration differs')
    persist(out/'COLD-RESTORE-BOOK.json',base);cases,fixture,ambq=design();fs=[x[0]for x in cases]+[fixture]
    setupc=Service(binary,db,out,'serve')
    try:
        for f in fs:setup(setupc,f)
    finally:setupc.close()
    phys,book=snapshot(binary,db);persist(out/'QUERY-BOOK.json',book);a=verify_fixture_book(base,book,fs)
    c=Service(binary,db,out,'a10b-serve');receipts=[]
    try:
        for i,(f,q,y,s)in enumerate(cases):
            r=query(c,a,q,f'M{i:02}-warm',y,s);verify(c,q,r,f'M{i:02}-verify');receipts.append(r)
        # Warm unscoped ambiguity and typed A10b neutral choice.
        r=query(c,a,ambq,'C01-ambiguity',None,'abstain_ambiguous_scope')
        q0={'op':'clarify-question','request':ambq}
        def issue(name):
            result=ok(c.call(q0,name));i=verify_issue(result,a);require(i['mode']=='choose_extent'and i['issued'],'neutral selectable two-window prompt missing');return i
        def select(i,choice,name):
            h=next(h for h,d in i['by_handle'].items()if (d['scope']['interval_id']if d else None)==choice)
            req={'op':'select-question','issuance_id':i['issuance_id'],'option_handle':h};return req,ok(c.call(req,name))
        selected=[]
        for scope,y in (('seed-g3-early',None),('seed-g3-late',True)):
            i=issue(scope+'-issue');req,result=select(i,scope,scope+'-select')
            require(result['status']=='fresh_question'and result['writes']==0 and result['learning']is False and result['world_commitment']is False,'selected choice granted unsupported authority')
            s=result['fresh_result'];chosen=i['by_handle'][req['option_handle']];audit=verify_selected(s,a,i,chosen)
            require(s['answer']is y and audit['selected_rows']==4 and audit['disjoint_rows']==4 and(audit['observation_request']is not None)==(y is None),'exact selected raw partition/answer/observation mismatch')
            selected.append({'op':'verify-selected-question','request':ambq,'selected_extent':s['selected_request']['scope']['extent'],'receipt':s})
        ni=issue('neither-issue');q,v=select(ni,None,'neither-select');require(v['status']=='no_scope_selected'and v['fresh_result']is None and v['writes']==0,'Neither unsupported truth/write')
        # C02-C03 ordinary explicit A10 still refuses to silently choose scope.
        for n,i,b,e in ((2,'seed-g3-early',0,4),(3,'seed-g3-late',4,8)):
            q=copy.deepcopy(ambq);q['scope']['extent']=extent(i,b,e);v=query(c,a,q,f'C{n:02}-direct-extent',None)
            z=next(p['probe']for p in v['probes']if p['root_key'].startswith('a9z-'));require(z['reason']=='explicit_interval_extent_disagrees_with_raw_binding'and len(z['rows'])==8,'strict ordinary A10 silently filtered same-span alias')
        # C04 unsupported syntax / C05 unresolved missing ledger / C06 wrong typed extent.
        q=copy.deepcopy(cases[0][1]);q['question']='Where is the ivory tile?';query(c,a,q,'C04-unsupported',None,'unsupported')
        q=copy.deepcopy(cases[0][1]);q['scope'].update(ledger='seed-g3-nonexistent',world='seed-g3-nonexistent');query(c,a,q,'C05-missing',None,'abstain_unresolved_evidence')
        q=copy.deepcopy(cases[0][1]);q['scope']['extent']['ticks']=['t0','t1','invented-tick'];query(c,a,q,'C06-extent-mismatch',None,'abstain_unresolved_evidence')
        q=copy.deepcopy(cases[0][1]);q['unexpected']=True;no(c,{'op':'question','request':q},'C07-invalid-request')
        q={'op':'question','request':cases[0][1]};raw=canonical(q)[:-1]+b',"request":'+canonical(q['request'])+b'}';no(c,q,'C08-duplicate-request',raw)
        # C09 exact semantic receipt nonvacuously altered, rehashed.
        bad=copy.deepcopy(receipts[0]);bad['answer']=not bad['answer'];bad['receipt_sha256']=digest({k:v for k,v in bad.items()if k!='receipt_sha256'})
        no(c,{'op':'verify-question','request':cases[0][1],'receipt':bad},'C09-tamper-question-rehashed')
        # C10 real omitted disjoint row, not just invalid digest.
        bad=copy.deepcopy(selected[1]);r=bad['receipt'];require(len(r['partition'][0]['disjoint_row_indices'])==4,'no genuine disjoint row to tamper');r['partition'][0]['disjoint_row_indices'].pop();r['receipt_sha256']=digest({k:v for k,v in r.items()if k!='receipt_sha256'})
        no(c,bad,'C10-tamper-selected-disjoint-rehashed')
        # C11 wrong opaque handle and C12 restart invalidates old genuine new handle.
        i=issue('C11-issue');v=ok(c.call({'op':'select-question','issuance_id':i['issuance_id'],'option_handle':'0'*64},'C11-invalid-handle'));require(v['status']=='invalid_selection'and v['fresh_result']is None,'wrong handle accepted')
        i=issue('C12-issue');h=next(h for h,d in i['by_handle'].items()if d is not None);c.restart()
        v=ok(c.call({'op':'select-question','issuance_id':i['issuance_id'],'option_handle':h},'C12-restart-handle'));require(v['status']=='invalid_selection'and v['fresh_result']is None,'restart retained stale handle')
        for q in selected:
            v=ok(c.call(q,'cold-selected-verify'));require(v['status']=='verified_exact_current_selected_question_receipt'and v['receipt_sha256']==q['receipt']['receipt_sha256']and v['semantic_receipt_only']is True,'cold selected exact verification differs')
    finally:c.close()
    require(snapshot(binary,db)==(phys,book),'whole warm/verify/adverse/selected unchanged query graph')
    # Separate physical cold query clone, not just a warm process reset.
    cold=clone(db.parent,out/'cold-query-graph');cc=Service(binary,cold,out,'a10b-serve')
    try:
        for i,(f,q,y,s)in enumerate(cases):
            rr=query(cc,a,q,f'M{i:02}-cold',y,s);require(rr==receipts[i],'cold raw exact receipt mismatch')
    finally:cc.close()
    require(snapshot(binary,cold)==(phys,book)and physical_manifest(src)==pristine,'cold replay source/clone mutated')
    # Genuine source supersession with the same authored (not conflicting)
    # label changes activation/history identity and must stale dependent Y/Z.
    sd=out/'stale-source';sd.mkdir();sdb=clone(db.parent,sd/'graph')
    b=BookAudit(book);key=ROOTS[0];old=b.roots[key]['obs'][0]['value']['request'];q=copy.deepcopy(old)
    q['supersedes']=q['teacher']['id'];q['teacher']['id']='seed-g3-source-revision'
    sc=Service(binary,sdb,sd,'serve')
    try:
        ok(sc.call({'op':'a9x-event-challenge','id':X_IDS[0],'request':q},'same-label-source-revision',False))
        v=ok(sc.call({'op':'a9x-event-activate','id':X_IDS[0]},'revised-source-activate',False));require(v['status']=='active_conditional_behavior','same-label source revision not reactivated')
    finally:sc.close()
    sphysical,sbook=snapshot(binary,sdb);persist(sd/'BOOK.json',sbook);sa=QueryAudit(sbook)
    q=cases[3][1];sc=Service(binary,sdb,sd,'a10b-serve')
    try:
        query(sc,sa,q,'stale-dependent-source',None,'abstain_stale_relevant')
        no(sc,{'op':'verify-question','request':q,'receipt':receipts[3]},'stale-old-current-verify')
    finally:sc.close()
    require(snapshot(binary,sdb)==(sphysical,sbook),'source-stale query wrote graph')
    # Actual late witness correction must make old neutral scope handle and
    # semantic receipt stale. Existing complete certificate points to revoked
    # positive evidence: fail closed until independent reattestation.
    cd=out/'corrected-query';cd.mkdir();cdb=clone(db.parent,cd/'graph');bc=Service(binary,cdb,cd,'a10b-serve')
    try:
        ir=verify_issue(ok(bc.call({'op':'clarify-question','request':ambq},'current-before-correction')),a)
        handle=next(h for h,d in ir['by_handle'].items()if d and d['scope']['interval_id']=='seed-g3-late')
        corrected,mutation=corrected_transition(fixture);m=Service(binary,cdb,cd,'serve')
        try:
            v=ok(m.call({'op':'evidence-apply','id':fixture.id,'mutation':mutation},'actual-same-event-correction',False));require(v==corrected.view(),'actual correction exact A8 lineage differs')
        finally:m.close()
        cp,cb=snapshot(binary,cdb);persist(cd/'BOOK.json',cb);corrected.check(BookAudit(cb));ca=QueryAudit(cb)
        sr=ok(bc.call({'op':'select-question','issuance_id':ir['issuance_id'],'option_handle':handle},'stale-after-actual-correction'));require(sr['status']=='stale_scope_selection'and sr['fresh_result']is None and sr['writes']==0,'corrected witness granted old handle authority')
        no(bc,selected[1],'stale-selected-receipt-after-correction')
        query(bc,ca,ambq,'corrected-incomplete-scene',None,'abstain_unresolved_evidence')
    finally:bc.close()
    require(snapshot(binary,cdb)==(cp,cb)and physical_manifest(src)==pristine,'corrected query wrote seeded graph')
    rows=[json.loads(line)for d in (out,sd,cd)for line in (d/'RPC-RECORDS.jsonl').read_text().splitlines() if json.loads(line)['readonly']]
    warm=sorted(r['elapsed_seconds']for r in rows if re.fullmatch(r'M\d\d-warm',r['name']));require(len(warm)==12,'warm latency denominator')
    wp95=warm[math.ceil(.95*len(warm))-1];require(wp95<=5 and len(rows)==64 and all(len(r['request_raw'].encode())<=4*1024**2 for r in rows),'fixed measured 64-request/transport/warm latency cap differs')
    result={'max_service_peak_rss_kib':max(r['service_peak_rss_kib']for r in rows),'measured_query_requests':len(rows),'warm_p95_seconds':wp95,'max_cold_query_seconds':max(r['elapsed_seconds']for r in rows if re.fullmatch(r'M\d\d-cold',r['name'])),'stale_source_rpc_sha256':sha_file(sd/'RPC-RECORDS.jsonl'),'corrected_query_rpc_sha256':sha_file(cd/'RPC-RECORDS.jsonl'),'schema':'g3-fresh-synthetic-semantic-smoke-v1','main_cases':12,'warm_exact':12,'current_verify_exact':12,'cold_exact':12,'adverse_smoke_controls':12,'same_label_source_revision_control':True,'query_evidence_correction_control':True,'clarification_selected':2,'selected_cold_exact_verify':2,'selected_disjoint_complete_raw_rows':8,'whole_clean_restore_exact':True,'all_semantic_receipts_independently_audited':True,'no_query_graph_writes':True,'clean_graph_unchanged':True,'synthetic_only':True,'human_semantics_acquired':False,'not_full_historical_A10_A10b_adverse_gate':True,'freeze_sha256':sha_file(fp),'clean_graph':pristine,'clean_book_sha256':base['logical_sha256'],'query_book_sha256':book['logical_sha256'],'rpc_sha256':sha_file(out/'RPC-RECORDS.jsonl'),'all_passed':True}
    persist(out/'SUMMARY.json',result);print('G3 smoke',sha_file(out/'SUMMARY.json'))

def main():
    p=argparse.ArgumentParser();p.add_argument('binary',type=Path);p.add_argument('run',type=Path);p.add_argument('closure',type=Path);p.add_argument('freeze',type=Path);p.add_argument('--execute',type=Path);a=p.parse_args()
    if a.execute:main_execute(a.binary.resolve(),a.run.resolve(),a.closure.resolve(),a.freeze.resolve(),a.execute.resolve())
    else:
        require(not a.freeze.exists(),'existing G3 freeze');persist(a.freeze,freeze_manifest(a.binary,a.run,a.closure));print('G3 prospective freeze',sha_file(a.freeze),'no Store invocation')
if __name__=='__main__':main()
