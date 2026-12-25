"""Post-freeze evaluator-only schema correction: actual v1.2 uses target,label,s/o (ID), unlike published example. Engine, ASTs and preregistered root result unchanged. Conservative structural comparison only. Gold programs are
not execution input. Root semantic family and directed relation labels are
necessary but insufficient for structural equivalence. Annotation IDs ignored."""
import argparse,json,collections,re,pathlib
def root(q):
 k=next(iter(q))
 return {'Exists':'exist','Name':'query','Property':'query','Verify':'verify','Side':'query','Choose':'choose','Target':'query','Equal':'compare','And':'logical','Or':'logical','Not':'logical','Scene':'verify','SceneValue':'choose'}[k]
def refroot(program):
 if not program:return 'unmapped'
 op=program[-1]['operation'].lower()
 if op.startswith('exist'):return 'exist'
 if op.startswith('query'):return 'query'
 if op.startswith('verify'):return 'verify'
 if op.startswith('choose'):return 'choose'
 if op in ('and','or','not'):return 'logical'
 if any(x in op for x in ('same','different','compare','common')):return 'compare'
 return 'unmapped'
def edge_keys(q):
 # Gold direction convention documented by authors' official JSON example:
 # select table -> relate(on, subject, apple) returns the subject.
 out=[]
 def np(a):
  for _,t,b,_ in a['rels']:
   np(b);out.append((set(t['edges']),'object' if t['reverse'] else 'subject',True))
 def pred(p):
  if 'Rel' in p:
   _,t,b=p['Rel'];np(b);out.append((set(t['edges']),'object' if t['reverse'] else 'subject',False))
 def walk(q):
  k,v=next(iter(q.items()))
  if k in ('Exists','Name','Side'):np(v)
  elif k=='Property':np(v[1])
  elif k=='Verify':np(v[0]);pred(v[1])
  elif k=='Choose':np(v[0]);pred(v[1]);pred(v[2])
  elif k=='Equal':np(v[1]);np(v[2])
  elif k=='Target':
   np(v[0]);out.append((set(v[2]['edges']),'subject' if v[2]['reverse'] else 'object',True))
  elif k in ('And','Or'):
   for x in v:walk(x)
  elif k=='Not':walk(v)
 walk(q);return out
def refs(program):
 r=[]
 for x in program:
  op=x['operation'].lower();arg=x.get('argument','')
  if op=='choose rel':return None
  if op in ('relate','verify rel'):
   f=[v.strip().lower() for v in arg.split(',')]
   if len(f)>=3 and f[1] in ('subject','object'):r.append((f[0],f[1],op=='relate'))
   elif len(f)>=3:
    direct=f[2].split(' ')[0]
    if direct not in ('s','o') or '|' in f[1]:return None
    r.append((f[1],{'s':'subject','o':'object'}[direct],op=='relate'))
   else:return None
 return r
def match(edges,gold,directed=False):
 # Greedy-independent bipartite backtracking: no order assumption, exact
 # label (or explicit accepted union containing it); no synonym expansion.
 if len(edges)!=len(gold):return False
 def rec(i,left):
  if i==len(gold):return True
  k,d,strict=gold[i]
  return any(k in edges[j][0] and (not directed or not(strict and edges[j][2]) or d==edges[j][1]) and rec(i+1,left-{j}) for j in left)
 return rec(0,set(range(len(edges))))
def main():
 a=argparse.ArgumentParser();a.add_argument('--report',required=True);a.add_argument('--reference',required=True);a.add_argument('--out',required=True);a=a.parse_args()
 r=json.load(open(a.report));gold=json.load(open(a.reference));c=collections.Counter();roots=collections.Counter()
 for e in r['details']:
  g=gold[e['id']];rr=refroot(g);roots[rr]+=1
  if e['programs']:
   c['parsed']+=1
   if rr!='unmapped':
    c['mapped_reference_roots']+=1
    if any(root(q)==rr for q in e['programs']):c['root_family_overlap']+=1
    # Existential/logical alternates can share mathematically equivalent
    # terminal operations (AND of exists vs existential after union/filter).
    # Record strict raw family; do not score unproved equivalences as exact.
   re=refs(g)
   if re is None:c['parsed_reference_relation_schema_excluded']+=1
   if re:
    c['parsed_with_reference_relations']+=1
    if any(match(edge_keys(q),re) for q in e['programs']):c['exact_relation_label_multiset']+=1
    if any(match(edge_keys(q),re,True) for q in e['programs']):c['directional_relation_multiset']+=1
   if e['prediction'] is not None:
    c['answered']+=1
    if (rr!='unmapped' and any(root(q)==rr for q in e['programs'])):c['answered_root_overlap']+=1
 c['all_reference_programs']=len(gold)
 pathlib.Path(a.out).write_text(json.dumps(dict(metrics=c,reference_root_counts=roots),indent=2));print(c)
if __name__=='__main__':main()
