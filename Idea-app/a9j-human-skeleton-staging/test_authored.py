import unittest
from discovery import *
class TestSkeleton(unittest.TestCase):
 def test_only_declared_lexemes(self):
  self.assertEqual(skeleton('There are two blue squares near 3 small circles.'),('There','are','<NUM:word>','<COLOR>','<SHAPE:plur>','near','<NUM:digit>','<SIZE>','<SHAPE:plur>','.'))
  self.assertEqual(skeleton('The triangular red object is bigger.'),('The','triangular','red','object','is','bigger','.'))
  self.assertEqual(skeleton('A square is Yellow.'),('A','<SHAPE:sing>','is','<COLOR>','.'))
 def test_count_groups_not_repeats(self):
  rows=[{'identifier':'999000-0','presentation_group':'999000','sentence':'There is a blue square.'},
        {'identifier':'999000-1','presentation_group':'999000','sentence':'There is a blue square.'},
        {'identifier':'999001-0','presentation_group':'999001','sentence':'There is a yellow circle.'}]
  s,rank=collect(rows);self.assertEqual((s['rows'],s['distinct_exact_sentences'],s['distinct_presentations'],s['distinct_skeletons']),(3,2,2,1))
  self.assertEqual((rank[0]['rows'],rank[0]['distinct_exact_sentences'],rank[0]['distinct_presentations']),(3,2,2))
  self.assertEqual(collect(list(reversed(rows))),(s,rank))
  bad=rows+[{'identifier':'999001-1','presentation_group':'999001','sentence':'A circle is blue.','label':'hidden'}]
  with self.assertRaises(ValueError):collect(bad)
if __name__=='__main__':unittest.main()
