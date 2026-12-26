#!/usr/bin/env python3
"""Read-only actual Store legacy occurrence diagnostic, not new source acquisition."""
import argparse,copy,hashlib,json,os,pathlib,shutil,stat,subprocess
P=pathlib.Path
def canonical(v):return json.dumps(v,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()
def h(b):return hashlib.sha256(b).hexdigest()
def inv(root):
 return {p.relative_to(root).as_posix():[hashlib.file_digest(p.open('rb'),'sha256').hexdigest(),stat.S_IMODE(p.stat().st_mode)] for p in root.rglob('*') if p.is_file()and not p.name.endswith('.idea.lock')}
def main():
 a=argparse.ArgumentParser();a.add_argument('binary');a.add_argument('db');a.add_argument('out');a.add_argument('private_independent_legacy_inventory');args=a.parse_args()
 binary=P(args.binary).resolve();original=P(args.db).resolve();out=P(args.out).resolve();out.mkdir(parents=True,exist_ok=False)
 clone=out/'disposable';shutil.copytree(original.parent,clone,ignore=shutil.ignore_patterns('*.idea.lock'));db=clone/original.name
 initial=inv(original.parent);assert initial==inv(clone)
 records=[]
 def rpc(target,op,*extra,ok=True):
  p=subprocess.run([binary,target,op,*map(str,extra)],capture_output=True,timeout=240)
  assert (p.returncode==0)==ok,(op,p.returncode,p.stderr[-1000:])
  result=json.loads(p.stdout) if ok else None
  records.append({'op':op,'ok':ok,'exit':p.returncode,'result':result,'stderr_sha256':h(p.stderr)})
  return result
 expected=json.loads(P(args.private_independent_legacy_inventory).read_text());expected_digest=h(canonical(expected))
 actual=rpc(db,'a9v-owner-audit')
 assert actual['partition_member_inventory_sha256']==expected_digest
 assert actual['legacy_bodies']==len(expected)
 assert actual['owner_partition_classes']==sum(len(x)for x in expected.values())
 assert actual['legacy_witnesses']==sum(len(y['witness_sha256'])for x in expected.values()for y in x.values())
 assert actual['owner_reusable_classes']==sum(y['reusable']for x in expected.values()for y in x.values())
 assert actual['owner_reusable_witnesses']==sum(len(y['witness_sha256'])for x in expected.values()for y in x.values()if y['reusable'])
 assert actual['split_legacy_bodies']==sum(len(x)>1 for x in expected.values())
 assert actual['base_bodies']==43352
 assert actual['legacy_only_combined_logical_bodies']==actual['base_bodies']+actual['owner_partition_classes']
 assert actual['new_catalog_admitted'] is False and actual['syntax_candidate_admitted'] is False and actual['complete_broader_source_universe_verified']is False
 digest=actual['receipt_sha256'];body=dict(actual);del body['receipt_sha256'];assert h(canonical(body))==digest
 receipt=out/'RECEIPT.json';receipt.write_bytes(canonical(actual))
 replay=rpc(db,'a9v-owner-replay',receipt);assert replay['receipt_sha256']==digest
 bad=copy.deepcopy(actual);bad['owner_partition_classes']+=1
 corrupted=out/'TAMPERED.json';corrupted.write_bytes(canonical(bad));rpc(db,'a9v-owner-replay',corrupted,ok=False)
 side=clone/(db.name+'.a9t-star-private')/'PRIVATE-STARS.json'
 with side.open('r+b')as f:
  b=f.read(1);f.seek(0);f.write(bytes([b[0]^1]))
 try:rpc(db,'a9v-owner-audit',ok=False)
 finally:
  with side.open('r+b')as f:f.seek(0);f.write(b)
 assert inv(clone)==initial
 assert rpc(db,'a9v-owner-audit')==actual
 mode=stat.S_IMODE(side.stat().st_mode);side.chmod(0o644)
 try:rpc(db,'a9v-owner-audit',ok=False)
 finally:side.chmod(mode)
 assert inv(clone)==initial and inv(original.parent)==initial
 fresh=out/'fresh.grafeo';rpc(fresh,'init')
 missing=rpc(fresh,'a9v-owner-audit');assert missing['status']=='abstain_no_registered_legacy_star_catalog' and not missing['new_catalog_admitted']
 absent=out/'MISSING-REGISTRY.json';absent.write_bytes(canonical(missing));rpc(fresh,'a9v-owner-replay',absent,ok=False)
 # JSON-lines service through the same actual Store, not a pure library test.
 service=subprocess.run([binary,db,'serve'],input=canonical({'op':'a9v-owner-audit'})+b'\n',capture_output=True,timeout=240)
 assert service.returncode==0
 response=json.loads(service.stdout);assert response['ok'] and response['result']==actual
 assert inv(clone)==initial and inv(original.parent)==initial
 report={'schema':'idea-a9v-legacy-owner-actual-smoke-v1','binary_sha256':hashlib.file_digest(binary.open('rb'),'sha256').hexdigest(),'independent_inventory_sha256':expected_digest,'actual':actual,'rpc_calls':len(records)+1,'all_expected_rejections':True,'exact_cold_and_service_receipt':True,'original_and_clone_graph_file_count_unchanged':len(initial),'no_broader_source_authority':True,'human_test':False}
 (out/'RPC-RECORDS.json').write_bytes(canonical(records));(out/'SUMMARY.json').write_bytes(canonical(report));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
