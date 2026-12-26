#!/usr/bin/env python3
"""Fresh authored synthetic G2 teacher/point instrument. No Store access.
Complete traces are authored, not human or real-world observations. Teacher
receives only raw frame and complete typed worlds; no learner AST/identity.
"""
import json, hashlib, itertools as it
from functools import lru_cache

X_IDS=tuple(f"seed-g2-x-{i}"for i in range(3));Y_ID="seed-g2-y";Z_ID="seed-g2-z"
BASE=("Did each amber disk return to the garden court?",
      "Did any amber disk enter the garden court?",
      "Did any amber disk leave the garden court?")
X_HOLD=tuple(x.replace("amber disk","ivory tile").replace("garden court","east hall")for x in BASE)
EXT="Did no amber disk return to the garden court?"
Y_HOLD=("Did each ivory tile enter the east hall?","Did each ivory tile leave the east hall?",
        "Did any ivory tile return to the east hall?","Did no ivory tile enter the east hall?",
        "Did no ivory tile leave the east hall?")
NEW="Did any amber disk leave and return to the garden court during the window?"
HOLD=tuple(f"Did {q} ivory tile leave and return to the east hall during the watch?"for q in ("each","any","no"))
TRAIN_WINDOW=(0,3);WINDOWS=((0,4),(1,3))
TRAIN=tuple(w for n in (1,2,3)for w in it.combinations_with_replacement(range(16),n)if any(x&8 for x in w))
TEST=tuple(w for w in it.combinations_with_replacement(range(16),4)if any(x&8 for x in w))
assert (len(TRAIN),len(TEST))==(804,3546) and set(TRAIN).isdisjoint(TEST)
Y_INDICES=((0,4,3531,3545),(0,2,3476,3545),(0,5,3540,3545),(0,4,3540,3545),(0,2,3510,3545))
Z_INDICES={
 ((0,4),0):((0,714119),(5,714105)),
 ((0,4),1):((0,714119),(5,714114)),
 ((0,4),2):((5,714114),(0,714119)),
 ((1,3),0):((0,714119),(10,714050)),
 ((1,3),1):((0,714119),(10,714084)),
 ((1,3),2):((10,714084),(0,714119))}
def canonical(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
def sha(v):return hashlib.sha256(canonical(v)).hexdigest()
digest=sha

def point_label(raw,w):
    if not 1<=len(w)<=4 or any(type(x)is not int or not 0<=x<16 for x in w):return None
    r=[tuple(bool(x&b)for b in (1,2,4))for x in w if x&8]
    if not r:return None
    returned=[a and not b and c for a,b,c in r]
    entered=[not b and c for a,b,c in r]
    left=[b and not c for a,b,c in r]
    d={**dict(zip(BASE,(all(returned),any(entered),any(left)))),
       **dict(zip(X_HOLD,(all(returned),any(entered),any(left)))),EXT:not any(returned),
       **dict(zip(Y_HOLD,(all(entered),all(left),any(returned),not any(entered),not any(left))))}
    return d.get(raw)

def point_scene(bits,identity,unseen=False):
    klass="seed-ivory-class"if unseen else "seed-amber-class"
    place="seed-east-site"if unseen else "seed-garden-site";other="seed-other-site"
    objects=[f"{identity}-o{i}"for i in range(len(bits))]
    m={"world":identity,"objects":objects,"classes":[klass],"places":[place,other],"times":["t0","t1","t2"],
       "aliases":[{"kind":"class","id":klass,"text":"ivory tile"if unseen else "amber disk"},
                  {"kind":"place","id":place,"text":"east hall"if unseen else "garden court"},
                  {"kind":"place","id":other,"text":"west hall"if unseen else "stone yard"}]}
    cells=[]
    def add(o,p,theme,t,v):
        cells.append({"event":{"world":identity,"predicate":p,"agent":o,"theme":theme,"time":t,"recipient":None},
                      "truth":"Positive"if v else "Negative","extent":"WitnessedOccurrence"if v else "FullNegativeCoverage"})
    for o,x in zip(objects,bits):
        add(o,"a9x-class-member",klass,"a9x-manifest",bool(x&8))
        for i,t in enumerate(m["times"]):
            v=bool(x&(1<<i));add(o,"a9x-occupancy",place,t,v);add(o,"a9x-occupancy",other,t,not v)
    return {"source":identity+"-instrument","attestation":"fresh authored synthetic runtime-seed scene; not externally authenticated sensor","manifest":m,"cells":cells}

def point_teacher(raw,m,cells):
    unseen=raw in X_HOLD+Y_HOLD
    if raw not in BASE+(EXT,)+X_HOLD+Y_HOLD:return None
    labels=("ivory tile","east hall")if unseen else("amber disk","garden court")
    aliases=[[a["id"]for a in m["aliases"]if a["kind"]==k and a["text"]==l]for k,l in zip(("class","place"),labels)]
    if any(len(x)!=1 for x in aliases)or len(m["places"])!=2 or len(m["times"])!=3:return None
    klass,place=(x[0]for x in aliases);other=next((x for x in m["places"]if x!=place),None)
    if other is None or klass not in m["classes"]:return None
    truth={}
    for c in cells:
        e=c["event"]
        if e["world"]!=m["world"]or e["recipient"]is not None:return None
        k=(e["agent"],e["predicate"],e["theme"],e["time"]); pair=(c["truth"],c["extent"])
        if k in truth or pair not in (("Positive","WitnessedOccurrence"),("Negative","FullNegativeCoverage")):return None
        truth[k]=pair[0]=="Positive"
    bits=[];expected=set()
    for o in m["objects"]:
        k=o,"a9x-class-member",klass,"a9x-manifest";expected.add(k)
        if k not in truth:return None
        x=8 if truth[k]else 0
        for i,t in enumerate(m["times"]):
            k1=o,"a9x-occupancy",place,t;k2=o,"a9x-occupancy",other,t;expected.update((k1,k2))
            if k1 not in truth or k2 not in truth or truth[k1]==truth[k2]:return None
            if truth[k1]:x|=1<<i
        bits.append(x)
    return point_label(raw,bits)if set(truth)==expected else None

def worlds(length,sizes):
    if (length,tuple(sizes))not in ((4,(1,2,3)),(5,(4,))):raise ValueError("outside frozen interval pool")
    m=1<<length
    for n in sizes:
        for w in it.combinations_with_replacement(range(2*m),n):
            if any(x&m for x in w):yield w
def trajectories(w,length):
    m=1<<length
    if not 1<=len(w)<=4 or any(type(x)is not int or not 0<=x<2*m for x in w):raise ValueError("invalid signature")
    return tuple({"member":bool(x&m),"states":tuple(bool(x&(1<<t))for t in range(length))}for x in w)
def excursion(s,a,b):
    # Independent ordered-pair existential, not learner greedy scan.
    if not 0<=a<b<len(s)or any(type(x)is not bool for x in s):raise ValueError("invalid trajectory")
    return any(s[i-1]and not s[i]and not s[j-1]and s[j]for i in range(a+1,b+1)for j in range(i+1,b+1))
def interval_teacher(raw,people,a,b):
    if raw not in (NEW,)+HOLD or not 1<=len(people)<=4 or any(type(p.get("member"))is not bool for p in people):return None
    r=[excursion(p["states"],a,b)for p in people if p["member"]]
    if not r:return None
    return all(r)if raw==HOLD[0]else(not any(r)if raw==HOLD[2]else any(r))
@lru_cache(maxsize=256)
def object_label(x,length,a,b):
    return excursion(tuple(bool(x&(1<<t))for t in range(length)),a,b)
def signature_label(raw,w,length,a,b):
    if raw not in (NEW,)+HOLD:return None
    m=1<<length;r=[object_label(x&(m-1),length,a,b)for x in w if x&m]
    if not r:return None
    return all(r)if raw==HOLD[0]else(not any(r)if raw==HOLD[2]else any(r))

def expected_tables(program_ids):
    raw={f"a9j:seed-sim-{i:02}":fn for i,fn in (
      (1,lambda r,n:n>1 and r-n>0),(3,lambda r,n:n==1),
      (4,lambda r,n:n>=2),(5,lambda r,n:n>r-n),(6,lambda r,n:n==r))}
    raw["a9l:"+program_ids["intersection-positive"]]=lambda r,n:n>0
    raw["a9l:"+program_ids["intersection-empty"]]=lambda r,n:n==0
    return {k:[fn(r,n)for r in range(1,5)for n in range(r+1)]for k,fn in raw.items()}

def pool_digest(pool):
    h=hashlib.sha256(b"[");n=0
    for w in pool:
        if n:h.update(b",")
        h.update(canonical(w));n+=1
    h.update(b"]");return n,h.hexdigest()

def denominator():
    # Complete independent authored signature truth populations, no learner
    # prediction or runtime authority. Freeze before any actual stage.
    ztrain=tuple(worlds(4,(1,2,3)));assert len(ztrain)==5576
    assert all(interval_teacher(NEW,trajectories(w,4),*TRAIN_WINDOW)==signature_label(NEW,w,4,*TRAIN_WINDOW)for w in ztrain)
    zcount,zsha=pool_digest(worlds(5,(4,)));assert zcount==714120
    groups=[]
    for a,b in WINDOWS:
        h=[hashlib.sha256()for _ in HOLD];pos=[0]*3
        idx=[{False:[],True:[]}for _ in HOLD];samples=[{}for _ in HOLD]
        needed=[set(Z_INDICES[(a,b),f][0]+Z_INDICES[(a,b),f][1])for f in range(3)]
        for j,w in enumerate(worlds(5,(4,))):
            for f,raw in enumerate(HOLD):
                y=signature_label(raw,w,5,a,b);assert type(y)is bool
                h[f].update(canonical((w,y,y))+b"\n");pos[f]+=y
                q=idx[f][y]
                if len(q)<2:q.append(j)
                else:q[-1]=j
                if j in needed[f]:samples[f][j]={"index":j,"world":w,"label":y}
        for f,raw in enumerate(HOLD):
            assert (tuple(idx[f][False]),tuple(idx[f][True]))==Z_INDICES[(a,b),f]
            groups.append({"interval":[a,b],"frame":f,"raw":raw,"denominator":zcount,
                           "expected_positive":pos[f],"expected_negative":zcount-pos[f],"teacher_expected_digest":h[f].hexdigest(),
                           "samples":[samples[f][j]for j in sorted(samples[f])]})
    return {"schema":"seed-g2-fresh-authored-denominator-v1","x_ids":X_IDS,"y_id":Y_ID,"z_id":Z_ID,
      "x_train":BASE,"x_hold":X_HOLD,"y_train":EXT,"y_hold":Y_HOLD,"z_train":NEW,"z_hold":HOLD,
      "point_train_count":len(TRAIN),"point_train_sha256":sha(TRAIN),"point_hold_count":len(TEST),"point_hold_sha256":sha(TEST),
      "x_fixed_indices":[0,len(TEST)//2,len(TEST)-1],"y_fixed_indices":Y_INDICES,
      "interval_train_count":len(ztrain),"interval_train_sha256":sha(ztrain),"interval_train_window":TRAIN_WINDOW,
      "heldout_pool_per_group":zcount,"heldout_pool_sha256":zsha,"interval_hold_groups":groups,
      "interval_total":zcount*len(groups),"synthetic_only":True,"human_semantics_acquired":False}
