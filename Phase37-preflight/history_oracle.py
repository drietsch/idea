#!/usr/bin/env python3
"""Independent temporal world: return is a transition, not a word score.
The location and role channels record actual relationship membership at three
ordered instants. Training teacher only returns requested outcome or mismatch.
"""
import argparse,random,json,sys,pathlib
FIELDS=['work_event','authority_event','entry_signal','appointment_signal','habitation_event','wood_test']
def history(seed,n,test=False):
 rng=random.Random(seed);out=[]
 for i in range(n):
  k=rng.choice(['geometry','role','other']);g=k=='geometry';r=k=='role';f={'extent':g,'term':r};f.update({x:bool(rng.getrandbits(1))for x in FIELDS})
  for channel,enabled in [('located',g),('holding',r)]:
   for moment in ['before','during','after']:f[f'{channel}_{moment}']=bool(rng.getrandbits(1))if enabled else False
  out.append({'id':f'{"history-test" if test else "history-train"}-{i:04d}','facts':f,'area':rng.choice([20,40,60,80,100,140])if g else None,'occupancy':rng.randrange(4)})
 return out
def outcome(o):
 f=o['facts'];return any(f[c+'_before'] and not f[c+'_during'] and f[c+'_after'] for c in ['located','holding'])
def serve(seed,n):
 o=history(seed,n)
 for line in sys.stdin:
  q=json.loads(line);op=q['op'];
  if op=='stop':break
  assert q['task']=='return';
  if op=='query':i=q['index'];r={'index':i,'value':outcome(o[i]),'checked':1}
  elif op=='counterexample':
   r={'index':None,'value':None,'checked':0};assert len(q['predictions'])==len(o)
   for i,x in enumerate(o):
    r['checked']+=1;y=outcome(x)
    if q['predictions'][i]!=y:r.update(index=i,value=y);break
  else:raise ValueError(op)
  print(json.dumps(r,separators=(',',':')),flush=True)
def scenarios():
 def entity(k,change):
  g=k=='room';r=not g;f={x:False for x in FIELDS};f.update(extent=g,term=r,work_event=g,authority_event=r)
  for channel in ['located','holding']:
   for moment in ['before','during','after']:f[f'{channel}_{moment}']=False
  ch='located'if g else 'holding';f[ch+'_before']=True;f[ch+'_after']=True;f[ch+'_during']=not change
  return {'id':k,'facts':f,'area':40 if g else None,'occupancy':1}
 specs=[('spatial_history',True,False,None,'unique','room'),('institutional_history',False,True,None,'unique','role'),('missing_spatial_transition',True,False,('room','located_during'),'abstain',None),('missing_institutional_transition',False,True,('role','holding_during'),'abstain',None),('both_histories',True,True,None,'ambiguous',None),('neither_history',False,False,None,'contradiction',None),('same_positive_but_competing_unknown',True,False,('role','holding_during'),'abstain',None)]
 result=[]
 for name,g,r,missing,expected,entity_id in specs:
  objects=[entity('room',g),entity('role',r)]
  if missing:
   for x in objects:
    if x['id']==missing[0]:del x['facts'][missing[1]]
  result.append({'name':name,'sentence':'Mira returned to the office','entities':objects,'expected_status':expected,'expected_entity':entity_id})
 return result
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('mode',choices=['train','serve','test']);p.add_argument('--seed',type=int,required=True);p.add_argument('--n',type=int,required=True);p.add_argument('--out');a=p.parse_args()
 if a.mode=='serve':serve(a.seed,a.n)
 else:
  o=history(a.seed,a.n,a.mode=='test');z=o if a.mode=='train'else{'worlds':[{'observation':x,'gold':outcome(x)}for x in o],'scenarios':scenarios()};pathlib.Path(a.out).write_text(json.dumps(z,separators=(',',':')))
