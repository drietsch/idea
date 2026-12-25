import unittest,intake
class Test(unittest.TestCase):
 def test_prefilter(self):
  for s in ('There are Q7 blue triangles.','  THERE IS unseen square   ','there are Z circles'):
   self.assertIsNotNone(intake.lex(s))
  for s in ('There are Q7 blue triangles in a box.','There are no triangles or circles.','There are Q7 blocks.','There are Q7 red circles.','There are Q7 circles?','There are Q7 Q8 circles'):
   self.assertIsNone(intake.lex(s))
  self.assertNotEqual(intake.lex('There are Q7 circles')['opaque_token_sha256'],intake.lex('There are Q8 circles')['opaque_token_sha256'])
 def test_round_robin(self):
  rows=[{'id':f'r{i}', 'group':f'g{i//2}','construction_id':'authored-opaque-A','count':i%9} for i in range(1000)]
  a,b=intake.selection(rows); x,y=intake.selection(list(reversed(rows)))
  self.assertEqual(a,x);self.assertEqual(b,y);self.assertEqual(len(a),36);self.assertEqual(len({r['group'] for r in a}),36)
  self.assertEqual(sum(r['partition']=='reserved_confirmation' for r in a),7)
  self.assertTrue(all(intake.reservation(r['group'])==(r['partition']=='reserved_confirmation') for r in a))
  self.assertIn(0,{r['count'] for r in a})
 def test_independent_members(self):
  o=lambda s,c,i:{'type':s,'color':c,'size':10,'x_loc':10*i,'y_loc':0}
  sc=[[o('circle','Black',0),o('circle','Yellow',1)],[o('square','Black',0)],[]]
  w,t,c=intake.independent_world(sc,[{'kind':'shape','value':'circle'},{'kind':'color','value':'Black'}]);self.assertEqual(w['members'],['box-0-object-0']);self.assertEqual(t,[2,1,0]);self.assertEqual(c,[1,0,0]);self.assertEqual(len(w['complete_ids']),3)
if __name__=='__main__':unittest.main()
