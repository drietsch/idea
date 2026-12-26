"""Reconstructed R1 independent bounded R3 inventory/guard reference.
No historical learner import, file access or logs."""
import re
from collections import Counter,defaultdict,deque
from custody_replay import Refuse,require,digest,canon
MAX_PAIR_CHECKS=2_000_000;MAX_OPTION_WORK=100_000_000;MAX_STATE=4096;MAX_GUARD_WORK=250000;MAX_GUARD_ROWS=4096
def raw_tokens(raw):
    require(isinstance(raw,str)and len(raw.encode())<=1024,'raw_byte_budget')
    out=tuple(m.group().casefold()for m in re.finditer(r'\w+|[^\w\s]',raw,re.UNICODE))
    require(0<len(out)<=32,'raw_token_budget');return out
def alpha(c):return c=='_'or 'A'<=c<='Z'or'a'<=c<='z'
def digit(c):return '0'<=c<='9'
def ident(s):return isinstance(s,str)and 0<len(s)<=64 and alpha(s[0])and all(alpha(c)or digit(c)for c in s)
def formula_tokens(text):
    require(isinstance(text,str)and text and len(text.encode())<=8192,'formula_bytes_or_type')
    i=0;o=[]
    while i<len(text):
        c=text[i]
        if c.isspace():i+=1;continue
        if alpha(c):
            j=i+1
            while j<len(text)and(alpha(text[j])or digit(text[j])):j+=1
            o.append(text[i:j]);i=j
        elif c in '∀∃¬∧∨→↔⊕(),':o.append(c);i+=1
        else:raise Refuse('outside_declared_formula_alphabet')
        require(len(o)<=512,'formula_token_budget')
    return o
def parse(formula):
    ts=formula_tokens(formula);pos=0
    def peek():return ts[pos]if pos<len(ts)else None
    def take(expect=None):
        nonlocal pos
        t=peek();require(t is not None and(expect is None or t==expect),'unexpected_formula_token');pos+=1;return t
    def level(k,env,depth):
        require(depth<=32,'formula_depth_budget')
        if k==4:
            t=take()
            if t=='(':
                a=level(0,env,depth+1);take(')');return a
            if t=='¬':return (t,level(4,env,depth+1))
            if t in ('∀','∃'):
                v=take();require(ident(v)and v not in env,'invalid_or_shadowed_binder');return (t,v,level(4,env+(v,),depth+1))
            require(ident(t),'invalid_predicate');take('(');tm=take();require(ident(tm),'function_or_invalid_term');require(peek()==')','nonunary_predicate_or_function');take(')')
            if tm in env:return ('atom',t,('var',tm))
            require(tm not in set('xyzuvw'),'free_or_unbound_variable');return ('atom',t,('const',tm))
        a=level(k+1,env,depth+1)
        if k==0:
            if peek()in ('↔','⊕'):op=take();a=(op,a,level(1,env,depth+1))
            require(peek()not in ('↔','⊕'),'ambiguous_equivalence_xor_chain')
        elif k==1:
            if peek()=='→':op=take();a=(op,a,level(1,env,depth+1))
        else:
            op='∨'if k==2 else'∧'
            while peek()==op:take();a=(op,a,level(k+1,env,depth+1))
        return a
    x=level(0,(),0);require(peek()is None,'unparsed_formula_suffix');return x
def spelling(s):
    out=[]
    for i,c in enumerate(s):
        if i and('a'<=s[i-1]<='z'or digit(s[i-1]))and 'A'<=c<='Z':out.append(' ')
        out.append(' 'if c=='_'else c)
    return tuple(''.join(out).casefold().split())
def symbol_sets(ast,depth=0):
    require(depth<=32,'formula_ast_depth_budget');op=ast[0]
    if op=='atom':return {ast[1]},({ast[2][1]}if ast[2][0]=='const'else set())
    if op=='¬':return symbol_sets(ast[1],depth+1)
    if op in ('∀','∃'):return symbol_sets(ast[2],depth+1)
    p,c=symbol_sets(ast[1],depth+1);q,d=symbol_sets(ast[2],depth+1);return p|q,c|d
def normalize(ast,slot_table=None,binders=()):
    op=ast[0]
    if op=='atom':
        p=ast[1];k,t=ast[2];p=spelling(p)if slot_table is None else slot_table['predicate',p]
        if k=='var':term=('bound',next(i for i,v in enumerate(reversed(binders))if v==t))
        else:term=('constant',spelling(t))if slot_table is None else slot_table['constant',t]
        return ('atom',p,term)
    if op in ('∀','∃'):return (op,normalize(ast[2],slot_table,binders+(ast[1],)))
    return (op,*(normalize(v,slot_table,binders)for v in ast[1:]))
def instantiate(ast,b):
    if ast[0]=='atom':
        p=b[ast[1]];t=ast[2];return ('atom',p,t if t[0]=='bound'else('constant',b[t]))
    return (ast[0],*(instantiate(v,b)for v in ast[1:]))
def align(raw,formula):
    t=raw_tokens(raw);ast=parse(formula);ps,cs=symbol_sets(ast);ids=[('predicate',x)for x in sorted(ps)]+[('constant',x)for x in sorted(cs)]
    require(ids and len(ids)<=8 and not ps&cs,'typed_symbol_limit')
    intervals=[]
    for k,n in ids:
        w=spelling(n);matches=[(start,start+len(w),k,n)for start in range(len(t)-len(w)+1)if t[start:start+len(w)]==w];require(matches,'unaligned_gold_symbol');intervals.extend(matches)
    require(len(intervals)<=256,'alignment_budget');intervals.sort()
    require(not any(a[1]>b[0]for a,b in zip(intervals,intervals[1:])),'overlapping_literal_alignment')
    slots={};b={};parts=[];cursor=0;counts=Counter()
    for x,y,k,n in intervals:
        if(k,n)not in slots:
            slot=(k,counts[k]);counts[k]+=1;slots[k,n]=slot;b[slot]=t[x:y]
        parts.extend(('literal',v)for v in t[cursor:x]);parts.append(('slot',slots[k,n]));cursor=y
    parts.extend(('literal',v)for v in t[cursor:]);abstr=normalize(ast,slots);direct=normalize(ast)
    require(instantiate(abstr,b)==direct,'independent_ast_instantiation_disagrees');return tuple(parts),abstr,b,direct
class Meter:
    def __init__(self):self.work=0
    def charge(self):
        self.work+=1;require(self.work<=MAX_OPTION_WORK,'independent_total_option_cap')
def matches(frame,tokens,lex,meter):
    todo=deque([(0,0,{})]);result=[];states=0
    while todo:
        i,j,b=todo.popleft();states+=1;meter.charge();require(states<=MAX_STATE,'frame_match_budget')
        if i==len(frame):
            if j==len(tokens):result.append(b)
            continue
        k,w=frame[i]
        if k=='literal':
            if j<len(tokens)and tokens[j]==w:todo.append((i+1,j+1,b))
            continue
        options=(b[w],)if w in b else lex.get(w[0],())
        for s in options:
            meter.charge()
            if tokens[j:j+len(s)]!=s:continue
            if w not in b and any(other[0]==w[0]and val==s for other,val in b.items()):continue
            todo.append((i+1,j+len(s),{**b,w:s}));require(len(todo)+states<=MAX_STATE,'frame_match_budget')
    return result
def eligible(frame,ev):
    if len({g for _,g,_ in ev})<2:return False
    return all(len({b[s]for _,_,b in ev})>=2 for k,s in frame if k=='slot')
def rebuild(pairs):
    require(isinstance(pairs,list)and 0<len(pairs)<=8192,'pair_population')
    by_frame={};lex=defaultdict(set);reject={};aligned={};seen=set();tokens={}
    for e in pairs:
        require(set(e)=={'receipt_id','group','raw','formula','origins'}and e['receipt_id']==digest([e['group'],e['raw'],e['formula']])and e['receipt_id']not in seen and e['origins'],'pair_provenance_schema')
        require(all(set(o)=={'row_uid','position','role'}and o['role']=='premise'and type(o['position'])is int and o['position']>=0 for o in e['origins']),'premise_only_origins')
        rid=e['receipt_id'];seen.add(rid)
        try:
            tokens[rid]=raw_tokens(e['raw']);frame,ast,b,direct=align(e['raw'],e['formula'])
        except Refuse as err:reject[rid]=str(err);continue
        aligned[rid]=direct;by_frame.setdefault(frame,{}).setdefault(ast,[]).append((rid,e['group'],b))
        for(k,_),w in b.items():lex[k,w].add((rid,e['group']))
    require(len(by_frame)<=len(pairs)and sum(len(x)for x in by_frame.values())<=len(pairs),'population_bound')
    lex_by_type=defaultdict(list)
    for k,w in sorted(lex):lex_by_type[k].append(w)
    records=[];checks=0;meter=Meter()
    for frame,alternatives in by_frame.items():
        status='conflict'if len(alternatives)>1 else'insufficient_support';proof=[];counts=Counter()
        if len(alternatives)==1:
            ast,ev=next(iter(alternatives.items()))
            if eligible(frame,ev):
                for e in pairs:
                    checks+=1;require(checks<=MAX_PAIR_CHECKS,'aggregate_rule_replay_budget');rid=e['receipt_id']
                    if rid not in tokens:continue
                    rows=matches(frame,tokens[rid],lex_by_type,meter)
                    if not rows:continue
                    expected=aligned.get(rid);result='unaligned_applicable_gold'if expected is None else('match'if all(instantiate(ast,b)==expected for b in rows)else'contradiction')
                    counts[result]+=1;proof.append({'receipt_id':rid,'group':e['group'],'compatible_bindings':len(rows),'result':result})
                status='confirmed_reusable'if not(counts['contradiction']or counts['unaligned_applicable_gold'])else'blocked_applicable_counterevidence'
        wire=[{'ast':a,'support':[{'receipt_id':rid,'group':g,'bindings':[{'slot':s,'words':w}for s,w in sorted(b.items())]}for rid,g,b in ev]}for a,ev in alternatives.items()]
        records.append({'frame':frame,'rule_id':digest(frame),'status':status,'alternatives':wire,'train_replay':proof,'train_replay_counts':dict(counts)})
    return {'status':'complete_training_inventory','pair_denominator':len(pairs),'aligned':len(aligned),'alignment_rejections':reject,'rule_counts':dict(Counter(r['status']for r in records)),'confirmed_rules':sum(r['status']=='confirmed_reusable'for r in records),'rules':records,'replay_match_checks':checks,'independent_train_replay_complete':True,'literal_lexicon':[{'kind':k,'words':w,'evidence':[{'receipt_id':rid,'group':g}for rid,g in sorted(ev)]}for (k,w),ev in sorted(lex.items())]}
def frozen(x):return tuple(frozen(v)for v in x)if isinstance(x,(list,tuple))else x
def full_guard_reference(records,lexicon,raw):
    charged=0;out=[];index=defaultdict(set)
    for e in lexicon:
        w=frozen(e['words']);require(bool(w),'unsupported_empty_runtime_lexeme');index[e['kind'],w[0]].add(w)
    index={k:sorted(v)for k,v in index.items()}
    class Atomic(ValueError):pass
    def charge():
        nonlocal charged
        charged+=1
        if charged>MAX_GUARD_WORK:raise Atomic('aggregate_match_work')
    try:
        try:t=raw_tokens(raw)
        except Refuse:return {'status':'refused_incomplete','formula':None,'raw_rows':None,'complete':False,'work':0,'world_commitment':False}
        for rec in records:
            f=frozen(rec['frame']);alternatives=[frozen(a['ast'])for a in rec['alternatives']];stack=[('visit',0,0,{})];states=0
            while stack:
                kind,i,j,b,*rest=stack.pop()
                if kind=='option':
                    s,w=rest;charge()
                    if t[j:j+len(w)]!=w:continue
                    if s not in b and any(other[0]==s[0]and v==w for other,v in b.items()):continue
                    stack.append(('visit',i+1,j+len(w),{**b,s:w}));continue
                charge();states+=1
                if states>MAX_STATE:raise Atomic('frame_match_budget')
                if i==len(f):
                    if j==len(t):
                        for ast in alternatives:
                            charge()
                            if len(out)>=MAX_GUARD_ROWS:raise Atomic('complete_raw_row_budget')
                            out.append({'rule_id':rec['rule_id'],'status':rec['status'],'binding':tuple(sorted(b.items())),'formula':instantiate(ast,b)})
                    continue
                if j>=len(t):continue
                k,s=f[i]
                if k=='literal':
                    if t[j]==s:stack.append(('visit',i+1,j+1,b))
                else:
                    options=(b[s],)if s in b else index.get((s[0],t[j]),())
                    for w in reversed(options):stack.append(('option',i,j,b,s,w))
    except Atomic:return {'status':'refused_incomplete','formula':None,'raw_rows':None,'complete':False,'work':charged,'world_commitment':False}
    admitted=[r for r in out if r['status']=='confirmed_reusable']
    status='unresolved_relevant_rule'if any(r['status']!='confirmed_reusable'for r in out)else'unsupported'if not admitted else'ambiguous'if len({r['formula']for r in admitted})!=1 else'conditional_literal_formula'
    return {'status':status,'formula':admitted[0]['formula']if status=='conditional_literal_formula'else None,'raw_rows':out,'complete':True,'work':charged,'world_commitment':False}
