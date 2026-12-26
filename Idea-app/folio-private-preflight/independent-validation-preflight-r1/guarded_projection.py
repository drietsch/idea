"""Reconstructed source-only prospective guard R1 (post-reset, not old bytes).

No private inventory loader or external I/O. Input to a future actual runtime
must be the independently replayed complete frozen R3 projection. Test fixture
records alone exercise this implementation; no semantics or source rights
are inferred from a hash.
"""
from collections import Counter,defaultdict
import hashlib,json,re
STATUSES={'confirmed_reusable','blocked_applicable_counterevidence','conflict','insufficient_support'}
TYPES={'predicate','constant'}
MAX_FRAME_STATES=4096
MAX_GLOBAL_WORK=250000
MAX_ROWS=4096
class Refuse(ValueError):pass
def need(v,m):
    if not v:raise Refuse(m)
def frozen(v):return tuple(frozen(x)for x in v)if isinstance(v,(tuple,list))else v
def digest(v):
    return hashlib.sha256(json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False).encode()).hexdigest()
def tokens(raw):
    need(isinstance(raw,str)and len(raw.encode())<=1024,'byte_budget')
    t=tuple(m.group().casefold()for m in re.finditer(r'\w+|[^\w\s]',raw,re.UNICODE))
    need(0<len(t)<=32,'token_budget')
    return t
def slot(s):
    return isinstance(s,tuple)and len(s)==2 and s[0]in TYPES and type(s[1])is int and 0<=s[1]<8
def ast_slots(v,depth=0,binders=0):
    need(isinstance(v,tuple)and v and depth<=32,'ast_shape_or_depth')
    op=v[0]
    if op=='atom':
        need(len(v)==3 and slot(v[1])and v[1][0]=='predicate','atom')
        t=v[2];need(isinstance(t,tuple)and len(t)==2,'term')
        if t[0]=='bound':
            need(type(t[1])is int and 0<=t[1]<binders,'free_bound_index');return {v[1]}
        need(slot(t)and t[0]=='constant','constant_slot');return {v[1],t}
    if op in ('∀','∃','¬'):
        need(len(v)==2,'unary_arity');return ast_slots(v[1],depth+1,binders+(op in ('∀','∃')))
    need(op in ('∧','∨','→','↔','⊕')and len(v)==3,'binary_arity')
    return ast_slots(v[1],depth+1,binders)|ast_slots(v[2],depth+1,binders)
def instantiate(v,m):
    op=v[0]
    if op=='atom':return ('atom',m[v[1]],v[2]if v[2][0]=='bound'else('constant',m[v[2]]))
    return (op,*(instantiate(x,m)for x in v[1:]))
class GuardedProjection:
    def __init__(self,records,lexicon,expected_inventory,expected_counts):
        self.commitment=digest([records,lexicon]);need(self.commitment==expected_inventory,'projection_commitment')
        need(0<len(records)<=1604 and Counter(x['status']for x in records)==Counter(expected_counts),'complete_status_census')
        self.rows=[];frames=set()
        for row in records:
            f=frozen(row['frame']);need(f and f not in frames and row['rule_id']==digest(f)and row['status']in STATUSES,'frame_identity')
            frames.add(f);s=set()
            for k,v in f:
                if k=='literal':need(isinstance(v,str)and tokens(v)==(v,),'literal')
                elif k=='slot':need(slot(v),'slot');s.add(v)
                else:raise Refuse('frame_piece')
            need(0<len(s)<=8,'slot_census')
            a=[frozen(x['ast'])for x in row['alternatives']]
            need(a and len(a)==len(set(a))and all(ast_slots(x)==s for x in a),'complete_ast_slots')
            need((row['status']=='conflict')==(len(a)>1),'alternative_conflict_census')
            if row['status']=='confirmed_reusable':
                p=row['train_replay_counts'];need(p.get('match',0)>0 and not p.get('contradiction',0)and not p.get('unaligned_applicable_gold',0),'failed_confirmation')
            self.rows.append((row['rule_id'],f,row['status'],a))
        idx=defaultdict(set);seen=set()
        for x in lexicon:
            k=x['kind'];w=frozen(x['words'])
            need(k in TYPES and isinstance(w,tuple)and 0<len(w)<=32 and all(isinstance(t,str)and tokens(t)==(t,)for t in w),'lexical_entry')
            need((k,w)not in seen and x['evidence'],'lexical_duplicate_or_unsupported');seen.add((k,w));idx[k,w[0]].add(w)
        self.index={k:sorted(v)for k,v in idx.items()}
    def propose(self,raw):
        work=0;rows=[]
        def charge():
            nonlocal work
            work+=1;need(work<=MAX_GLOBAL_WORK,'aggregate_match_work')
        try:
            t=tokens(raw)
            for rid,f,status,alternatives in self.rows:
                states=0
                def rec(i,j,m):
                    nonlocal states
                    charge();states+=1;need(states<=MAX_FRAME_STATES,'frame_match_budget')
                    if i==len(f):
                        if j==len(t):
                            for ast in alternatives:
                                charge();need(len(rows)<MAX_ROWS,'complete_raw_row_budget')
                                rows.append({'rule_id':rid,'status':status,'binding':tuple(sorted(m.items())),'formula':instantiate(ast,m)})
                        return
                    if j>=len(t):return
                    k,v=f[i]
                    if k=='literal':
                        if t[j]==v:rec(i+1,j+1,m)
                        return
                    options=[m[v]]if v in m else self.index.get((v[0],t[j]),())
                    for w in options:
                        charge()
                        if t[j:j+len(w)]!=w:continue
                        if v not in m and any(s[0]==v[0]and w==u for s,u in m.items()):continue
                        rec(i+1,j+len(w),{**m,v:w})
                rec(0,0,{})
        except Refuse as e:return {'status':'refused_incomplete','reason':str(e),'formula':None,'raw_rows':None,'complete':False,'work':work,'world_commitment':False}
        live=[r for r in rows if r['status']=='confirmed_reusable']
        if any(r['status']!='confirmed_reusable'for r in rows):status='unresolved_relevant_rule'
        elif not live:status='unsupported'
        elif len({r['formula']for r in live})!=1:status='ambiguous'
        else:status='conditional_literal_formula'
        return {'status':status,'formula':live[0]['formula']if status=='conditional_literal_formula'else None,'raw_rows':rows,'complete':True,'work':work,'world_commitment':False}
