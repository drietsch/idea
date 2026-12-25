"""Independent constructed evidence interventions; never uses human val.
Question labels computed by author-defined mathematical scene conditions;
relevant and irrelevant edits preserve all other scene dimensions.
Generator is frozen before diagnostic/test evaluation."""
import argparse,pathlib,json,random
P=pathlib.Path(__file__).parent
def obj(i,sh,col,mat,sz,x,y):return dict(id=i,shape=sh,color=col,material=mat,size=sz,point=[x*1000000,y*1000000,2 if sz=='large'else 1])
def scene(o):
 r={k:[[]for _ in o]for k in ('left','right','front','behind')}
 for x in o:
  for a in o:
   if x['id']==a['id']:continue
   j=x['id'];k=a['id'];p=x['point'];q=a['point']
   if q[0]+200000<p[0]:r['left'][j].append(k)
   if p[0]+200000<q[0]:r['right'][j].append(k)
   if q[1]+200000<p[1]:r['front'][j].append(k)
   if p[1]+200000<q[1]:r['behind'][j].append(k)
 return dict(objects=o,relations=r)
def copy(o):return json.loads(json.dumps(o))
def main():
 a=argparse.ArgumentParser();a.add_argument('--out',required=True);a.add_argument('--seed',type=int,default=43003);a.add_argument('--n',type=int,default=12);a=a.parse_args();rng=random.Random(a.seed)
 rows=[];scenes={};groups=[];sid=0
 def add(group,question,states):
  nonlocal sid
  ids=[]
  for tag,ob,gold in states:
   # IDs always follow array indices after removing/duplicating reference.
   for i,x in enumerate(ob):x['id']=i
   rid=f'diagnostic43:{group}:{tag}';ids.append(rid);rows.append(dict(id=rid,scene=sid,question=question,gold=gold));scenes[sid]=scene(ob);sid+=1
  groups.append(dict(group=group,ids=ids,expected=[x[2]for x in states]))
 for i in range(a.n):
  colors=['red','blue','yellow','purple','brown','cyan','gray','green'];c,ref,irrelevant,changed=rng.sample(colors,4);dx=rng.randint(2,7);dy=rng.randint(2,7)
  base=[obj(0,'cube',c,'rubber','large',-dx,dy),obj(1,'sphere',ref,'rubber','small',0,0),obj(2,'cube',c,'metal','large',dx,-dy),obj(3,'cylinder',irrelevant,'metal','small',dx+2,-dy)]
  # true left count=1; relevant crossing changes to zero; distractor recolor cannot matter.
  relevant=copy(base);relevant[0]['point'][0]=dx*1000000
  control=copy(base);control[3]['color']=changed
  missing=copy(base);missing.pop(1)
  multiple=copy(base);multiple.append(obj(4,'sphere',ref,'metal','small',1,1))
  add(f'count-{i}',f'How many {c} cubes are to the left of the {ref} sphere?', [('base',copy(base),'1'),('relevant',relevant,'0'),('irrelevant',control,'1'),('missing',missing,'__unknown__'),('ambiguous',multiple,'__unknown__')])
  relevant=copy(base);relevant[0]['point'][1]=-dy*1000000
  control=copy(base);control[3]['color']=changed
  add(f'exists-{i}',f'Is there a cube behind the {ref} sphere?', [('base',copy(base),'yes'),('relevant',relevant,'no'),('irrelevant',control,'yes')])
  relevant=copy(base);relevant[0]['color']=changed
  control=copy(base);control[3]['color']=changed
  add(f'property-{i}',f'What color is the cube that is left of the {ref} sphere?', [('base',copy(base),c),('relevant',relevant,changed),('irrelevant',control,c)])
  relevant=copy(base);relevant[0]['material']='metal'
  control=copy(base);control[3]['color']=changed
  add(f'same-{i}',f'How many other objects have the same material as the {ref} sphere?', [('base',copy(base),'1'),('relevant',relevant,'0'),('irrelevant',control,'1')])
  relevant=copy(base);relevant[0]['color']=changed
  control=copy(base);control[3]['color']=changed
  add(f'gap-{i}',f'What color is the cube that the {ref} sphere is to the right of?', [('base',copy(base),c),('relevant',relevant,changed),('irrelevant',control,c)])
  relevant=copy(base);relevant[0]['shape']='sphere'
  control=copy(base);control[3]['color']=changed
  add(f'compare-{i}','Are there more cubes than spheres?', [('base',copy(base),'yes'),('relevant',relevant,'no'),('irrelevant',control,'yes')])
  relevant=copy(base);relevant[0]['size']='small';relevant[0]['point'][2]=1
  control=copy(base);control[3]['color']=changed
  add(f'size-{i}',f'How many large objects are larger than the {ref} sphere?', [('base',copy(base),'2'),('relevant',relevant,'1'),('irrelevant',control,'2')])
  alias=[obj(0,'cube',c,'rubber','large',0,0),obj(1,'sphere',ref,'metal','small',-dx,dy),obj(2,'sphere',changed,'rubber','small',dx,dy),obj(3,'cylinder',irrelevant,'metal','small',dx+2,-dy)]
  relevant=copy(alias);relevant[1]['material']='rubber'
  control=copy(alias);control[3]['color']=changed
  add(f'learned-alias-{i}',f'How many shiny balls are behind the {c} cube?', [('base',copy(alias),'1'),('relevant',relevant,'0'),('irrelevant',control,'1')])
  relevant=copy(alias);relevant[2]['size']='large';relevant[2]['point'][2]=2
  control=copy(alias);control[3]['color']=changed
  add(f'bootstrapped-alias-{i}','How many tiny dull balls are there?', [('base',copy(alias),'1'),('relevant',relevant,'0'),('irrelevant',control,'1')])

 pathlib.Path(a.out).write_text(json.dumps(dict(rows=rows,scenes=scenes),separators=(',',':')))
 (P/'diagnostic-groups.json').write_text(json.dumps(groups,indent=2))
 print('generated',len(rows),'observations',len(groups),'groups')
if __name__=='__main__':main()
