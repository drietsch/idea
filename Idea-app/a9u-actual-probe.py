#!/usr/bin/env python3
"""Frozen A9u/A9t paired actual authored regression; no human target, no post-output tuning."""
import argparse,hashlib,json,pathlib,subprocess,shutil,time,os
P=pathlib.Path;H=lambda b:hashlib.sha256(b).hexdigest();C=lambda x:json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()
def sha(p):
 h=hashlib.sha256()
 with p.open('rb') as f:
  for b in iter(lambda:f.read(1<<20),b''):h.update(b)
 return h.hexdigest()
def physical(db):return {str(p.relative_to(db.parent)):sha(p)for p in db.parent.rglob('*')if p.is_file()and not p.name.endswith('.idea.lock')}
def modes(db):return {str(p.relative_to(db.parent)):p.lstat().st_mode & 0o7777 for p in db.parent.rglob('*')if not p.name.endswith('.idea.lock')}
def main():
 p=argparse.ArgumentParser();p.add_argument('binary',type=P);p.add_argument('out',type=P);p.add_argument('db',type=P);a=p.parse_args();b=a.binary.resolve();o=a.out;o.mkdir(exist_ok=False,parents=True);db=a.db.resolve();proto=P('Idea-app/a9r-application-staging/AUTHORED-ACTUAL-PROBE-PROTOCOL.json');assert sha(proto)=='072c72a4dc633391af428570874ebe55d51386448e82b2c9dc254357d6ee4389';spec=json.load(proto.open());n=0;timings=[]
 def call(op,req=None,expect=True,target=None):
  nonlocal n;n+=1;target=target or db;req={'op':op,**(req or {})};p=o/f'{n:03}-{op}.json';(p.with_suffix('.request-sha256.txt')).write_text(H(C(req))+'\n');start=time.monotonic();z=subprocess.run([str(b),str(target),'serve'],input=C(req)+b'\n',capture_output=True,timeout=240);elapsed=round(time.monotonic()-start,3);(p.with_suffix('.transport.json')).write_text(json.dumps({'exit':z.returncode,'stderr_bytes':len(z.stderr),'elapsed_s':elapsed}));assert z.returncode==0 and len(z.stdout.splitlines())==1,(op,'transport',z.returncode,z.stderr.decode(errors='replace')[:200]);r=json.loads(z.stdout);assert r['ok']==expect,(op,r.get('error'),r.get('result',{}).get('status'));p.write_bytes(C(r));timings.append({'op':op,'elapsed_s':elapsed,'expected_ok':expect,'target':'primary' if target==db else 'disposable-mutant'}); print(op,elapsed,(r.get('result')or{}).get('status'),flush=True);return r.get('result')
 def audit():return json.loads(subprocess.check_output([str(b),str(db),'snapshot-audit'],timeout=120))
 before=audit();assert before['records']==5713 and before['logical_sha256']=='c8bf3233e0acd5815a4b88f0153d7579bfb166241f6eb75a28acb045b8a3efcd';files_before=physical(db);modes_before=modes(db);assert len(files_before)==27
 for name in ('wrapper','star'):
  v=call('a9t-'+name+'-status');assert v['runtime_exact_payload_and_witness_layout_verified'] and not v['runtime_original_corpus_replayed']
 rows=[]
 for i,q in enumerate(spec['questions']):
  # Alternate pair order to reduce systematic timing order effect. All eight retained.
  pair={}
  for name in (('a9t','a9u') if i%2==0 else ('a9u','a9t')):
   v=call(name+'-compose-propose',{'text':q});assert v['source_sha256']==H(q.encode()) and not any(v[k]for k in ('human_semantics_acquired','human_parse_attested','scope_verified','world_commitment','measurement_written','classic_weights','lexical_semantic_equivalence_claimed'))
   if v['syntax_candidate_admitted']:
    assert v['status']=='syntax_candidate_requires_attestation' and v['parser']['complete_search']==True and len(v['parser']['candidates'])==1 and v['independent_verification']['candidate_soundness_and_completeness_verified'] and v['independent_verification']['complete_independent_enumeration'] and v['independent_verification']['uniqueness_verified_within_bounded_catalogue']
    if name=='a9u':assert v['independent_verification']['propagation_trace_soundness_verified']
   r=call(name+'-compose-replay',{'text':q,'receipt':v});assert r['receipt_sha256']==v['receipt_sha256'] and r['status']=='verified_exact_current_compositional_receipt'
   if i==0 and name=='a9u':bad=dict(v);bad['receipt_sha256']='0'*64;call(name+'-compose-replay',{'text':q,'receipt':bad},expect=False)
   pp=v.get('parser',{});pair[name]={'status':v['status'],'complete_search':pp.get('complete_search'),'admitted':v['syntax_candidate_admitted'],'exact_replay':True,'candidate_count':len(pp.get('candidates',[])),'path_count':pp.get('path_count'),'search_states':pp.get('search_states'),'enumerated_instances':pp.get('enumerated_instances'),'catalog_entries_examined':pp.get('catalog_entries_examined'),'checker_status':v.get('independent_verification',{}).get('status')}
  rows.append({'question_sha256':H(q.encode()),'pair':pair});print(json.dumps(rows[-1],sort_keys=True),flush=True)
 assert len(rows)==8 and audit()==before and physical(db)==files_before and modes(db)==modes_before
 for name in ('wrapper','star'):
  duplicate=o.parent/('a9u-negative-'+name);assert not duplicate.exists();shutil.copytree(db.parent,duplicate,ignore=shutil.ignore_patterns('*.idea.lock'));tdb=duplicate/db.name
  side=[f for f in duplicate.rglob('PRIVATE-'+('WRAPPERS' if name=='wrapper' else 'STARS')+'.json')];assert len(side)==1
  with side[0].open('r+b')as f:first=f.read(1);f.seek(0);f.write(bytes([first[0]^1]))
  call('a9u-compose-propose',{'text':spec['questions'][0]},expect=False,target=tdb);shutil.rmtree(duplicate)
 assert audit()==before and physical(db)==files_before and modes(db)==modes_before
 summary={'schema':'idea-a9u-authored-paired-operational-verification-v1','classification':'Exposed authored developmental comparison only. No human gold or independent performance. All eight prior raw cases, pair order alternated, no tuning.','exact_prior_protocol_sha256':sha(proto),'binary_sha256':sha(b),'records_before':before['records'],'records_after':before['records'],'graph_logical_after':before['logical_sha256'],'private_companion_count':len(files_before),'all_read_only_bytes_unchanged':True,'tampered_source_refused':True,'tampered_receipt_refused':True,'authored_queries':rows,'timings':timings,'independent_human_test':False};(o/'SUMMARY.json').write_bytes(C(summary));(o/'REGISTERED-PHYSICAL.json').write_bytes(C(files_before));print(json.dumps(summary,ensure_ascii=False),flush=True)
if __name__=='__main__':main()
