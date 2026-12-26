"""Authored unit tests only; no learner/Store imports or database."""
import copy
import unittest
from query_audit import *
from procedure_audit import POOL,evaluate,collapse

def export(book):
    return {'schema':'idea-a10-private-book-export-v1','record_count':len(book),'logical_sha256':book_sha(book),'records':[{'key':k,'record':v}for k,v in sorted(book.items())]}
def rec(kind,val,links=None):return {'kind':kind,'value':val,'links':links or {}}
def ledger_book(f):
    b='evidence:ledger';bk={b:rec('IdeaEvidenceLedger',{'schema':'a8-v1','independent_sources_are_caller_attested':True})}
    for d,v in f.artifacts.items():bk[b+':artifact:'+d]=v
    source={}
    for i,r in enumerate(f.records):
        k,v=next(iter(r.items()));links={'LEDGER':b};key=f'{b}:r:{i:08d}'
        if i:links['PREVIOUS']=f'{b}:r:{i-1:08d}'
        if k=='Source':kind='IdeaEvidenceSource';source[v['id']]=key
        elif k=='Observed':
            kind='IdeaEvidenceObservation';links.update(OBSERVED_BY=source[v['source']],ARTIFACT=b+':artifact:'+v['artifact_digest'])
        elif k=='Supersession':
            kind='IdeaEvidenceSupersession';links.update(SUPERSEDES=f"{b}:r:{v['old']:08d}",REPLACEMENT=f"{b}:r:{v['replacement']:08d}")
        else:raise AssertionError(k)
        bk[key]=rec(kind,r,links)
    return bk

class Authored(unittest.TestCase):
    def test_book_and_lineage(self):
        # Load previous independent synthetic fixture under distinct module.
        spec=importlib.util.spec_from_file_location('a10_fixture_old',ROOT/'Idea-app/a9z-staging/audit/test_audit.py')
        old=importlib.util.module_from_spec(spec);spec.loader.exec_module(old)
        f,sr,er=old.base();leave=f.push(old.transition(12));f.push(old.transition(17,old.OUT,old.IN))
        first=f.scene();f.correct(leave,old.transition(12,absence=True));second=f.scene()
        book=ledger_book(f);a=BookAudit(export(book))
        self.assertEqual(a.interval_scene('ledger','world'),second)
        self.assertEqual(a.interval_scene('ledger','world',first['revision']),first)
        self.assertEqual(a.manifest_catalogue('ledger','world')['point']['status'],'absent')
        self.assertEqual(a.manifest_catalogue('ledger','world')['interval']['status'],'present_verified')
        bad=copy.deepcopy(export(book));bad['records'][0]['record']['value']['schema']='wrong'
        with self.assertRaises(InvalidEvidence):BookAudit(bad)
        bad=copy.deepcopy(book);bad['a9x-event:missing:obs:00000000']=rec('IdeaA9xEventFrameMeasurement',{})
        with self.assertRaises(InvalidEvidence):BookAudit(export(bad))
        bad=copy.deepcopy(book);bad['alien']=rec('IdeaA9zIntervalInquiry',{})
        with self.assertRaises(InvalidEvidence):BookAudit(export(bad))
        bad=copy.deepcopy(book);key=next(k for k in bad if ':artifact:'in k);bad[key]['value']['payload']+='x';a=BookAudit(export(bad))
        with self.assertRaises(InvalidEvidence):a.interval_scene('ledger','world')
    def test_count_full_domain(self):
        self.assertEqual(len(POOL),340);self.assertEqual(len({x for x,w,s in POOL}),340)
        ast={'op':'equal','left':{'op':'cardinality','set':{'op':'intersection','left':'restrictor','right':'scope'}},'right':{'op':'constant','value':1}}
        ex=[(x,s,evaluate(ast,w))for x,w,s in POOL];table,ce=collapse(ex)
        self.assertEqual(table,[False,True,False,True,False,False,True,False,False,False,True,False,False,False]);self.assertIsNone(ce)
        ast={'op':'greater_than','left':{'op':'cardinality','set':{'op':'difference','left':'scope','right':'restrictor'}},'right':{'op':'constant','value':0}}
        table,ce=collapse([(x,s,evaluate(ast,w))for x,w,s in POOL]);self.assertIsNone(table);self.assertIsNotNone(ce);self.assertNotEqual(ce['first_answer'],ce['second_answer'])
    def test_raw_history_max_min(self):
        from oracle_audit import toy_operators
        ops=toy_operators();tables=op_tables(ops)
        raw=[{'mask':list(m),'operator_id':i}for m,i in I.product(MASKS,sorted(tables))]
        h=HistoryAudit('x',raw,ops);l,e=h.state([])
        self.assertIsNone(e);self.assertEqual(l['raw_candidates'],len(raw));self.assertIsNotNone(l['next'])
        events=[];idx=l['next'];events.append({'index':idx,'request':{'label':True,'teacher':{'id':'one'},'supersedes':None}})
        l,e=h.state(events);self.assertIsNone(e)
        events.append({'index':idx,'request':{'label':False,'teacher':{'id':'two'},'supersedes':None}});self.assertEqual(h.state(events),(None,'conflict'))
        events[-1]['request']['supersedes']='one';l,e=h.state(events);self.assertIsNone(e);self.assertEqual(l['measured'],1)
    def test_reduction_status(self):
        base={k:0 for k in CAP};base.update(inventory_complete=True,cap_complete=True,scope_resolved=True)
        s={'kind':'point_ticks','ledger':'l','world':'w','ticks':['a','b','c'],'class_id':'c','place_id':'p'}
        s2={**s,'place_id':'q'}
        def p(id,d,reason,sc,ys):
            return {'root_key':id,'probe':{'disposition':d,'reason':reason,'scope':sc,'rows':[{'identity':i,'scope':sc,'answer':y}for i,y in enumerate(ys)],'work':{'historical_records':0,'truth_evaluations':0,'manifest_projections':0}}}
        x=p('x','candidate','current',s,[True,True]);y=p('y','candidate','current',s,[False]);z=p('z','stale','stale',s2,[None])
        d={'base_work':base,'root_keys':['x','y','z'],'integrity_errors':[],'request_error':None,'probes':[x,y,z]}
        self.assertEqual(reduction(d)['status'],'abstain_stale_relevant')
        d['probes']=[x,y];self.assertEqual(reduction(d)['status'],'abstain_conflicting_programs')
        d['probes']=[x,p('y','unresolved','contradictory_active_evidence',s,[None])];self.assertEqual(reduction(d)['status'],'abstain_contradictory_evidence')
        d['probes']=[x,p('y','unresolved','unknown',s2,[None])];self.assertEqual(reduction(d)['status'],'abstain_ambiguous_scope')
        d['probes']=[x];self.assertIs(reduction(d)['answer'],True)
    def test_lexical_superset(self):
        def f(q,t):return [{'kind':'raw','text':x}for x in ('Did',q)]+[{'kind':'hole','anchor':'class'}]+[{'kind':'raw','text':x}for x in (t,'the')]+[{'kind':'hole','anchor':'place'},{'kind':'raw','text':'?'}]
        r={'source_pins':[{'frame':f(q,t)}for q,t in [('each','return'),('any','return'),('any','enter')]],'binding':{'frame':f('other','return')}}
        shapes=lexical_shapes(r);self.assertTrue(lexical_matches(shapes,f('other','enter')))
        self.assertFalse(lexical_matches(shapes,f('unknown','enter')))
if __name__=='__main__':unittest.main()
