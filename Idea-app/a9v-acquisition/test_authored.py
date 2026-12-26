import unittest,copy,acquire as a
def make(n=4,long=False,wide=False,unsupported=False):
    # invented repeated surface, source chain with a wrapper at 1-2
    forms=['Na','vi','kem']+[('a'*33 if unsupported and i==n else f'xo{i}') for i in range(4,n+1)]
    s='Navi '+' '.join(forms[2:])
    # All rows form chain to token3 except wide version; distant unsupported at n.
    lines=['# sent_id = a9v-authored-1','# text = '+s,'1-2\tNavi\t_\t_\t_\t_\t_\t_\t_\t_']
    for i,f in enumerate(forms,1):
        h=3 if i<=2 else (0 if i==3 else (3 if wide else i-1))
        lines.append('\t'.join(map(str,[i,f,f.lower(),'NOUN','NN','_',h,'root' if h==0 else 'dep','_','_'])))
    return '\n'.join(lines).encode()
class Test(unittest.TestCase):
 def test_long_local(self):
    d,s=a.context_payload(make(20),'fixture');self.assertEqual(s,'eligible')
    f=a.project(d,(1,3),'literal');self.assertIsNotNone(f)
    self.assertEqual(len(f[1]['owner_partition']),1)
    self.assertEqual(len(f[1]['owner_partition'][0]['roles']),2)
    self.assertTrue(len(d['rows'])>16)
 def test_unsupported_distant(self):
    d,s=a.context_payload(make(20,unsupported=True),'fixture')
    self.assertIsNone(d['contexts'][20]);self.assertIsNotNone(a.project(d,(1,3),'literal'))
    d,s=a.context_payload(make(20,wide=True,unsupported=True),'fixture')
    self.assertIsNone(a.project(d,(1,3),'literal'))
 def test_wide_kept(self):
    d,s=a.context_payload(make(20,wide=True),'fixture')
    p=a.project(d,(3,),'literal');self.assertEqual(len(p[1]['body']['vertices'][0]['outbound_open']),19)
 def test_owner_alpha_and_split(self):
    d,_=a.context_payload(make(),'fixture')
    _,f,_,z,_,_=a.project(d,(1,3),'literal')
    zz=copy.deepcopy(z)
    for star in zz['complete_star_receipts']:
      for tok in [star['center'],*([] if star['governor'] is None else [star['governor']]),*star['all_basic_children']]:
        if tok['context']['kind']=='wrapper':tok['owner']['id']='alpha-renamed'
    self.assertEqual(a.partition(f,zz),f['owner_partition'])
    for star in zz['complete_star_receipts']:
      for tok in star['all_basic_children']:
        if tok['id']==2:tok['owner']['id']='second-owner'
    self.assertEqual(len(a.partition(f,zz)),2)
 def test_invalid_full_tree(self):
    with self.assertRaises(ValueError):a.context_payload(make(20).replace(b'20\txo20\txo20\tNOUN\tNN\t_\t19',b'20\txo20\txo20\tNOUN\tNN\t_\t20'),'fixture')
if __name__=='__main__':unittest.main()
