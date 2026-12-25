import json,unittest
from unittest.mock import patch
import controller as c
class Test(unittest.TestCase):
 def test_exact_cohort_full_and_acquisition_only(self):
  q='How many authored spheres are there?';h=c.raw(q);rows=[]
  for i,(part,count) in enumerate([('reserved_confirmation',0),('acquisition',1),('acquisition',2),('reserved_confirmation',2)]):
   rows.append({'exact_surface_cohort':h,'question_raw_sha256':h,'group_id':f'authored-group-{i}','partition':part,'count':count,'row_id_sha256':c.raw(f'authored-row-{i}'),'raw_row_sha256':'x','question_byte_start':i,'question_byte_end':i+1})
  cohort=json.loads(c.C(c.src.feasibility(rows,'exact_surface_cohort')))
  plan=c.choose_cohorts(cohort,rows,expected=1);self.assertEqual(plan[0]['question_byte_start'],1)
  with self.assertRaises(ValueError):c.choose_cohorts(cohort,rows,expected=2)
  bad=json.loads(json.dumps(cohort));bad[0]['acquisition_groups']=999
  with self.assertRaises(ValueError):c.choose_cohorts(bad,rows,expected=1)
 def test_opaque_question_recovery(self):
  q='How many authored spheres are there?';b=c.C({'question':q,'image_index':8,'answer':'DUMMY_SECRET_A','program':['DUMMY_SECRET_P']});r={'question_byte_start':0,'question_byte_end':len(b),'raw_row_sha256':c.H(b),'cohort_sha256':c.raw(q)}
  orig=c.src.dec
  def guard(x):
   if b'DUMMY_SECRET_' in x:raise AssertionError('protected payload decoded')
   return orig(x)
  with patch.object(c.src,'dec',side_effect=guard):self.assertEqual(c.recover_question(b,r)['question'],q)
  with self.assertRaises(ValueError):c.recover_question(b,dict(r,cohort_sha256='0'*64))
 def test_no_semantic_proposal_flags(self):
  q='How many authored spheres are there?';p={'schema':'idea-a9p-count-question-syntax-proposals-v1','source_sha256':c.raw(q),'answer':None,'numeric_value_assigned':False,'answer_token_parse':False,'label_seen':False,'human_semantics_acquired':False,'whole_scene_scope_verified':False,'world_commitment':False,'raw_text_persisted':False,'selected_candidate':None,'interpretation_exhaustive':False,'query_kind_supplied_not_grounded':True,'candidates':[],'competing_locative_candidates':[],'candidate_count':0,'status':'abstain_unresolved_or_unsupported_question'}
  self.assertEqual(c.candidate_response(q,p),'abstain_unresolved_or_unsupported_question')
  with self.assertRaises(ValueError):c.candidate_response(q,dict(p,answer='dummy'))
  with self.assertRaises(ValueError):c.candidate_response(q,dict(p,label_seen=0))
if __name__=='__main__':unittest.main()
