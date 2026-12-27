"""Fixed public numeric/hash aggregate only, verified after worker exit.
No I/O except exact private reviewed receipt, source and local-seal reads;
no network or output side effects. Caller binds authorized run identity.
"""
from pathlib import Path
import ci_worker_v2 as w
def verified_public_result(root,r=None):
    root=Path(root).absolute()
    r=w.r
    files={k:root/v for k,v in {
      'scope':'v2-scope.json','manifest':'native-manifest.json','summary':'native-summary.json',
      'acq':'acquisition-receipt.json','census':'census.bin','receipts':'receipts.ndjson',
      'asset':w.O.ASSET['filename'],'freeze':'ci-independent-freeze.json',
      'result':'private-final-result.json','status':'independent-status.json'}.items()}
    w.c.no_symlink_path(root)
    r.req(root.stat().st_mode&0o777==0o700,'custody_root')
    for p in files.values():w.private_input(p,root)
    s=r.readj(files['scope']); pins={k:r.fh(p) for k,p in files.items() if k not in ('status',)}
    w.c.validate_scope(s,pins['scope'],files['scope'].read_bytes())
    m=r.readj(files['manifest']);w.c.validate_manifest(m,s)
    r.req(m['native_summary_sha256']==pins['summary'],'native_summary_pin')
    agg=w.c.native_summary_contract(r.readj(files['summary']),m)
    r.req(w.acquisition_matches(r.readj(files['acq'])),'acquisition_schema')
    w.c.validate_frozen(r.readj(files['freeze']),pins['scope'],pins['manifest'],pins['summary'])
    r.req(r.readj(files['freeze'])['new_acquisition_receipt_sha256']==pins['acq'],'acquisition_pin')
    r.req(pins['asset']==m['source_sha256'] and pins['census']==m['census_sha256'] and pins['receipts']==m['receipt_sha256'] and files['asset'].stat().st_size==m['source_bytes'] and files['census'].stat().st_size==m['census_bytes'] and files['receipts'].stat().st_size==m['receipt_bytes'],'final_input_hash')
    r.req(r.readj(files['status'])==w.status('independent_final_pins_matched','ok'),'final_summary')
    result=r.readj(files['result']);w.validate_complete(result,root/'independent-ledger',m,agg)
    v=result['result'];r.live_budget(root)
    return _aggregate(v,m,pins,result['head'])
def _aggregate(v,m,pins,head):
    # Construct output only from fixed enums, validated bounded integers, and
    # exact hex digests. Never copy a receipt, arbitrary key, path or source string.
    return {'status':0,'complete_exact_v2_independent':True,'lexical_candidate_authority':False,
      'records':v['records'],'valid_ids':v['valid_ids'],'duplicate_distinct_ids':v['duplicate_distinct_ids'],
      'duplicate_source_occurrences':v['duplicate_source_occurrences'],'duplicate_index_sha256':v['duplicate_index_sha256'],
      'source_sha256':pins['asset'],'census_sha256':pins['census'],'receipt_sha256':pins['receipts'],
      'decompressed_sha256':v['stream_sha256'],'decompressed_bytes':v['stream_bytes'],
      'projection_bytes':v['projection_bytes'],'nonprojection_bytes':v['receipt_bytes'],
      'dispositions':{k:v['statuses'].get(k,0) for k in w.hd.DISPOSITIONS},
      'language_counts':{k:v['languages'][k] for k in ('Q1860','other_valid_QID','unknown')},
      'hold_diagnostic':w.hd.report(v['hold_diagnostic']['counts']),
      'hold_rows':sum(v['hold_reasons'].values()),'native_binary_sha256':m['native_binary_sha256'],
      'native_source_sha256':m['native_source_sha256'],'native_freeze_sha256':m['native_freeze_sha256'],
      'native_manifest_sha256':pins['manifest'],'native_summary_sha256':pins['summary'],
      'acquisition_receipt_sha256':pins['acq'],'v2_scope_sha256':pins['scope'],
      'independent_freeze_sha256':pins['freeze'],'independent_result_sha256':pins['result'],
      'local_final_head':head,'local_seals':74}
