"""Second independent A9z oracle and future Store output auditor.

No calls/imports to the authored oracle, staged Rust learner, or integration
driver. Complete signatures are simulation fixtures. Actual A8 evidence is
audited separately by evidence_audit and never equated to signature batches.
"""
from functools import lru_cache
import argparse
import collections
import hashlib
import itertools as I
import json
from pathlib import Path
import re
from evidence_audit import project,scope_views,require,h,InvalidEvidence

BASE=("Did each moss token return to the yard?","Did any moss token enter the yard?","Did any moss token leave the yard?","Did no moss token return to the yard?")
NEW="Did any moss token leave and return to the yard during the window?"
HOLD=tuple(f"Did {q} silver tile leave and return to the north bay during the watch?"for q in ('each','any','no'))
WINDOWS=((0,4),(1,3))
PROGRAMS=((False,),(True,),(False,False),(False,True),(True,False),(True,True))
MASKS=tuple(I.product((-1,0,1),repeat=3))
FROZEN=Path(__file__).resolve().parents[2]/'a9z-interval-events'/'AUTHORED-RESULTS.json'

def canonical(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
def digest(x):return hashlib.sha256(canonical(x)).hexdigest()

def pool(length,sizes):
    low=1<<length
    for n in sizes:
        for w in I.combinations_with_replacement(range(low*2),n):
            if w[-1]>=low:yield w
TRAIN=tuple(pool(4,(1,2,3)))
POINT_TRAIN=tuple(pool(3,(1,2,3)))
require(len(TRAIN)==5576 and len(POINT_TRAIN)==804,'exact authored training populations')

def valid_world(w,length):return 1<=len(w)<=4 and all(type(x)is int and 0<=x<1<<(length+1)for x in w) and any(x&(1<<length)for x in w)
def op_tables(ops):
    require(0<len(ops)<=32,'raw operator count bound')
    res={}
    for o in ops:
        k=o['id'];t=o['table']
        require(k not in res and bool(k) and bool(o['evidence_id']) and len(t)==14 and all(type(x)is bool for x in t),'duplicate or malformed raw proof-linked operator')
        res[k]=tuple(tuple(t[sum(j+1 for j in range(1,r))+n]for n in range(r+1))for r in range(1,5))
    return res

def table_completion(table,r,k,u):
    require(0<=r<=4 and 0<=k<=k+u<=r,'finite count domain')
    counts=list(range(k,k+u+1))if r else []
    values=[table[r-1][n]for n in counts]
    possible=set(values)
    return {'restrictor':r,'known_true':k,'unknown':u,'possible_counts':counts,'outcomes':values,'answer':next(iter(possible))if len(possible)==1 else None}

def program_key(p):
    require(isinstance(p,dict) and set(p)=={'steps'} and len(p['steps'])in (1,2) and all(x in ('away','toward')for x in p['steps']),'invalid typed interval AST')
    return tuple(x=='toward'for x in p['steps'])
def program_wire(p):return {'steps':['toward'if x else'away'for x in p]}
def hypothesis_key(x):
    return x['source_model_index'],x['training_operator_id'],tuple(x['interval_phrase']),program_key(x['program'])
def hypothesis_wire(h):
    i,o,t,p=h
    return {'source_model_index':i,'training_operator_id':o,'interval_phrase':list(t),'program':program_wire(p)}

@lru_cache(maxsize=256)
def trace_events(x,a,b):
    # Bit differences at adjacent ticks yield typed direction bits.
    transitions=(x^(x<<1)) & (((1<<(b+1))-1)^((1<<(a+1))-1))
    return tuple((t,bool(x&(1<<t)))for t in range(a+1,b+1)if transitions&(1<<t))
@lru_cache(maxsize=2048)
def trace_predicate(program,x,a,b):
    # Evaluate by enumerating every ordered distinct witness subsequence.
    # This is deliberately not the learner's greedy state matcher.
    es=trace_events(x,a,b)
    return any(tuple(v for t,v in chunk)==program for chunk in I.combinations(es,len(program)))
@lru_cache(maxsize=128)
def teacher_resident(x,a,b):
    # Independently find a later return after an actual exit. Simulated
    # occupancy at every declared integer clock tick, not external facts.
    states=[bool(x&(1<<i))for i in range(b+1)]
    exit_indices=[t for t in range(a+1,b+1) if states[t-1]and not states[t]]
    return any(not states[j-1] and states[j] for i in exit_indices for j in range(i+1,b+1))
def teacher(raw,w,length,a,b):
    require(valid_world(w,length),'teacher signature outside domain')
    vals=[teacher_resident(x%(1<<length),a,b)for x in w if x&(1<<length)]
    if raw in (NEW,HOLD[1]): return any(vals)
    if raw==HOLD[0]:return all(vals)
    if raw==HOLD[2]:return not any(vals)
    raise InvalidEvidence('unsupported authored teacher utterance')

def trace_tables(length,a,b):
    require(length in (4,5) and 0<=a<b<length,'finite interval window bounds')
    return {p:tuple(trace_predicate(p,x,a,b) for x in range(1<<length))for p in PROGRAMS}

def finite_prediction(world,op,program,tables,trajectories,length):
    require(valid_world(world,length),'complete signature outside frozen domain')
    r=0;n=0;member=1<<length
    for x in world:
        if x&member:r+=1;n+=trajectories[program][x&(member-1)]
    return tables[op][r-1][n]
def agree(values):
    values=set(values)
    return next(iter(values))if len(values)==1 else None

def token_spans(raw):
    # Independent character scanner. No case folding or punctuation deletion.
    require(isinstance(raw,str) and 0<len(raw.encode())<=1024,'raw input byte bound')
    spans=[];start=None;byte=0
    for c in raw:
        end=byte+len(c.encode())
        if c=='_'or c.isalnum():
            if start is None:start=byte
        else:
            if start is not None:spans.append((start,byte));start=None
            if not c.isspace():spans.append((byte,end))
        byte=end
    if start is not None:spans.append((start,byte))
    require(0<len(spans)<=16,'raw token cap')
    b=raw.encode()
    return [(b[a:z].decode(),(a,z))for a,z in spans]

def alias_inventory(raw,aliases,interval=True):
    ts=token_spans(raw);words=[x for x,s in ts]
    require(0<len(aliases)<=128 and len({canonical(a)for a in aliases})==len(aliases),'alias inventory bound or duplicate')
    hits=[]
    for a in aliases:
        require(a['identity'] and a['evidence_id'],'unpinned alias')
        if a['kind']=='interval':
            end=a['endpoints'];require(end is not None and len(end)==2 and 0<=end[0]<end[1]<=20,'bad interval alias endpoints')
        else:require(a['kind']in ('class','place') and a['endpoints'] is None,'bad alias kind')
        if not interval and a['kind']=='interval':continue
        pats=[x for x,s in token_spans(a['phrase'])]
        for i in range(len(ts)-len(pats)+1):
            j=i+len(pats)
            if words[i:j]==pats:hits.append({'alias':a,'token_span':[i,j],'byte_span':[ts[i][1][0],ts[j-1][1][1]]})
    require(len(hits)<=256,'complete alias hit cap')
    # Preserve all raw covers. Rust's derived ordering starts with alias
    # (phrase, anchor enum class/place/interval, identity, evidence ID, endpoints).
    def hit_key(x):
        a=x['alias'];return (a['phrase'],('class','place','interval').index(a['kind']),a['identity'],a['evidence_id'],tuple(a['endpoints']or()),tuple(x['token_span']),tuple(x['byte_span']))
    hits.sort(key=hit_key)
    kinds=('class','place','interval')if interval else ('class','place')
    groups=[[x for x in hits if x['alias']['kind']==k]for k in kinds]
    covers=[]
    for combo in I.product(*groups):
        if len({x['alias']['identity']for x in combo})!=len(combo)or any(x['token_span'][1]>y['token_span'][0]for x,y in zip(combo,combo[1:])):continue
        c,p=combo[:2];left=words[:c['token_span'][0]];mid=words[c['token_span'][1]:p['token_span'][0]]
        if not left or not mid:continue
        if interval:
            i=combo[2];suffix=words[p['token_span'][1]:i['token_span'][0]];tail=words[i['token_span'][1]:]
            if suffix!=['during','the']or tail!=['?']:continue
            covers.append({'before_class':left,'between_class_place':mid,'tail':tail,'class_id':c['alias']['identity'],'place_id':p['alias']['identity'],'interval_id':i['alias']['identity'],'endpoints':i['alias']['endpoints'],'class_alias':c['alias'],'place_alias':p['alias'],'interval_alias':i['alias']})
        else:
            covers.append({'before_class':left,'between_class_place':mid,'tail':words[p['token_span'][1]:]})
        require(len(covers)<=4096,'all alias covers exceed bound')
    refusal=None if len(hits)==len(kinds)and len(covers)==1 else 'ambiguous_missing_or_extra_alias_cover'
    return {'hits':hits,'bindings':covers,'refusal':refusal}
def exact_frame(raw,aliases,interval=True):
    inv=alias_inventory(raw,aliases,interval)
    require(inv['refusal']is None,'unresolved grounded alias cover')
    return inv['bindings'][0]

def phrase_at(region,pre,suf):
    n=len(region)-len(suf)
    if len(region)<=len(pre)+len(suf)or region[:len(pre)]!=pre or region[n:]!=suf:return None
    return tuple(region[len(pre):n])
def decode_model(m,f,allow_swap=False):
    s=m['shape'];require(allow_swap or not s['swap'],'unsupported swapped interval role')
    if s['tail']!=f['tail']:return None
    a=phrase_at(f['before_class'],s['prefix0'],s['suffix0']);b=phrase_at(f['between_class_place'],s['prefix1'],s['suffix1'])
    if a is None or b is None:return None
    return (b,a)if s['swap']else(a,b)
def model_maps(m,tables):
    q={tuple(k):v for k,v in m['q']};t={tuple(k):tuple(v)for k,v in m['t']}
    require(len(q)==len(m['q'])and len(t)==len(m['t'])and q and t and sorted(q)==[tuple(k)for k,v in m['q']]and sorted(t)==[tuple(k)for k,v in m['t']],'malformed raw factor map')
    require(all(k and v in tables for k,v in q.items())and all(k and v in MASKS for k,v in t.items()),'stale model factor ID/mask')
    return q,t

def actual_hypotheses(models,frame,operators):
    tables=op_tables(operators)
    require(0<len(models)*6<=4096,'complete raw candidate bound')
    rows=[]
    for i,m in enumerate(models):
        source=m['source_raw_candidates']
        require(0<len(source)<=3 and all(c['operator_id']in tables and tuple(c['mask'])in MASKS for c in source),'stale source candidate')
        q,t=model_maps(m,tables);keys=decode_model(m,frame)
        require(keys is not None and keys[0]in q and keys[1]not in t,'unsupported retained model/new interval phrase')
        a,b=keys;rows.extend((i,q[a],b,p)for p in PROGRAMS)
    return rows

def interpretations(models,alive,frame,operators):
    tables=op_tables(operators);ops={o['id']:o for o in operators}
    require(0<len(models)<=4096 and 0<len(alive)<=4096 and len(set(alive))==len(alive),'exact nonempty raw interpretations')
    result=[]
    for hyp in alive:
        i,training_id,phrase,p=hyp
        require(0<=i<len(models) and p in PROGRAMS and training_id in tables and phrase,'invalid active hypothesis')
        m=models[i];q,t=model_maps(m,tables)
        require(training_id in q.values(),'active training operator source disappeared')
        decoded=decode_model(m,frame)
        row={'hypothesis':hypothesis_wire(hyp),'q_phrase':None,'t_phrase':None,'operator_id':None,'operator_evidence_id':None,'refusal':None}
        if decoded is None:row['refusal']='literal_scaffold_mismatch'
        else:
            a,b=decoded;row.update(q_phrase=list(a),t_phrase=list(b))
            if b!=phrase:row['refusal']='unknown_interval_factor'
            elif a not in q:row['refusal']='unknown_count_factor'
            else:row.update(operator_id=q[a],operator_evidence_id=ops[q[a]]['evidence_id'])
        result.append(row)
    return result

class AttentionAudit:
    """Complete raw hypotheses; quotient only for max-min attention."""
    def __init__(self,candidates,worlds,vector):
        self.candidates=tuple(candidates);self.worlds=tuple(worlds);self.vectors=tuple(tuple(vector(c))for c in candidates)
        require(0<len(self.candidates)<=4096 and len(set(self.candidates))==len(self.candidates) and all(len(v)==len(worlds)and all(type(x)is bool for x in v)for v in self.vectors),'bad raw hypothesis inventory')
    def state(self,events):
        require(len(events)<=64,'active event budget')
        inactive={e.get('supersedes')for e in events if e.get('supersedes')is not None};labels={}
        for e in events:
            if e['id']in inactive:continue
            i,y=e['index'],e['label'];require(type(i)is int and 0<=i<len(self.worlds)and (type(y)is bool or y is None),'bad measurement')
            prev=labels.get(i);require(prev is None or y is None or prev==y,'conflicting active teacher evidence')
            if y is not None or i not in labels:labels[i]=y
        alive=[i for i,v in enumerate(self.vectors)if all(y is None or v[j]==y for j,y in labels.items())]
        require(bool(alive),'every raw model contradicted')
        classes=set(self.vectors[i]for i in alive)
        if len(events)>=64 or len(classes)<=1:next_index=None
        else:
            best=0;next_index=None
            for i,column in enumerate(zip(*classes)):
                if i in labels:continue
                yes=sum(column);score=min(yes,len(classes)-yes)
                if score>best:best=score;next_index=i
        both={y for y in labels.values()if y is not None}=={True,False}
        return {'alive':[self.candidates[i]for i in alive],'next':next_index,'behavior_classes':len(classes),'raw_candidates':len(self.candidates),'measured':len(labels),'both_polarities':both,'eligible':len(classes)==1 and next_index is None and both}
    def replay(self,events):
        prefix=[]
        for e in events:
            require(e['id']not in {x['id']for x in prefix},'duplicate immutable teacher ID')
            old=e.get('supersedes')
            if old is not None:
                previous=next((x for x in prefix if x['id']==old),None)
                require(e.get('challenge')and previous is not None and previous['index']==e['index']and old not in {x.get('supersedes')for x in prefix},'invalid explicit supersession')
            if not e.get('challenge'):
                require(old is None and self.state(prefix)['next']==e['index'],'historical active selection differs')
            prefix.append(e)
        return self.state(prefix)
    def acquire(self,judge):
        events=[];history=[]
        while (before:=self.state(events))['next']is not None:
            i=before['next'];y=judge(self.worlds[i]);events.append({'id':str(len(events)),'index':i,'label':y})
            after=self.state(events)
            history.append((i,y,len(before['alive']),len(after['alive']),before['behavior_classes']))
        require(self.replay(events)['eligible'],'incomplete exact active attention or both polarities absent')
        return self.state(events)['alive'],history

def interval_attention(hypotheses,operators):
    tables=op_tables(operators);tr=trace_tables(4,0,3)
    @lru_cache(maxsize=2048)
    def vector(oid,p):return tuple(finite_prediction(w,oid,p,tables,tr,4)for w in TRAIN)
    return AttentionAudit(hypotheses,TRAIN,lambda h:vector(h[1],h[3]))
def verify_learning(receipt,hyps,operators,events):
    expect=interval_attention(hyps,operators).replay(events)
    expect['alive']=[hypothesis_wire(x)for x in expect['alive']]
    require(receipt==expect,'actual active version space or exact max-min choice mismatch')
    return expect

def grounded_aliases(scene):
    mf=scene['evidence'][0];m=scene['manifest'];out=[]
    for i,a in enumerate(m['aliases']):
        pin=h([scene['ledger'],scene['revision_digest'],mf,i,a])
        endpoints=None
        if a['kind']=='interval':
            row=next(x for x in m['intervals']if x['id']==a['id']);endpoints=[row['start'],row['end']]
        out.append({'phrase':a['text'],'kind':a['kind'],'identity':a['id'],'evidence_id':pin,'endpoints':endpoints})
    return out

def verified_scope(scene,frame):
    objs=scope_views(scene,frame['class_id'],frame['place_id'],frame['interval_id'])
    start,end=frame['endpoints']
    actual=next(x for x in scene['manifest']['intervals']if x['id']==frame['interval_id'])
    require((start,end)==(actual['start'],actual['end']),'scope exact time endpoints mismatch')
    pin=h([scene['ledger'],scene['manifest']['world'],scene['revision'],scene['revision_digest'],scene['scene_digest'],frame['class_id'],frame['place_id'],frame['interval_id'],frame['endpoints'],objs])
    return {'scope_pin':pin,'class_id':frame['class_id'],'place_id':frame['place_id'],'interval_id':frame['interval_id'],'start':start,'end':end,'objects':objs}

def complete_signature(scene,frame,length,whole_coverage=True):
    m=scene['manifest'];require(length in (4,5)and m['clock']==[0,length-1],'frozen signature clock')
    class_id=frame['class_id'];place=frame['place_id'];target=m['places'].index(place)==1
    cells=scene['membership'][class_id];require(any(cells.values()),'empty restrictor')
    full_intervals={x['id']for x in m['intervals']if (x['start'],x['end'])==(0,length-1)}
    if whole_coverage:require(frame['interval_id']in full_intervals,'training requires exact whole-clock interval')
    bits=[]
    for o in m['objects']:
        data=scene['objects'][o];cert=next((x for x in data['certificates']if x['interval']in full_intervals and (not whole_coverage or x['interval']==frame['interval_id'])),None)
        if cert is not None:
            start=cert['start_site'];samples=[start];w={x['time']:x for x in data['witnesses']}
            for i in range(1,length):
                if i in w:require(w[i]['from']==samples[-1],'signature transition continuity')
                samples.append(w[i]['to']if i in w else samples[-1])
            require(samples[-1]==cert['end_site'],'signature endpoint mismatch')
        else:
            require(not whole_coverage,'all object whole-clock certificates required')
            samples=[]
            for i in range(length):
                ss=[x for x in data['samples']if x['time']==i]
                possible=[v for v in (False,True)if ss and all(x['present']==(x['site']==v)for x in ss)]
                require(len(possible)==1,'heldout signature requires exact witnessed point or whole-clock coverage')
                samples.append(possible[0])
        x=(int(cells[o])<<length)+sum((1<<i)*int(v==target)for i,v in enumerate(samples))
        bits.append(x)
    return tuple(sorted(bits))

def typed_member_result(obj,p):
    ws=obj['witnesses'];ids=[w['id']for w in ws]
    matches=[chunk for chunk in I.combinations(ws,len(p)) if tuple(w['toward']for w in chunk)==p]
    if matches:
        # First lexicographic witness tuple, equivalent support but independently
        # enumerated all witnesses. Exact receipt includes first such support.
        return {'object_id':obj['object_id'],'value':True,'supporting_witnesses':[w['id']for w in matches[0]],'supporting_coverage':None}
    c=obj['coverage']
    return {'object_id':obj['object_id'],'value':False if c is not None else None,'supporting_witnesses':ids,'supporting_coverage':c['id']if c is not None else None}
def scope_evaluation(scene,scope_pin,models,alive,frame,operators):
    """Actual future Store comparison: consume independently projected A8 scene.

    scope_pin must be separately authenticated by adapter-specific contract.
    Do not treat a caller-provided arbitrary pin as proof of Store origin.
    """
    scope=verified_scope(scene,frame);objects=scope['objects']
    require(scope['scope_pin']==scope_pin,'actual scope pin differs from deterministic evidence commitment')
    actual_interval=next(x for x in scene['manifest']['intervals']if x['id']==frame['interval_id'])
    require(frame['endpoints']==[actual_interval['start'],actual_interval['end']],'raw scoped endpoints not actual manifest')
    tables=op_tables(operators);inv=interpretations(models,alive,frame,operators);rows=[]
    for i in inv:
        if i['operator_id']is None:rows.append({'interpretation':i,'members':[],'completion':None,'answer':None});continue
        p=program_key(i['hypothesis']['program'])
        members=[typed_member_result(o,p)for o in objects if o['member']]
        values=[x['value']for x in members];completion=table_completion(tables[i['operator_id']],len(members),sum(v is True for v in values),sum(v is None for v in values))
        rows.append({'interpretation':i,'members':members,'completion':completion,'answer':completion['answer']})
    return {'scope_pin':scope_pin,'interpretation_evaluations':rows,'answer':agree(x['answer']for x in rows)}
def verify_scope_receipt(receipt,scene,scope_pin,models,alive,frame,operators):
    expected=scope_evaluation(scene,scope_pin,models,alive,frame,operators)
    require(expected==receipt,'actual scoped interpretation, witness or completion inventory differs')
    return expected

def signature_batch(models,alive,frame,ops,length,worlds):
    worlds=list(worlds);require(1<=len(worlds)<=4096 and all(valid_world(w,length)for w in worlds),'finite signature batch bound')
    inv=interpretations(models,alive,frame,ops)
    if any(i['operator_id']is None for i in inv):answers=[None]*len(worlds)
    else:
        pairs={(i['operator_id'],program_key(i['hypothesis']['program']))for i in inv};tab=op_tables(ops);tr=trace_tables(length,*frame['endpoints'])
        answers=[agree(finite_prediction(w,o,p,tab,tr,length)for o,p in pairs)for w in worlds]
    return {'interpretation_inventory':inv,'count':len(worlds),'answers':answers}
def verify_signature_batch(receipt,models,alive,frame,ops,length,worlds):
    expect=signature_batch(models,alive,frame,ops,length,worlds)
    require(receipt==expect,'actual finite batch raw interpretations or outcomes differ')
    return expect

# The authored-only toy source reconstruction below tests the already frozen
# denominator. Actual audit must take exact LIVE proof-linked operator/source
# receipts, not these fixture tables or their IDs.
def toy_operators():
    fs=(lambda r,n:r==n,lambda r,n:n>0,lambda r,n:n==0,lambda r,n:n==1,lambda r,n:n>=2,lambda r,n:2*n>r)
    return [{'id':str(i),'evidence_id':f'authored-proof-{i}','table':[f(r,n)for r in range(1,5)for n in range(r+1)]}for i,f in enumerate(fs)]
def toy_aliases(held=False,window=None):
    rows=[('silver tile'if held else'moss token','class','class'),('north bay'if held else'yard','place','site')]
    if window is not None:rows.append(('watch'if held else'window','interval','interval'))
    return [{'phrase':p,'kind':k,'identity':i,'evidence_id':f'fixture-{i}','endpoints':list(window)if k=='interval'else None}for p,k,i in rows]

def point_teacher(raw,w):
    vals=[tuple(bool(x&(1<<i))for i in range(3))for x in w if x&8]
    if raw==BASE[0]:return all(a and not b and c for a,b,c in vals)
    if raw==BASE[1]:return any(not b and c for _,b,c in vals)
    if raw==BASE[2]:return any(b and not c for _,b,c in vals)
    if raw==BASE[3]:return not any(a and not b and c for a,b,c in vals)
    raise InvalidEvidence('unknown point teacher')
def point_prediction(c,w,tables):
    mask,oid=c
    r=[x for x in w if x&8];n=sum(all(v==0 or bool(x&(1<<i))==(v>0)for i,v in enumerate(mask))for x in r)
    return tables[oid][len(r)-1][n]

def authored_prior():
    ops=toy_operators();tables=op_tables(ops);cand=list(I.product(MASKS,tuple(tables)))
    audit=AttentionAudit(cand,POINT_TRAIN,lambda c:(point_prediction(c,w,tables)for w in POINT_TRAIN))
    live=[];prior=[]
    for raw in BASE:
        alive,history=audit.acquire(lambda w:point_teacher(raw,w))
        live.append(alive)
        prior.append({'raw':raw,'labels':len(history),'surviving_raw':len(alive),'digest':digest(([(m,int(o))for m,o in alive],history))})
    fs=[exact_frame(raw,toy_aliases(),False)for raw in BASE]
    def cuts(regions):
        ref=regions[0];out=[]
        for i,j in I.combinations(range(len(ref)+1),2):
            prefix=ref[:i];suffix=ref[j:]
            if all(phrase_at(r,prefix,suffix)is not None for r in regions):out.append((prefix,suffix))
        return sorted(out,key=lambda a:(len(a[0]),len(a[1])))
    alternatives=[];models=[]
    for (p0,s0),(p1,s1),swap in I.product(cuts([x['before_class']for x in fs]),cuts([x['between_class_place']for x in fs]),(False,True)):
        shape=dict(prefix0=p0,suffix0=s0,prefix1=p1,suffix1=s1,tail=fs[0]['tail'],swap=swap)
        for assigned in I.product(*live):
            m={'shape':shape};q={};t={};ok=True
            for f,(mask,oid)in zip(fs,assigned):
                a,b=decode_model(m,f,allow_swap=True)
                if (a in q and q[a]!=oid)or(b in t and t[b]!=mask):ok=False
                q.setdefault(a,oid);t.setdefault(b,mask)
            alternatives.append((shape,assigned,ok))
            if ok:
                m.update(q=[(list(k),v)for k,v in sorted(q.items())],t=[(list(k),v)for k,v in sorted(t.items())],
                         source_raw_candidates=[{'mask':mask,'operator_id':oid}for mask,oid in assigned[:3]])
                models.append(m)
    require(len(alternatives)==8 and len(models)==4,'authored complete source role/scaffold product differs')
    return models,len(alternatives),prior,ops

def authored_model_digest(models,alive):
    wire=[{'shape':tuple(m['shape'][x]for x in ('prefix0','suffix0','prefix1','suffix1','tail','swap')),
           'q':[(k,int(v))for k,v in m['q']], 't':m['t']}for m in models]
    candidates=[(i,int(oid),PROGRAMS.index(p),t)for i,oid,t,p in alive]
    return digest((wire,candidates))

def row_bytes(world,y,z):
    # Fast exact JSON encoding of compact authored integer-signature rows.
    # This avoids general serialization inside 4.28M-row independent audit.
    bits=b'['+b','.join(str(v).encode()for v in world)+b']'
    js={True:b'true',False:b'false',None:b'null'}
    return b'['+bits+b','+js[y]+b','+js[z]+b']\n'

def full_finite_audit(models,alive,ops,aliases_for=None,actual_batches=None):
    """Audit the six entire populations. Optional actual_batches is an iterator
    of ordered ({window,raw,worlds,result}) records. Only 1..4096 rows/chunk.
    It must supply exact runtime SignatureBatch answers and interpretation
    inventory; ordering is window then raw then frozen signature pool.
    Without batches this runs authored-only second oracle.
    """
    results=[];tab=op_tables(ops)
    actual=iter(actual_batches)if actual_batches is not None else None
    for a,b in WINDOWS:
        tr=trace_tables(5,a,b);target=tuple(teacher_resident(x,a,b)for x in range(32))
        for raw in HOLD:
            aliases=(aliases_for(raw,(a,b))if aliases_for else toy_aliases(True,(a,b)))
            f=exact_frame(raw,aliases)
            inv=interpretations(models,alive,f,ops)
            pairs={(i['operator_id'],program_key(i['hypothesis']['program']))for i in inv if i['operator_id']is not None}
            unresolved=any(i['operator_id']is None for i in inv)
            rows=0;answered=0;correct=0;positive=0;fixed={True:[],False:[]};hh=hashlib.sha256()
            words=pool(5,(4,))
            if actual is None:
                def stream():
                    for w in words:yield w,None,False
            else:
                def stream():
                    count=0
                    while count<714120:
                        c=next(actual,None);require(c is not None,'actual finite denominator incomplete')
                        require(c['raw']==raw and tuple(c['window'])==(a,b),'actual raw/window population order differs')
                        ws=c['worlds'];r=c['result']
                        require(1<=len(ws)<=4096 and r['count']==len(ws)==len(r['answers']) and r['interpretation_inventory']==inv,'actual batch bound/count/raw interpretation inventory differs')
                        for w,z in zip(ws,r['answers']):
                            expected=next(words,None)
                            require(tuple(w)==expected and (z is None or type(z)is bool),'actual finite world order or tri-state malformed')
                            count+=1;yield tuple(w),z,True
                    require(count==714120,'actual finite denominator exceeds fixed group')
            cache={}
            for w,supplied,is_actual in stream():
                # Compute exact candidate and independent teacher once per
                # equal count vector; raw provenance inventory already checked.
                members=[x&31 for x in w if x&32];r=len(members)
                ntruth=sum(target[x]for x in members)
                y=ntruth==r if raw==HOLD[0]else ntruth>0 if raw==HOLD[1]else ntruth==0
                state=(r,tuple(sum(tr[p][x]for x in members)for o,p in sorted(pairs)))
                if state not in cache:
                    cache[state]=None if unresolved else agree(tab[o][r-1][n]for (o,p),n in zip(sorted(pairs),state[1]))
                pred=cache[state]
                if is_actual:require(supplied is pred,'actual complete signature outcome differs from independent oracle')
                else:supplied=pred
                idx=rows;rows+=1;answered+=supplied is not None;correct+=supplied is y;positive+=y
                hh.update(row_bytes(w,y,supplied));v=fixed[y]
                if len(v)<2:v.append(idx)
                else:v[1]=idx
            require(rows==714120 and all(len(v)==2 for v in fixed.values()),'fixed complete denominator or polarity design differs')
            results.append({'raw':raw,'interval':[a,b],'denominator':rows,'answered':answered,'correct':correct,'positive':positive,'negative':rows-positive,'digest':hh.hexdigest(),'sample_indices':{str(k):v for k,v in fixed.items()}})
    if actual is not None:require(next(actual,None)is None,'extra actual batches after frozen population')
    return results

def fixed_24_indices(heldout):
    require(len(heldout)==6,'six fixed heldout groups required')
    return [(g,i,v)for g,r in enumerate(heldout)for v in (False,True)for i in r['sample_indices'][str(v)]]

def authored_audit(full=True):
    frozen=json.loads(FROZEN.read_text());models,structural,prior,ops=authored_prior()
    require(prior==frozen['prior'],'prior author-measured raw active histories differ')
    f=exact_frame(NEW,toy_aliases(False,(0,3)))
    hyps=actual_hypotheses(models,f,ops);audit=interval_attention(hyps,ops)
    alive,history=audit.acquire(lambda w:teacher(NEW,w,4,0,3))
    result={'schema':'a9z-independent-authored-audit-v1','actual_store':False,'independent_human_test':False,
        'structural_product':structural,'structural_survivors':len(models),'interval_candidates':len(hyps),'interval_programs':len(PROGRAMS),'interval_raw_survivors':len(alive),'active_measurements':len(history),'training_denominator':len(TRAIN),'training_pool_digest':digest(TRAIN),'active_history_digest':digest(history),'model_digest':authored_model_digest(models,alive)}
    for k in ('structural_product','structural_survivors','interval_candidates','interval_programs','interval_raw_survivors','active_measurements','training_denominator','training_pool_digest','active_history_digest','model_digest'):require(result[k]==frozen[k],f'authored freeze mismatch: {k}')
    if full:
        results=full_finite_audit(models,alive,ops)
        require(results==frozen['heldout'],'all frozen authored heldout digest/count/index outcomes differ')
        result.update(heldout=results,heldout_outcomes=sum(x['denominator']for x in results),fixed_actual_design=fixed_24_indices(results),actual_observed=0)
        require(len(result['fixed_actual_design'])==24,'fixed actual design incomplete')
    return result

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--quick',action='store_true');a=p.parse_args()
    print(json.dumps(authored_audit(not a.quick),sort_keys=True,indent=2))
if __name__=='__main__':main()
