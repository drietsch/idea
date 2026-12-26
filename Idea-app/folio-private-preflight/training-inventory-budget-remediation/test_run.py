#!/usr/bin/env python3
"""Authored cardinality controls; no real train pairs or outputs read."""
import itertools,unittest
from run import fg,set_bounds,bounds,old
def ex(g,i,text,formula):return fg.Example(g,str(i),text,formula)
class Test(unittest.TestCase):
    def tearDown(self):
        fg.MAX_RULES=256;fg.MAX_ALTERNATIVE_AST=64
    def test_complete_frame_bound(self):
        rows=[ex(str(i),i,f"Marker{i} every prism is solid.","∀x (Prism(x) → Solid(x))")for i in range(257)]
        g=fg.Grammar()
        with self.assertRaisesRegex(fg.Refuse,"rule_inventory_budget"):g.learn(rows)
        self.assertFalse(g.complete)
        set_bounds(len(rows));g=fg.Grammar();g.learn(rows)
        self.assertTrue(g.complete);self.assertEqual(len(g.inventory()),257)
        self.assertTrue(all(status=="insufficient_support"for _,status,_ in g.inventory()))
    def test_complete_alternatives_preserve_conflict(self):
        ops=("∧","∨","→","↔","⊕")
        combos=list(itertools.product(ops,ops,("","¬"),("","¬")))[:65]
        rows=[ex(str(i),i,"Every prism is solid.",f"∀x ({n1}Prism(x) {a} ({n2}Solid(x) {b} Prism(x)))")for i,(a,b,n1,n2)in enumerate(combos)]
        g=fg.Grammar()
        with self.assertRaisesRegex(fg.Refuse,"alternative_ast_budget"):g.learn(rows)
        set_bounds(len(rows));g=fg.Grammar();g.learn(rows)
        self.assertEqual(len(g.inventory()),1);self.assertEqual(g.inventory()[0][1],"conflict")
        self.assertEqual(len(g.inventory()[0][2]),65)
        self.assertEqual(g.predict("Every prism is solid.")["status"],"unresolved_relevant_rule")
    def test_frozen_original_bounds(self):
        b=bounds(1604);self.assertEqual(b["max_rules"],1604);self.assertEqual(b["max_alternative_ast_per_frame"],1604)
        self.assertEqual(b["max_replay_checks"],old.MAX_REPLAY_MATCHES)
        self.assertEqual(b["max_match_states_per_frame"],4096)
        self.assertLessEqual((1604//2)*1604,b["max_replay_checks"])
if __name__=="__main__":unittest.main()
