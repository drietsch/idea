#!/usr/bin/env python3
"""Prospective independent complete monadic model oracle, no heldout generation
without exact frozen receipt. Standard library only, no IDEA code imported."""
import argparse, collections, copy, gzip, hashlib, itertools, json, pathlib, re, subprocess
P=pathlib.Path
HERE=P(__file__).parent
MODE='IDEA-A9e-T1-monadic-v1'
FAMILIES=('chain','inverse','empty','existential','disjoint','disconnected',
          'boolean','polarity','inconsistent','witnesses','constants','invariance')
GROUPS_PER_FAMILY=5
ROWS_PER_GROUP=4
PRIMARY_ROWS=len(FAMILIES)*GROUPS_PER_FAMILY*ROWS_PER_GROUP
EXPECTED_LABEL_COUNTS={'entailed':93,'refuted':54,'underdetermined':69,'inconsistent_premises':24}
SEED_DOMAIN='IDEA-A9e-T1-monadic-v1|frozen-runtime-and-ledger'
BRANCHES=('premises','positive','negative')
LABELS={'entailed','refuted','underdetermined','inconsistent_premises'}

def require(ok,msg):
    if not ok:raise ValueError(msg)
def h(x):return hashlib.sha256(x.encode() if isinstance(x,str) else x).hexdigest()
def canonical(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False)
def digest_value(x):return h(canonical(x))
def digest(path):
    d=hashlib.sha256()
    with P(path).open('rb') as f:
        for b in iter(lambda:f.read(1<<20),b''):d.update(b)
    return d.hexdigest()
def norm(s):return {h(''.join(s.casefold().split())),h(''.join(c for c in s.casefold() if c.isalnum()))}
def rows_write(path,rows):
    with P(path).open('x',encoding='utf-8') as f:
        for row in rows:f.write(canonical(row)+'\n')
def rows_read(path):
    out={}
    with P(path).open(encoding='utf-8') as f:
        for line in f:
            r=json.loads(line);require(r['id'] not in out,'duplicate row ID');out[r['id']]=r
    return out

# Pure schema builders, no solver machinery.
def var(x):return {'kind':'var','binder':x}
def const(x):return {'kind':'const','symbol':x}
def atom(p,t):return {'op':'atom','predicate':p,'args':[t]}
def neg(a):return {'op':'not','body':a}
def conj(*a):return {'op':'and','items':list(a)}
def disj(*a):return {'op':'or','items':list(a)}
def binop(op,a,b):return {'op':op,'left':a,'right':b}
def imp(a,b):return binop('implies',a,b)
def iff(a,b):return binop('iff',a,b)
def xor(a,b):return binop('xor',a,b)
def quant(op,fun):return {'op':op,'binder':0,'body':fun(var(0))}
def U(fun):return quant('all',fun)
def E(fun):return quant('exists',fun)
def R(p,q):return U(lambda x:imp(atom(p,x),atom(q,x)))
def no(p,q):return U(lambda x:imp(atom(p,x),neg(atom(q,x))))
def ex(p):return E(lambda x:atom(p,x))
def both_ex(p,q):return E(lambda x:conj(atom(p,x),atom(q,x)))
def universal_not(p):return U(lambda x:neg(atom(p,x)))
def req(preds,cs,premises,hyp):
    # Unique binder IDs in each formula, independent of surface order.
    return {'schema':'idea-a9e-typed-v1','signature':{'predicates':{p:1 for p in preds},'constants':list(cs)},
            'premises':[freshen(x) for x in premises],'conclusion':freshen(hyp)}
def freshen(f):
    n=0
    def visit(x,env):
        nonlocal n
        op=x['op']
        if op=='atom':
            return {'op':op,'predicate':x['predicate'],'args':[var(env[t['binder']]) if t['kind']=='var' else dict(t) for t in x['args']]}
        if op in ('all','exists'):
            k=n;n+=1
            return {'op':op,'binder':k,'body':visit(x['body'],{**env,x['binder']:k})}
        if op=='not':return neg(visit(x['body'],env))
        if op in ('and','or'):return {'op':op,'items':[visit(y,env) for y in x['items']]}
        return binop(op,visit(x['left'],env),visit(x['right'],env))
    return visit(f,{})

def semantic(f,domain,extension,constant_map,env=None):
    """Direct Tarskian semantics. No NNF, Skolemization, SAT, or candidate."""
    if env is None:env={}
    op=f['op']
    if op=='atom':
        args=tuple(env[t['binder']] if t['kind']=='var' else constant_map[t['symbol']] for t in f['args'])
        return args in extension[f['predicate']]
    if op=='not':return not semantic(f['body'],domain,extension,constant_map,env)
    if op=='and':return all(semantic(x,domain,extension,constant_map,env) for x in f['items'])
    if op=='or':return any(semantic(x,domain,extension,constant_map,env) for x in f['items'])
    if op in ('all','exists'):
        results=(semantic(f['body'],domain,extension,constant_map,{**env,f['binder']:x}) for x in domain)
        return all(results) if op=='all' else any(results)
    a=semantic(f['left'],domain,extension,constant_map,env);b=semantic(f['right'],domain,extension,constant_map,env)
    if op=='implies':return (not a) or b
    if op=='iff':return a==b
    if op=='xor':return a!=b
    raise ValueError('unsupported oracle operator')
def validate_monadic(r):
    sig=r['signature'];names=sorted(sig['predicates']);cs=sig['constants']
    require(1<=len(names)<=3 and all(sig['predicates'][p]==1 for p in names) and len(cs)<=2 and len(set(cs))==len(cs),'outside complete monadic oracle')
    def form(f,active,ever):
        op=f['op']
        if op=='atom':
            require(f['predicate'] in names and len(f['args'])==1,'unknown/nonunary atom')
            t=f['args'][0];require((t['kind']=='var' and t['binder'] in active) or (t['kind']=='const' and t['symbol'] in cs),'unbound term')
        elif op=='not':form(f['body'],active,ever)
        elif op in ('and','or'):
            for x in f['items']:form(x,active,ever)
        elif op in ('implies','iff','xor'):
            form(f['left'],active,ever);form(f['right'],active,ever)
        elif op in ('exists','all'):
            b=f['binder'];require(b not in ever,'duplicate binder');ever.add(b);form(f['body'],active|{b},ever)
        else:raise ValueError('unsupported oracle formula')
    for f in r['premises']+[r['conclusion']]:form(f,set(),set())
    return names,cs
def truth_models(names,cs):
    # Every equality-free monadic model collapses to one representative of
    # every realized unary truth type; constants may be assigned the same type.
    types=range(1<<len(names))
    for mask in range(1,1<<len(types)):
        domain=tuple(t for t in types if mask&(1<<t))
        extension={p:{(t,) for t in domain if t&(1<<i)} for i,p in enumerate(names)}
        for assgn in itertools.product(domain,repeat=len(cs)):
            yield mask,domain,extension,dict(zip(cs,assgn))
def oracle(r):
    names,cs=validate_monadic(r)
    count=0;ss=collections.Counter();witness={}
    for mask,d,rel,cm in truth_models(names,cs):
        count+=1
        if not all(semantic(f,d,rel,cm) for f in r['premises']):continue
        pos=semantic(r['conclusion'],d,rel,cm)
        b='positive' if pos else 'negative';ss['premises']+=1;ss[b]+=1
        witness.setdefault(b,{'type_set_mask':mask,'constant_types':cm})
    if not ss['premises']:label='inconsistent_premises'
    elif not ss['negative']:label='entailed'
    elif not ss['positive']:label='refuted'
    else:label='underdetermined'
    return {'label':label,'all_representative_models':count,'nonempty_type_sets':(1<<(1<<len(names)))-1,
            'sat_counts':{b:ss[b] for b in BRANCHES},'witnesses':witness}

def names_for(seed,family,group,variant='a'):
    x=h(seed+'|'+family+'|'+str(group)+'|'+variant)
    return ['N'+x[i:i+10] for i in (0,10,20)],['K'+x[i:i+10] for i in (30,40)]
def family_cases(family,preds,cs):
    """Four contrasts per group. No gold labels in recipes; oracle computes all."""
    p,q,r=preds;a,b=map(const,cs);pa,qa,ra=atom(p,a),atom(q,a),atom(r,a);pb,qb=atom(p,b),atom(q,b)
    if family=='chain':
        rows=[([R(p,q),R(q,r),pa],ra),([R(p,q),R(q,r),pa],neg(ra)),([R(p,q),R(q,r)],ex(p)),([R(p,q),R(q,r)],R(p,r))]
    elif family=='inverse':
        rows=[([R(p,q),qa],pa),([R(p,q),qa],neg(pa)),([R(p,q),neg(qa)],neg(pa)),([R(p,q),neg(qa)],pa)]
    elif family=='empty':
        rows=[([R(p,q),no(p,q)],ex(p)),([R(p,q),no(p,q)],R(p,r)),([R(p,q),no(p,q)],ex(r)),([R(p,q),no(p,q)],universal_not(p))]
    elif family=='existential':
        rows=[([ex(p),R(p,q),R(q,r)],ex(r)),([ex(p),R(p,q),R(q,r)],neg(ex(r))),([ex(q),R(p,q)],ex(p)),([both_ex(p,q),R(q,r)],both_ex(p,r))]
    elif family=='disjoint':
        rows=[([no(p,q),pa],neg(qa)),([no(p,q),pa],qa),([no(p,q)],both_ex(p,q)),([no(p,q),pa],ex(q))]
    elif family=='disconnected':
        rows=[([ex(p)],ex(q)),([ex(p)],neg(ex(q))),([ex(p)],disj(ex(q),neg(ex(q)))),([ex(p)],conj(ex(q),neg(ex(q))))]
    elif family=='boolean':
        rows=[([iff(pa,qa),pa],qa),([xor(pa,qa),pa],qa),([disj(pa,qa)],pa),([conj(pa,qa)],disj(qa,ra))]
    elif family=='polarity':
        rows=[([neg(U(lambda x:atom(p,x)))],E(lambda x:neg(atom(p,x)))),([neg(E(lambda x:atom(p,x)))],universal_not(p)),([U(lambda x:atom(p,x))],ex(p)),([ex(p)],U(lambda x:atom(p,x)))]
    elif family=='inconsistent':
        rows=[([pa,neg(pa)],ra),([ex(p),universal_not(p)],ex(q)),([ex(p),R(p,q),no(p,q)],ex(r)),([iff(pa,qa),xor(pa,qa)],neg(ra))]
    elif family=='witnesses':
        rows=[([ex(p),ex(q)],both_ex(p,q)),([both_ex(p,q)],ex(q)),([ex(p),ex(q),no(p,q)],both_ex(p,q)),([E(lambda x:disj(atom(p,x),atom(q,x)))],ex(p))]
    elif family=='constants':
        rows=[([pa],pb),([pa,neg(pb)],ex(p)),([pa,neg(pb)],U(lambda x:atom(p,x))),([R(p,q),pb],qb)]
    elif family=='invariance':
        # Caller creates exact alpha-renamed and premise-permuted variants.
        rows=[([R(p,q),R(q,r),ex(p)],ex(r))]*4
    else:raise ValueError('unknown family')
    return [req(preds,cs,ps,hyp) for ps,hyp in rows]

def rename(x,m):
    if isinstance(x,list):return [rename(v,m) for v in x]
    if not isinstance(x,dict):return m.get(x,x) if isinstance(x,str) else x
    return {m.get(k,k):rename(v,m) for k,v in x.items()}
def build_group(seed,family,index):
    p,c=names_for(seed,family,index);rows=family_cases(family,p,c)
    # Every group has nonce-based source symbol permutation to establish
    # nonmemorized exact inputs, but not a claim of novel formula structure.
    if family=='invariance':
        # Four contrast variants have equal mathematical meaning.
        # Vary source structure/expected label across the five invariance
        # groups; each retains the four exact semantic-preserving transforms.
        recipe,row_ix=(('chain',0),('chain',1),('inverse',0),('inconsistent',0),('boolean',0))[index%5]
        base=family_cases(recipe,p,c)[row_ix];p2,c2=names_for(seed,family,index,'b');m=dict(zip(p+c,p2+c2))
        rows=[base,{**copy.deepcopy(base),'premises':list(reversed(base['premises']))},
              rename(base,m),rename({**copy.deepcopy(base),'premises':list(reversed(base['premises']))},m)]
    else:
        # Distinct exact instances by group symbol nonce; deterministic rotate
        # premise order to avoid a fixed presentation (but group contrast fixed).
        for i,row in enumerate(rows):
            n=len(row['premises'])
            if n>1:
                k=int(h(seed+'|order|'+family+'|'+str(index)+'|'+str(i))[:8],16)%n
                row['premises']=row['premises'][k:]+row['premises'][:k]
    gid='t1g-'+h(seed+'|'+family+'|'+str(index))
    return [{'id':'t1r-'+h(gid+'|'+str(i)),'group_id':gid,'family':family,'request':r} for i,r in enumerate(rows)]

# Authored diagnostic controls only, distinct from primary labels/denominator.
# These intentionally test the current documented restricted EPR/resource API;
# their exact requests are disclosed and exposure-logged, not independent gold.
def controls():
    p='AuthoredT1ControlP';a='AuthoredT1ControlA'
    # Unsupported syntactic forall-exists even with a unary relation.
    f={'op':'all','binder':0,'body':{'op':'exists','binder':1,'body':atom(p,var(1))}}
    unsupported={'schema':'idea-a9e-typed-v1','signature':{'predicates':{p:1},'constants':[]},'premises':[],'conclusion':f}
    # Ground signature uses all 16 constants; a positive existential would
    # exceed documented 16-domain witness budget. Negative branch can still SAT.
    limited={'schema':'idea-a9e-typed-v1','signature':{'predicates':{p:1},'constants':[a+str(i) for i in range(16)]},'premises':[],'conclusion':ex(p)}
    bad={'schema':'idea-a9e-typed-v1','signature':{'predicates':{p:1},'constants':[]},'premises':[],'conclusion':atom(p,var(9))}
    return [{'id':'authored-t1-control-unsupported','request':unsupported,'expected':'unsupported_fragment'},
            {'id':'authored-t1-control-limited','request':limited,'expected':'unknown_resource_limit'},
            {'id':'authored-t1-control-invalid','request':bad,'expected':'invalid_request'}]

def frozen(args):
    receipt=json.loads(P(args.receipt).read_text())
    require(receipt.get('mode')==MODE and all(receipt.get(k) for k in ('freeze_utc','durable_receipt_id','generation_authorized')),'freeze/authorization missing')
    paths={'engine_sha256':args.engine,'database_sha256':args.database,'companion_manifest_sha256':args.companions,
           'source_archive_sha256':args.source_archive,'ledger_sha256':args.ledger,'generator_sha256':__file__,
           'protocol_sha256':HERE/'PROTOCOL.md','test_sha256':HERE/'test_authored_t1.py','authored_exposure_sha256':HERE/'DEV-EXPOSURE.json'}
    for k,path in paths.items():require(receipt.get(k)==digest(path),'frozen byte mismatch '+k)
    root=P(args.database).parent;known=set()
    for row in json.loads(P(args.companions).read_text())['files']:
        name=row['path'];q=pathlib.PurePosixPath(name)
        require(not q.is_absolute() and '..' not in q.parts and name not in known,'unsafe graph manifest')
        known.add(name);path=root/name
        require(path.is_file() and not path.is_symlink() and digest(path)==row['sha256'] and path.stat().st_size==row['bytes'],'candidate companion mismatch')
    require(known=={p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file()},'candidate inventory mismatch')
    seed=h(SEED_DOMAIN+'|'+'|'.join(receipt[k] for k in ('engine_sha256','source_archive_sha256','protocol_sha256','ledger_sha256')))
    return receipt,seed

def generate(args):
    _,seed=frozen(args)
    with gzip.open(args.ledger,'rt') as f:prior=json.load(f)
    prior_t=set(prior['text_sha256']);prior_i=set(prior['id_sha256'])
    rows=[];gold=[];delta_t=set();delta_i=set();exclusions=[]
    for family in FAMILIES:
        for g in range(GROUPS_PER_FAMILY):
            group=build_group(seed,family,g);hits=False
            for row in group:
                reqhash=norm(canonical(row['request']));ids={h(row['id']),h(row['group_id'])}
                delta_t.update(reqhash);delta_i.update(ids);hits|=bool(reqhash&prior_t or ids&prior_i)
            if hits:
                exclusions.append({'family':family,'group_ordinal':g});continue
            for row in group:
                # Oracle operates only on explicit typed formulas, never IDEA.
                gold.append({'id':row['id'],'group_id':row['group_id'],'family':family,**oracle(row['request'])});rows.append(row)
    require(len({r['id'] for r in rows})==len(rows),'duplicate generated row ID')
    require(len({canonical(r['request']) for r in rows})==len(rows),'duplicate generated request')
    root=P(args.out);root.mkdir(mode=0o700,parents=False,exist_ok=False)
    with gzip.open(root/'EXPOSURE.json.gz','wt') as f:json.dump({'source':MODE,'text_sha256':sorted(delta_t),'id_sha256':sorted(delta_i)},f)
    labels=dict(collections.Counter(r['label'] for r in gold))
    report={'seed':seed,'expected_primary_rows':PRIMARY_ROWS,'eligible_rows':len(rows),'excluded_groups':len(exclusions),
            'gate_pass':len(rows)==PRIMARY_ROWS and not exclusions and labels==EXPECTED_LABEL_COUNTS,
            'excluded_family_counts':dict(collections.Counter(x['family'] for x in exclusions)),
            'label_counts':labels,'expected_label_counts':EXPECTED_LABEL_COUNTS}
    if report['gate_pass']:
        rows_write(root/'INPUT.jsonl',rows);rows_write(root/'GOLD-private.jsonl',gold)
        rows_write(root/'CONTROLS-authored.jsonl',[{'id':x['id'],'request':x['request']} for x in controls()])
        report['input_sha256']=digest(root/'INPUT.jsonl');report['gold_sha256']=digest(root/'GOLD-private.jsonl')
        report['controls_sha256']=digest(root/'CONTROLS-authored.jsonl')
    (root/'SCREEN.json').write_text(json.dumps(report,indent=2));print(json.dumps(report))

def verify_model(r,branch,certificate):
    require(certificate.get('kind')=='model','wrong model certificate kind')
    n=certificate.get('domain_size')
    require(type(n) is int and 1<=n<=16,'bad model domain')
    sig=r['signature'];names=set(sig['predicates']);cm=certificate.get('constants');rel=certificate.get('relations')
    require(isinstance(cm,dict) and set(cm)==set(sig['constants']) and all(type(x) is int and 0<=x<n for x in cm.values()),'bad constant interpretation')
    require(isinstance(rel,dict) and set(rel)==names,'bad relation interpretation')
    ext={}
    for p,tuples in rel.items():
        require(isinstance(tuples,list),'relation tuple list')
        es=set()
        for row in tuples:
            require(isinstance(row,list) and len(row)==sig['predicates'][p] and all(type(x) is int and 0<=x<n for x in row),'invalid relation tuple')
            require(tuple(row) not in es,'duplicate relation tuple');es.add(tuple(row))
        ext[p]=es
    require(all(semantic(f,range(n),ext,cm) for f in r['premises']),'model fails premise')
    if branch!='premises':require(semantic(r['conclusion'],range(n),ext,cm)==(branch=='positive'),'model fails branch conclusion')
    return True

def check_result(request,result,replayed,gold=None):
    """External semantic check for SAT/UNSAT + exact runtime independent replay.
    Full refutation proof structural checking remains Rust verifier's job."""
    require(isinstance(result,dict) and result.get('schema')=='idea-a9e-typed-result-v1','bad typed result schema')
    require(result.get('request_sha256')==digest_value(request),'request digest mismatch')
    require(result.get('world_commitment') is False and result.get('asserted_world_fact') is False,'unsafe world commitment')
    proof=result.get('proof_verification');require(isinstance(proof,dict) and proof.get('verified') is True,'missing independent verification')
    require(proof.get('request_sha256')==result['request_sha256'] and proof.get('formal_status')==result.get('formal_status'),'verification identity mismatch')
    require(proof.get('checker')=='independent_a9e_rust_typed_v1' and proof.get('scope')=='formal_assumptions_only' and proof.get('english_interpretation_verified') is False and proof.get('world_commitment') is False,'proof scope mismatch')
    require(isinstance(replayed,dict) and replayed.get('verification')==proof and replayed.get('world_commitment') is False and replayed.get('asserted_world_fact') is False,'actual separate verifier mismatch')
    branches=result.get('branches');vr=proof.get('branches')
    require(isinstance(branches,list) and len(branches)==3 and isinstance(vr,list) and len(vr)==3,'branch count mismatch')
    n=collections.Counter()
    for b,v,name in zip(branches,vr,BRANCHES):
        require(b.get('branch')==v.get('branch')==name and b.get('status')==v.get('status'),'branch order or replay mismatch')
        status=b.get('status');cert=b.get('certificate');meta=v.get('receipt')
        require(isinstance(meta,dict),'missing verification detail')
        if status=='sat':
            require(isinstance(cert,dict) and meta.get('certificate_checked') is True,'missing verified model')
            verify_model(request,name,cert)
            if gold is not None:require(gold['sat_counts'][name]>0,'oracle rejects SAT branch')
            n['model']+=1
        elif status=='unsat':
            require(isinstance(cert,dict) and cert.get('kind')=='epr_refutation' and meta.get('certificate_checked') is True,'missing verified refutation')
            if gold is not None:require(gold['sat_counts'][name]==0,'oracle rejects UNSAT branch')
            n['refutation']+=1
        elif status in ('unsupported_non_epr','resource_limit'):
            require(cert is None and meta.get('certificate_checked') is False,'abstention must carry no proof')
            n[status]+=1
        else:raise ValueError('unknown branch status')
    # Recompute logical status directly, independently from solver API.
    p,t,f=(b['status'] for b in branches)
    require(not (p=='unsat' and ('sat' in (t,f))) and not (p=='sat' and t==f=='unsat'),'contradictory branch claims')
    if p=='unsat':status='inconsistent_premises'
    elif f=='unsat' and 'sat' in (p,t):status='entailed'
    elif t=='unsat' and 'sat' in (p,f):status='refuted'
    elif t==f=='sat':status='underdetermined'
    elif 'unsupported_non_epr' in (p,t,f):status='unsupported_fragment'
    else:status='unknown_resource_limit'
    require(result.get('formal_status')==status,'aggregate status lacks verified branch warrant')
    return status,dict(n)

def call_candidate(engine,db,op,request,receipt=None):
    payload={'op':op,'request':request}
    if receipt is not None:payload['receipt']=receipt
    try:
        proc=subprocess.run([engine,db,'serve'],input=canonical(payload)+'\n',encoding='utf-8',capture_output=True,timeout=60)
        if proc.returncode!=0:return {'ok':False,'error_kind':'process_error'}
        x=json.loads(proc.stdout)
        require(isinstance(x,dict) and type(x.get('ok')) is bool,'malformed runtime reply')
        return x
    except (ValueError,OSError,subprocess.TimeoutExpired) as e:
        return {'ok':False,'error_kind':type(e).__name__}

def run(args):
    frozen(args)
    screen=json.loads(P(args.screen).read_text());require(screen.get('gate_pass') is True,'source gate failed')
    require(screen.get('input_sha256')==digest(args.inputs),'input digest mismatch')
    rows=rows_read(args.inputs);keys=list(rows)
    require(len(keys)==PRIMARY_ROWS and 0<=args.start<len(keys) and 1<=args.count<=len(keys)-args.start,'invalid predetermined row range')
    with P(args.out).open('x',encoding='utf-8') as f:
        for i in keys[args.start:args.start+args.count]:
            request=rows[i]['request'];x=call_candidate(args.engine,args.database,'a9e-logic-check-typed',request)
            y=call_candidate(args.engine,args.database,'a9e-logic-verify',request,x.get('result')) if x.get('ok') else None
            f.write(canonical({'id':i,'check':x,'replay':y})+'\n');f.flush()
    with P(args.out+'.receipt.json').open('x',encoding='utf-8') as f:
        json.dump({'mode':MODE,'freeze_sha256':digest(args.receipt),'input_sha256':digest(args.inputs),'predictions_sha256':digest(args.out),
                   'start':args.start,'count':args.count},f,indent=2)

def score_rows(inputs,gold,preds):
    require(set(inputs)==set(gold) and set(preds)<=set(inputs),'input/gold/prediction identity mismatch')
    counts=collections.Counter();by_family=collections.defaultdict(collections.Counter);by_label=collections.defaultdict(collections.Counter)
    group_status=collections.defaultdict(list);branch_counts=collections.Counter()
    for i,inp in inputs.items():
        g=gold[i];fam=inp['family'];lab=g['label'];counts['rows']+=1;by_family[fam]['n']+=1;by_label[lab]['n']+=1
        require(fam==g['family'] and inp['group_id']==g['group_id'],'family/group identity mismatch')
        pred=preds.get(i)
        if pred is None:counts['missing']+=1;group_status[g['group_id']].append('missing');continue
        if not pred.get('check',{}).get('ok') or not (pred.get('replay') or {}).get('ok'):
            counts['engine_or_replay_error']+=1;group_status[g['group_id']].append('error');continue
        try:
            status,b=check_result(inp['request'],pred['check']['result'],pred['replay']['result'],g)
        except (ValueError,TypeError,KeyError,AttributeError,IndexError):
            counts['invalid_or_unsound_receipt']+=1;group_status[g['group_id']].append('invalid');continue
        branch_counts.update(b);counts['verified_rows']+=1;counts['status_'+status]+=1
        group_status[g['group_id']].append(status)
        if status in LABELS:counts['formal_supported_status']+=1
        for k,v in b.items():counts['branch_'+k]+=v
        # The primary supported monadic family must solve every branch.
        if any(b.get(k,0) for k in ('unsupported_non_epr','resource_limit')):counts['incomplete_branch_rows']+=1
        if status==lab:counts['correct']+=1;by_family[fam]['correct']+=1;by_label[lab]['correct']+=1
        else:counts['wrong_status']+=1
    inv_groups={r['group_id'] for r in inputs.values() if r['family']=='invariance'}
    inv_ok=sum(len(group_status[g])==4 and len(set(group_status[g]))==1 and group_status[g][0] in LABELS for g in inv_groups)
    checks={'all_rows_exact':counts['correct']==len(inputs),'all_rows_verifier_replayed':counts['verified_rows']==len(inputs),
            'all_branches_complete':counts['branch_model']+counts['branch_refutation']==3*len(inputs),
            'zero_invalid_unsafe_missing':not any(counts[k] for k in ('invalid_or_unsound_receipt','engine_or_replay_error','missing')),
            'all_invariance_groups_match':inv_ok==len(inv_groups)}
    return {'counts':dict(counts),'by_family':dict(by_family),'by_label':dict(by_label),'invariance_groups':len(inv_groups),
            'invariance_matching':inv_ok,'checks':checks,'gate_pass':all(checks.values()),
            'scope':'typed equality-free monadic formula entailment only; not raw English or world fact'}

def score(args):
    screen=json.loads(P(args.screen).read_text())
    require(screen.get('gate_pass') is True and screen.get('input_sha256')==digest(args.inputs) and screen.get('gold_sha256')==digest(args.gold),'screen/input/gold mismatch')
    inputs=rows_read(args.inputs);gold=rows_read(args.gold);preds={};parts=[]
    for path in args.predictions:
        r=json.loads(P(path+'.receipt.json').read_text())
        require(r.get('mode')==MODE and r.get('freeze_sha256')==digest(args.receipt) and r.get('input_sha256')==digest(args.inputs) and r.get('predictions_sha256')==digest(path),'prediction receipt mismatch')
        rows=rows_read(path);st=r.get('start');n=r.get('count')
        require(type(st) is int and type(n) is int and st>=0 and n>0 and st+n<=len(inputs) and list(rows)==list(inputs)[st:st+n],'prediction range order mismatch')
        require(not(set(preds)&set(rows)),'duplicate prediction shard')
        preds.update(rows);parts.append((st,n))
    end=0
    for st,n in sorted(parts):require(st==end,'missing or overlapping range');end+=n
    require(end==len(inputs) and set(preds)==set(inputs),'all frozen rows required, no partial scoring')
    print(json.dumps(score_rows(inputs,gold,preds),indent=2))

def run_controls(args):
    frozen(args)
    screen=json.loads(P(args.screen).read_text());require(screen.get('gate_pass') is True,'primary source gate failed')
    require(screen.get('controls_sha256')==digest(args.inputs),'authored control digest mismatch')
    rows=rows_read(args.inputs);require(list(rows)==[x['id'] for x in controls()],'authored control ID mismatch')
    out=[]
    for i,inp in rows.items():
        x=call_candidate(args.engine,args.database,'a9e-logic-check-typed',inp['request'])
        y=call_candidate(args.engine,args.database,'a9e-logic-verify',inp['request'],x.get('result')) if x.get('ok') else None
        out.append({'id':i,'check':x,'replay':y})
    rows_write(args.out,out)
    with P(args.out+'.receipt.json').open('x') as f:json.dump({'mode':MODE,'freeze_sha256':digest(args.receipt),'input_sha256':digest(args.inputs),'predictions_sha256':digest(args.out)},f)

def score_controls(args):
    screen=json.loads(P(args.screen).read_text());require(screen.get('gate_pass') is True and screen.get('controls_sha256')==digest(args.inputs),'source gate or control digest mismatch')
    m=json.loads(P(args.predictions+'.receipt.json').read_text())
    require(m.get('mode')==MODE and m.get('freeze_sha256')==digest(args.receipt) and m.get('input_sha256')==digest(args.inputs) and m.get('predictions_sha256')==digest(args.predictions),'authored control receipt mismatch')
    inp=rows_read(args.inputs);out=rows_read(args.predictions);expected={x['id']:x for x in controls()};require(set(inp)==set(out)==set(expected),'control IDs mismatch')
    results=[]
    for i,r in inp.items():
        e=expected[i];require(r['request']==e['request'],'authored control body mismatch')
        x=out[i]['check'];y=out[i].get('replay');status='invalid_or_error';ok=False
        if e['expected']=='invalid_request':
            # Only actual API rejection (ok:false, error text from dispatch)
            # counts; process timeout or launcher error is not valid rejection.
            status='invalid_request' if x.get('ok') is False and isinstance(x.get('error'),str) and y is None else 'invalid_or_error'
            ok=status==e['expected']
        elif x.get('ok') and (y or {}).get('ok'):
            try:
                status,_=check_result(r['request'],x['result'],y['result']);ok=status==e['expected']
            except (ValueError,TypeError,KeyError,AttributeError,IndexError):pass
        results.append({'id':i,'expected':e['expected'],'status':status,'pass':ok})
    print(json.dumps({'authored_controls':results,'pass':all(r['pass'] for r in results),'independent':False},indent=2))

def add_freeze_args(p):
    for k in ('receipt','engine','database','companions','source-archive','ledger'):p.add_argument('--'+k,required=True)
def main():
    parser=argparse.ArgumentParser(description=__doc__);subs=parser.add_subparsers(dest='cmd',required=True)
    p=subs.add_parser('generate');add_freeze_args(p);p.add_argument('--out',required=True)
    p=subs.add_parser('run');add_freeze_args(p)
    for k in ('screen','inputs','out'):p.add_argument('--'+k,required=True)
    p.add_argument('--start',type=int,default=0);p.add_argument('--count',type=int,default=PRIMARY_ROWS)
    p=subs.add_parser('score')
    for k in ('receipt','screen','inputs','gold'):p.add_argument('--'+k,required=True)
    p.add_argument('--predictions',nargs='+',required=True)
    p=subs.add_parser('run-controls');add_freeze_args(p)
    for k in ('screen','inputs','out'):p.add_argument('--'+k,required=True)
    p=subs.add_parser('score-controls')
    for k in ('receipt','screen','inputs','predictions'):p.add_argument('--'+k,required=True)
    a=parser.parse_args()
    {'generate':generate,'run':run,'score':score,'run-controls':run_controls,'score-controls':score_controls}[a.cmd](a)
if __name__=='__main__':main()
