#!/usr/bin/env python3
"""Private A9t/A9u operational comparison on a disposable v7p clone.
No new text/corpus. Exact A9s core retained; all warm hashes unchanged.
Timing descriptive by default; optional larger repeat counts do not constitute
the full preregistered performance/negative-control gate alone.
"""
import argparse,hashlib,json,pathlib,select,shutil,statistics,subprocess,time
P=pathlib.Path
def digest(p):
 h=hashlib.sha256()
 with p.open('rb') as f:
  for b in iter(lambda:f.read(1<<20),b''): h.update(b)
 return h.hexdigest()
def snapshot(root):
 return {str(p.relative_to(root)):(p.lstat().st_mode & 0o777,digest(p)if p.is_file()else None)for p in root.rglob('*')if not p.name.endswith('.idea.lock')}
def main():
 p=argparse.ArgumentParser();p.add_argument('old_binary',type=P);p.add_argument('new_binary',type=P);p.add_argument('source_db',type=P);p.add_argument('out',type=P);p.add_argument('--status-reps',type=int,default=3);p.add_argument('--proposal-reps',type=int,default=1);a=p.parse_args()
 assert 1<=a.status_reps<=20 and 1<=a.proposal_reps<=20
 a.out.mkdir(parents=True,exist_ok=False);clone=a.out/'disposable';shutil.copytree(a.source_db.parent,clone,ignore=shutil.ignore_patterns('*.idea.lock'));db=clone/a.source_db.name
 binaries={'A9t':a.old_binary.resolve(),'A9u':a.new_binary.resolve()}
 binary_sha={k:digest(v)for k,v in binaries.items()};assert binary_sha['A9t']!=binary_sha['A9u']
 protocol=P('Idea-app/a9r-application-staging/AUTHORED-ACTUAL-PROBE-PROTOCOL.json');assert digest(protocol)=='072c72a4dc633391af428570874ebe55d51386448e82b2c9dc254357d6ee4389'
 q=json.loads(protocol.read_bytes())['questions'][0];qsha=hashlib.sha256(q.encode()).hexdigest();before=snapshot(clone);rows=[];live=None;status=None;core=None
 def record(version,mode,op,phase,start,ans):
  elapsed=time.monotonic()-start;row={'version':version,'mode':mode,'op':op,'phase':phase,'seconds':elapsed,'ok':ans['ok']}
  rows.append(row);print(row,flush=True)
  (a.out/'TIMINGS.json').write_text(json.dumps(rows,indent=2))
  assert ans['ok'],ans.get('error');return ans['result']
 def cold(version,op,**kw):
  start=time.monotonic();z=subprocess.run([binaries[version],db,'serve'],input=json.dumps({'op':op,**kw})+'\n',text=True,capture_output=True,timeout=240)
  assert z.returncode==0 and len(z.stdout.splitlines())==1,(version,op,z.stderr[-500:])
  return record(version,'cold',op,'fresh_process',start,json.loads(z.stdout))
 def start(version):
  return subprocess.Popen([binaries[version],db,'a9t-serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=open(a.out/f'{version}-stderr.log','ab'),text=True,bufsize=1)
 def warm(version,op,phase='already_open_generation',**kw):
  start=time.monotonic();live.stdin.write(json.dumps({'op':op,**kw})+'\n');live.stdin.flush();assert select.select([live.stdout],[],[],240)[0],(version,op,'timeout');line=live.stdout.readline();assert line,(version,op,'no response')
  return record(version,'warm',op,phase,start,json.loads(line))
 def compare_status(st):
  nonlocal status
  assert [st[k]for k in ('full_body_count','full_witness_count','reusable_body_count','reusable_witness_count','nonadmitting_body_count')]==[43352,46558,233,673,43119]
  assert st['runtime_current_source_byte_hashes_verified'] and st['runtime_typed_index_integrity_verified'] and not st['full_source_witness_reaggregation_performed_this_load']
  if status is None:status=st
  else:assert st==status
 def compare_core(c):
  nonlocal core
  assert c['source_sha256']==qsha and not c['human_semantics_acquired'] and not c['world_commitment']
  if core is None:core=c
  else:assert c==core
 def serving(st):
  ev=st['serving_evidence'];assert ev['current_dependency_byte_hashes_verified_before_and_after'] and ev['current_source_byte_hashes_verified_this_request'] and not ev['typed_index_integrity_replayed_this_request'] and not ev['protected_immutability_claimed']
  assert not ev['world_commitment'] and not ev['human_semantics_acquired']
  return ev
 def close():
  live.stdin.close();assert live.wait(timeout=30)==0
 def order(i):return ('A9t','A9u')if i%2==0 else('A9u','A9t')
 try:
  # No two live Store processes except deliberate lock control in separate
  # smoke_warm.py. Old/new order alternates per repeat.
  for i in range(a.status_reps):
   for v in order(i):compare_status(cold(v,'a9s-catalog-status'))
  for i in range(a.proposal_reps):
   for v in order(i+1):
    r=cold(v,'a9s-compose-propose',text=q);compare_core(r)
    rr=cold(v,'a9s-compose-replay',text=q,receipt=r);assert rr['status']=='verified_exact_current_compositional_receipt' and rr['receipt_sha256']==r['receipt_sha256']
  # One persistent generation per binary. Warm sessions cannot interleave
  # on a single locked graph without destroying warm-state equivalence.
  # Reverse first binary order relative to cold status to reduce systematic
  # first-generation files/cache bias; no claim of isolated CPU.
  for v in ('A9u','A9t'):
   init=time.monotonic();live=start(v)
   st=warm(v,'a9t-catalog-status','startup_plus_first_request');rows[-1]['startup_inclusive_seconds']=time.monotonic()-init;compare_status(st['catalogue_generation_validation']);serving(st)
   for i in range(a.status_reps):
    st2=warm(v,'a9t-catalog-status');assert st2==st;serving(st2)
   for i in range(a.proposal_reps):
    r=warm(v,'a9t-warm-compose-propose',text=q);compare_core(r['core']);serving(r);assert r['serving_evidence']['generation_sha256']==st['serving_evidence']['generation_sha256']
    rr=warm(v,'a9t-warm-compose-replay',text=q,receipt=r);assert rr['status']=='verified_exact_current_generation_receipt';serving(rr)
   close();live=None
  assert snapshot(clone)==before,'private disposable clone changed'
  stats={}
  for r in rows:
   k=(r['version'],r['mode'],r['op'],r['phase']);stats.setdefault(k,[]).append(r['seconds'])
  aggregate={'|'.join(k):{'runs':len(v),'median_s':statistics.median(v),'min_s':min(v),'max_s':max(v)}for k,v in stats.items()}
  s={'schema':'idea-a9u-actual-sha-profile-comparison-v1','whole_performance_gate':False,'independent_human_test':False,
     'one_prior_authored_raw_question':True,'exact_cold_and_warm_core_equivalence_across_binaries':True,
     'current_double_hash_preserved':True,'unchanged_clone_byte_modes':True,'binary_sha256':binary_sha,
     'source_record_sha256':status['source_record_sha256'],'index_sha256':status['index_sha256'],
     'entry_set_sha256':status['entry_set_sha256'],'timings':rows,'aggregate':aggregate}
  (a.out/'SUMMARY.json').write_text(json.dumps(s,indent=2));print(json.dumps(s))
 finally:
  if live and live.poll() is None:live.kill();live.wait()
  (a.out/'TIMINGS.json').write_text(json.dumps(rows,indent=2))
if __name__=='__main__':main()
