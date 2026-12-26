#!/usr/bin/env python3
"""Authored finite relevance mechanics only. No source/corpus/app access."""
from itertools import product, permutations, combinations
from collections import defaultdict, Counter
import json, hashlib, pathlib

def ser(x): return json.dumps(x, sort_keys=True, separators=(',',':'), ensure_ascii=False)
def digest(x): return hashlib.sha256(ser(x).encode()).hexdigest()
def keys(c): return [(c[0],c[2],('literal',c[1])),(c[0],c[2],('slot',))]
def anchor(body):
    v=body['vertices'][0]
    return (v[0],v[2],('slot',) if v[1] is None else ('literal',v[1]))
# Type, lemma, context (variant, ordinal, arity, virtual) or plain; physical owner; admitted.
N=('N.singular','nix',('plain',),'plain0',True)
M=('N.singular','mox',('plain',),'plain1',False)
F=('N.plural','nix',('plain',),'plain0',True)
A=('A','zog',('plain',),'plain2',True)
W0=('V','vep',('wrapper','q',0,2,False),'p0',True)
W1=('N.singular','nix',('wrapper','q',1,2,False),'p0',True)
W2=('N.singular','nix',('wrapper','q',1,2,False),'p1',True)
W3=('V','vep',('wrapper','q',0,2,False),'p1',True)
V0=('V','vep',('wrapper','q',0,2,True),'p2',False)
V1=('N.singular','nix',('wrapper','q',1,2,True),'p2',False)
# Authored concrete and lexical-ambiguity lattices, with fixed full path denominator.
PATHS=[tuple((x,) for x in cs) for cs in [(N,M,A),(W0,W1,M),(W0,W1,W3,W2),(W3,W2,W0,W1),(V0,V1,A),(F,N,A),(N,N,M),(M,N,A)]]
PATHS += [((N,F),(M,),(A,)),((N,M),(A,),(N,M)),((W0,),(W1,),(N,M)),((V0,),(V1,),(N,M))]
def trees(n):
 for p in product(range(-1,n),repeat=n):
    if p.count(-1)!=1 or any(i==x for i,x in enumerate(p)): continue
    valid=True
    for v in range(n):
      seen=set()
      while v!=-1:
        if v in seen: valid=False;break
        seen.add(v);v=p[v]
      if not valid:break
    if valid:yield p
# All structures use one invented relation r; exact neighbour/position roles.
def shape(c):return c[0],c[2]
def port(p,c,cs): return ('r',shape(cs[p]),p<c,abs(p-c)==1)
def projection(classes, parents, pos):
    vertices=[(classes[p][0],classes[p][1],classes[p][2]) for p in pos]
    roles=defaultdict(list)
    incoming=[];outgoing=[]
    def add(c,role):
        if c[2][0]=='wrapper':roles[c[3]].append(role)
    for i,p in enumerate(pos):
        add(classes[p],('vertex',i,shape(classes[p])))
        gp=parents[p]
        if gp==-1: incoming.append(('root',))
        elif gp in pos:incoming.append(('edge',pos.index(gp),'r'))
        else:
            d=port(gp,p,classes);incoming.append(('open',d));add(classes[gp],('incoming',i,d))
        children=[]
        for ch,head in enumerate(parents):
            if head==p and ch not in pos:
                d=port(ch,p,classes);children.append(d);add(classes[ch],('outbound',i,d))
        outgoing.append(tuple(sorted(children,key=ser)))
    owner_groups=tuple(sorted((tuple(sorted(v,key=ser)) for v in roles.values()),key=ser))
    return {'vertices':tuple(vertices),'incoming':tuple(incoming),'outgoing':tuple(outgoing),'owner_groups':owner_groups,'adjacency':tuple(pos[i+1]-p==1 for i,p in enumerate(pos[:-1]))}
# Independent exhaustive source bodies are authored projections only; never use
# them as a human benchmark. Preserve weak members and literal/slot variants.
def projectable(p,parents):
    yield (parents.index(-1),)
    for i,j in combinations(range(len(p)),2):
        if parents[i]==j or parents[j]==i:yield i,j
def catalogue():
    allb={}
    for lattice in PATHS[:8]:
      for cs in product(*lattice):
       for tr in trees(len(cs)):
        for ps in projectable(cs,tr):
         base=projection(cs,tr,ps)
         for slot in (False,True):
          b=dict(base)
          if slot:
            if not all(v[0].startswith('N') and v[2]==('plain',) for v in b['vertices']):continue
            b['vertices']=tuple((v[0],None,v[2]) for v in b['vertices'])
          bid=digest(b)
          allb[bid]=dict(b, members=('w:'+bid, 'extra:'+bid), reusable=int(bid[0],16)%3!=0)
    # Force same body but distinct owner, duplicate port multiplicity and missing literal rivals
    first=next(iter(allb.values()))
    novel=dict(first);v=list(novel['vertices']);v[0]=(v[0][0],'never-authored',v[0][2]);novel['vertices']=tuple(v)
    bid=digest({k:v for k,v in novel.items() if k not in ('members','reusable')});allb[bid]=dict(novel,members=('negative',),reusable=False)
    return allb

def index(c):
 z=defaultdict(list)
 for bid,b in c.items():z[anchor(b)].append(bid)
 return {k:tuple(sorted(v)) for k,v in z.items()}
def audit_index(cat,ix):
 # independent per-ID route, not producer reconstruction by grouped posting.
 seen=set()
 for key,ids in ix.items():
  if not ids or tuple(sorted(set(ids)))!=ids:return False
  for i in ids:
   if i in seen or i not in cat:return False
   v=cat[i]['vertices'][0]
   expected=(v[0],v[2],('slot',) if v[1] is None else ('literal',v[1]))
   if expected!=key:return False
   seen.add(i)
 return seen==set(cat)

def producer_positions(body, classes):
 # Product of position domains then enforce increasing order & adjacency.
 domains=[]
 for v in body['vertices']:
  domains.append([i for i,c in enumerate(classes) if c[0]==v[0] and c[2]==v[2] and (v[1] is None or c[1]==v[1])])
 for mapping in product(*domains):
  if tuple(sorted(set(mapping)))!=mapping:continue
  if tuple(mapping[i+1]-p==1 for i,p in enumerate(mapping[:-1]))!=body['adjacency']:continue
  if len({classes[p][1] for v,p in zip(body['vertices'],mapping) if v[1] is None})>1:continue # one shared slot in this tiny model
  yield mapping
def verifier_positions(body, classes):
 # Alternate exhaustive ordered position selection, direct predicate test.
 for mapping in combinations(range(len(classes)),len(body['vertices'])):
  if any((v[0],v[2])!=(classes[p][0],classes[p][2]) or (v[1] is not None and v[1]!=classes[p][1]) for v,p in zip(body['vertices'],mapping)):continue
  if any((q==p+1)!=adj for p,q,adj in zip(mapping,mapping[1:],body['adjacency'])):continue
  slots=[classes[p][1] for p,v in zip(mapping,body['vertices']) if v[1] is None]
  if slots and any(x!=slots[0] for x in slots):continue
  yield mapping
def compatible(b,cs,tr,m):
    proj=projection(cs,tr,m)
    return all(proj[k]==b[k] for k in ('incoming','outgoing','owner_groups','adjacency'))
def complete_receipts(cat,ids,classes,enumerator):
 placements=set();compat=set();proof=set();trees_with_cover=set()
 for i in ids:
  b=cat[i]
  for m in enumerator(b,classes):
   placements.add((i,m))
   for tr in trees(len(classes)):
    if compatible(b,classes,tr,m):
      compat.add((tr,i,m,tuple(b['members'])))
      if b['reusable'] and all(classes[p][4] for p in m):
       proof.add((tr,i,m,tuple(b['members'])))
 for tr in trees(len(classes)):
    members=[x for x in proof if x[0]==tr]
    positions={p for x in members for p in x[2]}
    explicit={p for x in members for j,p in enumerate(x[2]) if cat[x[1]]['incoming'][j][0] in ('root','edge')}
    if positions==explicit==set(range(len(classes))):trees_with_cover.add(tr)
 return placements,compat,proof,trees_with_cover

def run():
 cat=catalogue();ix=index(cat);assert audit_index(cat,ix)
 registry={i:digest(b) for i,b in cat.items()}
 # Complete independent omission test for each physical path's union of class signatures.
 total_union=set();all_pairs=0;selected_paths=0;assignments=0;placements=0;compatible_count=0;proofs=0;cover=0
 for lattice in PATHS:
    kset={k for span in lattice for c in span for k in keys(c)}
    chosen={bid for k in kset for bid in ix.get(k,())}
    # Independent exhaustive all-ID complement. Retain weak/nonadmitting bodies.
    for bid,b in cat.items():
      all_pairs+=1;v=b['vertices'][0]
      matching=any(c[0]==v[0] and c[2]==v[2] and (v[1] is None or c[1]==v[1]) for span in lattice for c in span)
      assert (bid in chosen)==matching
    selected_paths+=len(chosen);total_union |= chosen
    for cs in product(*lattice):
      assignments+=1
      rooted=complete_receipts(cat,cat,cs,verifier_positions)
      filtered=complete_receipts(cat,chosen,cs,producer_positions)
      assert rooted==filtered
      placements+=len(rooted[0]);compatible_count+=len(rooted[1]);proofs+=len(rooted[2]);cover+=len(rooted[3])
 # Posting failures and union overflow cannot be silently ignored.
 key=next(iter(ix));bad=dict(ix);ids=bad.pop(key);assert not audit_index(cat,bad)
 bad=dict(ix);bad[key]=ids+(ids[0],);assert not audit_index(cat,bad)
 bad=dict(ix);wrong=next(k for k in ix if k!=key);bad[wrong]=tuple(sorted(bad[wrong]+(ids[0],)));assert not audit_index(cat,bad)
 # Member/support digest is separate from index keys.
 victim=ids[0];changed=dict(cat[victim]);changed['members']=changed['members'][:1]
 assert digest(changed)!=registry[victim] and anchor(changed)==anchor(cat[victim])
 per_path=[{bid for span in p for c in span for k in keys(c)for bid in ix.get(k,())} for p in PATHS]
 union=set.union(*per_path);assert union==total_union
 cap=max(map(len,per_path));assert len(union)>cap # authored cap diagnostic, not proposed global runtime limit
 # Same typed wrapper, physically different owner must be different normalized group.
 b=projection((W0,W1,W3,W2),(-1,0,0,2),(0,1));other=projection((W0,W1,W3,W2),(-1,0,0,0),(0,3))
 assert b['owner_groups']!=other['owner_groups']
 assert not compatible(b,(W0,W1,W3,W2),(-1,0,0,0),(0,3))
 assert compatible(b,(W0,W1,W3,W2),(-1,0,0,2),(0,1))
 # Duplicated child endpoint descriptor is multiplicity, not a set.
 dup=projection((A,N,N),(-1,0,0),(0,))
 assert len(dup['outgoing'][0])==2
 dropped=dict(dup,outgoing=(dup['outgoing'][0][:1],));assert not compatible(dropped,(A,N,N),(-1,0,0),(0,))
 out={'schema':'a9w-authored-relevance-oracle-v1','paths':len(PATHS),'complete_class_assignments':assignments,'logical_bodies':len(cat),'weak_bodies':sum(not b['reusable'] for b in cat.values()),'posting_buckets':len(ix),'all_body_path_pairs_independently_checked':all_pairs,'selected_body_path_pairs':selected_paths,'omitted_body_path_pairs':all_pairs-selected_paths,'full_union_count':len(total_union),'max_per_path_count':cap,'exact_full_placement_instances':placements,'exact_compatible_instances_with_member_inventory':compatible_count,'exact_admitting_proof_instances_with_member_inventory':proofs,'covered_tree_instances':cover,'whole_receipt_equality':True,'missing_duplicate_wrong_posting_refused':True,'member_tamper_detected_by_separate_registry_digest':True,'union_cap_failure_demonstrated':True,'owner_and_port_negative_controls':True,'actual_app_verified':False,'human_language_evidence':False}
 print(json.dumps(out,sort_keys=True,indent=2))
if __name__=='__main__':run()
