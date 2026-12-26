"""New authored test fixtures, no FOLIO or other human/private corpus."""
import unittest
from collections import Counter
import guarded_projection as gp
from guarded_projection import GuardedProjection,digest
from semantic_equivalence import equivalent
S0=('predicate',0);S1=('predicate',1);T=('bound',0)
F=[('literal','each'),('slot',S0),('literal','is'),('slot',S1),('literal','.')]
A=('∀',('→',('atom',S0,T),('atom',S1,T)))
B=('∃',('∧',('atom',S0,T),('atom',S1,T)))
def row(f=F,a=A,s='confirmed_reusable'):
    return {'frame':f,'rule_id':digest(f),'status':s,'alternatives':[{'ast':a}], 'train_replay_counts':{'match':2}}
LEX=[{'kind':'predicate','words':[w],'evidence':[{'opaque_fixture':w}]}for w in ('kayak','buoyant','apricot','fragrant')]
def g(rows=(),lex=LEX):
    rows=list(rows)or[row()]
    return GuardedProjection(rows,lex,digest([rows,lex]),Counter(r['status']for r in rows))
class Checks(unittest.TestCase):
    def test_slot_recombination_only(self):
        self.assertEqual(g().propose('Each apricot is buoyant.')['status'],'conditional_literal_formula')
        self.assertEqual(g().propose('Every apricot is buoyant.')['status'],'unsupported')
        self.assertEqual(g().propose('Each unknown is buoyant.')['status'],'unsupported')
    def test_blocked_never_votes(self):
        x=row(s='blocked_applicable_counterevidence');x['train_replay_counts']={'contradiction':1}
        r=g([x]).propose('Each kayak is buoyant.')
        self.assertEqual(r['status'],'unresolved_relevant_rule');self.assertIsNone(r['formula']);self.assertEqual(len(r['raw_rows']),1)
    def test_distinct_frames_can_match_and_block(self):
        f=[('literal','each'),('slot',S0),('slot',S1),('literal','.')]
        x=row(f,s='insufficient_support');l=LEX+[{'kind':'predicate','words':['is','buoyant'],'evidence':['opaque authored']}]
        r=g([row(),x],l).propose('Each kayak is buoyant.')
        self.assertEqual(r['status'],'unresolved_relevant_rule');self.assertEqual(len(r['raw_rows']),2)
    def test_predicate_identity(self):
        self.assertEqual(g().propose('Each kayak is kayak.')['status'],'unsupported')
    def test_atomic_raw_cap(self):
        r=g().propose('a '*33);self.assertIsNone(r['raw_rows']);self.assertFalse(r['complete'])
    def test_ast_equivalence_and_counterexample(self):
        p=('atom','p',T);q=('atom','q',T);left=('∀',('→',p,q))
        self.assertTrue(equivalent(left,('∀',('∨',('¬',p),q)))['equivalent'])
        flip=('∀',('→',q,p));r=equivalent(left,flip)
        self.assertFalse(r['equivalent']);self.assertNotEqual(r['witness']['left'],r['witness']['right'])
        self.assertIsNone(equivalent(left,('∀',('→',p,('atom','other',T))))['equivalent'])
    def test_no_existential_import(self):
        p=('atom','p',T);q=('atom','q',T)
        self.assertFalse(equivalent(('∀',('→',p,q)),('∃',('∧',p,q)))['equivalent'])
    def test_free_var_refusal(self):
        x=('atom','p',('bound',0));self.assertIsNone(equivalent(x,x)['equivalent'])
    def test_nonvacuous_global_work_cap(self):
        old=gp.MAX_GLOBAL_WORK
        try:
            gp.MAX_GLOBAL_WORK=1;r=g().propose('Each kayak is buoyant.')
            self.assertEqual(r['reason'],'aggregate_match_work');self.assertIsNone(r['raw_rows'])
        finally:gp.MAX_GLOBAL_WORK=old
    def test_wrong_expected_census_refusal(self):
        with self.assertRaises(gp.Refuse):GuardedProjection([row()],LEX,digest([[row()],LEX]),{'confirmed_reusable':18})
if __name__=='__main__':unittest.main()
