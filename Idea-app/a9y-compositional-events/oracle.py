#!/usr/bin/env python3
"""Authored bounded mechanics: disjoint factor roles from raw frames.
No corpus, Store, gold factor segmentation/meaning, or human label.
The six opaque toy tables are not the actual seven Store programs.
"""
import itertools as I, hashlib, json, re
from collections import defaultdict
MASKS=tuple(I.product((-1,0,1), repeat=3))
OPS=tuple(range(6))
CANDS=tuple(I.product(MASKS,OPS))
TRAIN=tuple(w for n in (1,2,3) for w in I.combinations_with_replacement(range(16),n) if any(x&8 for x in w))
TEST=tuple(w for w in I.combinations_with_replacement(range(16),4) if any(x&8 for x in w))
assert (len(TRAIN),len(TEST))==(804,3546) and set(TRAIN).isdisjoint(TEST)
def encode(x):return json.dumps(x,sort_keys=True,separators=(',',':')).encode()
def digest(x):return hashlib.sha256(encode(x)).hexdigest()
def predict(c,w):
    mask,op=c;r=[x for x in w if x&8]
    n=sum(all(v==0 or bool(x&(1<<i))==(v==1) for i,v in enumerate(mask)) for x in r)
    return (n==len(r),n>0,n==0,n==1,n>=2,2*n>len(r))[op]
# Independent explicit truth of authored simulator scene; raw lookup only here.
# Teacher never returns segmentation, mask, operator identity, or target AST.
BASE=("Did each moss token return to the yard?","Did any moss token enter the yard?","Did any moss token leave the yard?")
EXT=("Did no moss token return to the yard?",)
HOLD=("Did each silver tile enter the north bay?","Did each silver tile leave the north bay?",
      "Did any silver tile return to the north bay?","Did no silver tile enter the north bay?","Did no silver tile leave the north bay?")
def teacher(raw,w):
    rows=[tuple(bool(x&b) for b in (8,1,2,4)) for x in w]
    people=[(old,mid,last) for member,old,mid,last in rows if member]
    if not people:return None
    if raw==BASE[0]:return all(old and not mid and last for old,mid,last in people)
    if raw==BASE[1]:return any(last and not mid for old,mid,last in people)
    if raw==BASE[2]:return any(mid and not last for old,mid,last in people)
    if raw==EXT[0]:return not any(old and not mid and last for old,mid,last in people)
    if raw==HOLD[0]:return all(last and not mid for old,mid,last in people)
    if raw==HOLD[1]:return all(mid and not last for old,mid,last in people)
    if raw==HOLD[2]:return any(old and not mid and last for old,mid,last in people)
    if raw==HOLD[3]:return not any(last and not mid for old,mid,last in people)
    if raw==HOLD[4]:return not any(mid and not last for old,mid,last in people)
    return None
def active(raw, hypotheses, candidates):
    """Complete raw records, quotient by exact finite behavior for attention only."""
    alive=list(hypotheses);seen=set();history=[]
    V={c:tuple(predict(c,w)for w in TRAIN)for c in set(candidates(h)for h in alive)}
    while len(history)<64:
        groups=set(V[candidates(h)] for h in alive)
        if len(groups)<2:break
        options=[]
        for i,w in enumerate(TRAIN):
            if i in seen:continue
            yes=sum(g[i]for g in groups);score=min(yes,len(groups)-yes)
            if score:options.append((-score,i))
        if not options:break
        _,i=min(options);answer=teacher(raw,TRAIN[i]);seen.add(i)
        before=len(alive);alive=[h for h in alive if answer is None or V[candidates(h)][i]==answer]
        history.append((i,answer,before,len(alive),len(groups)))
        if not alive:break
    return alive,history
def tokens(s):return tuple(re.findall(r"\w+|[^\w\s]",s,flags=re.UNICODE))
DEV=(("moss token","C","class0"),("yard","P","place0"))
NEW=(("silver tile","C","class9"),("north bay","P","site7"),("south bay","P","site8"))
def residual(raw,aliases):
    toks=tokens(raw);hits=[]
    for phrase,kind,identity in aliases:
        a=tokens(phrase)
        for i in range(len(toks)-len(a)+1):
            if toks[i:i+len(a)]==a:hits.append((i,i+len(a),kind,identity))
    # Every hit retained, strict extra/ambiguous refusal.
    if len(hits)!=2:return None
    ca=[h for h in hits if h[2]=='C'];pl=[h for h in hits if h[2]=='P']
    if len(ca)!=1 or len(pl)!=1:return None
    a,b=ca[0],pl[0]
    if a[1]>b[0]:return None
    return toks[:a[0]],toks[a[1]:b[0]],toks[b[1]:]
def region_choices(xs):
    # All shared prefix/suffix scaffolds, leave nonempty middle factor span.
    for p in range(min(map(len,xs))):
      for s in range(min(map(len,xs))-p):
        prefixes={x[:p]for x in xs};suffixes={x[len(x)-s:]for x in xs}
        if len(prefixes)==len(suffixes)==1:
            yield next(iter(prefixes)),next(iter(suffixes))
def middle(x,p,s):
    if len(x)<=len(p)+len(s) or x[:len(p)]!=p or x[len(x)-len(s):]!=s:return None
    return x[len(p):len(x)-len(s) if s else len(x)]
def decode(model,raw,aliases,unknown=False):
    a=residual(raw,aliases)
    if a is None:return None
    p0,s0,p1,s1,tail,swap=model['shape']
    if a[2]!=tail:return None
    x=middle(a[0],p0,s0);y=middle(a[1],p1,s1)
    if x is None or y is None:return None
    q,t=(y,x) if swap else (x,y)
    qv=model['q'].get(q);tv=model['t'].get(t)
    if tv is None or (qv is None and not unknown):return None
    return q,t,qv,tv
def models_from_history(frozen):
    rr=[residual(raw,DEV) for raw in BASE];out=[];total=0
    for p0,s0 in region_choices([r[0]for r in rr]):
      for p1,s1 in region_choices([r[1]for r in rr]):
       for swap in (False,True):
        for chosen in I.product(*frozen):
            total+=1
            qmap={};tmap={};ok=True
            for r,(mask,op) in zip(rr,chosen):
                x=middle(r[0],p0,s0);y=middle(r[1],p1,s1);q,t=(y,x) if swap else (x,y)
                if (q in qmap and qmap[q]!=op)or(t in tmap and tmap[t]!=mask):ok=False;break
                qmap[q]=op;tmap[t]=mask
            if ok:out.append(dict(shape=(p0,s0,p1,s1,rr[0][2],swap),q=qmap,t=tmap,source_raw_candidates=chosen))
    return out,total
def independent_structural_oracle(frozen):
    # Alternate traversal: all split intervals per source frame independently,
    # then compare literal residues. Never use producer prefix/suffix helper.
    rr=[residual(raw,DEV) for raw in BASE]
    def cuts(x):return [(x[:i],x[i:j],x[j:])for i in range(len(x))for j in range(i+1,len(x)+1)]
    out=[];count=0
    for pre in I.product(*(cuts(x[0])for x in rr)):
      if len({(x[0],x[2])for x in pre})!=1:continue
      for mid in I.product(*(cuts(x[1])for x in rr)):
       if len({(x[0],x[2])for x in mid})!=1:continue
       for swap in (True,False):
        for chosen in I.product(*frozen):
            count+=1
            qrows=[];trows=[]
            for a,b,(mask,op) in zip(pre,mid,chosen):
                q,t=(b[1],a[1])if swap else(a[1],b[1]);qrows.append((q,op));trows.append((t,mask))
            if any(k==l and x!=y for k,x in qrows for l,y in qrows):continue
            if any(k==l and x!=y for k,x in trows for l,y in trows):continue
            out.append(dict(shape=(pre[0][0],pre[0][2],mid[0][0],mid[0][2],rr[0][2],swap),q=dict(qrows),t=dict(trows),source_raw_candidates=chosen))
    return out,count
def model_wire(m):
    return {**m,'q':sorted(m['q'].items()),'t':sorted(m['t'].items())}
def ask(ms,raw,aliases,w):
    if not w or len(w)>4 or not any(x&8 for x in w):return None
    ds=[decode(m,raw,aliases) for m in ms]
    if not ds or any(x is None for x in ds):return None
    ans={predict((d[3],d[2]),w)for d in ds}
    return next(iter(ans)) if len(ans)==1 else None
def main():
    frozen=[];prior=[]
    for raw in BASE:
        alive,h=active(raw,CANDS,lambda c:c);assert alive
        frozen.append(alive);prior.append({'raw':raw,'active_labels':len(h),'survivors':len(alive),'digest':digest([alive,h])})
    models,total=models_from_history(frozen);assert models
    oracle_models,oracle_total=independent_structural_oracle(frozen)
    assert oracle_total==total and sorted(encode(model_wire(m))for m in models)==sorted(encode(model_wire(m))for m in oracle_models)
    # Fresh quantifier phrase from raw text only. Existing factor invariants fixed.
    # Enumerate ALL models and every candidate value for unseen q; no new t here.
    hypotheses=[]
    for i,m in enumerate(models):
        d=decode(m,EXT[0],DEV,True);assert d is not None and d[2] is None
        for op in OPS:hypotheses.append((i,op))
    alive,history=active(EXT[0],hypotheses,lambda h:(decode(models[h[0]],EXT[0],DEV,True)[3],h[1]))
    extended=[]
    for i,op in alive:
        m=models[i];q=decode(m,EXT[0],DEV,True)[0]
        extended.append({**m,'q':{**m['q'],q:op}})
    assert extended and ask(extended,EXT[0],DEV,(13,)) is False
    assert {label for _,label,*_ in history}=={False,True}
    freeze=digest([list(map(model_wire,extended)),history]);report={'schema':'a9y-authored-composition-feasibility-v1','simulator_only':True,'actual_store':False,'independent_human_test':False,'prior':prior,'structural_model_product':total,'structural_models_retained':len(models),'independent_structural_inventory_exact':True,'training_pool_sha256':digest(TRAIN),'heldout_pool_sha256':digest(TEST),'new_factor_raw_candidates':len(hypotheses),'new_factor_active_labels':len(history),'extended_models_retained':len(extended),'acquired_model_freeze':freeze,'heldout_frames':[]}
    actual_sample=[]
    for i,raw in enumerate(HOLD):
        rows=[(w,teacher(raw,w),ask(extended,raw,NEW,w))for w in TEST]
        assert all(y==z for w,y,z in rows)
        # Freeze sample rule independent of prediction: first/last of each polarity.
        # No expected answer/ordinal supplied to runtime; only scene + raw.
        ids=[]
        for b in (False,True):
            bidx=[j for j,(_,y,_)in enumerate(rows)if y is b];assert len(bidx)>=2
            ids += [bidx[0], bidx[-1]]
        actual_sample += [(i,j)for j in sorted(ids)]
        report['heldout_frames'].append({'raw':raw,'denominator':len(rows),'answered':sum(z is not None for w,y,z in rows),'correct':sum(y==z for w,y,z in rows),'digest':digest(rows),'positive':sum(y for w,y,z in rows),'negative':sum(not y for w,y,z in rows)})
    assert len(set(actual_sample))==20
    # Actual sample design commits indices before actual Store exposure, not output selection.
    report['grounded_sample_design']={'selection_rule':'first and last teacher-true and teacher-false signatures per frozen frame in size4 ordered pool','count':len(actual_sample),'per_polarity':10,'indices':actual_sample,'digest':digest(actual_sample)}
    # Unknown factor, ambiguous alias, extra alias, reordered words, empty restrictor.
    w=(13,9,10,8)
    for raw,alias in [(HOLD[0].replace('each','most'),NEW),(HOLD[0].replace('enter','walk'),NEW),(HOLD[0],NEW+(('north bay','P','ambiguous'),)),(HOLD[0].replace('north bay','unknown'),NEW),(HOLD[0].replace('Did each','each Did'),NEW),(HOLD[0].replace('north bay','north bay south bay'),NEW)]:
        assert ask(extended,raw,alias,w)is None
    assert ask(extended,HOLD[0],NEW,(1,1))is None
    assert ask(extended,HOLD[0],NEW,(13,)*5)is None
    # Deliberate competing factor hypotheses on a valid raw query: never select one.
    d=decode(extended[0],HOLD[0],NEW);assert d
    q=d[0];counter={**extended[0],'q':{**extended[0]['q'],q:2}}
    ambiguous=extended+[counter]
    assert any(ask(extended,HOLD[0],NEW,w)is not None and ask(ambiguous,HOLD[0],NEW,w)is None for w in TEST)
    report['authored_refusal_controls']=9
    print(json.dumps(report,indent=2,sort_keys=True))
if __name__=='__main__':main()
