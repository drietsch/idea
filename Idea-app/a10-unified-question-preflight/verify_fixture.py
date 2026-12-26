#!/usr/bin/env python3
"""Independent snapshot/receipt comparator and reducer oracle for authored fixtures.
Never imports or invokes fixture reducer; fixture input dispositions are not actual authority proof.
"""
import copy,hashlib,json
from pathlib import Path
HERE=Path(__file__).parent
def code(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()
def hashv(x):return hashlib.sha256(code(x)).hexdigest()
def fingerprint(r):return hashv({k:v for k,v in r.items()if k!='receipt_sha256'})
def verify(s,r):
 assert set(r)==set(s)-{'expected'}|{'status','answer','causes','human_semantics_acquired','world_commitment','root_count','candidate_count','scope_count','receipt_sha256'}
 assert fingerprint(r)==r['receipt_sha256']
 # Equality against independent complete snapshot, not merely receipt contents.
 for field in set(s)-{'expected'}:assert r[field]==s[field],field
 ids=[];candidate_ids=[];physical=[];outcomes=[];states=[]
 for policy in s['roots']:
  ids.append(policy['id']);states.append(policy['disposition'])
  if policy['disposition'] in ('excluded','inquiry_only'):
   assert policy['exclusion_proof'] and not policy['candidates']
  elif policy['disposition']=='current':assert policy['candidates']
  else:assert not policy['candidates']
  for c in policy['candidates']:
   candidate_ids.append(c['id']);physical.append(c['scope']);outcomes.append(c['answer'])
 assert r['root_count']==len(ids) and r['candidate_count']==len(candidate_ids)
 distinct=[x for i,x in enumerate(physical)if x not in physical[:i]]
 assert r['scope_count']==len(distinct)
 # Independently express ordered refusal set and final total Boolean truth.
 conditions=(
   ('invalid_request',not s['valid']),
   ('abstain_incomplete_inventory',not all([s['complete'],s['cap'],states.count('malformed')==0,all(ids.count(x)==1 for x in ids),all(candidate_ids.count(x)==1 for x in candidate_ids)])),
   ('abstain_stale_relevant',states.count('stale')>0),
   ('abstain_ambiguous_scope',len(distinct)>1),
   ('abstain_contradictory_evidence',states.count('contradiction')>0),
   ('abstain_conflicting_programs',outcomes.count(True)>0 and outcomes.count(False)>0),
   ('abstain_unresolved_evidence',states.count('unresolved')>0 or outcomes.count(None)>0),
 )
 refusals=[k for k,v in conditions if v]
 assert r['causes']==refusals
 if refusals:expected=(refusals[0],None)
 elif len(outcomes)==0:expected=('unsupported',None)
 else:
  assert all(type(v)is bool for v in outcomes) and (all(outcomes) or not any(outcomes))
  expected=('conditional_executable_consensus',all(outcomes))
 assert expected==tuple(s['expected'])== (r['status'],r['answer'])
 assert r['human_semantics_acquired'] is False and r['world_commitment'] is False
def rejected(s,r):
 r['receipt_sha256']=fingerprint(r)
 try:verify(s,r)
 except AssertionError:return True
 return False
def main():
 cases=json.loads((HERE/'CASES.json').read_text());receipts=json.loads((HERE/'RECEIPTS.json').read_text())
 assert len(cases)==len(receipts)>0
 for s,r in zip(cases,receipts):verify(s,r)
 s,r=cases[0],receipts[0];bad=[]
 def mutate(fn):
  x=copy.deepcopy(r);fn(x);bad.append(rejected(s,x))
 mutate(lambda x:x['roots'].pop())
 mutate(lambda x:x['roots'][1]['candidates'].pop())
 mutate(lambda x:x['roots'][0]['candidates'][0].update(answer=False))
 mutate(lambda x:x['roots'][0]['candidates'][0].update(scope=['different']))
 mutate(lambda x:x.update(generation='same-answer-new-generation'))
 mutate(lambda x:x['roots'][0].update(pin='stale-source-pin'))
 mutate(lambda x:x.update(answer=False))
 mutate(lambda x:x.update(world_commitment=True))
 x=copy.deepcopy(receipts[6]);x['roots'].pop();x['status']='conditional_executable_consensus';x['answer']=True;bad.append(rejected(cases[6],x))
 assert all(bad)
 print(json.dumps({'schema':'a10-independent-authored-reducer-verifier-v1','cases':len(cases),'exact':len(cases),'tamper_rejections':len(bad),'actual_store':False,'cases_digest':hashv(cases),'receipts_digest':hashv(receipts)},sort_keys=True))
if __name__=='__main__':main()
