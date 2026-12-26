#!/usr/bin/env python3
"""Independent audit of actual opaque acquisition receipts; no learner labels."""
import argparse,pathlib,json,hashlib,subprocess

def main():
 p=argparse.ArgumentParser();p.add_argument('binary');p.add_argument('db');p.add_argument('folder');a=p.parse_args();d=pathlib.Path(a.folder)
 j=[json.loads(x)for x in (d/'acquisition.jsonl').read_text().splitlines()];summary=json.loads((d/'acquisition-summary.json').read_text());assert hashlib.sha256((d/'acquisition.jsonl').read_bytes()).hexdigest()==summary['log_sha256']
 byid={};active={};last={};truths=0
 for row in j:
  q,r=row['request'],row['receipt'];id=q['id'];byid.setdefault(id,0)
  if q['op']=='procedural-next':last[id]=r['selection'];assert r['independent_selection_replay']
  elif q['op']=='procedural-observe':
   x=last[id]['experiment'];s=q['feedback'];w=x['world'];assert x['id']==s['experiment_id'] and w['complete_membership'] and s['source']['complete_world_attested'];assert s['source']['measurement_id']==f'a9x-teacher-{id}-{byid[id]:02d}'
   # Independent oracle written in terms of direct membership predicates,
   # not candidate ASTs or learner's behavior hashes.
   members=w['restrictor'];matched=[x for x in members if x in w['scope']]
   if id.endswith('q1'):expected=len(matched)==1
   elif id.endswith('q2'):expected=len(matched)>1
   elif id.endswith('q3'):expected=len(matched)>len([x for x in members if x not in w['scope']])
   else:raise AssertionError(id)
   assert s['truth'] is expected and r['independent_acquisition_replay'];byid[id]+=1;truths+=1
  elif q['op']=='procedural-activate':assert r['status']=='active' and r['active_policy']['finite_program_proof']['worlds_checked']==340;active[id]=r
 assert set(active)==set(byid)=={x['id']for x in summary['acquired']}
 checks=[]
 def rpc(req):
  z=subprocess.run([a.binary,a.db,'serve'],input=json.dumps(req)+'\n',text=True,capture_output=True,timeout=240);assert not z.returncode,z.stderr;r=json.loads(z.stdout.splitlines()[-1]);assert r['ok'],r;return r['result']
 for id,s in active.items():
  for n in range(5):
   world={'universe':['k0','k1','k2','k3'],'restrictor':['k0','k1','k2','k3'],'scope':[f'k{i}'for i in range(n)],'complete_membership':True}
   current=rpc({'op':'procedural-apply','id':id,'world':world});assert current['status']=='conditional_bounded_operational_prediction' and current['independent_operational_calculation_checked']
   expected=n==1 if id.endswith('q1')else n>1 if id.endswith('q2')else n>4-n
   assert current['answer'] is expected
   proof=rpc({'op':'procedural-verify','id':id,'world':world,'receipt':current});assert proof['verified'] and proof['answer'] is expected
   checks.append({'id':id,'world':world,'apply_receipt':current,'verify':proof})
 (d/'independent-audit-receipts.json').write_text(json.dumps(checks,sort_keys=True,separators=(',',':')))
 report={'schema':'a9x-acquisition-audit-v1','teacher_labels_checked':truths,'all_selected_experiment_ids_matched':True,'activation_program_proofs':len(active),'cold_apply_verify_checks':len(checks),'world_commitment':False,'human_semantics_acquired':False}
 (d/'independent-audit-summary.json').write_text(json.dumps(report,sort_keys=True));print(json.dumps(report))
if __name__=='__main__':main()
