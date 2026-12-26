#!/usr/bin/env python3
"""Actual new A9s class-lattice authored regression; no new corpus/gold."""
import argparse,copy,hashlib,json,pathlib,subprocess
P=pathlib.Path
ap=argparse.ArgumentParser();ap.add_argument('engine',type=P);ap.add_argument('db',type=P);ap.add_argument('out',type=P);a=ap.parse_args()
engine=a.engine.resolve();db=a.db.resolve();out=a.out.resolve();out.mkdir(parents=True,exist_ok=False)
fixture=json.loads((P(__file__).parent/'runtime-probes.json').read_text());probes=fixture['probes']
def canon(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False).encode()
def raw(x):return hashlib.sha256(x).hexdigest()
def sha(v):return raw(canon(v))
def filehash(p):return raw(p.read_bytes())
def save(name,v):(out/name).write_bytes(canon(v)+b'\n')
def idcheck(v,key,prefix):
 c=copy.deepcopy(v);got=c.pop(key);assert got==prefix+sha(c),(key,got)
def physical():return {f.relative_to(db.parent).as_posix():filehash(f) for f in db.parent.rglob('*') if f.is_file() and not f.name.endswith('.lock')}
def audit():return json.loads(subprocess.run([str(engine),str(db),'snapshot-audit'],capture_output=True,check=True).stdout)
KEY=('start','end','surface','lemma','lemma_sha256','upos','xpos','feats')
def key(v):return {k:v[k] for k in KEY}
def verify(text,p):
 if p['status']=='abstain_lexical_class_lattice_receipt_limit':
  idcheck(p,'receipt_id','a9s-transport-refusal-');assert not p['complete_lattice_returned'] and not p['classes_pruned'] and not p['source_members_pruned'];return None
 assert p['schema']=='idea-a9s-class-lattice-v1';idcheck(p,'receipt_id','a9s-lattice-');assert p['text_sha256']==raw(text.encode())
 assert all(not p[k] for k in ('classic_weights','human_semantics_acquired','world_commitment','semantic_equivalence_claimed','sense_resolved'))
 src=p['source_lattice'];idcheck(src,'receipt_id','a9r-lattice-');assert src['receipt_id']==p['source_lattice_receipt_id'] and sha(src)==p['source_lattice_sha256'] and src['source_artifact_sha256']==p['source_artifact_sha256'] and src['text_sha256']==p['text_sha256']
 complete=src['status']=='lexical_lattice_candidates';assert p['source_lattice_complete']==complete
 replay=p['source_replay'];assert replay=={'status':'verified_exact_lexical_lattice_receipt','receipt_id':src['receipt_id'],'text_sha256':src['text_sha256'],'source_artifact_sha256':src['source_artifact_sha256'],'exact_source_replay_verified':True,'complete_lattice':complete,'world_commitment':False,'human_semantics_acquired':False}
 assert p['status']==('lexical_class_lattice_candidates' if complete else 'abstain_source_lexical_lattice')
 assert len(src['tokens'])==len(p['tokens']);assert p['fixed_class_cap']==8
 if not complete:assert not src['tokens'] and not p['fixed_class_cap_satisfied']
 rb=text.encode();cursor=0;tot=[0]*6;checks=0;max_classes=0;diagnostics=copy.deepcopy(src['diagnostics']);span_rows=[]
 for st,qt in zip(src['tokens'],p['tokens']):
  assert all(qt[k]==st[k] for k in ('start','end','text','kind','orthographic'))
  start,end=st['start'],st['end'];assert rb[start:end].decode()==st['text'] and not any(c.isspace() for c in st['text'])
  if st['orthographic']:assert start>=cursor and all(c.isspace() for c in rb[cursor:start].decode());cursor=end
  assert qt['morphology_receipt_sha256']==sha(st['morphology'])
  members={};groups={}
  for r in st['readings']:
   idcheck(r,'id','a9r-read-');assert r['id'] not in members and (r['start'],r['end'],r['surface'])==(start,end,st['text']) and r['lemma_sha256']==raw(r['lemma'].encode());members[r['id']]=r;groups.setdefault(canon(key(r)),[]).append(r)
  assert len(qt['classes'])==len(groups);assert qt['classes']==sorted(qt['classes'],key=lambda x:x['class_id']);owners={}
  for c in qt['classes']:
   k=key(c);assert c['class_id']=='a9s-class-'+sha(k);orig=groups[canon(k)];m=sorted(x['id'] for x in orig);ad=sorted(x['id'] for x in orig if x['admitted']);assert c['member_ids']==m and c['admitted_member_ids']==ad and c['admitted']==bool(ad)
   for mid in m:assert mid not in owners;owners[mid]=c['class_id'];assert key(members[mid])==k
  assert set(owners)==set(members)
  arr=list(members.values());
  for i,x in enumerate(arr):
   for y in arr[i+1:]:checks+=1;assert (owners[x['id']]==owners[y['id']])==(key(x)==key(y))
  assert len(qt['wrappers'])==len(st['wrappers']);rw=0
  for w,wr in zip(st['wrappers'],qt['wrappers']):
   idcheck(w,'id','a9r-wrapper-');assert wr=={k:w[k] for k in ('id','reusable','admitted','exact_component_alignment')};rw+=w['reusable']
  n=len(st['readings']);k=len(qt['classes']);am=sum(r['admitted'] for r in st['readings']);ak=sum(c['admitted'] for c in qt['classes']);max_classes=max(max_classes,k)
  for i,v in enumerate((n,k,am,ak,rw,len(st['wrappers'])-rw)):tot[i]+=v
  if n!=k or k>8:diagnostics.append({'reason':'exact_syntax_class_partition','start':start,'end':end,'provenance_member_count':n,'syntax_class_count':k,'fixed_class_cap':8,'fixed_class_cap_satisfied':k<=8,'all_original_members_preserved':True})
  span_rows.append({'surface':st['text'],'provenance_members':n,'syntax_classes':k,'admitted_members':am,'admitted_classes':ak,'reusable_wrappers':rw,'weak_wrappers':len(st['wrappers'])-rw})
 if complete:assert all(c.isspace() for c in rb[cursor:].decode())
 assert p['diagnostics']==diagnostics
 assert [p[k] for k in ('provenance_member_count','syntax_class_count','admitted_member_count','admitted_class_count','reusable_wrapper_count','weak_wrapper_count')]==tot
 assert p['fixed_class_cap_satisfied']==(complete and max_classes<=8)
 if text in fixture['prior_authored_counts'] and complete:
  assert len(span_rows)==1
  assert {k:span_rows[0][k] for k in fixture['prior_authored_counts'][text]}==fixture['prior_authored_counts'][text]
 if text=='cubes' and complete:
  assert len(src['tokens'])==1 and len(p['tokens'][0]['classes'])==1
  assert p['tokens'][0]['classes'][0]['lemma']=='cube' and p['tokens'][0]['classes'][0]['admitted']
  assert src['tokens'][0]['readings'][0]['provenance']=='derived_ewt_train_inflection_procedure' and not src['tokens'][0]['readings'][0]['source_attested_exact_form']
 if text=="won't." and complete:assert tot[4]>0 and any(t['wrappers'] for t in p['tokens'])
 return {'span_rows':span_rows,'pairwise_equivalence_checks':checks,'fixed_class_cap_satisfied':p['fixed_class_cap_satisfied'],'provenance_member_count':tot[0],'syntax_class_count':tot[1],'admitted_member_count':tot[2],'admitted_class_count':tot[3]}
before=audit();phys=physical();save('before-audit.json',before);save('before-physical.json',phys);rows=[]
with (out/'engine-stderr.log').open('wb') as err:
 proc=subprocess.Popen([str(engine),str(db),'serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=err)
 def rpc(op,ok=True,**kw):
  proc.stdin.write(canon({'op':op,**kw})+b'\n');proc.stdin.flush();line=proc.stdout.readline();assert line,(op,'no response');v=json.loads(line);assert v['ok'] is ok,(op,v);return v['result'] if ok else v['error']
 try:
  for i,text in enumerate(probes):
   p=rpc('a9s-lattice-propose',text=text);save(f'proposal-{i:02}.json',p);m=verify(text,p)
   r=rpc('a9s-lattice-replay',text=text,receipt=p);save(f'replay-{i:02}.json',r)
   expected='verified_exact_lexical_class_lattice_transport_refusal' if m is None else 'verified_exact_lexical_class_lattice_receipt';assert r['status']==expected and r['receipt_id']==p['receipt_id'] and r['exact_current_source_replay_verified'] and not r['world_commitment']
   row={'text':text,'status':p['status'],'receipt_id':p['receipt_id'],'partition':m,'exact_replay_verified':True};rows.append(row);print(json.dumps(row,ensure_ascii=False),flush=True)
   if i==len(probes)-1:
    bad=copy.deepcopy(p);bad['human_semantics_acquired']=True;error=rpc('a9s-lattice-replay',ok=False,text=text,receipt=bad);assert 'A9s exact lexical' in error;save('tamper-rejected.json',{'text':text,'mutation':'human_semantics_acquired=true','error':error})
 finally:
  proc.stdin.close();proc.stdout.close();assert proc.wait()==0
after=audit();phys_after=physical();save('after-audit.json',after);save('after-physical.json',phys_after);assert before==after and phys==phys_after
summ={'scope':'Five previously exposed authored development lexical quotient regression controls; not independent English understanding','engine_sha256':filehash(engine),'rows':rows,'exact_replays_verified':len(rows),'tampered_receipt_refused':True,'graph_records':before['records'],'logical_sha256':before['logical_sha256'],'all_non_lock_files_unchanged':len(phys),'human_semantics_acquired':False,'world_commitment':False};save('SUMMARY.json',summ);print(json.dumps(summ,ensure_ascii=False))
