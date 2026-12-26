import copy,unittest,acquire as a
BLOCK=b"""# sent_id = synthetic-test
# text = Can't go.
1-2\tCan't\t_\t_\t_\t_\t_\t_\t_\t_
1\tCa\tcan\tAUX\tMD\t_\t3\taux\t_\t_
2\tn't\tnot\tPART\tRB\t_\t3\tadvmod\t_\t_
3\tgo\tgo\tVERB\tVB\t_\t0\troot\t_\tSpaceAfter=No
4\t.\t.\tPUNCT\t.\t_\t3\tpunct\t_\t_
"""
class Test(unittest.TestCase):
 def test_complete_explicit_edges_and_ports(self):
    d,status=a.context_payload(BLOCK,'authored-a');self.assertEqual(status,'eligible')
    f,x,z=a.project(d,(1,3),'literal');a.verify(d,f,x,z)
    self.assertEqual(len(x['body']['edges']),1);self.assertEqual(len(x['body']['vertices'][1]['outbound_open']),2)
    self.assertEqual(x['contexts'][0]['ordinal'],0);self.assertEqual(x['contexts'][0]['kind'],'wrapper')
    self.assertEqual(sum(c['kind']=='wrapper' for c in x['outbound_contexts'][1]),1)
    bad=copy.deepcopy(x);bad['body']['vertices'][1]['outbound_open'].pop()
    with self.assertRaises(ValueError):a.verify(d,f,bad,z)
 def test_distinct_group_support_and_root(self):
    d,_=a.context_payload(BLOCK,'authored-a');f,x,z=a.project(d,(3,),'literal');a.verify(d,f,x,z)
    self.assertFalse(a.support(x,[z,z])['reusable'])
    e,_=a.context_payload(BLOCK,'authored-b');g,y,t=a.project(e,(3,),'literal');self.assertEqual(f,g)
    self.assertTrue(a.support(x,[z,t])['reusable'])
 def test_virtual(self):
    d,_=a.context_payload(BLOCK.replace(b'1\tCa\t',b'1\tCan\t'),'authored-a')
    self.assertTrue(d['contexts'][1]['virtual_component'])
    self.assertIsNone(d['owners'][1]['component_span'])
if __name__=='__main__':unittest.main()
