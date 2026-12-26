#!/usr/bin/env python3
"""Private exact prior exposed authored smoke, not a full timing gate."""
import argparse, hashlib, json, os, pathlib, select, shutil, subprocess, time
P=pathlib.Path

def digest(p):
 h=hashlib.sha256()
 with p.open('rb') as f:
  for b in iter(lambda:f.read(1<<20),b''): h.update(b)
 return h.hexdigest()
def snapshot(root):
 return {str(p.relative_to(root)):(p.lstat().st_mode & 0o777,digest(p)if p.is_file()else None)for p in root.rglob('*')if not p.name.endswith('.idea.lock')}
def main():
 p=argparse.ArgumentParser();p.add_argument('binary',type=P);p.add_argument('source_db',type=P);p.add_argument('out',type=P);p.add_argument('--skip-cold',action='store_true');a=p.parse_args()
 a.out.mkdir(parents=True,exist_ok=False); dbdir=a.out/'disposable';shutil.copytree(a.source_db.parent,dbdir,ignore=shutil.ignore_patterns('*.idea.lock'));db=dbdir/a.source_db.name
 binary=a.binary.resolve();protocol=P('Idea-app/a9r-application-staging/AUTHORED-ACTUAL-PROBE-PROTOCOL.json');assert digest(protocol)=='072c72a4dc633391af428570874ebe55d51386448e82b2c9dc254357d6ee4389';text=json.loads(protocol.read_bytes())['questions'][0]
 before=snapshot(dbdir); rows=[];live=None
 def cold(op,**kw):
  st=time.monotonic();z=subprocess.run([binary,db,'serve'],input=json.dumps({'op':op,**kw})+'\n',text=True,capture_output=True,timeout=240);elapsed=time.monotonic()-st;assert z.returncode==0 and len(z.stdout.splitlines())==1;ans=json.loads(z.stdout);rows.append({'mode':'cold','op':op,'seconds':elapsed,'ok':ans['ok']});assert ans['ok'];return ans['result']
 def start():
  return subprocess.Popen([binary,db,'a9t-serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=open(a.out/'stderr.log','ab'),text=True,bufsize=1)
 def warm(op,ok=True,**kw):
  st=time.monotonic();live.stdin.write(json.dumps({'op':op,**kw})+'\n');live.stdin.flush();assert select.select([live.stdout],[],[],240)[0],f'timeout: {op}';line=live.stdout.readline();assert line,f'no response: {op}';ans=json.loads(line);elapsed=time.monotonic()-st;rows.append({'mode':'warm','op':op,'seconds':elapsed,'ok':ans['ok']});assert ans['ok']==ok,ans.get('error');return ans.get('result')
 def close():
  live.stdin.close();assert live.wait(timeout=30)==0
 try:
  if not a.skip_cold:
   old=cold('a9s-catalog-status');prior=cold('a9s-compose-propose',text=text);cold('a9s-compose-replay',text=text,receipt=prior)
  live=start();st=warm('a9t-catalog-status');rows[-1]['phase']='startup_plus_first_request';st2=warm('a9t-catalog-status');assert st2==st;rows[-1]['phase']='already_open_generation';ev=st['serving_evidence'];assert ev['current_dependency_byte_hashes_verified_before_and_after'] and not ev['typed_index_integrity_replayed_this_request'];assert st['catalogue_generation_validation']['full_body_count']==43352
  # Separate persistent process refuses concurrent ordinary access.
  z=subprocess.run([binary,db,'serve'],input='{"op":"inspect"}\n',text=True,capture_output=True,timeout=20);assert json.loads(z.stdout)['ok']==False
  r=warm('a9t-warm-compose-propose',text=text);assert not r['human_semantics_acquired'];assert r['core']['source_sha256']==hashlib.sha256(text.encode()).hexdigest()
  if not a.skip_cold:assert r['core']==prior
  x=warm('a9t-warm-compose-replay',text=text,receipt=r);assert x['status']=='verified_exact_current_generation_receipt';bad=dict(r);bad['receipt_sha256']='0'*64;warm('a9t-warm-compose-replay',ok=False,text=text,receipt=bad)
  close();live=None;assert snapshot(dbdir)==before
  live=start();warm('a9t-catalog-status');warm('a9t-warm-compose-replay',ok=False,text=text,receipt=r)
  f=dbdir/(db.name+'.a9r-fragments-private')/'PRIVATE-REUSABLE-REVIEW.json';meta=f.stat();original=f.read_bytes();f.write_bytes(bytes([original[0]^1])+original[1:]);os.utime(f,ns=(meta.st_atime_ns,meta.st_mtime_ns));warm('a9t-catalog-status',ok=False);f.write_bytes(original);os.utime(f,ns=(meta.st_atime_ns,meta.st_mtime_ns));warm('a9t-catalog-status',ok=False);close();live=None;assert snapshot(dbdir)==before
  result={'schema':'idea-a9t-warm-authored-smoke-v1','whole_performance_gate':False,'independent_human_test':False,'core_exact_cold_comparison':not a.skip_cold,'one_prior_authored_query':True,'exact_warm_replay':True,'busy_refused':True,'tampered_receipt_refused':True,'old_generation_refused':True,'same_length_source_tamper_refused':True,'sticky_invalidation_after_restore':True,'unchanged_clone_byte_modes':True,'timings':rows};(a.out/'SUMMARY.json').write_text(json.dumps(result,indent=2));print(json.dumps(result))
 finally:
  if live and live.poll() is None:live.kill();live.wait()
  (a.out/'TIMINGS.json').write_text(json.dumps(rows,indent=2))
if __name__=='__main__':main()
