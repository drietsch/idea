#!/usr/bin/env python3
"""Authored developmental and cold recovery check; not independent English score."""
import argparse,hashlib,json,pathlib,subprocess,shutil,time,os
P=pathlib.Path;H=lambda b:hashlib.sha256(b).hexdigest();C=lambda x:json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()
def sha(p):
 h=hashlib.sha256()
 with p.open('rb') as f:
  for b in iter(lambda:f.read(1<<20),b''):h.update(b)
 return h.hexdigest()
def physical(db):return {str(p.relative_to(db.parent)):sha(p)for p in db.parent.rglob('*')if p.is_file()and not p.name.endswith('.idea.lock')}
def modes(db):return {str(p.relative_to(db.parent)):p.lstat().st_mode & 0o777 for p in db.parent.rglob('*') if not p.name.endswith('.idea.lock')}
def main():
 p=argparse.ArgumentParser();p.add_argument('binary',type=P);p.add_argument('out',type=P);p.add_argument('db',type=P);a=p.parse_args();b=a.binary.resolve();o=a.out;o.mkdir(exist_ok=False,parents=True);db=a.db.resolve();protocol=P('Idea-app/a9r-application-staging/AUTHORED-ACTUAL-PROBE-PROTOCOL.json');assert sha(protocol)=='072c72a4dc633391af428570874ebe55d51386448e82b2c9dc254357d6ee4389';spec=json.load(protocol.open());n=0;timings=[]
 def call(op,req=None,expect=True,target=None):
  nonlocal n;n+=1;target=target or db;req={'op':op,**(req or {})};p=o/f'{n:03}-{op}.json';(p.with_suffix('.request-sha256.txt')).write_text(H(C(req))+'\n');start=time.monotonic();z=subprocess.run([str(b),str(target),'serve'],input=C(req)+b'\n',capture_output=True,timeout=240);elapsed=round(time.monotonic()-start,3);(p.with_suffix('.transport.json')).write_text(json.dumps({'exit':z.returncode,'stderr_bytes':len(z.stderr),'elapsed_s':elapsed}));assert z.returncode==0 and len(z.stdout.splitlines())==1,(op,'transport error',z.returncode,z.stderr.decode(errors='replace')[:200]);r=json.loads(z.stdout);p.write_bytes(C(r));assert r['ok']==expect,(op,r.get('error'),r.get('result',{}).get('status'));timings.append({'op':op,'elapsed_s':elapsed,'expected_ok':expect,'target':'primary' if target==db else 'disposable-mutant'}); print(op,elapsed,r.get('result',{}).get('status'),flush=True);return r.get('result')
 def audit(target=db):return json.loads(subprocess.check_output([str(b),str(target),'snapshot-audit'],timeout=120))
 before=audit();assert before['records']==5709 and before['logical_sha256']=='6561ca9952ab371f2a37f6d3bf1f9d07a25e30db72995894c06e0bfded9d6fc5';files_before=physical(db);assert len(files_before)==22
 assert call('a9s-catalog-status')['status']=='a9s_catalog_index_not_registered';r=call('a9s-compose-propose',{'text':spec['questions'][0]});assert r['status']=='abstain_no_registered_validated_fragment_index' and not r['syntax_candidate_admitted'];assert audit()==before and physical(db)==files_before
 built=call('a9s-catalog-build');assert built['inserted']==2 and built['new_index_created'] and built['full_source_witness_reaggregation_performed_this_load'];after=audit();registered=physical(db);assert after['records']==5711;idxrel=db.name+'.a9s-fragment-index-private/PRIVATE-TYPED-INDEX.json';assert set(registered)==set(files_before)|{idxrel};assert all(registered[k]==v for k,v in files_before.items()if k!='idea.grafeo')
 registered_modes=modes(db);status=call('a9s-catalog-status');assert status['index_sha256']==sha(db.parent/idxrel) and status['index_bytes']==(db.parent/idxrel).stat().st_size;stable_keys=('index_sha256','entry_set_sha256','full_reaggregation_receipt_sha256','validator_build_sha256','source_record_sha256','source_catalog_sha256','source_aggregate_sha256','source_receipt_sha256');assert all(built[k]==status[k] for k in stable_keys);assert status['historical_full_source_reaggregation_receipt_bound'] and status['graph_identity_bound'] and status['source_registry_bound'];assert status['status']=='registered_reviewed_private_fragment_index' and status['runtime_current_source_byte_hashes_verified'] and status['runtime_typed_index_integrity_verified'] and not status['full_source_witness_reaggregation_performed_this_load'] and status['nonadmitting_alternatives_retained'] and status['validator_build_sha256']=='704a33f2a9f2d2a0decf3a6fe30fa95d81095b03265f666c8fdd6d893da46862';assert [status[k] for k in ('full_body_count','full_witness_count','reusable_body_count','reusable_witness_count','nonadmitting_body_count')]==[43352,46558,233,673,43119];full=call('a9s-catalog-full-audit');assert full['index_comparison_status']=='exact_index_matches_full_replay' and full['index_matches_full_replay'] and full['full_source_witness_reaggregation_performed_this_load'] and full['entry_set_sha256']==status['entry_set_sha256'];assert audit()==after and physical(db)==registered and modes(db)==registered_modes
 idempotent=call('a9s-catalog-build');assert idempotent['inserted']==0 and not idempotent['new_index_created'] and not idempotent['full_source_witness_reaggregation_performed_this_load'] and all(idempotent[k]==status[k] for k in stable_keys);assert physical(db)==registered and audit()==after and modes(db)==registered_modes
 rows=[]
 for q in spec['questions']:
  r=call('a9s-compose-propose',{'text':q});assert r['source_sha256']==H(q.encode()) and not any(r[k] for k in ('human_semantics_acquired','human_parse_attested','scope_verified','world_commitment','measurement_written','lexical_semantic_equivalence_claimed'))
  if r['syntax_candidate_admitted']:assert r['status']=='syntax_candidate_requires_attestation' and r['parser']['complete_search']==True and len(r['parser']['candidates'])==1 and r['independent_verification']['status']=='verified_complete_candidate_set'
  v=call('a9s-compose-replay',{'text':q,'receipt':r});assert v['status']=='verified_exact_current_compositional_receipt' and v['receipt_sha256']==r['receipt_sha256']
  if r.get('catalogue_index_integrity'):assert all(r['catalogue_index_integrity'][k]==status[k] for k in stable_keys) and not r['catalogue_index_integrity']['full_source_witness_reaggregation_performed_this_load']
  lattice=r.get('lexical_class_lattice',{});tokens=lattice.get('tokens',[]); source=lattice.get('source_lattice',{}).get('tokens',[])
  assert len(tokens)==len(source);assert all((t['start'],t['end'],t['text'])==(s['start'],s['end'],s['text']) and sorted(x['id'] for x in s['readings'])==sorted(i for x in t['classes'] for i in x['member_ids']) for s,t in zip(source,tokens));counts=[{'span':[t.get('start'),t.get('end')],'source_members':len(s.get('readings',[])),'classes':len(t.get('classes',[])),'admitted_classes':sum(x.get('admitted',False) for x in t.get('classes',[])),'retained_members':sum(len(x.get('member_ids',[])) for x in t.get('classes',[]))}for s,t in zip(source,tokens)]
  assert all(x['source_members']==x['retained_members'] for x in counts);rows.append({'question':q,'A9r_prior_status':'abstain_resource_limit','status':r['status'],'parser_status':r.get('parser',{}).get('status'),'checker_status':r.get('independent_verification',{}).get('status'),'candidate_count':len(r.get('parser',{}).get('candidates',[])),'complete_search':r.get('parser',{}).get('complete_search'),'admitted':r['syntax_candidate_admitted'],'exact_replay':True,'lexical_counts':counts})
  if len(rows)==1:
   bad=dict(r);bad['receipt_sha256']='0'*64;call('a9s-compose-replay',{'text':q,'receipt':bad},expect=False)
  print(json.dumps(rows[-1],ensure_ascii=False),flush=True)
 assert physical(db)==registered and audit()==after and modes(db)==registered_modes
 duplicate=o.parent/'tampered-a9s-db';assert not duplicate.exists();shutil.copytree(db.parent,duplicate,ignore=shutil.ignore_patterns('*.idea.lock'));tdb=duplicate/db.name
 review=duplicate/(db.name+'.a9r-fragments-private')/'PRIVATE-REUSABLE-REVIEW.json';original=review.read_bytes();review.write_bytes(bytes([original[0]^1])+original[1:]);call('a9s-catalog-status',target=tdb,expect=False);review.write_bytes(original)
 newfiles=[duplicate/k for k in registered if '.a9s-fragment-index-private/' in k];assert newfiles,'no index sidecar';index=max(newfiles,key=lambda x:x.stat().st_size);with_tamper=index.open('r+b');first=with_tamper.read(1);with_tamper.seek(0);with_tamper.write(bytes([first[0]^1]));with_tamper.close();call('a9s-catalog-status',target=tdb,expect=False);shutil.rmtree(duplicate)
 assert physical(db)==registered and audit()==after and modes(db)==registered_modes
 # Each additional negative mutation is on a fresh isolated clone.
 controls=[]
 for name in ('mode_file','mode_dir','extra_member','missing_index','symlink_index','unregistered_graph'):
  duplicate=o.parent/('a9s-mutant-'+name);assert not duplicate.exists()
  shutil.copytree(db.parent if name!='unregistered_graph' else db.parent.parent/'v7n',duplicate,ignore=shutil.ignore_patterns('*.idea.lock'))
  tdb=duplicate/db.name;idxdir=duplicate/(db.name+'.a9s-fragment-index-private');idx=idxdir/'PRIVATE-TYPED-INDEX.json'
  if name=='unregistered_graph': shutil.copytree(db.parent/idxdir.name,idxdir)
  elif name=='mode_file':idx.chmod(0o644)
  elif name=='mode_dir':idxdir.chmod(0o755)
  elif name=='extra_member':(idxdir/'unexpected').write_text('authored-control')
  elif name=='missing_index':idx.unlink()
  elif name=='symlink_index':
   actual=duplicate/'external-index-copy';idx.rename(actual);idx.symlink_to(actual)
  pre=audit(tdb);files_mutated=physical(tdb);mutated_modes=modes(tdb)
  if name=='unregistered_graph':
   rr=call('a9s-catalog-status',target=tdb);assert rr['status']=='a9s_catalog_index_not_registered' and rr['uncommitted_sidecar_present']
   rr=call('a9s-compose-propose',{'text':spec['questions'][0]},target=tdb);assert rr['status']=='abstain_no_registered_validated_fragment_index'
  else:call('a9s-catalog-status',target=tdb,expect=False)
  assert audit(tdb)==pre and physical(tdb)==files_mutated and modes(tdb)==mutated_modes
  controls.append(name);shutil.rmtree(duplicate)
 assert physical(db)==registered and audit()==after and modes(db)==registered_modes
 summary={'schema':'idea-a9s-authored-operational-verification-v1','classification':'Exposed authored developmental comparison, no human gold. All eight prior raw cases retained.','exact_prior_protocol_sha256':sha(protocol),'binary_sha256':sha(b),'records_before':before['records'],'records_after':after['records'],'graph_logical_after':after['logical_sha256'],'private_companion_count':len(registered),'all_read_only_bytes_unchanged':True,'tampered_source_refused':True,'tampered_index_refused':True,'tampered_receipt_refused':True,'negative_cache_controls':controls,'idempotent_registration':True,'authored_queries':rows,'timings':timings,'independent_human_test':False};(o/'SUMMARY.json').write_bytes(C(summary));(o/'REGISTERED-PHYSICAL.json').write_bytes(C(registered));print(json.dumps(summary,ensure_ascii=False),flush=True)
if __name__=='__main__':main()
