#!/usr/bin/env python3
"""Independent exhaustive placement inventory from frozen authored source fixture.
No candidate output, no source corpus. Supports branch-by-branch pruning audit."""
import argparse,itertools,json,pathlib
from oracle import H,raw,PLAIN,typed,wc_components,instance_choices,explicit_parents,rust_tuple_hash,canon
def domains_for(case,path):
 tokens=case['source']['tokens'];variants={v['id']:v for v in case['wrapper']['variants']};components=[]
 for i,vid in enumerate(path['variant_ids']):
  t=tokens[i]
  if vid is None:
   cls=[]
   for r in t['readings']:
    key={k:r[k]for k in ('start','end','surface','lemma','lemma_sha256','upos','xpos','feats')}
    c=typed(r['surface'],r['lemma'],r['upos'],r['admitted']);c['class_id']='a9s-class-'+H(key);cls.append(c)
   if cls:components.append(cls)
  else:
   v=variants[vid]
   for j,c in enumerate(wc_components(v)):
    src=v['components'][j];obj={k:src[k] for k in ('form','lemma','upos','xpos','feats')}
    c['class_id']='a9tc-class-'+rust_tuple_hash([i,vid,j,obj]);components.append([c])
 assert [sorted(c['class_id']for c in cs)for cs in components]==path['component_classes']
 entries={**case['base_catalog']['entries'],**case['star_catalog']['entries']}
 placements={}
 for cs in itertools.product(*components):
  for id,e,m,explicit in instance_choices(cs,entries):
   px={i:{'class_id':cs[i]['class_id'],'parent':{'kind':'root'} if p is None else {'kind':'edge','head':p[0],'relation':p[1]}}for i,p in explicit.items()}
   key=(id,tuple(m),tuple(cs[i]['class_id'] for i in m));placements[key]=px
 inv=[];domains=[{}for _ in components]
 for key,explicit in sorted(placements.items()):
  id,m,classes=key
  inv.append({'fragment_id':id,'mapping':m,'class_ids':classes})
  for i,x in explicit.items():domains[i][canon(x)]=x
 def vk(x):
  p=x['parent'];return (x['class_id'],0) if p['kind']=='root' else (x['class_id'],1,p['head'],p['relation'])
 return {'variant_ids':path['variant_ids'],'inventory':inv,'initial_domains':[sorted(d.values(),key=vk)for d in domains]}
def main():
 a=argparse.ArgumentParser();a.add_argument('fixture',type=pathlib.Path);a.add_argument('out',type=pathlib.Path);p=a.parse_args()
 x=p.fixture.read_bytes();assert __import__('hashlib').sha256(x).hexdigest()=='93e1ff469dbfd7473bc124cf538f4595923783917e55b6288398c670536b49eb'
 doc=json.loads(x);out=[]
 for c in doc['cases']:
  paths=[domains_for(c,path) for path in c['expected']['path_inventory']]
  out.append({'name':c['name'],'paths':paths})
 p.out.write_text(json.dumps({'schema':'idea-a9u-constraint-prune-inventory-v1','source_fixture_sha256':'93e1ff469dbfd7473bc124cf538f4595923783917e55b6288398c670536b49eb','cases':out},ensure_ascii=False,sort_keys=True,separators=(',',':'))+'\n')
 print('exhaustive independent inventory paths',sum(len(c['paths'])for c in out),'placements',sum(len(x['inventory'])for c in out for x in c['paths']))
if __name__=='__main__':main()
