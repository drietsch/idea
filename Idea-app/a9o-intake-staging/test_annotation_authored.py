import json,unittest,annotation_release as a,intake
class Test(unittest.TestCase):
 def test_bank(self):
  r={'id':'opaque-authored-row-A','group':'opaque-authored-group-A','partition':'acquisition','construction_id':'authored-cid','projection_receipt':{'source_sha256':'s','scene_sha256':'t','candidate_id':'c','syntax_projection_sha256':'p'},'projection_request':{},'source_custodian_receipt':{'authored':True}}
  t=dict(r,id='opaque-authored-row-B',group='opaque-authored-group-B',partition='reserved_confirmation')
  bank=a.build_bank({'A':r,'B':t},'authored-cid');self.assertEqual(len(bank),2);self.assertEqual(bank,sorted(bank,key=lambda x:x['row_sha256']));self.assertEqual(a.build_bank({'B':t,'A':r},'authored-cid'),bank)
  with self.assertRaises(ValueError):a.build_bank({'A':r,'B':dict(t,group=r['group'])},'authored-cid')
 def test_label_selected_only(self):
  base=b'{"identifier":"authored-0","directory":0,"sentence":"synthetic dummy","structured_rep":[[],[],[]],"evals":OPAQUE,"label":LABEL}'
  self.assertEqual(a.label_column(base.replace(b'LABEL',b'"true"')),(True,intake.sha(b'"true"')))
  self.assertEqual(a.label_column(base.replace(b'LABEL',b'false')),(False,intake.sha(b'false')))
  self.assertEqual(a.label_column(base.replace(b'LABEL',b'null')),(None,intake.sha(b'null')))
  with self.assertRaises(ValueError):a.build_bank({'A':{'id':'one','group':'g','partition':'acquisition','construction_id':'authored-cid','projection_receipt':{'source_sha256':'s','scene_sha256':'t','candidate_id':'c','syntax_projection_sha256':'p'},'projection_request':{},'source_custodian_receipt':{}}},'authored-cid')
  with self.assertRaises(ValueError):a.label_column(base.replace(b'LABEL',b'"OTHER"'))
if __name__=='__main__':unittest.main()
