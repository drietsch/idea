#!/usr/bin/env python3
"""Independent authored finite set teacher; no AST/target given to learner.
Existing inventory supplies all/some/none, missing opaque candidates X1..X3.
"""
import argparse,json,subprocess,pathlib,hashlib,time

def main():
 p=argparse.ArgumentParser();p.add_argument('binary');p.add_argument('db');p.add_argument('out');a=p.parse_args();out=pathlib.Path(a.out);out.mkdir(parents=True,exist_ok=True)
 log=out/'acquisition.jsonl';f=log.open('w')
 def rpc(op,req):
  inp={'op':op,**req};r=subprocess.run([a.binary,a.db,'serve'],input=json.dumps(inp)+'\n',text=True,capture_output=True,timeout=240)
  if r.returncode:raise RuntimeError(r.stderr)
  res=json.loads(r.stdout.splitlines()[-1]); assert res['ok'],res
  f.write(json.dumps({'request':inp,'receipt':res['result']},sort_keys=True,separators=(',',':'))+'\n');f.flush();return res['result']
 spec={'schema':'idea-a9j-procedural-spec-v1','closed_grammar_domain_attested':True,'operational_domain':'finite_complete_set_world_1_to_4_v1','grammar_version':'a9j-complete-two-literal-set-grammar-v1'}
 # Opaque identifiers, assignment is only inside this separate teacher.
 teachers={'a9x-inq-q1':lambda n,r:n==1,'a9x-inq-q2':lambda n,r:n>=2,'a9x-inq-q3':lambda n,r:2*n>r}
 results=[]
 for id,truth in teachers.items():
  s=rpc('procedural-start',{'id':id,'spec':{**spec,'operator_symbol':id}})
  for i in range(64):
   nxt=rpc('procedural-next',{'id':id});sel=nxt['selection']
   if sel is None:break
   exp=sel['experiment'];w=exp['world'];assert w['complete_membership'];r=set(w['restrictor']);n=len(r & set(w['scope']))
   source={'kind':'caller_attested','measurement_id':f'a9x-teacher-{id}-{i:02d}','complete_world_attested':True}
   # Teacher labels from independent counts of the learner-selected world.
   s=rpc('procedural-observe',{'id':id,'feedback':{'experiment_id':exp['id'],'truth':truth(n,len(r)),'source':source}})
  s=rpc('procedural-activate',{'id':id});assert s['status']=='active',s
  results.append({'id':id,'events':s['event_count'],'behavior_id':s['active_policy']['candidate']['behavior_id'],'history_sha256':s['history_sha256'],'policy_version':s['active_policy']['version']})
  print('activated',id,s['event_count'],flush=True)
 f.close();summary={'schema':'idea-a9x-opaque-teacher-acquisition-v1','acquired':results,'log_sha256':hashlib.sha256(log.read_bytes()).hexdigest(),'teacher_source_sha256':hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest(),'world_commitment':False,'human_semantics_acquired':False};(out/'acquisition-summary.json').write_text(json.dumps(summary,sort_keys=True));print(json.dumps(summary))
if __name__=='__main__':main()
