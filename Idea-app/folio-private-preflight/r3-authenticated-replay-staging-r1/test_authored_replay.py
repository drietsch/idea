"""Reconstructed independent authored fixtures only; no private data file."""
import unittest,sys,importlib.util,copy
from pathlib import Path
import custody_replay as cr
import independent_inventory as ii
HERE=Path(__file__).resolve().parent
def module(name,path):
    s=importlib.util.spec_from_file_location(name,path);m=importlib.util.module_from_spec(s);sys.modules[name]=m;s.loader.exec_module(m);return m
sys.path.insert(0,str(HERE.parent/'training-only'));sys.path.insert(0,str(HERE.parent/'pipeline'))
old=module('old_authored_fixture_driver',HERE.parent/'training-only/train_driver.py')
oldr2=module('old_authored_fixture_carrier',HERE.parent/'train-schema-remediation-r2/remediation.py')
guardmod=module('guard_authored_fixture',HERE.parent/'independent-validation-preflight-r1/guarded_projection.py')
def pair(g,raw,f):
    return {'receipt_id':cr.digest([g,raw,f]),'group':g,'raw':raw,'formula':f,'origins':[{'row_uid':cr.digest([g,raw]),'position':0,'role':'premise'}]}
A=pair('fixture-g1','Each kayak is buoyant.','∀x (Kayak(x) → Buoyant(x))')
B=pair('fixture-g2','Each apricot is fragrant.','∀y (Apricot(y) → Fragrant(y))')
C=pair('fixture-g3','Each kayak is fragrant.','∀x (Unaligned(x) → Fragrant(x))')
def both(p):
    a=ii.rebuild(p);b=old.acquire_inventory(p);assert cr.canon(a)==cr.canon(b),'independent/source fixture inventory mismatch';return a
def read_ref(inv,raw):
    r,l=inv['rules'],inv['literal_lexicon'];g=guardmod.GuardedProjection(r,l,cr.digest([r,l]),inv['rule_counts'])
    a=g.propose(raw);b=ii.full_guard_reference(r,l,raw);assert cr.canon({k:v for k,v in a.items()if k!='reason'})==cr.canon(b),'independent/all-status guard fixture mismatch';return a
def row(story,ex,prem,forms,concl='Authored scenario conclusion.'):
    return {'story_id':story,'example_id':ex,'source':'authored-fixture-origin','premises':prem,'premises-FOL':forms,'conclusion':concl,'label':'opaque-authored-type-only'}
def wire(rows):return b'\n'.join(cr.canon(x)for x in rows)+b'\n'
def compare_custody(rows,validation=()):
    data=wire(rows);ours=cr.reconstruct(data,set(validation));r,m=oldr2.build_rows(data,set(validation));p=oldr2.r1.pairs_from_rows(r)
    assert ours[0]['rows']==r and ours[0]['malformed']==m and ours[1]==p,'independent/source custody fixture mismatch';return ours
class Tests(unittest.TestCase):
    def test_exact_rule_and_lexicon_census(self):
        inv=both([A,B]);self.assertEqual(inv['rule_counts'],{'confirmed_reusable':1});self.assertEqual(len(inv['literal_lexicon']),4);self.assertEqual(inv['replay_match_checks'],2)
    def test_relevant_blocked_counterevidence(self):
        inv=both([A,B,C]);self.assertEqual(inv['rule_counts'],{'blocked_applicable_counterevidence':1});r=read_ref(inv,'Each apricot is buoyant.')
        self.assertEqual(r['status'],'unresolved_relevant_rule');self.assertIsNone(r['formula']);self.assertEqual(len(r['raw_rows']),1)
    def test_conflicting_frame_all_alternatives(self):
        p=pair('fixture-g3','Each apricot is fragrant.','∃z (Apricot(z) ∧ Fragrant(z))');inv=both([A,B,p]);self.assertEqual(inv['rule_counts'],{'conflict':1});self.assertEqual(len(read_ref(inv,'Each kayak is buoyant.')['raw_rows']),2)
    def test_same_group_no_promotion(self):
        self.assertEqual(both([A,pair(A['group'],B['raw'],B['formula'])])['rule_counts'],{'insufficient_support':1})
    def test_novel_slot_vs_missing_scaffold(self):
        inv=both([A,B]);self.assertEqual(read_ref(inv,'Each apricot is buoyant.')['status'],'conditional_literal_formula');self.assertEqual(read_ref(inv,'Every apricot is buoyant.')['status'],'unsupported');self.assertEqual(read_ref(inv,'Each unknown is buoyant.')['status'],'unsupported')
    def test_repeat_identity_and_alpha(self):
        x=pair('g4','Each kayak resembles kayak.','∀z (Kayak(z) → Kayak(z))');y=pair('g5','Each apricot resembles apricot.','∀y (Apricot(y) → Apricot(y))');inv=both([x,y]);self.assertEqual(read_ref(inv,'Each kayak resembles apricot.')['status'],'unsupported');self.assertEqual(read_ref(inv,'Each apricot resembles apricot.')['status'],'conditional_literal_formula')
    def test_spelling_overlap(self):
        p=pair('g7','Blue glass rests.','∃x (BlueGlass(x) ∧ Glass(x))');self.assertEqual(both([A,B,p])['alignment_rejections'][p['receipt_id']],'overlapping_literal_alignment');p=pair('g8','Blue glass rests.','BlueGlass(BlueGlass)');self.assertEqual(both([A,B,p])['alignment_rejections'][p['receipt_id']],'typed_symbol_limit')
    def test_parser(self):
        for f in ('∀x (Kayak(x) → (Buoyant(x) ∨ ¬Fragrant(x)))','∀x ∃y (Kayak(x) ↔ Apricot(y))','Kayak(Hopper) → Buoyant(Flyer) → Fragrant(Sprout)','¬(Kayak(Hopper) ⊕ Buoyant(Hopper))'):self.assertEqual(ii.parse(f),old.parse(f))
        for f in ('Kayak(x)','Kayak(x,y)','Kayak(f(x))','∀x ∃x Kayak(x)','∀x (Kayak(x) ⇒ Buoyant(x))','Kayak(Hopper) ⊕ Buoyant(Hopper) ↔ Fragrant(Hopper)','Kayak(Hopper) trailing','∀x'):
            with self.assertRaises(ValueError)as a:ii.parse(f)
            with self.assertRaises(ValueError)as b:old.parse(f)
            self.assertEqual(str(a.exception),str(b.exception))
    def test_cap_refusal_no_partial_rows(self):
        self.assertIsNone(read_ref(both([A,B]),'word '*33)['raw_rows']);oldcap=ii.MAX_GUARD_WORK;guardcap=guardmod.MAX_GLOBAL_WORK
        try:
            ii.MAX_GUARD_WORK=guardmod.MAX_GLOBAL_WORK=1;r=read_ref(both([A,B]),A['raw']);self.assertFalse(r['complete']);self.assertIsNone(r['raw_rows'])
        finally:ii.MAX_GUARD_WORK=oldcap;guardmod.MAX_GLOBAL_WORK=guardcap
    def test_custody_dedup_origins(self):
        a=row(1,1,[A['raw']],[A['formula']]);b=row(1,2,[A['raw']],[A['formula']],'Separate authored conclusion.')
        _,p,q,_=compare_custody([a,b]);self.assertEqual(len(p),1);self.assertEqual(len(p[0]['origins']),2);self.assertEqual(q['conclusions_used_as_teacher'],0);self.assertTrue(all(o['role']=='premise'for o in p[0]['origins']));self.assertNotIn('label',p[0])
    def test_validation_linkage(self):
        a=row(1,1,[A['raw']],[A['formula']],'Separate authored conclusion number one.');b=row(1,2,[A['raw']],[A['formula']],'Separate authored conclusion number two.')
        _,p,q,_=compare_custody([a,b],cr.fingerprints(a['conclusion']));self.assertFalse(p);self.assertEqual(q['dispositions'],{'validation_overlap':1,'linked_validation_overlap':1})
    def test_blank_carrier(self):
        p=['A named authored premise alpha.','Second authored premise beta.','Third authored premise gamma.','Fourth authored premise delta.','Fifth authored premise epsilon.'];g=['P(C)']*5
        a=row(1,1,p+[''],g);b=row(1,2,p,g);_,pairs,q,_=compare_custody([a,b]);self.assertFalse(pairs);self.assertEqual(q['dispositions'],{'malformed_annotation':1,'linked_malformed_annotation':1})
    def test_duplicate_example(self):
        a=row(1,1,[A['raw']],[A['formula']]);b=row(2,1,[B['raw']],[B['formula']]);_,p,q,_=compare_custody([a,b]);self.assertFalse(p);self.assertEqual(q['duplicate_example_rows'],2)
    def test_source_story_conflict(self):
        a=row(1,1,[A['raw']],[A['formula']]);b=row(1,2,[B['raw']],[B['formula']]);_,p,q,_=compare_custody([a,b]);self.assertFalse(p);self.assertEqual(q['source_story_conflict_rows'],2)
    def test_nonempty_malformed_raw(self):
        a=row(1,1,[A['raw']],[A['formula']]);_,p,q,_=compare_custody([a,{'unexpected':'authored'}]);self.assertFalse(p);self.assertEqual(q['dispositions'],{'malformed_raw_linkage_unresolved':1,'malformed_raw':1})
    def test_privacy_group_precedes_validation(self):
        a=row(1,1,[A['raw']],[A['formula']],'fictional@example.test');b=row(1,2,[A['raw']],[A['formula']],'Authored clean note.')
        _,p,q,_=compare_custody([a,b],cr.fingerprints(a['conclusion']));self.assertFalse(p);self.assertEqual(q['dispositions'],{'contact_like_private':1,'linked_contact_like_private':1})
    def test_pair_origin_tampering(self):
        x=copy.deepcopy(A);x['origins'][0]['role']='conclusion'
        with self.assertRaises(cr.Refuse):ii.rebuild([x])
    def test_guard_input_pin(self):
        inv=both([A,B]);lex=inv['literal_lexicon'];records=inv['rules']
        with self.assertRaises(guardmod.Refuse):guardmod.GuardedProjection([],lex,cr.digest([records,lex]),inv['rule_counts'])
    def test_no_guard_authority_on_unaligned_relevant(self):
        r=read_ref(both([A,B,C]),C['raw']);self.assertEqual(r['status'],'unresolved_relevant_rule');self.assertFalse(r['world_commitment'])
if __name__=='__main__':unittest.main()
