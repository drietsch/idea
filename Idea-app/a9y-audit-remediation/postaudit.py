#!/usr/bin/env python3
"""Independent A9y checker. No imports from learner, evaluator, or toy oracle.
Finite teacher assertions are independently expressed; no claim of external truth.
This checker validates complete raw model inventories rather than finite quotient counts alone.
"""
import argparse
import collections
import hashlib
import itertools as it
import json
from pathlib import Path
import re

BASE=("Did each moss token return to the yard?","Did any moss token enter the yard?","Did any moss token leave the yard?")
EXT="Did no moss token return to the yard?"
HOLD=("Did each silver tile enter the north bay?", "Did each silver tile leave the north bay?", "Did any silver tile return to the north bay?", "Did no silver tile enter the north bay?", "Did no silver tile leave the north bay?")
MASKS=tuple(it.product(range(-1,2), repeat=3))
TRAIN=tuple(w for n in range(1,4) for w in it.combinations_with_replacement(range(16),n) if max(w)>=8)
TEST=tuple(w for w in it.combinations_with_replacement(range(16),4) if max(w)>=8)
assert len(TRAIN)==804 and len(TEST)==3546

def encoded(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode('utf-8')
def digest(x):return hashlib.sha256(encoded(x)).hexdigest()
def need(condition,message):
    if not condition: raise AssertionError(message)
def teacher(raw,world):
    # Separate simulator truth from executable operator evaluation. Point samples only.
    triples=[(bool(x&1),bool(x&2),bool(x&4)) for x in world if x&8]
    need(bool(triples),'teacher empty class outside domain')
    enter=[(not mid and late) for _,mid,late in triples]
    leave=[(mid and not late) for _,mid,late in triples]
    ret=[(old and not mid and late) for old,mid,late in triples]
    return dict(zip(BASE+(EXT,)+HOLD+('Did no moss token leave the yard?','Did other moss token return to the yard?'),(all(ret),any(enter),any(leave),not any(ret),all(enter),all(leave),any(ret),not any(enter),not any(leave),not any(leave),all(ret))))[raw]

def candidate(c):
    return str(c['operator_id']),tuple(c['mask'])
def proc_tables(ops):
    need(0<len(ops)<=32,'operator bound')
    out={}
    for o in ops:
        oid=o['id'];rows=o['table']
        need(oid not in out and o['evidence_id'] and len(rows)==14 and all(type(y) is bool for y in rows),'nonunique operator/table shape')
        out[oid]={(r,n):rows[sum(k+1 for k in range(1,r))+n] for r in range(1,5) for n in range(r+1)}
    return out

def predict(c,world,tables):
    oid,mask=c
    need(oid in tables and mask in MASKS,'invalid raw executable candidate')
    need(0<len(world)<=4 and all(type(b) is int and 0<=b<16 for b in world) and any(b&8 for b in world),'invalid signature')
    members=[b for b in world if b&8]
    target=sum(all(v==0 or bool(b&(1<<i))==(v>0) for i,v in enumerate(mask)) for b in members)
    return tables[oid][len(members),target]

def tokenized(raw):
    return tuple(re.findall(r'\w+|[^\w\s]',raw,flags=re.UNICODE))
def split_frame(frame):
    out=[[]];holes=[]
    for f in frame:
        if f['kind']=='hole':holes.append(f['anchor']);out.append([])
        else:need(f['kind']=='raw','unexpected frame token');out[-1].append(f['text'])
    need(holes==['class','place'],'class-before-place prior unavailable')
    return tuple(tuple(r) for r in out)
def raw_residual(raw,aliases):
    ts=tokenized(raw);hits=[]
    for a in aliases:
        ats=tokenized(a['text'])
        for i in range(len(ts)-len(ats)+1):
            if ts[i:i+len(ats)]==ats:hits.append((i,i+len(ats),a['kind'],a['id']))
    if len(ts)>16 or len(hits)!=2:return None
    a,b=sorted(hits)
    if a[2]!='class' or b[2]!='place' or a[1]>b[0] or a[3]==b[3]:return None
    return (ts[:a[0]],ts[a[1]:b[0]],ts[b[1]:]),a[3],b[3]

def partitions(regions):
    # Independently enumerate every shared scaffold by cutting each first region.
    ref=regions[0]
    for i,j in it.combinations(range(len(ref)+1),2):
        p,s=ref[:i],ref[j:]
        if all(len(x)>len(p)+len(s) and x[:len(p)]==p and (not s or x[-len(s):]==s) for x in regions):yield p,s

def factor_at(region,p,s):
    if len(region)<=len(p)+len(s) or region[:len(p)]!=p or (s and region[-len(s):]!=s):return None
    return region[len(p):len(region)-len(s)]

def shape_decode(shape,regions):
    p0,s0,p1,s1,tail,swap=shape
    if regions[2]!=tail:return None
    a=factor_at(regions[0],p0,s0);b=factor_at(regions[1],p1,s1)
    if a is None or b is None:return None
    return (b,a) if swap else (a,b)

def canonical_model(shape,q,t,source):return shape,tuple(sorted(q.items())),tuple(sorted(t.items())),tuple(source)
def structural(pins,tables):
    regions=[split_frame(p['frame']) for p in pins]
    if not all(r[2]==regions[0][2] for r in regions):return [],[]
    cases=[];alive=[]
    cuts=lambda r:sorted(partitions(r),key=lambda ps:(len(ps[0]),len(ps[1])))
    for (p0,s0),(p1,s1),swap in it.product(cuts([r[0] for r in regions]),cuts([r[1] for r in regions]),(False,True)):
        shape=p0,s0,p1,s1,regions[0][2],swap
        for assignments in it.product(*(tuple(candidate(c) for c in p['alive']) for p in pins)):
            q={};t={};conflicts=[]
            for i,(r,(oid,mask)) in enumerate(zip(regions,assignments)):
                need(oid in tables and mask in MASKS,'prior raw executable assignment out of inventory')
                x,y=shape_decode(shape,r)
                if x in q and q[x]!=oid:conflicts.append(f'source_{i}_q_raw_identity_conflict')
                if y in t and t[y]!=mask:conflicts.append(f'source_{i}_t_raw_mask_conflict')
                q.setdefault(x,oid);t.setdefault(y,mask)
            m=canonical_model(shape,q,t,assignments)
            cases.append((shape,assignments,not conflicts,tuple(conflicts)))
            if not conflicts:alive.append(m)
    need(len(cases)<=4096,'structural inventory exceeds bound')
    return cases,alive

def extension(models,regions,tables):
    result=[]
    for i,base in enumerate(models):
        shape,q,t,source=base
        q=dict(q);t=dict(t)
        k=shape_decode(shape,regions)
        if k is None:return None
        qk,tk=k;missing=(qk not in q,tk not in t)
        if sum(missing)!=1:return None
        if missing[0]:
            for oid in sorted(tables):
                result.append((i,canonical_model(shape,q|{qk:oid},t,source),(oid,t[tk]),'q',qk))
        else:
            for mask in MASKS:
                result.append((i,canonical_model(shape,q,t|{tk:mask},source),(q[qk],mask),'t',tk))
    need(len(result)<=4096,'extension inventory exceeds bound')
    return result

def decode_model(model,regions):
    shape,q,t,source=model;decoded=shape_decode(shape,regions)
    if decoded is None:return None
    qk,tk=decoded
    oid=dict(q).get(qk);mask=dict(t).get(tk)
    return None if oid is None or mask is None else (oid,mask)

def consensus(models,regions,world,tables):
    cs=[decode_model(m,regions) for m in models]
    if not cs or None in cs:return None
    ys={predict(c,world,tables) for c in cs}
    return next(iter(ys)) if len(ys)==1 else None

class VersionSpace:
    def __init__(self,models,regions,tables):
        self.all=models;self.regions=regions;self.tables=tables;self.events=[]
        self.vectors={m:tuple(predict(m[2],w,tables) for w in TRAIN) for m in models}
    def reconstruct(self,events=None):
        events=self.events if events is None else events
        removed={e['supersedes'] for e in events if e['supersedes'] is not None}
        grouped={};active=[e for e in events if e['teacher'] not in removed]
        conflict=False
        for e in active:
            i,y=e['index'],e['label'];prev=grouped.get(i)
            if prev is not None and y is not None and prev!=y:conflict=True
            if y is not None or i not in grouped:grouped[i]=y
        if conflict:return [],None,set(),grouped
        alive=[m for m in self.all if all(y is None or self.vectors[m][i]==y for i,y in grouped.items())]
        groups={self.vectors[m] for m in alive}
        scores=[]
        for i in range(len(TRAIN)):
            if i in grouped:continue
            yes=sum(v[i] for v in groups);score=min(yes,len(groups)-yes)
            if score:scores.append((-score,i))
        next_index=min(scores)[1] if scores and len(grouped)<64 else None
        return alive,next_index,groups,grouped
    def add(self,index,label,teacher_id,supersedes=None,challenge=False):
        need(teacher_id not in {e['teacher'] for e in self.events},'duplicate teacher identity')
        before=self.reconstruct()
        if not challenge:need(before[1]==index and supersedes is None,'historical active teacher not selected exactly')
        if supersedes is not None:
            old=next((e for e in self.events if e['teacher']==supersedes),None)
            need(old is not None and old['index']==index and supersedes not in {e['supersedes'] for e in self.events},'invalid supersession lineage')
        self.events.append(dict(index=index,label=label,teacher=teacher_id,supersedes=supersedes,challenge=challenge))
        return self.reconstruct()


def scene_world(request,raw):
    """Independent projection of exact caller-attested cells, not A9y signature field."""
    m=request['manifest'];binding=raw_residual(raw,m['aliases'])
    if binding is None:return None
    regions,klass,place=binding
    cells={}
    for c in request['cells']:
        e=c['event'];key=e['predicate'],e['agent'],e['theme'],e['time']
        if key in cells or e['world']!=m['world']:return None
        if c['truth']=='Positive' and c['extent']=='WitnessedOccurrence':cells[key]=True
        elif c['truth']=='Negative' and c['extent']=='FullNegativeCoverage':cells[key]=False
        else:return None
    expected=set()
    for obj in m['objects']:
        expected.update(('a9x-class-member',obj,c,'a9x-manifest') for c in m['classes'])
        expected.update(('a9x-occupancy',obj,p,t) for p in m['places'] for t in m['times'])
    if expected!=set(cells):return None
    bits=[]
    for obj in m['objects']:
        for t in m['times']:
            if sum(cells['a9x-occupancy',obj,p,t] for p in m['places'])>1:return None
        b=8*int(cells['a9x-class-member',obj,klass,'a9x-manifest'])
        b+=sum((1<<i)*int(cells['a9x-occupancy',obj,place,t]) for i,t in enumerate(m['times']))
        bits.append(b)
    if not bits or len(bits)>4 or not any(x&8 for x in bits):return None
    return regions,tuple(sorted(bits))


def fixed_design():
    out=[]
    for f,raw in enumerate(HOLD):
        yes=[i for i,w in enumerate(TEST) if teacher(raw,w)]
        no=[i for i,w in enumerate(TEST) if not teacher(raw,w)]
        out.extend((f,i) for i in sorted({yes[0],yes[-1],no[0],no[-1]}))
    need(len(out)==20,'fixed design not balanced')
    return out

def wire_shape(s):
    return tuple(tuple(s[k]) for k in ('prefix0','suffix0','prefix1','suffix1','tail'))+(s['swap'],)
def wire_model(m):
    return canonical_model(wire_shape(m['shape']),{tuple(k):v for k,v in m['q']},{tuple(k):tuple(v) for k,v in m['t']},[candidate(c) for c in m['source_raw_candidates']])
def wire_alt(a):return wire_shape(a['shape']),tuple(candidate(c) for c in a['source_raw_candidates']),a['accepted'],tuple(a['conflicts'])
def wire_extension(e):return e['model_index'],wire_model(e['model']),candidate(e['program']),e['acquired_role'],tuple(e['acquired_phrase'])
def check_serialized_models(learning,version):
    alive,nxt,groups,seen=version.reconstruct()
    if not alive:
        need(learning is None,'conflicting/empty evidence should not produce a live version space')
    else:
        need(learning is not None,'missing learner state')
        actual=[wire_extension(x) for x in learning['alive']]
        need(actual==alive,'raw survivor inventory differs')
        need(learning['next']==nxt,'next active selection differs')
        need(learning['behavior_classes']==len(groups),'behavior quotient differs')
        need(learning['raw_candidates']==len(version.all),'raw denominator differs')
        need(learning['measured']==len(seen),'measured distinct-world count differs')
    return alive,nxt,groups,seen

def typed_digest(x):
    """JSON ordered by declared Rust struct fields (serde), not sorted maps."""
    return hashlib.sha256(json.dumps(x,ensure_ascii=False,separators=(',',':')).encode()).hexdigest()
def ordered(x,fields):
    need(set(x)==set(fields),'typed evidence field mismatch')
    return {f:x[f] for f in fields}
def typed_event(e):return ordered(e,('world','predicate','agent','theme','time','recipient'))
def typed_manifest(m):
    m=ordered(m,('world','objects','classes','places','times','aliases'))
    m['aliases']=[ordered(x,('kind','id','text')) for x in m['aliases']]
    return m
def check_scene_commit(receipt,request=None):
    s=ordered(receipt,('manifest','ledger','revision','revision_digest','classes','occupancy','evidence','scene_digest','world_truth_attested','external_source_authenticated'))
    m=s['manifest']=typed_manifest(s['manifest'])
    need(s['world_truth_attested'] is False and s['external_source_authenticated'] is False,'scene overclaims external authenticity')
    s['classes']=dict(sorted(s['classes'].items()))
    s['occupancy']=dict(sorted(s['occupancy'].items()))
    s['evidence']=[ordered(e,('record_id','source','source_record_id','artifact_digest','locator','event','truth','extent')) for e in s['evidence']]
    recorded=s['scene_digest'];s['scene_digest']=''
    ids=[];cells=[];obs_by_id={};w=m['world']
    for i,e in enumerate(s['evidence']):
        e['event']=typed_event(e['event'])
        if i==0:
            need(e['event']=={'world':w,'predicate':'a9x-manifest','agent':w,'theme':w,'time':'a9x-manifest','recipient':None} and e['truth']=='Positive' and e['extent']=='WitnessedOccurrence' and e['locator']=='manifest','manifest observation witness mismatch')
            artifact={'schema':'a9x-scene-manifest-v1','manifest':m}
        else:
            need(e['locator']=='cell','cell locator mismatch')
            cell={k:e[k] for k in ('event','truth','extent')};cells.append(cell)
            artifact={'schema':'a9x-cell-v1',**cell}
        need(e['artifact_digest']==typed_digest(artifact),'scene artifact digest differs from typed observed payload')
        need(e['record_id']>e['source_record_id']>=0 and e['record_id']<s['revision'] and e['source'],'invalid evidence/source record locator')
        ids.append(e['record_id']);obs_by_id[e['record_id']]=e
    need(len(ids)==len(set(ids)) and typed_digest(s)==recorded,'scene evidence identity or exact typed receipt digest mismatch')
    if request is not None:
        need(m==request['manifest'] and all(e['source']==request['source'] for e in s['evidence']),'actual ingest scene manifest/source mismatch')
        need(collections.Counter(encoded(c) for c in cells)==collections.Counter(encoded(c) for c in request['cells']),'actual ingest evidence cells mismatch')
        # Initial single ingest: source record 0, manifest observation 1,
        # followed by cells in input order. Reproduce complete A8 ledger digest.
        source={'id':request['source'],'world':w,'attestation':request['attestation']}
        ledger=[{'Source':source}]
        for i in range(1,len(ids)+1):
            e=obs_by_id[i]
            name='a9x-manifest-v1' if i==1 else 'a9x-cell-v1'
            ledger.append({'Observed':{'source':e['source'],'artifact':name,'artifact_digest':e['artifact_digest'],'evidence_locator':e['locator'],'event':e['event'],'truth':e['truth'],'extent':e['extent']}})
        need(s['revision']==len(ledger) and typed_digest(ledger)==s['revision_digest'],'exact original ledger digest mismatch')
    # Independently confirm materialized classes/occupancy from all scoped cells.
    classes={c:[] for c in m['classes']};occupancy={p:[[],[],[]] for p in m['places']}
    for cell in cells:
        e=cell['event'];need((cell['truth'],cell['extent']) in [('Positive','WitnessedOccurrence'),('Negative','FullNegativeCoverage')],'invalid explicit extent')
        if cell['truth']=='Positive':
            if e['predicate']=='a9x-class-member':classes[e['theme']].append(e['agent'])
            else:occupancy[e['theme']][m['times'].index(e['time'])].append(e['agent'])
    need({k:sorted(v)for k,v in s['classes'].items()}=={k:sorted(v)for k,v in classes.items()},'projected classes differ')
    need({k:[sorted(x)for x in v]for k,v in s['occupancy'].items()}=={k:[sorted(x)for x in v]for k,v in occupancy.items()},'projected occupancy differs')
    return recorded

def replay_evidence_mutation(old_scene,mutation,view):
    """Supplemental independent A8 replay after accepted mutation. A changed
    ledger invalidates older pins, not necessarily every current projection.
    Reconstruct exact new evidence/revision and scene from actual response,
    original independently checked scene, and immutable new artifact payload.
    """
    def typed_record(record):
        need(len(record)==1,'A8 tagged record malformed')
        k,v=next(iter(record.items()))
        if k=='Source':v=ordered(v,('id','world','attestation'))
        elif k=='Observed':
            v=ordered(v,('source','artifact','artifact_digest','evidence_locator','event','truth','extent'));v['event']=typed_event(v['event'])
        elif k=='Supersession':v=ordered(v,('old','replacement','reason'))
        else:raise AssertionError('unexpected non-observation record in exact correction control')
        return {k:v}
    records=[typed_record(r)for r in view['records']]
    n=old_scene['revision'];ledger=old_scene['ledger'];manifest=typed_manifest(old_scene['manifest']);world=manifest['world']
    need(view['schema']=='a8-v1'and view['source_attestation']=='caller_supplied_not_independently_authenticated'and view['revision']==len(records)and typed_digest(records)==view['revision_digest'],'actual amended A8 revision digest mismatch')
    need(typed_digest(records[:n])==old_scene['revision_digest'],'amended A8 prefix not the independently verified old revision')
    old_by_id={e['record_id']:e for e in old_scene['evidence']}
    for rid,e in old_by_id.items():
        obs=records[rid]['Observed'];src=records[e['source_record_id']]['Source']
        need(obs['source']==e['source']==src['id']and src['world']==world and obs['artifact_digest']==e['artifact_digest']and obs['evidence_locator']==e['locator']and obs['event']==e['event']and obs['truth']==e['truth']and obs['extent']==e['extent'],'old active observation not exactly preserved in amended ledger prefix')
    op=mutation['op']
    need(op in ('observe','correct'),'unknown amendment operation')
    new=mutation['observation'if op=='observe'else'replacement'];artifact=mutation['artifact'];payload=artifact['payload']
    need(hashlib.sha256(payload.encode()).hexdigest()==artifact['digest']==new['artifact_digest'],'actual amendment immutable artifact digest mismatch')
    want={'schema':'a9x-cell-v1','event':new['event'],'truth':new['truth'],'extent':new['extent']}
    need(json.loads(payload)==want and new['artifact']=='a9x-cell-v1'and new['evidence_locator']=='cell'and (new['truth'],new['extent'])in [('Positive','WitnessedOccurrence'),('Negative','FullNegativeCoverage')], 'amended artifact not bound to exact scoped cell')
    need(records[n]['Observed']==new,'amended ledger observation does not equal exact accepted request')
    inactive={r['Supersession']['old']for r in records[:n]if 'Supersession'in r}
    if op=='correct':
        rid=mutation['old'];old=records[rid]['Observed']
        need(rid in old_by_id and rid not in inactive and old['source']==new['source'] and old['event']==new['event']and old['artifact_digest']!=new['artifact_digest']and view['revision']==n+2 and records[n+1]=={'Supersession':{'old':rid,'replacement':n,'reason':mutation['reason']}}and mutation['reason'].strip(),'actual amendment did not supersede exact active same-source cell')
        inactive.add(rid)
    else:need(view['revision']==n+1,'unsuperseded observe added unexpected records')
    # Reconstruct the full CURRENT scene, preserving all old immutable records.
    active=[];seen=set()
    for i,r in enumerate(records):
        if i in inactive or 'Observed'not in r:continue
        obs=r['Observed'];ev=obs['event']
        if ev['world']!=world or not ev['predicate'].startswith('a9x-'):continue
        key=tuple(ev[f]for f in ('world','predicate','agent','theme','time','recipient'))
        if key in seen:
            need(op=='observe','correction should not create duplicate active cells')
            return None # independently proved actual current active conflict
        seen.add(key)
        j=next((k for k,x in enumerate(records[:i])if x.get('Source',{}).get('id')==obs['source'] and x['Source']['world']==world),None)
        need(j is not None,'current active observation source missing')
        active.append({'record_id':i,'source':obs['source'],'source_record_id':j,'artifact_digest':obs['artifact_digest'],'locator':obs['evidence_locator'],'event':ev,'truth':obs['truth'],'extent':obs['extent']})
    manifests=[x for x in active if x['event']['predicate']=='a9x-manifest']
    need(len(manifests)==1 and manifests[0]==old_scene['evidence'][0],'current manifest evidence changed unexpectedly')
    cells=[x for x in active if x not in manifests]
    expected={(c,o,k,'a9x-manifest') for c,o,k in [('a9x-class-member',o,k)for o in manifest['objects']for k in manifest['classes']]}
    expected.update(('a9x-occupancy',o,p,t)for o in manifest['objects']for p in manifest['places']for t in manifest['times'])
    actual={(x['event']['predicate'],x['event']['agent'],x['event']['theme'],x['event']['time'])for x in cells}
    need(expected==actual,'amended current scene incomplete or outside exact manifest')
    classes={k:[]for k in sorted(manifest['classes'])};occupancy={k:[[],[],[]]for k in sorted(manifest['places'])}
    cells.sort(key=lambda x:tuple(x['event'][k]for k in ('world','predicate','agent','theme','time','recipient')))
    for x in cells:
        e=x['event'];need((x['truth'],x['extent'])in [('Positive','WitnessedOccurrence'),('Negative','FullNegativeCoverage')],'amended current cell missing explicit extent')
        if x['truth']=='Positive':
            if e['predicate']=='a9x-class-member':classes[e['theme']].append(e['agent'])
            else:occupancy[e['theme']][manifest['times'].index(e['time'])].append(e['agent'])
    for t in range(3):need(not(set(occupancy[manifest['places'][0]][t])&set(occupancy[manifest['places'][1]][t])),'amended scene physically inconsistent')
    result={'manifest':manifest,'ledger':ledger,'revision':view['revision'],'revision_digest':view['revision_digest'],'classes':classes,'occupancy':occupancy,'evidence':manifests+cells,'scene_digest':'','world_truth_attested':False,'external_source_authenticated':False}
    result['scene_digest']=typed_digest(result)
    return result

def check_inventory(inv,min_ops=7):
    need(inv['complete_inventory_replayed'] is True and not inv['human_semantics_acquired'] and not inv['world_commitment'],'scope or incomplete proof inventory')
    full=inv['full_inventory'];generation=inv['dependency_record_generation_sha256']
    need(len(generation)==64 and len({x['id'] for x in full})==len(full)<=32,'source generation/inventory bound')
    d=digest([generation,full]);need(inv['inventory_sha256']==d,'full proof inventory digest mismatch')
    applicable=[]
    exclusions=collections.Counter()
    for x in full:
        if x['applicable']:
            need(x['reason']=='finite_count_invariant' and x['full_domain_worlds']==340 and len(x['full_domain_sha256'])==64 and x['counterexample'] is None,'invalid proof-linked operator applicability')
            applicable.append({'id':x['id'],'evidence_id':digest([d,x]),'table':x['table']})
        else:
            reason=x['reason'];exclusions[reason]+=1
            if reason=='depends_on_more_than_restrictor_and_intersection_counts':
                c=x['counterexample'];need(c['first_domain_index']!=c['second_domain_index'] and c['first_answer']!=c['second_answer'],'missing explicit count-invariance counterexample')
            else:need(reason in ('not_current_active','not_boolean','not_current_valid'),'unaccounted excluded proof source')
    need(applicable==inv['operators'] and len(applicable)>=min_ops,'applicable operator inventory incomplete or altered')
    return proc_tables(applicable),dict(exclusions)

def prior_pin_replay(pin,ops,tables):
    need(pin['operators']==ops and not pin['source_authentication_claimed'] and not pin['human_semantics_acquired'] and not pin['world_commitment'],'prior pin scope or operator mismatch')
    need(pin['through_events']==len(pin['history']) and digest(TRAIN)==pin['training_pool_sha256'],'prior pin pool/history mismatch')
    need(typed_digest([ordered(o,('id','evidence_id','table')) for o in ops])==pin['operator_sha256'],'prior operator proof-list digest mismatch')
    # Rebuild complete prior raw program vectors using exact current procedures.
    allc=[(oid,mask) for mask in MASKS for oid in sorted(tables)]
    vect={c:tuple(predict(c,w,tables) for w in TRAIN) for c in allc}
    events=[]
    def state():
        gone={e['supersedes'] for e in events if e['supersedes'] is not None}; grouped={}
        for e in events:
            if e['teacher_id'] in gone:continue
            i,y=e['index'],e['label'];prev=grouped.get(i)
            need(prev is None or y is None or prev==y,'prior active contradictory label')
            if y is not None or i not in grouped:grouped[i]=y
        alive=[c for c in allc if all(y is None or vect[c][i]==y for i,y in grouped.items())]
        need(alive,'prior source all programs contradicted')
        groups={vect[c] for c in alive};scores=[]
        for i,w in enumerate(TRAIN):
            if i in grouped:continue
            yes=sum(v[i] for v in groups);score=min(yes,len(groups)-yes)
            if score:scores.append((-score,i))
        return alive,min(scores)[1] if scores else None,groups,grouped
    for i,e in enumerate(pin['history']):
        need(e['record_key']==f"a9x-event:{pin['id']}:obs:{i:08d}" and all(len(e[x])==64 for x in ('record_sha256','scene_digest','teacher_sha256','prior_learning_sha256')),'prior event provenance fields mismatch')
        need(tuple(e['world_signature'])==TRAIN[e['index']] and e['raw']==pin['raw'] and teacher(pin['raw'],TRAIN[e['index']])==e['label'],'prior simulator label and ordered signature mismatch')
        prev=state()
        prev_receipt={'learning':{'alive':[{'operator_id':c[0],'mask':c[1]} for c in prev[0]],'next':prev[1],'behavior_classes':len(prev[2]),'raw_candidates':len(allc),'measured':len(prev[3])}}
        need(digest(prev_receipt)==e['prior_learning_sha256'],'prior learning projection digest mismatch')
        teacher_payload={'schema':'a9x-simulator-label-v1','ledger':e['ledger'],'world':e['world'],'raw':e['raw'],'label':e['label'],'scene_artifact_sha256':e['scene_digest']}
        need(digest(teacher_payload)==e['teacher_sha256'],'prior teacher commitment mismatch')
        need(e['teacher_id'] not in {a['teacher_id']for a in events},'prior teacher ID duplicate')
        if not e['challenge']:need(e['supersedes'] is None and prev[1]==e['index'],'prior historical selection mismatch')
        elif e['supersedes'] is not None:
            old=next((x for x in events if x['teacher_id']==e['supersedes']),None)
            need(old is not None and old['index']==e['index'] and e['supersedes'] not in {x['supersedes'] for x in events},'prior correction invalid')
        events.append(e)
    alive,nxt,groups,grouped=state()
    need(alive==[candidate(c)for c in pin['alive']] and nxt is None and len(groups)==1 and set(grouped.values())>={True,False},'prior active policy cannot be independently replayed')
    need(len(pin['root_record_sha256'])==len(pin['activation_record_sha256'])==len(pin['history_sha256'])==64,'prior record pin fields missing')
    return {'id':pin['id'],'raw_candidates':len(allc),'labels':len(events),'survivors':len(alive),'exact_active_history':True}

def typed_operator(o):return ordered(o,('id','evidence_id','table'))
def typed_candidate(c):return ordered(c,('mask','operator_id'))
def typed_shape(s):return ordered(s,('prefix0','suffix0','prefix1','suffix1','tail','swap'))
def typed_model(m):
    m=ordered(m,('shape','q','t','source_raw_candidates'));m['shape']=typed_shape(m['shape'])
    m['source_raw_candidates']=[typed_candidate(c) for c in m['source_raw_candidates']];return m
def typed_alt(a):
    a=ordered(a,('shape','source_raw_candidates','accepted','conflicts'));a['shape']=typed_shape(a['shape'])
    a['source_raw_candidates']=[typed_candidate(c)for c in a['source_raw_candidates']];return a
def typed_extension(e):
    e=ordered(e,('model_index','model','program','acquired_role','acquired_phrase'))
    e['model']=typed_model(e['model']);e['program']=typed_candidate(e['program']);return e
def typed_frame(frame):
    return [ordered(t,('kind','anchor') if t['kind']=='hole'else('kind','text')) for t in frame]
def typed_alias(a):return ordered(a,('phrase','kind','identity','evidence_id'))
def typed_hit(h):
    h=ordered(h,('alias','token_span','byte_span'));h['alias']=typed_alias(h['alias']);return h
def typed_binding(b):
    b=ordered(b,('frame','class_id','place_id','class_span','place_span','class_alias','place_alias'))
    b['frame']=typed_frame(b['frame'])
    for k in ('class_alias','place_alias'):b[k]=typed_alias(b[k])
    return b
def typed_binding_inventory(x):return {'hits':[typed_hit(h)for h in x['hits']],'bindings':[typed_binding(b)for b in x['bindings']]}
def typed_scene(s):
    s=ordered(s,('manifest','ledger','revision','revision_digest','classes','occupancy','evidence','scene_digest','world_truth_attested','external_source_authenticated'))
    s['manifest']=typed_manifest(s['manifest']);s['classes']=dict(sorted(s['classes'].items()));s['occupancy']=dict(sorted(s['occupancy'].items()))
    s['evidence']=[ordered(e,('record_id','source','source_record_id','artifact_digest','locator','event','truth','extent')) for e in s['evidence']]
    for e in s['evidence']:e['event']=typed_event(e['event'])
    return s
def typed_entry(e):
    e=ordered(e,('request','scene','binding_inventory','binding','world_signature','index','challenge','prior_learning_sha256'))
    e['request']=ordered(e['request'],('ledger','world','raw','label','teacher','supersedes'))
    e['request']['teacher']=ordered(e['request']['teacher'],('id','payload','sha256'))
    e['scene']=typed_scene(e['scene']);e['binding_inventory']=typed_binding_inventory(e['binding_inventory']);e['binding']=typed_binding(e['binding']);return e
def typed_root(status,source_ids):
    return {'source_ids':source_ids,'source_pins':status['source_pins'],'operators':[typed_operator(o)for o in status['operators']],
            'raw':status['raw'],'scene':typed_scene(status['root_scene']),'binding_inventory':typed_binding_inventory(status['root_binding_inventory']),
            'binding':typed_binding(status['root_binding_inventory']['bindings'][0]),
            'structural':{'alternatives':[typed_alt(a)for a in status['structural']['alternatives']],'models':[typed_model(m)for m in status['structural']['models']]},
            'extension':[typed_extension(e)for e in status['extension']],'pool_sha256':status['training_pool_sha256']}

def check_receipt(res):
    r=dict(res);h=r.pop('receipt_sha256')
    need(digest(r)==h,'exact JSON receipt hash mismatch')
    need(not res['human_semantics_acquired'] and not res['world_commitment'],'scope overclaim')

def alias_inventory(raw,scene):
    # Independent byte offsets and all nonoverlap class-place cover combinations.
    matches=list(re.finditer(r'\w+|[^\w\s]',raw,flags=re.UNICODE));toks=[m.group()for m in matches]
    commitments=[]
    for i,a in enumerate(scene['manifest']['aliases']):
        proof=typed_digest([scene['ledger'],scene['revision_digest'],typed_scene(scene)['evidence'][0],i,ordered(a,('kind','id','text'))])
        commitments.append({'phrase':a['text'],'kind':a['kind'],'identity':a['id'],'evidence_id':proof})
    hits=[]
    for a in commitments:
        ts=list(tokenized(a['phrase']))
        for i in range(len(toks)-len(ts)+1):
            j=i+len(ts)
            if toks[i:j]==ts:
                hits.append({'alias':a,'token_span':[i,j],'byte_span':[len(raw[:matches[i].start()].encode()),len(raw[:matches[j-1].end()].encode())]})
    bindings=[]
    for a,b in it.product([h for h in hits if h['alias']['kind']=='class'],[h for h in hits if h['alias']['kind']=='place']):
        ap,aq=a['token_span'];bp,bq=b['token_span']
        if a['alias']['identity']==b['alias']['identity'] or not(aq<=bp or bq<=ap):continue
        frame=[];i=0
        while i<len(toks):
            if i==ap:frame.append({'kind':'hole','anchor':'class'});i=aq
            elif i==bp:frame.append({'kind':'hole','anchor':'place'});i=bq
            else:frame.append({'kind':'raw','text':toks[i]});i+=1
        bindings.append({'frame':frame,'class_id':a['alias']['identity'],'place_id':b['alias']['identity'],'class_span':a['byte_span'],'place_span':b['byte_span'],'class_alias':a['alias'],'place_alias':b['alias']})
    return {'hits':hits,'bindings':bindings}
def check_binding_inventory(actual,raw,scene):
    expected=alias_inventory(raw,scene)
    for k in ('hits','bindings'):
        need(collections.Counter(encoded(x)for x in actual[k])==collections.Counter(encoded(x)for x in expected[k]),'alias candidate inventory '+k+' incomplete')

def learning_digest_wire(res):
    if res['learning'] is not None:return digest({'learning':res['learning']})
    return digest({'refusal':res['refusal_reason']})

def check_status(res,root,expected_history,vs,stale=False):
    for k in ('source_pins','operators','structural','extension','training_pool_sha256','training_pool_size','root_sha256','root_scene','root_binding_inventory'):
        need(res[k]==root[k],f'immutable root component changed: {k}')
    need(res['events']==expected_history and res['event_count']==len(expected_history),'current measurement history changed')
    need(typed_digest([typed_entry(e)for e in res['events']])==res['history_sha256'],'typed complete measurement history hash mismatch')
    alive,nxt,groups,seen=check_serialized_models(res['learning'],vs)
    nactive=len([e for e in vs.events if e['teacher'] not in {x['supersedes']for x in vs.events}])
    need(res['active_measurements']==nactive,'active measurement count changed')
    if not stale:need(res['next_world']==(list(TRAIN[nxt])if nxt is not None else None),'next selected signature differs')
    if res['activation'] is not None:
        a=res['activation'];need(a['through_events']==len(expected_history) and a['learning']==res['learning'] and a['root_sha256']==res['root_sha256'] and a['history_sha256']==res['history_sha256'] and a['operator_sha256']==typed_digest([typed_operator(o)for o in res['operators']]),'activation pin mismatch')
        need(len(groups)==1 and nxt is None and set(seen.values())>={False,True},'incomplete activation evidence')
    return alive

def expected_query(res,raw,scene,models,tables):
    check_binding_inventory(res['binding_inventory'],raw,scene)
    expected=[]
    for i,b in enumerate(res['binding_inventory']['bindings']):
        cls=scene['classes'][b['class_id']]
        oc=scene['occupancy'][b['place_id']]
        signature=sorted((int(o in cls)*8)+sum((1<<j)*int(o in oc[j]) for j in range(3)) for o in scene['manifest']['objects']) if cls else None
        try:regions=split_frame(b['frame'])
        except AssertionError:regions=None
        interpretations=[]
        for j,m in enumerate(models):
            qk=tk=oid=mask=None
            decoded=None if regions is None else shape_decode(m[0],regions)
            if regions is None:refusal='invalid_residual_regions_or_bound'
            elif decoded is None:refusal='literal_scaffold_mismatch'
            else:
                qk,tk=decoded;oid=dict(m[1]).get(qk);mask=dict(m[2]).get(tk)
                refusal=None if oid is not None and mask is not None else 'unknown_temporal_factor' if oid is not None else 'unknown_quantifier_factor'if mask is not None else 'both_factors_unknown'
            interpretations.append({'model_index':j,'q_phrase':list(qk)if qk is not None else None,'t_phrase':list(tk)if tk is not None else None,'candidate':{'operator_id':oid,'mask':list(mask)}if refusal is None else None,'refusal':refusal})
        expected.append({'binding_index':i,'interpretations':interpretations,'world_signature':signature,'world_refusal':None if signature is not None else 'empty restrictor outside A9x domain'})
    need(res['groundings']==expected,'complete grounding/model interpretation inventory differs')
    strict=(len(res['binding_inventory']['hits'])==2 and len(expected)==1 and expected[0]['world_signature'] is not None)
    allc=[x['candidate'] for x in expected[0]['interpretations']] if strict else None
    if allc is not None and None in allc:allc=None
    need(res['candidate_inventory']==allc,'candidate consensus inventory differs')
    def answer(w):
        if allc is None or not 1<=len(w)<=4 or any(x<0 or x>15 for x in w) or not any(x&8 for x in w):return None
        ys={predict(candidate(c),w,tables)for c in allc}
        return next(iter(ys)) if len(ys)==1 else None
    return answer,expected[0]['world_signature'] if strict else None

def read_rows(p):
    rows=[json.loads(line)for line in p.read_text().splitlines()]
    need(all(r['sequence']==i for i,r in enumerate(rows)),'RPC sequence gap')
    return rows

def self_test():
    from copy import deepcopy
    ops=[{'id':str(i),'evidence_id':'test-'+str(i),'table':[f(n,r)for r in range(1,5)for n in range(r+1)]}for i,f in enumerate((lambda n,r:n==r,lambda n,r:n>0,lambda n,r:n==0,lambda n,r:n==1,lambda n,r:n>=2,lambda n,r:2*n>r,lambda n,r:n<r))]
    tables=proc_tables(ops)
    source=[]
    for raw,oid,mask in zip(BASE,['0','1','1'],[(1,-1,1),(0,-1,1),(0,1,-1)]):
        a,b,c=raw_residual(raw,[{'text':'moss token','kind':'class','id':'c'},{'text':'yard','kind':'place','id':'p'}])[0]
        frame=[{'kind':'raw','text':x}for x in a]+[{'kind':'hole','anchor':'class'}]+[{'kind':'raw','text':x}for x in b]+[{'kind':'hole','anchor':'place'}]+[{'kind':'raw','text':x}for x in c]
        source.append({'frame':frame,'alive':[{'operator_id':oid,'mask':mask}]})
    cases,models=structural(source,tables);need((len(cases),len(models))==(8,4),'selftest structural product')
    dev=[{'text':'moss token','kind':'class','id':'c'},{'text':'yard','kind':'place','id':'p'}]
    test=[{'text':'silver tile','kind':'class','id':'c'},{'text':'north bay','kind':'place','id':'p'}]
    ex=extension(models,raw_residual(EXT,dev)[0],tables);need(len(ex)==28,'selftest extension product')
    v=VersionSpace(ex,raw_residual(EXT,dev)[0],tables)
    while (idx:=v.reconstruct()[1]) is not None:v.add(idx,teacher(EXT,TRAIN[idx]),str(idx))
    alive,_,groups,_=v.reconstruct();need(len(alive)==4 and len(groups)==1,'selftest raw survivors')
    learned_models=[m[1] for m in alive]
    for raw in HOLD:
        region=raw_residual(raw,test)[0]
        need(all(consensus(learned_models,region,w,tables)==teacher(raw,w) for w in TEST),'selftest heldout')
    old=v.events[0];v.add(old['index'],not old['label'],'different',challenge=True);need(not v.reconstruct()[0],'conflicting evidence is not removed')
    v.add(old['index'],old['label'],'corrected',supersedes='different',challenge=True);need(v.reconstruct()[0]==alive,'explicit correction does not recover version space')
    return {'structural_alternatives':len(cases),'models':len(models),'extensions':len(ex),'active_labels':len(v.events)-2,'survivors':len(alive),'heldout_checked':len(HOLD)*len(TEST),'fixed_design':fixed_design(),'self_test_only':True}

def scene_from_receipt(s):
    return {'manifest':s['manifest'],'cells':[{k:e[k] for k in ('event','truth','extent')}for e in s['evidence'][1:]]}

def check_freeze(out,rows,initial_freeze,root_status,source_audits):
    path=out/'FROZEN-ACTUAL-CANDIDATE.json'
    if not path.exists():return False
    f=json.loads(path.read_text());sources=f['sources']
    rootdir=Path(__file__).resolve().parents[2]
    need(digest(sources)==f['source_tree_sha256'] and digest(f['graph_physical'])==f['graph_physical_sha256'],'candidate freeze content digest mismatch')
    for rel,h in sources.items():
        p=rootdir/rel
        need(p.is_file() and hashlib.file_digest(p.open('rb'),'sha256').hexdigest()==h,f'frozen source changed: {rel}')
    physical=json.loads((rootdir/'graph-tools/a9x-root/LEARNED-V7Q-MANIFEST.json').read_text())
    need(f['graph_physical']==physical['physical_graph_and_companion_file_hash_mode'] and f['v7q_logical_sha256']==physical['logical_sha256'] and f['v7q_records']==physical['records'],'exact v7q origin mismatch')
    den=f['denominator']
    need(den['train_sha256']==digest(TRAIN) and den['test_sha256']==digest(TEST) and den['fixed_indices_sha256']==digest(fixed_design()) and den['heldout_total']==17730,'frozen actual denominator differs')
    if initial_freeze is None:return False
    model_freeze=json.loads((out/'FULL-RAW-MODEL-FREEZE.json').read_text())
    need(model_freeze==root_status,'complete actual root model pre-measurement freeze mismatch')
    acq=json.loads((out/'ACQUISITION-FREEZE.json').read_text())
    need(acq['active']==initial_freeze and acq['measurement_count']==initial_freeze['event_count'],'actual acquisition freeze differs')
    pinfreeze=json.loads((out/'SOURCE-PINS-FREEZE.json').read_text())
    need(pinfreeze['sources']==root_status['source_pins'] and pinfreeze['inventory']['operators']==root_status['operators'],'actual source-pin freeze differs')
    # No heldout teacher or raw root may appear before/after acquisition.
    acquired_seq=next(r['sequence']for r in rows if r['request']['op']=='a9y-activate' and r['response'].get('result')==initial_freeze)
    for row in rows:
        q=row['request'];op=q['op'];raw=q.get('raw',q.get('request',{}).get('raw'))
        if op in ('a9x-event-start','a9y-start','a9x-event-observe','a9y-observe','a9x-event-challenge','a9y-challenge'):need(raw not in HOLD,'heldout whole-frame training detected')
        if raw in HOLD and op in ('a9y-apply','a9y-batch','a9y-verify'):need(row['sequence']>acquired_seq,'heldout access preceded frozen acquisition')
    return True

def check_control_records(rows):
    def matching(op,**kw):
        return [r for r in rows if r['request']['op']==op and all(r['request'].get(k)==v for k,v in kw.items())]
    def refused(row):
        response=row['response'];res=response.get('result',{})
        return not response.get('ok') or str(res.get('status','')).startswith(('abstain','contradict','stale','refus')) or ('answer' in res and res['answer'] is None)
    found={}
    for name,raw in (
        ('unknown_quantifier',HOLD[0].replace('each','most')),
        ('unknown_temporal_factor',HOLD[0].replace('enter','walk')),
        ('unknown_alias',HOLD[0].replace('north bay','unknown site')),
        ('extra_alias',HOLD[0].replace('north bay','north bay south bay')),
        ('reordered_tokens',HOLD[0].replace('Did each','each Did')),
        ('changed_punctuation',HOLD[0].replace('?','!')),
    ):
        rs=matching('a9y-apply',world='a9y-control-positive',raw=raw)
        found[name]=len(rs)==1 and refused(rs[0])
    for name,ident in (
        ('competing_grounded_place_alias','ambiguous-place'),('empty_restrictor','empty'),('partial_explicit_negative_coverage','partial'),('physically_overlapping_occupancy','overlapping'),('conflicting_A8_cell','conflict'),
    ):
        rs=matching('a9y-apply',world='a9y-control-'+ident)
        found[name]=len(rs)==1 and refused(rs[0])
    for name,ident in (('duplicate_grounded_class_alias','duplicate-alias'),('out_of_domain_scene','outsize')):
        rs=matching('a9x-scene-ingest',ledger='a9y-control-'+ident)
        found[name]=len(rs)==1 and refused(rs[0])
    for value,ident in [(True,'positive'),(False,'negative')]:
        rs=matching('a9y-apply',world='a9y-control-'+ident,raw=HOLD[0])
        found['complete_'+ident+'_scene']=any(r['response'].get('ok') and r['response']['result'].get('answer') is value for r in rs)
    rs=[r for r in rows if r['request']['op']=='a9y-batch' and len(r['request'].get('worlds',[]))==4097]
    found['batch_bound']=len(rs)==1 and refused(rs[0])
    rejected_verifies=[r for r in matching('a9y-verify',world='a9y-control-positive') if refused(r)]
    found['application_receipt_tamper']=len(rejected_verifies)>=2
    checks={r['request']['request']['teacher']['id']:r for r in matching('a9y-challenge') if 'request'in r['request']}
    found['teacher_payload_tamper_atomic']='a9y-control-bad-teacher' in checks and refused(checks['a9y-control-bad-teacher'])
    malformed=checks.get('a9y-control-bad-teacher-binding')
    found['teacher_scene_binding_tamper_atomic']=False
    if malformed is not None:
        req=malformed['request']['request'];t=req['teacher'];payload=json.loads(t['payload']);seq=malformed['sequence']
        before,after=rows[seq-1],rows[seq+1]
        found['teacher_scene_binding_tamper_atomic']=refused(malformed) and hashlib.sha256(t['payload'].encode()).hexdigest()==t['sha256'] and payload['scene_artifact_sha256']!=next(r['response']['result']['scene_digest']for r in reversed(rows[:seq])if r['request']['op']=='a9x-scene' and r['request']['ledger']==req['ledger'] and r['request']['world']==req['world']) and before['request']==after['request'] and before['response']==after['response']
    found['conflicting_teachers']=checks.get('a9y-control-conflicting-teacher',{}).get('response',{}).get('result',{}).get('status')=='contradictory_or_no_surviving_program'
    found['explicit_teacher_revision_stales_policy']=checks.get('a9y-control-teacher-supersession',{}).get('response',{}).get('result',{}).get('status')=='eligible_for_activation'
    found['reactivation_replays_and_invalidates_old_receipt']=found['application_receipt_tamper'] and any(r['response'].get('result',{}).get('activation',{}).get('version')==1 for r in matching('a9y-activate'))
    rs=matching('inspect');found['strict_service_allowlist']=len(rs)==1 and refused(rs[0])
    rs=[r for r in matching('a9y-status')if r['request'].get('oversize_request_bytes',0)>4194304]
    found['service_oversize_framing']=len(rs)==1 and refused(rs[0]) and rows[rs[0]['sequence']+1]['response'].get('result',{}).get('status')=='active_conditional_behavior'
    rs=matching('evidence-apply',id='a9y-control-positive')
    found['revoked_query_scene_observation']=len(rs)==1 and rs[0]['response'].get('ok') and any(r['sequence']>rs[0]['sequence'] and refused(r)for r in matching('a9y-apply',world='a9y-control-positive'))
    rs=matching('a9x-event-challenge');found['stale_prior_A9x_policy_refused']=len(rs)==1 and rs[0]['response'].get('ok')and any(r['sequence']>rs[0]['sequence'] and refused(r)for r in matching('a9y-apply'))
    return found

def audit_run(out,partial=False,inventory_hint=None):
    rows=read_rows(out/'RPC-RECORDS.jsonl')
    authored=json.loads((Path(__file__).resolve().parents[2]/'Idea-app/a9y-compositional-events/AUTHORED-RESULTS.json').read_text())
    need([list(x)for x in fixed_design()]==authored['grounded_sample_design']['indices'] and digest(fixed_design())==authored['grounded_sample_design']['digest'],'fixed 20-scene design differs')
    need(digest(TRAIN)==authored['training_pool_sha256'] and digest(TEST)==authored['heldout_pool_sha256'],'signature pool hash differs')
    inv=tables=ops=None;exclusions={};pins={};pin_audits=[]
    if inventory_hint is not None:
        inv=inventory_hint;tables,exclusions=check_inventory(inv);ops=inv["operators"]
    scenes={};scene_inputs={};stale_ledgers=set();revalidated_current=set();revision_replays=[];states={};old_event_changes=set();all_applies={};refusals=[];observed={};batch=collections.defaultdict(list);verified=collections.Counter();prior_scene_checks=set()
    ambiguity_control=False;teacher_revision=False;conflict_seen=False;stale_seen=False;proof_stale=False;initial_freeze=None;hold_main=None
    def add_scene(q,r):
        key=(q['ledger'],r['manifest']['world'])
        check_scene_commit(r,q.get('request') if q['op']=='a9x-scene-ingest' else None)
        scenes[key]=r
        if key in scene_inputs:need(scene_inputs[key]['manifest']==r['manifest'],'readback manifest differs')
    def live(s):
        return not any(x in stale_ledgers for x in s['dependencies']) and not any(x['id'] in old_event_changes for x in s['root']['source_pins']) and not proof_stale
    def is_active(s):return live(s) and s['status']['activation'] is not None
    def expected_measurement(s,q,r):
        req=q['request'];scene=scenes[req['ledger'],req['world']];ss=scene_world(scene_from_receipt(scene),req['raw'])
        need(ss is not None,'accepted measurement lacks valid grounded signature')
        regions,w=ss;need(w in TRAIN and req['raw']==s['root']['raw'],'measurement raw or signature not frozen')
        label=req['label'];teacher_id=req['teacher']['id'];p=req['teacher']['payload']
        # A challenge may deliberately inject a counter-label; ordinary teaching must independently equal simulator truth.
        if q['op']=='a9y-observe':need(label==teacher(req['raw'],w),'active teacher simulator label mismatch')
        need(json.loads(p)=={'schema':'a9y-simulator-label-v1','ledger':req['ledger'],'world':req['world'],'raw':req['raw'],'label':label,'scene_artifact_sha256':scene['scene_digest']} and hashlib.sha256(p.encode()).hexdigest()==req['teacher']['sha256'],'teacher digest mismatch')
        old=s['status'];e=r['events'][-1]
        normalized=dict(req);normalized.setdefault('supersedes',None)
        need(e['request']==normalized and e['scene']==scene and e['world_signature']==list(w) and e['index']==TRAIN.index(w) and e['challenge']==(q['op']=='a9y-challenge'),'accepted event differs from observed exact request')
        check_binding_inventory(e['binding_inventory'],req['raw'],scene)
        need(e['binding']==e['binding_inventory']['bindings'][0] and e['binding']['frame']==s['root']['frame'],'event binding mismatch')
        need(e['prior_learning_sha256']==learning_digest_wire(old),'event prior learning commitment mismatch')
        s['vs'].add(TRAIN.index(w),label,teacher_id,req.get('supersedes'),q['op']=='a9y-challenge')
        s['history'].append(e);s['dependencies'].add(req['ledger'])
    def inspect_query(q,r,s):
        check_receipt(r)
        if 'model_inventory' not in r:
            need(r.get('answer') is None,'unverified query produced positive authority')
            return None
        need(is_active(s),'query exposed live authority with inactive/stale dependency')
        a=s['status']['activation'];models=[x[1] for x in s['vs'].reconstruct()[0]]
        need([wire_model(x)for x in r['model_inventory']]==models,'query lost raw models')
        need(r['activation_version']==a['version'] and r['history_sha256']==a['history_sha256'] and r['root_sha256']==a['root_sha256'] and r['operator_sha256']==a['operator_sha256'] and r['source_pin_sha256']==digest(s['root']['source_pins']),'query source/procedure/history pin mismatch')
        scene=scenes[q['ledger'],q['world']]
        need(scene['ledger']==q['ledger'] and (q['ledger'] not in stale_ledgers or q['ledger'] in revalidated_current),'query used stale scene')
        answer,world=expected_query(r,q['raw'],scene,models,tables)
        if q['op']=='a9y-apply':
            need(r['scene_digest']==scene['scene_digest'] and r['scene_evidence']==scene['evidence'] and r['scene_revision']==scene['revision'] and r['scene_revision_digest']==scene['revision_digest'],'actual query grounding commitment mismatch')
            need(r['world_signature']==world and r['answer']==(answer(world) if world is not None else None),'actual query consensus mismatch')
        else:
            need(r['alias_scene_digest']==scene['scene_digest'] and r['actual_a8_occupancy_attested_for_batch'] is False,'typed signature batch overclaims A8 grounding')
            need(r['count']==len(q['worlds'])==len(r['results']),'batch result denominator mismatch')
            for w,x in zip(q['worlds'],r['results']):
                need(w==x['world'] and answer(w)==x['answer'],'typed batch consensus differs')
        return answer
    for row in rows:
        q=response=None;q=row['request'];response=row['response'];op=q['op'];r=response.get('result')
        if not response.get('ok'):
            refusals.append({'sequence':row['sequence'],'op':op,'error':response.get('error')});continue
        need(isinstance(r,dict),'unexpected actual RPC result')
        if op=='a9x-procedure-inventory':
            inv=r;tables,exclusions=check_inventory(inv);ops=inv['operators']
        elif op=='a9y-source-pin':
            need(inv is not None,'prior source pin precedes proof inventory')
            need(r['operator_inventory_sha256']==inv['inventory_sha256'] and r['dependency_record_generation_sha256']==inv['dependency_record_generation_sha256'],'source pin proof generation differs')
            pins[q['id']]=r;pin_audits.append(prior_pin_replay(r,ops,tables))
        elif op in ('a9x-scene','a9x-scene-ingest'):
            if 'scene_digest' in r:
                if op=='a9x-scene-ingest':scene_inputs[q['ledger'],r['manifest']['world']]=q['request']
                add_scene(q,r)
            elif r.get('status')=='partial_observation_retained':stale_ledgers.add(q['ledger'])
        elif op=='a9x-event-challenge':
            old_event_changes.add(q['id'])
        elif op in ('procedural-challenge','procedure-promote'):
            proof_stale=True
        elif op=='evidence-apply':
            ledger=q['id'];stale_ledgers.add(ledger);revalidated_current.discard(ledger)
            keys=[key for key in scenes if key[0]==ledger]
            need(len(keys)==1,'actual amendment old scene receipt missing or ambiguous')
            key=keys[0];old_scene=scenes[key];current=replay_evidence_mutation(old_scene,q['mutation'],r)
            revision_replays.append({'sequence':row['sequence'],'op':q['mutation']['op'],'previous_revision':old_scene['revision'],'current_revision':r['revision'],'current_valid':current is not None,'current_scene_digest':current['scene_digest']if current else None,'current_empty_class':not any(current['classes'].values())if current else None})
            if current is not None:
                scenes[key]=current;revalidated_current.add(ledger)
        elif op=='a9y-start':
            need(r['status']=='inquiry' and inv is not None,'actual factor start not valid')
            ps=[pins[x] for x in q['source_ids']]
            need(r['source_pins']==ps and r['operators']==ops and r['raw']==q['raw'] and len(ps)==3,'factor root pin inventory mismatch')
            scene=scenes[q['ledger'],q['world']];need(r['root_scene']==scene,'factor root scene mismatch')
            check_binding_inventory(r['root_binding_inventory'],q['raw'],scene)
            need(r['frame']==r['root_binding_inventory']['bindings'][0]['frame'],'factor root binding frame mismatch')
            regions=scene_world(scene_from_receipt(scene),q['raw'])[0]
            alternatives,models=structural(ps,tables);ex=extension(models,regions,tables)
            need(ex is not None and [wire_alt(x)for x in r['structural']['alternatives']]==alternatives,'complete raw structural alternatives differ')
            need([wire_model(x)for x in r['structural']['models']]==models,'complete retained raw models differ')
            need([wire_extension(x)for x in r['extension']]==ex,'complete raw extension alternatives differ')
            need(typed_digest(typed_root(r,q['source_ids']))==r['root_sha256'],'typed root hash mismatch')
            vs=VersionSpace(ex,regions,tables)
            states[q['id']]={'root':r,'status':r,'vs':vs,'history':[],'dependencies':{q['ledger']}|{p.get('root_scene_ledger','') for p in ps}|{e['ledger']for p in ps for e in p['history']},'prior_version':None,'activation_count':0}
            check_status(r,r,[],vs)
            if q['raw']==EXT:
                need(hold_main is None,'repeated main model root')
                hold_main=q['id']
        elif op in ('a9y-status','a9y-next','a9y-observe','a9y-challenge','a9y-activate'):
            s=states[q['id']]
            if 'source_pins' not in r:
                need(r.get('answer') is None,'unverified factor state claims authority')
                if not live(s):stale_seen=True
                refusals.append({'sequence':row['sequence'],'op':op,'status':r.get('status')});continue
            if op in ('a9y-observe','a9y-challenge'):expected_measurement(s,q,r)
            check_status(r,s['root'],s['history'],s['vs'],not live(s))
            if r['activation'] is not None:
                need(live(s),'stale activation retained')
                version=r['activation']['version']
                if s['prior_version'] is not None and version!=s['prior_version']:
                    need(version==s['prior_version']+1,'activation version jumped')
                    teacher_revision=True
                s['prior_version']=version
                if op=='a9y-activate':s['activation_count']+=1
                if q['id']==hold_main and initial_freeze is None:initial_freeze=r
            elif r.get('status')=='contradictory_or_no_surviving_program':conflict_seen=True
            s['status']=r
        elif op in ('a9y-apply','a9y-batch'):
            s=states[q['id']]
            pred=inspect_query(q,r,s)
            if pred is None:
                if not live(s):stale_seen=True
                refusals.append({'sequence':row['sequence'],'op':op,'status':r.get('status')})
            elif r.get('status')=='abstain_model_disagreement':
                world=r['world_signature'];vals={predict(candidate(c),world,tables) for c in r['candidate_inventory']}
                need(vals=={True,False} and r['answer'] is None,'genuine competing factor programs did not refuse')
                ambiguity_control=True
            elif str(r.get('status','')).startswith('abstain'):refusals.append({'sequence':row['sequence'],'op':op,'status':r.get('status')})
            if op=='a9y-apply':
                key=(q['id'],q['ledger'],q['world'],q['raw']);all_applies.setdefault(key,[]).append(r)
                if q['id']==hold_main and q['raw'] in HOLD and r.get('world_signature') is not None and len(r['world_signature'])==4 and not str(q['world']).startswith('a9y-control'):
                    f=HOLD.index(q['raw']);idx=TEST.index(tuple(r['world_signature']))
                    if (f,idx) in fixed_design():
                        sk=(f,idx);x={'key':key,'response':r,'teacher':teacher(q['raw'],TEST[idx])}
                        need(sk not in observed or observed[sk]==x,'physical result changed in same frozen test context')
                        observed[sk]=x
            elif q['id']==hold_main and q['raw'] in HOLD and all(len(w)==4 for w in q['worlds']):
                f=HOLD.index(q['raw'])
                for w,x in zip(q['worlds'],r['results']):batch[f].append((tuple(w),teacher(q['raw'],w),x['answer']))
        elif op=='a9y-verify':
            key=(q['id'],q['ledger'],q['world'],q['raw']);need(q['receipt'] in all_applies.get(key,[]),'verified imported receipt not present in audit')
            need(r['receipt_sha256']==q['receipt']['receipt_sha256'] and r['answer']==q['receipt']['answer'],'exact verify response differs')
            verified[key]+=1
    # Compare independent prior teacher histories to actual cold scene calls.
    for p in pins.values():
        key=(p.get('root_scene_ledger'),p.get('root_scene_world'))
        if key in scenes:
            s=scenes[key];need(s['scene_digest']==p['root_scene_digest'] and s['revision']==p['root_scene_revision'] and s['revision_digest']==p['root_scene_revision_digest'],'prior root scene pin mismatch')
            prior_scene_checks.add(key)
        for e in p['history']:
            key=(e['ledger'],e['world'])
            if key not in scenes:continue
            s=scenes[key];need(s['scene_digest']==e['scene_digest'] and s['revision']==e['scene_revision'] and s['revision_digest']==e['scene_revision_digest'],'prior history scene digest mismatch')
            projected=scene_world(scene_from_receipt(s),e['raw'])
            need(projected is not None and projected[1]==tuple(e['world_signature']),'prior history scene projected signature differs')
            prior_scene_checks.add(key)
    outcomes=[]
    for f,raw in enumerate(HOLD):
        entries=batch[f];need([w for w,y,x in entries]==list(TEST[:len(entries)]),'heldout typed worlds omitted/reordered/duplicated')
        outcomes.append({'raw':raw,'typed_denominator':len(TEST),'typed_checked':len(entries),'typed_correct':sum(y==x for w,y,x in entries),'typed_answered':sum(x is not None for w,y,x in entries),'typed_wrong_answered':sum(x is not None and x!=y for w,y,x in entries),'typed_rows_sha256':digest(entries),'observed_distinct':sum(a==f for a,b in observed),'observed_correct':sum(x['response']['answer']==x['teacher']for(a,b),x in observed.items() if a==f)})
    cold_checked=[]
    cold_path=out/'learned-cold'/'RPC-RECORDS.jsonl'
    if cold_path.exists():
        for row in read_rows(cold_path):
            q=row['request'];response=row['response'];r=response.get('result')
            if q['op']=='a9y-apply':
                key=(q['id'],q['ledger'],q['world'],q['raw'])
                need(response['ok'] and any(x==r for x in all_applies[key]),'independent cold application receipt differs')
                cold_checked.append(key)
            elif q['op']=='a9y-verify':
                need(response['ok'],'independent cold verification rejected')
    branch_ambiguity=None;branch_teaching=None;branch_procedure=None
    if (out/'model-disagreement'/'RPC-RECORDS.jsonl').exists():
        branch_ambiguity=audit_run(out/'model-disagreement',partial=True,inventory_hint=inv)
        ambiguity_control=branch_ambiguity['genuine_factor_disagreement']
    if (out/'stale-teaching'/'RPC-RECORDS.jsonl').exists():
        branch_rows=read_rows(out/'stale-teaching'/'RPC-RECORDS.jsonl')
        need(len(branch_rows)==3,'stale teaching branch exact denominator')
        ss,mutation,query=branch_rows
        scene=ss['response']['result'];check_scene_commit(scene)
        need(scene in [e['scene']for e in initial_freeze['events']],'stale teaching branch corrected unrelated scene')
        need(mutation['request']['id']==scene['ledger'] and mutation['response']['ok'] and mutation['request']['mutation']['op']=='correct','stale teacher did not actually correct observation')
        revised=replay_evidence_mutation(scene,mutation['request']['mutation'],mutation['response']['result'])
        need(revised is not None and revised['scene_digest']!=scene['scene_digest'],'actual teaching correction did not revise pinned scene')
        r=query['response']['result'];check_receipt(r)
        need(query['request']['op']=='a9y-apply' and r.get('answer') is None and 'stale' in r.get('reason',''),'stale teaching dependency was not refused')
        branch_teaching=True
    if (out/'stale-procedure'/'RPC-RECORDS.jsonl').exists():
        branch_rows=read_rows(out/'stale-procedure'/'RPC-RECORDS.jsonl')
        need(len(branch_rows)==4,'stale procedure branch exact denominator')
        before,challenge,after,query=branch_rows
        inv_before=before['response']['result'];inv_after=after['response']['result']
        _,_=check_inventory(inv_before);_,_=check_inventory(inv_after,min_ops=1)
        need(challenge['request']['op']=='procedural-challenge' and challenge['response']['ok'],'operative procedural challenge not accepted')
        opid='a9j:'+challenge['request']['id']
        need(opid in [x['id']for x in inv_before['operators']] and opid not in [x['id']for x in inv_after['operators']] and inv_before['dependency_record_generation_sha256']!=inv_after['dependency_record_generation_sha256'],'procedure challenge did not alter complete operative inventory')
        r=query['response']['result'];check_receipt(r)
        need(query['request']['op']=='a9y-apply' and r.get('answer') is None,'stale procedure dependency retained authority')
        branch_procedure=True
    controls=check_control_records(rows) if hold_main else {}
    freeze_verified=check_freeze(out,rows,initial_freeze,states[hold_main]['root'],pin_audits)if hold_main else False
    complete=(sum(x['typed_checked']for x in outcomes)==17730 and set(observed)==set(fixed_design()) and set(x['key']for x in observed.values()).issubset(cold_checked) and all(verified[x['key']] for x in observed.values()))
    if not partial:
        need(complete,'full finite/actual/cold denominator gate incomplete')
        need(freeze_verified,'source/acquisition freeze integrity not verified')
        need(all(controls.values()),'actual control missing/refused incorrectly: '+str([k for k,v in controls.items()if not v]))
        need(len(prior_scene_checks)>=32,'not all prior root and teaching scene receipts independently audited')
        need(initial_freeze is not None and hold_main is not None and set(initial_freeze['learning']['alive'][0])=={'model_index','model','program','acquired_role','acquired_phrase'},'main acquisition freeze absent')
        need(ambiguity_control and teacher_revision and conflict_seen and stale_seen and branch_teaching and branch_procedure,'revision/ambiguity/conflict/stale control incomplete')
        need(all(x['typed_correct']==x['typed_denominator'] and x['observed_correct']==4 for x in outcomes),'authored pilot exact-answer gate missed')
    return {
        'schema':'a9y-independent-actual-post-audit-v1','actual_rpc_count':len(rows),'operator_count':len(ops or []),'operator_exclusions':exclusions,
        'prior_pins_replayed':pin_audits,'actual_prior_scene_receipts_checked':len(prior_scene_checks),'prior_program_proof_inventory_commitments_verified':inv is not None,
        'main_structural_alternatives':len(states[hold_main]['root']['structural']['alternatives']) if hold_main else 0,'main_structural_models':len(states[hold_main]['root']['structural']['models'])if hold_main else 0,
        'main_raw_extension_models':len(states[hold_main]['root']['extension'])if hold_main else 0,'main_acquired_survivors':len(initial_freeze['learning']['alive'])if initial_freeze else 0,
        'main_active_labels':initial_freeze['event_count']if initial_freeze else 0,'exact_raw_structure_and_version_spaces':bool(states),'frames':outcomes,
        'typed_checked':sum(x['typed_checked']for x in outcomes),'typed_correct':sum(x['typed_correct']for x in outcomes),'physical_checked':len(observed),'cold_distinct_verified':len(set(cold_checked)),
        'freeze_verified':freeze_verified,'amended_A8_revision_replays':revision_replays,'exact_control_checks':controls,'actual_refusals':len(refusals),'refusals':refusals,'teacher_revision':teacher_revision,'conflict_seen':conflict_seen,'stale_seen':stale_seen,'genuine_factor_disagreement':ambiguity_control,
        'full_denominator_checked':complete,'ambiguity_branch':branch_ambiguity,'stale_teaching_branch':branch_teaching,'stale_procedure_branch':branch_procedure,'human_semantics_acquired':False,'independent_human_test':False,'world_commitment':False,
        'limits':'Verified actual Store wire commitments, finite raw inventories and independent point-scene replay; did not rerun each prior Lean/formal proof externally or establish real-world sensor authenticity.'
    }


def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('out',type=Path,nargs='?');parser.add_argument('--allow-partial',action='store_true');parser.add_argument('--self-test',action='store_true');a=parser.parse_args()
    if a.self_test:result=self_test()
    else:
        need(a.out is not None,'actual run output directory required')
        result=audit_run(a.out,a.allow_partial)
    print(json.dumps(result,sort_keys=True,indent=2))
if __name__=='__main__':main()
