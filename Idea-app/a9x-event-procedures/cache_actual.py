#!/usr/bin/env python3
import json,sys,pathlib,subprocess,hashlib,shutil
bin,db,out=map(pathlib.Path,sys.argv[1:]);copy=out/'cache-challenge';copy.mkdir(exist_ok=False);clone=copy/'idea.grafeo';shutil.copy2(db,clone)
p=subprocess.Popen([str(bin.resolve()),str(clone.resolve()),'serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
rows=[]
def rpc(req):
 p.stdin.write(json.dumps(req)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());rows.append({'request':req,'result':r});assert r['ok'],r;return r['result']
try:
 a=rpc({'op':'a9x-procedure-inventory'});b=rpc({'op':'a9x-procedure-inventory'});assert a['independent_program_proofs_replayed_this_request'] and not a['exact_unchanged_record_generation_cache_used'];assert b['exact_unchanged_record_generation_cache_used'] and not b['independent_program_proofs_replayed_this_request'];assert a['operators']==b['operators'] and a['dependency_record_generation_sha256']==b['dependency_record_generation_sha256']
 funcs=[lambda r,n:r==n,lambda r,n:n>0,lambda r,n:n==0,lambda r,n:n==1,lambda r,n:n>=2,lambda r,n:n>r-n]
 expected={tuple(f(r,n)for r in range(1,5)for n in range(r+1))for f in funcs};observed={tuple(x['table'])for x in a['operators']};assert expected<=observed;assert len(a['operators'])==len({v['id']for v in a['operators']});assert set(a['operators'][0])=={'id','evidence_id','table'}
 # Contradiction-free repeat of a known operational truth; even a new
 # same-truth challenge must stale the exact acquired q1 activation.
 w={'universe':['k0'],'restrictor':['k0'],'scope':[],'complete_membership':True}
 c=rpc({'op':'procedural-challenge','id':'a9x-inq-q1','feedback':{'world':w,'truth':False,'source':{'kind':'caller_attested','measurement_id':'a9x-cache-control-challenge','complete_world_attested':True},'supersedes':None}});assert c['status']!='active'
 after=rpc({'op':'a9x-procedure-inventory'});assert after['independent_program_proofs_replayed_this_request'] and not after['exact_unchanged_record_generation_cache_used'];assert after['dependency_record_generation_sha256']!=a['dependency_record_generation_sha256'];assert 'a9j:a9x-inq-q1' not in {v['id']for v in after['operators']};assert not ({v['evidence_id']for v in a['operators']}&{v['evidence_id']for v in after['operators']})
 cold=hashlib.sha256(db.read_bytes()).hexdigest();assert cold=='44ee5e3e385438999b64e987b4e8c495bb3ef21aa4cf95fbdf7946b8c61ce669'
 result={'schema':'a9x-actual-operator-cache-control-v1','operators':len(a['operators']),'distinct_tables':len(observed),'complete_pilot_six_behaviors':True,'exact_unchanged_hit':True,'same_truth_challenge_forced_new_generation_replay':True,'all_surviving_evidence_ids_changed':True,'original_unchanged':True,'new_world_truth_claimed':False}
 (out/'cache-actual-receipts.json').write_text(json.dumps(rows,sort_keys=True,separators=(',',':')));(out/'cache-actual-summary.json').write_text(json.dumps(result,sort_keys=True));print(json.dumps(result))
finally:
 p.stdin.close();p.wait(timeout=60)
