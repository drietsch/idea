"""Prospective independent actual Store A12 gate, authored fixtures only.
Freeze exact binary, copied graph, sources, denominator before native output.
No corpus, private rule import or gold text. Compare independent direct
original-typed AST completions and exact proof receipts for every row.
"""
import argparse,hashlib,itertools as I,json,os,shutil,stat,subprocess
from collections import Counter
from pathlib import Path
HERE=Path(__file__).resolve().parent
def canon(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
def digest(x):return hashlib.sha256(canon(x)).hexdigest()
def sha(p):
    with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def need(v,m):
    if not v:raise AssertionError(m)
def term(sort,i):return {'kind':'const','sort':sort,'id':f'{sort}{i}'}
def var(n):return {'kind':'var','binder':n}
def atom(r,args):return {'op':'atom','relation':r,'args':list(args)}
def domain(s):return {'members':[s+'0',s+'1'],'complete':True}
def sig(r,sorts):return {'id':r,'arguments':[{'position':i,'role':f'role{i}','sort':s}for i,s in enumerate(sorts)]}
def fact(r,a,v):return {'atom':{'relation':r,'args':list(a)},'truth':v,'extent':'witnessed_positive'if v else'declared_complete_negative'}
def request(dom,sigs,obs,f):return {'schema':'idea-a12-finite-request-v1','snapshot':{'schema':'idea-a12-authored-typed-snapshot-v1','scope_contract':'caller_attested_authored_fixture_only','world_id':'fixture','extent_id':'scope','revision':0,'domains':dom,'signatures':sigs,'observations':obs},'formula':f}
def ids(t):return [f'entity{i}'for i in t]
def terms(t):return [term('entity',i)for i in t]
def quant(k,op):
    f=atom('rel',[var(i)for i in range(k)])
    for i in reversed(range(k)):f={'op':op,'binder':i,'sort':'entity','body':f}
    return f
def rows():
    for k,name in [(2,'directed_binary_order'),(3,'ordered_ternary_swap_last_two')]:
        ts=tuple(I.product(range(2),repeat=k));ix={t:i for i,t in enumerate(ts)}
        for model in I.product((False,True),repeat=len(ts)):
            obs=[fact('rel',ids(t),v)for t,v in zip(ts,model)]
            for t in ts:
                r=t[:-2]+(t[-1],t[-2])
                for i,u in enumerate((t,r)):
                    yield name,[model,t],i,request({'entity':domain('entity')},[sig('rel',['entity']*k)],obs,atom('rel',terms(u))),model[ix[u]]
    ts=tuple(I.product(range(2),repeat=3));roles=['r0','r1','r2']
    for world in I.product(ts,repeat=2):
        obs=[fact(r,[f'event{e}',f'entity{v}'],t[j]==v)for e,t in enumerate(world)for j,r in enumerate(roles)for v in range(2)]
        for t in ts:
            same={'op':'exists','binder':0,'sort':'event','body':{'op':'and','items':[atom(r,[var(0),term('entity',t[j])])for j,r in enumerate(roles)]}}
            pooled={'op':'and','items':[{'op':'exists','binder':j,'sort':'event','body':atom(r,[var(j),term('entity',t[j])])}for j,r in enumerate(roles)]}
            for i,(f,y)in enumerate(((same,t in world),(pooled,all(any(e[j]==t[j]for e in world)for j in range(3))))):
                yield 'same_event_vs_pooled_roles',[world,t],i,request({'entity':domain('entity'),'event':domain('event')},[sig(r,['event','entity'])for r in roles],obs,f),y
    # Match the original prospective ordered family oracle; correlation is
    # executed as its own complete family, not a sampled subset.
    for family,k in [('partial_binary_quantifier',2),('correlated_repeated_atom_boolean',2),('partial_ternary_quantifier',3)]:
        ts=tuple(I.product(range(2),repeat=k))
        for p in I.product((None,False,True),repeat=len(ts)):
            obs=[fact('rel',ids(t),v)for t,v in zip(ts,p)if v is not None];dom={'entity':domain('entity')};sigs=[sig('rel',['entity']*k)]
            if family=='correlated_repeated_atom_boolean':
                for i,t in enumerate(ts):
                    a=atom('rel',terms(t));b={'op':'not','body':a}
                    for j,(op,y)in enumerate((('or',True),('and',False))):yield family,[p,i],j,request(dom,sigs,obs,{'op':op,'items':[a,b]}),y
            else:
                ex=True if True in p else None if None in p else False;allv=False if False in p else None if None in p else True
                for i,(op,y)in enumerate((('exists',ex),('all',allv))):yield family,p,i,request(dom,sigs,obs,quant(k,op)),y
EXPECTED={'directed_binary_order':(128,'d68973e738fbb4d2db3d228ea8c07fef10ca80eb1fbeb6db7074854480cbac01'),'ordered_ternary_swap_last_two':(4096,'73e4d800754b665d1c483fab7fa104ad39981fef32cd4bdfe832a08c8acfe6a0'),'same_event_vs_pooled_roles':(1024,'d507c1929265ba7e0e26ae65fbbf97ecb4e25a2e6feedee741046faac0f14566'),'partial_binary_quantifier':(162,'cc92c5352c6a55a601b471130cefbaa9e6de56dbadb531bd78e52e1baad971a7'),'correlated_repeated_atom_boolean':(648,'bd3a66d203b3ac93b8ea7f5f8d62d9c409b4d18ae0322d1dd7e84a7021e6a5c6'),'partial_ternary_quantifier':(13122,'cf8d68ceb420bf5b420a0cf5d22c7ed9be7391c24af8b6dfaef8283c84f6052d')}
def denominator():
    hs={k:hashlib.sha256()for k in EXPECTED};counts=Counter()
    for family,c,i,q,y in rows():hs[family].update(canon([c,i,y])+b'\n');counts[family]+=1
    need({k:(counts[k],v.hexdigest())for k,v in hs.items()}==EXPECTED,'prospective denominator differs')
    return {k:[counts[k],v.hexdigest()]for k,v in hs.items()}
def proof(q):
    s=q['snapshot'];f=q['formula'];known={(o['atom']['relation'],tuple(o['atom']['args'])):o['truth']for o in s['observations']};nodes=0;atoms=set()
    def key(f,e):return f['relation'],tuple(e[t['binder']]if t['kind']=='var'else t['id']for t in f['args'])
    def walk(f,e):
        nonlocal nodes
        nodes+=1;op=f['op']
        if op=='atom':atoms.add(key(f,e))
        elif op=='not':walk(f['body'],e)
        elif op in ('all','exists'):
            for x in sorted(s['domains'][f['sort']]['members']):walk(f['body'],{**e,f['binder']:x})
        elif op in ('and','or'):
            for t in f['items']:walk(t,e)
        else:walk(f['left'],e);walk(f['right'],e)
    walk(f,{})
    unknown=sorted(atoms-known.keys())
    def evaluate(f,e,completion):
        op=f['op']
        if op=='atom':return completion[key(f,e)]
        if op=='not':return not evaluate(f['body'],e,completion)
        if op in ('all','exists'):
            v=[evaluate(f['body'],{**e,f['binder']:x},completion)for x in sorted(s['domains'][f['sort']]['members'])]
            return all(v)if op=='all'else any(v)
        if op in ('and','or'):
            v=[evaluate(x,e,completion)for x in f['items']];return all(v)if op=='and'else any(v)
        a=evaluate(f['left'],e,completion);b=evaluate(f['right'],e,completion)
        return {'implies':not a or b,'iff':a==b,'xor':a!=b}[op]
    vals=[evaluate(f,{},dict(known)|{a:bool(mask&(1<<i))for i,a in enumerate(unknown)})for mask in range(1<<len(unknown))]
    yes=sum(vals);no=len(vals)-yes
    return {'ordered_unknown_atoms':[{'relation':r,'args':list(a)}for r,a in unknown],'known_relevant_atoms':len(atoms)-len(unknown),'ground_formula_nodes':nodes,'completion_count':len(vals),'evaluation_work':nodes*len(vals),'true_count':yes,'false_count':no,'results_sha256':digest(vals),'first_true_mask':next((i for i,v in enumerate(vals)if v),None),'first_false_mask':next((i for i,v in enumerate(vals)if not v),None),'unknown_mask_contract':'bit i is truth of ordered_unknown_atoms[i], enumerate numeric masks ascending'}
def check_receipt(q,y,r,generation):
    need(r['schema']=='idea-a12-authored-finite-receipt-v1'and r['status']==('abstain_unresolved_evidence'if y is None else'conditional_true'if y else'conditional_false')and r['answer']is y and r['complete']and r['generation_sha256']==generation,'typed truth or scope differs')
    need(r['request_sha256']==digest(q)and r['receipt_sha256']==digest({k:v for k,v in r.items()if k!='receipt_sha256'})and r['proof']==proof(q),'complete proof / original AST completion differs')
    need(r['world_commitment']is r['observations_persisted']is r['human_semantics_acquired']is r['formal_general_fol_proof']is False and r['writes']==0,'unsupported authority')
def graph_manifest(path):
    out={}
    for p in path.iterdir():
        need(p.is_file()and not p.is_symlink(),'unexpected graph companion')
        if not p.name.endswith('.idea.lock'):out[p.name]=[sha(p),stat.S_IMODE(p.stat().st_mode)]
    need(set(out)=={'idea.grafeo'},'exact standalone graph required');return out
def native(b,db,cmd):return json.loads(subprocess.run([str(b),str(db),cmd],capture_output=True,check=True,timeout=120).stdout)
def freeze(b,graph,overlay):
    source_dir=HERE;src={p.relative_to(source_dir).as_posix():sha(p)for p in source_dir.rglob('*')if p.is_file()and p.suffix in('.py','.rs','.md')}
    return {'schema':'idea-a12-actual-authored-finite-gate-freeze-v1','binary_sha256':sha(b),'source_tree':src,'overlay_report_sha256':sha(overlay),'graph':graph_manifest(graph),'denominator':denominator(),'authored_only':True,'private_r3_imported':False,'no_human_dataset':True,'expected_rows':19180,'batch_max':128}
class Client:
    def __init__(self,b,db):self.p=subprocess.Popen([str(b),str(db),'a12-finite-serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE);self.calls=0
    def call(self,q,ok=True,raw=None):
        data=canon(q)if raw is None else raw;need(len(data)<4*1024**2,'request size cap')
        self.p.stdin.write(data+b'\n');self.p.stdin.flush();r=json.loads(self.p.stdout.readline());self.calls+=1
        need(r.get('ok')is ok,'actual semantic service response differs')
        return r.get('result')
    def close(self):
        self.p.stdin.close();need(self.p.wait(timeout=120)==0,'service failed')
def run(b,graph,overlay,fp,approved,out):
    need(sha(fp)==approved and json.loads(fp.read_bytes())==freeze(b,graph,overlay),'exact approved prospective freeze mismatch')
    need(not out.exists(),'fresh out required');out.mkdir();src=graph_manifest(graph);db=out/'graph';db.mkdir();shutil.copy2(graph/'idea.grafeo',db/'idea.grafeo');need(graph_manifest(db)==src,'clone bytes mismatch')
    before=native(b,db/'idea.grafeo','snapshot-audit');g=before['logical_sha256'];c=Client(b,db/'idea.grafeo');families={};sample={};all_n=0
    def flush(batch):
        nonlocal all_n
        qs=[r[3]for r in batch];response=c.call({'op':'a12-finite-batch','requests':qs});rr=response['receipts'];need(len(rr)==len(qs)and response['generation_sha256']==g,'batch denominator/generation')
        v=c.call({'op':'a12-finite-verify-batch','requests':qs,'receipts':rr});need(len(v['verified'])==len(qs)and v['generation_sha256']==g,'independent native verify denominator')
        for (family,case,i,q,y),r,z in zip(batch,rr,v['verified']):
            check_receipt(q,y,r,g);need(z['receipt_sha256']==r['receipt_sha256']and z['answer']is y and z['status']=='verified_exact_current_conditional_receipt','native independent verification differs')
            f=families.setdefault(family,{'n':0,'outcomes':Counter(),'digest':hashlib.sha256()});f['n']+=1;f['outcomes']['unknown'if y is None else'true'if y else'false']+=1;f['digest'].update(canon([case,i,y])+b'\n');all_n+=1
            if (family,y)not in sample:sample[family,y]=(q,r)
    try:
        batch=[]
        for row in rows():
            batch.append(row)
            if len(batch)==128:flush(batch);batch=[]
        if batch:flush(batch)
        need(all_n==19180 and {k:(f['n'],f['digest'].hexdigest())for k,f in families.items()}==EXPECTED,'whole actual denominator/digest')
        q,r=next(iter(sample.values()))
        bad=json.loads(canon(r));bad['proof']['true_count']+=1;bad['receipt_sha256']=digest({k:v for k,v in bad.items()if k!='receipt_sha256'})
        c.call({'op':'a12-finite-verify','request':q,'receipt':bad},False)
        bad=json.loads(canon(r));bad['generation_sha256']='0'*64;bad['receipt_sha256']=digest({k:v for k,v in bad.items()if k!='receipt_sha256'})
        c.call({'op':'a12-finite-verify','request':q,'receipt':bad},False)
        badq=json.loads(canon(q));badq['snapshot']['signatures'][0]['arguments'][0]['position']=99;c.call({'op':'a12-finite-eval','request':badq},False)
        badq=json.loads(canon(q));k=next(iter(badq['snapshot']['domains']));badq['snapshot']['domains'][k]['complete']=False
        z=c.call({'op':'a12-finite-eval','request':badq});need(z['answer']is None and z['status']=='abstain_incomplete_domain','incomplete domain granted authority')
        c.call({'op':'a12-finite-verify','request':badq,'receipt':z})
        c.call({'op':'ask','request':q},False)
        c.call({'op':'a12-finite-eval','request':q},False,raw=b'{"op":"a12-finite-eval","op":"a12-finite-eval","request":'+canon(q)+b'}')
    finally:c.close()
    cold=Client(b,db/'idea.grafeo')
    try:
        for q,r in sample.values():need(cold.call({'op':'a12-finite-eval','request':q})==r,'cold receipt equality')
    finally:cold.close()
    need(native(b,db/'idea.grafeo','snapshot-audit')==before and graph_manifest(db)==src and graph_manifest(graph)==src,'graph logical/physical changed')
    report={'schema':'idea-a12-finite-authored-native-gate-v1','native_case_count':all_n,'independent_original_AST_verified_every_case':True,'native_exact_verify_every_case':True,'families':{k:{'count':v['n'],'outcomes':dict(v['outcomes']),'sha256':v['digest'].hexdigest()}for k,v in families.items()},'adverse_and_tamper_checks':6,'cold_exact_receipts':len(sample),'generation_sha256':g,'record_count':before['records'],'graph_unchanged':True,'requests':c.calls+cold.calls,'freeze_sha256':approved,'private_rule_imported':False,'human_semantics_acquired':False,'world_commitment':False}
    (out/'SUMMARY.json').write_bytes(canon(report));print(sha(out/'SUMMARY.json'))
def main():
    a=argparse.ArgumentParser();sub=a.add_subparsers(dest='mode',required=True);p=sub.add_parser('preflight');f=sub.add_parser('freeze');e=sub.add_parser('execute')
    for s in (f,e):
        for k in ('binary','graph','overlay','freeze'):s.add_argument(k,type=Path)
    e.add_argument('approved_sha');e.add_argument('out',type=Path);e.add_argument('--execute-frozen',action='store_true');p=a.parse_args()
    if p.mode=='preflight':print(canon(denominator()).decode())
    elif p.mode=='freeze':
        with p.freeze.open('xb')as o:o.write(canon(freeze(p.binary.resolve(),p.graph.resolve(),p.overlay.resolve())))
        print(sha(p.freeze))
    else:
        need(p.execute_frozen,'no actual execution authorization');run(p.binary.resolve(),p.graph.resolve(),p.overlay.resolve(),p.freeze.resolve(),p.approved_sha,p.out.resolve())
if __name__=='__main__':main()
