#!/usr/bin/env python3
"""Authored global-vs-local source controls for independent parser/projection implementation."""
import unittest
import source_replay as r
def block_case(heads,wrappers,long_id=None,virtual=False,invalid_text=False,empty=False):
 # Artificial lexical forms, not external sentences. Wrapper rows supplied explicitly.
 n=len(heads);rows={i:[str(i),f'zz{i}',f'zz{i}','AUX','MD','_',str(heads[i-1]),'root' if heads[i-1]==0 else 'aux','_','_'] for i in range(1,n+1)}
 if long_id:rows[long_id][1]='z'*40
 mw={}
 for a,b in wrappers:
  for i in range(a,b+1):rows[i][1]=rows[i][2]=chr(97+i-a)
  form=''.join(rows[i][1] for i in range(a,b+1))
  if virtual and a==1:form='v'+form
  mw[a]=(b,[f'{a}-{b}',form,'_','_','_','_','_','_','_','_'])
 # Explicit physical row list, known scalar text offsets.
 text='';lines=[];owners=[];i=1
 while i<=n:
  if text:text+=' '
  start=len(text.encode())
  if i in mw:
   b,row=mw[i];text+=row[1];lines.append('\t'.join(row));owners.append((i,b,row,start,len(text.encode())))
  else:b=i;text+=rows[i][1]
  lines.extend('\t'.join(rows[k]) for k in range(i,b+1));i=b+1
 if empty:lines.append('1.1\tz\tz\tAUX\tMD\t_\t3\taux\t_\t_')
 if invalid_text:text+=' mismatch'
 sid='authored-local-geometry';doc='authored-document'
 raw=('# sent_id = '+sid+'\n# text = '+text+'\n'+'\n'.join(lines)).encode()
 # Independently build expected exact wrapper occurrence lookup for only supported wrappers.
 groups={};tree=r.d([r.h('\t'.join(rows[i])) for i in range(1,n+1)])
 for a,b,parent,start,end in owners:
  if b-a+1>4:continue
  comps=[dict(zip(('form','lemma','upos','xpos','feats'),rows[k][1:6])) for k in range(a,b+1)]
  if ''.join(c['form'] for c in comps)==parent[1]:
   off=0;rr=[]
   for c in comps:rr.append({'start':off,'end':off+len(c['form'].encode())});off=rr[-1]['end']
   align={'kind':'exact_partition','ranges':rr}
  else:align={'kind':'virtual_replace_whole'}
  variant=r.d({'kind':'wrapper','surface':parent[1],'components':comps,'alignment':align})
  witness={'group':r.d([r.SOURCE,doc]),'sentence_id_sha256':r.h(sid),'sentence_sha256':r.h(text),'block_sha256':r.h(raw),'parent_row_sha256':r.h('\t'.join(parent)),'span':{'start':start,'end':end},'component_rows':[r.h('\t'.join(rows[k])) for k in range(a,b+1)],'component_ids':list(range(a,b+1)),'complete_tree_sha256':tree}
  groups.setdefault(variant,{})[r.d(witness)]={**witness,'id':r.d(witness)}
 return raw,doc,groups
class SourceControls(unittest.TestCase):
 def test_long_source_short_complete_local_root(self):
  # root3 children1,2,4 then long chain; unrelated 5-component owner at 12–16.
  p=r.parse(*block_case([3,3,0,*range(3,18)],[(1,2),(12,16)]))
  self.assertEqual(len(p[0]),18);self.assertEqual(p[2][3],[1,2,4]);self.assertEqual(p[7],set(range(12,17)))
  fid,old,w,body=r.make(p,(3,),'literal');self.assertEqual(len(w['complete_star_receipts'][0]['all_basic_children']),3)
  self.assertEqual(len(body['owner_partition']),1)
  self.assertEqual(len(body['body']['vertices'][0]['outbound_open']),3)
 def test_unsupported_touched_and_long_degree_inventories(self):
  p=r.parse(*block_case([3,3,0]+[3]*15,[(1,2),(12,16)]))
  self.assertEqual(len(p[2][3]),17)
  self.assertTrue(set(p[2][3])&p[7]) # local scanner must refuse, not omit children
  q=r.parse(*block_case([3,3,0]+[3]*15,[(1,2)]))
  z=r.make(q,(3,),'literal')
  self.assertEqual(len(z[2]['complete_star_receipts'][0]['all_basic_children']),17)
  self.assertEqual(len(z[3]['body']['vertices'][0]['outbound_open']),17) # over-runtime degree retained
 def test_global_cycle_and_unconsumed_span_refuse(self):
  with self.assertRaises(ValueError):r.parse(*block_case([3,3,0,5,4],[(1,2)]))
  with self.assertRaises(ValueError):r.parse(*block_case([3,3,0],[(1,2)],invalid_text=True))
  with self.assertRaises(ValueError):r.parse(*block_case([3,3,0],[(1,2)],empty=True))
 def test_exact_owner_occurrence_and_virtual_no_fake_span(self):
  p=r.parse(*block_case([3,3,0,3,3],[(1,2),(4,5)]))
  q=r.make(p,(3,),'literal')[3]['owner_partition']
  self.assertEqual(len(q),2);self.assertEqual(q[0]['variant_id'],q[1]['variant_id'])
  self.assertNotEqual(p[3][1]['id'],p[3][4]['id'])
  v=r.parse(*block_case([3,3,0],[(1,2)],virtual=True))
  self.assertIsNone(v[3][1]['component_span'])
  self.assertEqual(r.make(v,(3,),'literal')[3]['owner_partition'][0]['alignment'],'virtual_replace_whole')
 def test_duplicate_witness_source_integrity(self):
  raw,doc,lookup=block_case([3,3,0],[(1,2)])
  with self.assertRaises(AssertionError):r.parse(raw,doc,{})
  p=r.parse(raw,doc,lookup);self.assertEqual(len(p[3]),3)
if __name__=='__main__':unittest.main()
