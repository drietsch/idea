"""Prospective independent finite reference; no Store, corpus, or actual learner calls."""
from itertools import product, combinations, permutations
from hashlib import sha256
import json
from dataclasses import dataclass

IDS=('i0','i1','i2')
# These are teacher-only surface vocabulary; never passed as learner alias map.
WORDS=('Néva','Oren','Tali')
TRUE_ALIAS=dict(zip(WORDS,('i2','i0','i1')))
PAIR_TRAIN=((0,1),(1,2),(2,0),(1,1))
PAIR_HELD=tuple(p for p in product(range(3),repeat=2) if p not in PAIR_TRAIN)
# Registry has no lexical names. Both programs of the event concept are legal candidates.
PROGRAMS=tuple((c,kind,p) for c,kind in [('r0','direct'),('r1','direct'),('e0','same'),('e0','pooled')] for p in permutations(range(2)))

def raw(f,p):
    a,b=(WORDS[i] for i in p)
    return (f'{a} follows {b}.',f'{a} is escorted by {b}.',f'{a} is followed by {b}.')[f]

def tokenize(s):
    # Exact current chart punctuation behavior for this deliberately narrow fixture slice.
    out=[]; start=None; b=0
    for ch in s:
        w=len(ch.encode())
        if ch.isspace() or ch in '.?!,;:()[]\"“”…':
            if start is not None: out.append((s.encode()[start:b].decode(),start,b)); start=None
            if not ch.isspace(): out.append((ch,b,b+w))
        elif start is None: start=b
        b+=w
    if start is not None: out.append((s.encode()[start:b].decode(),start,b))
    return out

def tokens(s): return tuple(x[0] for x in tokenize(s))

def discover(raws):
    # Enumerate every 2-position cut in the source token sequence; retain all rejections.
    ts=tuple(map(tokens,raws)); first=ts[0]; inventory=[]
    for pos in combinations(range(len(first)),2):
        pattern=tuple(None if i in pos else w for i,w in enumerate(first))
        rejects=[]
        if any(not first[i][0].isalpha() for i in pos): rejects.append('slot_not_word')
        if len(set(pos))==len(first): rejects.append('missing_scaffold')
        for j,row in enumerate(ts):
            if len(row)!=len(first) or any(row[i]!=w for i,w in enumerate(pattern) if w is not None): rejects.append(f'not_full_family_cover:{j}')
            elif any(not row[i][0].isalpha() for i in pos): rejects.append(f'slot_not_word:{j}')
        inventory.append((pos,pattern,tuple(rejects)))
    return inventory

def parse(pattern,s):
    t=tokens(s)
    if len(t)!=len(pattern) or any(x is not None and x!=y for x,y in zip(pattern,t)): return None
    a=tuple(y for x,y in zip(pattern,t) if x is None)
    return a if all(x[0].isalpha() for x in a) else None

def h(*parts): return int(sha256('|'.join(map(str,parts)).encode()).hexdigest()[:8],16)

def scene(split,i):
    # Explicit complete Boolean relation cells and event-role witnesses; no learning labels in scene.
    direct={(c,a,b):h(split,i,c,a,b)%2==0 for c in ('r0','r1') for a,b in product(IDS,repeat=2)}
    ev={(event,pos,a):h(split,i,event,pos,a)%3==0 for event in ('e1','e2') for pos in (0,1) for a in IDS}
    return direct,ev

def predict(model,slots,world):
    c,k,p=model; a,b=tuple(slots[i] for i in p); d,e=world
    if k=='direct': return d[c,a,b]
    left={v for v in ('e1','e2') if e[v,0,a]}; right={v for v in ('e1','e2') if e[v,1,b]}
    return bool(left&right) if k=='same' else bool(left and right)

def teacher(f,p,world):
    # Explicit authored intention independent from learner model tuple/index and parse.
    a,b=(TRUE_ALIAS[WORDS[x]] for x in p); d,e=world
    if f==0: return d['r1',b,a]
    if f==2: return d['r1',a,b]
    return any(e[event,0,a] and e[event,1,b] for event in ('e1','e2'))

@dataclass(frozen=True)
class Hypothesis:
    frames:tuple
    aliases:tuple
    models:tuple

def build(families):
    inv=tuple(discover(x) for x in families)
    covers=tuple(tuple(r[1] for r in i if not r[2]) for i in inv)
    assert all(covers)
    models=[]
    for frames in product(*covers):
        used=sorted({w for frame,ss in zip(frames,families) for s in ss for w in parse(frame,s)})
        for ids in product(IDS,repeat=len(used)): # no injectivity assumption
            for programs in product(PROGRAMS,repeat=len(frames)):
                models.append(Hypothesis(frames,tuple(zip(used,ids)),programs))
    return inv,models

def prediction(h,f,s,world):
    slots=parse(h.frames[f],s)
    alias=dict(h.aliases)
    if slots is None or any(x not in alias for x in slots): return None
    return predict(h.models[f],tuple(alias[x] for x in slots),world)

def raw_query(h,s,world):
    # No family ID at query time: enumerate every compatible complete pattern.
    return tuple(prediction(h,f,s,world) for f,frame in enumerate(h.frames) if parse(frame,s) is not None)

def consensus(models,alive,s,world):
    rows=tuple(v for i in alive for v in raw_query(models[i],s,world))
    # A model with no applicable pattern is an unresolved interpretation, not a vote.
    if any(not raw_query(models[i],s,world) for i in alive): return None
    return rows[0] if rows and rows[0] is not None and all(x==rows[0] for x in rows) else None

def choose(vs,alive,labels):
    classes={vs[i] for i in alive}; best=(0,None)
    for j in range(len(vs[0])):
        if j in labels: continue
        score=min(sum(v[j] is True for v in classes),sum(v[j] is False for v in classes))
        if score>best[0]: best=score,j
    if best[1] is not None: return best[1]
    for wanted in (False,True):
        if wanted not in labels.values():
            for j in range(len(vs[0])):
                if j not in labels and classes and all(v[j] is wanted for v in classes): return j
    return None

def replay(vs,history):
    effective={}
    alive=list(range(len(vs)))
    for i,entry in enumerate(history):
        j,label,prior=entry
        if j in effective: assert prior==effective[j][0]
        else: assert prior is None and j==choose(vs,alive,{k:v[1] for k,v in effective.items()})
        effective[j]=(i,label)
        alive=[k for k,v in enumerate(vs) if all(b is None or v[t] is None or v[t]==b for t,(_,b) in effective.items())]
        if not alive: break
    labels={k:v[1] for k,v in effective.items()}
    classes={vs[i] for i in alive}
    nxt=choose(vs,alive,labels) if alive else None
    ready=bool(alive and nxt is None and len(classes)==1 and None not in next(iter(classes)) and {False,True}<=set(labels.values()))
    return alive,nxt,ready

def gate():
    families=tuple(tuple(raw(f,p) for p in PAIR_TRAIN) for f in (0,1))
    inv,models=build(families)
    pool=tuple((f,p,raw(f,p),scene('train',w)) for f,p,w in product(range(2),PAIR_TRAIN,range(8)))
    vs=[tuple(prediction(h,f,s,w) for f,p,s,w in pool) for h in models]
    history=[]
    while True:
        alive,j,ready=replay(vs,history)
        if j is None: break
        f,p,s,w=pool[j]; history.append((j,teacher(f,p,w),None))
    assert ready and alive
    held=[]
    for f,p,w in product(range(2),PAIR_HELD,range(12)):
        s=raw(f,p); world=scene('held',w); expected=teacher(f,p,world)
        answer=consensus(models,alive,s,world)
        # Fair fixed-order: give true entity aliases+correct concept/program for FREE, but map surface slots 0,1.
        a,b=(TRUE_ALIAS[WORDS[x]] for x in p)
        fixed=predict(('r1','direct',(0,1)) if f==0 else ('e0','same',(0,1)),(a,b),world)
        # Literal retrieval never saw held sentence (even unlabeled), and never uses held world ID.
        assert s not in set(sum(families,()))
        held.append((f,p,w,expected,answer,fixed))
    assert all(x[3]==x[4] for x in held), 'authored prospective fixture does not distinguish all models'
    assert sum(x[3]!=x[5] for x in held)>0
    # Missing lexical binding and unseen scaffold cannot be answered.
    assert consensus(models,alive,'Zev follows Tali.',scene('held',0)) is None
    assert consensus(models,alive,'Néva definitely follows Tali.',scene('held',0)) is None
    # Deliberately reverse last measurement in a fresh branch; complete replay must change or block.
    j,label,_=history[-1]; revised=history+[(j,not label,len(history)-1)]
    changed=replay(vs,revised); assert changed != (alive,None,ready)
    # New scaffold extension: replay parent evidence, extend every surviving raw alias model,
    # all cuts and every raw role program. No given lexical/concept/role identity.
    raw_extension=tuple(raw(2,p) for p in PAIR_TRAIN)
    ext_cuts=discover(raw_extension)
    ext_models=[Hypothesis(h.frames+(pattern,),h.aliases,h.models+(prog,))
        for i in alive for h in [models[i]] for _,pattern,reject in ext_cuts if not reject for prog in PROGRAMS]
    epool=tuple((p,raw(2,p),scene('extension-train',w)) for p,w in product(PAIR_TRAIN,range(8)))
    evs=[tuple(prediction(h,2,s,w) for p,s,w in epool) for h in ext_models]
    eh=[]
    while True:
        ea,j,er=replay(evs,eh)
        if j is None: break
        p,s,w=epool[j]; eh.append((j,teacher(2,p,w),None))
    assert er and ea
    eheld=[]
    for p,w in product(PAIR_HELD,range(12)):
        world=scene('extension-held',w); expected=teacher(2,p,world)
        answer=consensus(ext_models,ea,raw(2,p),world)
        eheld.append((p,w,expected,expected==answer))
    assert all(x[3] for x in eheld)
    # No parent meanings changed; extension must be replayed after parent revisions.
    for i in ea:
        h=ext_models[i]
        assert any(h.frames[:2]==models[j].frames and h.models[:2]==models[j].models and h.aliases==models[j].aliases for j in alive)
    # UTF8 bytes, not char offset.
    assert tokenize('Néva follows Tali.')[0]==('Néva',0,5)
    return {'scope':'authored prospective finite reference; not actual IDEA or human English','raw_frame_cuts':len(inv[0])+len(inv[1]),'complete_cuts':sum(not r[2] for i in inv for r in i),'raw_hypotheses':len(models),'raw_behavior_table_sha256':sha256(json.dumps(vs,separators=(',',':')).encode()).hexdigest(),'active_prefix_survivors':[len(replay(vs,history[:j])[0]) for j in range(len(history)+1)],'pool_rows':len(pool),'survivors':alive,'active_measurement_indices':[x[0] for x in history],'both_labels':{False,True}=={x[1] for x in history},'holdout':len(held),'holdout_correct':sum(x[3]==x[4] for x in held),'literal_exact_retrieval_coverage':0,'oracle_lexicon_fixed_order_correct':sum(x[3]==x[5] for x in held),'heldout_outcome_digest':sha256(json.dumps(held,separators=(',',':')).encode()).hexdigest(),'extension_raw_hypotheses':len(ext_models),'extension_active_indices':[x[0] for x in eh],'extension_survivors':ea,'extension_heldout':len(eheld),'extension_heldout_correct':sum(x[3] for x in eheld),'extension_digest':sha256(json.dumps(eheld,separators=(',',':')).encode()).hexdigest(),'revision_changed':True,'missing_lexicon_refusal':True,'unseen_scaffold_refusal':True}

if __name__=='__main__': print(json.dumps(gate(),sort_keys=True,indent=2))
