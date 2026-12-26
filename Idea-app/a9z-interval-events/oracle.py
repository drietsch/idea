#!/usr/bin/env python3
"""Authored simulator feasibility, not actual Store, proof-linked or human evidence.
The learner sees only raw text, independent aliases, complete bounded signatures,
opaque program candidates and teacher booleans. Teacher semantic names stay separate.
"""
from itertools import product, combinations_with_replacement
from collections import defaultdict
from functools import lru_cache
import hashlib, json, re

# Opaque finite toy count programs, index=(r-1)(r+2)/2+n.
TABLES = tuple(tuple(fn(r,n) for r in range(1,5) for n in range(r+1)) for fn in (
 lambda r,n:n==r, lambda r,n:n>0, lambda r,n:n==0, lambda r,n:n==1,
 lambda r,n:n>=2, lambda r,n:2*n>r))
POINT_PROGRAMS=tuple(product(product((-1,0,1), repeat=3),range(len(TABLES))))
# Directed pair codes derive from measured sites, not the English vocabulary.
INTERVAL_PROGRAMS=tuple((a,) for a in range(2))+tuple(product(range(2),repeat=2))
TRAIN_ALIASES=(('moss token','C','sample-class'),('yard','P','sample-site'),('window','I',(0,3)))
HOLD_ALIASES=(('silver tile','C','unseen-class'),('north bay','P','unseen-site'),('watch','I',(0,4)))
BASE=("Did each moss token return to the yard?","Did any moss token enter the yard?",
      "Did any moss token leave the yard?","Did no moss token return to the yard?")
NEW="Did any moss token leave and return to the yard during the window?"
HOLD=("Did each silver tile leave and return to the north bay during the watch?",
      "Did any silver tile leave and return to the north bay during the watch?",
      "Did no silver tile leave and return to the north bay during the watch?")

def encode(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()
def sha(x):return hashlib.sha256(encode(x)).hexdigest()
def pool(length,counts):
    m=1<<length
    for n in counts:
        for w in combinations_with_replacement(range(m*2),n):
            if any(x&m for x in w):yield w

def count_table(op,r,known_true,unknown=0):
    if not 1<=r<=4 or not 0<=known_true<=known_true+unknown<=r:return None
    outcomes={TABLES[op][(r-1)*(r+2)//2+n]for n in range(known_true,known_true+unknown+1)}
    return next(iter(outcomes)) if len(outcomes)==1 else None

def point_predict(c,w):
    mask,op=c;r=[x for x in w if x&8]
    n=sum(all(v==0 or bool(x&(1<<i))==(v==1) for i,v in enumerate(mask)) for x in r)
    return count_table(op,len(r),n)

def point_teacher(raw,w):
    vals=[tuple(bool(x&b)for b in (1,2,4))for x in w if x&8]
    if not vals:return None
    if raw==BASE[0]:return all(a and not b and c for a,b,c in vals)
    if raw==BASE[1]:return any(not b and c for a,b,c in vals)
    if raw==BASE[2]:return any(b and not c for a,b,c in vals)
    if raw==BASE[3]:return not any(a and not b and c for a,b,c in vals)
    return None

def active(hypotheses,worlds,predict,judge):
    vectors=[tuple(predict(h,w)for w in worlds)for h in hypotheses]
    assert all(isinstance(v,bool)for row in vectors for v in row)
    alive=list(range(len(vectors)));seen=set();history=[]
    for _ in range(64):
        groups={vectors[i]for i in alive}
        if len(groups)<2:break
        scores=[]
        for i in range(len(worlds)):
            if i in seen:continue
            p=sum(v[i]for v in groups);score=min(p,len(groups)-p)
            if score:scores.append((-score,i))
        if not scores:break
        _,i=min(scores);label=judge(worlds[i]);assert label in (True,False,None)
        seen.add(i);before=len(alive)
        alive=[j for j in alive if label is None or vectors[j][i]==label]
        history.append((i,label,before,len(alive),len(groups)))
        if not alive:break
    assert alive and len({vectors[j]for j in alive})==1
    assert {label for _,label,*_ in history}=={True,False}
    # Independently recompute from raw candidate vectors by prefix restrictions.
    for k,(i,label,before,after,classes) in enumerate(history):
        prior=history[:k];survivors=[j for j,row in enumerate(vectors)if all(y is None or row[x]==y for x,y,*_ in prior)]
        groups=set(vectors[j]for j in survivors);assert len(survivors)==before and len(groups)==classes
        used={x for x,*_ in prior};score=lambda x:min(sum(v[x]for v in groups),sum(not v[x]for v in groups))
        assert i==max((j for j in range(len(worlds))if j not in used),key=lambda j:(score(j),-j))
        assert sum(label is None or vectors[j][i]==label for j in survivors)==after
    return tuple(hypotheses[i]for i in alive),history

def tokens(raw):return tuple(re.findall(r'\w+|[^\w\s]',raw,flags=re.UNICODE))
def residual(raw,aliases,interval):
    ts=tokens(raw);hits=[]
    if not ts or len(ts)>16:return None
    for phrase,kind,identity in aliases:
        if kind=='I' and not interval:continue
        a=tokens(phrase)
        for i in range(len(ts)-len(a)+1):
            if ts[i:i+len(a)]==a:hits.append((i,i+len(a),kind,identity))
    kinds=('C','P','I')if interval else ('C','P')
    hits.sort(key=lambda h:(h[0],h[1],h[2]))
    if tuple(h[2]for h in hits)!=kinds or any(a[1]>b[0]for a,b in zip(hits,hits[1:])):return None
    c,p=hits[:2];tail=ts[p[1]:]
    if interval:
        i=hits[2]
        if ts[p[1]:i[0]]!=('during','the')or ts[i[1]:]!=('?',):return None
        tail=ts[i[1]:]
    return (ts[:c[0]], ts[c[1]:p[0]],tail), hits[-1][3] if interval else None

def cuts(regions):
    for p in range(min(map(len,regions))):
        for s in range(min(map(len,regions))-p):
            pre={r[:p]for r in regions};post={r[len(r)-s:]for r in regions}
            if len(pre)==len(post)==1:yield next(iter(pre)),next(iter(post))

def middle(region,p,s):
    if len(region)<=len(p)+len(s)or region[:len(p)]!=p or region[len(region)-len(s):]!=s:return None
    return region[len(p):len(region)-len(s) if s else len(region)]

def split(model,raw,aliases,interval):
    r=residual(raw,aliases,interval)
    if r is None:return None
    regions,endpoint=r
    p0,s0,p1,s1,tail,swapped=model['shape']
    if regions[2]!=tail:return None
    x=middle(regions[0],p0,s0);y=middle(regions[1],p1,s1)
    if x is None or y is None:return None
    q,t=(y,x)if swapped else(x,y)
    return q,t,endpoint

def prior():
    worlds=tuple(pool(3,(1,2,3)));frozen=[];history=[]
    for raw in BASE:
        live,rows=active(POINT_PROGRAMS,worlds,point_predict,lambda w:point_teacher(raw,w))
        frozen.append(live);history.append(dict(raw=raw,labels=len(rows),surviving_raw=len(live),digest=sha((live,rows))))
    frames=[residual(raw,TRAIN_ALIASES,False)[0]for raw in BASE];all_models=[];total=0
    for p0,s0 in cuts([f[0]for f in frames]):
      for p1,s1 in cuts([f[1]for f in frames]):
        for swap in (False,True):
          for chosen in product(*frozen):
            total+=1;m=dict(shape=(p0,s0,p1,s1,frames[0][2],swap),q={},t={})
            ok=True
            for raw,(mask,op) in zip(BASE,chosen):
                q,t,_=split(m,raw,TRAIN_ALIASES,False)
                if(q in m['q']and m['q'][q]!=op)or(t in m['t']and m['t'][t]!=mask):ok=False;break
                m['q'][q]=op;m['t'][t]=mask
            if ok:all_models.append(m)
    assert all_models
    return all_models,total,history

def checked_membership(objects, observed):
    """Complete typed class cells required; no missing -> false conversion."""
    if not 1<=len(objects)<=4 or len(set(objects))!=len(objects):return None
    if len(observed)!=len(objects) or len(dict(observed))!=len(observed):return None
    d=dict(observed)
    if set(d)!=set(objects)or any(type(value)is not bool for value in d.values()):return None
    return tuple(o for o in objects if d[o])

def trace(x,length):return tuple(bool(x&(1<<t))for t in range(length))
def transitions(states):return tuple((t,int(states[t]))for t in range(1,len(states))if states[t]!=states[t-1])

def exact_fixture(states,a,b):
    return dict(domain=(0,len(states)-1),interval=(a,b),samples=tuple(enumerate(states)),
                witnesses=transitions(states),coverage=dict(interval=(a,b),start=states[a],end=states[b],
                   witness_ids=tuple(t for t,_ in transitions(states)if a<t<=b),source='instrument'),source='instrument')

def checked_observation(obs):
    """Returns a verified directed witness list and exact covered flag, or None.
    This pure fixture uses a DP completion check, not real A8 record verification.
    """
    lo,hi=obs['domain'];a,b=obs['interval'];ss=obs['samples'];ws=obs['witnesses'];src=obs['source']
    if not (0<=lo<=a<b<=hi<=20)or not src or len(ws)>32:return None
    if len(dict(ss))!=len(ss)or len(dict(ws))!=len(ws):return None
    if any(not lo<=t<=hi or type(v) is not bool for t,v in ss):return None
    if any(not lo<t<=hi or type(v) is not int or v not in(0,1)for t,v in ws):return None
    samples=dict(ss);wit=dict(ws);cov=obs['coverage'];covered=False
    if cov is not None:
        if cov['source']!=src or cov['interval']!=(a,b)or type(cov['start'])is not bool or type(cov['end'])is not bool:return None
        if samples.get(a) is not cov['start']or samples.get(b)is not cov['end']:return None
        ids=tuple(t for t,_ in sorted(ws)if a<t<=b)
        if cov['witness_ids']!=ids:return None
        covered=True
    # Existence of completion respecting observed samples and transitions.
    states={False,True}if lo not in samples else {samples[lo]}
    for t in range(lo+1,hi+1):
        nexts=set()
        for old in states:
            for new in (False,True):
                if t in samples and samples[t]!=new:continue
                if t in wit and (old==new or int(new)!=wit[t]):continue
                if covered and a<t<=b and t not in wit and old!=new:continue
                nexts.add(new)
        states=nexts
        if not states:return None
    return tuple(v for t,v in sorted(ws) if a<t<=b),covered

def interval_pred(program,verified):
    if verified is None:return None
    witnesses,complete=verified;j=0
    for v in witnesses:
        if v==program[j]:
            j+=1
            if j==len(program):return True
    return False if complete else None

def independent_pred(program,states,a,b):
    """Alternative full trace evaluator, for independent candidate audit only."""
    d=[int(states[t])for t in range(a+1,b+1) if states[t-1]!=states[t]]
    if len(program)==1:return program[0]in d
    return any(d[i]==program[0] and d[j]==program[1]for i in range(len(d))for j in range(i+1,len(d)))

@lru_cache(maxsize=256)
def authored_person_truth(x,length,a,b):
    s=trace(x,length)
    # A resident exits and is later again present as a result of a transition.
    return any(s[i-1] and not s[i] and not s[j-1] and s[j]
               for i in range(a+1,b+1)for j in range(i+1,b+1))

def independent_interval_teacher(raw,w,length,a,b):
    """No learner operator ID, segmentation or program argument. Explicit truth."""
    m=1<<length;values=[authored_person_truth(x,length,a,b)for x in w if x&m]
    if not values:return None
    if raw==NEW or raw==HOLD[1]:return any(values)
    if raw==HOLD[0]:return all(values)
    if raw==HOLD[2]:return not any(values)
    return None

def observations_for_pool(length,a,b):
    m=1<<length;out={}
    for x in range(m):
        s=trace(x,length);verified=checked_observation(exact_fixture(s,a,b))
        assert verified is not None
        out[x]=tuple(interval_pred(p,verified)for p in INTERVAL_PROGRAMS)
        assert out[x]==tuple(independent_pred(p,s,a,b)for p in INTERVAL_PROGRAMS)
    return out

def interval_predict(w,op,program_index,length,verified):
    r=[x for x in w if x&(1<<length)]
    if not r or len(w)>4:return None
    vals=[verified[x&((1<<length)-1)][program_index]for x in r]
    return count_table(op,len(r),sum(v is True for v in vals),sum(v is None for v in vals))

def wire(m):return dict(shape=m['shape'],q=sorted(m['q'].items()),t=sorted(m['t'].items()))
def main():
    models,structural_total,hist=prior();assert len(models)>0
    hypotheses=[]
    for i,m in enumerate(models):
        decoded=split(m,NEW,TRAIN_ALIASES,True)
        assert decoded is not None
        q,t,endpoint=decoded;assert q in m['q'] and t not in m['t'] and endpoint==(0,3)
        for p in range(len(INTERVAL_PROGRAMS)):hypotheses.append((i,m['q'][q],p,t))
    worlds=tuple(pool(4,(1,2,3)));train=observations_for_pool(4,0,3)
    alive,history=active(hypotheses,worlds,lambda h,w:interval_predict(w,h[1],h[2],4,train),lambda w:independent_interval_teacher(NEW,w,4,0,3))
    # Distinct raw models survive even when executable table is equivalent.
    assert len({h[0]for h in alive})==len(models)
    report=dict(schema='a9z-interval-authored-feasibility-v1',actual_store=False,independent_human_test=False,simulator_only=True,
                prior=hist,structural_product=structural_total,structural_survivors=len(models),
                interval_candidates=len(hypotheses),interval_programs=len(INTERVAL_PROGRAMS),interval_raw_survivors=len(alive),
                active_measurements=len(history),training_denominator=len(worlds),training_pool_digest=sha(worlds),
                active_history_digest=sha(history),model_digest=sha(([wire(m)for m in models],alive)),heldout=[])
    # Fixed disjoint cardinality/horizon, plus alternate endpoint window.
    # Full pool is streamed once, no prediction-dependent selection.
    for a,b in ((0,4),(1,3)):
      va=observations_for_pool(5,a,b);aliases=HOLD_ALIASES[:2]+(('watch','I',(a,b)),)
      combinations=[]
      for raw in HOLD:
        pairs=[]
        for i,_,p,t in alive:
            dec=split(models[i],raw,aliases,True);assert dec is not None
            q,t_now,end=dec;assert t==t_now and q in models[i]['q'] and end==(a,b)
            pairs.append((models[i]['q'][q],p))
        combinations.append(tuple(sorted(set(pairs))))
      digests=[hashlib.sha256()for _ in HOLD];rows=[[0,0,0,0]for _ in HOLD];samples=[defaultdict(list)for _ in HOLD]
      for idx,w in enumerate(pool(5,(4,))):
        # For runtime, use exact acquired table/program IDs; independent teacher
        # does not receive model identity. Same set of raw interpretations audited above.
        for j,(raw,pairs)in enumerate(zip(HOLD,combinations)):
            got={interval_predict(w,op,p,5,va)for op,p in pairs};z=next(iter(got))if len(got)==1 else None
            y=independent_interval_teacher(raw,w,5,a,b)
            rows[j][0]+=1;rows[j][1]+=z is not None;rows[j][2]+=z==y;rows[j][3]+=y is True
            digests[j].update(encode((w,y,z))+b'\n')
            k=str(y);idxs=samples[j][k]
            if len(idxs)<2:idxs.append(idx)
            else:idxs[-1]=idx
      for j,raw in enumerate(HOLD):
        total,answered,correct,positive=rows[j];assert total==answered==correct and positive and positive<total
        assert all(len(v)==2 for v in samples[j].values())
        report['heldout'].append(dict(raw=raw,interval=[a,b],denominator=total,answered=answered,correct=correct,
            positive=positive,negative=total-positive,digest=digests[j].hexdigest(),sample_indices=dict(samples[j])))
    report['controls']=controls(alive,models)
    print(json.dumps(report,indent=2,sort_keys=True,ensure_ascii=False))

def controls(alive,models):
    programs={INTERVAL_PROGRAMS[p]for _,_,p,_ in alive};assert len(programs)==1
    p=next(iter(programs));controls={}
    def check(name,got,want):
        assert got is want, (name,got,want);controls[name]=got
    def evaluate(o):return interval_pred(p,checked_observation(o))
    base=dict(domain=(0,20),interval=(10,20),samples=((0,True),(10,True),(20,True)),witnesses=(),coverage=None,source='instrument')
    stay=base.copy();excursion=base.copy()
    check('identical_samples_stay_unknown',evaluate(stay),None);check('identical_samples_excursion_unknown',evaluate(excursion),None)
    excursion['witnesses']=((12,0),(17,1));check('positive_partial_two_witnesses',evaluate(excursion),True)
    cov=dict(interval=(10,20),start=True,end=True,witness_ids=(),source='instrument')
    check('complete_empty_log_negative',evaluate(dict(base,coverage=cov)),False)
    check('missing_coverage_unknown',evaluate(base),None)
    check('complete_excursion_positive',evaluate(dict(excursion,coverage=dict(cov,witness_ids=(12,17)))),True)
    check('certificate_omits_witness_refuses',evaluate(dict(excursion,coverage=cov)),None)
    check('certificate_source_mismatch_refuses',evaluate(dict(base,coverage=dict(cov,source='other'))),None)
    check('certificate_wrong_endpoints_refuses',evaluate(dict(base,coverage=dict(cov,interval=(0,20)))),None)
    check('duplicate_witness_refuses',evaluate(dict(excursion,witnesses=((12,0),(12,0),(17,1)))),None)
    check('contradictory_sample_refuses',evaluate(dict(excursion,samples=base['samples']+((12,True),))),None)
    check('one_witness_only_unknown',evaluate(dict(base,witnesses=((12,0),))),None)
    # At t=10 a leave is outside, at t=20 entry is included; cannot claim ordered pair.
    left_excluded=dict(base,samples=((0,True),(10,False),(20,True)),witnesses=((10,0),(20,1)),
      coverage=dict(cov,start=False,witness_ids=(20,)))
    check('left_endpoint_excluded_right_included',evaluate(left_excluded),False)
    right_included=dict(base,witnesses=((12,0),(20,1)),coverage=dict(cov,witness_ids=(12,20)))
    check('right_endpoint_completes_pair',evaluate(right_included),True)
    # Same excursion immediately outside interval with explicit inside coverage.
    outside=dict(base,domain=(0,20),interval=(17,20),samples=((0,True),(17,True),(20,True)),
      witnesses=((12,0),(17,1)),coverage=dict(cov,interval=(17,20),witness_ids=()))
    check('outside_excursion_not_inside',evaluate(outside),False)
    check('invalid_domain_bound_refuses',evaluate(dict(base,domain=(0,100))),None)
    check('wrong_alias_refuses',residual(NEW.replace('window','unknown'),TRAIN_ALIASES,True),None)
    check('ambiguous_interval_alias_refuses',residual(NEW,TRAIN_ALIASES+(('window','I',(1,3)),),True),None)
    check('extra_time_alias_refuses',residual(NEW.replace('window','window window'),TRAIN_ALIASES,True),None)
    check('unmatched_punctuation_refuses',residual(NEW.replace('?','!'),TRAIN_ALIASES,True),None)
    # Verify aggregate partial inference through the acquired raw Q table.
    ops={}
    for j,raw in enumerate(HOLD):
      for i,m in enumerate(models):
        q,t,_=split(m,raw,HOLD_ALIASES,True);ops.setdefault(j,set()).add(m['q'][q])
    def combined(j,r,n,u):
        a={count_table(o,r,n,u)for o in ops[j]};return next(iter(a))if len(a)==1 else None
    check('partial_unknown_each',combined(0,2,1,1),None)
    check('partial_positive_any',combined(1,2,1,1),True)
    check('partial_witness_refutes_no',combined(2,2,1,1),False)
    check('partial_absence_does_not_establish_no',combined(2,2,0,1),None)
    check('complete_negative_establishes_no',combined(2,2,0,0),True)
    check('empty_restrictor_refuses',combined(1,0,0,0),None)
    check('missing_member_cell_refuses',checked_membership(('m1','m2'),(('m1',True),)),None)
    check('conflicting_member_cell_refuses',checked_membership(('m1','m2'),(('m1',True),('m1',False))),None)
    assert checked_membership(('m1','m2'),(('m1',True),('m2',False)))==('m1',)
    controls['explicit_nonmember_valid']=True
    # A genuine disagreement among plausible programs cannot become a label.
    v=checked_observation(exact_fixture((True,False,True,True),0,3))
    alternatives={interval_pred(p,v), interval_pred((1,0),v)}
    check('competing_programs_refuse',next(iter(alternatives))if len(alternatives)==1 else None,None)
    return controls

if __name__=='__main__':main()
