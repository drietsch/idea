#!/usr/bin/env python3
"""Offline import-only remediation preflight over the immutable failed A9z run.

Never opens a Store, launches a candidate, reads a database, or accesses heldout
results. Checks captured pretraining root and frozen source files only.
"""
import argparse
import builtins
import hashlib
import json
from pathlib import Path
import symtable
import sys

ROOT=Path(__file__).resolve().parents[2]
INTEGRATION=ROOT/'Idea-app/a9z-staging/integration'
INDEPENDENT=ROOT/'Idea-app/a9z-staging/audit'
EXPECTED_MISSING=[{'path':'Idea-app/a9z-staging/integration/audit.py','scope':'_value','scope_lineno':241,'name':'json'}]
EXPECTED_OPS=['a9x-procedure-inventory','a9z-source-pin','a9x-scene','a9x-scene','a9x-scene','a9y-status','a9x-event-apply','a9y-apply','a9z-evidence-ingest','a9z-scene','a9z-start']

def file_sha(p):
    with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def unresolved_globals(p):
    rel=p.relative_to(ROOT).as_posix()
    table=symtable.symtable(p.read_text(),str(p),'exec')
    known={s.get_name()for s in table.get_symbols()if s.is_assigned()or s.is_imported()or s.is_namespace()or s.is_parameter()}
    known.update(vars(builtins))
    known.update(('__file__','__name__','__package__','__spec__','__loader__','__cached__','__doc__','__annotations__'))
    out=[]
    def visit(t):
        for s in t.get_symbols():
            if s.is_global()and s.is_referenced()and s.get_name()not in known:
                out.append({'path':rel,'scope':t.get_name(),'scope_lineno':t.get_lineno(),'name':s.get_name()})
        for c in t.get_children():visit(c)
    visit(table)
    return out

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('failed_output',type=Path)
    a=parser.parse_args();d=a.failed_output.resolve()
    freeze_path=d/'FROZEN-ACTUAL.json';freeze=json.loads(freeze_path.read_text())
    hashes={k:v for k,v in freeze['source_files'].items()if k.endswith('.py')}
    missing=[]
    for rel,expected in hashes.items():
        p=ROOT/rel
        assert p.is_file()and file_sha(p)==expected, f'frozen Python source changed: {rel}'
        missing.extend(unresolved_globals(p))
    assert missing==EXPECTED_MISSING, f'unexpected unresolved-global scan: {missing}'
    rows=[json.loads(line)for line in (d/'RPC-RECORDS.jsonl').read_text().splitlines()]
    assert [r['sequence']for r in rows]==list(range(len(rows)))and [r['request']['op']for r in rows]==EXPECTED_OPS
    assert all(r['response']['ok'] for r in rows),'non-successful pretraining RPC'
    state_file=d/'ALL-RAW-HYPOTHESES-FREEZE.json';state=json.loads(state_file.read_text())
    assert state==rows[-1]['response']['result'] and state['event_count']==0 and state['events']==[] and state['activation']is None and state['learning']['measured']==0
    source=json.loads((d/'SOURCE-PIN-FREEZE.json').read_text())
    assert source['operators']==rows[0]['response']['result'] and source['prior_a9y']==rows[1]['response']['result'] and source['prior_a9y_status']==rows[5]['response']['result']
    # Import the frozen module, reproduce its precise missing global, and
    # supply only the absent standard-library binding in this process.
    sys.dont_write_bytecode=True;sys.path.insert(0,str(INTEGRATION))
    import audit
    assert Path(audit.__file__).resolve()==INTEGRATION/'audit.py'
    try:audit.verify_state_hashes(state)
    except NameError as err:
        assert err.name=='json'
        caught={'type':type(err).__name__,'missing_name':err.name,'message':str(err)}
    else:raise AssertionError('original frozen missing-import defect did not reproduce')
    audit.json=json
    audit.verify_state_hashes(state)
    attention=audit.Attention(state['source_models'],state['operators'],state['hypotheses'])
    attention.verify(state)
    # A second verifier with independently implemented source, ledger and raw
    # candidate logic provides a separate captured-root cross-check.
    sys.path.insert(0,str(INDEPENDENT))
    from evidence_audit import LedgerTranscript
    from store_audit import verify_status,typed_root,h
    q=rows[8]['request'];ledger=LedgerTranscript()
    ledger.accept(q['ledger'],q['mutations'],rows[8]['response']['result'])
    scene=ledger.scene(q['ledger'],q['ledger'])
    assert scene==rows[9]['response']['result']==state['root_scene']['projected']
    assert state['source_pin']==rows[1]['response']['result']
    independent=verify_status(state,source['operators'],ledger.views,ledger.artifacts,source['prior_a9y_status'])
    assert h(typed_root(state))==state['root_sha256'] and independent['events']==[] and not independent['active']
    assert len(independent['hypotheses'])==len(state['hypotheses'])==24
    for rel,expected in hashes.items():assert file_sha(ROOT/rel)==expected
    result={'schema':'a9z-import-only-pretraining-audit-v1','actual_store_access':False,'disposable_db_access':False,
        'frozen_actual_manifest_sha256':file_sha(freeze_path),'captured_root_file_sha256':file_sha(state_file),
        'captured_rpc_log_sha256':file_sha(d/'RPC-RECORDS.jsonl'),'all_frozen_python_source_hashes_exact':True,'frozen_python_files_scanned':len(hashes),
        'unresolved_globals':missing,'reproduced_failure':caught,
        'only_runtime_import_binding':'audit.json = standard library json','frozen_files_unmodified':True,
        'rpc_calls':len(rows),'rpc_operations':EXPECTED_OPS,'teacher_measurements':0,'heldout_measurements':0,
        'root_sha256':state['root_sha256'],'history_sha256':state['history_sha256'],'actual_root_scene_sha256':scene['scene_digest'],
        'raw_hypotheses':len(independent['hypotheses']),'behavior_classes':state['learning']['behavior_classes'],'next_index':attention.next(),
        'prior_actual_operator_count':len(independent['source']['operators']),'prior_actual_A9y_raw_extensions':independent['source']['source_raw_extensions'],
        'prior_full_A9y_receipt_compared':independent['source']['previous_full_A9y_receipt_compared'],
        'captured_root_frozen_verifier_after_import_pass':True,'separate_independent_root_scene_and_source_replay_pass':True,
        'static_scan_limit':'Recursive unresolved-global name scan is not a proof of all future runtime control paths. Actual full resumed evaluation still required.'}
    print(json.dumps(result,sort_keys=True,indent=2))
if __name__=='__main__':main()
