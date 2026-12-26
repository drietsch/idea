#!/usr/bin/env python3
"""Independent canonical IDs + exact wrapper/source witness cross-check; aggregates only."""
import argparse,pathlib,json,hashlib
H=lambda x:hashlib.sha256(json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()).hexdigest()
raw=lambda s:hashlib.sha256(s.encode()).hexdigest()
def main():
 p=argparse.ArgumentParser();p.add_argument('stars',type=pathlib.Path);p.add_argument('wrappers',type=pathlib.Path);a=p.parse_args()
 x=a.stars.read_bytes();y=a.wrappers.read_bytes()
 assert hashlib.sha256(x).hexdigest()=='63d732723729057de9bf1202a28aec00c4144673e99b5561cab5ca79ca61bd21'
 assert hashlib.sha256(y).hexdigest()=='9925aaa57006323d845f2a01382eab496590bead480d3e988f546581defd8eeb'
 s=json.loads(x);c=json.loads(y)
 lookup={v['id']:(v,{w['id']:w for w in v['witnesses']}) for v in c['variants']}; ncheck=nw=nreuse=nwreuse=0
 for id,v in s['entries'].items():
  assert id==H({k:v[k] for k in ('body','contexts','incoming_contexts','outbound_contexts')})
  assert v['witness_sha256']==sorted(v['witnesses'])
  nw+=len(v['witnesses'])
  if v['support']['reusable']:nreuse+=1;nwreuse+=len(v['witnesses'])
  for wid,w in v['witnesses'].items():
   assert wid==H(w)
   for z in w['complete_star_receipts']:
    for tok in [z['center'],*([] if z['governor'] is None else [z['governor']]),*z['all_basic_children']]:
     ctx=tok['context']
     if ctx['kind']=='plain':continue
     u,ws=lookup[ctx['variant_id']]; t=ws[tok['owner']['id']]; i=ctx['ordinal']; comp=u['components'][i]
     assert len(u['components'])==ctx['arity']
     assert t['group']==w['group'] and t['sentence_id_sha256']==w['sentence_id_sha256'] and t['sentence_sha256']==w['source_text_sha256'] and t['block_sha256']==w['block_sha256'] and t['complete_tree_sha256']==w['complete_tree_sha256']
     assert t['component_ids'][i]==tok['id'] and t['component_rows'][i]==tok['row_sha256']
     assert raw(comp['form'])==tok['form_sha256'] and raw(comp['lemma'])==tok['lemma_sha256']
     assert t['parent_row_sha256']==tok['owner']['parent_row_sha256'] and t['span']==tok['owner']['span']
     if u['alignment']['kind']=='exact_partition':
      rr=u['alignment']['ranges'][i]
      assert tok['owner']['component_span']==[t['span']['start']+rr['start'],t['span']['start']+rr['end']]
     else:assert tok['owner']['component_span'] is None
     ncheck+=1
 result={'star_ids':len(s['entries']),'witness_ids':nw,'reusable':nreuse,'reusable_witnesses':nwreuse,'cross_catalogue_exact_component_occurrence_checks':ncheck}
 assert tuple(result.values())==(6464,6714,49,126,15249)
 print(json.dumps(result,sort_keys=True))
if __name__=='__main__':main()
