"""Authored fake rows only. Never open corpus or labels."""
import copy,unittest
from intake import *
def ob(shape,color):
    return {'type':shape,'color':color,'size':10,'x_loc':1,'y_loc':2}
SCENE=[[ob('circle','Yellow')],[ob('square','Black'),ob('circle','#0099ff')],[]]
TEXTS=['Every box has a yellow circle.','Some blue circles are yellow.','No boxes contain a square.','Each triangle is black.']
def candidates():
    return [{'identifier':'999000-0','presentation_group':'999000','sentence':TEXTS[0]},
            {'identifier':'999000-1','presentation_group':'999000','sentence':TEXTS[1]},
            {'identifier':'999001-0','presentation_group':'999001','sentence':TEXTS[0]},
            {'identifier':'999002-0','presentation_group':'999002','sentence':TEXTS[2]}]
class TestIntake(unittest.TestCase):
    def test_exact_regex_and_spans(self):
        for text in TEXTS:
            q,reason=lexical(text);self.assertIsNotNone(q);self.assertIsNone(reason)
            for s in q['role_spans'].values():verify_span(s,text)
        for text in ['Every box contains many circles.','A box has a circle.','All boxes has a circle.','Some circles is black.','Every yellow box contains a circle.','Every box contains a red circle.','Every box contains a circle and a square.']:
            self.assertIsNone(lexical(text)[0])
    def test_selection_deterministic_without_labels(self):
        rows=candidates();a,b=choose(rows);c,d=choose(list(reversed(rows)))
        self.assertEqual((a,b),(c,d));self.assertEqual(len({x['presentation_group'] for x in a}),len(a));self.assertEqual(len({x['sentence'] for x in a}),len(a))
        self.assertTrue(all('label' not in x for x in a))
    def test_membership_exact_and_outside_domain(self):
        q,_=lexical(TEXTS[0]);w=independent_membership(q,SCENE)
        self.assertEqual(w,{'universe':['box-0','box-1','box-2'],'restrictor':['box-0','box-1','box-2'],'scope':['box-0'],'complete_membership':True})
        q,_=lexical(TEXTS[1]);w=independent_membership(q,SCENE)
        self.assertEqual(w['universe'],['box-0-object-0','box-1-object-0','box-1-object-1'])
        self.assertEqual(w['restrictor'],['box-1-object-1']);self.assertEqual(w['scope'],['box-0-object-0'])
        big=copy.deepcopy(SCENE);big[2].extend([ob('circle','Black'),ob('circle','Black')])
        self.assertIsNone(independent_membership(q,big))
        self.assertEqual(expected_program(q),{'kind':'object_attribute','restrictor':[{'kind':'shape','value':'circle'},{'kind':'color','value':'#0099ff'}],'scope':{'kind':'color','value':'Yellow'}})
    def test_independent_candidate_receipt_binding(self):
        text=TEXTS[0];q,_=lexical(text);row={'identifier':'999000-0','sentence':text,'structured_rep':SCENE}
        construction={'operator_lemma':'every','semantic_contract_supplied':False,'interpretation_exhaustive':False}
        cid='gop-'+h(canon(construction))
        pr={'source_sha256':h(text),'construction_id':cid,'local_membership_program':expected_program(q),'role_spans':q['role_spans'],
            'joint_parse_verified':False,'sense_resolved':False,'lexical_evidence':[{'span':s}for s in q['role_spans'].values()],'terminal_punctuation':None}
        pid='goc-'+h(canon(pr));candidate={'candidate_id':pid,'construction_id':cid,'construction':construction,'projection':pr,'source_backed_syntax_only':True,'candidate_selected':False,'semantic_family':None,'world_commitment':False}
        proposal={'source_sha256':h(text),'status':'syntactic_candidates_require_attestation','candidate_count':1,'candidates':[candidate],'world_commitment':False,'selected_candidate':None,'semantic_family_selected':False,'human_semantics_acquired':False}
        projection={'source_sha256':h(text),'scene_sha256':scene_sha(SCENE),'candidate_id':pid,'construction_id':cid,'projection_sha256':h(canon(pr)),
            'label_seen':False,'target_operator_selected':False,'independent_attestation_required':True,'world_commitment':False,
            'status':'conditional_complete_membership_requires_attestation','independent_set_membership_replay':True,'world':independent_membership(q,SCENE)}
        out={'proposal_ok':True,'proposal':proposal,'projection_ok':True,'projection':projection}
        status,att=check(row,out);self.assertEqual(status,'independent_exact_membership');self.assertFalse(att['human_label_seen'])
        bad=copy.deepcopy(out);bad['projection']['world']['scope']=['box-1']
        with self.assertRaises(ValueError):check(row,bad)
        bad=copy.deepcopy(out);bad['projection']['label_seen']=True
        with self.assertRaises(ValueError):check(row,bad)
        bad=copy.deepcopy(out);bad['proposal']['candidates']*=2;bad['proposal']['candidate_count']=2
        self.assertEqual(check(row,bad),('ambiguous_syntax_candidates',None))
if __name__=='__main__':unittest.main()
