import copy, tempfile, unittest
from window_gate import *
from authored_dev import population, exposure
class Mechanics(unittest.TestCase):
    def test_population(self):
        p=population();cs=validate_cases(p,True);self.assertEqual(len(cs),10);self.assertEqual(set(c['stratum'] for c in cs),set(STRATA));self.assertEqual(len(exposure(p)['id_sha256'])>=20,True)
    def test_utf8_duplicate(self):
        c=population()['cases'][6];wins,withheld=plan(c['passage']);self.assertEqual(len(wins),2);self.assertEqual(len(withheld),1);self.assertEqual(len(gold_keys(c,wins)),2);self.assertNotEqual(wins[0]['window_id'],wins[1]['window_id'])
    def test_lexical_tie(self):
        c=population()['cases'][8];wins,_=plan(c['passage']);self.assertEqual(baseline_order(wins,c,'lexical'),[4,0,1,2,3]);self.assertEqual(baseline_order(wins,c,'document'),[0,1,2,3,4]);self.assertEqual(order_check({'evaluation_order':[4,0,1,2,3]},wins,c,'lexical'),[4,0,1,2,3])
    def test_bad_order(self):
        c=population()['cases'][6];wins,_=plan(c['passage']);self.assertRaises(ValueError,order_check,{'evaluation_order':[0,0]},wins,c,'learned')
    def test_gold_span_tamper(self):
        c=copy.deepcopy(population()['cases'][0]);c['gold'][0]['answer']['start_byte']=1;self.assertRaises((UnicodeDecodeError,ValueError),gold_keys,c,plan(c['passage'])[0])
    def test_no_partial_score(self):
        with tempfile.TemporaryDirectory() as td:
            atomic(P(td)/'manifest.json',{'dev':True,'ks':[4],'case_ids':['missing']});self.assertRaises(ValueError,score,argparse.Namespace(output=td,dev=True));self.assertFalse((P(td)/'COMPLETE-SCORE.json').exists())
    def test_terminal_score(self):
        with tempfile.TemporaryDirectory() as td:
            atomic(P(td)/'manifest.json',{'dev':True,'ks':[4],'case_ids':['failed']});atomic(P(td)/'00000.json',{'id':'failed','terminal_error':'authored fake'});score(argparse.Namespace(output=td,dev=True));self.assertFalse(load(P(td)/'COMPLETE-SCORE.json')['approval'])
    def test_period_limit(self):
        c=population()['cases'][7];w,h=plan(c['passage']);self.assertEqual(len(w),2);self.assertEqual(h[0]['reason'],'whole_block_period_budget')
    def test_no_global_id(self):
        c=population()['cases'][6];w,_=plan(c['passage']);g=gold_keys(c,w);self.assertEqual(len(g),2);self.assertEqual(len({json.loads(x)['window_id'] for x in g}),2)
    def test_feature_replay(self):
        c=population()['cases'][2];wins,_=plan(c['passage']);a=features(c,wins[0]);b=features(c,wins[1]);self.assertEqual(a['distinct_content_overlap'],2);self.assertEqual(a['bucket']['shared_order'],'reversed');self.assertEqual(b['bucket']['shared_order'],'aligned')
    def test_table_replay_and_tamper(self):
        bucket=features(population()['cases'][0],plan(population()['cases'][0]['passage'])[0][0])['bucket'];obs=[]
        for i in range(3):
            o={'bucket':bucket,'source_sha256':textsha('fake-source-'+str(i)),'question_sha256':textsha('fake-q'),'window_index':0,'document_id_sha256':textsha('fake-doc-'+str(i)),'template_family_sha256':textsha('fake-family-'+str(i%2)),'label':'useful','window_id_sha256':textsha('fake-window-'+str(i)),'annotation_sha256':textsha('fake-annotation-'+str(i)),'local_receipt_sha256':textsha('fake-receipt-'+str(i)),'actual_positive_candidates':1,'matched_witnesses':1,'wrong_witnesses':0};o['measurement_sha256']=sha(canon(o));obs.append(o)
        cell={'bucket':bucket,'useful':3,'not_useful':0,'unknown':0,'resolved_documents':3,'resolved_template_families':2,'priority':'supported_useful'};v={'observations':obs,'observations_sha256':typed_rows_hash(obs,OBS_FIELDS),'table':[cell],'table_sha256':typed_rows_hash([cell],CELL_FIELDS)};self.assertEqual(replay_table(v),{canon(bucket):'supported_useful'});v['table'][0]['priority']='supported_not_useful';self.assertRaises(ValueError,replay_table,v)
    def test_fallback_document_order(self):
        c=population()['cases'][6];wins,_=plan(c['passage']);m={'requested_mode':'learned','ranking_is_not_proof':True,'permutation_verified':True,'raw_text_persisted':False,'applied_mode':'document','fallback_reason':'fake_stale_policy'};self.assertEqual(order_check({'evaluation_order':[0,1],'attention':m},wins,c,'learned'),[0,1]);self.assertRaises(ValueError,order_check,{'evaluation_order':[1,0],'attention':m},wins,c,'learned')
if __name__=='__main__':unittest.main()
