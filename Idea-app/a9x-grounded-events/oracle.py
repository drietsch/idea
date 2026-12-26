#!/usr/bin/env python3
"""Authored bounded mechanics oracle. No corpus, Store, gold syntax, or human label."""
import itertools as I
from collections import defaultdict
import hashlib,json,re
from pathlib import Path
CANDS=tuple(I.product(I.product((-1,0,1),repeat=3),range(6)))
def world_pool(sizes):
    return [w for n in sizes for w in I.combinations_with_replacement(range(16),n) if any(x&8 for x in w)]
def predict(c,w):
    mask,op=c
    r=[x for x in w if x&8]
    n=sum(all(v==0 or bool(x&(1<<i))==(v==1) for i,v in enumerate(mask)) for x in r)
    return (n==len(r),n>0,n==0,n==1,n>=2,2*n>len(r))[op]
# Independent statement truth via a different explicit scene representation.
# Text chooses teacher condition only here, never a learner candidate seed.
def teacher(frame,w):
    rows=[tuple(bool(x&b) for b in (8,1,2,4)) for x in w]
    people=[(old,mid,last) for member,old,mid,last in rows if member]
    if not people:return None
    if frame==0:
        for old,mid,last in people:
            if not old or mid or not last:return False
        return True
    if frame==1:
        return any(last and not mid for old,mid,last in people)
    if frame==2:
        return any(mid and not last for old,mid,last in people)
    raise ValueError("unspecified teacher")
FRAMES=[
    "Did each moss token return to the yard?",
    "Did any moss token enter the yard?",
    "Did any moss token leave the yard?",
]
def tokenize(s):
    # Entire residual token sequence participates, including punctuation/case.
    return tuple(re.findall(r"\w+|[^\w\s]",s,flags=re.UNICODE))
def bindings(raw,aliases):
    toks=tokenize(raw)
    hits=[]
    for phrase,kind,identity in aliases:
        a=tokenize(phrase)
        for i in range(len(toks)-len(a)+1):
            if toks[i:i+len(a)]==a:hits.append((i,i+len(a),kind,identity))
    out=set()
    for a,b in I.product(hits,hits):
        if a[2]!="class" or b[2]!="place" or not(a[1]<=b[0] or b[1]<=a[0]):continue
        pos={x[0]:x for x in (a,b)}
        i=0;frame=[]
        while i<len(toks):
            if i in pos:
                x=pos[i];frame.append("<"+x[2]+">");i=x[1]
            else:frame.append(toks[i]);i+=1
        out.add((tuple(frame),a[3],b[3],(a[0],a[1]),(b[0],b[1])))
    return sorted(out)
TRAIN=world_pool(range(1,4))
TEST=world_pool([4])
assert set(TRAIN).isdisjoint(TEST)
V={c:tuple(predict(c,w)for w in TRAIN)for c in CANDS}
def acquire(frame_id):
    alive=list(CANDS);seen=set();history=[]
    while len(history)<64:
        groups=sorted(set(V[c]for c in alive))
        if len(groups)<2:break
        options=[]
        for i,w in enumerate(TRAIN):
            if i in seen:continue
            affirmative=sum(g[i]for g in groups)
            score=min(affirmative,len(groups)-affirmative)
            if score:options.append((-score,i))
        if not options:break
        _,i=min(options);answer=teacher(frame_id,TRAIN[i]);seen.add(i)
        before=len(alive);alive=[c for c in alive if V[c][i]==answer]
        history.append(dict(index=i,world=TRAIN[i],label=answer,raw_before=before,raw_after=len(alive),behavior_classes_before=len(groups)))
        assert alive
    return alive,history
def consensus(alive,w):
    if not w or len(w)>4 or not any(x&8 for x in w) or any(type(x)!=int or not 0<=x<16 for x in w):return None
    values={predict(c,w)for c in alive}
    return values.pop()if len(values)==1 else None
DEV_ALIASES=[("moss token","class","class-0"),("yard","place","site-0")]
TEST_ALIASES=[("silver tile","class","class-9"),("north bay","place","site-7")]
def encode(x):return json.dumps(x,sort_keys=True,separators=(",",":")).encode()
def main():
    report={"scope":"authored simulator mechanics only, not Store or human competence","raw_candidates_each":len(CANDS),"train_worlds_each":len(TRAIN),"test_worlds_each":len(TEST),"frames":[]}
    learned={}
    for i,raw in enumerate(FRAMES):
        b=bindings(raw,DEV_ALIASES);assert len(b)==1
        frame=b[0][0];assert frame not in learned
        alive,history=acquire(i);learned[frame]=alive
        # Freeze the candidate set before computing heldout targets.
        freeze=hashlib.sha256(encode(dict(frame=frame,alive=alive,history=history))).hexdigest()
        unseen=raw.replace("moss token","silver tile").replace("yard","north bay")
        bb=bindings(unseen,TEST_ALIASES);assert len(bb)==1 and bb[0][0]==frame
        correct=answer_count=0;checksum=[]
        for w in TEST:
            y=teacher(i,w);answer=consensus(alive,w)
            answer_count+=answer is not None
            correct+=answer==y
            checksum.append((w,y,answer))
        assert correct==len(TEST), (i,correct,alive)
        report["frames"].append(dict(frame=raw,active_labels=len(history),remaining_raw=len(alive),remaining_behavior_classes=len(set(V[c]for c in alive)),freeze=freeze,heldout_correct=correct,heldout_answered=answer_count,heldout_sha256=hashlib.sha256(encode(checksum)).hexdigest()))
    def ask(raw,aliases,w,valid_evidence=True):
        if not valid_evidence:return None
        b=bindings(raw,aliases)
        if len(b)!=1 or b[0][0]not in learned:return None
        return consensus(learned[b[0][0]],w)
    raw=FRAMES[0];w=(13,)
    assert ask(raw,DEV_ALIASES,w)==True
    assert ask(raw,DEV_ALIASES,(15,))==False
    assert ask(raw,DEV_ALIASES+[( "yard","place","another-site")],w)is None
    assert ask(raw.replace("yard","unknown site"),DEV_ALIASES,w)is None
    assert ask(raw.replace("return","reappear"),DEV_ALIASES,w)is None
    assert ask(raw.replace("each","not each"),DEV_ALIASES,w)is None
    assert ask(raw,DEV_ALIASES,(1,))is None # empty class
    assert ask(raw,DEV_ALIASES,(13,)*5)is None
    assert ask(raw,DEV_ALIASES,w,False)is None # no evidence; abstract control, actual A8 checks still needed
    # Deliberately unresolved program set; do not activate one representative.
    assert consensus([((1,-1,1),0),((0,0,0),0)],(15,))is None
    report["authored_controls_passed"]=10
    print(json.dumps(report,indent=2,sort_keys=True))
if __name__=="__main__":main()
