import unittest
import audit
class Test(unittest.TestCase):
 def test_edit(self):
  self.assertEqual(audit.edit('vexy','vexies'),('y','ies'))
  self.assertEqual(audit.apply(('y','ies','xy'),'vexy'),'vexies')
  self.assertIsNone(audit.apply(('y','ies','xy'),'vezy'))
  self.assertIsNone(audit.edit('x','xx'))
  self.assertIsNone(audit.edit('same','same'))
 def test_independent_support_and_holdback(self):
  train=[x for x in ('vorp','zirp','terp','murp','forp','derp','qorp','kirp') if not audit.hold(x)][:3]
  held=next(x for x in ('norp','zarp','farp','durp','qirp','serp','varp','pirp','worp','jurp','narp','bexp','glerp','nerp') if audit.hold(x))
  groups={(x+'s',x,'NOUN','NNS',(('Number','Plur'),)):[1,{'s'+str(i)},{'d'+str(i)}] for i,x in enumerate(train+[held])}
  result,_=audit.calculate(groups)
  self.assertEqual(result['training_lemmas'],3); self.assertEqual(result['development_held_lemmas'],1)
  self.assertEqual(result['development_diagnostic']['correct_unique'],1)
  for v in groups.values():v[2]={'shared'}
  result,_=audit.calculate(groups)
  self.assertEqual(result['reusable_rules'],0);self.assertEqual(result['development_diagnostic']['unsupported'],1)
 def test_grouping(self):
  txt='# newdoc id = created-a\n# sent_id = created-1\n# text = Vorps vorps.\n1\tvorps\tvorp\tNOUN\tNNS\tNumber=Plur\t0\troot\t_\t_\n2\tvorps\tvorp\tNOUN\tNNS\tNumber=Plur\t1\tdep\t_\t_\n\n'
  g,s=audit.scan(txt);self.assertEqual(s['basic_tokens'],2);self.assertEqual(len(g),1);self.assertEqual(next(iter(g.values()))[0],2)
if __name__=='__main__':unittest.main()
