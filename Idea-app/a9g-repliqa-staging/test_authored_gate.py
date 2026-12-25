"""Authored fake rows only. Never open benchmark source."""
import unittest
from repliqa_gate import *
DOC='Véruq placed a tin compass beside the orchid. The rain began at seven.'
QUESTIONS=[
('What was placed beside the orchid?','a tin compass','Véruq placed a tin compass beside the orchid.'),
('When did the rain begin?','seven','The rain began at seven.'),
('Where did the compass lie?','beside the orchid','Véruq placed a tin compass beside the orchid.'),
('Which violin did Véruq tune?','UNANSWERABLE','NA'),
('What was the price of the compass?','UNANSWERABLE','NA')]
def fixture(doc='authored-vq-00',text=DOC):
    return [{'document_id':doc,'document_topic':'authored fictional test','document_path':doc+'.pdf','document_extracted':text,
             'question_id':doc+'-'+str(i),'question':q,'answer':a,'long_answer':e} for i,(q,a,e) in enumerate(QUESTIONS)]

class GateTest(unittest.TestCase):
    def test_transport_marker_pairs_and_mismatches(self):
        rs=fixture()
        rs[3]['answer']='The answer is not found in the document.'
        counts=transport_counts(rs)
        self.assertEqual(counts,{'rows':5,'answerable':3,'unanswerable_annotator_sentence':1,'unanswerable_documented_marker':1})
        i,g,stats,ex=screen(rs,set(),set())
        self.assertEqual(stats['unanswerable'],2)
        for marker in ('UNANSWERABLE','The answer is not found in the document.','NA'):
            self.assertTrue(norm(marker)<=set(ex['text_sha256']))
            self.assertTrue(norm(marker)<=set(raw_exposure(rs)['text_sha256']))
        for wrong in ('the answer is not found in the document.','The answer is not found in the document','UNANSWERABLE ','No answer',''):
            bad=fixture();bad[3]['answer']=wrong
            self.assertTrue(transport_counts(bad).get('marker_disagreement',0)+transport_counts(bad).get('schema_invalid',0))
            with self.assertRaises(ValueError):screen(bad,set(),set())
        for marker in ('UNANSWERABLE','The answer is not found in the document.'):
            bad=fixture();bad[3]['answer']=marker;bad[3]['long_answer']=QUESTIONS[0][2]
            self.assertEqual(transport_counts(bad)['marker_disagreement'],1)
            with self.assertRaises(ValueError):screen(bad,set(),set())
        # Exact answerable text may include the words of a marker; no substring inference.
        bad=fixture();bad[0]['answer']='The answer is not found in the document. is a phrase'
        self.assertEqual(transport_counts(bad)['answerable'],3)
        self.assertEqual(sample_groups(*screen(rs,set(),set())[:2],1)[3]['unanswerable'],2)
    def test_group_split_and_utf8(self):
        i,g,s,d=screen(fixture(),set(),set())
        self.assertEqual(len(i),5); self.assertEqual(s['answerable'],3); self.assertEqual(s['unanswerable'],2)
        self.assertEqual(i[0]['answers'],[]); self.assertEqual(set(i[0]),{'id','context','question','answers'})
        self.assertEqual(s['unique_exact_evidence'],3); self.assertFalse(eligible(s))
        self.assertTrue(norm(DOC)<=set(d['text_sha256']))
        p=g[0]['gold_evidence_spans'][0]
        self.assertEqual(DOC.encode()[p[0]:p[1]].decode(),QUESTIONS[0][2])
    def test_any_prior_hit_excludes_whole_document(self):
        for t,ids in [(norm(QUESTIONS[4][0]),set()),(set(),{h('authored-vq-00-2')}),(set(),{h('repliqa_2:authored-vq-00-2')}),(set(),{h('ServiceNow/repliqa:authored-vq-00-2')}),(norm(DOC),set())]:
            i,g,s,_=screen(fixture(),t,ids)
            self.assertEqual((len(i),len(g),s['excluded_documents']),(0,0,1))
    def test_substantive_document_fragment_and_generic_alias(self):
        text='Introduction\n\n'+DOC+'\n\nConclusion'
        rows=fixture(text=text)
        for t,ids in [(norm('Introduction'),set()),(set(),{h('generic-head')})]:
            i,g,s,d=screen(rows,t,ids)
            self.assertEqual(len(i),5)
        i,g,s,d=screen(rows,norm('Introduction'),set())
        self.assertEqual(s['diagnostic_short_document_fragment_hit_documents'],1)
        self.assertTrue(norm('Introduction')<=set(d['text_sha256']))
        i,g,s,d=screen(rows,norm(QUESTIONS[0][2]),set())
        self.assertEqual(s['excluded_prior_document_or_substantive_fragment'],1)
        # Exact full short document still excludes regardless of floor.
        i,g,s,d=screen(fixture(text='Introduction'),norm('Introduction'),set())
        self.assertEqual(s['excluded_prior_document_or_substantive_fragment'],1)
        for r in rows:r['document_path']='some/subdir/generic-head.pdf'
        i,g,s,d=screen(rows,set(),{h('generic-head')})
        self.assertEqual(len(i),5);self.assertEqual(s['diagnostic_generic_alias_hit_documents'],1)
        i,g,s,d=screen(rows,set(),{h('ServiceNow/repliqa:generic-head')})
        self.assertEqual(s['excluded_prior_id'],1)
    def test_duplicate_doc_and_invalid_group(self):
        i,g,s,_=screen(fixture()+fixture('authored-vq-01'),set(),set())
        self.assertEqual(s['excluded_within_split_duplicate_document'],2)
        with self.assertRaises(ValueError):screen(fixture()[:-1],set(),set())
        with self.assertRaises(ValueError):screen(fixture()+fixture(),set(),set())
    def test_novel_population_floor_and_reporting(self):
        # Fabricated aggregate, not a held source pool. Eligibility targets
        # only complete exact-novelty-qualified groups, never representativeness.
        stats={'documents':META['expected_documents'],'eligible_documents':1000,
               'excluded_documents':META['expected_documents']-1000,
               'eligible_rows':5000,'answerable':3500,'unanswerable':1500,'unique_exact_evidence':1750}
        self.assertTrue(eligible(stats))
        pop=population_summary(stats)
        self.assertLess(pop['source_novelty_fraction'],.9)
        self.assertFalse(pop['whole_split_representativeness_claimed'])
        report={'mode':MODE,'sample_salt':SAMPLE_SALT,'gate_pass':True,
                'source_gate_pass':True,'transport_gate_pass':True,'counts':stats,'population':pop,
                'sample_size':SAMPLE_SIZE,'sample_counts':{'documents':240,'rows':1200,'answerable':900,'unanswerable':300}}
        self.assertEqual(checked_population(report),pop)
        for k,v in [('eligible_documents',999),('answerable',3499),('unanswerable',499),('unique_exact_evidence',1749)]:
            self.assertFalse(eligible(dict(stats,**{k:v})))
        for k,v in [('mode','wrong-split'),('sample_salt','wrong-salt'),
                    ('population',dict(pop,source_novelty_fraction=1.0))]:
            with self.assertRaises(ValueError):checked_population(dict(report,**{k:v}))
        inputs,gold,_,_=screen(fixture(),set(),set())
        self.assertTrue(all(x['id'].startswith('rq2-') for x in inputs))
        self.assertEqual(sample_groups(inputs,gold,1)[2][0]['group_id'],
                         h('RepLiQA2-document-group|authored-vq-00'))
    def test_group_sample_is_deterministic_and_gold_free(self):
        rows=fixture(text=DOC+' Alpha.')+fixture('authored-vq-01',text=DOC+' Beta.')+fixture('authored-vq-02',text=DOC+' Gamma.')
        i,g,_,_=screen(rows,set(),set())
        first=sample_groups(i,g,2);second=sample_groups(list(reversed(i)),list(reversed(g)),2)
        self.assertEqual(first,second); self.assertEqual(len(first[0]),10)
        modified=[dict(r,answerable=not r['answerable']) for r in g]
        changed=sample_groups(i,modified,2)
        self.assertEqual(first[2],changed[2])
        self.assertFalse(sample_eligible(first[3]))
    def test_exact_retrieval_scoring_and_abstention(self):
        i,g,_,_=screen(fixture(),set(),set())
        inp={r['id']:r for r in i}; gold={r['id']:r for r in g}; pred={}
        for r in g:
            if r['answerable']:
                a=exact_spans(DOC,r['answer'])[0]; e=r['gold_evidence_spans'][0]
                pred[r['id']]={'answer':r['answer'],'span':{'start':a[0],'end':a[1],'sentence_start':e[0],'sentence_end':e[1]}}
            else:pred[r['id']]={'answer':'','span':None}
        out=score(inp,gold,pred)
        self.assertEqual(out['metrics']['answerable_EM'],1)
        self.assertEqual(out['metrics']['evidence_contained_recall_unique_gold'],1)
        self.assertEqual(out['metrics']['unanswerable_abstention_rate'],1)
        self.assertEqual(out['metrics']['selective_strict_EM'],1)
        # Invalid offset, extra unsupported answer, and a missing row are distinct.
        bad=next(r for r in g if r['answerable']); pred[bad['id']]['span']['start']=2
        no=next(r for r in g if not r['answerable'])
        pred[no['id']]={'answer':'tin compass','span':{'start':exact_spans(DOC,'tin compass')[0][0],
            'end':exact_spans(DOC,'tin compass')[0][1],'sentence_start':0,'sentence_end':exact_spans(DOC,QUESTIONS[0][2])[0][1]}}
        missing=next(r for r in g if r['id'] not in (bad['id'],no['id']))
        pred.pop(missing['id'])
        out=score(inp,gold,pred)
        self.assertEqual(out['counts']['invalid'],1);self.assertEqual(out['counts']['missing'],1)
        self.assertEqual(out['counts']['unsafe_unanswerable_proposals'],1)
    def test_evidence_gold_absent_or_ambiguous_stays_denominator(self):
        rr=fixture(); rr[0]['long_answer']='A nonmatching paraphrase.'
        i,g,s,_=screen(rr,set(),set()); self.assertEqual(len(i),5)
        self.assertEqual(s['unique_exact_evidence'],2)
        self.assertEqual(exact_spans('éé','é'),[[0,2],[2,4]])
if __name__=='__main__':unittest.main()
