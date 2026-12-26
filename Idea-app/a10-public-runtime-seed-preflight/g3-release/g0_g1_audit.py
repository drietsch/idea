"""Read-only independent proof/provenance audit of fresh authored G0/G1 archives.

Never opens the graph or invokes Store. Existing independent A10 proof replay
is reused; the whole G1 finite pair denominator is separately reconstructed.
"""
import json,hashlib,itertools as I,sys
from pathlib import Path
from collections import Counter
ROOT=Path(__file__).resolve().parents[3]
sys.path.insert(0,str(ROOT/'Idea-app/a10-staging/audit'))
from book_audit import BookAudit,require,digest,typed_hash,value
from procedure_audit import verify_acquisition,verify_definition,verify_procedures,world_wire,def_wire
from store_audit import verify_operator_inventory
ROOTLOG=ROOT/'graph-tools/a10b-root';G0=ROOTLOG/'fresh-seed-actual';G1=ROOTLOG/'fresh-seed-g1'
NAMES=tuple(f'seed-sim-{i:02}'for i in range(1,7))+('intersection-nat','intersection-positive','intersection-empty')
def load(p):return json.loads(Path(p).read_bytes())
def sha_file(p):
    h=hashlib.sha256()
    with Path(p).open('rb') as f:
        for x in iter(lambda:f.read(1024**2),b''):h.update(x)
    return h.hexdigest()
def formula(name,w):
    r=set(w['restrictor']);s=set(w['scope']);n=len(r&s);m=len(r-s);e=len(s-r)
    return dict(zip(NAMES,(n>=2 and m>0,n>0 and e>0,n==1,n>=2,n>m,m==0,n,n>0,n==0)))[name]
def worlds():
    for k in range(1,5):
        u=[f'synthetic-{i}'for i in range(k)]
        for tags in I.product(range(4),repeat=k):
            yield dict(universe=u,restrictor=[o for o,t in zip(u,tags)if t&1],scope=[o for o,t in zip(u,tags)if t&2],complete_membership=True)
def check_g0():
    a=load(G0/'ACQUIRED.json');b=BookAudit(load(G0/'BOOK.json'));programs=load(G0/'PROGRAMS.json');ids=programs['ids']
    require(b.record_count==119 and b.logical_sha256=='f7d9719853a65169330410f5bcd9cee3403ffae22ce4b13c41bbffa1b1abb379','wrong fresh G0 Book')
    require(a['audit']['records']==119 and a['audit']['logical_sha256']==b.logical_sha256 and a['acquisition_log_sha256']==sha_file(G0/'ACQUISITION.jsonl')and a['programs_sha256']==sha_file(G0/'PROGRAMS.json')and a['freeze_sha256']==sha_file(ROOTLOG/'FRESH-G0-ACTUAL-FREEZE.json'),'G0 exact acquisition source file commitment differs')
    require(set(ids)==set(NAMES)and len(set(ids.values()))==9 and all(ids[n]==n for n in NAMES[:6]),'G0 procedure identity census differs')
    expected=set();counts={};defs={}
    for i,name in enumerate(NAMES[:6]):
        prefix='procedural-acquisition:'+name;root=b.exact(prefix,'IdeaProceduralAcquisitionInquiry');expected.add(prefix)
        require(root['value']['spec']=={'schema':'idea-a9j-procedural-spec-v1','operator_symbol':name,'operational_domain':'finite_complete_set_world_1_to_4_v1','grammar_version':'a9j-complete-two-literal-set-grammar-v1','closed_grammar_domain_attested':True}and not root['links'],'G0 opaque synthetic inquiry identity/spec mismatch')
        events=[r['value']for k,r in b.book.items()if k.startswith(prefix+':obs:')];ps=[r['value']for k,r in b.book.items()if k.startswith(prefix+':policy:')]
        require(len(ps)==1 and ps[0]['through_events']==len(events),'fresh G0 has stale or revised clean policy')
        verify_acquisition(b,name,events,ps);counts[name]=len(events)
        for j,e in enumerate(events):
            expected.add(f'{prefix}:obs:{j:08d}');w=e['world'];src=e['source']
            want={'kind':'controlled_simulator','measurement_id':f'sim-{j:08d}','complete_world_attested':True,'profile':('two_pass_and_failure','both_overlap_and_external_scope')[i]}if i<2 else {'kind':'caller_attested','measurement_id':f'seed-synthetic-{name}-{j:02d}','complete_world_attested':True}
            require(src==want and e['mode']=='active'and e['supersedes']is None and e['truth'] is formula(name,w),'fresh identical authored G0 teacher source/label differs')
            require(w['complete_membership']and all(x.startswith('j')and x[1:].isdigit()for x in w['universe']),'non-synthetic G0 world IDs')
        expected.add(prefix+':policy:00000000')
    for name in NAMES[6:]:
        k='procedure-library:'+ids[name];defs[ids[name]]=b.exact(k,'IdeaReusableProcedureDefinition')['value'];expected.add(k)
    refs={i:d['core']['compact_ast']for i,d in defs.items()}
    for d in defs.values():verify_definition(d,defs,refs)
    require(expected==set(b.book)and sum(counts.values())==104 and all(target in b.book for r in b.book.values()for target in r['links'].values()),'G0 entire Book not exact fresh source/definition closure')
    empty=load(G0/'EMPTY.json');require(empty['records']==0,'fresh G0 did not start from empty graph')
    acq=[json.loads(l)for l in (G0/'ACQUISITION.jsonl').open()]
    require(len(acq)==174 and Counter(x['request']['op']for x in acq)==Counter({'procedural-next':79,'procedural-observe':75,'procedural-history':6,'procedural-start':4,'procedural-activate':4,'procedural-simulate':2,'procedure-compose':2,'procedure-discover':1,'procedure-promote':1})and all(x['reply']['ok'] for x in acq),'fresh G0 acquisition log includes unexpected source, failed request or unapproved route')
    for n in NAMES[2:6]:
        actual=[x['request']['feedback']for x in acq if x['request']['op']=='procedural-observe'and x['request']['id']==n]
        events=[r['value']for k,r in b.book.items()if k.startswith('procedural-acquisition:'+n+':obs:')]
        require(actual==[e['request']for e in events],'external synthetic G0 teacher requests not exact committed history')
    return b,ids,counts

def check_pair(path,branch,program,index,w,invalid,b,ids):
    p=load(path);name=NAMES[program]
    require(p['schema']=='idea-g1-pair-v1'and p['program']==name and p['index']==index and p['world']==w and p['invalid']==invalid,'G1 exact pair identity/denominator differs')
    attempt=branch/'attempts'/p['attempt'];require(attempt.parent==branch/'attempts'and attempt.is_dir()and not attempt.is_symlink(),'G1 attempt path not exact native RPC archive')
    with (attempt/'RPC.jsonl').open('rb') as f:f.seek(p['offset']);raw=f.read(p['length'])
    require(len(raw)==p['length']and raw.endswith(b'\n'),'G1 exact raw receipt slice missing')
    rows=[json.loads(line)for line in raw.splitlines()];a=p['apply'];v=p['verify'];ident=ids[name];op='procedural'if program<6 else'procedure'
    require(rows==[{'request':{'op':op+'-apply','id':ident,'world':w},'reply':{'ok':True,'result':a}},{'request':{'op':op+'-verify','id':ident,'world':w,'receipt':a},'reply':{'ok':True,'result':v}}],'G1 full actual apply/verify RPC bytes mismatch')
    require(a['canonical_world']==w and a['canonical_world_sha256']==typed_hash(world_wire(w)) and a['request_sha256']==digest(w),'G1 exact world binding mismatch')
    require(a['world_commitment'] is False and a['human_semantics_acquired'] is False and v['world_commitment'] is False and v['human_semantics_acquired'] is False and v['verified']is True and v['receipt_sha256']==digest(a),'G1 exact current proof receipt digest/authority mismatch')
    if program<6:
        pol=b.book['procedural-acquisition:'+ident+':policy:00000000']['value']
        require(a['id']==ident and a['candidate']==pol['candidate']and a['finite_program_proof']==pol['finite_program_proof']and a['history_sha256']==pol['history_sha256']and a['active_evidence_sha256']==pol['active_evidence_sha256']and a['policy_version']==0 and v['policy_version']==0,'G1 exact A9j current policy proof pin differs')
        result=a['answer'];require(v['answer']==result,'G1 A9j verify truth differs')
    else:
        d=def_wire(b.book['procedure-library:'+ident]['value']);c=d['core'];proof=d['proof']
        require(a['procedure_id']==v['procedure_id']==ident and a['record_sha256']==typed_hash(d)and a['substitution_proof_sha256']==typed_hash(proof)and a['expanded_ast_sha256']==typed_hash(c['expanded_ast'])and a['compact_ast_sha256']==typed_hash(c['compact_ast'])and a['signature']==c['signature']and a['domain']==c['domain'],'G1 exact current reusable proof/type/source pin differs')
        result=None if a['result']is None else a['result']['value'];require(a['result']==v['result'],'G1 exact typed verify result differs')
        if invalid is None:require(a['result']['type']==('nat'if program==6 else'bool'),'G1 returned wrong typed result')
    if invalid is not None:require(result is None and a['status']==invalid and not v['prediction_checked'],'G1 out-of-domain/incomplete refusal granted truth')
    else:
        t=formula(name,w);require(type(t)==type(result)and t==result and v['prediction_checked']is True and a['status']==('conditional_bounded_operational_prediction'if program<6 else'conditional_bounded_procedure_result'),'G1 exact independent formula mismatch')
        if program<6:require(a['calculation']['answer']==t==a['calculation']['catalog_behavior_answer']==a['calculation']['independent_direct_AST_answer'],'G1 native finite proof-path contradiction')
    return digest(a),digest(v)

def audit():
    b,ids,counts=check_g0();passed=load(G1/'G1-PASSED.json');f=load(ROOTLOG/'FRESH-G1-ACTUAL-FREEZE.json')
    require(passed['freeze_sha256']==sha_file(ROOTLOG/'FRESH-G1-ACTUAL-FREEZE.json')and passed['g0_logical_sha256']==b.logical_sha256 and passed['prediction_pairs']==3060 and passed['invalid_world_pairs']==18 and passed['cold_exact_pairs']==27 and passed['raw_inventory']==9 and passed['operators']==7 and passed['whole_audit']and not passed['partial_score'],'G1 whole denominator incomplete')
    ww=list(worlds());require(len(ww)==340,'independent concrete world denominator differs');pairs={}
    for shard in range(10):
        p=G1/f'shard-{shard:02d}';c=load(p/'COMPLETE.json');require(sha_file(p/'COMPLETE.json')==passed['shard_commits'][str(shard)],'exact G1 shard commit changed')
        wanted={f'{g:02d}-{i:03d}.json'for g in range(9)for i in range(34*shard,34*(shard+1))}
        require({x.name for x in (p/'pairs').glob('*.json')}==wanted and set(c['pair_hashes'])==wanted,'G1 missing/extra finite pair')
        for g in range(9):
            for i in range(34*shard,34*(shard+1)):
                n=f'{g:02d}-{i:03d}.json';q=p/'pairs'/n;require(sha_file(q)==c['pair_hashes'][n],'G1 pair bytes differ from shard seal');pairs[g,i]=check_pair(q,p,g,i,ww[i],None,b,ids)
    p=G1/'controls';c=load(p/'COMPLETE.json');require(sha_file(p/'COMPLETE.json')==passed['controls_sha256'],'G1 control commit changed')
    expected={}
    for g in range(9):
        for i in (0,169,339):expected[g,i]=(ww[i],None)
        expected[g,340]=({**ww[0],'complete_membership':False},'abstain_incomplete_membership')
        expected[g,341]=(dict(universe=[f'synthetic-{i}'for i in range(5)],restrictor=[],scope=[],complete_membership=True),'abstain_outside_verified_finite_domain')
    require({x.name for x in (p/'pairs').glob('*.json')}=={f'{g:02d}-{i:03d}.json'for g,i in expected},'G1 cold/invalid control denominator differs')
    for (g,i),(w,invalid)in expected.items():
        n=f'{g:02d}-{i:03d}.json';q=p/'pairs'/n;require(sha_file(q)==c['pair_hashes'][n],'G1 control pair bytes differ')
        actual=check_pair(q,p,g,i,w,invalid,b,ids)
        if i<340:require(actual==pairs[g,i],'G1 exact cold receipt replay differs')
    extra=load(p/'EXTRA.json');attempt=p/'attempts'/extra['attempt'];inv=load(attempt/'INVENTORY.json')
    require(sha_file(attempt/'INVENTORY.json')==extra['inventory_sha256'],'archived inventory file commitment mismatch')
    ops=verify_operator_inventory(inv);verify_procedures(b,inv)
    require(len(ops)==7 and len(inv['full_inventory'])==9,'complete independent fresh G1 count inventory differs')
    correction=attempt/'CORRECTION.jsonl';require(sha_file(correction)==extra['correction_log_sha256'] and passed['correction_control'] and passed['no_clean_g0_write'],'G1 independent correction branch log/mutation commitment differs')
    rr=[json.loads(l)for l in correction.open()];require([x['request']['op']for x in rr]==['procedural-apply','procedural-history','procedural-challenge','procedural-apply','procedural-verify','procedural-history','procedural-challenge','procedural-activate','procedural-apply','procedural-verify','procedural-history','procedural-verify'],'correction branch route/order differs')
    first=rr[0]['reply']['result'];new=rr[8]['reply']['result'];f1=rr[2]['request']['feedback'];f2=rr[6]['request']['feedback'];w=rr[0]['request']['world']
    require(formula('seed-sim-06',w)is False and f1['world']==f2['world']==w and f1['truth']is True and f2['truth']is False and f1['supersedes']is None and f2['supersedes']=='procedural-acquisition:seed-sim-06:obs:00000020','G1 actual deliberately wrong/corrected synthetic measurement not exact same world and active target')
    require(first['answer']is False and rr[2]['reply']['result']['status']=='no_surviving_behavior'and rr[3]['reply']['result']['answer']is None and not rr[4]['reply']['ok']and rr[7]['reply']['result']['status']=='active'and new['answer']is False and new['policy_version']==first['policy_version']+1 and new['history_sha256']!=first['history_sha256']and rr[9]['reply']['result']['verified'] and not rr[11]['reply']['ok'],'G1 nonvacuous stale/current correction branch failed')
    return {'schema':'g0-g1-independent-release-prerequisite-v1','g0_logical_sha256':b.logical_sha256,'records':b.record_count,'fresh_measurements':sum(counts.values()),'actual_exact_pairs':len(pairs),'cold_exact_pairs':27,'out_of_domain_incomplete_refusals':18,'complete_operator_entries':len(inv['full_inventory']),'raw_applicable_operators':len(ops),'correction_clone_log_sha256':extra['correction_log_sha256'],'whole_gate_verified':True,'synthetic_only':True,'new_candidate_invocations':0,'human_semantics_acquired':False}

if __name__=='__main__':print(json.dumps(audit(),sort_keys=True,indent=2))
