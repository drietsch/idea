#!/usr/bin/env python3
"""Frozen A9t actual authored regression. No human target, no post-output tuning."""
import argparse,hashlib,json,pathlib,subprocess,shutil,time,os
P=pathlib.Path;H=lambda b:hashlib.sha256(b).hexdigest();C=lambda x:json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()
def sha(p):
 h=hashlib.sha256()
 with p.open('rb') as f:
  for b in iter(lambda:f.read(1<<20),b''):h.update(b)
 return h.hexdigest()
def physical(db):return {str(p.relative_to(db.parent)):sha(p)for p in db.parent.rglob('*')if p.is_file()and not p.name.endswith('.idea.lock')}
def modes(db):return {str(p.relative_to(db.parent)):p.lstat().st_mode & 0o777 for p in db.parent.rglob('*')if not p.name.endswith('.idea.lock')}
def main():
 p=argparse.ArgumentParser();p.add_argument('binary',type=P);p.add_argument('out',type=P);p.add_argument('db',type=P);p.add_argument('wrapper',type=P);p.add_argument('star',type=P);p.add_argument('license',type=P);a=p.parse_args();b=a.binary.resolve();o=a.out;o.mkdir(exist_ok=False,parents=True);db=a.db.resolve();proto=P('Idea-app/a9r-application-staging/AUTHORED-ACTUAL-PROBE-PROTOCOL.json');assert sha(proto)=='072c72a4dc633391af428570874ebe55d51386448e82b2c9dc254357d6ee4389';spec=json.load(proto.open());n=0;timings=[]
 def call(op,req=None,expect=True,target=None,cli=None):
  nonlocal n;n+=1;target=target or db;req={'op':op,**(req or {})};p=o/f'{n:03}-{op}.json';(p.with_suffix('.request-sha256.txt')).write_text(H(C(req))+'\n');start=time.monotonic();z=subprocess.run([str(b),str(target),*cli] if cli else [str(b),str(target),'serve'],input=None if cli else C(req)+b'\n',capture_output=True,timeout=240);elapsed=round(time.monotonic()-start,3);(p.with_suffix('.transport.json')).write_text(json.dumps({'exit':z.returncode,'stderr_bytes':len(z.stderr),'elapsed_s':elapsed}));
  if cli:
   assert (z.returncode==0)==expect,(op,z.returncode,z.stderr.decode(errors='replace')[:200]);r={'ok':expect,'result':json.loads(z.stdout)if expect else None}
  else:
   assert z.returncode==0 and len(z.stdout.splitlines())==1,(op,'transport',z.returncode,z.stderr.decode(errors='replace')[:200]);r=json.loads(z.stdout);assert r['ok']==expect,(op,r.get('error'),r.get('result',{}).get('status'))
  p.write_bytes(C(r));timings.append({'op':op,'elapsed_s':elapsed,'expected_ok':expect,'target':'primary' if target==db else 'disposable-mutant'}); print(op,elapsed,(r.get('result')or{}).get('status'),flush=True);return r.get('result')
 def audit():return json.loads(subprocess.check_output([str(b),str(db),'snapshot-audit'],timeout=120))
 before=audit();assert before['records']==5711 and before['logical_sha256']=='b7f231db162f6f638f5878d8a9aca6517dc830b3e14d15d14c8dc07d087645cb';files_before=physical(db);assert len(files_before)==23
 assert not call('a9t-compose-propose',{'text':spec['questions'][0]})['syntax_candidate_admitted']
 call('a9t-star-register',cli=['a9t-star-register',str(a.star.resolve()),str(a.license.resolve())],expect=False);assert audit()==before and physical(db)==files_before
 for name,src in [('wrapper',a.wrapper),('star',a.star)]:
  r=call('a9t-'+name+'-register',cli=['a9t-'+name+'-register',str(src.resolve()),str(a.license.resolve())]);assert r['inserted']==1;st=call('a9t-'+name+'-status');assert st['runtime_exact_payload_and_witness_layout_verified'] and not st['runtime_original_corpus_replayed'];r=call('a9t-'+name+'-register',cli=['a9t-'+name+'-register',str(src.resolve()),str(a.license.resolve())]);assert r['inserted']==0
 after=audit();registered=physical(db);registered_modes=modes(db);assert after['records']==5713 and len(registered)==27;assert all(registered[k]==v for k,v in files_before.items()if k!='idea.grafeo')
 rows=[]
 for q in spec['questions']:
  r=call('a9t-compose-propose',{'text':q});assert r['source_sha256']==H(q.encode()) and not any(r[k] for k in ('human_semantics_acquired','human_parse_attested','scope_verified','world_commitment','measurement_written','lexical_semantic_equivalence_claimed'))
  if r['syntax_candidate_admitted']:assert r['status']=='syntax_candidate_requires_attestation' and r['parser']['complete_search']==True and len(r['parser']['candidates'])==1 and r['independent_verification']['candidate_soundness_and_completeness_verified'] and r['independent_verification']['complete_independent_enumeration'] and r['independent_verification']['uniqueness_verified_within_bounded_catalogue']
  v=call('a9t-compose-replay',{'text':q,'receipt':r});assert v['status']=='verified_exact_current_compositional_receipt' and v['receipt_sha256']==r['receipt_sha256']
  parser=r.get('parser',{});rows.append({'question_sha256':H(q.encode()),'status':r['status'],'parser_status':parser.get('status'),'checker_status':r.get('independent_verification',{}).get('status'),'candidate_count':len(parser.get('candidates',[])),'complete_search':parser.get('complete_search'),'admitted':r['syntax_candidate_admitted'],'exact_replay':True,'path_count':parser.get('path_count')})
  if len(rows)==1:
   bad=dict(r);bad['receipt_sha256']='0'*64;call('a9t-compose-replay',{'text':q,'receipt':bad},expect=False)
  print(json.dumps(rows[-1],ensure_ascii=False),flush=True)
 assert physical(db)==registered and audit()==after and modes(db)==registered_modes
 # Mutate only disposable clone, preserve original graph bytes/modes.
 for name in ('wrapper','star'):
  duplicate=o.parent/('a9t-negative-'+name);assert not duplicate.exists();shutil.copytree(db.parent,duplicate,ignore=shutil.ignore_patterns('*.idea.lock'));tdb=duplicate/db.name
  side=[f for f in duplicate.rglob('PRIVATE-'+('WRAPPERS' if name=='wrapper' else 'STARS')+'.json')];assert len(side)==1
  with side[0].open('r+b')as f:first=f.read(1);f.seek(0);f.write(bytes([first[0]^1]))
  call('a9t-'+name+'-status',expect=False,target=tdb);
  if name=='wrapper':call('a9t-star-status',expect=False,target=tdb)
  shutil.rmtree(duplicate)
 assert physical(db)==registered and audit()==after and modes(db)==registered_modes
 summary={'schema':'idea-a9t-authored-operational-verification-v1','classification':'Exposed authored developmental comparison only. No human gold or independent performance. All eight prior raw cases retained.', 'exact_prior_protocol_sha256':sha(proto),'binary_sha256':sha(b),'records_before':before['records'],'records_after':after['records'],'graph_logical_after':after['logical_sha256'],'private_companion_count':len(registered),'all_read_only_bytes_unchanged':True,'tampered_source_refused':True,'tampered_receipt_refused':True,'authored_queries':rows,'timings':timings,'independent_human_test':False};(o/'SUMMARY.json').write_bytes(C(summary));(o/'REGISTERED-PHYSICAL.json').write_bytes(C(registered));print(json.dumps(summary,ensure_ascii=False),flush=True)
if __name__=='__main__':main()
