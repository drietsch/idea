"""Independent committed Book and actual A8 evidence census for A10.

Read-only exported graph records only; never opens or changes Grafeo. Canonical
typed serde record order is reconstructed independently from exported values.
"""
import json,hashlib,re,sys
from pathlib import Path
from collections import defaultdict
ROOT=Path(__file__).resolve().parents[3]
sys.path.insert(0,str(ROOT/'Idea-app/a9z-staging/audit'))
from evidence_audit import (require,ident,typed_record,active_prefix,project as interval_project,
                            typed_event,h as typed_hash,packed,InvalidEvidence)
from store_audit import value
import importlib.util
p=ROOT/'Idea-app/a9y-audit-remediation/postaudit.py'
spec=importlib.util.spec_from_file_location('a10_independent_a9y_prior_audit',p)
prior=importlib.util.module_from_spec(spec);spec.loader.exec_module(prior)

FAMILIES={
 'a9x-event':('x','IdeaA9xEventFrameInquiry','IdeaA9xEventFrameMeasurement','IdeaA9xEventFrameActivation','FRAME_INQUIRY',256),
 'a9y-factor':('y','IdeaA9yFactorInquiry','IdeaA9yFactorMeasurement','IdeaA9yFactorActivation','FACTOR_INQUIRY',64),
 'a9z-interval':('z','IdeaA9zIntervalInquiry','IdeaA9zIntervalMeasurement','IdeaA9zIntervalActivation','INTERVAL_INQUIRY',64),
}
KIND_FAMILY={k:(prefix,t)for prefix,f in FAMILIES.items()for t,k in enumerate(f[1:4])}
def digest(x):return hashlib.sha256(json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()).hexdigest()
def typed_record_wire(r):
    require(set(r)=={'kind','value','links'} and isinstance(r['kind'],str) and isinstance(r['links'],dict) and all(isinstance(k,str)and isinstance(v,str)for k,v in r['links'].items()),'malformed committed Book record')
    return {'kind':r['kind'],'value':value(r['value']),'links':dict(sorted(r['links'].items()))}
def record_sha(r):return typed_hash(typed_record_wire(r))
def book_sha(records):
    # Rust Book=BTreeMap<String,Record>; Record struct order kind,value,links;
    # value=serde_json::Value (sorted map recursively). Not sha(sorted Book).
    return typed_hash({k:typed_record_wire(r)for k,r in sorted(records.items())})
def entry_key(k,i):return f'{k}:obs:{i:08d}'
def act_key(k,i):return f'{k}:activation:{i:08d}'
def valid_id(x):return ident(x)
def scene_of(root):return root['scene']['projected'] if 'projected'in root['scene']else root['scene']
def op_key(raw):
    a,b=raw.split(':',1)
    require(a in ('a9j','a9l'),'unsupported procedure namespace')
    return ('procedural-acquisition:'if a=='a9j'else'procedure-library:')+b

class BookAudit:
    def __init__(self,export):
        r=export.get('records',export.get('book'))
        if isinstance(r,list):
            if all(isinstance(x,dict)and set(x)=={'key','record'}for x in r):r=[(x['key'],x['record'])for x in r]
            require(all(isinstance(x,(list,tuple))and len(x)==2 and isinstance(x[0],str)for x in r),'Book export ordered pair shape')
            keys=[x[0]for x in r]
            require(keys==sorted(keys)and len(keys)==len(set(keys)),'Book export ordered key uniqueness')
            r=dict(r)
        require(isinstance(r,dict)and len(r)<=50000,'committed Book record cap')
        self.book={k:typed_record_wire(v)for k,v in sorted(r.items())}
        self.record_count=len(r);self.logical_sha256=book_sha(self.book)
        gen=export.get('logical_sha256',export.get('book_sha256',export.get('generation_sha256')))
        count=export.get('record_count',export.get('records_count',export.get('count')))
        require(gen==self.logical_sha256,'complete committed Book logical generation differs')
        if count is not None:require(count==self.record_count,'committed Book record count differs')
        self.export=export;self._ledger={};self._point={};self._interval={};self.roots=self.census()
    def exact(self,k,kind=None):
        require(k in self.book,'missing linked committed record: '+k)
        r=self.book[k];require(kind is None or r['kind']==kind,'linked record kind mismatch')
        return r
    def census(self):
        roots={}
        for key,r in self.book.items():
            first=key.split(':',1)[0];kind=r['kind'];expected=KIND_FAMILY.get(kind)
            if first not in FAMILIES and expected is None:continue
            require(first in FAMILIES and expected is not None and expected[0]==first,'policy namespace/kind bijection failure: '+key)
            p=key.split(':');require(len(p)in (2,4) and valid_id(p[1]),'malformed policy namespace/key: '+key)
            root=':'.join(p[:2]);f=FAMILIES[first]
            if len(p)==2:
                require(expected[1]==0,'child kind occupies root key')
                q=roots.setdefault(root,{'key':root,'id':p[1],'family':f[0],'record':None,'obs':{},'acts':{}})
                require(q['record']is None,'duplicate policy root')
                q['record']=r
            else:
                require(p[2]in ('obs','activation')and re.fullmatch(r'[0-9]{8}',p[3])is not None,'malformed child namespace/position')
                i=int(p[3]);slot='obs'if p[2]=='obs'else'acts'
                require(expected[1]==(1 if slot=='obs'else 2),'wrong policy child kind')
                q=roots.setdefault(root,{'key':root,'id':p[1],'family':f[0],'record':None,'obs':{},'acts':{}})
                require(i not in q[slot],'duplicate policy child index');q[slot][i]=r
        require(len(roots)<=32,'complete policy root cap')
        out={}
        for k,r in sorted(roots.items()):
            require(r['record']is not None,'orphan policy child '+k)
            f=FAMILIES[k.split(':')[0]]
            for slot in ('obs','acts'):
                require(list(sorted(r[slot]))==list(range(len(r[slot]))),'policy child numbering gap '+k)
                require(len(r[slot])<=f[5],'policy child bound')
                r[slot]=[r[slot][i]for i in range(len(r[slot]))]
            r['root_record_sha256']=record_sha(r['record'])
            r['child_record_sha256']=[(entry_key(k,i),record_sha(x))for i,x in enumerate(r['obs'])]+[(act_key(k,i),record_sha(x))for i,x in enumerate(r['acts'])]
            self.links(r)
            out[k]=r
        return out
    def links(self,r):
        k=r['key'];fam=r['family'];root=r['record']['value'];s=scene_of(root)
        links={'GROUNDED_LEDGER':'evidence:'+s['ledger']}
        for i,op in enumerate(root['operators']):links[f'ACQUIRED_OPERATOR_{i:03d}']=op_key(op['id'])
        if fam=='x':
            if s['evidence']:links['GROUNDED_MANIFEST']=f"evidence:{s['ledger']}:r:{s['evidence'][0]['record_id']:08d}"
        else:
            if fam=='y':
                for i,p in enumerate(root['source_pins']):links[f'SOURCE_POLICY_{i:03d}']=p['activation_key']
            else:links['SOURCE_POLICY']=root['source_pin']['activation_key']
            for i,e in enumerate(s['evidence']):links[f'OBSERVED_WITNESS_{i:03d}']=f"evidence:{s['ledger']}:r:{e['record_id']:08d}"
        require(links==r['record']['links'],'exact root links differ '+k)
        for t in links.values():self.exact(t)
        ids={};obs=r['obs'];acts=r['acts']
        family_link={'x':'FRAME_INQUIRY','y':'FACTOR_INQUIRY','z':'INTERVAL_INQUIRY'}[fam]
        for i,v in enumerate(obs):
            e=v['value'];s=scene_of(e);tid=e['request']['teacher']['id'];require(valid_id(tid)and tid not in ids,'duplicate teacher identity')
            want={family_link:k,'OBSERVATION_LEDGER':'evidence:'+s['ledger']}
            if i:want['PREVIOUS']=entry_key(k,i-1)
            supersedes=e['request'].get('supersedes')
            if supersedes is not None:require(supersedes in ids,'superseded teacher absent from ordered prefix');want['SUPERSEDES_MEASUREMENT']=entry_key(k,ids[supersedes])
            for j,ev in enumerate(s['evidence']):want[f'OBSERVED_WITNESS_{j:03d}']=f"evidence:{s['ledger']}:r:{ev['record_id']:08d}"
            require(want==v['links'],'exact measurement links differ '+k)
            for x in want.values():self.exact(x)
            ids[tid]=i
        last=0
        for i,v in enumerate(acts):
            a=v['value'];n=a['through_events'];require(type(n)is int and last<n<=len(obs)and a['version']==i,'activation order/through-events malformed')
            want={family_link:k,'LAST_MEASUREMENT':entry_key(k,n-1)}
            if i:want['REPLACES_ACTIVATION']=act_key(k,i-1)
            require(want==v['links'],'exact activation links differ '+k)
            for x in want.values():self.exact(x)
            last=n
    def ledger(self,id):
        if id in self._ledger:return self._ledger[id]
        require(valid_id(id),'invalid A8 ledger ID');base='evidence:'+id
        root=self.exact(base,'IdeaEvidenceLedger')
        require(root['value']=={'schema':'a8-v1','independent_sources_are_caller_attested':True}and not root['links'],'A8 root record mismatch')
        entries=[(k,v)for k,v in self.book.items()if k.startswith(base+':r:')]
        rows=[];artifacts={};sources={};inactive=set()
        for i,(k,r)in enumerate(entries):
            require(k==f'{base}:r:{i:08d}','A8 non-contiguous record keys')
            v=typed_record(r['value']);kind,data=next(iter(v.items()))
            want={'LEDGER':base}
            if i:want['PREVIOUS']=f'{base}:r:{i-1:08d}'
            if kind=='Source':
                require(data['id']not in sources and valid_id(data['id']) and valid_id(data['world'])and data['attestation'].strip(),'A8 source identity')
                sources[data['id']]=i;rk='IdeaEvidenceSource'
            elif kind=='Observed':
                require(data['source']in sources and sources[data['source']]<i,'A8 observation source missing')
                src=rows[sources[data['source']]]['Source'];require(src['world']==data['event']['world'],'A8 source world mismatch')
                d=data['artifact_digest'];ak=f'{base}:artifact:{d}';ar=self.exact(ak,'IdeaEvidenceArtifact');a=ar['value']
                require(ar['links']=={'LEDGER':base}and a['digest']==d and hashlib.sha256(a['payload'].encode()).hexdigest()==d and 0<len(a['payload'].encode())<=1048576,'immutable A8 artifact kind/link/hash/bytes differ')
                require((data['truth'],data['extent'])in [('Positive','WitnessedOccurrence'),('Negative','FullNegativeCoverage')],'A8 observation extent')
                artifacts[d]=ar;want.update(OBSERVED_BY=f'{base}:r:{sources[data["source"]]:08d}',ARTIFACT=ak);rk='IdeaEvidenceObservation'
            elif kind=='Supersession':
                old,new=data['old'],data['replacement']
                require(0<=old<new and new+1==i and old not in inactive and data['reason'].strip(),'A8 correction lineage')
                ov=rows[old]['Observed'];nv=rows[new]['Observed']
                require(ov['source']==nv['source']and ov['event']==nv['event']and ov['artifact_digest']!=nv['artifact_digest'],'A8 correction scope or artifact unchanged')
                inactive.add(old);want.update(SUPERSEDES=f'{base}:r:{old:08d}',REPLACEMENT=f'{base}:r:{new:08d}');rk='IdeaEvidenceSupersession'
            elif kind=='Passage':
                rk='IdeaEvidencePassageLink';want['PASSAGE_CLAIM']=f"discourse:{data['document']}:claim:{data['claim']}"
                require(data['projected']is None and data['projection_basis']is None,'A8 passage used as physical authority')
            else:raise InvalidEvidence('unsupported A8 ledger record type')
            require(r['kind']==rk and r['links']==want,'A8 exact provenance links/kind mismatch')
            rows.append(v)
        require({k[len(base+':artifact:'):]for k in self.book if k.startswith(base+':artifact:')}==set(artifacts),'orphan committed A8 artifact')
        hyp=[k.rsplit(':',1)[1]for k in self.book if k.startswith(base+':hypotheses:')]
        view={'schema':'a8-v1','revision':len(rows),'revision_digest':typed_hash(rows),'records':rows,'hypothesis_sets':hyp,'source_attestation':'caller_supplied_not_independently_authenticated'}
        self._ledger[id]=(view,artifacts);return view,artifacts
    def point_scene(self,ledger,world,at=None):
        ck=ledger,world,at
        if ck in self._point:return self._point[ck]
        view,artifacts=self.ledger(ledger)
        records,rev_hash,sources,inactive=active_prefix(ledger,world,view,at)
        active={};mfkey=(world,'a9x-manifest',world,world,'a9x-manifest',None)
        for i,r in enumerate(records):
            if i in inactive or 'Observed'not in r:continue
            obs=r['Observed'];e=obs['event']
            if e['world']!=world or not e['predicate'].startswith('a9x-'):continue
            k=tuple(e[x]for x in ('world','predicate','agent','theme','time','recipient'))
            require(k not in active,'duplicate/conflicting current A9x cell')
            a=artifacts[obs['artifact_digest']]['value'];p=json.loads(a['payload'])
            sid,src=sources[obs['source']]
            require(sid<i and src['world']==world,'point scene source order/world')
            er={'record_id':i,'source':obs['source'],'source_record_id':sid,'artifact_digest':obs['artifact_digest'],'locator':obs['evidence_locator'],'event':typed_event(e),'truth':obs['truth'],'extent':obs['extent']}
            if k==mfkey:
                require(obs['artifact']=='a9x-manifest-v1'and obs['evidence_locator']=='manifest'and p['schema']=='a9x-scene-manifest-v1'and obs['truth']=='Positive'and obs['extent']=='WitnessedOccurrence','point manifest artifact mismatch')
                active[k]=(p['manifest'],er)
            else:
                require(obs['artifact']=='a9x-cell-v1'and obs['evidence_locator']=='cell'and p=={'schema':'a9x-cell-v1','event':e,'truth':obs['truth'],'extent':obs['extent']}and (obs['truth'],obs['extent'])in [('Positive','WitnessedOccurrence'),('Negative','FullNegativeCoverage')],'point cell artifact event/extent mismatch')
                active[k]=(None,er)
        require(mfkey in active,'point manifest unavailable')
        manifest,me=active.pop(mfkey);manifest=prior.typed_manifest(manifest)
        require(manifest['world']==world and 1<=len(manifest['objects'])<=4 and 1<=len(manifest['classes'])<=8 and len(manifest['places'])==2 and len(manifest['times'])==3 and len(set(manifest['times']))==3,'point manifest scope/shape')
        typed=manifest['objects']+manifest['classes']+manifest['places'];require(len(typed)==len(set(typed))and all(valid_id(x)for x in typed+manifest['times'])and 'a9x-manifest'not in manifest['times'],'point typed identity collision')
        aliases=manifest['aliases'];require(0<len(aliases)<=64 and len({digest(x)for x in aliases})==len(aliases),'point alias shape')
        require(all(a['kind']in ('class','place')and a['id']in manifest['classes'if a['kind']=='class'else'places']and isinstance(a['text'],str)and a['text'].strip()==a['text']and 0<len(a['text'].encode())<=160 and not any(ord(c)<32 or 127<=ord(c)<160 for c in a['text']) for a in aliases),'point alias scope')
        expected={(world,'a9x-class-member',o,k,'a9x-manifest',None)for o in manifest['objects']for k in manifest['classes']}
        expected|={(world,'a9x-occupancy',o,p,t,None)for o in manifest['objects']for p in manifest['places']for t in manifest['times']}
        require(set(active)==expected,'point scene missing/extra complete explicit cells')
        classes={k:[]for k in sorted(manifest['classes'])};occupancy={k:[[],[],[]]for k in sorted(manifest['places'])};ev=[me]
        for k,(_,e)in sorted(active.items()):
            ev.append(e)
            if e['truth']=='Positive':
                if k[1]=='a9x-class-member':classes[k[3]].append(k[2])
                else:occupancy[k[3]][manifest['times'].index(k[4])].append(k[2])
        for i in range(3):require(not(set(occupancy[manifest['places'][0]][i])&set(occupancy[manifest['places'][1]][i])),'point physically overlapping occupancy')
        s={'manifest':manifest,'ledger':ledger,'revision':len(records),'revision_digest':rev_hash,'classes':classes,'occupancy':occupancy,'evidence':ev,'scene_digest':'','world_truth_attested':False,'external_source_authenticated':False}
        s['scene_digest']=typed_hash(s);self._point[ck]=s;return s
    def interval_scene(self,ledger,world,at=None):
        ck=ledger,world,at
        if ck not in self._interval:
            view,artifacts=self.ledger(ledger);self._interval[ck]=interval_project(ledger,world,view,artifacts,at)
        return self._interval[ck]
    def manifest_catalogue(self,ledger,world):
        """Independent active typed descriptor catalogue. Missing ledger is
        unresolved. Actual absence requires complete valid ledger replay;
        absent alone is not a language exclusion."""
        try:
            view,art=self.ledger(ledger);records,d,sources,inactive=active_prefix(ledger,world,view)if view['revision'] else ([],view['revision_digest'],{},set())
        except (InvalidEvidence,KeyError,ValueError,TypeError):return {k:{'status':'unresolved','records':[]}for k in ('point','interval')}
        out={}
        for k,pred,projection in [('point','a9x-manifest',self.point_scene),('interval','a9z-interval-manifest',self.interval_scene)]:
            candidates=[i for i,r in enumerate(records)if i not in inactive and r.get('Observed',{}).get('event',{}).get('world')==world and r['Observed']['event']['predicate']==pred]
            if not candidates:out[k]={'status':'absent','records':[]};continue
            try:s=projection(ledger,world)
            except (InvalidEvidence,KeyError,ValueError,TypeError):out[k]={'status':'unresolved','records':candidates};continue
            out[k]={'status':'present_verified','records':candidates,'scene_sha256':s['scene_digest'],'revision':s['revision'],'revision_sha256':s['revision_digest']}
        return out
