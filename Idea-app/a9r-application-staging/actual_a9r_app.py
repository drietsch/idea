#!/usr/bin/env python3
"""Finite authored app verification; no independent corpus, labels or score."""
import argparse,hashlib,json,pathlib,subprocess,shutil,time,os
P=pathlib.Path;H=lambda b:hashlib.sha256(b).hexdigest();C=lambda x:json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()
def sha(p):
 h=hashlib.sha256()
 with p.open('rb') as f:
  for b in iter(lambda:f.read(1<<20),b''):h.update(b)
 return h.hexdigest()
def physical(db):return {str(p.relative_to(db.parent)):sha(p)for p in db.parent.rglob('*')if p.is_file()and not p.name.endswith('.idea.lock')}
def main():
 p=argparse.ArgumentParser();p.add_argument('binary',type=P);p.add_argument('out',type=P);p.add_argument('db',type=P);a=p.parse_args();b=a.binary.resolve();o=a.out;o.mkdir(exist_ok=False,parents=True);db=a.db.resolve();src=P('graph-tools/a9r-ewt-acquisition').resolve();protocol=P('graph-tools/a9r-root/AUTHORED-ACTUAL-PROBE-PROTOCOL.json');assert sha(protocol)=='072c72a4dc633391af428570874ebe55d51386448e82b2c9dc254357d6ee4389';spec=json.load(protocol.open());n=0
 def call(op,req=None,expect=True,target=None):
  nonlocal n;n+=1;target=target or db;req={'op':op,**(req or {})};p=o/f'{n:03}-{op}.json';(p.with_suffix('.request-sha256.txt')).write_text(H(C(req))+'\n');start=time.monotonic();z=subprocess.run([str(b),str(target),'serve'],input=C(req)+b'\n',capture_output=True,timeout=240);elapsed=time.monotonic()-start;(p.with_suffix('.transport.json')).write_text(json.dumps({'exit':z.returncode,'stderr_bytes':len(z.stderr),'elapsed_s':round(elapsed,3)}));assert z.returncode==0 and len(z.stdout.splitlines())==1,(op,'transport error',z.returncode,z.stderr.decode(errors='replace')[:200]);r=json.loads(z.stdout);p.write_bytes(C(r));assert r['ok']==expect,(op,r.get('error'),r.get('result',{}).get('status'));return r.get('result')
 def audit(target=db):return json.loads(subprocess.check_output([str(b),str(target),'snapshot-audit'],timeout=120))
 before=audit();assert before['records']==5708 and before['logical_sha256']=='397fe177baac97aad5135f92499033d298a5c16f322655b93c38435d3d624951';files_before=physical(db);assert len(files_before)==16
 call('a9r-catalog-status');r=call('a9r-compose-propose',{'text':spec['questions'][0]});assert r['status']=='abstain_no_registered_fragment_catalog' and not r['syntax_candidate_admitted']
 reg={'catalog_path':str(src/'result-private/PRIVATE-FRAGMENTS.json'),'aggregate_path':str(src/'AGGREGATE.json'),'receipt_path':str(src/'result-private/RECEIPT.json'),'compact_path':str(src/'compact/PRIVATE-REUSABLE-FRAGMENTS.json'),'compact_review_path':str(src/'compact/PRIVATE-REUSABLE-REVIEW.json'),'license_path':str(src/'EWT-LICENSE.txt'),'persist_catalog':True}
 # Reject mismatched bytes without recording anything; no raw source reopening.
 bad=dict(reg);bad['catalog_path']=str(src/'AGGREGATE.json');call('a9r-catalog-register',{'request':bad},expect=False);assert audit()==before and physical(db)==files_before
 r=call('a9r-catalog-register',{'request':reg});assert r['status']=='registered_reviewed_private_fragment_catalog' and r['inserted']==1
 after=audit();assert after['records']==5709;registered=physical(db);assert len(registered)==22,(len(registered),list(registered));assert all(registered[k]==v for k,v in files_before.items()if k!='idea.grafeo')
 r=call('a9r-catalog-status');assert r['status']=='registered_reviewed_private_fragment_catalog' and r['runtime_support_reaggregation_verified']==True and r['compact_matches_full_catalogue_verified']==True and r['nonadmitting_alternatives_retained']==True
 r=call('a9r-catalog-register',{'request':reg});assert r['inserted']==0;assert physical(db)==registered and audit()==after
 rows=[]
 for q in spec['questions']:
  r=call('a9r-compose-propose',{'text':q});assert r['source_sha256']==H(q.encode()) and r['human_semantics_acquired']==False and r['human_parse_attested']==False and r['scope_verified']==False and r['world_commitment']==False and r['measurement_written']==False
  if r['syntax_candidate_admitted']:assert r['status']=='syntax_candidate_requires_attestation' and r['parser']['complete_search']==True and len(r['parser']['candidates'])==1 and r['independent_verification']['status']=='verified_complete_candidate_set'
  v=call('a9r-compose-replay',{'text':q,'receipt':r});assert v['status']=='verified_exact_current_compositional_receipt' and v['receipt_sha256']==r['receipt_sha256']
  rows.append({'question':q,'status':r['status'],'parser_status':r.get('parser',{}).get('status'),'checker_status':r.get('independent_verification',{}).get('status'),'candidate_count':len(r.get('parser',{}).get('candidates',[])),'complete_search':r.get('parser',{}).get('complete_search'),'admitted':r['syntax_candidate_admitted'],'exact_replay':True})
  if len(rows)==1:
   bad=dict(r);bad['receipt_sha256']='0'*64;call('a9r-compose-replay',{'text':q,'receipt':bad},expect=False)
  print(json.dumps(rows[-1],ensure_ascii=False),flush=True)
 assert physical(db)==registered and audit()==after
 # Private duplicate only: exact source fingerprint failure must fail closed.
 duplicate=o.parent/'tampered-sidecar-db';assert not duplicate.exists();shutil.copytree(db.parent,duplicate,ignore=shutil.ignore_patterns('*.idea.lock'));tdb=duplicate/db.name;review=duplicate/(db.name+'.a9r-fragments-private')/'PRIVATE-REUSABLE-REVIEW.json';original=review.read_bytes();review.write_bytes(bytes([original[0]^1])+original[1:]);call('a9r-catalog-status',target=tdb,expect=False);call('a9r-compose-propose',{'text':spec['questions'][0]},target=tdb,expect=False);shutil.rmtree(duplicate)
 assert physical(db)==registered and audit()==after
 summary={'schema':'idea-a9r-authored-operational-verification-v1','classification':spec['classification'],'exact_protocol_sha256':sha(protocol),'binary_sha256':sha(b),'source_catalogue_sha256':sha(src/'result-private/PRIVATE-FRAGMENTS.json'),'records_before':before['records'],'records_after':after['records'],'graph_logical_after':after['logical_sha256'],'private_companion_count':len(registered),'all_read_only_bytes_unchanged':True,'tampered_source_refused':True,'tampered_receipt_refused':True,'idempotent_registration':True,'mismatched_catalogue_registration_refused':True,'authored_queries':rows,'independent_human_test':False};(o/'SUMMARY.json').write_bytes(C(summary));(o/'REGISTERED-PHYSICAL.json').write_bytes(C(registered));print(json.dumps(summary,ensure_ascii=False),flush=True)
if __name__=='__main__':main()
