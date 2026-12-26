"""Independent exact preflight + future actual raw-table audit. No Store access.
Input --audit expects complete {inventory,scenes,pool,table,learning} from verified
same-generation service export; in-memory leaf stream must have no omitted rows.
Source label values are authored only; no external corpus or participant data.
"""
import argparse, importlib.util, json, hashlib, pathlib, sys
from itertools import product
ROOT=pathlib.Path(__file__).resolve().parents[1]
# Pin original prospective reference source exact; separate independent from Rust.
REFERENCE=ROOT/'a12-raw-bridge-preflight'/'authored_oracle.py'
spec=importlib.util.spec_from_file_location('reference',REFERENCE); ref=importlib.util.module_from_spec(spec); sys.modules[spec.name]=ref; spec.loader.exec_module(ref)

def canonical(x): return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
def sha(x): return hashlib.sha256(canonical(x)).hexdigest()
def typed(id): return {'sort':'entity','id':id}
def fixture():
    # Explicit opaque registry order indexes matching prospective reference program order.
    cs=[{'id':i,'roles':[{'id':'p0','sort':'entity'},{'id':'p1','sort':'entity'}],'kind':k} for i,k in [('r0','Direct'),('r1','Direct'),('e0','Event')]]
    raw=[[ref.raw(f,p) for p in ref.PAIR_TRAIN] for f in (0,1)]
    scenes=[]
    for i in range(8):
        d,e=ref.scene('train',i)
        facts=[{'key':{'Direct':{'concept':c,'args':[typed(a),typed(b)]}},'truth':v,'complete_negative':not v} for (c,a,b),v in d.items()]
        facts += [{'key':{'EventRole':{'concept':'e0','event':event,'position':pos,'member':typed(a)}},'truth':v,'complete_negative':not v} for (event,pos,a),v in e.items()]
        scenes.append({'scope':{'ledger':f'raw-train-{i}','world':f'raw-world-{i}','extent':'raw-extent','revision':0},'domains':[{'sort':'entity','members':list(ref.IDS),'complete':True}],'event_domains':[{'concept':'e0','event_ids':['e1','e2'],'complete':True}],'facts':facts})
    return {'scope_contract':'caller_attested_authored_fixture_only','raw':raw,'members':[typed(i) for i in ref.IDS],'concepts':cs,'scenes':scenes,'pool':[{'family':f,'text':ref.raw(f,p),'scene_index':i} for f,p,i in product(range(2),ref.PAIR_TRAIN,range(8))]}
def sources():
    inp=fixture(); cs=[]
    for c in inp['concepts']: cs.append(dict(c,definition_pin=sha(c)))
    rp=sha(cs); scenes=[]
    for scene in inp['scenes']:
        h=sha(scene); s=dict(scene); s['scope']=dict(scene['scope'],artifact_sha256=h,revision_sha256=sha({'scope':scene['scope'],'scene_sha256':h})); s['registry_pin']=rp
        for k in ('domains','event_domains','facts'):
            pin='witness_sha256' if k=='facts' else 'coverage_sha256'
            s[k]=[dict(r,**{pin:sha({'raw_scene_sha256':h,'kind':k,'row':r})}) for r in scene[k]]
        scenes.append(s)
    return inp,cs,rp,scenes

def expected():
    d,cs,rp,scenes=sources(); cuts,models=ref.build(d['raw']); pool=d['pool']; vals=[]; refs=[]; cells=[]; lookup={}
    for h in models:
        vv=[]; rr=[]
        for p in pool:
            f=p['family']; w=p['scene_index']; slots=tuple(dict(h.aliases)[x] for x in ref.parse(h.frames[f],p['text'])); m=h.models[f]; c,k,order=m
            args=tuple(slots[i] for i in order); key=(w,c,k,args)
            if key not in lookup:
                lookup[key]=len(cells); cells.append((key,f,ref.PROGRAMS.index(m),slots,ref.predict(m,slots,ref.scene('train',w))))
            ix=lookup[key]; rr.append(ix); vv.append(cells[ix][-1])
        vals.append(tuple(vv));refs.append(rr)
    history=[]
    while True:
        alive,j,ready=ref.replay(vals,history)
        if j is None:break
        p=pool[j]; f=p['family']; raw=p['text']; w=p['scene_index']; pair=next(p for p in ref.PAIR_TRAIN if ref.raw(f,p)==raw)
        history.append((j,ref.teacher(f,pair,ref.scene('train',w)),None))
    assert ready
    return d,cs,rp,scenes,cuts,models,refs,cells,history,alive

def summary():
    d,cs,rp,s,cuts,models,refs,cells,hist,alive=expected()
    return {'scope':'source-only authored oracle; not actual IDEA','raw_models':len(models),'raw_references':sum(map(len,refs)),'unique_exact_cells':len(cells),'ref_table_sha256':sha(refs),'cell_truths_sha256':sha([c[-1] for c in cells]),'active_indices':[h[0] for h in hist],'survivors':alive,'fixture_sha256':sha(d),'registry_pin':rp}

def model_id(m,cs):
    c,k,p=m; return {'concept':c,'definition_pin':next(r['definition_pin'] for r in cs if r['id']==c),'program':{'direct':'Direct','same':'SameEvent','pooled':'PooledRoles'}[k],'ordered_slots':list(p)}

def finite_request(cs,sc,m,slots):
    # Exact independent projection from every typed role model and complete actual scene.
    domains={d['sort']:{'members':d['members'],'complete':d['complete']} for d in sc['domains']}; sigs=[]; rels={}; evsort={}
    for i,c in enumerate(cs):
        if c['kind']=='Direct':
            r=f'direct{i}'; rels[c['id'],0]=r
            sigs.append({'id':r,'arguments':[{'position':j,'sort':x['sort'],'role':x['id']} for j,x in enumerate(c['roles'])]})
        else:
            es=f'a12event{i}'; evsort[c['id']]=es; e=next(x for x in sc['event_domains'] if x['concept']==c['id']); domains[es]={'members':e['event_ids'],'complete':e['complete']}
            for j,x in enumerate(c['roles']):
                r=f'event{i}role{j}';rels[c['id'],j]=r;sigs.append({'id':r,'arguments':[{'position':0,'sort':es,'role':'event_identity'},{'position':1,'sort':x['sort'],'role':'role_member'}]})
    obs=[]
    for fact in sc['facts']:
        k=fact['key']
        if 'Direct' in k:
            v=k['Direct']; r=rels[v['concept'],0]; args=[a['id'] for a in v['args']]
        else:
            v=k['EventRole'];r=rels[v['concept'],v['position']];args=[v['event'],v['member']['id']]
        obs.append({'atom':{'relation':r,'args':args},'truth':fact['truth'],'extent':'witnessed_positive' if fact['truth'] else 'declared_complete_negative'})
    c,k,p=m;args=[dict(typed(slots[i]),kind='const') for i in p]
    if k=='direct': f={'op':'atom','relation':rels[c,0],'args':args}
    else:
        atoms=[{'op':'atom','relation':rels[c,j],'args':[{'kind':'var','binder':0 if k=='same' else j},a]} for j,a in enumerate(args)]
        if k=='same':f={'op':'exists','binder':0,'sort':evsort[c],'body':{'op':'and','items':atoms}}
        else:f={'op':'and','items':[{'op':'exists','binder':j,'sort':evsort[c],'body':a} for j,a in enumerate(atoms)]}
    return {'schema':'idea-a12-finite-request-v1','snapshot':{'schema':'idea-a12-authored-typed-snapshot-v1','scope_contract':'caller_attested_authored_fixture_only','world_id':sc['scope']['world'],'extent_id':sc['scope']['extent'],'revision':sc['scope']['revision'],'domains':domains,'signatures':sigs,'observations':obs},'formula':f}

def audit(got):
    d,cs,rp,sc,cuts,models,refs,cells,hist,alive=expected(); inv=got['inventory']; table=got['table']; learning=got['learning']
    assert got['pool']==d['pool'] and got['scenes']==sc and inv['registry_pin']==rp and inv['members']==d['members']
    assert len(inv['families'])==2
    for f,fam in enumerate(inv['families']):
        assert fam['raw']==d['raw'][f] and fam['spans']==[[{'index':j,'surface':v[0],'start_byte':v[1],'end_byte':v[2]} for j,v in enumerate(ref.tokenize(s))] for s in fam['raw']]
        assert fam['cuts']==[{'positions':list(p),'pattern':list(pat),'rejection':list(r)} for p,pat,r in cuts[f]]
        assert len(fam['frames'])==1
        fr=fam['frames'][0]; ci=next(i for i,row in enumerate(cuts[f]) if not row[2]); assert fr['cut_index']==ci
        pattern=cuts[f][ci][1]; n=0; raw_frame=[]
        for x in pattern:
            if x is None: raw_frame.append({'Slot':n});n+=1
            else:raw_frame.append({'Literal':x})
        root={'id':f'raw-f{f}-c{ci}','registry_pin':rp,'frame_pin':sha({'frame':raw_frame,'slot_sorts':['entity']*2}),'frame':raw_frame,'slot_sorts':['entity']*2,'concepts':cs}
        assert fr['root']==root
        mods=[model_id(m,cs) for m in ref.PROGRAMS]
        assert fr['roles']['models']==mods
        assert fr['roles']['alternatives']==[{k:v for k,v in m.items() if k!='definition_pin'}|{'rejection':None} for m in mods]
    assert inv['hypotheses']==[{'frame_indices':[0,0],'aliases':[[s,typed(i)] for s,i in h.aliases],'model_indices':[ref.PROGRAMS.index(m) for m in h.models]} for h in models]
    assert table['raw_refs']==refs and table['reference_work']==len(models)*len(d['pool'])
    # Actual typed serde hashing differs from canonical Value for struct declarations;
    # full inventory/scenes/pool verified above, exact typed SHA handled by Store replay.
    assert len(table['cells'])==len(cells)
    for actual,(key,f,mi,slots,truth) in zip(table['cells'],cells):
        w,c,k,args=key; m=ref.PROGRAMS[mi]; expected_key={'scene_index':w,'concept':c,'definition_pin':model_id(m,cs)['definition_pin'],'program':model_id(m,cs)['program'],'ordered_arguments':[typed(x) for x in args]}
        assert actual['key']==expected_key and actual['first_family']==f and actual['first_frame_index']==0 and actual['first_model_index']==mi and actual['first_slots']==[typed(x) for x in slots]
        assert actual['truth']==('True' if truth else 'False') and actual['request']==finite_request(cs,sc[w],m,slots)
        receipt=actual['finite_receipt']; assert receipt['answer'] is truth and receipt['generation_sha256']==table['generation']
        assert receipt['status']==('conditional_true' if truth else 'conditional_false') and receipt['world_commitment'] is False
        nodes=1 if k=='direct' else 7; known_cells=1 if k=='direct' else 4
        proof={'ordered_unknown_atoms':[],'known_relevant_atoms':known_cells,'ground_formula_nodes':nodes,'completion_count':1,'evaluation_work':nodes,'true_count':int(truth),'false_count':int(not truth),'results_sha256':sha([truth]),'first_true_mask':0 if truth else None,'first_false_mask':None if truth else 0,'unknown_mask_contract':'bit i is truth of ordered_unknown_atoms[i], enumerate numeric masks ascending'}
        expected_receipt={'schema':'idea-a12-authored-finite-receipt-v1','request_sha256':sha(actual['request']),'generation_sha256':table['generation'],'scope_contract':'caller_attested_authored_fixture_only','status':'conditional_true' if truth else 'conditional_false','answer':truth,'complete':True,'proof':proof,'world_commitment':False,'observations_persisted':False,'human_semantics_acquired':False,'formal_general_fol_proof':False,'writes':0}
        expected_receipt['receipt_sha256']=sha(expected_receipt); assert receipt==expected_receipt
        # Native independent verifier recomputes full witness proof; this auditor independently
        # validates raw-to-formula projection and every Boolean truth from original scenes.
    assert learning['raw_survivors']==alive and learning['status']=='ReadyConditional' and learning['next'] is None
    vv=[tuple(cells[ix][-1] for ix in row) for row in refs]
    assert learning['prefix_counts']==[len(ref.replay(vv,hist[:j])[0]) for j in range(len(hist)+1)]
    assert learning['effective']==[[j,a] for j,a,_ in sorted(hist)]
    return summary()|{'actual_complete_inventory_projection_truth_audit':True}

if __name__=='__main__':
    p=argparse.ArgumentParser(); p.add_argument('--fixture',action='store_true');p.add_argument('--audit',type=pathlib.Path);q=p.parse_args()
    print(json.dumps(fixture() if q.fixture else audit(json.loads(q.audit.read_text())) if q.audit else summary(),ensure_ascii=False,sort_keys=True,indent=2))
