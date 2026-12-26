#!/usr/bin/env python3
"""Independent full directory/base audit, intentionally no builder import.
Verify all exact existing source evidence, never register or make syntax claims.
"""
import argparse, collections, hashlib, json, os, pathlib, resource, stat

BODY=("body","contexts","incoming_contexts","outbound_contexts","owner_partition")
DIR_FIELDS=set(BODY)|{"support","witness_sha256"}
PIN={
 "producer":"5627bf325128192751099c5ca2fa51f55b97d6f6dc4711161296a1b007f884e0",
 "independent":"d8525856e3d3ab53b5b101de58f9c68ae85db93c844c7afd7f4e543734b4349c",
 "denominator":"8e04670da41140939ac38f53335fe9a8177377792d05f863d364ed3fff1be26d",
 "index":"3c9615e4db4768b8f8b3e63cc54bc3896c859d4fc7233ea8a7929d2aeeeaa9b9",
 "contract":"4ac8480920d0c3bc1a814461dc6bd5574bd3107a1fb148e437b81d85431d428a",
 "source":"d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143",
 "license":"b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7",
}
MAX_WORK=2_000_000
def check(b,why):
    if not b: raise RuntimeError(why)
def digest(b):return hashlib.sha256(b).hexdigest()
def canonical(value):return json.dumps(value,ensure_ascii=False,sort_keys=True,separators=(",",":")).encode()
def object_pairs(items):
    result=dict(items);check(len(items)==len(result),"duplicate JSON key");return result
def signature(s):return (s.st_dev,s.st_ino,s.st_uid,s.st_gid,s.st_mode,s.st_size,s.st_ctime_ns,s.st_mtime_ns)
def read(path,kind,parse=True,expected=None):
    private=kind!="contract"; path=pathlib.Path(path)
    with os.fdopen(os.open(path,os.O_NOFOLLOW|os.O_RDONLY),"rb") as f:
        pre=os.fstat(f.fileno())
        check(stat.S_ISREG(pre.st_mode) and pre.st_size<=512*2**20 and pre.st_uid==os.geteuid(),"input bounds")
        if private:check(stat.S_IMODE(pre.st_mode)==0o600,"mode")
        if parse:
            buf=f.read(512*2**20+1);sha=digest(buf);check(len(buf)==pre.st_size,"current length")
        else:sha=hashlib.file_digest(f,"sha256").hexdigest()
        check((kind=="directory" and (expected is None or expected==sha)) or (kind!="directory" and PIN[kind]==sha),"current pin")
        check(signature(pre)==signature(os.fstat(f.fileno()))==signature(path.stat(follow_symlinks=False)),"current identity")
    return (json.loads(buf,object_pairs_hook=object_pairs) if parse else None),sha,pre.st_size
def sha(value):return digest(canonical(value))
def is_digest(x):return isinstance(x,str) and len(x)==64 and all(c in "0123456789abcdef" for c in x)
def membership_body_ids(index):
    dct=index["entries"]; bset=set();wset=set(); work=0
    check(index["schema"]=="idea-a9s-private-complete-fragment-index-v1","index schema")
    # A9s entry_set commitment is domain-separated and length-framed.
    entry_set=hashlib.sha256(b"idea-a9s-entry-set-v1\0")
    for bid,row in sorted(dct.items()):
        work+=1
        check(set(row)=={"body","support","witness_sha256"} and sha(row["body"])==bid,"base body digest")
        check(bid not in bset,"base collision")
        bset.add(bid)
        members=row["witness_sha256"]; sup=row["support"]
        slots={str(v["vertex"])for v in row["body"]["vertices"] if "slot" in v["lexical"]}
        check(members==sorted(set(members)) and len(members)==sup["witness_count"] and 0<sup["document_count"]<=len(members) and set(sup["slots"])==slots,"base exact members")
        for v in sup["slots"].values():
            check(v["doc_count"]==sup["document_count"] and 0<v["lemma_count"]<=len(members) and v["cross_doc_distinct"]==(v["doc_count"]>=2 and v["lemma_count"]>=2),"base slot metadata")
        check(sup["reusable"]==(sup["document_count"]>=2 and all(v["cross_doc_distinct"]for v in sup["slots"].values())),"base reusable metadata")
        frame=canonical([bid,bid,sup,members]);entry_set.update(len(frame).to_bytes(8,"big"));entry_set.update(frame)
        for mid in members:
            work+=1
            check(is_digest(mid) and mid not in wset,"base duplicate member");wset.add(mid)
    check(entry_set.hexdigest()==index["full_replay"]["entry_set_sha256"],"base entire entry set commitment")
    c=index["full_replay"]["counts"]
    check(len(bset)==c["bodies"]==43352 and len(wset)==c["witnesses"]==46558,"base full count")
    return bset,wset,work
def audit(target,producer,independent,denominator,index,contract):
    _,_,resource_bytes=read(contract,"contract",False)
    base,indexsha,index_bytes=read(index,"index")
    bset,wset,work=membership_body_ids(base)
    del base
    p,ps,prod_bytes=read(producer,"producer")
    i,ish,ind_bytes=read(independent,"independent")
    d,ds,den_bytes=read(denominator,"denominator")
    directory,dir_sha,dir_bytes=read(target,"directory")
    check(prod_bytes+ind_bytes+den_bytes+index_bytes+resource_bytes+dir_bytes<=2**30,"combined input bytes")
    check(set(directory)=={"schema","source_sha256","license_sha256","producer_inventory_sha256","independent_inventory_sha256","denominator_sha256","resource_contract_sha256","entries"},"directory root")
    check(directory["schema"]=="idea-a9w-context-directory-v1" and directory["source_sha256"]==p["source_sha256"]==PIN["source"] and directory["license_sha256"]==p["license_sha256"]==PIN["license"],"source/license/diagnostic")
    check((directory["producer_inventory_sha256"],directory["independent_inventory_sha256"],directory["denominator_sha256"],directory["resource_contract_sha256"])==(ps,ish,ds,PIN["contract"]),"directory exact provenance")
    P,I,T=p["entries"],i["entries"],directory["entries"]
    check(set(P)==set(I)==set(T) and len(T)==19900 and set(T).isdisjoint(bset),"complete exact directory set")
    members=0;reusable=0;reuse_witness=0
    for body_id,row in T.items():
        work+=1
        prior=P[body_id]; other=I[body_id]
        check(set(row)==DIR_FIELDS and set(prior)==DIR_FIELDS|{"witnesses"},"exact field coverage")
        body_projection={k:row[k] for k in BODY}
        check(sha(body_projection)==body_id and all(row[k]==prior[k] for k in DIR_FIELDS),"lossless body/owner/support/membership conversion")
        check(sha({k:row[k] for k in BODY if k!="owner_partition"})==other["legacy_id"],"independent exact prior body identity")
        expected={m[3]:(m[0],m[1],m[2]) for m in other["source_members"]}
        check(len(expected)==len(other["source_members"]) and row["witness_sha256"]==sorted(expected)==sorted(prior["witnesses"]),"full exact member directory")
        groups=set();attrs=collections.defaultdict(set)
        actual=prior["witnesses"]
        slotkeys={str(v["vertex"])for v in row["body"]["vertices"] if "slot" in v["lexical"]}
        for mid,raw in actual.items():
            work+=1
            check(mid not in wset and sha(raw)==mid and raw["fragment_sha256"]==body_id,"exact receipt hash or collision")
            check(expected[mid]==(raw["block_sha256"],raw["original_mapping"],row["body"]["abstraction"]),"independent source mapping")
            check(set(raw["slot_lemma_sha256"])==slotkeys,"slot membership mismatch")
            groups.add(raw["group"])
            for key,lemma in raw["slot_lemma_sha256"].items():attrs[key].add(lemma)
            wset.add(mid);members+=1
        support={"document_count":len(groups),"witness_count":len(actual),"slots":{k:{"doc_count":len(groups),"lemma_count":len(attrs[k]),"cross_doc_distinct":len(groups)>=2 and len(attrs[k])>=2}for k in slotkeys}}
        support["reusable"]=len(groups)>=2 and all(v["cross_doc_distinct"]for v in support["slots"].values())
        check(support==row["support"] and support["reusable"]==other["reusable"],"independent complete support verification")
        reusable+=support["reusable"];reuse_witness+=len(actual)*support["reusable"]
    check(members==20572 and reusable==109 and reuse_witness==333,"context audited denominator")
    check(len(d)==len(i["denominator"])==12544,"whole source block denominator")
    total_decisions=0
    for a,b in zip(d,i["denominator"]):
        work+=1;check(a["block_sha256"]==b["block_sha256"],"whole source block sequence")
        if b["status"]=="invalid":
            check(a["status"] not in ("eligible","no_wrapper") and not a["projections"],"invalid status")
        else:
            check(a["status"]==b["status"],"status")
            if b["status"]=="eligible":
                check(a["complete_tree_sha256"]==b["complete_tree_sha256"] and a["basic_tokens"]==b["basic_tokens"],"tree metadata")
            # independent source parser ordering not semantically significant
            key=lambda v:(tuple(v["source_ids"]),v["mode"])
            ls=sorted(a["projections"],key=key);rs=sorted(b["projections"],key=key)
            check(ls==rs and len({key(x)for x in ls})==len(ls),"exact projection inventory")
            total_decisions+=len(ls);work+=len(ls)
    check(total_decisions==98962,"projection total")
    check(len(bset)+len(T)==63252 and len(wset)==67130 and len(bset)+len(T)<=100000 and len(wset)<=150000 and work<=MAX_WORK,"diagnostic global bounds")
    peak=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
    check(peak<=2*1024*1024,"RSS target")
    # Verify original directory bytes again, after complete examination.
    _,after,_=read(target,"directory",False,dir_sha)
    check(after==dir_sha,"directory changed")
    result={"schema":"idea-a9w-directory-exact-audit-v1","directory_sha256":dir_sha,"directory_bytes":dir_bytes,"producer_inventory_sha256":ps,"independent_inventory_sha256":ish,"denominator_sha256":ds,"base_index_sha256":indexsha,"complete_exact_context_body_set":True,"complete_exact_source_member_set":True,"complete_support_replay":True,"complete_base_dir_identity":True,"base_bodies":len(bset),"base_members":46558,"context_bodies":len(T),"context_members":members,"reusable_context_bodies":reusable,"reusable_context_members":reuse_witness,"combined_bodies":len(bset)+len(T),"combined_members":len(wset),"whole_source_blocks":len(d),"projection_mode_decisions":total_decisions,"validation_work":work,"combined_bytes":prod_bytes+ind_bytes+den_bytes+index_bytes+resource_bytes+dir_bytes,"peak_rss_kib":peak,"graph_written":False,"registration_authority":False}
    print(json.dumps(result,sort_keys=True))
def main():
    p=argparse.ArgumentParser()
    for k in ("target","producer","independent","denominator","index","contract"):p.add_argument(k,type=pathlib.Path)
    a=p.parse_args();audit(a.target,a.producer,a.independent,a.denominator,a.index,a.contract)
if __name__=="__main__":main()
