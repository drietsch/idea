#!/usr/bin/env python3
"""Prospective independent V2 replay; no network or native producer."""
import argparse,hashlib,json,os,resource,sys,time,zipfile,stat,fcntl
from pathlib import Path
import resume_v2 as r
import hold_diag_v2 as hd
O=r.o;CAPS=r.V2_CAPS
NOTICE="657a168017e74fe71599948a2e0fa3a7ae9bb15fcdd5afca6f9a890dd71c99c6"
ASSET_PIN="8a22d06c1a6c3fb4614c19d372e51e4ff63df945231cf5d734510d5e8d0b1ac9"
SOURCE_SHA="d76e8f930f5a455bf705e3abceb5ffdab2bb115b37b8f7954a6696a21d37abec"
POLICY={"max_recoveries":2,"campaign_wall_seconds":86400,"allowed_retry_reason":"environment_reset_only","native_worker_wall_seconds":7200,"independent_worker_wall_seconds":21600}
SHARD=50000;EXPECTED_RECORDS=1789433
MANIFEST_KEYS={"schema","native_binary_sha256","native_source_sha256","native_freeze_sha256","native_summary_sha256","source_sha256","source_bytes","census_sha256","census_bytes","receipt_sha256","receipt_bytes","stream_sha256","stream_bytes","records","valid_ids","duplicate_distinct_ids","duplicate_source_occurrences","duplicate_index_sha256","projection_bytes","nonprojection_bytes","provisional","native_exit_and_eof_verified"}
HASH_FIELDS=("native_binary_sha256","native_source_sha256","native_freeze_sha256","native_summary_sha256","source_sha256","census_sha256","receipt_sha256","stream_sha256","duplicate_index_sha256")
def hex64(x):return isinstance(x,str) and bool(O.HEX64.fullmatch(x))
def exact_int(x):return type(x) is int
def validate_manifest(m,scope):
    req=r.req
    req(type(m) is dict and set(m)==MANIFEST_KEYS and m["schema"]=="idea-wikidata-v2-native-regeneration-receipt-v1" and m["provisional"] is True and m["native_exit_and_eof_verified"] is True,"v2_native_manifest_schema")
    req(all(hex64(m[k]) for k in HASH_FIELDS),"v2_native_hash_fields")
    req(m["native_binary_sha256"]==scope["native_binary_sha256"] and m["native_source_sha256"]==scope["native_source_sha256"] and m["source_sha256"]==SOURCE_SHA,"v2_native_source_or_binary")
    numeric=MANIFEST_KEYS-set(HASH_FIELDS)-{"schema","provisional","native_exit_and_eof_verified"}
    req(all(exact_int(m[k]) and m[k]>=0 for k in numeric),"v2_manifest_integer")
    req(m["source_bytes"]==O.ASSET["bytes"] and m["records"]==EXPECTED_RECORDS and m["census_bytes"]==81*m["records"] and m["census_bytes"]<=CAPS["index_bytes"] and m["stream_bytes"]<=CAPS["decoded_bytes"],"v2_source_shape")
    req(0<=m["duplicate_distinct_ids"]<=m["duplicate_source_occurrences"]<=m["valid_ids"]<=m["records"],"v2_duplicate_bounds")
    req(m["projection_bytes"]<=CAPS["projection_bytes"] and m["nonprojection_bytes"]<=CAPS["holds_bytes"] and 0<m["receipt_bytes"]<=CAPS["full_ndjson_bytes"] and m["projection_bytes"]+m["nonprojection_bytes"]==m["receipt_bytes"],"v2_receipt_budget")
    return {"schema":"idea-wikidata-v2-actual-contract-v1","source_sha256":m["source_sha256"],"census_sha256":m["census_sha256"],"receipt_sha256":m["receipt_sha256"],"census_bytes":m["census_bytes"],"receipt_bytes":m["receipt_bytes"],"shard_size":SHARD,"expected_global":{"records":m["records"],"stream_sha256":m["stream_sha256"],"stream_bytes":m["stream_bytes"],"census_sha256":m["census_sha256"],"valid_ids":m["valid_ids"],"duplicate_distinct_ids":m["duplicate_distinct_ids"],"duplicate_source_occurrences":m["duplicate_source_occurrences"],"duplicate_index_sha256":m["duplicate_index_sha256"]},"expected_projection_bytes":m["projection_bytes"],"expected_nonprojection_bytes":m["nonprojection_bytes"]}
def export_seal(path,zpath):
    req=r.req;req(not zpath.exists(),'export_exists')
    names={'seal.json','payload.bin'}
    req(set(p.name for p in path.iterdir())==names,'seal_members')
    s=r.readj(path/'seal.json'); d=r.valid_seal(s,50000);payload=(path/'payload.bin').read_bytes()
    req(len(payload)<=50000*81 and r.o.sha(payload)==d['payload_sha256'] and len(payload)==d['payload_bytes'] and r.o.sha(r.canon(d))==s['sha256'],'export_integrity')
    with zipfile.ZipFile(zpath,'x',zipfile.ZIP_DEFLATED) as z:
        for name,data in [('seal.json',r.canon(s)),('payload.bin',payload)]:
            i=zipfile.ZipInfo(name,(1980,1,1,0,0,0));i.external_attr=0o600<<16;i.compress_type=zipfile.ZIP_DEFLATED;z.writestr(i,data)
    with zpath.open('rb') as f:os.fsync(f.fileno())
    r.fsdir(zpath.parent)
    return {'archive_sha256':r.fh(zpath),'head':s['sha256'],'seq':d['seq'],'phase':d['phase'],'begin':d['begin'],'end':d['end']}
def import_seal(zpath,out,expected_archive_sha,expected_head,expected_parent):
    req=r.req;req(zpath.stat().st_size<=50000*81+65536+1024 and r.fh(zpath)==expected_archive_sha,'archive_hash_or_bound')
    with zipfile.ZipFile(zpath) as z:
        req(sorted(z.namelist())==['payload.bin','seal.json'],'zip_exact_members')
        req(z.getinfo('payload.bin').file_size<=50000*81 and z.getinfo('seal.json').file_size<=65536,'zip_inflate_bound')
        b=z.read('payload.bin');sb=z.read('seal.json')
    s=O.strict_load(sb);d=r.valid_seal(s,50000)
    req(r.canon(s)==sb and O.sha(r.canon(d))==s['sha256']==expected_head and d['parent']==expected_parent and O.sha(b)==d['payload_sha256'] and len(b)==d['payload_bytes'],'import_integrity')
    req(type(d['seq']) is int and 0<=d['seq']<1000,'bad_sequence')
    out.mkdir(exist_ok=True);req(not out.is_symlink(),'restore_root_symlink')
    path=out/f"seal-{d['seq']:06d}"; req(not path.exists(),'import_duplicate')
    existing=sorted(out.glob('seal-*'));req(len(existing)==d['seq'],'import_gap')
    if existing:req(r.readj(existing[-1]/'seal.json')['sha256']==expected_parent,'restore_parent')
    tmp=out/'.import-pending';tmp.mkdir();r.write_new(tmp/'seal.json',sb);r.write_new(tmp/'payload.bin',b);r.fsdir(tmp);tmp.rename(path);r.fsdir(out)
def no_symlink_path(p):
    p=p.absolute()
    for x in (p,*p.parents):
        if x.exists() or x.is_symlink():
            r.req(not x.is_symlink(),'symlink_ancestor')
    return p
def validate_attempt(attempt,f,approved_freeze_sha,trusted_head,now):
    req=r.req
    attempt_keys={'schema','freeze_sha256','attempt_index','initial_started_utc_epoch','attempt_started_utc_epoch','previous_outcome','previous_attempt_receipt_sha256','trusted_head','acquisition_receipt_sha256','native_regeneration_receipt_sha256','externally_authorized'}
    req(set(attempt)==attempt_keys and attempt['schema']=='idea-wikidata-v2-attempt-receipt-v1' and attempt['freeze_sha256']==approved_freeze_sha and attempt['externally_authorized'] is True and type(attempt['attempt_index']) is int and 0<=attempt['attempt_index']<=2,'attempt_contract')
    for k in ('initial_started_utc_epoch','attempt_started_utc_epoch'):
        req(type(attempt[k]) is int and attempt[k]>0,'attempt_time')
    req(0<=attempt['attempt_started_utc_epoch']-attempt['initial_started_utc_epoch']<86400 and 0<=now-attempt['attempt_started_utc_epoch']<3600 and now-attempt['initial_started_utc_epoch']<86400,'campaign_time')
    # Never infer reset, prior outcome, or head from restored files. These are externally
    # authorized/pinned root decisions; the launcher refuses all other retry reasons.
    req(attempt['trusted_head']==trusted_head,'attempt_head')
    if attempt['attempt_index']==0:
        req(attempt['previous_outcome'] is None and attempt['previous_attempt_receipt_sha256'] is None and trusted_head is None and attempt['acquisition_receipt_sha256']==f['new_acquisition_receipt_sha256'] and attempt['native_regeneration_receipt_sha256']==f['native_regeneration_receipt_sha256'],'initial_attempt')
    else:
        req(attempt['previous_outcome']=='environment_reset_only' and isinstance(attempt['previous_attempt_receipt_sha256'],str) and bool(O.HEX64.fullmatch(attempt['previous_attempt_receipt_sha256'])),'recovery_reason_or_history')
def validate_scope(s,approved,raw):
    req=r.req
    req(O.sha(raw)==approved and r.canon(s)==raw,"v2_approved_scope_hash")
    keys={"schema","authorization","source_asset","source_sha256","notice_sha256","asset_pin_sha256","exposure_sha256","native_binary_sha256","native_source_sha256","oracle_sha256","controller_sha256","launcher_sha256","hold_diagnostic_sha256","caps","recovery_policy","python_sha256","python_version","sqlite_version","memory_bytes","predownload_free_bytes","campaign_started_utc_epoch","custody_directory_only"}
    req(type(s) is dict and set(s)==keys and s["schema"]=="idea-wikidata-v2-preacquisition-scope-v1" and s["authorization"]=="separate_parent_authorized_v2_exact_private_scope" and s["source_asset"]==O.ASSET and s["source_sha256"]==SOURCE_SHA and s["notice_sha256"]==NOTICE and s["asset_pin_sha256"]==ASSET_PIN and s["caps"]==CAPS and s["recovery_policy"]==POLICY and s["memory_bytes"]==536870912 and s["custody_directory_only"] is True,"v2_scope_pin")
    req(all(hex64(s[k]) for k in ("native_binary_sha256","native_source_sha256","exposure_sha256","python_sha256")),"v2_scope_hash_fields")
    req(s["oracle_sha256"]==r.fh(r.p) and s["controller_sha256"]==r.fh(Path(r.__file__)) and s["launcher_sha256"]==r.fh(Path(__file__)) and s["hold_diagnostic_sha256"]==r.fh(Path(hd.__file__)),"v2_tool_hashes")
    import sqlite3
    req(s["python_sha256"]==r.fh(Path(sys.executable).resolve()) and s["python_version"]==sys.version and s["sqlite_version"]==sqlite3.sqlite_version,"v2_runtime_pin")
    req(exact_int(s["predownload_free_bytes"]) and s["predownload_free_bytes"]>=CAPS["start_free_bytes"] and exact_int(s["campaign_started_utc_epoch"]) and 0<=int(time.time())-s["campaign_started_utc_epoch"]<86400,"v2_scope_time_or_space")
def native_summary_contract(summary,m):
    req=r.req
    req(type(summary) is dict and type(summary.get("projection")) is dict,"v2_summary_schema")
    p=summary["projection"]
    sk="schema freeze_sha256 compressed_asset_sha256 compressed_sha256_verified_by_harness decompressor_exit_verified_by_harness compressed_md5_sha1_verified_by_harness independent_oracle_required projection provisional world_commitment human_semantics_acquired"
    pk="all_source_records asset_sha256 compressed_checksums_verified_by_this_module decompressor_exit_verified_by_this_module dispositions duplicate_distinct_ids duplicate_index_sha256 duplicate_source_occurrences hold_rows human_semantics_acquired independent_comparison_required index_total_bytes projection_bytes provisional receipt_bytes schema sense_resolved source_order_census_sha256 source_order_ndjson_sha256 stream_bytes stream_sha256 template_authority valid_ids world_commitment"
    req(set(summary)==set(sk.split()) and set(p)==set(pk.split()),"v2_summary_exact_keys")
    req(summary["schema"]=="idea-wikidata-native-provisional-harness-v2" and p["schema"]=="idea-wikidata-lexeme-provisional-two-pass-v2","v2_summary_namespace")
    req(summary["world_commitment"] is False and summary["human_semantics_acquired"] is False and summary["independent_oracle_required"] is True and summary["compressed_md5_sha1_verified_by_harness"] is False,"v2_harness_authority")
    req(p["asset_sha256"]==SOURCE_SHA and p["human_semantics_acquired"] is False and p["world_commitment"] is False and p["sense_resolved"] is False and p["template_authority"] is False and p["independent_comparison_required"] is True and p["compressed_checksums_verified_by_this_module"] is False and p["decompressor_exit_verified_by_this_module"] is False and exact_int(p["index_total_bytes"]) and 0<=p["index_total_bytes"]<=CAPS["index_bytes"],"v2_projection_authority")
    keys={"all_source_records":"records","source_order_census_sha256":"census_sha256","source_order_ndjson_sha256":"receipt_sha256","stream_sha256":"stream_sha256","stream_bytes":"stream_bytes","valid_ids":"valid_ids","duplicate_distinct_ids":"duplicate_distinct_ids","duplicate_source_occurrences":"duplicate_source_occurrences","duplicate_index_sha256":"duplicate_index_sha256","projection_bytes":"projection_bytes","receipt_bytes":"nonprojection_bytes"}
    req(all(p.get(k)==m[v] for k,v in keys.items()),"v2_summary_reference_mismatch")
    req(summary["compressed_asset_sha256"]==m["source_sha256"] and summary["freeze_sha256"]==m["native_freeze_sha256"] and summary["provisional"] is True and summary["compressed_sha256_verified_by_harness"] is True and summary["decompressor_exit_verified_by_harness"] is True and p["provisional"] is True,"v2_summary_source_eof")
    counts=p["dispositions"];nr=p["hold_rows"]
    req(type(counts) is dict and set(counts)<=set(hd.DISPOSITIONS) and all(exact_int(x) and x>0 for x in counts.values()) and sum(counts.values())==m["records"] and exact_int(nr) and 0<=nr<=1_000_000_000,"v2_summary_aggregate")
    return {"statuses":counts,"hold_rows":nr}
def validate_frozen(f,scope_sha,ims,iss):
    req=r.req
    keys={"schema","authorization","scope_sha256","new_acquisition_receipt_sha256","native_regeneration_receipt_sha256","native_summary_sha256","recovery_policy","worker_wall_seconds","memory_bytes"}
    req(type(f) is dict and set(f)==keys and f["schema"]=="idea-wikidata-v2-initial-independent-freeze-v1" and f["authorization"]=="separate_parent_authorized_v2_exact_private_replay" and f["scope_sha256"]==scope_sha and f["native_regeneration_receipt_sha256"]==ims and f["native_summary_sha256"]==iss and f["recovery_policy"]==POLICY and f["worker_wall_seconds"]==21600 and f["memory_bytes"]==536870912 and hex64(f["new_acquisition_receipt_sha256"]),"v2_initial_freeze")
def guarded_actual(x):
    req=r.req
    import signal
    started=time.monotonic();signal.signal(signal.SIGALRM,lambda a,b: (_ for _ in ()).throw(O.Refusal("worker_wall_cap")));signal.alarm(21600)
    paths=(x.scope,x.freeze,x.attempt_receipt,x.asset,x.census,x.receipts,x.acquisition_receipt,x.initial_native_manifest,x.initial_native_summary,x.native_manifest,x.native_summary,x.native_binary,x.out,x.exchange)
    for path in paths:no_symlink_path(path)
    custody=x.freeze.parent.resolve()
    req((custody.stat().st_mode&0o777)==0o700,"v2_custody_root")
    metadata_paths=(x.scope,x.freeze,x.attempt_receipt,x.acquisition_receipt,x.initial_native_manifest,x.initial_native_summary,x.native_manifest,x.native_summary)
    for path in (*metadata_paths,x.asset,x.census,x.receipts):
        req(path.parent.resolve()==custody and path.is_file() and not path.is_symlink() and path.stat().st_nlink==1 and (path.stat().st_mode&0o777)==0o600,"v2_custody_input")
    scope=r.readj(x.scope);validate_scope(scope,x.approved_scope_sha,x.scope.read_bytes())
    req(r.fh(x.freeze)==x.approved_freeze_sha,"v2_approved_freeze_hash")
    f=r.readj(x.freeze);ims=r.fh(x.initial_native_manifest);iss=r.fh(x.initial_native_summary)
    validate_frozen(f,x.approved_scope_sha,ims,iss)
    initial=r.readj(x.initial_native_manifest);initial_contract=validate_manifest(initial,scope)
    req(initial["native_summary_sha256"]==iss,"v2_initial_summary_hash")
    initial_agg=native_summary_contract(r.readj(x.initial_native_summary),initial)
    req(r.fh(x.attempt_receipt)==x.approved_attempt_sha,"v2_attempt_receipt_pin")
    attempt=r.readj(x.attempt_receipt);validate_attempt(attempt,f,x.approved_freeze_sha,x.trusted_head,int(time.time()))
    req(attempt["initial_started_utc_epoch"]==scope["campaign_started_utc_epoch"],"v2_campaign_start")
    req(r.fh(x.acquisition_receipt)==attempt["acquisition_receipt_sha256"] and r.fh(x.native_manifest)==attempt["native_regeneration_receipt_sha256"] and r.fh(x.native_binary)==scope["native_binary_sha256"],"v2_current_receipt_binary_hash")
    acq=r.readj(x.acquisition_receipt)
    req(set(acq)=={"schema","asset","asset_sha256","asset_bytes","publisher_md5","publisher_sha1","separately_received","verified"} and acq["schema"]=="idea-wikidata-v2-acquisition-receipt-v1" and acq["asset"]==O.ASSET and acq["asset_sha256"]==SOURCE_SHA and acq["asset_bytes"]==O.ASSET["bytes"] and acq["publisher_md5"]==O.ASSET["md5"] and acq["publisher_sha1"]==O.ASSET["sha1"] and acq["separately_received"] is True and acq["verified"] is True,"v2_acquisition_receipt")
    current=r.readj(x.native_manifest);current_contract=validate_manifest(current,scope)
    req(current["native_summary_sha256"]==r.fh(x.native_summary),"v2_current_summary_hash")
    current_agg=native_summary_contract(r.readj(x.native_summary),current)
    req(current_contract==initial_contract and current_agg==initial_agg,"v2_native_regeneration_not_exact")
    req(x.out.parent.resolve()==custody and x.exchange.parent.resolve()==custody,"v2_custody_output")
    lockfd=os.open(custody/".checkpoint-worker.lock",os.O_CREAT|os.O_NOFOLLOW|os.O_RDWR,0o600)
    req(stat.S_ISREG(os.fstat(lockfd).st_mode) and os.fstat(lockfd).st_nlink==1,"v2_worker_lock");fcntl.flock(lockfd,fcntl.LOCK_EX|fcntl.LOCK_NB)
    temp=custody/"private-tmp";temp.mkdir(mode=0o700,exist_ok=True)
    req(not temp.is_symlink() and (temp.stat().st_mode&0o777)==0o700 and not any(temp.iterdir()),"v2_temp_shape")
    for k in ("TMPDIR","SQLITE_TMPDIR","TMP","TEMP"):os.environ[k]=str(temp)
    import tempfile
    tempfile.tempdir=str(temp);r.live_budget(custody)
    resource.setrlimit(resource.RLIMIT_AS,(f["memory_bytes"],f["memory_bytes"]))
    deadline=min(started+21600,time.monotonic()+86400-(int(time.time())-attempt["initial_started_utc_epoch"]))
    remaining=int(deadline-time.monotonic());req(remaining>=1,"v2_wall_cap");signal.alarm(remaining)
    x.exchange.mkdir(mode=0o700,exist_ok=True);req(not x.exchange.is_symlink() and not any(x.exchange.iterdir()),"v2_exchange_not_empty")
    def durable(dest,head):
        r.live_budget(custody);archive=x.exchange/(dest.name+".zip");meta=export_seal(dest,archive);r.live_budget(custody)
        ready=x.exchange/"READY.json";ack=x.exchange/"ACK.json";req(not ready.exists() and not ack.exists(),"unexpected_exchange_state")
        r.write_new(ready,r.canon(meta));r.fsdir(x.exchange)
        while not ack.exists():
            req(time.monotonic()<deadline,"checkpoint_ack_wall_cap");r.live_budget(custody);time.sleep(0.5)
        v=r.readj(ack);req(v=={**meta,"durable_readback_verified":True},"checkpoint_ack_mismatch")
        ready.unlink();ack.unlink();archive.unlink();r.fsdir(x.exchange)
    local={**initial_contract,"approved_actual_freeze_sha256":x.approved_freeze_sha,"initial_native_manifest_sha256":ims,"initial_native_summary_sha256":iss,"expected_statuses":initial_agg["statuses"],"expected_hold_rows":initial_agg["hold_rows"]}
    try:return r.run(x.asset,x.census,x.receipts,x.out,local["source_sha256"],local["census_sha256"],local["receipt_sha256"],SHARD,x.trusted_head,actual_contract=local,on_seal=durable)
    finally:os.close(lockfd)
def main():
    a=argparse.ArgumentParser()
    for arg in ("scope","freeze","attempt-receipt","asset","census","receipts","out","exchange","native-binary","acquisition-receipt","initial-native-manifest","initial-native-summary","native-manifest","native-summary"):a.add_argument("--"+arg,type=Path,required=True)
    for arg in ("approved-scope-sha","approved-freeze-sha","approved-attempt-sha"):a.add_argument("--"+arg,required=True)
    a.add_argument("--trusted-head");a.add_argument("--execute-frozen",action="store_true")
    x=a.parse_args();r.req(x.execute_frozen,"no_v2_execute_authorization")
    print(r.canon(guarded_actual(x)).decode())
if __name__=="__main__":main()
