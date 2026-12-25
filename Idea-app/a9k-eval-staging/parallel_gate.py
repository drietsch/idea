#!/usr/bin/env python3
"""Frozen independent A9k executor: immutable lanes/shards and merge-only score.
Source-only amendment. Never launches generation, changes candidate or learns.
"""
import argparse, contextlib, fcntl, os, pathlib, shutil, subprocess, sys, tempfile
from window_gate import *
P=pathlib.Path
SCHEMA_EXEC='a9k-fixed-parallel-execution-v1'; SHARD_SIZE=5; DEFAULT_WORKERS=4

def schedule(case_ids,workers,shard_size=SHARD_SIZE):
    need(type(workers) is int and 1<=workers<=4 and type(shard_size) is int and shard_size==SHARD_SIZE,'workers/shard size outside frozen bounds')
    need(len(case_ids)==len(set(case_ids)),'duplicate case ids')
    return [{'shard':i//shard_size,'lane':(i//shard_size)%workers,'indices':list(range(i,min(i+shard_size,len(case_ids)))),'case_ids':case_ids[i:i+shard_size]} for i in range(0,len(case_ids),shard_size)]

@contextlib.contextmanager
def exclusive(path):
    path=P(path);path.parent.mkdir(parents=True,exist_ok=True)
    with path.open('a+b') as f:
        fcntl.flock(f,fcntl.LOCK_EX|fcntl.LOCK_NB)
        try:yield
        finally:fcntl.flock(f,fcntl.LOCK_UN)

def durable(path,obj):
    # Under the corresponding exclusive lock, discard only an uncommitted
    # temporary file left by administrative death. A committed result is never
    # rewritten; a committed start marker triggers terminal-no-retry.
    path=P(path);need(not path.exists(),'refusing to overwrite committed file')
    tmp=path.with_name(path.name+'.tmp')
    if tmp.exists():tmp.unlink()
    atomic(path,obj)

def freezecheck(cfg):
    f=load(cfg['freeze']);r=load(cfg['receipt']);p=load(cfg['population']);cases=validate_cases(p,False);pol=load(cfg['policy_table']);table=replay_table(pol)
    # Bind every executable source and exact candidate companion graph before
    # any per-case process. Candidate/population archives must be durably held
    # by the root independently of these machine-local paths.
    here=P(__file__).parent
    need(f['schema']=='a9k-exact-freeze-v1' and f['parallel_executor_sha256']==filehash(__file__) and f['evaluator_sha256']==filehash(here/'window_gate.py') and f['generator_sha256']==filehash(here/'prospective_population.py') and f['prospective_amendment_sha256']==filehash(here/'PROSPECTIVE-AMENDMENT.md'),'exact code freeze binding')
    need(f['binary_sha256']==filehash(cfg['binary']) and f['policy_receipt_sha256']==filehash(cfg['policy_table']) and f['policy_id']==cfg['policy'] and tuple(f['ks'])==KS,'candidate/policy/K freeze binding')
    need(f['source_archive_sha256'] and f['exposure_ledger_sha256'] and f['candidate_library_id'] and f['published_freeze_id'],'durable source/exposure freeze incomplete')
    src=P(cfg['db']).parent;need(P(cfg['db']).is_file(),'candidate DB missing');base=snapshot(src)
    need(sha(canon(base))==f['db_companions_sha256'],'candidate companion bytes changed')
    need(f['execution']=={'schema':SCHEMA_EXEC,'workers':cfg['workers'],'shard_size':SHARD_SIZE,'rpc_timeout_seconds':120,'within_case_mode_order':list(ARMS),'ks':list(KS),'interruption':'terminal-no-retry','score_only_after_merge':True},'execution/concurrency not prospectively frozen')
    need(r['freeze_sha256']==filehash(cfg['freeze']) and r['population_sha256']==filehash(cfg['population']) and r['case_count']==len(cases) and r['population_library_id'] and r['exposure_delta_library_id'],'durable population receipt mismatch')
    need(p['freeze_sha256']==filehash(cfg['freeze']) and p['seed_sha256']==r['seed_sha256'],'population/seed commitment mismatch')
    for key in ('eligibility_sha256','target_exposure_sha256','generation_started_sha256'):
        need(re.fullmatch('[0-9a-f]{64}',p[key]) and p[key]==r[key],'population provenance mismatch: '+key)
    need(re.fullmatch('[0-9a-f]{64}',r['population_archive_sha256']),'durable population archive hash missing')
    return cases,table,pol,base

def prepare(a):
    root=P(a.output).resolve();root.mkdir(parents=True,exist_ok=True)
    cfg={k:str(P(getattr(a,k)).resolve()) for k in ('freeze','receipt','population','binary','db','policy_table')};cfg.update(policy=a.policy,workers=a.workers)
    cases,_,_,base=freezecheck(cfg);ids=[c['id'] for c in cases]
    cfg['schema']=SCHEMA_EXEC;cfg['shards']=schedule(ids,a.workers)
    cfg['bindings']={'freeze_sha256':filehash(cfg['freeze']),'receipt_sha256':filehash(cfg['receipt']),'population_sha256':filehash(cfg['population']),'binary_sha256':filehash(cfg['binary']),'policy_table_sha256':filehash(cfg['policy_table']),'db_companions_sha256':sha(canon(base))}
    manifest={'population_sha256':cfg['bindings']['population_sha256'],'binary_sha256':cfg['bindings']['binary_sha256'],'db_companions_sha256':cfg['bindings']['db_companions_sha256'],'policy':cfg['policy'],'policy_table_sha256':cfg['bindings']['policy_table_sha256'],'ks':list(KS),'case_ids':ids,'dev':False,'evaluator_sha256':filehash(P(__file__).with_name('window_gate.py'))}
    with exclusive(root/'prepare.lock'):
        need(not (root/'manifest.json').exists(),'merged output already exists')
        for path,obj in [(root/'EXECUTION.json',cfg),(root/'EXPECTED-MANIFEST.json',manifest)]:
            if path.exists():need(load(path)==obj,'immutable preparation differs')
            else:durable(path,obj)
    print(f'prepared {len(ids)} cases, {len(cfg["shards"])} fixed shards, {a.workers} immutable worker lanes')

def checked_config(root):
    cfg=load(root/'EXECUTION.json');need(cfg['schema']==SCHEMA_EXEC,'execution schema');cases,table,pol,base=freezecheck(cfg)
    actual={'freeze_sha256':filehash(cfg['freeze']),'receipt_sha256':filehash(cfg['receipt']),'population_sha256':filehash(cfg['population']),'binary_sha256':filehash(cfg['binary']),'policy_table_sha256':filehash(cfg['policy_table']),'db_companions_sha256':sha(canon(base))}
    need(actual==cfg['bindings'] and cfg['shards']==schedule([c['id'] for c in cases],cfg['workers']),'execution binding/schedule changed')
    return cfg,cases,table,pol,base

def case_run(case,cfg,table,pol,base):
    src=P(cfg['db']).parent
    with tempfile.TemporaryDirectory(prefix='a9k-shard-case-') as td:
        clones={};rpcs={}
        try:
            for arm in (*ARMS,'ceiling'):
                cl=P(td)/arm;shutil.copytree(src,cl);need(snapshot(cl)==base,'case clone companion mismatch');clones[arm]=cl;rpcs[arm]=RPC(cfg['binary'],cl/P(cfg['db']).name,120)
            row=run_case(case,rpcs,cfg['policy'],KS,table,pol['table_sha256'])
        finally:
            errors=[]
            for r in rpcs.values():
                try:r.close()
                except Exception as e:errors.append(str(e));r.p.kill();r.p.wait()
            need(not errors,'RPC close failure: '+str(errors))
        need(all(snapshot(cl)==base for cl in clones.values()),'case clone graph mutated')
    need(snapshot(src)==base,'frozen source graph mutated');return row

def shard_receipt(root,sh,execution_sha):
    d=root/'shards'/f'{sh["shard"]:04}'
    rows=[]
    for i,cid in zip(sh['indices'],sh['case_ids']):
        fn=d/f'{i:05}.json';need(fn.exists(),'incomplete shard');r=load(fn);need(r['id']==cid,'row ID mismatch');rows.append({'index':i,'case_id':cid,'sha256':filehash(fn)})
    expected={f'{i:05}.json' for i in sh['indices']};got={p.name for p in d.glob('*.json') if re.fullmatch(r'\d{5}\.json',p.name)};need(got==expected,'unexpected shard row')
    return {'schema':'a9k-shard-receipt-v1','execution_sha256':execution_sha,'shard':sh['shard'],'lane':sh['lane'],'rows':rows,'case_count':len(rows)}

def run_lane(a):
    root=P(a.output).resolve();cfg,cases,table,pol,base=checked_config(root);need(0<=a.lane<cfg['workers'],'lane outside frozen schedule');es=filehash(root/'EXECUTION.json')
    with exclusive(root/'lanes'/f'{a.lane:02}.lock'):
        for sh in cfg['shards']:
            if sh['lane']!=a.lane:continue
            d=root/'shards'/f'{sh["shard"]:04}';d.mkdir(parents=True,exist_ok=True)
            with exclusive(d/'shard.lock'):
                receipt=d/'RECEIPT.json'
                if receipt.exists():need(load(receipt)==shard_receipt(root,sh,es),'complete shard receipt invalid');continue
                for i,cid in zip(sh['indices'],sh['case_ids']):
                    c=cases[i];need(c['id']==cid,'case schedule changed');fn=d/f'{i:05}.json';mark=d/f'{i:05}.started.json'
                    if fn.exists():need(load(fn)['id']==cid,'finalized row identity');continue
                    if mark.exists():
                        need(load(mark)=={'id':cid,'index':i,'execution_sha256':es},'started marker mismatch');durable(fn,{'id':cid,'stratum':c['stratum'],'lineage':c['lineage'],'terminal_error':'administrative interruption after immutable start marker; no retry'});continue
                    durable(mark,{'id':cid,'index':i,'execution_sha256':es})
                    try:r=case_run(c,cfg,table,pol,base)
                    except Exception as e:r={'id':cid,'stratum':c['stratum'],'lineage':c['lineage'],'terminal_error':str(e)[:1000]}
                    durable(fn,r);print(f'lane {a.lane} shard {sh["shard"]} finalized case index {i}',flush=True)
                durable(receipt,shard_receipt(root,sh,es));print(f'lane {a.lane} shard {sh["shard"]} complete',flush=True)

def run_all(a):
    root=P(a.output).resolve();cfg,_,_,_,_=checked_config(root)
    with exclusive(root/'coordinator.lock'):
        # Exactly one process per fixed lane; no output-driven work stealing or
        # runtime adjustment of arms/K/timeout/worker count. On admin stop,
        # terminate children; started case remains terminal on explicit resume.
        ps=[]
        try:
            for lane in range(cfg['workers']):ps.append(subprocess.Popen([sys.executable,str(P(__file__).resolve()),'lane','--output',str(root),'--lane',str(lane)],start_new_session=True))
            codes=[p.wait() for p in ps];need(all(c==0 for c in codes),'one or more lanes stopped; inspect admin status without scoring')
        finally:
            import signal
            for p in ps:
                if p.poll() is None:os.killpg(p.pid,signal.SIGTERM)
            for p in ps:
                if p.poll() is None:
                    try:p.wait(timeout=10)
                    except subprocess.TimeoutExpired:os.killpg(p.pid,signal.SIGKILL);p.wait()

def merge(a):
    root=P(a.output).resolve();cfg,cases,_,_,_=checked_config(root);es=filehash(root/'EXECUTION.json')
    with exclusive(root/'coordinator.lock'):
        with contextlib.ExitStack() as stack:
            for lane in range(cfg['workers']):stack.enter_context(exclusive(root/'lanes'/f'{lane:02}.lock'))
            # First validate every complete exact receipt before publishing any
            # merge manifest or copying any case row. No partial score possible.
            allrows=[]
            for sh in cfg['shards']:
                d=root/'shards'/f'{sh["shard"]:04}';p=d/'RECEIPT.json';need(p.exists(),'missing fixed shard receipt; no merge/score');r=load(p);need(r==shard_receipt(root,sh,es),'shard receipt mismatch');allrows.extend((d,row) for row in r['rows'])
            need(sorted(x['index'] for d,x in allrows)==list(range(len(cases))),'partition not complete exactly once')
            for d,row in allrows:
                i=row['index'];name=f'{i:05}.json';dest=root/name;obj=load(d/name)
                if dest.exists():need(dest.read_bytes()==(d/name).read_bytes(),'merge output conflict')
                else:durable(dest,obj)
                need(filehash(dest)==row['sha256'],'merge row hash')
            report={'schema':'a9k-fixed-merged-receipt-v1','execution_sha256':es,'shard_count':len(cfg['shards']),'case_count':len(cases),'row_sha256':[row['sha256'] for _,row in sorted(allrows,key=lambda x:x[1]['index'])]}
            if (root/'MERGED-RECEIPT.json').exists():need(load(root/'MERGED-RECEIPT.json')==report,'merge receipt already differs')
            else:durable(root/'MERGED-RECEIPT.json',report)
            manifest=load(root/'EXPECTED-MANIFEST.json');need(manifest['case_ids']==[c['id'] for c in cases],'manifest IDs changed')
            if (root/'manifest.json').exists():need(load(root/'manifest.json')==manifest,'merged manifest differs')
            else:durable(root/'manifest.json',manifest)
    print(f'merged {len(cases)} exact final rows and {len(cfg["shards"])} receipts; scorer now permitted only by root')

def score_merged(a):
    root=P(a.output).resolve();cfg,cases,_,_,_=checked_config(root);es=filehash(root/'EXECUTION.json')
    with exclusive(root/'coordinator.lock'):
        with contextlib.ExitStack() as stack:
            for lane in range(cfg['workers']):stack.enter_context(exclusive(root/'lanes'/f'{lane:02}.lock'))
            m=load(root/'MERGED-RECEIPT.json');need(m['schema']=='a9k-fixed-merged-receipt-v1' and m['execution_sha256']==es and m['case_count']==len(cases) and m['shard_count']==len(cfg['shards']),'merged receipt mismatch')
            expected=[]
            for sh in cfg['shards']:
                d=root/'shards'/f'{sh["shard"]:04}';r=load(d/'RECEIPT.json');need(r==shard_receipt(root,sh,es),'shard receipt mismatch');expected.extend(r['rows'])
            expected.sort(key=lambda r:r['index']);need([r['index'] for r in expected]==list(range(len(cases))) and [r['sha256'] for r in expected]==m['row_sha256'],'merged receipt partition mismatch')
            need(load(root/'manifest.json')==load(root/'EXPECTED-MANIFEST.json'),'complete manifest mismatch')
            for row in expected:need(filehash(root/f'{row["index"]:05}.json')==row['sha256'],'merged scored row hash mismatch')
            score(argparse.Namespace(output=str(root),dev=False))
            # Withheld punctuation scaffold is intentional and common to all
            # modes. Separately measure actual additional runtime/receipt cap
            # stops so the root resource flag cannot conceal them.
            summary=load(root/'COMPLETE-SCORE.json');rows=[load(root/f'{i:05}.json') for i in range(len(cases))];audit={'schema':'a9k-complete-execution-audit-v1','base_score_sha256':filehash(root/'COMPLETE-SCORE.json'),'approval':False,'case_count':len(rows)}
            if not any('terminal_error' in r for r in rows):
                def added(r,a,k):
                    st=r['arm'][a][str(k)]['statuses'];return any(n and (('budget' in status and status!='unresolved_window_count_budget') or status=='unknown_resource_limit') for status,n in st.items())
                counts={str(k):{a:sum(added(r,a,k) for r in rows) for a in ARMS} for k in KS};audit['additional_resource_stop_cases']=counts;v=counts['8'];gate=all(v['learned']/len(rows)<=v[a]/len(rows)+.02 for a in ('document','lexical'));audit['additional_resource_stop_gate']=gate;audit['approval']=bool(summary['approval'] and gate)
            atomic(root/'COMPLETE-EXECUTION-AUDIT.json',audit);print(json.dumps(audit,sort_keys=True))

def main():
    p=argparse.ArgumentParser();sub=p.add_subparsers(dest='cmd',required=True);a=sub.add_parser('prepare')
    for k in ('freeze','receipt','population','binary','db','policy-table','policy','output'):a.add_argument('--'+k,required=True)
    a.add_argument('--workers',type=int,default=DEFAULT_WORKERS)
    for name in ('run-all','lane','merge','score'):
        x=sub.add_parser(name);x.add_argument('--output',required=True)
        if name=='lane':x.add_argument('--lane',type=int,required=True)
    a=p.parse_args();{'prepare':prepare,'run-all':run_all,'lane':run_lane,'merge':merge,'score':score_merged}[a.cmd](a)
if __name__=='__main__':main()
