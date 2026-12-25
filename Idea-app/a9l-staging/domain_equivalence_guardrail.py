#!/usr/bin/env python3
"""Authored library domain-scope regression. No independent test population."""
import itertools,json,pathlib,hashlib,sys
def main():
 ds=[]
 for n in range(1,6):
  # counts ordered by neither, R only, S only, both
  signatures=[(a,b,c,n-a-b-c)for a in range(n+1)for b in range(n-a+1)for c in range(n-a-b+1)]
  mismatches=[]
  for a,b,c,d in signatures:
   r=b+d;not_r=a+c
   p=r>1;q=p and not(not_r>2)
   if p!=q:mismatches.append([a,b,c,d])
  # Independent exhaustive enumeration of all labeled membership worlds.
  different=0
  for labels in itertools.product(range(4),repeat=n):
   r=sum(x in (1,3)for x in labels);outside=n-r
   different+=(r>1)!=((r>1)and not(outside>2))
  ds.append({'universe_size':n,'membership_signatures':len(signatures),'different_signatures':len(mismatches),'labeled_worlds':4**n,'different_labeled_worlds':different})
 assert sum(x['membership_signatures']for x in ds[:4])==69
 assert sum(x['labeled_worlds']for x in ds[:4])==340
 assert all(x['different_signatures']==0 and x['different_labeled_worlds']==0 for x in ds[:4])
 assert ds[4]['different_signatures']==12 and ds[4]['different_labeled_worlds']==320
 fixture={'schema':'idea-a9l-authored-domain-equivalence-guardrail-v1','classification':'authored development regression, not independent target',
 'P':'cardinality(R)>1','Q':'(cardinality(R)>1) AND NOT(cardinality(U minus R)>2)',
 'equivalence_scope':'complete nonempty finite set worlds size1–4',
 'enumeration':ds,'counterexample':{'universe':['guard-a','guard-b','guard-c','guard-d','guard-e'],'restrictor':['guard-a','guard-b'],'scope':[],'complete_membership':True,'P':True,'Q':False},
 'required_behavior':'A reusable equivalence receipt under size1–4 must not apply at size5; dependent wrappers must also refuse. An expanded domain rebuild would start from the original prequotient grammar.',
 'no_human_semantics_claim':True}
 out=pathlib.Path(sys.argv[1]);out.write_text(json.dumps(fixture,indent=2)+'\n')
 print(json.dumps({'in_domain_signatures':69,'in_domain_labeled_worlds':340,'in_domain_mismatches':0,'size5_signatures':ds[4]['membership_signatures'],'size5_different_signatures':12,'size5_different_labeled_worlds':320}))
if __name__=='__main__':main()
