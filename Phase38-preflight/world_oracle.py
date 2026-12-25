#!/usr/bin/env python3
"""Independent, deliberately bounded observation/action simulator.
The Rust learner only sees observations and requested feedback, not these
hidden outcome predicates. Test world is generated separately after freeze.
"""
import argparse,random,json,sys,pathlib
TASKS=['house','cabin','office','enter','hold','vacant','rent']
def world(seed,n,test=False):
 rng=random.Random(seed);objects=[]
 for i in range(n):
  kind=rng.choice(['geometry','mandate','other'])
  # Independent measurements/event results. Objects without geometry have
  # no measured area; a social role has a term record instead. Signals can
  # exist in different domains, so a signal alone does not determine type.
  area=rng.choice([5,22,39,40,41,43,59,60,61,79,99,160]if test else [20,40,60,80,100,140])if kind=='geometry'else None
  obj={'id':f'{"test" if test else "train"}-{i:04d}','facts':{'extent':kind=='geometry','term':kind=='mandate','work_event':bool(rng.getrandbits(1)),'authority_event':bool(rng.getrandbits(1)),'entry_signal':bool(rng.getrandbits(1)),'appointment_signal':bool(rng.getrandbits(1)),'habitation_event':bool(rng.getrandbits(1)),'wood_test':bool(rng.getrandbits(1))},'area':area,'occupancy':rng.randrange(4)}
  objects.append(obj)
 return objects
def outcome(o,task,context="new"):
 f=o['facts'];g=f['extent'];r=f['term'];
 if task=='house':return g and f['habitation_event']
 if task=='cabin':return g and f['habitation_event'] and f['wood_test'] and o['area'] is not None and o['area']<=(60 if context=='old' else 40)
 if task=='office':return (g and f['work_event']) or (r and f['authority_event'] and (context=='old' or f['appointment_signal']))
 if task=='enter':return g and f['entry_signal']
 if task=='hold':return r and f['appointment_signal']
 if task=='vacant':return (g or r) and o['occupancy']==0
 if task=='rent' and context=='new':return outcome(o,'office',context) and outcome(o,'enter',context) and outcome(o,'vacant',context)
 raise ValueError(task)
def serve(seed,n):
 objects=world(seed,n);lookup={o['id']:o for o in objects}
 for line in sys.stdin:
  q=json.loads(line);op=q['op'];task=q.get('task');
  if op=='query':
   i=q['index'];r={'index':i,'value':outcome(objects[i],task),'checked':1}
  elif op=='counterexample':
   predictions=q['predictions'];assert len(predictions)==len(objects);r={'index':None,'value':None,'checked':0}
   # Independent deterministic enumeration, rather than exposing full labels.
   for i,o in enumerate(objects):
    r['checked']+=1;y=outcome(o,task)
    if y!=predictions[i]:r.update(index=i,value=y);break
  elif op=='stop':break
  else:raise ValueError(op)
  print(json.dumps(r,separators=(',',':')),flush=True)
def main():
 p=argparse.ArgumentParser();p.add_argument('mode',choices=['train','serve','test']);p.add_argument('--seed',type=int,required=True);p.add_argument('--n',type=int,required=True);p.add_argument('--out');a=p.parse_args()
 if a.mode=='serve':serve(a.seed,a.n);return
 o=world(a.seed,a.n,a.mode=='test');z=o if a.mode=='train'else [{'observation':x,'old':{t:outcome(x,t,'old')for t in TASKS if t!='rent'},'new':{t:outcome(x,t,'new')for t in TASKS}}for x in o];pathlib.Path(a.out).write_text(json.dumps(z,separators=(',',':')))
if __name__=='__main__':main()
