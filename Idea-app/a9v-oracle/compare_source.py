#!/usr/bin/env python3
"""Exact independent audit of entire acquisition result; no sampling or threshold tuning."""
import argparse,pathlib,json,hashlib,collections as C
def d(x):return hashlib.sha256(json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()).hexdigest()
def need(x,m):
 if not x:raise ValueError(m)
def run(independent,producer,denominator,aggregate):
 e=independent['entries'];f=producer['entries'];need(set(e)==set(f),'body inventory')
 count=0;reusable=0
 for fid,x in e.items():
  y=f[fid];body={k:y[k] for k in ('body','contexts','incoming_contexts','outbound_contexts','owner_partition')}
  need(d(body)==fid,'producer normalized body hash')
  need(d({k:v for k,v in body.items() if k!='owner_partition'})==x['legacy_id'],'legacy normalized body')
  expected={m[3]:(m[0],m[1],m[2]) for m in x['source_members']}
  actual=y['witnesses'];need(set(expected)==set(actual)==set(y['witness_sha256']),'exact witness IDs')
  for wid,w in actual.items():
   need(d(w)==wid and w['fragment_sha256']==fid,'receipt hash')
   need(expected[wid]==(w['block_sha256'],w['original_mapping'],body['body']['abstraction']),'source member mapping')
   count+=1
  docs={w['group'] for w in actual.values()}
  slotkeys=[str(v['vertex']) for v in body['body']['vertices'] if 'slot' in v['lexical']]
  slot_meta={}
  for k in slotkeys:
   gs={w['group'] for w in actual.values()};ls={w['slot_lemma_sha256'][k] for w in actual.values()}
   slot_meta[k]={'doc_count':len(gs),'lemma_count':len(ls),'cross_doc_distinct':len(gs)>=2 and len(ls)>=2}
  full_support={'document_count':len(docs),'witness_count':len(actual),'reusable':len(docs)>=2 and all(s['cross_doc_distinct'] for s in slot_meta.values()),'slots':slot_meta}
  need(x['reusable']==y['support']['reusable'] and full_support==y['support'],'full group/slot support')
  reusable+=x['reusable']
 ind_den=independent['denominator'];need(len(ind_den)==len(denominator)==12544,'block denominator')
 nprojs=0
 for x,y in zip(ind_den,denominator):
  need(x['block_sha256']==y['block_sha256'],'block sequence')
  if x['status']=='invalid':
   # Both classify invalid; reason terminology intentionally independent.
   need(y['status'] not in ('eligible','no_wrapper') and not y['projections'],'invalid block mismatch')
   continue
  need(x['status']==y['status'],'block status')
  if x['status']=='no_wrapper':need(not y['projections'],'empty projection inventory');continue
  need(x['complete_tree_sha256']==y['complete_tree_sha256'] and x['basic_tokens']==y['basic_tokens'],'complete tree metadata')
  # Sequence not semantically significant, exact key/value inventory is.
  keys=lambda p:(tuple(p['source_ids']),p['mode'])
  ix={keys(p):p for p in x['projections']};iy={keys(p):p for p in y['projections']}
  need(len(ix)==len(x['projections']) and len(iy)==len(y['projections']) and ix==iy,'projection dispositions or exact IDs')
  nprojs+=len(ix)
 a=aggregate['counts'];b=independent['counts']
 need((a['catalog_bodies'],a['witnesses'],a['reusable_bodies'],a['reusable_witnesses'],a['combined_body_count'],a['combined_witness_count'])==(b['bodies'],b['witnesses'],b['reusable_bodies'],b['reusable_witnesses'],b['combined_with_base_43352'],b['combined_witnesses']),'caps/counts')
 need(aggregate['projection_statuses']==independent['projection_statuses'],'projection totals')
 need(not independent['fits_caps'] and not aggregate['body_cap_pass'] and aggregate['witness_cap_pass'] and not aggregate['runtime_authorized'],'fail closed gate')
 return {'exact_independent_replay':True,'blocks':len(ind_den),'projection_mode_records':nprojs,'body_hashes':len(e),'full_witness_hashes':count,'reusable_bodies':reusable,'combined_bodies':b['combined_with_base_43352'],'combined_witnesses':b['combined_witnesses'],'fits_caps':False,'degree_unplaceable_projection_kept':b['degree_unplaceable_projection'],'semantic_claim':False,'runtime_authorized':False}
def main():
 p=argparse.ArgumentParser();p.add_argument('independent',type=pathlib.Path);p.add_argument('producer_dir',type=pathlib.Path);a=p.parse_args()
 data=json.loads(a.independent.read_bytes());p0=a.producer_dir
 f,t,g=(json.loads((p0/n).read_bytes()) for n in ('PRIVATE-FEASIBILITY-INVENTORY.json','PRIVATE-DENOMINATOR.json','AGGREGATE.json'))
 print(json.dumps(run(data,f,t,g),sort_keys=True))
if __name__=='__main__':main()
