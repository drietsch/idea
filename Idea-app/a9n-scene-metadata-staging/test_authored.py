import json,unittest,scan
class Test(unittest.TestCase):
 def test_skip(self):
  # Opaque skipped payload deliberately non-JSON scalar: selected decoder never reads it.
  raw=b'{"identifier":"9-0","directory":0,"sentence":"escaped \\"quoted\\" [text]","label":OPAQUE,"structured_rep":[[],[],[]],"evals":{"x":[{"k":"}]]"}]}}'
  self.assertEqual(scan.select_row(raw),{'identifier':'9-0','directory':0,'structured_rep':[[],[],[]]})
  with self.assertRaises((ValueError,AssertionError)):scan.select_row(raw.replace(b'"directory":0',b'"directory":0,"directory":0'))
 def test_scene(self):
  obj={'type':'circle','color':'Black','size':10,'x_loc':90,'y_loc':0}
  self.assertEqual(len(scan.verify_scene([[obj,obj],[],[]])),2)
  for change in ({'x_loc':91},{'size':True},{'color':'unknown'},{'unexpected':0}):
   with self.assertRaises(ValueError):scan.verify_scene([[dict(obj,**change)],[],[]])
  with self.assertRaises(ValueError):scan.verify_scene([[obj]*9,[],[]])
if __name__=='__main__':unittest.main()
