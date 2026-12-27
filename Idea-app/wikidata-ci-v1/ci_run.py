"""Single ephemeral CI job; pending scope refuses before real network.
No raw source, native receipt, census, log or artifact leaves temporary runner."""
import argparse,bz2,hashlib,json,os,resource,shutil,signal,ssl,sqlite3,subprocess,sys,tempfile,time,urllib.request
from pathlib import Path
BASE=Path(__file__).resolve().parent
sys.path.insert(0,str(BASE/'gate-r2'))
import resume_scalable as r
from ci_constants import *
def stage_check(ok):
    if not ok:raise RuntimeError('stage_refused')
def sha(p):return r.fh(p)
def canonical(v):return r.canon(v)
class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self,*a,**k):return None
def process(args,root,name,wall,memory=None,env=None):
    """Private stdout/stderr, live custody cap; no exception/proc text printed."""
    stage_check(type(wall) is int and wall>0)
    out=root/(name+'.log')
    def limit():
        if memory:resource.setrlimit(resource.RLIMIT_AS,(memory,memory))
    with out.open('xb') as f:
        p=subprocess.Popen([str(x) for x in args],cwd=BASE,stdout=f,stderr=subprocess.STDOUT,env=env,preexec_fn=limit,start_new_session=True)
        end=time.monotonic()+wall
        try:
            while p.poll() is None:
                r.live_budget(root)
                stage_check(time.monotonic()<end)
                time.sleep(.25)
            r.live_budget(root);stage_check(p.returncode==0)
        finally:
            if p.poll() is None:
                os.killpg(p.pid,signal.SIGKILL);p.wait()
def event_gate(env):
    stage_check(env.get('GITHUB_ACTIONS')=='true' and env.get('GITHUB_REPOSITORY')==REPO and env.get('GITHUB_REF')==BRANCH and env.get('GITHUB_EVENT_NAME')=='push' and env.get('GITHUB_RUN_ATTEMPT')=='1')
    event_path=Path(env['GITHUB_EVENT_PATH']);stage_check(event_path.is_file() and event_path.stat().st_size<=25*1024**2)
    ev=json.loads(event_path.read_bytes())
    # No interpolation of branch/event strings into commands.
    stage_check(ev.get('created') is False and ev.get('deleted') is False and ev.get('forced') is False and ev.get('before')==BASE_COMMIT and ev.get('after')==env.get('GITHUB_SHA'))
    head=env.get('GITHUB_SHA','');run_id=env.get('GITHUB_RUN_ID','')
    stage_check(len(head)==40 and all(c in '0123456789abcdef' for c in head) and run_id.isascii() and run_id.isdecimal() and 0<int(run_id)<2**64)
    return {'github_run_id':int(run_id),'github_run_attempt':1,'github_head_sha':head,'github_ref':BRANCH,'github_base_sha':BASE_COMMIT,'source_manifest_sha256':sha(BASE/'SOURCE-MANIFEST.sha256')}
def receive(root):
    asset=root/SOURCE['filename'];part=root/(SOURCE['filename']+'.partial')
    stage_check(not asset.exists() and not part.exists() and shutil.disk_usage(root).free>=5200000000)
    hs=[hashlib.md5(),hashlib.sha1(),hashlib.sha256()];n=0
    signal.signal(signal.SIGALRM,lambda *_: (_ for _ in ()).throw(RuntimeError('reception_wall')))
    signal.alarm(300)
    try:
        # Exactly one request; no retry, redirect, or alternate representation.
        op=urllib.request.build_opener(NoRedirect(),urllib.request.HTTPSHandler(context=ssl.create_default_context()))
        req=urllib.request.Request(SOURCE['url'],headers={'User-Agent':'IDEA source verification in ephemeral CI','Accept-Encoding':'identity','Accept':'application/octet-stream'},method='GET')
        with op.open(req,timeout=25) as x,part.open('xb') as f:
            stage_check(x.status==200 and x.geturl()==SOURCE['url'] and x.headers.get('Content-Encoding','identity').lower()=='identity' and not x.headers.get('Content-Type','').lower().startswith('text/'))
            length=x.headers.get('Content-Length');stage_check(length is None or length.isdecimal() and int(length)==SOURCE['bytes'])
            while True:
                b=x.read(min(1048576,SOURCE['bytes']-n+1))
                if not b:break
                stage_check(n+len(b)<=SOURCE['bytes'] and shutil.disk_usage(root).free>=1500000000+len(b))
                f.write(b);n+=len(b)
                for h in hs:h.update(b)
            f.flush();os.fsync(f.fileno())
        expected=(SOURCE['md5'],SOURCE['sha1'],SOURCE['sha256']);stage_check(n==SOURCE['bytes'] and tuple(h.hexdigest() for h in hs)==expected)
        hs=[hashlib.md5(),hashlib.sha1(),hashlib.sha256()]
        with part.open('rb') as f:
            for b in iter(lambda:f.read(1048576),b''):
                for h in hs:h.update(b)
        stage_check(part.stat().st_size==SOURCE['bytes'] and tuple(h.hexdigest() for h in hs)==expected)
        part.rename(asset);r.fsdir(root);return asset
    finally:signal.alarm(0)
def authored(binary,root):
    output=root/'authored-native';process([binary,'authored',output],root,'authored-native',60,NATIVE_MEMORY)
    census=output/'index/source-order-census.bin';receipts=output/'receipts.ndjson'
    stage_check(sha(census)==AUTHORED_CENSUS and sha(receipts)==AUTHORED_RECEIPTS)
    raw=(BASE/'native/harness/fixtures/COMPLETE-AUTHORED.json').read_bytes()
    asset=root/'authored.bz2';r.write_new(asset,bz2.compress(raw))
    result=r.run(asset,census,receipts,root/'authored-ledger',sha(asset),AUTHORED_CENSUS,AUTHORED_RECEIPTS,2)
    stage_check(result['result']['records']==8 and result['result']['hold_diagnostic_native_match'] is True and sum(result['result']['hold_diagnostic']['counts']['all']['occurrences'])==25)
    return {'authored_native_and_independent':True,'authored_records':8,'authored_hold_rows':25,'authored_census_sha256':sha(census),'authored_receipts_sha256':sha(receipts)}
def native_freeze(scope_hash,exposure_sha,root,binary,free):
    return {'schema':'idea-wikidata-lexical-custody-freeze-v1','asset':r.o.ASSET,'notice_sha256':SOURCE['source_notice_sha256'],'asset_pin_sha256':SOURCE['asset_pin_sha256'],'oracle_sha256':sha(r.p),'candidate_sha256':sha(binary),'graph_sha256':'fa77862e59b5051ca850d7a75c29ce466f81cf9bd885928c9035e0265358a5f3','exposure_sha256':exposure_sha,'scope_sha256':scope_hash,'caps':r.o.CAPS,'authorization':'separate_parent_authorized_exact_private_acquisition','custody_directory_only':True,'predownload_free_bytes':free,'asset_sha256':SOURCE['sha256'],'bzip2_sha256':sha(Path('/usr/bin/bzip2').resolve()),'harness_source_sha256':sha(BASE/'NATIVE-SOURCE-MANIFEST.sha256'),'harness_lock_sha256':sha(BASE/'native/harness/Cargo.lock'),'memory_bytes':536870912,'wall_seconds':7200,'python_sha256':sha(Path(sys.executable).resolve()),'python_version':sys.version,'sqlite_version':sqlite3.sqlite_version}
def actual(binary,root,scope_hash,exposure_sha,deadline):
    free=shutil.disk_usage(root).free;stage_check(free>=5200000000)
    asset=receive(root)
    nf=native_freeze(scope_hash,exposure_sha,root,binary,free);fp=root/'native-freeze.json';r.write_new(fp,canonical(nf))
    output=root/'native-output'
    process([binary,'actual-verified',fp,sha(fp),asset,Path('/usr/bin/bzip2').resolve(),output,'--execute-frozen'],root,'native-actual',min(7200,int(deadline-time.monotonic())),NATIVE_MEMORY)
    summary=r.readj(output/'SUMMARY.json');p=summary['projection'];stage_check(summary['compressed_sha256_verified_by_harness'] is True and summary['decompressor_exit_verified_by_harness'] is True and summary['provisional'] is True)
    stage_check(p['all_source_records']==CONTRACT['expected_global']['records'] and p['asset_sha256']==SOURCE['sha256'] and p['source_order_ndjson_sha256']==CONTRACT['receipt_sha256'] and p['source_order_census_sha256']==CONTRACT['census_sha256'])
    census=output/'index/source-order-census.bin';receipts=output/'receipts.ndjson'
    stage_check(census.stat().st_size==CONTRACT['census_bytes'] and receipts.stat().st_size==CONTRACT['receipt_bytes'] and sha(census)==CONTRACT['census_sha256'] and sha(receipts)==CONTRACT['receipt_sha256'])
    census.rename(root/'census.bin');receipts.rename(root/'receipts.ndjson')
    # Previous native result pinned only for reproducibility, not independent authority.
    process([sys.executable,BASE/'ci_worker.py',root,scope_hash],root,'independent-actual',min(21600,int(deadline-time.monotonic())),INDEPENDENT_MEMORY)
    final=r.readj(root/'private-final-result.json');v=final['result']
    stage_check(v['actual_exact_independent_comparison'] is True and v['qualifies_actual_source'] is False and v['hold_diagnostic_native_match'] is True and v['records']==CONTRACT['expected_global']['records'] and v['census_sha256']==CONTRACT['census_sha256'] and v['receipts_sha256']==CONTRACT['receipt_sha256'] and v['stream_sha256']==CONTRACT['expected_global']['stream_sha256'])
    # Strictly fixed public aggregate and exact metadata hashes; no strings from rows.
    return {'status':0,'complete_exact_v1_independent':True,'lexical_candidate_authority':False,'records':v['records'],'source_sha256':SOURCE['sha256'],'census_sha256':v['census_sha256'],'receipt_sha256':v['receipts_sha256'],'decompressed_sha256':v['stream_sha256'],'local_final_head':final['head'],'local_seals':74,'hold_diagnostic':v['hold_diagnostic'],'native_binary_sha256':sha(binary),'native_freeze_sha256':sha(fp),'ci_scope_sha256':scope_hash,'predownload_free_bytes':free}
def main():
    a=argparse.ArgumentParser();a.add_argument('--authored-only',action='store_true');a.add_argument('--actual-ci',action='store_true');a.add_argument('--native-binary',type=Path,required=True);a.add_argument('--scope',type=Path);args=a.parse_args()
    # Numeric stage-only error; no unredacted stderr or stdout from processing.
    os.umask(0o077);stage=1;root=None
    signal.signal(signal.SIGTERM,lambda *_: (_ for _ in ()).throw(RuntimeError('outer_wall')))
    try:
        stage_check(args.authored_only != args.actual_ci)
        if args.actual_ci:
            run_identity=event_gate(os.environ)
            scope=r.readj(args.scope)
            stage_check(set(scope)=={'schema','authorization','source','contract','no_raw_upload','no_graph_mutation','no_retry','job_minutes','native_wall_seconds','independent_max_seconds','memory_bytes','source_notice_and_license','previous_failure_preserved','root_reviewed_exposure_sha256','base_commit','target_branch','memory_policy'} and scope['schema']=='idea-wikidata-v1-ci-one-shot-scope-v1' and scope['authorization']=='ROOT_REVIEWED_ONE_SHOT_CI_V1' and scope['source']==SOURCE and scope['contract']==CONTRACT and scope['no_raw_upload'] is True and scope['no_graph_mutation'] is True and scope['no_retry'] is True and scope['job_minutes']==350 and scope['native_wall_seconds']==7200 and scope['independent_max_seconds']==21600 and scope['memory_bytes']==TOTAL_MEMORY and scope['memory_policy']==MEMORY_POLICY and scope['base_commit']==BASE_COMMIT and scope['target_branch']==BRANCH and scope['previous_failure_preserved'] is True and isinstance(scope['root_reviewed_exposure_sha256'],str) and bool(r.o.HEX64.fullmatch(scope['root_reviewed_exposure_sha256'])))
        stage_check(SUPERVISOR_MEMORY+2*NATIVE_MEMORY==TOTAL_MEMORY and SUPERVISOR_MEMORY+INDEPENDENT_MEMORY==TOTAL_MEMORY)
        # Soft limit on supervisor; hard ceiling allows child preexec to set its own
        # smaller inherited cap. Native spawns only one bzip2 at a time; the
        # independent worker decompresses in-process, never starts a subprocess.
        resource.setrlimit(resource.RLIMIT_AS,(SUPERVISOR_MEMORY,TOTAL_MEMORY))
        stage=2;root=Path(tempfile.mkdtemp(prefix='idea-v1-',dir=os.environ.get('RUNNER_TEMP')))
        temp=root/'private-tmp';temp.mkdir(mode=0o700)
        for k in ('TMPDIR','SQLITE_TMPDIR','TMP','TEMP'):os.environ[k]=str(temp)
        tempfile.tempdir=str(temp)
        binary=args.native_binary.resolve();stage_check(binary.is_file())
        deadline=time.monotonic()+19800 # wrapper/runner has additional safety margin
        stage=3;auth=authored(binary,root)
        if args.authored_only:print(canonical({'status':0,**auth}).decode());return 0
        # Authored bytes and logs remain private; real processing separately gated.
        stage=4;actual_root=root/'actual-custody';actual_root.mkdir(mode=0o700)
        actual_temp=actual_root/'private-tmp';actual_temp.mkdir(mode=0o700)
        for k in ('TMPDIR','SQLITE_TMPDIR','TMP','TEMP'):os.environ[k]=str(actual_temp)
        tempfile.tempdir=str(actual_temp)
        stage_check(shutil.disk_usage(actual_root).free>=5200000000)
        result=actual(binary,actual_root,sha(args.scope),scope['root_reviewed_exposure_sha256'],deadline)
        print(canonical({**result,**run_identity}).decode());return 0
    except BaseException:
        print(json.dumps({'status':stage,'complete_exact_v1_independent':False},sort_keys=True));return stage
    finally:
        if root is not None:shutil.rmtree(root,ignore_errors=True)
if __name__=='__main__':sys.exit(main())
