import unittest,guarded_driver as d,intake
class Test(unittest.TestCase):
 def test_pick(self):
  e={'a':{'id':'authored-alpha','count':0},'b':{'id':'authored-beta','count':2},'c':{'id':'authored-gamma','count':2},'d':{'id':'authored-delta','count':1}}
  b={'bank':[{'row_sha256':k,'partition':'reserved_confirmation' if k=='d' else 'acquisition'} for k in e]}
  rem,counts,k=d.pick(e,b,{'a'},{'count':2});self.assertEqual(rem,['b','c']);self.assertEqual(counts,[2]);self.assertEqual(k,min(('b','c'),key=lambda k:intake.order('row:'+e[k]['id'])))
  with self.assertRaises(ValueError):d.pick(e,b,{'a'},{'count':1})
if __name__=='__main__':unittest.main()
