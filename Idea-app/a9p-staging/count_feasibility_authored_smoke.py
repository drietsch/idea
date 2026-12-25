"""Authored-only exact application feasibility test. No bank/source/corpus access."""
import argparse, hashlib, json, pathlib, subprocess, time

def sha(b):return hashlib.sha256(b).hexdigest()
def hs(s):return sha(s.encode())
def jsha(v):return sha(json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode())
ARTIFACT=hs("a9p-authored-artifact")
def group(g):return {"artifact_sha256":ARTIFACT,"group_sha256":hs(g)}
def req(groups):return {"mode":"authored_conditional","acquisition_groups":[{**group(g),"count":n} for g,n in groups],"reserve_groups":[group("a9p-reserve-unused")]}
def spec(m):return {"opaque_symbol":"a9p-fictional-opaque","max_count":m,"scope":"whole_scene","declared_domain_receipt_sha256":hs("a9p-authored-domain"),"persist_inquiry":True}
def feedback(mid,g,n,m,t):
    ids=[f"a9p-object-{i:02}" for i in range(m)]
    tf="None" if t is None else f"Some({str(t).lower()})"
    return {"measurement_id":mid,"world":{"scope":"whole_scene","complete_ids":ids,"members":ids[:n],"complete_membership":True},"truth":t,"source":{"source_id":"a9p-authored-source","source_kind":"authored_development_control",**group(g),"license_sha256":hs("a9p-authored-license"),"row_sha256":hs(f"row-{g}"),"scene_sha256":hs(f"scene-{g}"),"projection_sha256":hs(f"projection-{g}"),"annotation_sha256":hs(tf),"complete_world_attested":True,"interpretation_attested":True},"persist_measurement":True}
def catalog(m):
    out={(False,)*(m+1),(True,)*(m+1)}
    for k in range(m+1):
        for f in [lambda n:n==k,lambda n:n<k,lambda n:n<=k,lambda n:n>k,lambda n:n>=k]:out.add(tuple(f(n) for n in range(m+1)))
    return out
def verify_math(cert,state,tables,request):
    assert cert['remaining_behavior_count']==len(tables)
    by_id={x['id']:tuple(x['behavior']) for x in state['remaining_candidates']};assert set(by_id.values())==tables
    counts=sorted({g['count'] for g in request['acquisition_groups']});assert cert['available_counts']==counts
    expected={}
    for k,b in by_id.items():expected.setdefault(tuple(b[n] for n in counts),[]).append(k)
    observed={tuple(x['signature']):sorted(x['behavior_ids']) for x in cert['permitted_count_equivalence_classes']}
    assert observed=={k:sorted(v) for k,v in expected.items()}
    assert cert['equivalence_class_count']==len(expected)
    assert cert['indistinguishable_behavior_pair_count']==sum(len(v)*(len(v)-1)//2 for v in expected.values())
    ranks=[];missing=[]
    for n in range(state['root']['max_count']+1):
        t=sum(b[n] for b in tables);f=len(tables)-t
        pair_splits=sum(sum(by_id[x][n] for x in cls)*sum(not by_id[x][n] for x in cls) for cls in expected.values())
        if n in counts:ranks.append((min(t,f),n))
        elif pair_splits:missing.append((min(t,f),pair_splits,n))
    assert [(r['worst_case_elimination'],r['count']) for r in cert['available_count_ranking']]==sorted(ranks,key=lambda x:(-x[0],x[1]))
    assert [(r['worst_case_elimination'],r['indistinguishable_pairs_separated'],r['count']) for r in cert['missing_count_ranking']]==sorted(missing,key=lambda x:(-x[0],-x[1],x[2]))
    for x in cert['permitted_count_equivalence_classes']:
        w=x['missing_count_witness']
        if x['size']==1:assert w is None;continue
        q=w['missing_count'];assert q not in counts and w['false_behavior']['behavior'][q] is False and w['true_behavior']['behavior'][q] is True
        assert [w['false_behavior']['behavior'][n] for n in counts]==x['signature']==[w['true_behavior']['behavior'][n] for n in counts]
        assert w['witness_sha256']==jsha({k:v for k,v in w.items() if k!='witness_sha256'})
    w=cert['selected_missing_count_witness'];assert (w is None)==(not missing)
    if w:assert w['missing_count']==sorted(missing,key=lambda x:(-x[0],-x[1],x[2]))[0][2]
    assert cert['certificate_sha256']==jsha({k:v for k,v in cert.items() if k!='certificate_sha256'})
    assert cert['measurement_written'] is False and cert['activation_written'] is False and cert['label_seen_by_selector'] is False
    assert cert['availability']['reserve_group_count']==1 and cert['acquisition_support_gates']['reserve_counts_consulted'] is False
    assert all(x['group']!=group('a9p-reserve-unused') for x in cert['availability']['permitted_acquisition_groups'])

def main():
    p=argparse.ArgumentParser();p.add_argument("binary",type=pathlib.Path);p.add_argument("out",type=pathlib.Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=False);db=a.out/'feasibility.grafeo';binary=a.binary.resolve();trace=[];begin=time.perf_counter()
    def run(op,*args,ok=True):
        cli=[str(binary),str(db.resolve()),op];payload=[]
        for i,v in enumerate(args):
            if isinstance(v,dict):
                path=a.out/f'request-{len(trace):03}-{i}.json';path.write_text(json.dumps(v));cli.append(str(path.resolve()));payload.append(v)
            else:cli.append(str(v));payload.append(v)
        q=subprocess.run(cli,capture_output=True,text=True,timeout=60);out=json.loads(q.stdout) if q.returncode==0 else None;trace.append({'op':op,'request':payload,'result':out,'exit':q.returncode,'stderr':q.stderr});assert (q.returncode==0)==ok,(op,q.stderr);return out
    initial=run('snapshot-audit');run('nat-count-start','a9p-fictional',spec(24));tables=catalog(24);history=[];first=None
    def check(i,groups):
        request=req(groups);before=sha(db.read_bytes());logical=run('snapshot-audit');state=run('nat-count-status',i);cert=run('nat-count-feasibility',i,request);verify_math(cert,state,tables,request);assert run('nat-count-feasibility-verify',i,request,cert)['status']=='verified_exact_read_only_count_feasibility_certificate';assert before==sha(db.read_bytes()) and logical==run('snapshot-audit');return cert
    stages=[[("a9p-g7",7),("a9p-g0",0),("a9p-g8",8)],[("a9p-g0",0),("a9p-g8",8)],[("a9p-g8",8)],[]]
    observations=[("a9p-m7","a9p-g7",7,True),("a9p-m0","a9p-g0",0,False),("a9p-m8","a9p-g8",8,False)]
    for j,g in enumerate(stages):
        c=check('a9p-fictional',g);history.append(c['remaining_behavior_count']);first=first or c
        if j==2:(a.out/'fictional-missing-witness.json').write_text(json.dumps(c,indent=2))
        if j<3:
            mid,group_id,n,t=observations[j];run('nat-count-observe','a9p-fictional',feedback(mid,group_id,n,24,t));tables={b for b in tables if b[n]==t}
    assert history==[73,26,8,1] and c['status']=='current_unique_behavior_math_ready' and c['acquisition_support_gates']['active_policy_present'] is False
    run('nat-count-feasibility-verify','a9p-fictional',req(stages[0]),first,ok=False)
    run('nat-count-feasibility','a9p-fictional',req([('a9p-g7',7)]),ok=False)
    run('nat-count-start','a9p-negative',spec(2));tables=catalog(2)
    for n in range(2):run('nat-count-observe','a9p-negative',feedback(f'a9p-n{n}',f'a9p-neg-g{n}',n,2,False));tables={b for b in tables if not b[n]}
    neg=check('a9p-negative',[]);assert neg['remaining_behavior_count']==2 and neg['selected_missing_count_witness']['missing_count']==2
    run('nat-count-observe','a9p-negative',feedback('a9p-n2','a9p-neg-g2',2,2,False));tables={b for b in tables if not b[2]};constant=check('a9p-negative',[]);assert constant['remaining_behavior_count']==1 and constant['status']=='current_unique_behavior_support_incomplete' and constant['acquisition_support_gates']['some_survivor_can_satisfy_both_outcome_gate_using_permitted_counts'] is False
    after=run('snapshot-audit');summary={'schema':'a9p-authored-count-feasibility-cli-smoke-v1','binary_sha256':sha(binary.read_bytes()),'elapsed_seconds':time.perf_counter()-begin,'fictional_version_space_sizes':history,'all_negative_incomplete_remaining':neg['remaining_behavior_count'],'constant_false_support_withheld':True,'exact_cold_read_only_certificates':6,'initial_records':initial['records'],'final_records':after['records'],'logical_sha256':after['logical_sha256'],'physical_sha256':sha(db.read_bytes()),'human_labels_seen':0,'corpus_rows_read':0}
    (a.out/'trace.json').write_text(json.dumps(trace,indent=2));(a.out/'summary.json').write_text(json.dumps(summary,indent=2));print(json.dumps(summary,indent=2))
if __name__=='__main__':main()
