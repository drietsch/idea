#!/usr/bin/env python3
"""Prior authored query, exact old/cold/warm comparator and negative controls.
No human benchmark or application performance gate. Never mutates the source.
"""
import argparse, hashlib, json, os, pathlib, select, shutil, subprocess, time
P=pathlib.Path

def digest(p):
    h=hashlib.sha256()
    with p.open('rb') as f:
        for b in iter(lambda:f.read(1<<20),b''): h.update(b)
    return h.hexdigest()
def snapshot(root):
    return {str(p.relative_to(root)):(p.lstat().st_mode & 0o777,digest(p)if p.is_file()else None)for p in root.rglob('*')if not p.name.endswith('.idea.lock')}
def main():
    p=argparse.ArgumentParser()
    p.add_argument('binary',type=P)
    p.add_argument('prior_binary',type=P)
    p.add_argument('source_db',type=P)
    p.add_argument('out',type=P)
    a=p.parse_args()
    protocol=P('Idea-app/a9r-application-staging/AUTHORED-ACTUAL-PROBE-PROTOCOL.json')
    assert digest(protocol)=='072c72a4dc633391af428570874ebe55d51386448e82b2c9dc254357d6ee4389'
    text=json.loads(protocol.read_bytes())['questions'][0]
    a.out.mkdir(parents=True,exist_ok=False)
    dbdir=a.out/'disposable'
    shutil.copytree(a.source_db.parent,dbdir,ignore=shutil.ignore_patterns('*.idea.lock'))
    db=dbdir/a.source_db.name
    binary=a.binary.resolve();prior=a.prior_binary.resolve()
    before=snapshot(dbdir);source_before=snapshot(a.source_db.parent);rows=[];live=None
    def cold(op,old=False,**kw):
        st=time.monotonic()
        z=subprocess.run([prior if old else binary,db,'serve'],input=json.dumps({'op':op,**kw})+'\n',
            text=True,capture_output=True,timeout=240)
        elapsed=time.monotonic()-st
        assert z.returncode==0 and len(z.stdout.splitlines())==1,z.stderr
        ans=json.loads(z.stdout)
        rows.append({'mode':'prior_cold' if old else 'cold','op':op,'seconds':elapsed,'ok':ans['ok']})
        assert ans['ok'],ans.get('error')
        return ans['result']
    def start():
        return subprocess.Popen([binary,db,'a9v-context-serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,
            stderr=open(a.out/'stderr.log','ab'),text=True,bufsize=1)
    def warm(op,ok=True,**kw):
        st=time.monotonic()
        live.stdin.write(json.dumps({'op':op,**kw})+'\n');live.stdin.flush()
        assert select.select([live.stdout],[],[],240)[0],f'timeout: {op}'
        line=live.stdout.readline();assert line,f'no response: {op}'
        ans=json.loads(line);elapsed=time.monotonic()-st
        rows.append({'mode':'warm','op':op,'seconds':elapsed,'ok':ans['ok']})
        assert ans['ok']==ok,ans.get('error')
        return ans.get('result')
    def close():
        live.stdin.close();assert live.wait(timeout=60)==0
    def preserve(p,result):
        (a.out/p).write_text(json.dumps(result,sort_keys=True,separators=(',',':')))
    try:
        # Exact preexisting A9u proposal vs refactored cold shared core.
        old=cold('a9u-compose-propose',old=True,text=text)
        current=cold('a9u-compose-propose',text=text)
        assert current==old
        preserve('cold-original.json',old);preserve('cold-current.json',current)
        r=cold('a9u-compose-replay',text=text,receipt=current)
        assert r['status']=='verified_exact_current_compositional_receipt'

        live=start();st=warm('a9v-context-status');rows[-1]['phase']='startup_plus_first_request'
        st2=warm('a9v-context-status');rows[-1]['phase']='already_open_generation';assert st2==st
        st3=warm('a9v-context-status');rows[-1]['phase']='already_open_generation';assert st3==st
        st4=warm('a9v-context-status');rows[-1]['phase']='already_open_generation';assert st4==st
        ev=st['serving_evidence']
        assert ev['current_dependency_byte_hashes_verified_before_and_after']
        assert not ev['typed_index_integrity_replayed_this_request']
        assert ev['wrapper_and_star_catalogue_validated_at_generation_creation']
        assert not ev['wrapper_and_star_catalogue_replayed_this_request']
        assert ev['contextual_star_body_count']==6464 and not ev['query_outcome_cache_used']
        assert st['catalogue_generation_validation']==current['catalogue_index_integrity']
        z=subprocess.run([binary,db,'serve'],input='{"op":"inspect"}\n',text=True,capture_output=True,timeout=20)
        assert json.loads(z.stdout)['ok']==False

        r=warm('a9v-context-propose',text=text);rows[-1]['phase']='already_open_generation'
        assert r['core']==current and r['independent_checker_executed_this_request']
        assert r['serving_evidence']==ev
        preserve('warm-current.json',r)
        x=warm('a9v-context-replay',text=text,receipt=r);rows[-1]['phase']='already_open_generation'
        assert x['status']=='verified_exact_current_generation_receipt' and x['independent_checker_executed_this_request']
        bad=dict(r);bad['receipt_sha256']='0'*64;warm('a9v-context-replay',ok=False,text=text,receipt=bad)
        # Rejection and framing recovery are outside timed comparison reps.
        live.stdin.write('x'*(4*1024*1024+8192)+'\n');live.stdin.flush()
        assert select.select([live.stdout],[],[],240)[0], 'oversized-line timeout'
        too_large=json.loads(live.stdout.readline())
        assert not too_large['ok'] and '4 MiB' in too_large['error']
        assert warm('a9v-context-status')==st;rows[-1]['phase']='post_oversize_framing_control'
        warm('observe',ok=False,id='authored-refused-no-write',world={});rows[-1]['phase']='nonallowlisted_control'
        assert warm('a9v-context-status')==st;rows[-1]['phase']='post_nonallowlisted_control'
        close();live=None;assert snapshot(dbdir)==before

        # Cross-generation receipt refusal with the same exact graph bytes.
        live=start();warm('a9v-context-status');warm('a9v-context-replay',ok=False,text=text,receipt=r)
        f=dbdir/(db.name+'.a9t-star-private')/'PRIVATE-STARS.json';meta=f.stat()
        with f.open('r+b') as out:
            first=out.read(1);out.seek(0);out.write(bytes([first[0]^1]))
        os.utime(f,ns=(meta.st_atime_ns,meta.st_mtime_ns))
        try:
            warm('a9v-context-status',ok=False)
        finally:
            with f.open('r+b') as out:out.write(first)
            os.utime(f,ns=(meta.st_atime_ns,meta.st_mtime_ns))
        warm('a9v-context-status',ok=False);close();live=None;assert snapshot(dbdir)==before

        # Exact path replacement of the cooperative lock is also refused.
        live=start();warm('a9v-context-status')
        lock=db.with_name(db.name+'.idea.lock');original=lock.with_name(lock.name+'.displaced')
        os.rename(lock,original)
        try:
            lock.touch(mode=0o600)
            warm('a9v-context-status',ok=False)
        finally:
            lock.unlink();os.rename(original,lock)
        warm('a9v-context-status',ok=False);close();live=None
        assert snapshot(dbdir)==before and snapshot(a.source_db.parent)==source_before
        result={'schema':'idea-a9v-context-authored-smoke-v1','whole_performance_gate':False,
            'independent_human_test':False,'prior_authored_questions':1,
            'exact_prior_cold_refactored_cold_warm_core_receipts':True,'exact_warm_replay':True,
            'oversized_line_refused_and_framing_recovered':True,'mutating_operation_refused':True,
            'busy_refused':True,'tampered_receipt_refused':True,'old_generation_refused':True,
            'same_length_contextual_star_mutation_refused':True,'lock_inode_replacement_refused':True,
            'sticky_invalidation_after_restore':True,'unchanged_clone_and_source_byte_modes':True,
            'prior_binary_sha256':digest(prior),'current_binary_sha256':digest(binary),
            'timings':rows}
        preserve('SUMMARY.json',result);print(json.dumps(result))
    finally:
        if live and live.poll() is None:live.kill();live.wait()
        preserve('TIMINGS.json',rows)
if __name__=='__main__':main()
