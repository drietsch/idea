"""Non-held-out authored unit tests only; no actual engine or heldout seed."""
import copy, unittest
from t1_gate import *
PRED=['AuthoredT1U','AuthoredT1V','AuthoredT1W'];CONS=['AuthoredT1Left','AuthoredT1Right']
p,q,r=PRED;a,b=map(const,CONS);pa,pb=atom(p,a),atom(p,b)
def examples():
    return [
        req(PRED,[],[R(p,q)],ex(p)),
        req(PRED,[],[ex(p),R(p,q)],ex(q)),
        req(PRED,[],[no(p,q),ex(p)],both_ex(p,q)),
        req(PRED,CONS,[pa],pb),
        req(PRED,CONS,[pa,neg(pb)],ex(p)),
        req(PRED,CONS,[pa,neg(pa)],atom(r,b)),
        req(PRED,CONS,[xor(pa,atom(q,a)),pa],atom(q,a)),
        req(PRED,[],[],U(lambda x:disj(atom(r,x),neg(atom(r,x))))),
        req(PRED,[],[],E(lambda x:conj(atom(r,x),neg(atom(r,x)))))
    ]
def dummy_groups():
    return [build_group('AUTHORED-T1-DUMMY-NOT-FROZEN-SEED','chain',999),
            build_group('AUTHORED-T1-DUMMY-NOT-FROZEN-SEED','invariance',999)]
def model_certificate():
    return {'kind':'model','domain_size':2,'constants':{CONS[0]:0,CONS[1]:1},
            'relations':{p:[[0]],q:[],r:[]}}
class T1AuthoredTest(unittest.TestCase):
    def test_complete_truth_types_and_constants(self):
        self.assertEqual(sum(1 for _ in truth_models(PRED,[])),255)
        self.assertEqual(sum(1 for _ in truth_models(PRED,CONS)),4608)
        self.assertEqual(sum(1 for _ in truth_models(['a'],[])),3)
        seen={tuple(cm.values()) for _,_,_,cm in truth_models(['a'],CONS)}
        self.assertEqual(seen,{(0,0),(0,1),(1,0),(1,1)})
    def test_authored_direct_semantics_labels(self):
        labels=['underdetermined','entailed','refuted','underdetermined','entailed','inconsistent_premises','refuted','entailed','refuted']
        self.assertEqual([oracle(r)['label'] for r in examples()],labels)
        for r in examples():
            o=oracle(r);self.assertEqual(o['sat_counts']['premises'],o['sat_counts']['positive']+o['sat_counts']['negative'])
    def test_independent_source_model_validation(self):
        x=examples()[3];cert=model_certificate()
        self.assertTrue(verify_model(x,'negative',cert))
        with self.assertRaises(ValueError):verify_model(x,'positive',cert)
        bad=copy.deepcopy(cert);bad['relations'][p]=[]
        with self.assertRaises(ValueError):verify_model(x,'negative',bad)
        bad=copy.deepcopy(cert);bad['constants'][CONS[1]]=2
        with self.assertRaises(ValueError):verify_model(x,'negative',bad)
    def test_dummy_mechanics_not_actual_heldout(self):
        g,iv=dummy_groups();self.assertEqual(len(g),4);self.assertEqual(len(iv),4)
        self.assertEqual(len({canonical(x['request']) for x in g+iv}),8)
        self.assertEqual(g,dummy_groups()[0]);self.assertEqual(iv,dummy_groups()[1])
        self.assertEqual(len({x['id'] for x in g+iv}),8)
        self.assertEqual(len({oracle(x['request'])['label'] for x in iv}),1)
    def test_oracle_rejects_bad_schema_and_scope(self):
        x=examples()[0];x['signature']['predicates'][p]=2
        with self.assertRaises(ValueError):oracle(x)
        x=examples()[0];x['conclusion']=atom(p,var(9))
        with self.assertRaises(ValueError):oracle(x)
    def test_authored_controls_distinct(self):
        self.assertEqual([x['expected'] for x in controls()],['unsupported_fragment','unknown_resource_limit','invalid_request'])
        self.assertEqual(len({x['id'] for x in controls()}),3)
if __name__=='__main__':unittest.main()
