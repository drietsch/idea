#!/usr/bin/env python3
"""Authored owner-occurrence oracle. No source corpus, production module, or output dependency."""
import itertools as IT,json,hashlib,copy,pathlib,collections
HERE=pathlib.Path(__file__).parent
def canonical(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'))
def digest(x):return hashlib.sha256(canonical(x).encode()).hexdigest()
def bag(xs):return collections.Counter(canonical(x) for x in xs)
def meta(r):
 c=r['context']
 if c['kind']!='wrapper':raise ValueError('not wrapper')
 o,a,v=c['ordinal'],c['arity'],c['virtual_component']
 if type(o)!=int or type(a)!=int or not 2<=a<=4 or not 0<=o<a or type(v)!=bool or not c['variant_id']:raise ValueError('malformed context')
 return c['variant_id'],a,'virtual_replace_whole' if v else 'exact_partition'
def valid(expected,obs):
 try:
  if bag(expected)!=bag([o['role'] for o in obs]):return False
  for x in obs:
   if not x['owner_id'] or not x['component_id']:return False
   meta(x['role'])
  # Pairwise constraints, no producer grouping algorithm.
  for a,b in IT.combinations(obs,2):
   ac,bc=a['role']['context'],b['role']['context']
   same_own=a['owner_id']==b['owner_id'];same_comp=a['component_id']==b['component_id']
   if same_comp and not same_own:return False
   if same_own:
    if meta(a['role'])!=meta(b['role']):return False
    if same_comp!=(ac['ordinal']==bc['ordinal']):return False
  return True
 except (KeyError,TypeError,ValueError):return False
def raw_bijection(a,b):
 # Distinct owners matched bijectively and all raw roles matched bijectively inside them.
 ao=sorted({x['owner_id'] for x in a});bo=sorted({x['owner_id'] for x in b})
 if len(a)!=len(b) or len(ao)!=len(bo):return False
 for p in IT.permutations(bo):
  owner_map=dict(zip(ao,p));indices=tuple(range(len(b)))
  for q in IT.permutations(indices):
   if all(owner_map[la['owner_id']]==b[j]['owner_id'] and la['role']==b[j]['role'] for la,j in zip(a,q)):
    return True
 return False
def partition(obs):
 # Expected wire rendering only; validity and equivalence above do not use grouping rendering.
 groups=[]
 for o in {x['owner_id'] for x in obs}:
  rs=[x['role'] for x in obs if x['owner_id']==o];v,a,k=meta(rs[0])
  groups.append({'variant_id':v,'arity':a,'alignment':k,'roles':sorted(rs,key=canonical)})
 return sorted(groups,key=canonical)
def shape(upos='AUX',xpos='MD'):return {'upos':upos,'xpos':xpos,'feats':{}}
V='a'*64;W='b'*64
def ctx(ord=0,variant=V,virtual=False,arity=2):return {'kind':'wrapper','variant_id':variant,'ordinal':ord,'arity':arity,'virtual_component':virtual}
def role(kind,center,ordinal,variant=V,virtual=False,arity=2):
 c=ctx(ordinal,variant,virtual,arity)
 if kind=='vertex':return {'kind':kind,'center':center,'shape':shape(),'context':c}
 return {'kind':kind,'center':center,'relation':'aux','endpoint_shape':shape(),'child_before_head':True,'adjacent':False,'context':c}
def observation(r,owner,component=None):
 return {'role':r,'owner_id':str(owner),'component_id':str(component if component is not None else f'{owner}:{r["context"]["ordinal"]}')}
def generate():
 A=role('outbound',0,0);B=role('incoming',1,1);C=role('vertex',0,0)
 patterns=[[],[A],[A,A],[A,B],[A,A,B],[C,B,A],[A,role('outbound',0,1,W)],[A,role('outbound',0,0,virtual=True)],[role('outbound',0,0,virtual=True),role('incoming',1,1,virtual=True)]]
 cases=[];valid_ids=[];by_pattern=[]
 def add(name,rs,obs):
  ok=valid(rs,obs); rec={'id':name,'expected_roles':rs,'observations':obs,'valid':ok,'expected_partition':partition(obs) if ok else None};cases.append(rec);return rec
 # Exhaustively assign 3 physical owners for each small typed role list, all raw alpha-renamings.
 for i,rs in enumerate(patterns):
  p=[]
  for j,assign in enumerate(IT.product('xyz',repeat=len(rs))):
   obs=[observation(r,f'physical-{n}') for r,n in zip(rs,assign)]
   case=add(f'exhaustive-{i}-{j}',rs,obs)
   if case['valid']:p.append(case)
  by_pattern.append(p)
 # Explicit multiset/permutation controls, and invalid input classes.
 first=[observation(A,'one'),observation(A,'two'),observation(B,'one')]
 explicit=[('duplicate-reordered',[A,A,B],first[::-1]),('same-role-same-owner-multiple',[A,A],[observation(A,'one'),observation(A,'one')]),('different-ordinal-same-owner',[C,B],[observation(C,'one'),observation(B,'one')]),('different-ordinal-different-owner',[C,B],[observation(C,'one'),observation(B,'two')]),('same-variant-nonadjacent-occurrence',[C,A,B],[observation(C,'one'),observation(A,'two'),observation(B,'one')]),('missing',[A,A],first[:1]),('extra',[A],first[:2]),('cross-owner-component-alias',[A,A],[observation(A,'one','alias'),observation(A,'two','alias')]),('same-owner-ordinal-split',[A,A],[observation(A,'one','aa'),observation(A,'one','bb')]),('same-owner-component-two-ordinals',[A,B],[observation(A,'one','aa'),observation(B,'one','aa')]),('owner-mixed-variant',[A,role('outbound',0,1,W)],[observation(A,'one'),observation(role('outbound',0,1,W),'one')]),('owner-mixed-alignment',[A,role('outbound',0,1,virtual=True)],[observation(A,'one'),observation(role('outbound',0,1,virtual=True),'one')]),('owner-mixed-arity',[A,role('outbound',0,1,arity=3)],[observation(A,'one'),observation(role('outbound',0,1,arity=3),'one')]),('bad-ordinal',[role('outbound',0,2)],[observation(role('outbound',0,2),'one')])]
 for name,r,o in explicit:add(name,r,o)
 # Full cross-product of cases with valid raw observations, not just same pattern; validates distinct metadata.
 eligible=[r for r in cases if r['valid']]
 pairs=[]
 for l,r in IT.product(eligible,repeat=2):
  actual=raw_bijection(l['observations'],r['observations'])
  assert actual==(l['expected_partition']==r['expected_partition'])
  pairs.append({'left':l['id'],'right':r['id'],'equal':actual})
 return {'schema':'a9v-authored-owner-oracle-v1','cases':cases,'pairs':pairs,'summary':{'cases':len(cases),'valid':len(eligible),'invalid':len(cases)-len(eligible),'pair_checks':len(pairs),'pairs_equal':sum(p['equal'] for p in pairs),'semantic_claim':False,'corpus_access':False}}
if __name__=='__main__':
 result=generate();print(canonical(result['summary']))
 p=HERE/'AUTHORED-OWNER-FIXTURES.json'
 body=(canonical(result)+'\n').encode()
 if p.exists():assert p.read_bytes()==body
 else:
  with p.open('xb') as f:f.write(body)
 print(hashlib.sha256(body).hexdigest())
