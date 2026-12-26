#!/usr/bin/env python3
"""Independent authored-only cross-language fixture export. No dataset, Gold SQL,
Store or candidate access. Reuse unchanged Python/SQLite authored reference and
capture its complete receipt digests and explicit expected denial cases."""
import argparse, hashlib, json, pathlib, sys
sys.dont_write_bytecode=True
HERE=pathlib.Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parent/'oracle'))
import test_authored as authored
from table_oracle import canonical,Refusal

def main():
 p=argparse.ArgumentParser();p.add_argument('out',type=pathlib.Path);a=p.parse_args()
 counts={'direct':0,'finite':0,'invalid':0,'tamper':0};seq=0;phase='direct';h=hashlib.sha256()
 original_check=authored.check;original_attempt=authored.attempt;original_verify=authored.verify
 with a.out.open('xb') as f:
  def emit(v):
   nonlocal seq
   v={'sequence':seq,**v};seq+=1;b=canonical(v)+b'\n';f.write(b);h.update(b)
  def check(t,q,expected=None):
   r=original_check(t,q,expected);n=counts[phase];counts[phase]+=1
   rec={'kind':'valid','phase':phase,'table':t,'query':q,'result':r['result'],'receipt_sha256':r['receipt_sha256']}
   if phase=='finite':rec.update(world_index=n//10,query_index=n%10)
   emit(rec);return r
  def attempt(t,q):
   r=original_attempt(t,q)
   if r['status']=='abstain_unsupported_or_incomplete':counts['invalid']+=1;emit({'kind':'invalid','table':t,'query':q,'status':r['status']})
   return r
  def verify(t,q,r):
   try:return original_verify(t,q,r)
   except Refusal:
    counts['tamper']+=1;emit({'kind':'tamper','table':t,'query':q,'provided':r});raise
  authored.check=check;authored.attempt=attempt;authored.verify=verify
  summary=authored.authored();phase='finite';finite=authored.finite_equivalence()
 assert counts=={'direct':28,'finite':8200,'invalid':9,'tamper':3},counts
 print(json.dumps({'schema':'idea-a11-authored-native-crosscheck-fixture-v1','actual_dataset_accessed':False,'actual_store_invocations':0,'rows':seq,'counts':counts,'fixture_sha256':h.hexdigest(),'direct':summary,'finite_behavior_vector_sha256':finite['behavior_vector_sha256']},sort_keys=True,indent=2))
if __name__=='__main__':main()
