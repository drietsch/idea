#!/usr/bin/env python3
"""Authored authority reducer feasibility only, no Store, language parsing or A8."""
import hashlib,json
from pathlib import Path
HERE=Path(__file__).parent
def enc(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()
def digest(x):return hashlib.sha256(enc(x)).hexdigest()
P=['L','W','point','C','P',[0,10,20]]
I=['L','W','interval','C','P','I',10,20]
J=['L','W','interval','C','P','J',0,20]
Q={'question':'authored raw fixture','scope':{'ledger':'L','world':'W','extent':None}}
def root(id,disposition='current',answers=(),scope=P):
 return dict(id=id,disposition=disposition,pin=digest(['fixture',id,disposition]),candidates=[
     dict(id=f'{id}:{i}',scope=scope,answer=a)for i,a in enumerate(answers)],
     exclusion_proof=digest(['fixture-proof',id])if disposition in ('excluded','inquiry_only')else None)
def case(id,roots,expected,*,valid=True,complete=True,cap=True,diagnostic=False,scope=None):
 req=json.loads(json.dumps(Q));req['scope']['extent']=scope
 return dict(id=id,generation=digest(['generation',id]),request=req,valid=valid,complete=complete,cap=cap,roots=roots,
  nonauthority=['lexical_definition']if diagnostic else [],expected=expected)
X='x:root';Y='y:root';Z='z:root';W='y:alternative'
cases=[
 case('overlap_same_scope',[root(X,answers=[True]),root(Y,answers=[True,True]),root(Z,'excluded')],['conditional_executable_consensus',True]),
 case('recombined_point_only',[root(X,'excluded'),root(Y,answers=[False]),root(Z,'excluded')],['conditional_executable_consensus',False]),
 case('interval_partial_positive',[root(X,'excluded'),root(Y,'excluded'),root(Z,answers=[True],scope=I)],['conditional_executable_consensus',True]),
 case('interval_unresolved',[root(X,'excluded'),root(Y,'excluded'),root(Z,answers=[None],scope=I)],['abstain_unresolved_evidence',None]),
 case('cross_policy_conflict',[root(X,answers=[True]),root(Y,answers=[False])],['abstain_conflicting_programs',None]),
 case('same_boolean_different_extent',[root(Z,answers=[True],scope=I),root(W,answers=[True],scope=J)],['abstain_ambiguous_scope',None]),
 case('relevant_stale_blocks',[root(X,answers=[True]),root(Y,'stale')],['abstain_stale_relevant',None]),
 case('certified_excluded_stale_descriptor',[root(X,answers=[False]),root(Y,'excluded')],['conditional_executable_consensus',False]),
 case('integrity_incomplete',[root(X,answers=[True]),root(Y,'malformed')],['abstain_incomplete_inventory',None]),
 case('alias_unresolved',[root(X,answers=[True]),root(Y,'unresolved')],['abstain_unresolved_evidence',None]),
 case('one_model_unknown',[root(Y,answers=[True,None])],['abstain_unresolved_evidence',None]),
 case('diagnostic_is_not_authority',[root(X,'excluded'),root(Y,'inquiry_only')],['unsupported',None],diagnostic=True),
 case('missing_scope',[root(X,answers=[True])],['invalid_request',None],valid=False),
 case('duplicate_root',[root(X,answers=[True]),root(X,answers=[True])],['abstain_incomplete_inventory',None]),
 case('never_active_is_not_semantics',[root(X,answers=[True]),root(Y,'inquiry_only')],['conditional_executable_consensus',True]),
 case('contradictory_evidence',[root(X,answers=[True]),root(Y,'contradiction')],['abstain_contradictory_evidence',None]),
 case('resource_bound',[root(X,answers=[True])],['abstain_incomplete_inventory',None],cap=False),
 case('no_complete_catalogue',[root(X,answers=[True])],['abstain_incomplete_inventory',None],complete=False),
 case('wrong_extent',[root(X,'excluded'),root(Y,'excluded'),root(Z,'unresolved')],['abstain_unresolved_evidence',None],scope={'kind':'interval','interval_id':'J','start':0,'end':20}),
 case('lexical_not_fallback',[root(Z,answers=[None],scope=I)],['abstain_unresolved_evidence',None],diagnostic=True),
 case('all_models_agree_without_unique_program',[root(Y,answers=[False,False,False])],['conditional_executable_consensus',False]),
]
def reduce(s):
 roots=s['roots'];rows=[r for p in roots for r in p['candidates']]
 statuses={p['disposition'] for p in roots}
 known=[r['answer']for r in rows if r['answer'] is not None]
 scopes={enc(r['scope'])for r in rows}
 causes=[]
 if not s['valid']:causes.append('invalid_request')
 if not s['complete'] or not s['cap'] or 'malformed'in statuses or len({p['id']for p in roots})!=len(roots) or len({r['id']for r in rows})!=len(rows):causes.append('abstain_incomplete_inventory')
 if 'stale'in statuses:causes.append('abstain_stale_relevant')
 if len(scopes)>1:causes.append('abstain_ambiguous_scope')
 if 'contradiction'in statuses:causes.append('abstain_contradictory_evidence')
 if len(set(known))>1:causes.append('abstain_conflicting_programs')
 if 'unresolved'in statuses or any(r['answer']is None for r in rows):causes.append('abstain_unresolved_evidence')
 if causes:status,answer=causes[0],None
 elif not rows:status,answer='unsupported',None
 else:status,answer='conditional_executable_consensus',known[0]
 receipt={k:s[k]for k in ('id','generation','request','valid','complete','cap','roots','nonauthority')}
 receipt.update(status=status,answer=answer,causes=causes,human_semantics_acquired=False,world_commitment=False,
   root_count=len(roots),candidate_count=len(rows),scope_count=len(scopes))
 receipt['receipt_sha256']=digest(receipt)
 return receipt
def main():
 receipts=[reduce(c)for c in cases]
 for c,r in zip(cases,receipts):assert [r['status'],r['answer']]==c['expected'],c['id']
 (HERE/'CASES.json').write_text(json.dumps(cases,indent=2,sort_keys=True)+'\n')
 (HERE/'RECEIPTS.json').write_text(json.dumps(receipts,indent=2,sort_keys=True)+'\n')
 print(json.dumps({'schema':'a10-authored-authority-reducer-fixture-v1','actual_store':False,'human_english':False,'cases':len(cases),
 'exact_expected':len(cases),'positive_authority':sum(r['answer'] is not None for r in receipts),
 'cases_digest':digest(cases),'receipts_digest':digest(receipts)},sort_keys=True))
if __name__=='__main__':main()
