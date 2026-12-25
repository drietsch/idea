#!/usr/bin/env python3
"""Independent Python evaluation of the emitted declarative programs and
finite proof certificates. This is not used by the learner or its oracle.
"""
import json,pathlib,itertools,sys
from world_oracle import outcome,world,TASKS
D=pathlib.Path(__file__).parent;a=json.load(open(D/'audit.json'));r=json.load(open(D/'test-report.json'));rows=json.load(open(D/'test.json'));k=a['programs'];training=world(36001,768);assert a['observations']==training
# Check every actually queried observation, including counterexample truth and
# that its observed outcome differed from the machine's proposed prediction.
for e in a['evidence']:
 if e['kind']=='all_training_worlds_verified':assert e['oracle_checks']==768;continue
 assert training[e['index']]['id']==e['entity'] and outcome(training[e['index']],e['task'])==e['value']
 if e['kind']=='counterexample':assert e['predicted']!=e['value']

def lit(x,o):
 if 'Bool'in x:n,v=x['Bool'];return o['facts'][n]==v
 if 'AreaLE'in x:return o['area'] is not None and o['area']<=x['AreaLE']
 if 'CountLE'in x:return o['occupancy']<=x['CountLE']
 if 'Call'in x:return program(x['Call'],o)
 raise ValueError(x)
def term(t,o):return all(lit(x,o)for x in t)
def program(n,o):return any(term(t,o)for t in k[n]['terms'])
# Test outcomes are independently generated, not supplied to the learner.
for x in rows:
 assert x['gold']=={t:outcome(x['observation'],t)for t in TASKS}
assert len(rows)==2048
metrics={name:sum(program(name,x['observation'])==x['gold'][name]for x in rows)for name in k}
assert all(metrics[n]==r['tasks'][n]['correct']for n in k)
for i in a['invariants']:
 ac=sum(x['facts'][i['a']]for x in training);bc=sum(x['facts'][i['b']]for x in training);assert(ac,bc)==(i['a_witnesses'],i['b_witnesses']);assert not any(x['facts'][i['a']]and x['facts'][i['b']]for x in training)
fields=sorted(training[0]['facts']);areas={0};counts={0}
for p in k.values():
 for t in p['terms']:
  for x in t:
   if 'AreaLE'in x:areas.update([x['AreaLE'],x['AreaLE']+1])
   if 'CountLE'in x:counts.update([x['CountLE'],x['CountLE']+1])
v=[]
for b in itertools.product((False,True),repeat=len(fields)):
 f=dict(zip(fields,b));
 if any(f[i['a']]and f[i['b']]for i in a['invariants']):continue
 for area,count in itertools.product([None]+sorted(areas),sorted(counts)):v.append({'facts':f,'area':area,'occupancy':count})
assert len(v)==r['proof']['valuations_checked'];assert r['proof']['conditional_proof']==(not any(program('cabin',x)and not program('house',x)for x in v));assert any('Call'in x and x['Call']=='house'for x in k['cabin']['terms'][0])
for ctx in r['context_queries']:
 z=ctx['resolution'];c=z['concept'];act=z['action'];
 if c is None:assert z['status']=='abstain';continue
 counts=[sum(term(t,x)and program(act,x)for x in v)for t in k[c]['terms']];assert counts==z['witness_counts'];sel=[i for i,n in enumerate(counts)if n];assert sel==z['selected_terms'];correct=sum((any(term(k[c]['terms'][i],x['observation'])for i in sel)and program(act,x['observation']))==(x['gold'][c]and x['gold'][act])for x in rows);assert correct==ctx['denotation_correct']
print(json.dumps({'worlds':len(rows),'task_results':metrics,'feedback_records_checked':len(a['evidence']),'finite_valuations':len(v),'proof_checked':True,'context_certificates_checked':len(r['context_queries'])},indent=2))
