#!/usr/bin/env python3
"""Prospective V2 exact private native gate. No fetch. Requires external approved freeze."""
import argparse,hashlib,json,os,resource,signal,stat,subprocess,sys,time
from pathlib import Path
ROOT=Path(__file__).resolve().parent
C=json.loads((ROOT/"CONTRACT.json").read_bytes()); A=C["asset"]; N=C["native_caps"]; META=C["metadata_files"]
HASH_FIELDS=set(C["hash_fields"]); FIELDS=HASH_FIELDS|{"schema","asset","caps","authorization","custody_directory_only","predownload_free_bytes","python_version","rustc_version"}
SOURCE_PATHS={"Cargo.toml","Cargo.lock","CONTRACT.json","src/main.rs","src/actual_v2.rs","src/wikidata_lexeme_stream.rs","src/wikidata_lexeme_index.rs","native_gate.py","fixtures/COMPLETE-AUTHORED.json","fixtures/COMPLETE-AUTHORED-EXPECTED.ndjson","fixtures/COMPLETE-AUTHORED-EXPECTED-CENSUS.bin","fixtures/AUTHORED-CASES.json","fixtures/AUTHORED-RECORDS.json"}
class Refused(Exception):pass
def need(test,msg):
    if not test:raise Refused(msg)
def canon(v):return json.dumps(v,sort_keys=True,separators=(",",":"),ensure_ascii=False,allow_nan=False).encode()
def decode(raw):
    def pairs(xs):
        d={}
        for k,v in xs:need(k not in d,"duplicate key");d[k]=v
        return d
    v=json.loads(raw,object_pairs_hook=pairs,parse_constant=lambda _:(_ for _ in ()).throw(Refused("nonfinite")))
    need(canon(v)==raw,"noncanonical");return v
def sha(data):return hashlib.sha256(data).hexdigest()
def validhash(s):return isinstance(s,str) and len(s)==64 and all(x in "0123456789abcdef" for x in s)
def freeze(raw,approved):
    need(validhash(approved) and sha(raw)==approved,"freeze SHA")
    f=decode(raw);need(type(f) is dict and set(f)==FIELDS,"freeze fields")
    need(f["schema"]=="idea-wikidata-v2-native-custody-freeze-v1" and f["authorization"]=="separate_parent_authorized_exact_private_acquisition_v2" and f["custody_directory_only"] is True,"separate actual authorization missing")
    need(canon(f["asset"])==canon(A) and canon(f["caps"])==canon(N),"asset/caps")
    for x in ("source_sha256","notice_sha256","asset_pin_sha256"):need(f[x]==C[x],"official source pin")
    need(all(validhash(f[x]) for x in HASH_FIELDS),"hash pins")
    need(type(f["predownload_free_bytes"]) is int and f["predownload_free_bytes"]>=5200000000 and isinstance(f["python_version"],str) and f["python_version"] and f["rustc_version"]=="rustc 1.101.0 (4fe83d837 2026-12-22)","runtime/disk")
    return f
def pre_scope(raw,f):
    p=decode(raw);need(type(p) is dict and set(p)==set(C["preacquisition_fields"]),"preacquisition fields")
    need(p["schema"]=="idea-wikidata-v2-preacquisition-scope-v1" and p["authorization"]=="separate_parent_authorized_v2_exact_private_scope" and p["custody_directory_only"] is True and canon(p["source_asset"])==canon(A) and canon(p["caps"])==canon(C["shared_caps"]) and canon(p["recovery_policy"])==canon(C["recovery_policy"]) and p["memory_bytes"]==536870912,"shared preacquisition contract")
    for k in ("source_sha256","notice_sha256","asset_pin_sha256","exposure_sha256","native_binary_sha256","native_source_sha256","oracle_sha256","controller_sha256","launcher_sha256","hold_diagnostic_sha256","python_sha256","python_version","predownload_free_bytes"):need(p[k]==f[k],"shared pin mismatch")
    need(type(p["campaign_started_utc_epoch"]) is int and p["campaign_started_utc_epoch"]>0 and isinstance(p["sqlite_version"],str) and p["sqlite_version"],"shared runtime")
    return p
def path(p):
    p=Path(p);need(p.is_absolute() and p==p.resolve(strict=True),"noncanonical path/symlink")
    return p
def fs(p,private=False):
    p=path(p);s=p.lstat();need(stat.S_ISREG(s.st_mode) and s.st_nlink==1,"nonregular/hard-linked path")
    if private:need(stat.S_IMODE(s.st_mode)==0o600 and s.st_uid==os.getuid(),"private mode/owner")
    return s
def same(a,b):return (a.st_dev,a.st_ino,a.st_mode,a.st_nlink,a.st_uid,a.st_gid,a.st_size,a.st_mtime_ns,a.st_ctime_ns)==(b.st_dev,b.st_ino,b.st_mode,b.st_nlink,b.st_uid,b.st_gid,b.st_size,b.st_mtime_ns,b.st_ctime_ns)
def small(p,private=True):
    s=fs(p,private);need(s.st_size<=65536,"metadata cap");b=p.read_bytes();need(len(b)==s.st_size and same(s,fs(p,private)),"metadata changed");return b
def hashes(p,private=False,publisher=False):
    s=fs(p,private);sha256=hashlib.sha256();md5=hashlib.md5(usedforsecurity=False);sha1=hashlib.sha1(usedforsecurity=False);n=0
    with p.open("rb") as r:
        while part:=r.read(1024*1024):
            sha256.update(part);n+=len(part)
            if publisher:md5.update(part);sha1.update(part)
    need(n==s.st_size and same(s,fs(p,private)),"file changed")
    return sha256.hexdigest(),md5.hexdigest(),sha1.hexdigest(),n
def source_manifest(raw):
    rows={}
    for line in raw.decode("ascii").splitlines():
        h,sep,p=line.partition("  ");need(sep and validhash(h) and p in SOURCE_PATHS and p not in rows,"exact source manifest");rows[p]=h
    need(set(rows)==SOURCE_PATHS,"source manifest census")
    for p,h in rows.items():need(hashes(ROOT/p)[0]==h,"source code pin mismatch")
def metadata(c,f):
    for name,key in META.items():
        raw=small(c/name);need(sha(raw)==f[key],"metadata hash")
        if name=="SCOPE.json":need(canon(decode(raw))==canon(C["native_scope"]),"native semantic scope")
        if name=="PREACQUISITION-SCOPE.json":pre_scope(raw,f)
        if name=="NATIVE-SOURCE-MANIFEST.sha256":source_manifest(raw)
def tree(p):
    p=path(p);s=p.lstat()
    if stat.S_ISREG(s.st_mode):return fs(p,True).st_size
    need(stat.S_ISDIR(s.st_mode) and stat.S_IMODE(s.st_mode)==0o700 and s.st_uid==os.getuid(),"custody mode")
    return sum(tree(x) for x in p.iterdir())
def free(p):
    d=os.statvfs(p);return d.f_bavail*d.f_frsize
def worker_limits():
    resource.setrlimit(resource.RLIMIT_AS,(N["native_and_bzip_each_as_bytes"],)*2)
    resource.setrlimit(resource.RLIMIT_CPU,(N["wall_seconds"],)*2)
    resource.setrlimit(resource.RLIMIT_FSIZE,(N["native_full_ndjson_bytes"],)*2)
    resource.setrlimit(resource.RLIMIT_CORE,(0,0))
def timeout(*_):raise Refused("hard wall")
def execute(c,approved,binary,tool):
    start=time.monotonic();signal.signal(signal.SIGALRM,timeout);signal.alarm(N["wall_seconds"]);proc=None
    os.umask(0o077);resource.setrlimit(resource.RLIMIT_AS,(N["wrapper_as_bytes"],N["native_and_bzip_each_as_bytes"]))
    try:
        # Refuse wrong approval, scope, source or caps before opening compressed body.
        c=path(c);f=freeze(small(c/"FREEZE.json"),approved)
        need({x.name for x in c.iterdir()}==set(META)|{"FREEZE.json",A["filename"]},"fresh input census")
        need(tree(c)<=N["native_input_bytes"],"native input cap");metadata(c,f)
        binary=path(binary);tool=path(tool);python=Path(sys.executable).resolve()
        need(hashes(ROOT/"native_gate.py")[0]==f["wrapper_sha256"] and hashes(python)[0]==f["python_sha256"] and sys.version.splitlines()[0]==f["python_version"],"wrapper/runtime pin")
        need(hashes(binary)[0]==f["native_binary_sha256"] and hashes(tool)[0]==f["bzip2_sha256"],"native/tool pin")
        fd=os.open(c/"NATIVE.lock",os.O_WRONLY|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW,0o600)
        with os.fdopen(fd,"wb") as w:w.write(approved.encode());w.flush();os.fsync(w.fileno())
        # All native writes charged in Rust before write; worst-case native growth
        # index + full NDJSON + bounded logs; reserve also checked while running.
        need(free(c)>=N["reserve_bytes"]+N["native_index_bytes"]+N["native_full_ndjson_bytes"]+N["native_logs_bytes"],"free reserve")
        src=c/A["filename"];expected=(C["source_sha256"],A["md5"],A["sha1"],A["bytes"])
        need(hashes(src,True,True)==expected,"exact publisher/self source mismatch")
        env={"PATH":"/usr/bin:/bin","IDEA_V2_WRAPPER_APPROVED":approved,"TMPDIR":str(c),"LANG":"C.UTF-8"}
        proc=subprocess.Popen([str(binary),"actual-v2-exact-private",str(c),approved,str(tool),"--execute-frozen"],stdin=subprocess.DEVNULL,stdout=subprocess.PIPE,stderr=subprocess.PIPE,env=env,start_new_session=True,preexec_fn=worker_limits)
        while proc.poll() is None:
            need(time.monotonic()-start<N["wall_seconds"] and free(c)>=N["reserve_bytes"] and tree(c)<=N["combined_bytes"],"live time/free/custody guard");time.sleep(.5)
        stdout,stderr=proc.communicate(timeout=1);need(len(stdout)+len(stderr)<=65536 and proc.returncode==0 and not stderr,"native exit/diagnostic")
        out=c/"native-v2";r=decode(stdout.rstrip(b"\n"));need(r==decode(small(out/"NATIVE-RECEIPT-PREEXIT.json")) and r.get("native_exit_and_eof_verified") is False,"preexit receipt")
        need(hashes(src,True,True)==expected and sha(small(c/"FREEZE.json"))==approved,"post-source/freeze");metadata(c,f)
        need(tree(c)<=N["combined_bytes"] and free(c)>=N["reserve_bytes"],"final custody/reserve")
        # Only outer wrapper attests eventual process exit; never promote the preexit file.
        r["native_exit_and_eof_verified"]=True
        fd=os.open(out/"NATIVE-REGENERATION-RECEIPT.json",os.O_WRONLY|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW,0o600)
        with os.fdopen(fd,"wb") as w:w.write(canon(r));w.flush();os.fsync(w.fileno())
        need(tree(c)<=N["combined_bytes"] and free(c)>=N["reserve_bytes"],"final receipt custody")
        print(canon(r).decode())
    finally:
        if proc is not None and proc.poll() is None:
            try:os.killpg(proc.pid,signal.SIGKILL)
            except ProcessLookupError:pass
            proc.wait()
        signal.alarm(0)
def main():
    p=argparse.ArgumentParser();p.add_argument("--custody",required=True,type=Path);p.add_argument("--approved-freeze-sha",required=True);p.add_argument("--binary",required=True,type=Path);p.add_argument("--bzip2",required=True,type=Path);p.add_argument("--execute-frozen",action="store_true");a=p.parse_args()
    need(a.execute_frozen,"explicit --execute-frozen required");execute(a.custody,a.approved_freeze_sha,a.binary,a.bzip2)
if __name__=="__main__":
    try:main()
    except (Refused,OSError,ValueError,subprocess.SubprocessError):print("REFUSED: native V2 custody gate",file=sys.stderr);sys.exit(1)
