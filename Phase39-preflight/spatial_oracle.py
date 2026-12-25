"""Independent raw coordinate world, no target program returned to learner."""
import json,random,sys,argparse,pathlib,itertools
TASKS=['distance','left of','above','larger than','next to','upper left of','horizontally between']
def world(seed,n,test):
 r=random.Random(seed); out=[]
 for i in range(n):
  spread=60 if test else 7
  a=[r.randint(-spread,spread),r.randint(-spread,spread),r.randint(1,100 if test else 16)]
  b=[r.randint(-spread,spread),r.randint(-spread,spread),r.randint(1,100 if test else 16)]
  c=[r.randint(-spread,spread),r.randint(-spread,spread),r.randint(1,100 if test else 16)]
  # Sample rare equal-coordinate/nearby geometries independently of any label.
  mode=i%8
  if mode==0:b[0]=a[0]+r.choice([-1,1]);b[1]=a[1]
  if mode==1:b[1]=a[1]+r.choice([-1,1]);b[0]=a[0]
  if mode==2:b[0]=a[0];b[1]=a[1]
  if mode==3:b[0]=a[0]+r.choice([-1,1]);b[1]=a[1]+r.choice([-1,1])
  if mode==4:b[2]=a[2]
  if mode==5:b[0]=a[0]+r.randint(1,8);c[0]=a[0]-r.randint(1,8)
  if mode==6:c[0]=a[0]+r.randint(1,8);b[0]=a[0]-r.randint(1,8)
  out.append({'id':f'{"test" if test else "train"}-{i:04d}','objects':[a,b,c]})
 return out
def outcome(o,t):
 a,b,c=o['objects']
 if t=='distance':return abs(a[0]-b[0])+abs(a[1]-b[1])
 if t=='left of':return int(a[0]<b[0])
 if t=='above':return int(a[1]<b[1])
 if t=='larger than':return int(a[2]>b[2])
 if t=='next to':return int(abs(a[0]-b[0])+abs(a[1]-b[1])==1)
 if t=='upper left of':return int(a[0]<b[0] and a[1]<b[1])
 if t=='horizontally between':return int(min(b[0],c[0])<a[0]<max(b[0],c[0]))
 raise ValueError(t)
def serve(seed,n):
 obs=world(seed,n,False)
 for line in sys.stdin:
  q=json.loads(line);op=q['op'];t=q.get('task')
  if op=='stop':break
  if op=='query':i=q['index'];res={'index':i,'value':outcome(obs[i],t),'checked':1}
  elif op=='counterexample':
   ps=q['predictions'];assert len(ps)==len(obs);res={'index':None,'value':None,'checked':0}
   for i,o in enumerate(obs):
    res['checked']+=1;y=outcome(o,t)
    if ps[i]!=y:res.update(index=i,value=y);break
  else:raise ValueError(op)
  print(json.dumps(res,separators=(',',':')),flush=True)
def main():
 p=argparse.ArgumentParser();p.add_argument('mode',choices=['train','serve','test']);p.add_argument('--seed',type=int,required=True);p.add_argument('--n',type=int,required=True);p.add_argument('--out');a=p.parse_args()
 if a.mode=='serve':serve(a.seed,a.n);return
 o=world(a.seed,a.n,a.mode=='test')
 def testrow(x):
  queries=[]
  for t in TASKS:
   for order in itertools.permutations(range(3),3 if t=='horizontally between' else 2):
    names=['ABC'[j]for j in order]
    q=f'distance from {names[0]} to {names[1]}?'if t=='distance'else(f'Is {names[0]} {t} {names[1]} and {names[2]}?'if len(order)==3 else f'Is {names[0]} {t} {names[1]}?')
    full=list(order)+[j for j in range(3)if j not in order]
    perm={'objects':[x['objects'][j]for j in full]}
    queries.append({'sentence':q,'gold':outcome(perm,t),'task':t,'order':order})
  return {'observation':x,'gold':{t:outcome(x,t)for t in TASKS},'queries':queries}
 data=o if a.mode=='train' else [testrow(x)for x in o]
 pathlib.Path(a.out).write_text(json.dumps(data,separators=(',',':')))
if __name__=='__main__':main()
