#!/usr/bin/env python3
"""Real read-only R2 lattice/replay checks on five authored probes only."""
import argparse,copy,hashlib,json,pathlib,subprocess
P=pathlib.Path
ap=argparse.ArgumentParser();ap.add_argument('engine',type=P);ap.add_argument('db',type=P);ap.add_argument('out',type=P);a=ap.parse_args()
engine=a.engine.resolve();db=a.db.resolve();out=a.out.resolve();out.mkdir(parents=True,exist_ok=False)
probes=json.loads((P(__file__).parent/'exposed-authored-probes.json').read_text())['runtime_probes']
def canon(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False).encode()
def raw(x):return hashlib.sha256(x).hexdigest()
def sha(v):return raw(canon(v))
def filehash(p):return raw(p.read_bytes())
def save(name,v):(out/name).write_bytes(canon(v)+b'\n')
def idcheck(v,key,prefix):
 q=copy.deepcopy(v);got=q.pop(key);assert got==prefix+sha(q),(key,got)
def support(r):
 d=r['document_ids'];s=r['sentence_ids'];assert d and len(d)<=len(s)<=r['occurrences'] and d==sorted(set(d)) and s==sorted(set(s))
 assert all(len(x)==64 and all(c in '0123456789abcdef' for c in x) for x in d+s);return len(d)
def physical():return {f.relative_to(db.parent).as_posix():filehash(f) for f in db.parent.rglob('*') if f.is_file() and not f.name.endswith('.lock')}
def audit():return json.loads(subprocess.run([str(engine),str(db),'snapshot-audit'],capture_output=True,check=True).stdout)
def span(raw_text,a,b,s):assert 0<=a<b<=len(raw_text) and raw_text[a:b].decode()==s and not any(c.isspace() for c in s)
def check_lattice(v,text):
 assert v['schema']=='idea-a9r-raw-lexical-lattice-v1' and v['text_sha256']==raw(text.encode())
 assert not any(v[k] for k in ('classic_weights','human_semantics_acquired','world_commitment'));idcheck(v,'receipt_id','a9r-lattice-')
 if v['status']!='lexical_lattice_candidates':
  assert v['status'] in ('abstain_resource_limit','abstain_missing_lexical_prior','abstain_empty_input') and not v['tokens'] and v['diagnostics'];return
 r=text.encode();tokens=v['tokens'];assert tokens==sorted(tokens,key=lambda t:(t['start'],t['end']));assert len(tokens)==len({(t['start'],t['end']) for t in tokens})
 base=[t for t in tokens if t['orthographic']];cursor=0
 for t in base:assert t['start']>=cursor and all(c.isspace() for c in r[cursor:t['start']].decode());cursor=t['end']
 assert all(c.isspace() for c in r[cursor:].decode());assert v['source_artifact_sha256']
 ids=set()
 for t in tokens:
  span(r,t['start'],t['end'],t['text']);assert t['kind'] in ('word','punctuation','symbol','mixed')
  assert t['readings']==sorted(t['readings'],key=lambda x:x['id'])
  for x in t['readings']:
   idcheck(x,'id','a9r-read-');assert x['id'] not in ids;ids.add(x['id']);assert (x['start'],x['end'],x['surface'])==(t['start'],t['end'],t['text'])
   assert x['lemma_sha256']==raw(x['lemma'].encode());ev=x['evidence'];assert ev['source_artifact_sha256']==v['source_artifact_sha256']
   if x['provenance']=='derived_ewt_train_inflection_procedure':
    m=t['morphology'];p=m['receipt'];q=m['verification'];assert m['status']=='replayed_morphology_attempt' and p['status']=='derived_noun_plural_candidate_requires_attestation'
    assert q['status']=='verified_exact_derived_morphology_receipt' and q['deterministic_source_replay_verified'] and x['admitted'] and not x['source_attested_exact_form']
    assert len(p['candidates'])==1;c=p['candidates'][0];idcheck(c,'candidate_id','morphq-');idcheck(p,'receipt_id','morphq-receipt-')
    assert ev['morphology_receipt_id']==p['receipt_id'] and ev['morphology_candidate_id']==c['candidate_id'] and ev['morphology_candidate_sha256']==sha(c)
    assert all(x[k]==c['reading'][k] for k in ('lemma','upos','xpos','feats'))
   else:
    rec=ev['source_record'];assert ev['source_record_sha256']==sha(rec);docs=support(rec['support']);assert ev['document_count']==docs and x['admitted']==(docs>=2)
    assert all(x[k]==rec['reading'][k] for k in ('lemma','upos','xpos','feats'))
    if x['provenance']=='ewt_exact_observation':assert rec['form']==t['text'] and x['source_attested_exact_form']
    else:assert x['provenance']=='ewt_case_variant_observation' and rec['form']!=t['text'] and rec['form'].lower()==t['text'].lower() and not x['source_attested_exact_form']
  for w in t['wrappers']:
   idcheck(w,'id','a9r-wrapper-');assert (w['start'],w['end'],w['surface'])==(t['start'],t['end'],t['text'])
   assert w['source_artifact_sha256']==v['source_artifact_sha256'] and w['source_record_sha256']==sha(w['source_record']);docs=support(w['support']);assert w['reusable']==(docs>=2)
   assert w['admitted']==(w['reusable'] and w['exact_component_alignment']);cs=w['components'];assert len(cs)>=2
   for c in cs:assert c['lemma_sha256']==raw(c['reading']['lemma'].encode())
   if w['exact_component_alignment']:
    pos=t['start']
    for c in cs:
     p=c['span'];assert p['start']==pos;span(r,p['start'],p['end'],p['surface']);pos=p['end']
    assert pos==t['end']
   else:assert all(c['span'] is None for c in cs)
  if t['morphology']['status']=='replayed_morphology_attempt':
   m=t['morphology'];idcheck(m['receipt'],'receipt_id','morphq-receipt-');assert m['verification']['receipt_id']==m['receipt']['receipt_id']
  else:assert t['morphology']['status']=='not_attempted'
before=audit();phys=physical();save('before-audit.json',before);save('before-physical.json',phys)
rows=[]
with (out/'engine-stderr.log').open('wb') as err:
 proc=subprocess.Popen([str(engine),str(db),'serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=err)
 def rpc(op,ok=True,**kw):
  req={'op':op,**kw};proc.stdin.write(canon(req)+b'\n');proc.stdin.flush();line=proc.stdout.readline();assert line,(op,'no response');v=json.loads(line);assert v['ok'] is ok,(op,v);return v['result'] if ok else v['error']
 try:
  for i,t in enumerate(probes):
   p=rpc('a9r-lattice-propose',text=t);save(f'proposal-{i:02}.json',p);check_lattice(p,t)
   v=rpc('a9r-lattice-replay',text=t,receipt=p);save(f'replay-{i:02}.json',v)
   assert v['status']=='verified_exact_lexical_lattice_receipt' and v['receipt_id']==p['receipt_id'] and v['exact_source_replay_verified'] and not v['world_commitment']
   rows.append({'text':t,'status':p['status'],'receipt_id':p['receipt_id'],'edges':len(p['tokens']),'readings':sum(len(x['readings']) for x in p['tokens']),'admitted':sum(r['admitted'] for x in p['tokens'] for r in x['readings']),'derived':sum(r['provenance']=='derived_ewt_train_inflection_procedure' for x in p['tokens'] for r in x['readings']),'wrappers':sum(len(x['wrappers']) for x in p['tokens']),'replay_verified':True})
   # Prior A9q controls are already exposed: preserve the learned positive
   # and its observed verb veto whenever the complete lattice is returned.
   if p['status']=='lexical_lattice_candidates' and t=='cubes':
    ds=[r for x in p['tokens'] for r in x['readings'] if r['provenance']=='derived_ewt_train_inflection_procedure']
    assert len(ds)==1 and ds[0]['lemma']=='cube' and ds[0]['admitted'] and not ds[0]['source_attested_exact_form']
   if p['status']=='lexical_lattice_candidates' and t=='objects':
    rs=[r for x in p['tokens'] for r in x['readings']]
    assert any(r['source_attested_exact_form'] and r['upos']=='VERB' for r in rs) and not any(r['provenance']=='derived_ewt_train_inflection_procedure' for r in rs)
   print(json.dumps(rows[-1],ensure_ascii=False),flush=True)
   if i==len(probes)-1:
    bad=copy.deepcopy(p);bad['human_semantics_acquired']=True
    error=rpc('a9r-lattice-replay',ok=False,text=t,receipt=bad);assert 'A9r exact lexical lattice receipt mismatch' in error;save('tamper-rejected.json',{'text':t,'mutation':'human_semantics_acquired=true','error':error})
 finally:
  proc.stdin.close();proc.stdout.close();assert proc.wait()==0
after=audit();phys_after=physical();save('after-audit.json',after);save('after-physical.json',phys_after);assert before==after and phys==phys_after
summ={'scope':'Five authored mechanics controls, actual read-only registered source, no heldout or independent language accuracy','engine_sha256':filehash(engine),'rows':rows,'exact_replays_verified':len(rows),'tampered_receipt_refused':True,'graph_records':before['records'],'logical_sha256':before['logical_sha256'],'all_non_lock_files_unchanged':len(phys),'human_semantics_acquired':False,'world_commitment':False}
save('SUMMARY.json',summ);print(json.dumps(summ,ensure_ascii=False))
