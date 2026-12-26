#!/usr/bin/env python3
"""Frozen independent authored scene/teacher semantics; never imported by learner.
Outputs are simulation labels, not human or real-world truth. No new corpus.
"""
import itertools as I
import hashlib,json

FRAMES=("Did each moss token return to the yard?","Did any moss token enter the yard?","Did any moss token leave the yard?")
HELDOUT_FRAMES=tuple(x.replace('moss token','silver tile').replace('yard','north bay') for x in FRAMES)
TRAIN=tuple(w for n in (1,2,3) for w in I.combinations_with_replacement(range(16),n) if any(x&8 for x in w))
TEST=tuple(w for w in I.combinations_with_replacement(range(16),4) if any(x&8 for x in w))
assert len(TRAIN)==804 and len(TEST)==3546 and set(TRAIN).isdisjoint(TEST)

def canonical(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode('utf-8')
def digest(x):return hashlib.sha256(canonical(x)).hexdigest()

def teacher(raw,manifest,cells):
    """Independent truth via named class and place of complete observed scene.
    Raw text selects only teacher condition; caller must never convey AST/name.
    """
    if raw not in FRAMES+HELDOUT_FRAMES:return None
    frame=(FRAMES+HELDOUT_FRAMES).index(raw)%3
    klass=manifest['classes'][0];place=manifest['places'][0];ticks=manifest['times'];objects=manifest['objects']
    truth={}
    for cell in cells:
        event=cell['event'];key=(event['predicate'],event['agent'],event['theme'],event['time'])
        if key in truth:return None
        if cell['truth']=='Positive' and cell['extent']=='WitnessedOccurrence':truth[key]=True
        elif cell['truth']=='Negative' and cell['extent']=='FullNegativeCoverage':truth[key]=False
        else:return None
    member=[]
    for o in objects:
        m=truth.get(('a9x-class-member',o,klass,'a9x-manifest'))
        if m is None:return None
        t=[truth.get(('a9x-occupancy',o,place,tick)) for tick in ticks]
        if any(x is None for x in t):return None
        if m:member.append(t)
    if not member:return None
    if frame==0:return all(old and not mid and last for old,mid,last in member)
    if frame==1:return any(not mid and last for _,mid,last in member)
    return any(mid and not last for _,mid,last in member)

def scene(bits,identity,unseen=False):
    # Site complement explicitly measured, not inferred downstream.
    # Object identities differ by scene; class/place names arbitrary and separate.
    objects=[f'{identity}-o{i}' for i in range(len(bits))]
    klass='silver-class' if unseen else 'moss-class';place='north-site' if unseen else 'yard-site';other='other-site'
    manifest={'world':identity,'objects':objects,'classes':[klass],'places':[place,other],'times':['t0','t1','t2'],
              'aliases':[{'kind':'class','id':klass,'text':'silver tile' if unseen else 'moss token'},{'kind':'place','id':place,'text':'north bay' if unseen else 'yard'},{'kind':'place','id':other,'text':'south bay' if unseen else 'shed'}]}
    cells=[]
    def cell(o,predicate,theme,time,t):
        cells.append({'event':{'world':identity,'predicate':predicate,'agent':o,'theme':theme,'time':time,'recipient':None},'truth':'Positive' if t else 'Negative','extent':'WitnessedOccurrence' if t else 'FullNegativeCoverage'})
    for o,b in zip(objects,bits):
        cell(o,'a9x-class-member',klass,'a9x-manifest',bool(b&8))
        for k,tick in enumerate(manifest['times']):
            at=bool(b&(1<<k));cell(o,'a9x-occupancy',place,tick,at);cell(o,'a9x-occupancy',other,tick,not at)
    return {'source':identity+'-instrument','attestation':'authored independent simulator scene measurement, not externally authenticated sensor','manifest':manifest,'cells':cells}

def pool_manifest():
    return {'schema':'a9x-frozen-teacher-denominator-v1','train_worlds_each':len(TRAIN),'test_worlds_each':len(TEST),'train_sha256':digest(TRAIN),'test_sha256':digest(TEST),'frames':FRAMES,'heldout_frames':HELDOUT_FRAMES,'simulator_only':True,'new_corpus':False}

if __name__=='__main__':print(json.dumps(pool_manifest(),sort_keys=True))
