#!/usr/bin/env python3
"""Compact lossless contextual directory from exact pinned A9v diagnostic inventory.
No novel corpus, base duplication, registration, or authority. See audit.py.
"""
import argparse, hashlib, json, os, pathlib, resource, stat

SCHEMA="idea-a9w-context-directory-v1"
CAP=512*1024*1024
CONTRACT="4ac8480920d0c3bc1a814461dc6bd5574bd3107a1fb148e437b81d85431d428a"
SOURCE="d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143"
LICENSE="b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7"
PRODUCER="5627bf325128192751099c5ca2fa51f55b97d6f6dc4711161296a1b007f884e0"
INDEPENDENT="d8525856e3d3ab53b5b101de58f9c68ae85db93c844c7afd7f4e543734b4349c"
DENOMINATOR="8e04670da41140939ac38f53335fe9a8177377792d05f863d364ed3fff1be26d"
BODY_FIELDS=("body","contexts","incoming_contexts","outbound_contexts","owner_partition")
ENTRY_FIELDS=BODY_FIELDS+("support","witness_sha256")
MAX_BODY=100000
MAX_WITNESS=150000
MAX_WORK=2000000

def need(v,m):
    if not v: raise ValueError(m)

def canon(v):
    return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(",",":")).encode()
def h(v): return hashlib.sha256(canon(v)).hexdigest()

def unique_object(pairs):
    result={}
    for k,v in pairs:
        need(k not in result,"duplicate JSON key")
        result[k]=v
    return result

def identity(s): return (s.st_dev,s.st_ino,s.st_mode,s.st_uid,s.st_gid,s.st_size,s.st_mtime_ns,s.st_ctime_ns)
def safe_file(path,digest,private=True,load=False):
    """Refuse symlinks, oversized, unexpected modes and any current-byte identity changes."""
    path=pathlib.Path(path)
    f=os.open(path,os.O_RDONLY|os.O_NOFOLLOW)
    with os.fdopen(f,"rb") as stream:
        s=os.fstat(stream.fileno())
        need(stat.S_ISREG(s.st_mode) and s.st_size<=CAP and s.st_uid==os.geteuid(),"input type/size/owner")
        if private: need(stat.S_IMODE(s.st_mode)==0o600,"private mode")
        if load:
            b=stream.read(CAP+1)
            need(len(b)==s.st_size,"input read length")
            actual=hashlib.sha256(b).hexdigest()
        else:
            actual=hashlib.file_digest(stream,"sha256").hexdigest()
        need(actual==digest,"input pin")
        need(identity(s)==identity(os.fstat(stream.fileno()))==identity(path.stat(follow_symlinks=False)),"input identity changed")
        return (json.loads(b,object_pairs_hook=unique_object) if load else None),s.st_size

def write_exclusive(path,value):
    f=os.open(path,os.O_WRONLY|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW,0o600)
    with os.fdopen(f,"wb") as s:
        writer=json.JSONEncoder(ensure_ascii=False,sort_keys=True,separators=(",",":"))
        for part in writer.iterencode(value): s.write(part.encode())
        s.write(b"\n")
        s.flush()
        os.fsync(s.fileno())

def build(producer,independent,denominator,contract,out):
    _,contract_bytes=safe_file(contract,CONTRACT,private=False)
    _,ind_bytes=safe_file(independent,INDEPENDENT)
    _,den_bytes=safe_file(denominator,DENOMINATOR)
    src,prod_bytes=safe_file(producer,PRODUCER,load=True)
    need(src["schema"]=="idea-a9v-local-complete-star-feasibility-v1" and src["diagnostic_only"] is True
         and src["source_sha256"]==SOURCE and src["license_sha256"]==LICENSE,"producer source")
    need(prod_bytes+ind_bytes+den_bytes+contract_bytes<=2**30,"combined evidence byte overflow")
    out_entries={}; witnesses=set();work=0
    for fid,e in src["entries"].items():
        work+=1
        need(set(e)==set(ENTRY_FIELDS)|{"witnesses"},"unexpected entry shape")
        need(h({k:e[k] for k in BODY_FIELDS})==fid,"body digest")
        members=sorted(e["witnesses"])
        need(members==e["witness_sha256"] and len(members)==len(set(members)) and e["support"]["witness_count"]==len(members),"member inventory")
        for wid,w in e["witnesses"].items():
            work+=1
            need(wid not in witnesses and h(w)==wid and w["fragment_sha256"]==fid,"witness collision/hash/binding")
            witnesses.add(wid)
        need(work<=MAX_WORK,"construction work cap")
        out_entries[fid]={k:e[k] for k in ENTRY_FIELDS}
    need(len(out_entries)==19900 and len(witnesses)==20572 and len(out_entries)+43352<=MAX_BODY and len(witnesses)+46558<=MAX_WITNESS,"complete global denominator")
    data={"schema":SCHEMA,"source_sha256":SOURCE,"license_sha256":LICENSE,"producer_inventory_sha256":PRODUCER,"independent_inventory_sha256":INDEPENDENT,"denominator_sha256":DENOMINATOR,"resource_contract_sha256":CONTRACT,"entries":out_entries}
    directory_bytes=len(canon(data))+1
    need(directory_bytes<=CAP and prod_bytes+ind_bytes+den_bytes+directory_bytes<=2**30,"directory byte budget")
    # Release full receipts before writing.
    del src
    need(resource.getrusage(resource.RUSAGE_SELF).ru_maxrss<=2*1024*1024,"peak RSS target exceeded")
    write_exclusive(out,data)
    result={"schema":"idea-a9w-context-directory-build-v1","directory_sha256":hashlib.file_digest(out.open("rb"),"sha256").hexdigest(),"directory_bytes":directory_bytes,"context_bodies":len(out_entries),"context_members":len(witnesses),"combined_bodies":len(out_entries)+43352,"combined_members":len(witnesses)+46558,"body_member_work":work,"producer_bytes":prod_bytes,"independent_bytes":ind_bytes,"denominator_bytes":den_bytes,"peak_rss_kib":resource.getrusage(resource.RUSAGE_SELF).ru_maxrss,"authority":False,"graph_written":False}
    need(out.stat().st_size==directory_bytes and stat.S_IMODE(out.stat().st_mode)==0o600,"directory bytes/mode")
    need(result["peak_rss_kib"]<=2*1024*1024,"peak RSS target exceeded")
    print(json.dumps(result,sort_keys=True))

def main():
    p=argparse.ArgumentParser()
    for n in ("producer","independent","denominator","contract","out"):p.add_argument(n,type=pathlib.Path)
    a=p.parse_args()
    build(a.producer,a.independent,a.denominator,a.contract,a.out)
if __name__=="__main__":main()
