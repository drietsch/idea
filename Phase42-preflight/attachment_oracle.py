"""Externally generated contrastive attachment scenes. No formulas returned
to the learner: only truth queries and counterexamples. Synthetic English,
not human annotations. Test generation is a separate post-freeze command."""
import argparse,random,json,sys,pathlib
FAMILIES=['subject_relation','object_color','subject_color','object_relative']
def sk_and(a,b):
 if a==0 or b==0:return 0
 return 1 if a==b==1 else 2
def sk_not(a):return 2 if a==2 else 1-a
def exists(values):
 v=list(values);return 1 if 1 in v else 2 if 2 in v else 0
def forall(values):
 v=list(values);return 0 if 0 in v else 2 if 2 in v else 1
def relation(a,b,r):
 if a['point']is None or b['point']is None:return 2
 x,y,z=a['point'];p,q,s=b['point']
 return int({'touch':abs(x-p)+abs(y-q)==1,'left':x<p,'above':y<q,'larger':z>s}[r])
def color(o,c):return 2 if o['color']is None else int(o['color']==c)
def truth(objects,family,quant,shape0,shape1,rel,col):
 xs=[o for o in objects if o['shape']==shape0]
 ys=[o for o in objects if o['shape']==shape1]
 def rel_exists(x,reverse=False,with_color=False):
  return exists(sk_and(relation(y,x,rel)if reverse else relation(x,y,rel),color(y,col)if with_color else 1)for y in ys if x['id']!=y['id'])
 def parts(x):
  if family=='subject_relation':return rel_exists(x),color(x,col)
  if family=='object_relative':return rel_exists(x,True),color(x,col)
  if family=='subject_color':return color(x,col),rel_exists(x)
  if family=='object_color':return 1,rel_exists(x,False,True)
  raise ValueError(family)
 ps=[parts(x)for x in xs]
 if quant=='every':return forall(exists([sk_not(a),b])for a,b in ps)
 result=exists(sk_and(a,b)for a,b in ps)
 return sk_not(result)if quant=='no'else result
def phrase(f,quant,a,b,r,c,alt):
 q=quant.capitalize();mark='which'if alt else'that'
 act={'touch':'touches','left':'is left of','above':'is above','larger':'is larger than'}[r]
 if alt and r=='touch':act='is next to'
 if f=='subject_relation':return f"{q} {a} {mark} {act} a {b} is {c}."
 if f=='object_relative':return f"{q} {a} {mark} a {b} {act} is {c}."
 if f=='subject_color':return f"{q} {a} {mark} is {c} {act} a {b}."
 if f=='object_color':return f"{q} {a} {act} a {b} {mark} is {c}."
def world(seed,n,test):
 rng=random.Random(seed); rows=[]
 shapes=['square','circle','triangle','hexagon','diamond']if test else ['square','circle','triangle']
 colors=['red','blue','yellow','green','purple']if test else ['red','blue','yellow']
 quant=['every','some','no'];rels=['touch','left','above','larger']
 for i in range(n):
  f=FAMILIES[i%len(FAMILIES)];q=quant[(i//4)%3];r=rels[(i//12)%4];a,b=rng.sample(shapes,2);c=rng.choice(colors)
  objs=[]
  for j in range(rng.randrange(2,8)):
   spread=16 if test else 4
   o={'id':j,'shape':rng.choice([a,b,rng.choice(shapes)]),'color':rng.choice(colors),'point':[rng.randint(-spread,spread),rng.randint(-spread,spread),rng.randint(1,30 if test else 8)]}
   objs.append(o)
  # Contrastive perturbation giving decisive evidence about attachment,
  # quantification, colors and direction rather than relying on random bias.
  if i%7 in (0,1,2,3):
   objs[0]['shape']=a;objs[1]['shape']=b;objs[0]['point']=[0,0,3];objs[1]['point']={'touch':[1,0,3],'left':[1,0,3],'above':[0,1,3],'larger':[0,0,1]}[r]
   objs[0]['color']=c if i%7 in (0,2)else next(x for x in colors if x!=c)
   objs[1]['color']=c if i%7 in (1,2)else next(x for x in colors if x!=c)
   if i%7 in (0,1):objs=objs[:2]
  if test and i%9==0:objs[rng.randrange(len(objs))]['color']=None
  if test and i%11==0:objs[rng.randrange(len(objs))]['point']=None
  row={'id':f'{"test"if test else "train"}-{i:04d}','sentence':phrase(f,q,a,b,r,c,test and i%3==0),'objects':objs}
  rows.append((row,truth(objs,f,q,a,b,r,c)))
 return rows
def serve(seed,n):
 rows=world(seed,n,False)
 for line in sys.stdin:
  q=json.loads(line);op=q['op']
  if op=='stop':break
  if op=='query':i=q['index'];res={'index':i,'value':rows[i][1],'checked':1}
  elif op=='counterexample':
   ps=q['predictions'];assert len(ps)==len(rows);res={'index':None,'value':None,'checked':0}
   for i,(_,y)in enumerate(rows):
    res['checked']+=1
    if y!=ps[i]:res.update(index=i,value=y);break
  else:raise ValueError(op)
  print(json.dumps(res,separators=(',',':')),flush=True)
def main():
 p=argparse.ArgumentParser();p.add_argument('mode',choices=['train','serve','test']);p.add_argument('--seed',type=int,required=True);p.add_argument('--n',type=int,required=True);p.add_argument('--out');a=p.parse_args()
 if a.mode=='serve':serve(a.seed,a.n);return
 rows=world(a.seed,a.n,a.mode=='test')
 if a.mode=='test':
  # Same objects, same raw word multiset, different grammatical attachment;
  # reverse the colors and then the asymmetric relation on complete/partial evidence.
  for i,(cs,cc,second,rel)in enumerate([('blue','red',[1,0,2],'touch'),('red','blue',[1,0,2],'touch'),('red','blue',[1,0,2],'left'),('red','blue',[-1,0,2],'left'),(None,'blue',[1,0,2],'touch'),('blue',None,[1,0,2],'touch')]):
   objects=[{'id':0,'shape':'square','color':cs,'point':[0,0,2]},{'id':1,'shape':'circle','color':cc,'point':second}]
   for family in FAMILIES:
    row={'id':f'contrast-{i}-{family}','sentence':phrase(family,'every','square','circle',rel,'blue',False),'objects':objects}
    rows.append((row,truth(objects,family,'every','square','circle',rel,'blue')))
 data=[r for r,y in rows]if a.mode=='train'else [{'observation':r,'gold':y}for r,y in rows]
 pathlib.Path(a.out).write_text(json.dumps(data,separators=(',',':')))
if __name__=='__main__':main()
