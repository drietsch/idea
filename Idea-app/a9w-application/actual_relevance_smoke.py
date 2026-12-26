#!/usr/bin/env python3
"""Actual frozen A9w diagnostic; eight previously exposed authored cases, not a human test."""
import argparse,hashlib,json,pathlib,shutil,stat,subprocess,resource
P=pathlib.Path
def canonical(v):return json.dumps(v,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()
def h(b):return hashlib.sha256(b).hexdigest()
def digest(p):return hashlib.file_digest(p.open('rb'),'sha256').hexdigest()
def inv(root):
 return {p.relative_to(root).as_posix():[digest(p),stat.S_IMODE(p.stat().st_mode)]for p in root.rglob('*')if p.is_file()and not p.name.endswith('.idea.lock')}
def main():
 a=argparse.ArgumentParser();a.add_argument('binary');a.add_argument('db');a.add_argument('directory');a.add_argument('out');args=a.parse_args()
 binary=P(args.binary).resolve();original=P(args.db).resolve();directory=P(args.directory).resolve();out=P(args.out).resolve();out.mkdir(parents=True,exist_ok=False)
 protocol=P('Idea-app/a9r-application-staging/AUTHORED-ACTUAL-PROBE-PROTOCOL.json');assert digest(protocol)=='072c72a4dc633391af428570874ebe55d51386448e82b2c9dc254357d6ee4389'
 questions=json.loads(protocol.read_bytes())['questions'];assert len(questions)==8
 clone=out/'disposable';shutil.copytree(original.parent,clone,ignore=shutil.ignore_patterns('*.idea.lock'));db=clone/original.name
 source_initial=inv(original.parent);assert source_initial==inv(clone)
 private=out/'directory-private';private.mkdir(mode=0o700);copy=private/'DIRECTORY.json';shutil.copy2(directory,copy);assert stat.S_IMODE(copy.stat().st_mode)==0o600 and digest(copy)==digest(directory)
 rows=[];receipts=[];max_rss=0
 def rpc(op,*extra,ok=True):
  nonlocal max_rss
  p=subprocess.run([binary,db,op,copy,*map(str,extra)],capture_output=True,timeout=300)
  # Linux ru_maxrss is the max RSS across completed children; the only children are these actual IDEA CLI calls.
  peak=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss;max_rss=max(peak,max_rss)
  assert (p.returncode==0)==ok,(op,p.returncode,p.stderr[-1000:]);result=json.loads(p.stdout)if ok else None
  rows.append({'op':op,'ok':ok,'exit':p.returncode,'result':result,'cumulative_child_peak_rss_kib':peak,'stderr_sha256':h(p.stderr)})
  return result
 status=rpc('a9w-directory-status');assert status['status']=='full_directory_index_verified_diagnostic_only'
 iv=status['directory_evidence']['independent_index_verification'];assert iv['index_bijection_verified'] and iv['body_count']==63252 and iv['witness_count']==67130
 assert status['new_catalog_admitted'] is False and status['syntax_candidate_admitted'] is False
 for n,q in enumerate(questions):
  result=rpc('a9w-relevance-propose',q)
  assert result['syntax_candidate_admitted']is False and result['new_catalog_admitted']is False and result['human_semantics_acquired']is False and result['placement_closure_verified']is False
  assert result['source_sha256']==h(q.encode())
  p=out/('Q-%02d.json'%n);p.write_bytes(canonical(result))
  replay=rpc('a9w-relevance-replay',q,p);assert replay['receipt_sha256']==result['receipt_sha256'] and replay['proposal_status']==result['status']
  if result.get('relevance'):
   ind=result['independent_relevance'];rel=result['relevance']
   assert ind['known_class_complements_verified'] and ind['body_count']==63252 and rel['union_count']<=50000
   assert ind['body_path_checks']==63252*len(rel['paths'])
   assert all(x['selected_count']+x['omitted_count']==63252 for x in rel['paths'])
   assert result['complete_omission_necessity_verified']==(ind['all_paths_resolved']and not result['path_inventory_unresolved'])
  else:
   assert not result.get('complete_omission_necessity_verified',False)
  receipts.append(result)
  print('case',n,'status',result['status'],'union',result.get('relevance',{}).get('union_count'),'path count',len(result.get('relevance',{}).get('paths',[])),flush=True)
 # Alter receipt and source separately, restore exact original file and check status.
 bad=dict(receipts[0]);bad['syntax_candidate_admitted']=True;target=out/'TAMPERED.json';target.write_bytes(canonical(bad));rpc('a9w-relevance-replay',questions[0],target,ok=False)
 rpc('a9w-relevance-replay',questions[1],out/'Q-00.json',ok=False)
 oversize=out/'OVERSIZE-RECEIPT.json';oversize.write_bytes(b' '*(3*1024*1024+1));rpc('a9w-relevance-replay',questions[0],oversize,ok=False)
 with copy.open('r+b')as f:
  b=f.read(1);f.seek(0);f.write(bytes([b[0]^1]))
 try:rpc('a9w-directory-status',ok=False)
 finally:
  with copy.open('r+b')as f:f.seek(0);f.write(b)
 copy.chmod(0o644)
 try:rpc('a9w-directory-status',ok=False)
 finally:copy.chmod(0o600)
 assert rpc('a9w-directory-status')==status
 assert digest(copy)==digest(directory) and inv(original.parent)==source_initial and inv(clone)==source_initial
 assert max_rss<=2*1024*1024,('prospective peak RSS target exceeded',max_rss)
 counts={}
 for x in receipts:counts[x['status']]=counts.get(x['status'],0)+1
 successful=[x for x in receipts if x.get('relevance')]
 summary={'schema':'idea-a9w-actual-anchor-diagnostic-smoke-v1','binary_sha256':digest(binary),'directory_sha256':digest(directory),'fixed_authored_denominator':8,
 'status_counts':counts,'exact_replays':8,'full_directory_status':iv,'independently_checked_known_class_complements':len(successful),
 'complete_omission_necessity_verified':sum(x.get('complete_omission_necessity_verified',False)for x in receipts),
 'all_path_union_counts':[x['relevance']['union_count']for x in successful],
 'all_body_path_checks':sum(x['independent_relevance']['body_path_checks']for x in successful),
 'all_omitted_body_path_pairs':sum(x['independent_relevance']['omitted_body_path_pairs']for x in successful),
 'all_selected_body_path_pairs':sum(x['independent_relevance']['selected_body_path_pairs']for x in successful),
 'all_weak_selected_body_path_pairs':sum(x['independent_relevance']['weak_selected_body_path_pairs']for x in successful),
 'rpc_calls':len(rows),'expected_refusals_passed':True,'graph_companion_files_unchanged':len(source_initial),'max_peak_rss_kib':max_rss,
 'human_test':False,'new_catalog_admitted':False,'syntax_candidate_admitted':False,'placement_closure_verified':False}
 (out/'RPC-RECORDS.json').write_bytes(canonical(rows));(out/'SUMMARY.json').write_bytes(canonical(summary));print(json.dumps(summary),flush=True)
if __name__=='__main__':main()
