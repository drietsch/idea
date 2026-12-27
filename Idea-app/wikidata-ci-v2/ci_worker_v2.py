"""One-shot private CI independent worker; frozen oracle is unchanged.
No networking, no external ACK/recovery, no public output. Fixed diagnostic enums
only, plus private exact aggregate result for a separately checked supervisor.
"""
import json, os, resource, sys, time
from pathlib import Path
BASE=Path(__file__).resolve().parent
sys.path.insert(0,str(BASE/'independent' if (BASE/'independent').is_dir() else BASE))
import custody_v2 as c
r=c.r; O=c.O; hd=c.hd
WORKER_MEMORY=448*1024**2
FAILURES={
 'budget':{'custody_resource_cap','live_free_space_reserve','index_cap','projection_budget','v2_receipt_budget','decoded_byte_cap','framing_depth_cap','record_count_cap','resource_unvalidated'},
 'native_manifest_mismatch':{'v2_native_manifest_schema','v2_native_hash_fields','v2_native_source_or_binary','v2_manifest_integer','v2_source_shape','v2_duplicate_bounds','v2_summary_schema','v2_summary_exact_keys','v2_summary_namespace','v2_harness_authority','v2_projection_authority','v2_summary_reference_mismatch','v2_summary_source_eof','v2_summary_aggregate','native_manifest_pin','native_summary_pin'},
 'source_or_input_pin_mismatch':{'actual_contract_mismatch','actual_publisher_hash','actual_final_publisher_hash','asset_name_or_size_mismatch','publisher_checksum_mismatch','input_hash','native_reference_size','source_pin','census_pin','receipt_pin','binary_pin'},
 'strict_eof_or_framing':{'empty_compressed_source','truncated_compressed_member','invalid_compressed_member','truncated_array','truncated_entity','truncated_string_entity','not_single_json_array','trailing_bytes_after_array','trailing_array_comma','missing_array_element','invalid_array_separator','mismatched_entity_bracket','entity_not_object','census_eof','projection_eof'},
 'census_row_mismatch':{'native_census_mismatch','census_digest','projection_census_frame','projection_id','ordinal','census_file_shape','census_id'},
 'global_identity_mismatch':{'actual_v2_global_native_pin_mismatch','projection_id_missing'},
 'receipt_row_mismatch':{'receipt_shape','native_receipt_mismatch','projection_count','resumed_receipt_hash'},
 'final_seal_mismatch':{'final_input_hash','independent_native_diagnostic_mismatch','diagnostic_reason_crosscheck','actual_v2_projection_native_pin_mismatch','actual_v2_native_aggregate_pin_mismatch','actual_v2_seal_count','extra_seals','final_summary','seal_count','seal_chain','seal_ranges','complete_marker'},
 'custody_refused':{'not_regular','symlink_ancestor','custody_symlink','custody_nonregular','custody_root','custody_input','output_exists','one_custody_root','json_file_bound','not_canonical'},
 'scope_refused':{'v2_approved_scope_hash','v2_scope_pin','v2_scope_hash_fields','v2_tool_hashes','v2_runtime_pin','v2_scope_time_or_space','v2_initial_freeze','scope_pin','acquisition_pin','acquisition_schema','worker_memory'},
}
MARKERS=('native_completed_upstream','native_refs_rechecked','independent_global_matched','independent_final_pins_matched')
def failure_code(exc):
    if isinstance(exc,MemoryError):return 'memory_budget'
    if isinstance(exc,(O.Refusal,ValueError)) and len(exc.args)==1 and type(exc.args[0]) is str:
        # Exact closed token membership only; never interpolate exception text.
        for group,codes in FAILURES.items():
            if exc.args[0] in codes:return group
    return 'unknown'
def status(marker,code):
    if marker not in MARKERS:marker=MARKERS[0]
    if code not in set(FAILURES)|{'memory_budget','unknown','ok'}:code='unknown'
    return {'schema':'idea-wikidata-independent-ci-status-v2','last_completed':marker,'failure':code}
def private_input(p,root):
    c.no_symlink_path(p)
    r.req(p.parent.resolve()==root and p.is_file() and not p.is_symlink() and p.stat().st_nlink==1 and p.stat().st_mode&0o777==0o600,'custody_input')
def check_sha(path,want,code):
    r.req(c.hex64(want) and r.fh(path)==want,code)
def output_new(path,value):
    r.write_new(path,r.canon(value));r.fsdir(path.parent)
def acquisition_matches(acq):
    return acq=={'schema':'idea-wikidata-v2-acquisition-receipt-v1','asset':O.ASSET,'asset_sha256':c.SOURCE_SHA,'asset_bytes':O.ASSET['bytes'],'publisher_md5':O.ASSET['md5'],'publisher_sha1':O.ASSET['sha1'],'separately_received':True,'verified':True}
def validate_complete(result,ledger,m,agg):
    v=result['result']; head=result['head']
    expected=c.validate_manifest(m,{'native_binary_sha256':m['native_binary_sha256'],'native_source_sha256':m['native_source_sha256']})
    r.req(set(result)=={'head','result'} and c.hex64(head) and v['actual_exact_independent_comparison'] is True and v['authored_complete'] is False and v['qualifies_actual_source'] is False and v['hold_diagnostic_native_match'] is True and all(v[k]==q for k,q in expected['expected_global'].items()) and v['receipts_sha256']==m['receipt_sha256'] and v['projection_bytes']==m['projection_bytes'] and v['receipt_bytes']==m['nonprojection_bytes'] and v['statuses']==agg['statuses'] and sum(v['hold_reasons'].values())==agg['hold_rows'],'final_summary')
    hd.validate(v['hold_diagnostic']['counts'])
    r.req(v['hold_diagnostic']==hd.report(v['hold_diagnostic']['counts']) and set(v['statuses'])<=set(hd.DISPOSITIONS) and set(v['hold_reasons'])<=set(hd.REASONS) and set(v['languages'])=={'Q1860','other_valid_QID','unknown'} and all(type(q) is int and q>=0 for group in ('statuses','hold_reasons','languages') for q in v[group].values()) and sum(v['statuses'].values())==sum(v['languages'].values())==m['records'],'final_summary')
    r.req(validate_local_seals(ledger,m['records'],c.SHARD,head,v)==74,'seal_count')
def validate_local_seals(ledger,records,shard,head,v):
    # Derive shape from independently validated exact denominator and shard size.
    # Actual caller still insists on 74; this helper is also exercised authored-only.
    count=(records+shard-1)//shard
    seals=sorted(ledger.glob('seal-*'));r.req(len(seals)==2*count+2,'seal_count')
    previous=None;root=None
    for i,p in enumerate(seals):
        s=r.readj(p/'seal.json'); d=r.valid_seal(s,shard)
        r.req(d['seq']==i and O.sha(r.canon(d))==s['sha256'] and r.fh(p/'payload.bin')==d['payload_sha256'] and (p/'payload.bin').stat().st_size==d['payload_bytes'],'seal_chain')
        if previous is not None:r.req(d['parent']==previous and d['freeze']==root,'seal_chain')
        else:
            root=d['freeze'];r.req(d['parent']==root,'seal_chain')
        previous=s['sha256']
        phase='census' if i<count else 'global' if i==count else 'projection' if i<2*count+1 else 'complete'
        b=(i if i<count else i-count-1)*shard if phase in ('census','projection') else 0
        e=min(b+shard,records) if phase in ('census','projection') else records
        r.req(d['phase']==phase and d['begin']==b and d['end']==e,'seal_ranges')
    r.req(previous==head and d['metadata']==v,'complete_marker')
    return len(seals)
def execute(root,scope_sha,manifest_sha,summary_sha,acq_sha,binary,marker):
    root=root.absolute();c.no_symlink_path(root)
    r.req(root.is_dir() and root.stat().st_mode&0o777==0o700,'custody_root')
    scope=root/'v2-scope.json';manifest=root/'native-manifest.json';summary=root/'native-summary.json';acq=root/'acquisition-receipt.json'
    asset=root/O.ASSET['filename'];census=root/'census.bin';receipts=root/'receipts.ndjson';out=root/'independent-ledger'
    for p in (scope,manifest,summary,acq,asset,census,receipts):private_input(p,root)
    r.req(not out.exists() and not (root/'private-final-result.json').exists(),'output_exists')
    soft,hard=resource.getrlimit(resource.RLIMIT_AS)
    r.req(0<soft<=WORKER_MEMORY and 0<hard<=WORKER_MEMORY,'worker_memory')
    s=r.readj(scope);c.validate_scope(s,scope_sha,scope.read_bytes())
    check_sha(manifest,manifest_sha,'native_manifest_pin');check_sha(summary,summary_sha,'native_summary_pin');check_sha(acq,acq_sha,'acquisition_pin')
    m=r.readj(manifest);contract=c.validate_manifest(m,s)
    r.req(m['native_summary_sha256']==summary_sha,'native_summary_pin')
    agg=c.native_summary_contract(r.readj(summary),m)
    r.req(acquisition_matches(r.readj(acq)),'acquisition_schema')
    check_sha(binary,s['native_binary_sha256'],'binary_pin')
    check_sha(asset,m['source_sha256'],'source_pin')
    check_sha(census,m['census_sha256'],'census_pin')
    check_sha(receipts,m['receipt_sha256'],'receipt_pin')
    r.req(census.stat().st_size==m['census_bytes'] and receipts.stat().st_size==m['receipt_bytes'],'native_reference_size')
    temp=root/'private-tmp';temp.mkdir(mode=0o700,exist_ok=True)
    r.req(temp.is_dir() and not temp.is_symlink() and temp.stat().st_mode&0o777==0o700 and not any(temp.iterdir()),'custody_input')
    for k in ('TMPDIR','SQLITE_TMPDIR','TMP','TEMP'):os.environ[k]=str(temp)
    import tempfile
    tempfile.tempdir=str(temp)
    r.live_budget(root)
    f={'schema':'idea-wikidata-v2-initial-independent-freeze-v1','authorization':'separate_parent_authorized_v2_exact_private_replay','scope_sha256':scope_sha,'new_acquisition_receipt_sha256':acq_sha,'native_regeneration_receipt_sha256':manifest_sha,'native_summary_sha256':summary_sha,'recovery_policy':c.POLICY,'worker_wall_seconds':21600,'memory_bytes':536870912}
    c.validate_frozen(f,scope_sha,manifest_sha,summary_sha)
    fp=root/'ci-independent-freeze.json';output_new(fp,f)
    local={**contract,'approved_actual_freeze_sha256':r.fh(fp),'initial_native_manifest_sha256':manifest_sha,'initial_native_summary_sha256':summary_sha,'expected_statuses':agg['statuses'],'expected_hold_rows':agg['hold_rows']}
    marker[0]='native_refs_rechecked'
    def on_seal(p,head):
        r.live_budget(root)
        d=r.valid_seal(r.readj(p/'seal.json'),c.SHARD)
        if d['phase']=='global':marker[0]='independent_global_matched'
    result=r.run(asset,census,receipts,out,m['source_sha256'],m['census_sha256'],m['receipt_sha256'],shard=c.SHARD,actual_contract=local,on_seal=on_seal)
    validate_complete(result,out,m,agg)
    output_new(root/'private-final-result.json',result)
    marker[0]='independent_final_pins_matched'
def main(argv):
    os.umask(0o077)
    marker=[MARKERS[0]]
    if len(argv)!=6:return 2
    root=Path(argv[0])
    try:
        # Supervisor sets an inherited hard AS limit and an outer deadline/liveness.
        execute(root,*argv[1:5],Path(argv[5]),marker)
        output_new(root/'independent-status.json',status(marker[0],'ok'))
        return 0
    except BaseException as exc:
        # Status writer is private; never print error text, stack, paths, or input.
        try:
            c.no_symlink_path(root)
            if root.is_dir() and root.stat().st_mode&0o777==0o700:
                output_new(root/'independent-status.json',status(marker[0],failure_code(exc)))
        except BaseException:pass
        return 2
if __name__=='__main__':sys.exit(main(sys.argv[1:]))
