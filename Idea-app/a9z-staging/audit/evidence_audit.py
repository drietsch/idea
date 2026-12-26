"""Independent A9z evidence verifier for prospective tests and later actual Store receipts.

Inputs must come from the actual Store's evidence_view + immutable artifact
lookup. This code checks supplied wire evidence, not its external authenticity.
No import from the Rust projector, learner, evaluator, or authored oracle.
"""
import collections
import hashlib
import itertools
import json

class InvalidEvidence(ValueError): pass

def require(ok,why):
    if not ok: raise InvalidEvidence(why)
def packed(x): return json.dumps(x,separators=(',',':'),ensure_ascii=False).encode()
def h(x): return hashlib.sha256(packed(x)).hexdigest()
def keys(x,fields):
    require(isinstance(x,dict) and set(x)==set(fields),'record fields mismatch')
    return {f:x[f] for f in fields}
def ident(x):
    return isinstance(x,str) and bool(x) and len(x.encode())<=160 and ':' not in x and not any(ord(c)<32 or 127<=ord(c)<160 for c in x)
def integer(x): return type(x) is int
def uniq(x): return len(x)==len(set(x))
def tag(record):
    require(isinstance(record,dict) and len(record)==1,'A8 tagged record malformed')
    return next(iter(record.items()))
EVENT_FIELDS=('world','predicate','agent','theme','time','recipient')
OBS_FIELDS=('source','artifact','artifact_digest','evidence_locator','event','truth','extent')
SOURCE_FIELDS=('id','world','attestation')
MANIFEST_FIELDS=('ledger','world','objects','classes','places','clock','intervals','aliases')

def typed_event(e):return keys(e,EVENT_FIELDS)
def typed_record(r):
    k,v=tag(r)
    if k=='Observed':
        v=keys(v,OBS_FIELDS);v['event']=typed_event(v['event'])
    elif k=='Source':v=keys(v,SOURCE_FIELDS)
    elif k=='Supersession':v=keys(v,('old','replacement','reason'))
    elif k=='Passage':
        v=keys(v,('document','claim','span','projected','projection_basis','polarity'));v['span']=keys(v['span'],('source','start','end'))
        if v['projected'] is not None:v['projected']=typed_event(v['projected'])
    elif k=='LexicalPrior':v=keys(v,('source','suggestion'))
    else:require(False,'unknown A8 record variant')
    return {k:v}

def typed_manifest(m):
    m=keys(m,MANIFEST_FIELDS)
    m['intervals']=[keys(i,('id','start','end')) for i in m['intervals']]
    m['aliases']=[keys(a,('kind','id','text')) for a in m['aliases']]
    return m

def manifest_check(m,ledger,world):
    m=typed_manifest(m)
    require(m['ledger']==ledger and m['world']==world and ident(ledger) and ident(world),'scope mismatch')
    require(1<=len(m['objects'])<=4 and 1<=len(m['classes'])<=8 and len(m['places'])==2 and 1<=len(m['intervals'])<=8 and 1<=len(m['aliases'])<=64,'manifest inventory bound')
    points=m['clock']
    require(len(points)==2 and all(integer(t)for t in points) and 0<=points[0]<points[1]<=20,'declared clock bound')
    typed=m['objects']+m['classes']+m['places']+[i['id']for i in m['intervals']]
    require(all(ident(x) and x!=world for x in typed) and uniq(typed),'ambiguous typed identity')
    for s in m['intervals']:
        require(integer(s['start']) and integer(s['end']) and points[0]<=s['start']<s['end']<=points[1],'invalid interval endpoint')
    alias_inventory={'class':set(m['classes']),'place':set(m['places']),'interval':{i['id'] for i in m['intervals']}}
    require(uniq([packed(a)for a in m['aliases']]),'duplicate manifest alias')
    for a in m['aliases']:
        require(a['kind'] in alias_inventory and a['id'] in alias_inventory[a['kind']] and isinstance(a['text'],str) and a['text']==a['text'].strip() and 0<len(a['text'].encode())<=160 and not any(ord(c)<32 or 127<=ord(c)<160 for c in a['text']),'invalid alias witness')
    return m

def event(w,p,o,x,t,y=None):return dict(zip(EVENT_FIELDS,(w,p,o,x,t,y)))
def polarity(x):
    require(type(x) is bool,'malformed observation truth bit')
    return ('Positive','WitnessedOccurrence')if x else ('Negative','FullNegativeCoverage')
def typed_payload(p):
    schema=p.get('schema');fields={
      'a9z-interval-manifest-v1':('manifest',),
      'a9z-class-cell-v1':('world','object','class','member'),
      'a9z-site-sample-v1':('world','object','site','time','present'),
      'a9z-directed-transition-v1':('world','object','from','to','time'),
      'a9z-directed-transition-absence-v1':('world','object','from','to','time'),
      'a9z-complete-transition-log-v1':('world','object','places','interval','start','end','start_site','end_site','start_sample_record','end_sample_record','transition_records'),
    }
    require(schema in fields,'unsupported typed interval artifact')
    p=keys(p,('schema',)+fields[schema])
    if schema=='a9z-interval-manifest-v1':p['manifest']=typed_manifest(p['manifest'])
    return p

def expected_observation(p):
    p=typed_payload(p);s=p['schema']
    if s=='a9z-interval-manifest-v1':
        w=p['manifest']['world'];e=event(w,'a9z-interval-manifest',w,w,'a9z-manifest-scope');value=True;loc='manifest'
    elif s=='a9z-class-cell-v1':
        e=event(p['world'],'a9z-class-member',p['object'],p['class'],'a9z-manifest-scope');value=p['member'];loc='class'
    elif s=='a9z-site-sample-v1':
        require(integer(p['time']),'sample time must be integer')
        e=event(p['world'],'a9z-site-sample',p['object'],p['site'],f"tick-{p['time']:02d}");value=p['present'];loc='sample'
    elif s in ('a9z-directed-transition-v1','a9z-directed-transition-absence-v1'):
        require(integer(p['time']),'transition time must be integer')
        e=event(p['world'],'a9z-directed-transition',p['object'],p['from'],f"tick-{p['time']:02d}",p['to']);value=s=='a9z-directed-transition-v1';loc='transition'if value else'transition-absence'
    else:
        require(len(p['places'])==2,'coverage site pair shape')
        e=event(p['world'],'a9z-unlisted-transition',p['object'],p['places'][0],f"interval-{p['interval']}",p['places'][1]);value=False;loc='complete-log'
    return (e,*polarity(value),s,loc)

def active_prefix(ledger,world,view,at=None):
    """Authenticate typed revision digest and immutable correction lineage."""
    require(ident(ledger) and ident(world),'invalid request identity')
    view=keys(view,('schema','revision','revision_digest','records','hypothesis_sets','source_attestation'))
    records=[typed_record(r)for r in view['records']]
    require(view['schema']=='a8-v1' and view['source_attestation']=='caller_supplied_not_independently_authenticated' and integer(view['revision']) and view['revision']==len(records)<=2048 and view['revision_digest']==h(records) and all(ident(x) for x in view['hypothesis_sets']),'A8 revision/schema/hash not exact')
    n=len(records)if at is None else at
    require(integer(n) and 0<n<=len(records),'invalid requested ledger revision')
    if n<len(records):
        k,v=tag(records[n])
        require(not(k=='Supersession' and v['replacement']+1==n),'split correction revision')
    records=records[:n];sources={};inactive=set()
    for i,r in enumerate(records):
        k,v=tag(r)
        if k=='Source':
            require(ident(v['id']) and ident(v['world']) and isinstance(v['attestation'],str) and v['attestation'].strip() and v['id']not in sources,'invalid source registration')
            sources[v['id']]=(i,v)
        elif k=='Supersession':
            old,new=v['old'],v['replacement']
            require(integer(old) and integer(new) and 0<=old<new and new+1==i and old not in inactive and isinstance(v['reason'],str) and v['reason'].strip(),'invalid correction order/lineage')
            kt,ov=tag(records[old]);nt,nv=tag(records[new])
            require(kt==nt=='Observed' and ov['source']==nv['source'] and ov['event']==nv['event'] and ov['artifact_digest']!=nv['artifact_digest'],'correction changed scope/source or lacked new artifact')
            inactive.add(old)
    return records,h(records),sources,inactive

def active_payloads(ledger,world,records,rev_hash,sources,inactive,artifacts):
    """All active typed observations, never passages or inferred conclusions."""
    seen=set();rows=[]
    for i,row in enumerate(records):
        k,o=tag(row)
        if k!='Observed' or i in inactive or o['event']['world']!=world or not o['event']['predicate'].startswith('a9z-'):continue
        event_key=packed(o['event'])
        require(event_key not in seen,'duplicate active event')
        seen.add(event_key)
        require(o['source'] in sources,'unregistered active observation source')
        sid,src=sources[o['source']]
        require(sid<i and src['world']==world,'observation source order/world mismatch')
        d=o['artifact_digest'];require(d in artifacts,'missing immutable artifact')
        a=keys(artifacts[d],('kind','value','links'));v=keys(a['value'],('payload','digest'))
        require(a['kind']=='IdeaEvidenceArtifact' and a['links']=={'LEDGER':f'evidence:{ledger}'} and v['digest']==d and isinstance(v['payload'],str) and 0<len(v['payload'].encode())<=1048576 and hashlib.sha256(v['payload'].encode()).hexdigest()==d,'artifact kind/link/hash/byte mismatch')
        p=typed_payload(json.loads(v['payload']))
        e,t,ext,name,loc=expected_observation(p)
        require((o['event'],o['truth'],o['extent'],o['artifact'],o['evidence_locator'])==(e,t,ext,name,loc),'artifact detached from exact event/truth/extent/locator')
        rec_hash=h(row);src_hash=h(records[sid])
        eref={'id':h([ledger,rev_hash,i,rec_hash,src_hash,d]),'record_id':i,'source':o['source'],'source_record_id':sid,'source_record_sha256':src_hash,'artifact_digest':d,'record_sha256':rec_hash,'locator':loc,'event':o['event'],'truth':t,'extent':ext}
        rows.append((p,eref))
    return rows

def compatible_binary_history(clock,samples,witnesses,certificates,negative=()):
    """Linear relation composition over a two-state alphabet, no trajectory enumeration.

    For each tick encode allowed site states as a 2-bit set. A witness fixes
    both adjacent states; any covered unwitnessed edge forces identity. The
    current relation maps the two possible initial states to all reachable
    current states. Composition is just a bitset union, not the learner.
    """
    lo,hi=clock
    allowed=[3]*(hi-lo+1)
    for s in samples:
        mask=1<<int(s['site']);allowed[s['time']-lo]&=mask if s['present'] else 3^mask
    edges={w['time']:(w['from'],w['to'])for w in witnesses}
    cover=set(itertools.chain.from_iterable(range(c['start']+1,c['end']+1) for c in certificates))
    excluded={(w['time'],w['from'],w['to'])for w in negative}
    state=allowed[0]
    for t in range(lo+1,hi+1):
        car=edges.get(t)
        relation=(car,)if car is not None else ((False,False),(True,True))if t in cover else ((False,False),(False,True),(True,False),(True,True))
        dest=0
        for bit in (False,True):
            # Two rows of an adjacency relation; remove explicitly negated edges.
            outgoing=sum(1<<int(v)for u,v in relation if u==bit and (t,u,v)not in excluded)
            if state&(1<<int(bit)):dest|=outgoing
        state=dest & allowed[t-lo]
    return bool(state)

def verify_object(data,manifest):
    s=data['samples'];w=data['witnesses'];cs=data['certificates'];neg=data['negative_transitions']
    require(len(w)+len(neg)<=32 and uniq([(x['time'],x['site'])for x in s]) and uniq([x['time']for x in w]) and uniq([(x['time'],x['from'],x['to'])for x in neg]) and uniq([x['interval']for x in cs]),'duplicate/incompatible object evidence')
    s.sort(key=lambda x:(x['time'],x['site']));w.sort(key=lambda x:x['time']);neg.sort(key=lambda x:(x['time'],x['from'],x['to']));cs.sort(key=lambda x:x['interval'])
    endpoints={x['record']['record_id']:x for x in s}
    for c in cs:
        rid=c['record']['record_id'];source=c['record']['source']
        for k in ('start','end'):
            x=endpoints.get(c[k+'_sample_record'])
            require(x is not None and x['record']['record_id']<rid and x['record']['source']==source and x['time']==c[k] and x['site']==c[k+'_site'] and x['present'] is True,'coverage endpoint missing active same-source positive sample')
        inside=[x for x in w if c['start']<x['time']<=c['end']]
        require([x['record']['record_id']for x in inside]==c['transition_records'] and all(x['record']['record_id']<rid and x['record']['source']==source for x in inside),'coverage omits/adds/reorders or misattributes active witness')
        chain=[c['start_site']]+[x['to']for x in inside]
        require(chain[-1]==c['end_site'] and [x['from']for x in inside]==chain[:-1],'coverage continuity/end site mismatch')
    require(compatible_binary_history(manifest['clock'],s,w,cs,neg),'no compatible bounded occupancy history')

def project(ledger,world,view,artifacts,at=None):
    records,rev_hash,sources,inactive=active_prefix(ledger,world,view,at)
    active=active_payloads(ledger,world,records,rev_hash,sources,inactive,artifacts)
    manifests=[(p,e)for p,e in active if p['schema']=='a9z-interval-manifest-v1']
    require(len(manifests)==1,'requires exactly one active manifest')
    p,mref=manifests[0];m=manifest_check(p['manifest'],ledger,world)
    membership={c:{}for c in sorted(m['classes'])};objects={o:{'samples':[],'witnesses':[],'negative_transitions':[],'certificates':[]}for o in sorted(m['objects'])}
    scope_by_id={i['id']:i for i in m['intervals']};site={p:bool(i)for i,p in enumerate(m['places'])}
    lo,hi=m['clock'];evidence=[mref]
    for p,r in active:
        schema=p['schema']
        if schema=='a9z-interval-manifest-v1':continue
        evidence.append(r)
        require(p['world']==world and p['object']in objects,'observation object/world outside manifest')
        obj=objects[p['object']]
        if schema=='a9z-class-cell-v1':
            require(p['class']in membership and p['object']not in membership[p['class']],'duplicate or unknown membership cell')
            membership[p['class']][p['object']]=p['member']
        elif schema=='a9z-site-sample-v1':
            require(p['site']in site and lo<=p['time']<=hi,'sample outside declared site/time')
            obj['samples'].append({'record':r,'time':p['time'],'site':site[p['site']],'present':p['present']})
        elif schema in ('a9z-directed-transition-v1','a9z-directed-transition-absence-v1'):
            require(p['from']in site and p['to']in site and p['from']!=p['to'] and lo<p['time']<=hi,'invalid directed transition')
            obj['witnesses' if schema=='a9z-directed-transition-v1'else'negative_transitions'].append({'record':r,'time':p['time'],'from':site[p['from']],'to':site[p['to']]})
        else:
            require(p['places']==m['places'] and p['interval']in scope_by_id and p['start_site']in site and p['end_site']in site,'coverage world/site/interval identity')
            i=scope_by_id[p['interval']]
            require(integer(p['start']) and integer(p['end']) and (p['start'],p['end'])==(i['start'],i['end']) and integer(p['start_sample_record']) and integer(p['end_sample_record']) and all(integer(x)for x in p['transition_records']) and len(p['transition_records'])<=32 and uniq(p['transition_records']),'coverage exact bounds/record IDs')
            obj['certificates'].append({'record':r,'interval':p['interval'],'start':p['start'],'end':p['end'],'start_site':site[p['start_site']],'end_site':site[p['end_site']],'start_sample_record':p['start_sample_record'],'end_sample_record':p['end_sample_record'],'transition_records':p['transition_records']})
    for c,cells in membership.items():require(set(cells)==set(objects),'missing explicit membership cell')
    membership={c:dict(sorted(cells.items()))for c,cells in membership.items()}
    for o in objects.values():verify_object(o,m)
    out={'manifest':m,'ledger':ledger,'revision':len(records),'revision_digest':rev_hash,'membership':membership,'objects':objects,'evidence':evidence,'scene_digest':'','world_truth_attested':False,'external_source_authenticated':False}
    out['scene_digest']=h(out)
    return out

def scope_views(scene,class_id,place_id,interval_id):
    m=scene['manifest'];require(class_id in scene['membership'] and place_id in m['places'],'unbound class/place')
    cells=scene['membership'][class_id];require(any(cells.values()),'empty restrictor')
    i=next((x for x in m['intervals'] if x['id']==interval_id),None);require(i is not None,'unbound interval')
    target=m['places'].index(place_id)==1
    out=[]
    for o in m['objects']:
        d=scene['objects'][o];w=[{'id':x['record']['id'],'record_id':x['record']['record_id'],'time':x['time'],'toward':x['to']==target}for x in d['witnesses'] if i['start']<x['time']<=i['end']]
        c=next((x for x in d['certificates'] if x['interval']==interval_id),None)
        coverage=None if c is None else {'id':c['record']['id'],'record_id':c['record']['record_id'],'start':i['start'],'end':i['end'],'witness_ids':[x['id']for x in w]}
        out.append({'object_id':o,'member':cells[o],'witnesses':w,'coverage':coverage})
    return out

def verify_scene_receipt(receipt,ledger,world,view,artifacts,at=None):
    expected=project(ledger,world,view,artifacts,at)
    require(receipt==expected,'actual projected scene differs from independently reconstructed exact A8 evidence')
    return expected

class LedgerTranscript:
    """Independent A8 record/artifact reconstruction from ACCEPTED mutation
    requests plus actual evidence_view responses. Feed the original full
    successful mutation list (including exact payload strings), never a
    generated ProjectedScene. A rejected mutation must not be fed here.

    Actual A8 Store itself verifies persisted graph artifact links/kinds in
    cold evidence_view. For an independent physical-record export, replace
    `artifacts[ledger]` with the actual graph record export after comparing
    exact equality to these reconstructed immutable records.
    """
    def __init__(self):
        self.views={};self.artifacts={}
    def accept(self,ledger,mutations,response):
        require(ident(ledger) and 1<=len(mutations)<=128,'A8 mutation transcript bound')
        base=self.views.get(ledger)
        records=[]if base is None else list(base['records'])
        artifacts=dict(self.artifacts.get(ledger,{}))
        source_ids={r['Source']['id']:r['Source']for r in records if 'Source'in r}
        inactive={r['Supersession']['old']for r in records if 'Supersession'in r}
        for m in mutations:
            op=m['op']
            if op=='source':
                s=keys(m['source'],SOURCE_FIELDS)
                require(ident(s['id']) and ident(s['world']) and s['attestation'].strip()and s['id']not in source_ids,'invalid source transcript')
                source_ids[s['id']]=s;records.append({'Source':s});continue
            require(op in ('observe','correct'),'unsupported mutation transcript')
            obs=keys(m['observation'if op=='observe'else'replacement'],OBS_FIELDS);obs['event']=typed_event(obs['event'])
            src=source_ids.get(obs['source'])
            require(src is not None and src['world']==obs['event']['world']and (obs['truth'],obs['extent'])in [('Positive','WitnessedOccurrence'),('Negative','FullNegativeCoverage')],'invalid observation source/extent')
            a=keys(m['artifact'],('payload','digest'));dg=a['digest']
            require(isinstance(a['payload'],str) and 0<len(a['payload'].encode())<=1048576 and hashlib.sha256(a['payload'].encode()).hexdigest()==dg==obs['artifact_digest'],'immutable artifact transcript hash mismatch')
            rec={'kind':'IdeaEvidenceArtifact','value':a,'links':{'LEDGER':f'evidence:{ledger}'}}
            require(dg not in artifacts or artifacts[dg]==rec,'artifact immutable identity collision')
            artifacts[dg]=rec
            if op=='correct':
                old=m['old']
                require(integer(old) and 0<=old<len(records)and old not in inactive and 'Observed'in records[old] and m['reason'].strip(),'correction target not active prior observation')
                prev=records[old]['Observed']
                require(prev['source']==obs['source'] and prev['event']==obs['event'] and prev['artifact_digest']!=dg,'correction changed scope/source or lacked new artifact')
                new=len(records);records.append({'Observed':obs});records.append({'Supersession':{'old':old,'replacement':new,'reason':m['reason']}});inactive.add(old)
            else:records.append({'Observed':obs})
        expect={'schema':'a8-v1','revision':len(records),'revision_digest':h([typed_record(r)for r in records]),'records':records,'hypothesis_sets':[]if base is None else base['hypothesis_sets'],'source_attestation':'caller_supplied_not_independently_authenticated'}
        require(response==expect,'actual A8 resulting ledger differs from independent accepted mutation replay')
        self.views[ledger]=expect;self.artifacts[ledger]=artifacts
        return expect
    def cold_view(self,ledger,view):
        require(ledger in self.views and self.views[ledger]==view,'actual cold evidence_view differs from mutation transcript')
    def scene(self,ledger,world,at=None):
        return project(ledger,world,self.views[ledger],self.artifacts[ledger],at)
