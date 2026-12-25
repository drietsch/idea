#!/usr/bin/env python3
"""Read-only actual EWT/WordNet morphology diagnostic; no human meaning claims."""
import argparse,hashlib,json,pathlib,subprocess
P=pathlib.Path; canon=lambda x:json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False).encode();sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
def run(b,db,o):
 b=str(b.resolve());db=db.resolve();o.mkdir(exist_ok=False,parents=True);i=0
 def call(op,**kw):
  nonlocal i;i+=1;p=o/f'{i:02}-{op}.json';req={'op':op,**kw};p.with_suffix('.request.json').write_bytes(canon(req));r=subprocess.run([b,str(db),'serve'],input=canon(req)+b'\n',capture_output=True,timeout=120);assert r.returncode==0 and len(r.stdout.splitlines())==1;d=json.loads(r.stdout);p.write_bytes(canon(d));assert d['ok'],d.get('error');return d['result']
 def files():return {str(p.relative_to(db.parent)):sha(p)for p in db.parent.rglob('*')if p.is_file()and not p.name.endswith('.idea.lock')}
 before=files();results=[];catalog=call('a9q-morphology-catalog');assert catalog['status']=='learned_morphology_catalog' and catalog['human_semantics_acquired']==False and catalog['world_commitment']==False; audit=json.load(open('Idea-app/a9q-morphology-audit/private-result/AGGREGATE.json'))['audit']; actual=catalog['catalog_receipt']; scalar=[k for k,v in audit.items() if isinstance(v,int)];assert all(actual.get(k)==audit[k] for k in scalar),[(k,actual.get(k),audit[k])for k in scalar if actual.get(k)!=audit[k]];assert all(actual['development_diagnostic'].get(k)==v for k,v in audit['development_diagnostic'].items()),(actual['development_diagnostic'],audit['development_diagnostic'])
 for w in ['cubes','spheres','cylinders','objects','circles','a9qzzunattestedform']:
  a=call('a9q-morphology-propose',surface=w);v=call('a9q-morphology-verify',surface=w,receipt=a);assert v['status'] in ('verified_exact_derived_morphology_receipt','verified_exact_morphology_refusal','verified_exact_morphology_receipt');assert a.get('human_semantics_acquired',False)==False and a.get('world_commitment',False)==False
  results.append({'surface':w,'status':a['status'],'candidate_count':len(a.get('candidates',[])),'replay_status':v['status']})
 assert files()==before;res={'classification':'read-only authored target-form probes against prior-exposed EWT/WordNet; not independent lexical evaluation','results':results,'catalog_receipt_id':catalog['receipt_id'],'independent_python_aggregate_counters_match':True,'held_lemma_development_diagnostic':audit['development_diagnostic'],'graph_physical_unchanged':True,'human_semantics_acquired':False,'labels_seen':False};(o/'SUMMARY.json').write_bytes(canon(res));print(json.dumps(res))
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('binary',type=P);p.add_argument('db',type=P);p.add_argument('out',type=P);a=p.parse_args();run(a.binary,a.db,a.out)
