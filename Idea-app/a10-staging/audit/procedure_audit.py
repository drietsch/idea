"""Finite AST semantics independent of any event learner and its report."""
from book_audit import *
from functools import lru_cache

def worlds():
    for k in range(1,5):
        u=[f'j{i}'for i in range(k)]
        for code in range(4**k):
            digits=[(code//4**i)%4 for i in range(k)]
            w={'universe':u,'restrictor':[x for x,b in zip(u,digits)if b&1],'scope':[x for x,b in zip(u,digits)if b&2],'complete_membership':True}
            yield 'astworld-'+typed_hash(w)[:32],w,[digits.count(i)for i in range(4)]
POOL=list(worlds())
def evaluate(ast,w,refs=None,seen=()):
    if isinstance(ast,str):return set(w[ast])
    op=ast['op']
    def e(x):return evaluate(x,w,refs,seen)
    if op=='variable':return set(w[ast['var']])
    if op=='constant':
        require(type(ast['value'])is int and 0<=ast['value']<=2,'constant outside domain');return ast['value']
    if op=='literal':return e(ast['literal'])
    if op=='atom':return e(ast['atom'])
    if op=='not':return not e(ast.get('arg',ast.get('atom')))
    if op=='cardinality':return len(e(ast['set']))
    if op=='ref':
        i=ast['id'];require(refs is not None and i in refs and i not in seen,'invalid/cyclic procedure reference')
        return evaluate(refs[i],w,refs,seen+(i,))
    l,r=e(ast['left']),e(ast['right'])
    if op=='intersection':return l&r
    if op=='union':return l|r
    if op=='difference':return l-r
    if op=='equal':return l==r
    if op=='greater_than':return l>r
    if op=='and':return l and r
    if op=='or':return l or r
    raise AssertionError('unsupported AST: '+op)

def collapse(exact):
    m={};conflict=None
    for i,(_,s,a)in enumerate(exact):
        require(type(a)is bool,'nonboolean count source');r=s[1]+s[3];n=s[3]
        if not r:continue
        if (r,n)in m:
            q,j=m[r,n]
            if q!=a and conflict is None:conflict={'restrictor_size':r,'intersection_size':n,'first_domain_index':j,'second_domain_index':i,'first_answer':q,'second_answer':a}
        else:m[r,n]=(a,i)
    require(len(exact)==340 and len(m)==14,'incomplete count domain')
    return (None,conflict)if conflict else([m[r,n][0]for r in range(1,5)for n in range(r+1)],None)

# Typed Rust declarations are serialized in declared order before hashing.
def fields(x,names):
    n=tuple(names.split());require(set(x)==set(n),'typed proof fields mismatch')
    return {k:x[k]for k in n}
def expr_wire(x):
    if isinstance(x,str):return x
    tag=x['op'];order={'variable':'op var','constant':'op value','ref':'op id','literal':'op literal','atom':'op atom','cardinality':'op set'}
    w=fields(x,order.get(tag,'op arg'if tag=='not'and 'arg'in x else'op atom'if tag=='not'else'op left right'))
    return {k:expr_wire(v)if isinstance(v,dict)else v for k,v in w.items()}
def expr_children(x):
    return [v for k,v in x.items()if k in ('left','right','set','arg','literal','atom')and isinstance(v,dict)]
def expr_count(x):return 1+sum(expr_count(v)for v in expr_children(x))
def source_nodes(x):
    op=x['op']
    if op in ('literal','atom'):return source_nodes(x[next(k for k in ('literal','atom')if k in x)])
    if op in ('intersection','union','difference'):return 3
    return 1+sum(source_nodes(v)for v in expr_children(x))
def expr_refs(x):return ({x['id']}if x['op']=='ref'else set())|set().union(*(expr_refs(y)for y in expr_children(x)))
def expanded(x,refs,stack=()):
    if x['op']=='ref':
        i=x['id'];require(i in refs and i not in stack,'exact dependency expansion cycle or missing reference')
        return expanded(refs[i],refs,stack+(i,))
    return {k:expanded(v,refs,stack)if isinstance(v,dict)else v for k,v in x.items()}
DOM='source_grammar_version source_operational_domain source_grammar_sha256 source_catalog_sha256 experiment_pool_sha256 world_count membership_signature_count universe_min universe_max complete_membership_required wrapper_grammar_version wrapper_grammar_sha256'
SIG='return_type free_world_sets'
PIN='inquiry_id operator_symbol policy_key policy_version policy_value_sha256 policy_history_sha256 active_evidence_sha256 through_events catalog_sha256 behavior_id representative_ast_sha256 source_ast_value_sha256 source_path exact_subtree_sha256'
DEP='procedure_id record_sha256 expanded_ast_sha256 signature_sha256 domain_sha256 proof_sha256'
CORE='schema kind domain signature compact_ast expanded_ast exact_source_subtree source_pins direct_dependencies transitive_dependencies'
PROOF='schema domain_sha256 source_grammar_sha256 source_catalog_sha256 experiment_pool_sha256 wrapper_grammar_sha256 signature_sha256 compact_ast_sha256 expanded_ast_sha256 source_pins_sha256 dependency_closure_sha256 finite_result_values_sha256 worlds_checked membership_signature_count compact_nodes expanded_nodes reference_count direct_eval_steps independent_eval_steps independent_substitution_checked unbounded_equivalence_claimed search_benefit_claimed'
def core_wire(c):
    w=fields(c,CORE);w['domain']=fields(c['domain'],DOM);w['signature']=fields(c['signature'],SIG)
    for k in ('compact_ast','expanded_ast'):w[k]=expr_wire(c[k])
    w['exact_source_subtree']=value(c['exact_source_subtree']);w['source_pins']=[fields(x,PIN)for x in c['source_pins']]
    for k in ('direct_dependencies','transitive_dependencies'):w[k]=[fields(x,DEP)for x in c[k]]
    return w
def def_wire(d):return {'procedure_id':d['procedure_id'],'core':core_wire(d['core']),'proof':fields(d['proof'],PROOF)}
def dep_wire(d):
    t=def_wire(d);c=t['core']
    return dict(procedure_id=d['procedure_id'],record_sha256=typed_hash(t),expanded_ast_sha256=typed_hash(c['expanded_ast']),signature_sha256=typed_hash(c['signature']),domain_sha256=typed_hash(c['domain']),proof_sha256=typed_hash(t['proof']))
def convert_source(a):
    op=a['op']
    if op in ('literal','atom'):return convert_source(a['literal']if op=='literal'else a['atom'])
    if op=='not':return {'op':'not','arg':convert_source(a['atom'])}
    return {k:convert_source(v)if isinstance(v,dict)else {'op':'variable','var':v}if k in ('left','right')and op in ('intersection','union','difference')else v for k,v in a.items()}
def count_direct(x,refs):
    if x['op']=='ref':return 1+count_direct(refs[x['id']],refs)
    return 1+sum(count_direct(y,refs)for y in expr_children(x))
def typed_result(v):
    if type(v)is bool:return {'type':'bool','value':v}
    if type(v)is int:return {'type':'nat','value':v}
    require(type(v)is set,'unexpected procedure result type')
    return {'type':'set','members':sorted(v)}
def verify_definition(d,defs,refs):
    c=core_wire(d['core']);p=fields(d['proof'],PROOF)
    require(d['procedure_id']=='proc-'+typed_hash(c),'procedure content address differs')
    domain=c['domain'];require(domain['world_count']==340 and domain['membership_signature_count']==69 and domain['experiment_pool_sha256']==typed_hash([{'id':i,'world':w}for i,w,s in POOL]),'procedure frozen pool digest differs')
    direct=sorted(expr_refs(c['compact_ast']));require(c['direct_dependencies']==[dep_wire(defs[i])for i in direct],'procedure exact direct dependency pins differ')
    closure={i:dep_wire(defs[i])for i in direct}
    for i in direct:
        for x in defs[i]['core']['transitive_dependencies']:closure[x['procedure_id']]=x
    require(c['transitive_dependencies']==[closure[i]for i in sorted(closure)],'procedure complete transitive pins differ')
    require(expanded(c['compact_ast'],refs)==c['expanded_ast'],'procedure exact substitution differs')
    if c['kind']=='promoted':require(convert_source(c['exact_source_subtree'])==c['compact_ast'] and len({x['inquiry_id']for x in c['source_pins']})>=2 and len({x['behavior_id']for x in c['source_pins']})>=2,'promoted exact repeated source subtree differs')
    else:require(c['kind']=='wrapper'and direct and not c['source_pins']and c['exact_source_subtree']is None,'wrapper source grammar differs')
    results=[]
    for _,w,_ in POOL:
        a=evaluate(c['compact_ast'],w,refs);b=evaluate(c['expanded_ast'],w)
        require(type(a)==type(b)and a==b,'independent typed direct/expanded substitution mismatch')
        results.append(typed_result(a))
    require(all(x['type']==c['signature']['return_type']for x in results),'procedure typed result mismatch')
    refcount=lambda a:int(a['op']=='ref')+sum(refcount(v)for v in expr_children(a))
    proof=dict(schema='idea-a9l-substitution-proof-v1',domain_sha256=typed_hash(domain),source_grammar_sha256=domain['source_grammar_sha256'],source_catalog_sha256=domain['source_catalog_sha256'],
        experiment_pool_sha256=domain['experiment_pool_sha256'],wrapper_grammar_sha256=domain['wrapper_grammar_sha256'],signature_sha256=typed_hash(c['signature']),compact_ast_sha256=typed_hash(c['compact_ast']),expanded_ast_sha256=typed_hash(c['expanded_ast']),source_pins_sha256=typed_hash(c['source_pins']),dependency_closure_sha256=typed_hash(c['transitive_dependencies']),finite_result_values_sha256=typed_hash(results),worlds_checked=340,membership_signature_count=domain['membership_signature_count'],compact_nodes=expr_count(c['compact_ast']),expanded_nodes=expr_count(c['expanded_ast']),reference_count=refcount(c['compact_ast']),direct_eval_steps=340*count_direct(c['compact_ast'],refs),independent_eval_steps=340*expr_count(c['expanded_ast']),independent_substitution_checked=True,unbounded_equivalence_claimed=False,search_benefit_claimed=False)
    require(p==proof,'complete independent procedure substitution proof receipt differs')
def verify_a9j(p,exact):
    a=p['candidate']['representative_ast'];c=p['candidate'];f=p['finite_program_proof'];words=[0]*6
    for i,(_,_,v)in enumerate(exact):
        if v:words[i//64]|=1<<(i%64)
    beh=typed_hash(''.join(f'{x:016x}'for x in words))
    ast=typed_hash(expr_wire(a));nodes=source_nodes(a)
    require(c['representative_ast_sha256']==ast and c['nodes']==nodes and c['finite_behavior_sha256']==beh,'independent A9j finite behavior/AST proof differs')
    require(f==dict(worlds_checked=340,direct_and_learner_ast_node_steps=680*nodes,finite_behavior_sha256=beh,representative_ast_sha256=ast,complete_frozen_domain_equivalence=True,unbounded_equivalence_claimed=False),'A9j full finite program proof mismatch')
def world_wire(w):return fields(w,'universe restrictor scope complete_membership')
def entry_wire(e):
    v=fields(e,'key mode request request_sha256 previous_history_sha256 world world_sha256 truth source supersedes selection')
    v['request']=value(e['request']);v['world']=world_wire(v['world'])
    s=v['source'];v['source']=fields(s,'kind measurement_id complete_world_attested profile'if s['kind']=='controlled_simulator'else'kind measurement_id complete_world_attested')
    if v['selection']is not None:
        z=fields(v['selection'],'kind experiment predicted_true_count predicted_false_count true_witness_behavior_id false_witness_behavior_id guaranteed_elimination guarantee_condition partition_probes cumulative_partition_probes_after surviving_catalog_indices_sha256 active_evidence_sha256')
        z['experiment']=fields(z['experiment'],'id world');z['experiment']['world']=world_wire(z['experiment']['world']);v['selection']=z
    return v
def simulator(profile,w):
    r=set(w['restrictor']);s=set(w['scope']);p=len(r&s);f=len(r-s);e=len(s-r)
    return dict(all_pass=f==0,any_pass=p>0,no_overlap=p==0,has_failed_member=f>0,all_nonempty=f==0 and p>0,exactly_one_pass=p==1,mixed_required=p>0 and f>0,two_pass_and_failure=p>=2 and f>0,both_overlap_and_external_scope=p>0 and e>0,one_or_no_failure=p==1 or f==0)[profile]
def verify_acquisition(book,i,events,ps):
    root='procedural-acquisition:'+i;seen={};active={};prefix=[]
    for n,e in enumerate(events):
        k=f'{root}:obs:{n:08d}';v=entry_wire(e);r=book.exact(k,'IdeaProceduralAcquisitionObservation');src=e['source'];w=e['world']
        require(k==e['key']and e['request_sha256']==digest(e['request'])and e['world_sha256']==typed_hash(world_wire(w))and e['previous_history_sha256']==typed_hash(prefix),'A9j actual exact observation/history commitment differs')
        require(src['complete_world_attested']is True and src['measurement_id']not in seen and w['complete_membership']is True,'A9j source measurement identity/extent differs')
        require(e['request']['truth']==e['truth']and e['request']['source']==src,'A9j observation source/label differs from actual request')
        if src['kind']=='controlled_simulator':require(e['truth']==simulator(src['profile'],w),'A9j actual controlled simulator measurement differs')
        else:require(src['kind']=='caller_attested','A9j source kind differs')
        links={'IN_PROCEDURAL_INQUIRY':root}
        if n:links['PREVIOUS_OBSERVATION']=f'{root}:obs:{n-1:08d}'
        if e['supersedes']is not None:
            old=e['supersedes'];require(old in active and active[old]['world']==w,'A9j correction scope/active target differs')
            active.pop(old);links['SUPERSEDES_MEASUREMENT']=old
        require(r['links']==links,'A9j exact observation graph links differ')
        seen[src['measurement_id']]=k;active[k]=e;prefix.append(v)
        if e['mode']=='active':
            ex=e['selection']['experiment'];require(ex['world']==w and ex['id']==e['request']['experiment_id'] and ex['id']=='astworld-'+typed_hash(world_wire(w))[:32] and e['supersedes']is None,'A9j selection experiment provenance differs')
        else:require(e['mode']=='challenge'and e['selection']is None,'A9j challenge masquerading as selected experiment')
    last=0
    for n,p in enumerate(ps):
        k=f'{root}:policy:{n:08d}';a=book.exact(k,'IdeaProceduralAcquisitionPolicy');through=p['through_events'];require(last<through<=len(events)and p['version']==n,'A9j policy prefix/version differs')
        links={'ACQUIRED_FROM_INQUIRY':root,'LAST_ACTIVATION_OBSERVATION':f'{root}:obs:{through-1:08d}'}
        if n:links['REPLACES_POLICY']=f'{root}:policy:{n-1:08d}'
        require(a['links']==links and p['history_sha256']==typed_hash(prefix[:through]),'A9j exact current policy graph/history differs')
        ep=events[:through];removed={e['supersedes']for e in ep};ep=[e for e in ep if e['key']not in removed]
        require(p['active_evidence_sha256']==typed_hash([entry_wire(e)for e in ep]),'A9j exact active evidence commitment differs')
        ast=p['candidate']['representative_ast'];groups={}
        for e in ep:groups.setdefault(digest(e['world']),[]).append(e)
        confirmed=[(g[0]['world'],g[0]['truth'])for g in groups.values()if len({e['truth']for e in g})==1 and g[0]['truth']is not None]
        require(all(evaluate(ast,w)==truth for w,truth in confirmed),'A9j policy contradicts actual confirmed observation')
        require({True,False}<={t for _,t in confirmed}and any(not w['restrictor']for w,t in confirmed),'A9j activation lacks required confirmed polarities/empty-R support')
        verify_a9j(p,[(x,s,evaluate(ast,w))for x,w,s in POOL]);last=through
def verify_procedures(book,inventory):
    roots={k[23:]:v for k,v in book.book.items()if k.startswith('procedural-acquisition:')and ':'not in k[23:] and v['kind']=='IdeaProceduralAcquisitionInquiry'}
    defs={k[18:]:v['value']for k,v in book.book.items()if k.startswith('procedure-library:')and ':'not in k[18:] and v['kind']=='IdeaReusableProcedureDefinition'}
    require([x['id']for x in inventory['full_inventory']]==['a9j:'+i for i in sorted(roots)]+['a9l:'+i for i in sorted(defs)],'complete procedural root census mismatch')
    policies={};obs={}
    for i in roots:
        p='procedural-acquisition:'+i
        events=[r['value']for k,r in book.book.items()if k.startswith(p+':obs:')]
        ps=[r['value']for k,r in book.book.items()if k.startswith(p+':policy:')]
        verify_acquisition(book,i,events,ps)
        policies[i]=ps[-1]if ps and ps[-1]['through_events']==len(events)else None
        obs[i]=events
    refs={i:d['core']['compact_ast']for i,d in defs.items()}
    for i,d in defs.items():
        verify_definition(d,defs,refs)
        c=d['core'];links={f'SOURCE_POLICY_{n:03d}':p['policy_key']for n,p in enumerate(c['source_pins'])}
        links.update({f'DEPENDS_ON_{n:03d}':'procedure-library:'+p['procedure_id']for n,p in enumerate(c['direct_dependencies'])})
        require(book.exact('procedure-library:'+i)['links']==links,'procedure immutable graph links differ')
    active={}
    def current(i,stack=()):
        if i in active:return active[i]
        require(i not in stack and i in defs,'invalid procedure closure')
        d=defs[i];c=d['core'];v=True
        for p in c['source_pins']:
            q=policies.get(p['inquiry_id'])
            old=book.exact(p['policy_key'])['value']
            subtree=old['candidate']['representative_ast']
            for part in p['source_path'].split('/')[1:]:subtree=subtree[int(part)]if isinstance(subtree,list)else subtree[part.replace('~1','/').replace('~0','~')]
            require(digest(old)==p['policy_value_sha256'] and digest(subtree)==p['exact_subtree_sha256'] and subtree==c['exact_source_subtree'],'procedure source proof historical pin mismatch')
            require(p['policy_key']==f"procedural-acquisition:{p['inquiry_id']}:policy:{p['policy_version']:08d}"and old['version']==p['policy_version']and old['through_events']==p['through_events']and old['history_sha256']==p['policy_history_sha256']and old['active_evidence_sha256']==p['active_evidence_sha256']and old['catalog_sha256']==p['catalog_sha256']and old['candidate']['behavior_id']==p['behavior_id']and old['candidate']['representative_ast_sha256']==p['representative_ast_sha256']and digest(old['candidate']['representative_ast'])==p['source_ast_value_sha256'],'procedure complete historical A9j policy/subtree/proof pin differs')
            verify_a9j(old,[(x,s,evaluate(old['candidate']['representative_ast'],w))for x,w,s in POOL])
            v=v and q==old
        for dep in c['direct_dependencies']:
            x=dep if isinstance(dep,str)else dep.get('procedure_id',dep.get('id'))
            require(x is not None,'missing dependency identity')
            v=current(x,stack+(i,)) and v
        active[i]=v
        return v
    for row in inventory['full_inventory']:
        fam,i=row['id'].split(':',1)
        if fam=='a9j':
            p=policies[i];require(row['source']['current_active']==(p is not None),'A9j current policy status differs')
            if p is None:require(row['applicable']is False and row['reason']=='not_current_active','inactive A9j claimed');continue
            a=p['candidate']['representative_ast'];exact=[(x,s,evaluate(a,w))for x,w,s in POOL]
            verify_a9j(p,exact)
            pre={'kind':'a9x_a9j_exact_current_table_v1','id':i,'catalog':p['catalog_sha256'],'policy':p,'all_worlds':exact}
        else:
            d=defs[i];c=d['core'];live=current(i)
            require(row['source']['current_valid']==live and row['source']['signature']==c['signature'],'A9l current source/signature differs')
            if not live or c['signature']['return_type']!='bool':
                require(row['applicable']is False and row['reason']==('not_current_valid'if not live else'not_boolean'),'ineligible A9l claimed');continue
            exact=[]
            for x,w,s in POOL:
                a=evaluate(c['compact_ast'],w,refs);b=evaluate(c['expanded_ast'],w)
                require(a==b and type(a)==type(b),'independent compact/expanded finite proof mismatch')
                exact.append((x,s,a))
            pre={'kind':'a9x_a9l_exact_current_table_v1','id':i,'domain':c['domain'],'definition':d,'all_worlds':exact}
        t,ce=collapse(exact)
        require(row['full_domain_sha256']==digest(pre)and row['full_domain_worlds']==340,'actual executable proof full-domain commitment mismatch')
        require(row['applicable']==(t is not None)and row['table']==t and row['counterexample']==ce and row['reason']==('finite_count_invariant'if ce is None else'depends_on_more_than_restrictor_and_intersection_counts'),'independent count quotient/counterexample differs')
