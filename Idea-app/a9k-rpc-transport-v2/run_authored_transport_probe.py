#!/usr/bin/env python3
"""NEW isolated authored-only transport comparison; no population argument.
Uses exact previously exposed DEV fixtures and old candidate. No score.
"""
import argparse, json, os, pathlib, resource, shutil, sys, tempfile, time
P=pathlib.Path
ROOT=pathlib.Path(__file__).resolve().parents[3] # a9k-frozen
E=ROOT/'prospective-evaluator';PREFLIGHT=ROOT/'prospective-preflight'
sys.path.insert(0,str(E));from window_gate import *
from rpc_transport_v2 import SerialManager, exc_record, os_resource_snapshot, MIN_AVAILABLE_KIB
OLD_BIN_SHA='df9b4c8c5e80204b7c0b26abb7a8ddb81b98925eeab84ffbb8c0c61992fd9396';OLD_GRAPH_SHA='fd461503195a7a30c81262f36e3b7fc83ef45bda358ecf6fb92bdc55d7c33d9c';POLICY_SHA='e3675734d283c58529b700e77df14344043b573f71379a8a6e848ed6cc62b11a';POLICY_TABLE_SHA='d75ed495cdedcd9ffc454a661ce1adf9ef48b565dba85ef9a9a0f3a8a062be3c';FULL12_SHA='e6dbc11a9daf0a2fe1868155bd7b0c3b1287bd6d16147a84bfb931fe361283de';OLD_EVAL_SHA='83d3b2b608e32e33e45e8a7a51bb7833febb4d939f3d6d48fbfe25bf67a7118d'

def candidate():
    binary=ROOT/'graph-tools/a9k-checkpoint/idea';db=ROOT/'Idea-app/v7k/idea.grafeo';base=snapshot(db.parent);policy=PREFLIGHT/'policy.json'
    need(filehash(binary)==OLD_BIN_SHA and sha(canon(base))==OLD_GRAPH_SHA and filehash(policy)==POLICY_SHA and filehash(E/'window_gate.py')==OLD_EVAL_SHA,'exact candidate/evaluator binding')
    v=load(policy);table=replay_table(v);need(v['table_sha256']==POLICY_TABLE_SHA and v['id']=='a9k-canonical-authored-attention','policy binding')
    need(not(ROOT/'prospective-private').exists(),'independent directory must not be present for authored investigation')
    return binary,db,base,v,table

def fixture(name):
    if name=='one-window':
        path=E/'AUTHORED-DEV.json';dev=load(path);need(dev['designation']=='authored-dev-only','not authored');items=[c for c in dev['cases'] if c['id']=='a9k-authored-dev-early'];need(len(items)==1,'exact authored control missing');case=items[0];need(len(plan(case['passage'])[0])==1,'one-window control')
    elif name=='full12':
        path=PREFLIGHT/'authored-resource-full/AUTHORED-RESOURCE-CASE.json';need(filehash(path)==FULL12_SHA,'exact full12 authored fixture hash');case=load(path);need(case['id']=='a9k-authored-resource-12-window-full-workload' and len(plan(case['passage'])[0])==12,'full12 authored control')
    else:raise ValueError('only exact previously exposed authored fixtures permitted')
    return case,{'name':name,'case_sha256':sha(canon(case)),'source_file_sha256':filehash(path),'eligible_windows':len(plan(case['passage'])[0])}

def probe(name,mode,outdir):
    binary,db,base,policy,table=candidate();case,f=fixture(name);outdir=P(outdir);outdir.mkdir(parents=True,exist_ok=True);out=outdir/f'{name}-{mode}-EVIDENCE.json';need(not out.exists(),'previous authored evidence exists; no automatic retry');start=time.monotonic();mark=outdir/f'{name}-{mode}-STARTED.json';need(not mark.exists(),'authored start already committed; no automatic retry');atomic(mark,{'classification':'authored-only probe start','fixture':f,'mode':mode,'binary_sha256':OLD_BIN_SHA})
    primary=None;clone_audit={};manager=None;diag=None
    with tempfile.TemporaryDirectory(prefix='a9k-author-serial-')as td:
        clones={};commands={}
        try:
            for arm in (*ARMS,'ceiling'):
                c=P(td)/arm;shutil.copytree(db.parent,c);need(snapshot(c)==base,'clone before mismatch');clones[arm]=c;commands[arm]=[str(binary.resolve()),str((c/db.name).resolve()),'serve']
            manager=SerialManager(commands,mode=mode,timeout=120,close_timeout=10,min_available_kib=MIN_AVAILABLE_KIB)
            row=run_case(case,manager.proxies(),policy['id'],KS,table,policy['table_sha256']);need(row['id']==case['id'],'authored case identity');del row
        except BaseException as e:primary=exc_record(e,'case_primary')
        finally:
            if manager is not None:diag=manager.finish(primary)
            for arm,c in clones.items():
                try:clone_audit[arm]={'unchanged':snapshot(c)==base}
                except BaseException as e:clone_audit[arm]={'unchanged':False,'error':exc_record(e,'clone_audit')}
    source_unchanged=snapshot(db.parent)==base;passed=primary is None and diag is not None and diag['status']=='pass' and source_unchanged and len(clone_audit)==4 and all(v['unchanged']for v in clone_audit.values());expected=24+f['eligible_windows'];passed=passed and len(diag['calls'])==expected and diag['max_simultaneous_live_children']==1
    evidence={'classification':'artificial previously exposed authored-only resource/parity probe, no benefit score, no independent case','fixture':f,'mode':mode,'binary_sha256':OLD_BIN_SHA,'graph_companions_sha256':OLD_GRAPH_SHA,'policy_table_sha256':POLICY_TABLE_SHA,'elapsed_seconds':time.monotonic()-start,'expected_rpc_count':expected,'status':'pass'if passed else'terminal_failure','primary':primary,'transport':diag,'graph_source_unchanged':source_unchanged,'clone_audit':clone_audit}
    atomic(out,evidence)
    summary={'fixture':name,'mode':mode,'status':evidence['status'],'elapsed_seconds':round(evidence['elapsed_seconds'],3),'expected_rpc_count':expected,'completed_rpc_count':len(diag['calls'])if diag else 0,'launches':diag['launches']if diag else 0,'max_live':diag['max_simultaneous_live_children']if diag else 0,'max_child_rss_kib_cumulative':diag['max_child_rss_kib_cumulative']if diag else None,'sampled_child_peak_rss_kib':max((c['sampled_child_peak_rss_kib']for c in diag['children']if c['sampled_child_peak_rss_kib']is not None),default=None)if diag else None,'host_min_available_kib':min((c['host_min_available_kib']for c in diag['children']if c['host_min_available_kib']is not None),default=None)if diag else None,'cleanup_errors':len(diag['cleanup_errors'])if diag else None,'primary_type':primary.get('type')if primary else None,'primary_code':primary.get('code')if primary else None,'graph_unchanged':source_unchanged and len(clone_audit)==4 and all(v['unchanged']for v in clone_audit.values()),'evidence_sha256':filehash(out)};print(json.dumps(summary,sort_keys=True),flush=True);return evidence

def compare(name,outdir):
    d=P(outdir);a=load(d/f'{name}-fresh-per-rpc-EVIDENCE.json');b=load(d/f'{name}-phase-serial-EVIDENCE.json');need(a['fixture']==b['fixture']and a['binary_sha256']==b['binary_sha256']and a['policy_table_sha256']==b['policy_table_sha256'],'comparison inputs differ')
    aa=a['transport']['calls']if a['transport']else[];bb=b['transport']['calls']if b['transport']else[];keys=lambda x:tuple(x[k]for k in('arm','op','request_sha256','semantic_sha256'));same=a['status']==b['status']=='pass' and len(aa)==len(bb)==a['expected_rpc_count'] and [keys(x)for x in aa]==[keys(x)for x in bb]
    result={'classification':'authored-only exact semantic receipt parity, only documented scheduler_elapsed_micros excluded, no score','fixture':name,'baseline_mode':'fresh-per-rpc','candidate_mode':'phase-serial','status':'pass'if same else'terminal_or_mismatch','expected_rpc_count':a['expected_rpc_count'],'exact_matching_request_semantic_receipts':sum(keys(x)==keys(y)for x,y in zip(aa,bb)),'baseline_completed':len(aa),'serial_completed':len(bb),'baseline_evidence_sha256':filehash(d/f'{name}-fresh-per-rpc-EVIDENCE.json'),'serial_evidence_sha256':filehash(d/f'{name}-phase-serial-EVIDENCE.json')};atomic(d/f'{name}-PARITY.json',result);print(json.dumps(result,sort_keys=True),flush=True);return same

def main():
    p=argparse.ArgumentParser();p.add_argument('--output',required=True);p.add_argument('--fixture',choices=['one-window','full12','both'],default='both');p.add_argument('--root-authorized-authored-probe',action='store_true');a=p.parse_args();need(a.root_authorized_authored_probe,'explicit authored-only authorization required');out=P(a.output).resolve();need(ROOT.resolve()in out.parents,'isolated output only')
    for name in ('one-window','full12')if a.fixture=='both'else(a.fixture,):
        for mode in ('fresh-per-rpc','phase-serial'):
            e=probe(name,mode,out)
            if e['status']!='pass':raise SystemExit('Authored terminal transport/integrity failure; stop, no retry')
        if not compare(name,out):raise SystemExit('Authored semantic receipt parity failure; stop, no retry')
if __name__=='__main__':main()
