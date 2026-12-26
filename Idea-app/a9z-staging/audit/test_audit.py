"""Authored independent tests. Can optionally compare isolated staged Rust
wire receipts via A9Z_PROBE environment path, never a live Store.
"""
import copy
import hashlib
import itertools as I
import json
import os
import random
import subprocess
import unittest
from evidence_audit import (project,scope_views,compatible_binary_history,
    InvalidEvidence,expected_observation,typed_payload,typed_record,packed,h,LedgerTranscript)
from oracle_audit import (authored_audit,authored_prior,actual_hypotheses,
    hypothesis_wire,interval_attention,teacher,NEW,HOLD,toy_aliases,exact_frame,
    scope_evaluation,verified_scope,complete_signature,grounded_aliases,alias_inventory,
    signature_batch,PROGRAMS,table_completion,typed_member_result,op_tables,TRAIN,pool)
from store_audit import StreamAudit,scene_pin,digest,heldout_pool_digest,verify_query

LEDGER='ledger'
WORLD='world'
OBJ='item'
KLS='class'
IN='inside'
OUT='outside'
SCOPE='scope'
SRC='instrument'

def manifest(objects=(OBJ,),clock=(0,20),window=(10,20),aliases=None,intervals=None):
    if aliases is None:aliases=[
        {'kind':'class','id':KLS,'text':'moss token'},
        {'kind':'place','id':IN,'text':'yard'},
        {'kind':'place','id':OUT,'text':'shed'},
        {'kind':'interval','id':SCOPE,'text':'window'},
    ]
    if intervals is None:intervals=[{'id':SCOPE,'start':window[0],'end':window[1]}]
    return {'ledger':LEDGER,'world':WORLD,'objects':list(objects),'classes':[KLS],'places':[OUT,IN],'clock':list(clock),'intervals':intervals,'aliases':aliases}
def member(o=OBJ,v=True):return {'schema':'a9z-class-cell-v1','world':WORLD,'object':o,'class':KLS,'member':v}
def sample(t,site=IN,present=True,o=OBJ):return {'schema':'a9z-site-sample-v1','world':WORLD,'object':o,'site':site,'time':t,'present':present}
def transition(t,from_=IN,to=OUT,o=OBJ,absence=False):return {'schema':'a9z-directed-transition-absence-v1'if absence else'a9z-directed-transition-v1','world':WORLD,'object':o,'from':from_,'to':to,'time':t}
def coverage(a,b,sr,er,ts=(),start=IN,end=IN,o=OBJ,scope=SCOPE):return {'schema':'a9z-complete-transition-log-v1','world':WORLD,'object':o,'places':[OUT,IN],'interval':scope,'start':a,'end':b,'start_site':start,'end_site':end,'start_sample_record':sr,'end_sample_record':er,'transition_records':list(ts)}

class LedgerFixture:
    def __init__(self,m=None):
        self.records=[];self.artifacts={};self.source(SRC)
        self.push({'schema':'a9z-interval-manifest-v1','manifest':m or manifest()})
    def source(self,id):
        self.records.append({'Source':{'id':id,'world':WORLD,'attestation':'authored fixture source, not sensor authenticity'}})
    def observation(self,p,source=SRC,suffix='',alter=None):
        typed=typed_payload(p);text=packed(typed).decode()+suffix;dg=hashlib.sha256(text.encode()).hexdigest()
        self.artifacts[dg]={'kind':'IdeaEvidenceArtifact','value':{'payload':text,'digest':dg},'links':{'LEDGER':'evidence:'+LEDGER}}
        event,t,extent,name,loc=expected_observation(typed)
        o={'source':source,'artifact':name,'artifact_digest':dg,'evidence_locator':loc,'event':event,'truth':t,'extent':extent}
        if alter:alter(o)
        return {'Observed':o}
    def push(self,p,source=SRC,alter=None):
        self.records.append(self.observation(p,source,alter=alter));return len(self.records)-1
    def correct(self,old,p,source=SRC,suffix='\n'):
        self.records.append(self.observation(p,source,suffix));new=len(self.records)-1
        self.records.append({'Supersession':{'old':old,'replacement':new,'reason':'authored explicit instrument correction'}});return new
    def view(self):
        return {'schema':'a8-v1','revision':len(self.records),'revision_digest':h([typed_record(r)for r in self.records]),'records':self.records,'hypothesis_sets':[],'source_attestation':'caller_supplied_not_independently_authenticated'}
    def scene(self,at=None):
        return project(LEDGER,WORLD,self.view(),self.artifacts,at)
    def wire(self,at=None):return {'ledger':LEDGER,'world':WORLD,'at':at,'view':self.view(),'artifacts':self.artifacts}

def base():
    f=LedgerFixture();f.push(member())
    sr=f.push(sample(10));er=f.push(sample(20));f.push(sample(0))
    return f,sr,er
def answer(f,p=(False,True)):
    objs=scope_views(f.scene(),KLS,IN,SCOPE)
    return typed_member_result(objs[0],p)['value']

class EvidenceControls(unittest.TestCase):
    def assertInvalid(self,f,at=None):
        with self.assertRaises((InvalidEvidence,KeyError,TypeError,ValueError)):f.scene(at)
    def test_identical_points_and_partial_positive(self):
        a,sr,er=base();b=copy.deepcopy(a)
        self.assertIsNone(answer(a));self.assertIsNone(answer(b))
        out=b.push(transition(12));en=b.push(transition(17,OUT,IN))
        self.assertTrue(answer(b));a.push(coverage(10,20,sr,er));self.assertFalse(answer(a))
        b.push(coverage(10,20,sr,er,[out,en]));self.assertTrue(answer(b))
        if os.environ.get('A9Z_PROBE'):
            proc=subprocess.run([os.environ['A9Z_PROBE']],input=json.dumps(b.wire())+'\n',text=True,capture_output=True,check=True)
            out=json.loads(proc.stdout)
            self.assertTrue(out['ok']);self.assertEqual(out['scene'],b.scene())
    def test_differing_points_do_not_infer_witness(self):
        f=LedgerFixture();f.push(member());f.push(sample(10));f.push(sample(20,OUT))
        self.assertIsNone(answer(f,(False,)));f.push(transition(12));self.assertTrue(answer(f,(False,)))
    def test_negative_witness_revocation(self):
        f,sr,er=base();leave=f.push(transition(12));f.push(transition(17,OUT,IN))
        self.assertTrue(answer(f));old=f.scene()
        f.correct(leave,transition(12,absence=True));self.assertIsNone(answer(f))
        self.assertEqual(f.scene(old['revision']),old)
        self.assertNotEqual(f.scene()['scene_digest'],old['scene_digest'])
        if os.environ.get('A9Z_PROBE'):
            proc=subprocess.run([os.environ['A9Z_PROBE']],input=json.dumps(f.wire())+'\n',text=True,capture_output=True,check=True)
            out=json.loads(proc.stdout);self.assertTrue(out['ok']);self.assertEqual(out['scene'],f.scene())
    def test_bad_coverage_or_source(self):
        for bad in range(5):
            f,sr,er=base();out=f.push(transition(12));en=f.push(transition(17,OUT,IN))
            if bad==0:cert=coverage(10,20,sr,er,[out])
            elif bad==1:cert=coverage(10,20,sr,er,[en,out])
            elif bad==2:cert=coverage(10,20,sr,er,[out,out,en])
            elif bad==3:cert=coverage(10,20,sr,er,[out,en],start=OUT)
            else:cert=coverage(10,20,sr,er,[out,en]);f.source('other')
            f.push(cert,'other'if bad==4 else SRC);self.assertInvalid(f)
    def test_left_right_boundary(self):
        f=LedgerFixture();f.push(member());sr=f.push(sample(10,OUT));er=f.push(sample(20))
        f.push(transition(10));enter=f.push(transition(20,OUT,IN));f.push(coverage(10,20,sr,er,[enter],start=OUT))
        self.assertFalse(answer(f));self.assertTrue(answer(f,(True,)))
        f,sr,er=base();leave=f.push(transition(12));enter=f.push(transition(20,OUT,IN));f.push(coverage(10,20,sr,er,[leave,enter]))
        self.assertTrue(answer(f))
    def test_outside_event_complete_empty_inside(self):
        f=LedgerFixture(manifest(window=(17,20)));f.push(member());sr=f.push(sample(17));er=f.push(sample(20))
        f.push(transition(12));f.push(transition(17,OUT,IN));f.push(coverage(17,20,sr,er))
        self.assertFalse(answer(f))
    def test_impossible_partial_history(self):
        f,sr,er=base();f.push(transition(12));f.push(sample(12));self.assertInvalid(f)
        f,sr,er=base();f.push(transition(12));f.push(transition(12,OUT,IN));self.assertInvalid(f)
        f,sr,er=base();f.push(sample(12));f.push(sample(12,OUT));self.assertInvalid(f)
    def test_same_label_endpoint_revision(self):
        f,sr,er=base();cid=f.push(coverage(10,20,sr,er));old=f.scene();self.assertFalse(answer(f))
        new=f.correct(sr,sample(10));self.assertInvalid(f);self.assertInvalid(f,new+1);self.assertEqual(f.scene(old['revision']),old)
        f.correct(cid,coverage(10,20,new,er));self.assertFalse(answer(f));self.assertNotEqual(f.scene()['scene_digest'],old['scene_digest'])
    def test_missing_members_and_explicit_nonmember(self):
        f=LedgerFixture(manifest(objects=(OBJ,'other')));f.push(member());self.assertInvalid(f);f.push(member('other',False))
        v=scope_views(f.scene(),KLS,IN,SCOPE);self.assertEqual([x['member']for x in v],[True,False])
        f.push(member('unknown',False));self.assertInvalid(f)
    def test_observation_artifact_hash_kind_link_and_detachment(self):
        for case in range(5):
            f,sr,er=base();idx=f.push(transition(12));o=f.records[idx]['Observed'];d=o['artifact_digest'];a=f.artifacts[d]
            if case==0:a['kind']='Wrong'
            elif case==1:a['links']={}
            elif case==2:a['value']['payload']+='x'
            elif case==3:o['event']['time']='tick-13'
            else:del f.artifacts[d]
            self.assertInvalid(f)
    def test_actual_wire_mutation_transcript(self):
        f,sr,er=base();cid=f.push(coverage(10,20,sr,er))
        mutations=[]
        for r in f.records:
            if 'Source'in r:mutations.append({'op':'source','source':r['Source']})
            else:
                o=r['Observed'];mutations.append({'op':'observe','observation':o,'artifact':f.artifacts[o['artifact_digest']]['value']})
        t=LedgerTranscript();t.accept(LEDGER,mutations,f.view());t.cold_view(LEDGER,f.view())
        self.assertEqual(t.scene(LEDGER,WORLD),f.scene())
        new=f.correct(sr,sample(10));o=f.records[new]['Observed'];m={'op':'correct','old':sr,'replacement':o,'artifact':f.artifacts[o['artifact_digest']]['value'],'reason':f.records[new+1]['Supersession']['reason']}
        t.accept(LEDGER,[m],f.view())
        with self.assertRaises(InvalidEvidence):t.scene(LEDGER,WORLD)
        self.assertEqual(t.scene(LEDGER,WORLD,new),f.scene(new))
        f.correct(cid,coverage(10,20,new,er));actual=f.records[-2]['Observed'];t.accept(LEDGER,[{'op':'correct','old':cid,'replacement':actual,'artifact':f.artifacts[actual['artifact_digest']]['value'],'reason':f.records[-1]['Supersession']['reason']}],f.view())
        self.assertEqual(t.scene(LEDGER,WORLD),f.scene())
    def test_binary_relation_vs_exhaustive_small_histories(self):
        # Exhaustive 2^5 trajectories for every authored random constraint set
        # (not sampled candidate answers). 1,000 deterministic cases.
        rng=random.Random(99551)
        alltr=list(I.product((False,True),repeat=5))
        for _ in range(1000):
            samples=[{'time':rng.randrange(5),'site':bool(rng.randrange(2)),'present':bool(rng.randrange(2))}for _ in range(rng.randrange(6))]
            witnesses=[{'time':t,'from':f,'to':not f}for t,f in [(t,bool(rng.randrange(2)))for t in range(1,5)if rng.randrange(3)==0]]
            negative=[{'time':t,'from':f,'to':not f}for t in range(1,5) for f in (False,True)if rng.randrange(6)==0]
            cov=[{'start':a,'end':b}for a,b in I.combinations(range(5),2)if rng.randrange(8)==0]
            def compatible(s):
                if any((s[x['time']]==x['site'])!=x['present'] for x in samples):return False
                if any((s[x['time']-1],s[x['time']])!=(x['from'],x['to'])for x in witnesses):return False
                if any((s[x['time']-1],s[x['time']])==(x['from'],x['to'])for x in negative):return False
                ws={w['time']for w in witnesses}
                return all(s[t-1]==s[t] or t in ws for c in cov for t in range(c['start']+1,c['end']+1))
            self.assertEqual(compatible_binary_history([0,4],samples,witnesses,cov,negative),any(compatible(s)for s in alltr))

class SemanticsControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.models,_,_,cls.ops=authored_prior()
        cls.frame=exact_frame(NEW,toy_aliases(False,(0,3)))
        cls.hyps=actual_hypotheses(cls.models,cls.frame,cls.ops)
        cls.audit=interval_attention(cls.hyps,cls.ops)
        cls.alive,cls.history=cls.audit.acquire(lambda w:teacher(NEW,w,4,0,3))
    def test_authored_frozen_inventory_and_history(self):
        r=authored_audit(False);self.assertEqual((r['interval_candidates'],r['active_measurements'],r['interval_raw_survivors']),(24,3,4))
    def test_partial_completion_range(self):
        tables=op_tables(self.ops)
        self.assertIsNone(table_completion(tables['0'],2,1,1)['answer'])
        self.assertTrue(table_completion(tables['1'],2,1,1)['answer'])
        self.assertFalse(table_completion(tables['2'],2,1,1)['answer'])
        self.assertIsNone(table_completion(tables['2'],2,0,1)['answer'])
    def test_raw_equivalent_hypotheses_remain_distinct(self):
        # A fifth distinct model occurrence, identical behavior but separate source index.
        models=self.models+[copy.deepcopy(self.models[0])]
        h=actual_hypotheses(models,self.frame,self.ops)
        self.assertEqual(len(h),30)
        live,hist=interval_attention(h,self.ops).acquire(lambda w:teacher(NEW,w,4,0,3))
        self.assertEqual(len(live),5)
        self.assertEqual(len({x[0]for x in live}),5)
    def test_unknown_consumes_and_explicit_teacher_correction(self):
        i=self.audit.state([])['next'];unknown=[{'id':'u','index':i,'label':None}]
        st=self.audit.replay(unknown);self.assertEqual(len(st['alive']),len(self.hyps));self.assertNotEqual(st['next'],i)
        events=[{'id':f'm{k}','index':i,'label':y}for k,(i,y,*_)in enumerate(self.history)]
        i=events[0]['index'];y=events[0]['label']
        bad=events+[{'id':'bad','index':i,'label':not y,'challenge':True}]
        with self.assertRaises(InvalidEvidence):self.audit.replay(bad)
        corrected=bad+[{'id':'correct','index':i,'label':y,'challenge':True,'supersedes':'bad'}]
        self.assertEqual(self.audit.replay(corrected)['alive'],self.alive)
    def test_binding_missing_extra_competing(self):
        aliases=toy_aliases(False,(0,3))
        for raw in [NEW.replace('window','unknown'),NEW.replace('window','window window'),NEW.replace('?','!')]:
            self.assertIsNotNone(alias_inventory(raw,aliases)['refusal'])
        dup=dict(aliases[-1]);dup['identity']='other';dup['evidence_id']='other';dup['endpoints']=[1,3]
        self.assertIsNotNone(alias_inventory(NEW,aliases+[dup])['refusal'])
    def test_genuine_program_disagreement(self):
        f,sr,er=base();f.push(transition(12));f.push(transition(17,OUT,IN))
        scene=f.scene();frame=exact_frame(NEW,grounded_aliases(scene))
        pin=verified_scope(scene,frame)['scope_pin']
        a=scope_evaluation(scene,pin,self.models,self.alive,frame,self.ops)
        self.assertTrue(a['answer'])
        i,oid,t,p=self.alive[0];bad=(i,oid,t,(True,False))
        # One plausible opposite ordered program makes consensus unknown.
        b=scope_evaluation(scene,pin,self.models,self.alive+[bad],frame,self.ops)
        self.assertIsNone(b['answer'])
    def test_exact_complete_signature_no_endpoint_interpolation(self):
        f=LedgerFixture(manifest(clock=(0,3),window=(0,3)));f.push(member());sr=f.push(sample(0));er=f.push(sample(3))
        scope=exact_frame(NEW,grounded_aliases(f.scene()))
        with self.assertRaises(InvalidEvidence):complete_signature(f.scene(),scope,4)
        l=f.push(transition(1));e=f.push(transition(2,OUT,IN));f.push(coverage(0,3,sr,er,[l,e]))
        s=f.scene();scope=exact_frame(NEW,grounded_aliases(s));self.assertEqual(complete_signature(s,scope,4),(29,))
    def test_typed_batch_bound_and_oracle(self):
        f=exact_frame(HOLD[0],toy_aliases(True,(0,4)))
        r=signature_batch(self.models,self.alive,f,self.ops,5,[(0,0,0,32),(0,0,0,37)])
        self.assertEqual(r['answers'],[False,True])
        with self.assertRaises(InvalidEvidence):signature_batch(self.models,self.alive,f,self.ops,5,[(32,)]*4097)
        with self.assertRaises(InvalidEvidence):signature_batch(self.models,self.alive,f,self.ops,5,[(1,2,3)])
    def test_staged_core_wire_crosscheck(self):
        exe=os.environ.get('A9Z_PROBE')
        if not exe:self.skipTest('set A9Z_PROBE for isolated Rust crosscheck')
        query=exact_frame(HOLD[0],toy_aliases(True,(0,4)))
        worlds=[list(w)for w in I.islice(pool(5,(4,)),40)]
        actual={'op':'core','models':self.models,'operators':self.ops,'frame':self.frame,'measurements':[{'index':i,'label':y}for i,y,*_ in self.history],'query':query,'worlds':worlds,'length':5}
        proc=subprocess.run([exe],input=json.dumps(actual)+'\n',text=True,capture_output=True,check=True)
        result=json.loads(proc.stdout);self.assertTrue(result['ok'])
        self.assertEqual(result['hypotheses'],[hypothesis_wire(x)for x in self.hyps])
        final={'alive':[hypothesis_wire(x)for x in self.alive],'next':None,'behavior_classes':1,'raw_candidates':len(self.hyps),'measured':len(self.history),'both_polarities':True,'eligible':True}
        self.assertEqual(result['learning'],final)
        self.assertEqual(result['batch'],signature_batch(self.models,self.alive,query,self.ops,5,worlds))
    def test_stream_chain_request_order_and_incomplete_close(self):
        aliases=[{'kind':'class','id':KLS,'text':'silver tile'},{'kind':'place','id':IN,'text':'north bay'},{'kind':'interval','id':SCOPE,'text':'watch'}]
        f=LedgerFixture(manifest(clock=(0,4),window=(0,4),aliases=aliases));f.push(member());sr=f.push(sample(0));er=f.push(sample(4));f.push(coverage(0,4,sr,er))
        scene=f.scene();query=HOLD[0];inv=alias_inventory(query,grounded_aliases(scene));frame=inv['bindings'][0]
        scope={'root_sha256':'test-root','history_sha256':'test-history','operator_sha256':'test-ops','version':0,'learning':{'alive':[hypothesis_wire(x)for x in self.alive]}}
        source={'id':'authored-source-fixture'}
        status={'operators':self.ops,'source_models':self.models,'source_pin':source,'activation':scope}
        worlds=[list(w)for w in I.islice(pool(5,(4,)),7)]
        batch=signature_batch(self.models,self.alive,frame,self.ops,5,worlds)
        m={'schema':'idea-a9z-finite-stream-manifest-v1','status':'pinned_read_only_finite_stream','id':'authored','ledger':LEDGER,'world':WORLD,'raw':query,'length':5,'endpoints':[0,4],'denominator':714120,'pool_sha256':heldout_pool_digest(),'max_chunk':4096,'alias_scene':scene_pin(scene),'binding_inventory':inv,'source_pin':source,'source_pin_sha256':digest(source),'root_sha256':scope['root_sha256'],'history_sha256':scope['history_sha256'],'operator_sha256':scope['operator_sha256'],'activation_version':0,'source_models':self.models,'operators':self.ops,'alive_hypotheses':scope['learning']['alive'],'interpretation_inventory':batch['interpretation_inventory'],'actual_a8_occupancy_attested_for_batch':False,'human_semantics_acquired':False,'world_commitment':False}
        mh=digest(m);m.update(manifest_sha256=mh,stream_id=mh)
        audit=StreamAudit(m,scene,status)
        chunk={'schema':'idea-a9z-finite-stream-chunk-v1','status':'conditional_finite_signature_evaluation','stream_id':mh,'manifest_sha256':mh,'offset':0,'next_offset':len(worlds),'count':len(worlds),'worlds_sha256':digest(worlds),'answers':batch['answers'],'interpretation_inventory':batch['interpretation_inventory'],'previous_chain_sha256':audit.chain,'actual_a8_occupancy_attested_for_batch':False,'human_semantics_acquired':False,'world_commitment':False}
        body=digest(chunk);chain=digest([audit.chain,0,len(worlds),chunk['worlds_sha256'],body]);chunk.update(chunk_body_sha256=body,chain_sha256=chain);chunk['receipt_sha256']=digest(chunk)
        with self.assertRaises(InvalidEvidence):audit.chunk(1,worlds,chunk)
        audit.chunk(0,worlds,chunk);self.assertEqual(audit.offset,7)
        with self.assertRaises(InvalidEvidence):audit.chunk(0,worlds,chunk)
        close={'schema':'idea-a9z-finite-stream-close-v1','status':'complete_fixed_signature_stream','stream_id':mh,'manifest_sha256':mh,'denominator':714120,'verified_offsets':7,'chunk_count':1,'pool_sha256':m['pool_sha256'],'final_chain_sha256':chain,'actual_a8_occupancy_attested_for_batch':False,'human_semantics_acquired':False,'world_commitment':False}
        close['receipt_sha256']=digest(close)
        with self.assertRaises(InvalidEvidence):audit.close(close)
if __name__=='__main__':unittest.main(verbosity=2)
