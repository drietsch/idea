#!/usr/bin/env python3
import json,pathlib
from history_oracle import history,outcome
D=pathlib.Path(__file__).parent;a=json.load(open(D/'audit.json'));r=json.load(open(D/'test-report.json'));b=json.load(open(D/'test.json'));prior=json.load(open('Phase36-preflight/audit.json'));l=a['programs'];assert all(l[k]==v for k,v in prior['programs'].items());train=history(37001,640);assert train==a['observations']
for e in a['evidence']:
 if e['kind']=='all_training_worlds_verified':assert e['oracle_checks']==640;continue
 assert outcome(train[e['index']])==e['value']
 if e['kind']=='counterexample':assert e['predicted']!=e['value']
# Independent strong Kleene implementation with None as unobserved evidence.
def AND(v):return False if False in v else None if None in v else True
def OR(v):return True if True in v else None if None in v else False
def atom(x,o):
 if 'Bool'in x:n,b=x['Bool'];return o['facts'][n]==b if n in o['facts']else None
 if 'AreaLE'in x:return o['area'] is not None and o['area']<=x['AreaLE']
 if 'CountLE'in x:return o['occupancy']<=x['CountLE']
 if 'Call'in x:return evaluate(x['Call'],o)
 raise ValueError(x)
def term(t,o):return AND([atom(x,o)for x in t])
def evaluate(n,o):return OR([term(t,o)for t in l[n]['terms']])
for x in b['worlds']:assert outcome(x['observation'])==x['gold']
correct=sum(evaluate('return',x['observation'])==x['gold']for x in b['worlds']);assert correct==r['correct']
for case,obs in zip(b['scenarios'],r['scenarios']):
 values={}
 for i,t in enumerate(l['office']['terms']):
  for o in case['entities']:values[(o['id'],i)]=AND([term(t,o),evaluate('return',o)])
 truth=[k for k,v in values.items()if v is True];unknown=[k for k,v in values.items()if v is None];status='ambiguous'if len(truth)>1 else 'abstain'if unknown else 'unique'if len(truth)==1 else 'contradiction';entity=truth[0][0]if status=='unique'else None
 assert (status,entity)==(obs['meaning']['status'],obs['meaning']['entity'])==(case['expected_status'],case['expected_entity']);assert obs['count_invariant'] and obs['orders'][0]!=obs['orders'][1]
 for proof in obs['meaning']['supports']:assert proof['result']=={True:'True',False:'False',None:'Unknown'}[values[(proof['entity'],proof['sense'])]]
print(json.dumps({'correct':correct,'worlds':len(b['worlds']),'scenario_certificates':len(b['scenarios']),'feedback_records_checked':len(a['evidence']),'prior_programs_unchanged':len(prior['programs'])},indent=2))
