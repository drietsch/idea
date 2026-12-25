#!/usr/bin/env python3
"""Prospective continuation of the authored-only, already declared 3-repetition qualification.
No independent input; immutable source/fixture/baseline pins; no retries.
"""
import argparse, datetime, json, pathlib, time
from run_authored_transport_probe import ROOT, candidate, fixture, probe, need, atomic, filehash, load, MIN_AVAILABLE_KIB
from rpc_transport_v2 import os_resource_snapshot
P=pathlib.Path
HERE=P(__file__).resolve().parent
OLD=HERE.parent/'variant-evidence'
OUT=HERE.parent/'serial-qualification'
PINS={
 'rpc_transport_v2.py':'9477a076efb3b170d171079a77d771763b8ebdd3c6991d8780774bebf17a749c',
 'run_authored_transport_probe.py':'44583399b455377a5c6038ae177ee52376d05cd8a3f154043f336201ea59f6d7',
}
EVIDENCE={
 'one-window-phase-serial-EVIDENCE.json':'dd7945d1b52e17ac59bc0c87b5be1d5648fc0e8542b193543693676987bb12c7',
 'one-window-PARITY.json':'8c89e4f652c77de6dcafa07b545c2211bfb1780cd4ea21ea7a2edc69aa74dafe',
 'full12-fresh-per-rpc-EVIDENCE.json':'a2c0f4be681fd161874e3ef35cee4329f540fef14a4e82de4df5ac8f1331e388',
 'full12-phase-serial-EVIDENCE.json':'6bbf3c87fa76ed42a72f13e99d06ccff31837479a7670d8d3f917ea9b40e5aff',
 'full12-PARITY.json':'b9b3b11b341b1863ec30406237e59f89a67c7d58102de133a745fbeb28ff0a5b',
}
REPETITIONS=(2,3)
MIN_START_SECONDS=300
def comparison(a,b):
    keys=lambda x:tuple(x[k] for k in ('arm','op','request_sha256','semantic_sha256'))
    aa=a['transport']['calls'] if a['transport'] else []
    bb=b['transport']['calls'] if b['transport'] else []
    return (a['fixture']==b['fixture'] and a['binary_sha256']==b['binary_sha256'] and
        a['graph_companions_sha256']==b['graph_companions_sha256'] and
        a['policy_table_sha256']==b['policy_table_sha256'] and
        a['status']==b['status']=='pass' and len(aa)==len(bb)==36 and
        [keys(x) for x in aa]==[keys(x) for x in bb])
def verify():
    for path,sha in PINS.items(): need(filehash(HERE/path)==sha,'source mismatch')
    for path,sha in EVIDENCE.items(): need(filehash(OLD/path)==sha,'prior authored evidence mismatch')
    for name in ('one-window','full12'):
        need(load(OLD/f'{name}-PARITY.json')['status']=='pass','prior parity not passing')
    base=load(OLD/'full12-fresh-per-rpc-EVIDENCE.json');first=load(OLD/'full12-phase-serial-EVIDENCE.json')
    need(comparison(base,first),'first baseline parity mismatch')
    candidate();fixture('full12')
    return base,first
def main():
    p=argparse.ArgumentParser();p.add_argument('--verify-only',action='store_true');p.add_argument('--root-authorized-isolated-window',action='store_true');p.add_argument('--deadline-utc');a=p.parse_args()
    base,first=verify()
    if a.verify_only: print('Exact prior authored pins and candidate verified; no process launch');return
    need(a.root_authorized_isolated_window and a.deadline_utc,'separate root resource clearance and deadline required')
    d=datetime.datetime.fromisoformat(a.deadline_utc);need(d.tzinfo is not None,'deadline timezone required')
    deadline=d.timestamp();OUT.mkdir(exist_ok=True)
    need(not any(OUT.iterdir()),'qualification already started; no automatic restart')
    atomic(OUT/'QUALIFICATION-START.json',{'classification':'authored-only phase serial full12 repetitions 2 and 3','prior_exact_evidence':EVIDENCE,'source_pins':PINS,'wrapper_sha256':filehash(__file__),'deadline_utc':a.deadline_utc,'min_start_seconds':MIN_START_SECONDS})
    completed=[]
    status='incomplete_admin_stop'
    for i in REPETITIONS:
        if deadline-time.time()<MIN_START_SECONDS:break
        # The transport checks reserve before each child, but no launch if host telemetry is absent or low.
        snap=os_resource_snapshot()
        avail=(snap.get('host') or {}).get('MemAvailable_kib')
        if avail is None or avail<MIN_AVAILABLE_KIB:break
        dest=OUT/f'rep{i}'
        e=probe('full12','phase-serial',dest)
        ok=comparison(base,e) and comparison(first,e)
        receipt={'repetition':i,'status':'pass' if ok else 'terminal_failure_or_semantic_mismatch','completed_rpc_count':len(e['transport']['calls'])if e['transport']else 0,'evidence_sha256':filehash(dest/'full12-phase-serial-EVIDENCE.json'),'baseline_sha256':EVIDENCE['full12-fresh-per-rpc-EVIDENCE.json'],'prior_phase_sha256':EVIDENCE['full12-phase-serial-EVIDENCE.json']}
        atomic(dest/'PARITY.json',receipt);completed.append(receipt)
        if not ok:status='terminal_failure_or_semantic_mismatch';break
    else:status='pass'
    atomic(OUT/'SUMMARY.json',{'status':status,'prior_full12_count':1,'new_full12_receipts':completed,'qualified_total':1+sum(r['status']=='pass' for r in completed),'one_window_control_sha256':EVIDENCE['one-window-phase-serial-EVIDENCE.json'],'no_retry':True})
    print(json.dumps({'status':status,'new_completed':len(completed),'total_passes':1+sum(r['status']=='pass'for r in completed)}),flush=True)
    raise SystemExit(0 if status=='pass' else 1)
if __name__=='__main__':main()
