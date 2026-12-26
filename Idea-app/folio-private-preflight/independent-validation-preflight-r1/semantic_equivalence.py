"""Reconstructed R1 source-only monadic equivalence/independent countermodel.

Input ASTs must already share an independently adjudicated injective typed
symbol mapping. No training corpus, model, learner, external I/O or guessing.
"""
from itertools import product
MAX_PREDS=4;MAX_CONSTANTS=3;MAX_MODELS=250000;MAX_STEPS=4000000
class Refuse(ValueError):pass
def need(v,m):
    if not v:raise Refuse(m)
def symbols(v,depth=0,env=0):
    need(isinstance(v,tuple)and v and depth<=32,'ast_shape_or_depth')
    op=v[0]
    if op=='atom':
        need(len(v)==3 and isinstance(v[1],str)and v[1],'predicate_identity')
        t=v[2];need(isinstance(t,tuple)and len(t)==2,'term_arity')
        if t[0]=='bound':
            need(type(t[1])is int and 0<=t[1]<env,'free_index');return {v[1]},set()
        need(t[0]=='constant'and isinstance(t[1],str)and t[1],'constant_identity');return {v[1]},{t[1]}
    if op in ('¬','∀','∃'):
        need(len(v)==2,'unary_arity');return symbols(v[1],depth+1,env+(op in ('∀','∃')))
    need(op in ('∧','∨','→','↔','⊕')and len(v)==3,'binary_arity')
    a,b=symbols(v[1],depth+1,env);c,d=symbols(v[2],depth+1,env);return a|c,b|d
def equivalent(left,right):
    models=steps=0
    try:
        p,c=symbols(left);q,d=symbols(right)
        need(p==q and c==d,'unresolved_or_incomplete_typed_symbol_mapping')
        ps=sorted(p);cs=sorted(c);need(len(ps)<=MAX_PREDS and len(cs)<=MAX_CONSTANTS,'symbol_cap')
        if left==right:return {'status':'equivalent_exact_ast','equivalent':True,'models':0,'steps':0}
        def evaluate(v,types,const,env=()):
            nonlocal steps
            steps+=1;need(steps<=MAX_STEPS,'evaluation_step_cap')
            op=v[0]
            if op=='atom':
                t=v[2];x=env[-1-t[1]]if t[0]=='bound'else const[t[1]]
                return bool(x&(1<<ps.index(v[1])))
            if op=='¬':return not evaluate(v[1],types,const,env)
            if op=='∀':return all(evaluate(v[1],types,const,env+(x,))for x in types)
            if op=='∃':return any(evaluate(v[1],types,const,env+(x,))for x in types)
            a=evaluate(v[1],types,const,env);b=evaluate(v[2],types,const,env)
            return {'∧':a and b,'∨':a or b,'→':not a or b,'↔':a==b,'⊕':a!=b}[op]
        # Quotient arbitrary nonempty domains by realized unary truth types.
        # Constants may co-refer; equality/relations are not admitted.
        n=1<<len(ps)
        for mask in range(1,1<<n):
            types=tuple(i for i in range(n)if mask&(1<<i))
            for values in product(types,repeat=len(cs)):
                models+=1;need(models<=MAX_MODELS,'model_visit_cap')
                const=dict(zip(cs,values));a=evaluate(left,types,const);b=evaluate(right,types,const)
                if a!=b:return {'status':'countermodel','equivalent':False,'models':models,'steps':steps,'witness':{'realized_types':types,'predicate_order':ps,'constant_types':const,'left':a,'right':b}}
        return {'status':'equivalent_complete_type_quotient','equivalent':True,'models':models,'steps':steps}
    except Refuse as e:return {'status':'unresolved','equivalent':None,'reason':str(e),'models':models,'steps':steps}
