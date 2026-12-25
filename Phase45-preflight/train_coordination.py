"""External feedback oracle; learner selects which observation to query.
No answer values or operator names are provided in the candidate pool.
This is a supervised controlled experiment, not broad English discovery."""
import argparse,pathlib,json,subprocess,itertools
P=pathlib.Path(__file__).parent
def world(i,connector,bits,attrs=('color','size'),names=('book','chair','lamp'),alt=False):
 a,b,c=names
 objects={a:{attrs[j]:'A'+str(j) for j in range(2)},b:{attrs[j]:('A' if bits[j] else 'B')+str(j) for j in range(2)},c:{attrs[j]:('A' if bits[j+2] else 'B')+str(j) for j in range(2)}}
 # None = unavailable comparison, not false.
 for k,bit in enumerate(bits):
  if bit is None:objects[b if k<2 else c][attrs[k%2]]=None
 q=f"Is the {a} the same {attrs[0]} {connector} {attrs[1]} as the {b}?" if alt else f"Does the {a} have the same {attrs[0]} {connector} {attrs[1]} as the {b}?"
 return dict(id=i,question=q,objects=objects)
def teacher(connector,x,y):
 if connector=='and':
  if x is False or y is False:return False
  if x is True and y is True:return True
 elif connector=='or':
  if x is True or y is True:return True
  if x is False and y is False:return False
 else:raise ValueError(connector)
 return None
def call(binary,mode,pool,fb,mem=None):
 cmd=[binary,'--mode',mode,'--data',str(pool),'--feedback',str(fb)]
 if mem:cmd+=['--memory',str(mem)]
 return json.loads(subprocess.check_output(cmd))
def main():
 a=argparse.ArgumentParser();a.add_argument('binary');args=a.parse_args()
 rows=[];oracle={}
 for name in ('and','or'):
  for i,bits in enumerate(itertools.product([False,True],repeat=4)):
   k=f'train-{name}-{i}';rows.append(world(k,name,bits));oracle[k]=teacher(name,*bits[:2])
 pool=P/'train-pool.json';pool.write_text(json.dumps(rows,indent=2))
 for mode in ('choose','passive'):
  f=P/f'{mode}-feedback.json';fb=[];log=[]
  for _ in range(len(rows)+1):
   f.write_text(json.dumps(fb,indent=2))
   r=call(args.binary,mode,pool,f)
   if not r['next']:break
   n=r['next'];y=oracle[n['id']];assert isinstance(y,bool)
   log.append(dict(**n,answer=y));fb.append(dict(id=n['id'],answer=y))
  assert all(v==1 for v in r['remaining'].values()),r
  (P/f'{mode}-inquiries.json').write_text(json.dumps(log,indent=2))
  if mode=='choose':
   fit=call(args.binary,'fit',pool,f,P/'memory');(P/'learn-report.json').write_text(json.dumps(fit,indent=2))
  print(mode,len(fb),r['remaining'],flush=True)
if __name__=='__main__':main()
