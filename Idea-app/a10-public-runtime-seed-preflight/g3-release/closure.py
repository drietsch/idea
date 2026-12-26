"""Fresh synthetic release graph eligibility: exact source-only Book closure.

Never reads old private graph data, opens Grafeo, invokes a candidate, or mutates
a graph. The only persisted records permitted are exact reviewed fresh G0 plus
one generated A8 ledger for each fixed G2 root and actively selected teaching
measurement. All raw payload bytes and source/teacher fields are reconstructed.
"""
import json,hashlib,itertools as I,re,sys,stat,zipfile
from pathlib import Path
from collections import Counter
from g0_g1_audit import ROOT,ROOTLOG,G0,G1,BookAudit,require,digest,typed_hash,value,load,sha_file,check_g0
from policy_audit import Policies,signature_point
from oracle_audit import complete_signature
from evidence_audit import expected_observation,typed_event,typed_record,packed
from store_audit import verify_operator_inventory
from procedure_audit import verify_procedures
X_IDS=tuple(f'seed-g2-x-{i}'for i in range(3));Y_ID='seed-g2-y';Z_ID='seed-g2-z'
BASE=('Did each amber disk return to the garden court?','Did any amber disk enter the garden court?','Did any amber disk leave the garden court?')
EXT='Did no amber disk return to the garden court?';NEW='Did any amber disk leave and return to the garden court during the window?'
X_HOLD=tuple(x.replace('amber disk','ivory tile').replace('garden court','east hall')for x in BASE)
Y_HOLD=('Did each ivory tile enter the east hall?','Did each ivory tile leave the east hall?','Did any ivory tile return to the east hall?','Did no ivory tile enter the east hall?','Did no ivory tile leave the east hall?')
Z_HOLD=tuple(f'Did {q} ivory tile leave and return to the east hall during the watch?'for q in ('each','any','no'))
POINT_TRAIN=tuple(w for k in (1,2,3)for w in I.combinations_with_replacement(range(16),k)if any(x&8 for x in w))
INTERVAL_TRAIN=tuple(w for k in (1,2,3)for w in I.combinations_with_replacement(range(32),k)if any(x&16 for x in w))
ROOTS=[f'a9x-event:{n}'for n in X_IDS]+[f'a9y-factor:{Y_ID}',f'a9z-interval:{Z_ID}']
RAW=dict(zip(ROOTS,BASE+(EXT,NEW)))
PHASES=('x0','x1','x2','y','z')
POINT_ATTEST='fresh authored synthetic runtime-seed scene; not externally authenticated sensor'
INTERVAL_ATTEST='authored discrete simulator instrumentation; not externally authenticated'
OTHER='seed-other-site'
def label_point(raw,w):
    r=[tuple(bool(x&b)for b in (1,2,4))for x in w if x&8]
    require(bool(r),'no restrictor in approved point world')
    ret=[a and not b and c for a,b,c in r];ent=[not b and c for a,b,c in r];left=[b and not c for a,b,c in r]
    return dict(zip(BASE+X_HOLD+(EXT,)+Y_HOLD,(all(ret),any(ent),any(left),all(ret),any(ent),any(left),not any(ret),all(ent),all(left),any(ret),not any(ent),not any(left))))[raw]
def label_interval(raw,w,length,a,b):
    require(any(x&(1<<length)for x in w),'no restrictor in approved interval world')
    values=[any(x&(1<<(i-1))and not x&(1<<i)and not x&(1<<(j-1))and x&(1<<j)for i in range(a+1,b+1)for j in range(i+1,b+1))for x in w if x&(1<<length)]
    return all(values)if raw==Z_HOLD[0]else not any(values)if raw==Z_HOLD[2]else any(values)
def alias_set(unseen=False):
    klass='seed-ivory-class'if unseen else'seed-amber-class';place='seed-east-site'if unseen else'seed-garden-site'
    aliases=[{'kind':'class','id':klass,'text':'ivory tile'if unseen else'amber disk'},{'kind':'place','id':place,'text':'east hall'if unseen else'garden court'},{'kind':'place','id':OTHER,'text':'west hall'if unseen else'stone yard'}]
    return klass,place,aliases

def event(w,p,a,t,tm,recipient=None):return {'world':w,'predicate':p,'agent':a,'theme':t,'time':tm,'recipient':recipient}
def truth(v):return ('Positive','WitnessedOccurrence')if bool(v)else('Negative','FullNegativeCoverage')
class Fixture:
    def __init__(self,id,attest):
        self.id=id;self.source=id+'-instrument';self.records=[{'Source':{'id':self.source,'world':id,'attestation':attest}}];self.artifacts={}
        self.mutations=[{'op':'source','source':self.records[0]['Source']}]
    def push(self,p,e,t,ext,name,locator,s=packed):
        payload=s(p).decode();dg=hashlib.sha256(payload.encode()).hexdigest();art={'payload':payload,'digest':dg}
        o={'source':self.source,'artifact':name,'artifact_digest':dg,'evidence_locator':locator,'event':e,'truth':t,'extent':ext}
        self.records.append({'Observed':o});self.artifacts[dg]={'kind':'IdeaEvidenceArtifact','value':art,'links':{'LEDGER':'evidence:'+self.id}}
        self.mutations.append({'op':'observe','observation':o,'artifact':art});return len(self.records)-1
    def interval_payload(self,p):
        e,t,ext,name,loc=expected_observation(p)
        return self.push(p,e,t,ext,name,loc,lambda x:json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode())
    def view(self):
        return {'schema':'a8-v1','revision':len(self.records),'revision_digest':typed_hash([typed_record(r)for r in self.records]),'records':self.records,'hypothesis_sets':[],'source_attestation':'caller_supplied_not_independently_authenticated'}
    def check(self,book):
        v,a=book.ledger(self.id);require(v==self.view()and a==self.artifacts,'actual authored exact record/artifact bytes differ: '+self.id)
        return {'ledger':self.id,'records':len(v['records']),'artifacts':len(a),'revision_sha256':v['revision_digest']}

def point_fixture(w,id,unseen=False):
    klass,place,aliases=alias_set(unseen);objects=[f'{id}-o{i}'for i in range(len(w))]
    m={'world':id,'objects':objects,'classes':[klass],'places':[place,OTHER],'times':['t0','t1','t2'],'aliases':aliases}
    f=Fixture(id,POINT_ATTEST);cells=[]
    payload={'schema':'a9x-scene-manifest-v1','manifest':m}
    f.push(payload,event(id,'a9x-manifest',id,id,'a9x-manifest'),'Positive','WitnessedOccurrence','a9x-manifest-v1','manifest')
    def cell(o,p,theme,t,v):
        c={'event':event(id,p,o,theme,t),'truth':truth(v)[0],'extent':truth(v)[1]};cells.append(c)
        f.push({'schema':'a9x-cell-v1',**c},c['event'],c['truth'],c['extent'],'a9x-cell-v1','cell')
    for o,x in zip(objects,w):
        cell(o,'a9x-class-member',klass,'a9x-manifest',x&8)
        for t,bit in zip(m['times'],(1,2,4)):
            cell(o,'a9x-occupancy',place,t,x&bit);cell(o,'a9x-occupancy',OTHER,t,not x&bit)
    f.request={'source':f.source,'attestation':POINT_ATTEST,'manifest':m,'cells':cells};f.manifest=m
    return f

def interval_fixture(w,id,length,window,unseen=False,complete=True,second_interval=None):
    klass,place,aliases=alias_set(unseen);scope='seed-watch-scope'if unseen else'seed-window-scope'
    alias='watch'if unseen else'window';objects=[f'{id}-o{i}'for i in range(len(w))]
    intervals=[{'id':scope,'start':window[0],'end':window[1]}]
    aliases=aliases+[{'kind':'interval','id':scope,'text':alias}]
    if second_interval is not None:
        sid,start,end=second_interval;intervals.append({'id':sid,'start':start,'end':end});aliases.append({'kind':'interval','id':sid,'text':alias})
    m={'ledger':id,'world':id,'objects':objects,'classes':[klass],'places':[OTHER,place],'clock':[0,length-1],'intervals':intervals,'aliases':aliases}
    f=Fixture(id,INTERVAL_ATTEST);f.manifest=m
    f.interval_payload({'schema':'a9z-interval-manifest-v1','manifest':m})
    a,b=window;bit=1<<length
    for o,x in zip(objects,w):
        f.interval_payload({'schema':'a9z-class-cell-v1','world':id,'object':o,'class':klass,'member':bool(x&bit)})
        states=[bool(x&(1<<i))for i in range(length)];samples={};transitions={}
        for i,v in enumerate(states):
            if not complete and i not in (0,a,b):continue
            for site,at in ((OTHER,False),(place,True)):
                samples[i,site]=f.interval_payload({'schema':'a9z-site-sample-v1','world':id,'object':o,'site':site,'time':i,'present':v==at})
        if complete:
            for i in range(1,length):
                if states[i-1]!=states[i]:transitions[i]=f.interval_payload({'schema':'a9z-directed-transition-v1','world':id,'object':o,'from':place if states[i-1]else OTHER,'to':place if states[i]else OTHER,'time':i})
            sa,sb=(place if states[i]else OTHER for i in (a,b))
            f.interval_payload({'schema':'a9z-complete-transition-log-v1','world':id,'object':o,'places':[OTHER,place],'interval':scope,'start':a,'end':b,'start_site':sa,'end_site':sb,'start_sample_record':samples[a,sa],'end_sample_record':samples[b,sb],'transition_records':[transitions[i]for i in range(a+1,b+1)if i in transitions]})
    return f

def teacher_request(raw,f,scene,label,schema):
    p={'schema':schema,'ledger':f.id,'world':f.id,'raw':raw,'label':label,'scene_artifact_sha256':scene['scene_digest']}
    payload=json.dumps(p,ensure_ascii=False,sort_keys=True,separators=(',',':'))
    return {'ledger':f.id,'world':f.id,'raw':raw,'label':label,'teacher':{'id':f.id+'-teacher','payload':payload,'sha256':hashlib.sha256(payload.encode()).hexdigest()}}

PIN_X=set('activation_key activation_record_sha256 activation_version alive dependency_record_generation_sha256 frame history history_sha256 human_semantics_acquired id operator_inventory_sha256 operator_sha256 operators raw root_key root_record_sha256 root_scene_digest root_scene_ledger root_scene_revision root_scene_revision_digest root_scene_world schema source_authentication_claimed through_events training_pool_sha256 world_commitment'.split())
PIN_Y=set('activation_key activation_record_sha256 activation_version alive dependency_record_generation_sha256 frame history history_sha256 human_semantics_acquired id initial_extension_sha256 models operator_inventory_sha256 operator_sha256 operators raw root_key root_record_sha256 root_scene_digest root_sha256 schema source_authentication_claimed source_pin_sha256 source_pins structural_inventory_sha256 through_events world_commitment'.split())
PIN_H=set('challenge index label ledger prior_learning_sha256 raw record_key record_sha256 scene_digest supersedes teacher_id teacher_sha256 world world_signature'.split())
ROOT_FIELDS={'x':'binding binding_inventory operators pool_sha256 raw scene','y':'binding binding_inventory extension operators pool_sha256 raw scene source_ids source_pins structural','z':'binding binding_inventory hypotheses initial_signature models operators pool_sha256 raw scene scope source_id source_pin'}

def check_pin_schema(pin,fam):
    require(set(pin)==(PIN_X if fam=='x'else PIN_Y)and all(pin[k]is False for k in ('human_semantics_acquired','source_authentication_claimed','world_commitment')),'source pin has unapproved fields/authority')
    require(all(set(h)==PIN_H|({'scene_revision','scene_revision_digest'}if fam=='x'else set())for h in pin['history']),'unexpected source history field')
    if fam=='y':
        require(len(pin['source_pins'])==3,'incomplete nested point source pin denominator')
        for p in pin['source_pins']:check_pin_schema(p,'x')

def physical_manifest(path):
    p=Path(path);require(p.is_dir()and not p.is_symlink(),'unsafe graph directory')
    files={}
    for q in p.iterdir():
        require(q.is_file()and not q.is_symlink(),'unexpected directory/symlink in source-only physical graph')
        if q.name=='idea.grafeo.idea.lock':
            require(q.stat().st_size==0,'nonempty cooperative lock companion');continue
        require(q.name=='idea.grafeo','unexpected graph companion');files[q.name]=[sha_file(q),stat.S_IMODE(q.stat().st_mode)]
    require(set(files)=={'idea.grafeo'},'missing unique standalone graph')
    return files

def release_strings(s):
    # Defence in depth, never returns raw possible personal/private string.
    patterns=[rb'(?i)[a-z0-9._%+\-]+@[a-z0-9.\-]+\.[a-z]{2,}',rb'(?i)https?://',rb'(?i)\b(?:api[_-]?key|access[_-]?token|password|authorization|bearer)\s*[:=]',rb'(?i)github_pat_|ghp_[A-Za-z0-9]{20,}|sk-[A-Za-z0-9]{20,}',rb'-----BEGIN (?:RSA |OPENSSH |EC )?PRIVATE KEY-----',rb'(?i)(?:root-grounded-development|gdev-01|\b(?:wordnet|ewt|qamr|repliqa)\b|chatgpt\.com|/workspace/|/home/agent/)']
    return [len(re.findall(p,s))for p in patterns]
def scan_clean_graph(path,book):
    # Full logical exact artifact reconstruction governs release; conservative
    # whole physical byte scan catches stale/copied names or secret strings not
    # visible in logical export. No matching sensitive bytes are ever reported.
    b=Path(path).read_bytes();physical=release_strings(b);logical=release_strings(json.dumps(book.book,ensure_ascii=False,sort_keys=True).encode())
    require(not any(physical)and not any(logical),'unapproved external/private/corpus/credential-like bytes in clean seed')
    return {'logical_pattern_counts':logical,'physical_pattern_counts':physical,'physical_bytes':len(b)}

def check_book(export,operator_report,expected_phases=5):
    """Entire fresh G2 graph closure, no historical private records possible."""
    b=BookAudit(export);g0,ids,_=check_g0();require(all(b.book.get(k)==r for k,r in g0.book.items()),'immutable fresh G0 records missing/changed')
    require(list(b.roots)==sorted(ROOTS[:expected_phases]),'G2 contains missing/extra/unreviewed historical policy roots')
    verify_operator_inventory(operator_report);verify_procedures(b,operator_report)
    P=Policies(b,operator_report);rs=P.all();expected=set(g0.book);ledgers=[];scenes={};measurements=0
    for key in ROOTS[:expected_phases]:
        pr=rs[key];root=pr['record']['value'];fam=pr['family'];raw=RAW[key];id=pr['id']
        require(set(root)==set(ROOT_FIELDS[fam].split())and root['raw']==raw and pr['active']and pr['scene_live']and len(pr['acts'])==1 and pr['activation']['version']==0,'clean G2 exact current root/activation/schema differs')
        if fam=='y':
            require(root['source_ids']==list(X_IDS),'Y source root identity set differs')
            for x in root['source_pins']:check_pin_schema(x,'x')
        elif fam=='z':
            require(root['source_id']==Y_ID,'Z source policy identity differs')
            check_pin_schema(root['source_pin'],'y')
        require(len(pr['learning']['alive'])==(1 if fam=='x'else 4),'clean G2 raw surviving model denominator differs')
        expected.add(key)
        for j in range(len(pr['obs'])):expected.add(f'{key}:obs:{j:08d}')
        expected.add(f'{key}:activation:00000000')
        # Typed initialization world is fixed independently of attention/labels.
        ledger=id+'-init'
        f=interval_fixture((21,),ledger,4,(0,3))if fam=='z'else point_fixture(POINT_TRAIN[0],ledger)
        scene=b.interval_scene(ledger,ledger)if fam=='z'else b.point_scene(ledger,ledger)
        require(root['scene']==({'ledger':ledger,'world':ledger,'revision':scene['revision'],'revision_digest':scene['revision_digest'],'scene_digest':scene['scene_digest'],'projected':scene}if fam=='z'else scene),'G2 initial root must bind exact fresh authored initialization ledger')
        ledgers.append((f,f.check(b)));scenes[ledger]=scene
        indices=set()
        for j,rec in enumerate(pr['obs']):
            e=rec['value'];i=e['index'];pool=INTERVAL_TRAIN if fam=='z'else POINT_TRAIN
            require(type(i)is int and 0<=i<len(pool)and i not in indices and e['challenge']is False and e['request']['supersedes'] is None,'unapproved correction/challenge/duplicate clean measurement')
            indices.add(i);w=pool[i];ld=f'{id}-teach-{i}'
            f=interval_fixture(w,ld,4,(0,3))if fam=='z'else point_fixture(w,ld)
            s=b.interval_scene(ld,ld)if fam=='z'else b.point_scene(ld,ld)
            t=label_interval(raw,w,4,0,3)if fam=='z'else label_point(raw,w)
            q=teacher_request(raw,f,s,t,'a9'+fam+'-simulator-label-v1')
            q['supersedes']=None
            require(e['request']==q and e['world_signature']==list(w),'clean measurement raw/teacher artifact not exact fresh selected authored witness')
            require(e['scene']==({'ledger':ld,'world':ld,'revision':s['revision'],'revision_digest':s['revision_digest'],'scene_digest':s['scene_digest'],'projected':s}if fam=='z'else s),'measured historical projection differs from exact fresh scene')
            ledgers.append((f,f.check(b)));scenes[ld]=s;measurements+=1
    require(len({f.id for f,_ in ledgers})==len(ledgers)==len(rs)+measurements,'orphan/shared ledger or unsupported retained heldout/control evidence')
    for f,_ in ledgers:
        prefix='evidence:'+f.id
        expected.add(prefix)
        expected.update(f'{prefix}:r:{i:08d}'for i in range(len(f.records)))
        expected.update(prefix+':artifact:'+d for d in f.artifacts)
    require(expected==set(b.book),'whole clean Book contains unapproved source/graph record, unreferenced evidence, heldout or private sidecar')
    require(all(t in b.book for r in b.book.values()for t in r['links'].values()),'dangling committed graph link')
    return b,rs,ledgers,{'schema':'g2-clean-source-only-book-closure-v1','logical_sha256':b.logical_sha256,'record_count':b.record_count,'fresh_g0_records':119,'fresh_g2_roots':len(rs),'fresh_g2_teacher_measurements':measurements,'fresh_complete_authored_ledgers':len(ledgers),'exact_artifact_payload_records':sum(x['artifacts']for f,x in ledgers),'kind_counts':dict(Counter(r['kind']for r in b.book.values())),'root_candidates':[{'key':k,'raw_survivors':len(rs[k]['learning']['alive']),'teacher_observations':len(rs[k]['obs'])}for k in ROOTS[:expected_phases]],'all_record_links_closed':True,'exact_authored_source_only':True,'raw_external_corpus':False,'human_or_sensor_authentication_claimed':False}

def verify_import_remediation(run,freeze):
    # Frozen failed attempt stopped before any teacher or heldout labels; the
    # only accepted remediation wires the missing Python stdlib name. Preserve
    # both the failed run and new clean-stage provenance separately.
    rp=ROOTLOG/'FRESH-G2-Z-IMPORT-REMEDIATION-FREEZE.json';r=load(rp);failed=Path(run)/'z-first-attempt'
    log=ROOTLOG/'FRESH-G2-Z-FIRST-ATTEMPT.log';archive=ROOTLOG/'IDEA-fresh-synthetic-G2-z-first-attempt-private.zip'
    require(r['schema']=='g2-borrowed-audit-import-only-remediation-freeze-v1'and r['new_actual_output_accessed']is False and r['binary_sha256']==freeze['binary_sha256']and r['original_freeze_sha256']==sha_file(Path(run)/'FROZEN-ACTUAL.json')and r['sealed_y_sha256']==sha_file(Path(run)/'y/STAGE-SEALED.json'),'import-only remediation freeze identity differs')
    require(r['wrapper_path']=='Idea-app/a10-public-runtime-seed-preflight/g2-audit-import-remediation/run.py'and r['wrapper_sha256']==sha_file(ROOT/r['wrapper_path'])=='343c51d3da9bffef0c340dc320d7ce966c140d73d27c3ef739b28e159db1bafe','approved exact import-only wrapper changed')
    require(r['first_failed_archive_sha256']==sha_file(archive) and r['first_failed_log_sha256']==sha_file(log)and "NameError: name 'json' is not defined" in log.read_text(),'initial independent auditor failure archive mismatch')
    rows=[json.loads(line)for line in (failed/'RPC-RECORDS.jsonl').read_text().splitlines()]
    require(len(rows)==6 and all(not row['request']['op'].endswith(('observe','activate','challenge','batch','apply'))for row in rows)and not(failed/'STAGE-SEALED.json').exists(),'failed first attempt contains teacher/heldout measurements or purported seal')
    require(load(failed/'INPUT-COMMIT.json')==load(Path(run)/'z/INPUT-COMMIT.json'),'Z retry was not from identical sealed Y generation')
    return {'freeze_sha256':sha_file(rp),'wrapper_sha256':r['wrapper_sha256'],'first_failed_archive_sha256':r['first_failed_archive_sha256'],'first_failed_log_sha256':r['first_failed_log_sha256'],'failed_rpc_count':len(rows),'failed_teacher_or_heldout_measurements':0,'candidate_or_teacher_changed':False,'retry_same_sealed_y':True}

def verify_stage_chain(run):
    p=Path(run);fp=p/'FROZEN-ACTUAL.json';freeze=load(fp);fsha=sha_file(fp)
    require(freeze['schema']=='seed-g2-fresh-actual-freeze-v1'and freeze['phase_order']==list(PHASES)and freeze['g0_logical_sha256']==check_g0()[0].logical_sha256 and freeze['g0_record_count']==119,'G2 prospective freeze identity differs')
    require(freeze['g1_passed_sha256']==sha_file(G1/'G1-PASSED.json')and freeze['programs_sha256']==sha_file(G0/'PROGRAMS.json')and freeze['source_tree_sha256']==digest(freeze['sources']),'G2 frozen source/denominator commitment differs')
    require(all(sha_file(ROOT/name)==h for name,h in freeze['sources'].items()),'G2 source tree changed after freeze')
    physical=freeze['g0_physical'];count=119;prev=None;logical=freeze['g0_logical_sha256'];prior=check_g0()[0].book;reports=[]
    for i,phase in enumerate(PHASES):
        d=p/phase;sp=d/'STAGE-SEALED.json';se=load(sp)
        inp={'phase':phase,'freeze_sha256':fsha,'previous_stage_seal_sha256':prev,'logical_sha256':logical,'records':count,'physical':physical}
        require(load(d/'INPUT-COMMIT.json')==inp,'input clean stage chain mismatch')
        require(se['schema']=='seed-g2-fresh-clean-stage-seal-v1' and all(se[k]==inp[k]for k in ('phase','freeze_sha256','previous_stage_seal_sha256'))and all(se[k] is True for k in ('acquisition_only','no_prior_write','synthetic_only')),'clean G2 stage seal differs')
        for k,f in [('book_export_sha256','BOOK.json'),('status_sha256','STATUS.json'),('rpc_log_sha256','RPC-RECORDS.jsonl')]:require(se[k]==sha_file(d/f),'sealed actual file mismatch')
        rows=[json.loads(line)for line in (d/'RPC-RECORDS.jsonl').read_text().splitlines()]
        require(len(rows)==se['rpc_count']and all(r['sequence']==j and r['response']['ok']is True for j,r in enumerate(rows)),'G2 acquisition RPC completeness/success')
        ops=[r['response']['result']for r in rows if r['request']['op']=='a9x-procedure-inventory'];require(len(ops)==1,'operator inventory denominator differs')
        b,rs,ledgers,rep=check_book(load(d/'BOOK.json'),ops[0],i+1)
        require(all(b.book.get(k)==r for k,r in prior.items()),'prior clean stage mutated')
        require(b.logical_sha256==se['logical_sha256']and b.record_count==se['records']and physical_manifest(d/'graph')==se['physical'],'stage physical/logical generation differs')
        root=rs[ROOTS[i]];family=root['family'];rid=root['id'];fmap={f.id:f for f,_ in ledgers if f.id.startswith(rid+'-')};expected_ledger_order=[rid+'-init']+[e['value']['request']['ledger']for e in root['obs']]
        allowed={'a9x-procedure-inventory','a9x-scene-ingest','a9y-source-pin','a9z-source-pin','a9y-status','a9z-status','a9z-evidence-ingest','a9z-scene'}|({ 'a9x-event-'+s for s in ('start','observe','activate')}if family=='x'else {'a9'+family+'-'+s for s in ('start','observe','activate')})
        require(all(r['request']['op']in allowed for r in rows),'nonacquisition or unreviewed route appeared on clean seed')
        ingest=[r for r in rows if r['request']['op']in ('a9x-scene-ingest','a9z-evidence-ingest')]
        require([r['request']['ledger']for r in ingest]==expected_ledger_order and set(expected_ledger_order)==set(fmap),'actual clean ledger ingest order/denominator differs')
        for row in ingest:
            q=row['request'];f=fmap[q['ledger']]
            if family=='z':
                require(q=={'op':'a9z-evidence-ingest','ledger':f.id,'mutations':f.mutations}and row['response']['result']==f.view(),'interval ingest exact native artifact/view mismatch')
            else:
                require(q=={'op':'a9x-scene-ingest','ledger':f.id,'request':f.request}and row['response']['result']==b.point_scene(f.id,f.id),'point ingest exact native scene mismatch')
        prefix='a9x-event-'if family=='x'else'a9'+family+'-'
        teaching=[r['request']for r in rows if r['request']['op']==prefix+'observe'];expected_teaching=[]
        for e in root['obs']:
            q=dict(e['value']['request']);q.pop('supersedes')
            expected_teaching.append({'op':prefix+'observe','id':rid,'request':q})
        require(teaching==expected_teaching,'native exact active teaching request denominator differs')
        require(len([r for r in rows if r['request']=={'op':prefix+'activate','id':rid}])==1,'one actual activation expected')
        rep.update(stage=phase,stage_seal_sha256=sha_file(sp),rpc_count=len(rows),physical=se['physical'],scan=scan_clean_graph(d/'graph/idea.grafeo',b))
        reports.append(rep);prior=b.book;physical=se['physical'];logical=b.logical_sha256;count=b.record_count;prev=sha_file(sp)
    return {'import_only_remediation':verify_import_remediation(p,freeze),'schema':'g2-clean-source-only-stage-chain-v1','whole_clean_acquisition_chain':True,'freeze_sha256':fsha,'stages':reports,'final_graph':physical,'final_logical_sha256':logical,'final_records':count,'final_stage_seal_sha256':prev,'private_release_audit':True,'release_gate_completed':False}

if __name__=='__main__':
    import argparse
    a=argparse.ArgumentParser();a.add_argument('run',type=Path);a.add_argument('report',type=Path);args=a.parse_args()
    result=verify_stage_chain(args.run)
    with args.report.open('xb')as f:f.write(json.dumps(result,sort_keys=True,separators=(',',':')).encode())
    print('G2 CLEAN SOURCE ONLY',sha_file(args.report),result['final_records'])
