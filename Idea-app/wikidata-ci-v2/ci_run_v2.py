"""One-shot private V2 CI supervisor. Source only; pending scope cannot request data."""
import argparse,hashlib,json,os,resource,shutil,signal,socket,sqlite3,ssl,stat,subprocess,sys,tempfile,time,urllib.error,urllib.request
from pathlib import Path
BASE=Path(__file__).resolve().parent
sys.path.insert(0,str(BASE/'native'))
import native_gate as g
C=g.C; A=g.A; N=g.N
URL='https://dumps.wikimedia.org/wikidatawiki/entities/20261223/'+A['filename']
BRANCH='refs/heads/idea-wikidata-v2-ci-20261227-once'
BASE_COMMIT='de3400135f4368c996efd7229b56af69fd01bc16'
REPO='drietsch/idea'; AUTH='ROOT_REVIEWED_ONE_SHOT_CI_V2'
MARKERS=('none','runtime_pins_verified','authored_native_pins_matched','compressed_asset_sealed','native_refs_sealed','independent_final_pins_matched')
CODES=set('authorization event runtime_pin disk_free authored_native open_redirect open_http open_timeout open_failure envelope read_timeout read_failure length stream_digest postwrite_digest reception_io native_preflight native_spawn native_deadline native_budget native_exit native_receipt native_pins independent_spawn independent_deadline independent_budget independent_exit independent_final independent_gate unknown'.split())
class Refusal(Exception):
    def __init__(self,code):
        super().__init__('refused'); self.code=code if code in CODES else 'unknown'
def need(ok,code):
    if not ok: raise Refusal(code)
def digest(p):return g.hashes(Path(p).resolve())[0]
def write(p,b):
    with p.open('xb') as f:f.write(b);f.flush();os.fsync(f.fileno())
def syncdir(p):
    fd=os.open(p,os.O_DIRECTORY);os.fsync(fd);os.close(fd)
def safe_child_status(root):
    try:
        import ci_worker_v2 as w
        d=w.r.readj(root/'independent-status.json')
        if set(d)=={'schema','last_completed','failure'} and d['schema']=='idea-wikidata-independent-ci-status-v2' and d['last_completed'] in w.MARKERS and d['failure'] in set(w.FAILURES)|{'memory_budget','unknown','ok'}:
            return {'independent_last_completed':d['last_completed'],'independent_failure':d['failure']}
    except BaseException:pass
    return {}
def receipt(code,last,identity):
    return {'status':1,'failure':code if code in CODES else 'unknown','last_completed':last if last in MARKERS else 'none','complete_exact_v2_independent':False,**identity}
def event_gate(env):
    need(env.get('GITHUB_ACTIONS')=='true' and env.get('GITHUB_REPOSITORY')==REPO and env.get('GITHUB_REF')==BRANCH and env.get('GITHUB_EVENT_NAME')=='push' and env.get('GITHUB_RUN_ATTEMPT')=='1','event')
    p=Path(env['GITHUB_EVENT_PATH']);need(p.stat().st_size<=25*1024**2,'event');ev=json.loads(p.read_bytes())
    h=env.get('GITHUB_SHA','');i=env.get('GITHUB_RUN_ID','')
    need(ev.get('created') is False and ev.get('deleted') is False and ev.get('forced') is False and ev.get('before')==BASE_COMMIT and ev.get('after')==h and len(h)==40 and all(c in '0123456789abcdef' for c in h) and i.isascii() and i.isdecimal() and 0<int(i)<2**64,'event')
    return {'github_run_id':int(i),'github_run_attempt':1,'github_head_sha':h,'github_ref':BRANCH,'github_base_sha':BASE_COMMIT,'source_manifest_sha256':digest(BASE/'SOURCE-MANIFEST.sha256')}
class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self,*a,**k):return None
def opener(req):
    return urllib.request.build_opener(NoRedirect(),urllib.request.HTTPSHandler(context=ssl.create_default_context())).open(req,timeout=25)
def check_free(p,n=1500000000):need(g.free(p)>=n,'disk_free')
def receive(root,source=A,url=URL,expected_sha=C['source_sha256'],open_fn=opener):
    # alternate arguments are injected only by authored tests; production caller uses defaults.
    asset=root/source['filename'];part=root/(source['filename']+'.partial')
    expected=(source['md5'],source['sha1'],expected_sha)
    hs=[hashlib.md5(usedforsecurity=False),hashlib.sha1(usedforsecurity=False),hashlib.sha256()];n=0
    signal.signal(signal.SIGALRM,lambda *_: (_ for _ in ()).throw(Refusal('read_timeout')));signal.alarm(300)
    try:
        try:x=open_fn(urllib.request.Request(url,headers={'User-Agent':'IDEA source verification in ephemeral CI','Accept-Encoding':'identity','Accept':'application/octet-stream'},method='GET'))
        except urllib.error.HTTPError as e:raise Refusal('open_redirect' if 300<=e.code<400 else 'open_http')
        except (socket.timeout,TimeoutError):raise Refusal('open_timeout')
        except urllib.error.URLError as e:raise Refusal('open_timeout' if isinstance(e.reason,(TimeoutError,socket.timeout)) else 'open_failure')
        except Refusal:raise
        except Exception:raise Refusal('open_failure')
        with x,part.open('xb') as f:
            length=x.headers.get('Content-Length')
            need(x.status==200 and x.geturl()==url and x.headers.get('Content-Encoding','identity').lower()=='identity' and not x.headers.get('Content-Type','').lower().startswith('text/'),'envelope')
            need(length is None or length.isdecimal() and int(length)==source['bytes'],'length')
            while True:
                try:b=x.read(min(1048576,source['bytes']-n+1))
                except (socket.timeout,TimeoutError):raise Refusal('read_timeout')
                except Refusal:raise
                except Exception:raise Refusal('read_failure')
                if not b:break
                need(n+len(b)<=source['bytes'],'length');check_free(root,1500000000+len(b));f.write(b);n+=len(b)
                for h in hs:h.update(b)
            f.flush();os.fsync(f.fileno())
        need(n==source['bytes'],'length');need(tuple(h.hexdigest() for h in hs)==expected,'stream_digest')
        got=g.hashes(part,True,True)
        need(got==(expected_sha,source['md5'],source['sha1'],source['bytes']),'postwrite_digest')
        part.rename(asset);syncdir(root);return asset
    except Refusal:raise
    except Exception:raise Refusal('reception_io')
    finally:signal.alarm(0)
def fresh_exec(p,out):
    p=p.resolve(strict=True);s=p.stat()
    need(stat.S_ISREG(s.st_mode) and s.st_size<64*1024**2 and os.access(p,os.X_OK),'runtime_pin')
    h=hashlib.sha256()
    with p.open('rb') as f,out.open('xb') as w:
        for b in iter(lambda:f.read(1048576),b''):h.update(b);w.write(b)
        w.flush();os.fsync(w.fileno())
    out.chmod(0o700)
    need(digest(out)==h.hexdigest() and out.stat().st_nlink==1 and g.same(p.stat(),s),'runtime_pin');return out
def custody_size(root):
    # Tools are private executable copies outside native exact input custody.
    return sum(g.tree(x) if x.name!='tools' else sum(g.fs(y).st_size for y in x.iterdir()) for x in root.iterdir())
def supervise(argv,root,log,err,name,wall,mem,env=None):
    need(wall>0,name+'_deadline')
    def limit():
        resource.setrlimit(resource.RLIMIT_AS,(mem,mem));resource.setrlimit(resource.RLIMIT_CORE,(0,0))
        resource.setrlimit(resource.RLIMIT_FSIZE,(N['native_full_ndjson_bytes'],)*2)
    with log.open('xb') as f,err.open('xb') as e:
        try:p=subprocess.Popen([str(x) for x in argv],cwd=BASE,stdin=subprocess.DEVNULL,stdout=f,stderr=e,env=env,preexec_fn=limit,start_new_session=True)
        except Exception:raise Refusal(name+'_spawn')
        end=time.monotonic()+wall
        try:
            while p.poll() is None:
                need(time.monotonic()<end,name+'_deadline')
                need(g.free(root)>=N['reserve_bytes'] and custody_size(root)<=N['combined_bytes'] and log.stat().st_size+err.stat().st_size<=N['native_logs_bytes'],name+'_budget');time.sleep(.25)
            need(g.free(root)>=N['reserve_bytes'] and custody_size(root)<=N['combined_bytes'] and log.stat().st_size+err.stat().st_size<=N['native_logs_bytes'],name+'_budget')
            need(p.returncode==0,name+'_exit')
        finally:
            if p.poll() is None:os.killpg(p.pid,signal.SIGKILL);p.wait()
def pins(root,binary,bzip,free):
    need(sys.version==sys.version.splitlines()[0],'runtime_pin')
    p={'source_sha256':C['source_sha256'],'notice_sha256':digest(BASE/'metadata/NOTICE'),'asset_pin_sha256':digest(BASE/'metadata/ASSET-PIN.json'),'exposure_sha256':digest(BASE/'metadata/EXPOSURE.json'),'native_binary_sha256':digest(binary),'native_source_sha256':digest(BASE/'native/NATIVE-SOURCE-MANIFEST.sha256'),'python_sha256':digest(Path(sys.executable).resolve()),'python_version':sys.version.splitlines()[0],'predownload_free_bytes':free}
    for key,name in [('oracle_sha256','oracle_v2.py'),('controller_sha256','resume_v2.py'),('launcher_sha256','custody_v2.py'),('hold_diagnostic_sha256','hold_diag_v2.py')]:p[key]=digest(BASE/'independent'/name)
    need(p['notice_sha256']==C['notice_sha256'] and p['asset_pin_sha256']==C['asset_pin_sha256'],'runtime_pin')
    return p
def prepare_metadata(c,p,bzip):
    scope=dict(p,schema='idea-wikidata-v2-preacquisition-scope-v1',authorization='separate_parent_authorized_v2_exact_private_scope',source_asset=A,caps=C['shared_caps'],recovery_policy=C['recovery_policy'],memory_bytes=536870912,campaign_started_utc_epoch=int(time.time()),custody_directory_only=True,sqlite_version=sqlite3.sqlite_version)
    # This is only the expected receipt shape here—not physical receipt/evidence.
    acquisition={'schema':'idea-wikidata-v2-acquisition-receipt-v1','asset':A,'asset_sha256':C['source_sha256'],'asset_bytes':A['bytes'],'publisher_md5':A['md5'],'publisher_sha1':A['sha1'],'separately_received':True,'verified':True}
    f=dict(p,schema='idea-wikidata-v2-native-custody-freeze-v1',asset=A,caps=N,authorization='separate_parent_authorized_exact_private_acquisition_v2',custody_directory_only=True,rustc_version='rustc 1.101.0 (4fe83d837 2026-12-22)',bzip2_sha256=digest(bzip),wrapper_sha256=digest(BASE/'native/native_gate.py'),scope_sha256=g.sha(g.canon(C['native_scope'])),preacquisition_scope_sha256=g.sha(g.canon(scope)),acquisition_receipt_sha256=g.sha(g.canon(acquisition)))
    g.freeze(g.canon(f),g.sha(g.canon(f)));g.pre_scope(g.canon(scope),f);
    sys.path.insert(0,str(BASE/'independent'));import custody_v2 as independent_gate
    independent_gate.validate_scope(scope,g.sha(g.canon(scope)),g.canon(scope));g.source_manifest((BASE/'native/NATIVE-SOURCE-MANIFEST.sha256').read_bytes())
    for name in ('NOTICE','ASSET-PIN.json','EXPOSURE.json'):write(c/name,(BASE/'metadata'/name).read_bytes())
    for name,v in [('PREACQUISITION-SCOPE.json',scope),('SCOPE.json',C['native_scope'])]:write(c/name,g.canon(v))
    write(c/'NATIVE-SOURCE-MANIFEST.sha256',(BASE/'native/NATIVE-SOURCE-MANIFEST.sha256').read_bytes())
    return f,scope,acquisition
def native(root,c,binary,bzip,f,deadline):
    approved=g.sha(g.canon(f));g.freeze(g.small(c/'FREEZE.json'),approved);g.metadata(c,f)
    need(g.tree(c)<=N['native_input_bytes'] and set(x.name for x in c.iterdir())==set(g.META)|{'FREEZE.json',A['filename']},'native_preflight')
    check_free(c,N['reserve_bytes']+N['native_index_bytes']+N['native_full_ndjson_bytes']+N['native_logs_bytes'])
    need(g.hashes(c/A['filename'],True,True)==(C['source_sha256'],A['md5'],A['sha1'],A['bytes']),'native_preflight')
    write(c/'NATIVE.lock',approved.encode())
    env={'PATH':'/usr/bin:/bin','IDEA_V2_WRAPPER_APPROVED':approved,'TMPDIR':str(c),'LANG':'C.UTF-8'}
    log=root/'native.log';err=root/'native.err'
    supervise([binary,'actual-v2-exact-private',c,approved,bzip,'--execute-frozen'],root,log,err,'native',min(7200,int(deadline-time.monotonic())),224*1024**2,env)
    need(err.stat().st_size==0 and log.stat().st_size<=65536,'native_receipt')
    out=c/'native-v2';r=g.decode(log.read_bytes().rstrip(b'\n'));need(r==g.decode(g.small(out/'NATIVE-RECEIPT-PREEXIT.json')) and r.get('native_exit_and_eof_verified') is False,'native_receipt')
    s=g.decode(g.small(out/'SUMMARY.json'));census=out/'index/source-order-census.bin';refs=out/'receipts.ndjson'
    need(digest(census)==r['census_sha256'] and census.stat().st_size==r['census_bytes']==r['records']*81 and digest(refs)==r['receipt_sha256'] and refs.stat().st_size==r['receipt_bytes']==r['projection_bytes']+r['nonprojection_bytes'] and digest(out/'SUMMARY.json')==r['native_summary_sha256'] and s['freeze_sha256']==approved,'native_pins')
    need(g.hashes(c/A['filename'],True,True)==(C['source_sha256'],A['md5'],A['sha1'],A['bytes']) and digest(c/'FREEZE.json')==approved and digest(binary)==f['native_binary_sha256'] and digest(bzip)==f['bzip2_sha256'],'native_pins')
    g.metadata(c,f);r['native_exit_and_eof_verified']=True
    write(root/'native-manifest.json',g.canon(r))
    for src,name in [(census,'census.bin'),(refs,'receipts.ndjson'),(out/'SUMMARY.json','native-summary.json'),(c/A['filename'],A['filename']),(c/'PREACQUISITION-SCOPE.json','v2-scope.json'),(c/'ACQUISITION-RECEIPT.json','acquisition-receipt.json')]:src.rename(root/name)
    shutil.rmtree(c);syncdir(root);return r
def main():
    parser=argparse.ArgumentParser();parser.add_argument('--actual-ci',action='store_true');parser.add_argument('--authored-only',action='store_true');parser.add_argument('--native-binary',type=Path,required=True);args=parser.parse_args()
    root=None;last='none';identity={};stage='authorization';deadline=time.monotonic()+19800;os.umask(0o077)
    try:
        need(args.actual_ci!=args.authored_only,'authorization')
        if args.actual_ci:
            identity=event_gate(os.environ);s=g.decode((BASE/'CI-SCOPE.json').read_bytes())
            need(s==scope_value(AUTH),'authorization')
        resource.setrlimit(resource.RLIMIT_AS,(64*1024**2,512*1024**2))
        stage='runtime_pin';root=Path(tempfile.mkdtemp(prefix='idea-v2-',dir=os.environ.get('RUNNER_TEMP'))).resolve()
        tools=root/'tools';tools.mkdir();binary=fresh_exec(args.native_binary,tools/'native');bzip=fresh_exec(Path('/usr/bin/bzip2'),tools/'bzip2')
        check_free(root,5200000000);p=pins(root,binary,bzip,g.free(root));c=root/'custody';c.mkdir();f,scope,acquisition=prepare_metadata(c,p,bzip);last='runtime_pins_verified'
        stage='authored_native';auth=root/'authored';supervise([binary,'authored-v2',auth],root,root/'authored.log',root/'authored.err','native',60,224*1024**2)
        need(digest(auth/'receipts.ndjson')=='e0fc557b74698481574fd3461d8229c03b4bc03de271c28f86eccd35f3828dc3' and digest(auth/'index/source-order-census.bin')=='efa34c4c4bf948b0eb20956d5d81a303b7ead037be5a77a0c6a36d3afe3e65fd','authored_native');last='authored_native_pins_matched';shutil.rmtree(auth)
        if args.authored_only:print(g.canon({'status':0,'last_completed':last}).decode());return 0
        check_free(root,5200000000);stage='reception_io';receive(c);last='compressed_asset_sealed'
        write(c/'ACQUISITION-RECEIPT.json',g.canon(acquisition));write(c/'FREEZE.json',g.canon(f))
        stage='native_preflight';r=native(root,c,binary,bzip,f,deadline);last='native_refs_sealed'
        stage='independent_gate';held={k:digest(root/name) for k,name in [('v2_scope_sha256','v2-scope.json'),('native_manifest_sha256','native-manifest.json'),('native_summary_sha256','native-summary.json'),('acquisition_receipt_sha256','acquisition-receipt.json')]};tmp=root/'private-tmp';tmp.mkdir();env=dict(os.environ)
        for k in ('TMPDIR','SQLITE_TMPDIR','TMP','TEMP'):env[k]=str(tmp)
        # Worker interface uses private refs only; actual independent worker is separately reviewed.
        supervise([sys.executable,BASE/'ci_worker_v2.py',root,digest(root/'v2-scope.json'),digest(root/'native-manifest.json'),digest(root/'native-summary.json'),digest(root/'acquisition-receipt.json'),binary],root,root/'independent.log',root/'independent.err','independent',min(21600,int(deadline-time.monotonic())),448*1024**2,env)
        from public_final_v2 import verified_public_result
        stage='independent_final';out=verified_public_result(root,r);need(all(out[k]==v for k,v in held.items()) and out['native_binary_sha256']==p['native_binary_sha256'] and out['native_source_sha256']==p['native_source_sha256'] and out['native_freeze_sha256']==g.sha(g.canon(f)) and out['source_sha256']==C['source_sha256'] and out['census_sha256']==r['census_sha256'] and out['receipt_sha256']==r['receipt_sha256'],'independent_final');last='independent_final_pins_matched'
        print(g.canon({'status':0,'complete_exact_v2_independent':True,'last_completed':last,**identity,**out}).decode());return 0
    except BaseException as e:
        code=e.code if isinstance(e,Refusal) else stage if stage in CODES else 'unknown'
        extra=safe_child_status(root) if root is not None and code.startswith('independent_') else {}
        print(g.canon({**receipt(code,last,identity),**extra}).decode());return 1
    finally:
        if root is not None:shutil.rmtree(root,ignore_errors=True)
def scope_value(authorization='NOT_AUTHORIZED_TEMPLATE'):
    return {'schema':'idea-wikidata-v2-ci-scope-v1','authorization':authorization,'source_asset':A,'source_sha256':C['source_sha256'],'caps':C['shared_caps'],'native_caps':N,'exposure_sha256':digest(BASE/'metadata/EXPOSURE.json'),'base_commit':BASE_COMMIT,'branch':BRANCH,'no_raw_upload':True,'no_retry':True,'no_graph_mutation':True,'job_minutes':350,'wrapper_seconds':19800}
if __name__=='__main__':sys.exit(main())
