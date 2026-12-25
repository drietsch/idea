#!/usr/bin/env python3
"""Conservative review of the newly generated public v7g records only.
Emits aggregate counts, verifies controlled simulator receipts, never prints
raw evidence, and requires exact authored text/namespace allowlists.
"""
import argparse,collections,hashlib,json,pathlib,re
from build_public_v7g import (REPORT,PLAN,LEDGER,B0,B1,CROSS,OTHER,UNSUPPORTED,OLD,NEW,LIGHT,HEAVY,LABEL,TARGET,DOC,PUBLIC_POLICY,REPORT_MATRIX,REPORT_EMBEDDED,PLAN_MATRIX,PLAN_EMBEDDED,SAME_ATTESTATION,DISTINCT_ATTESTATION,CONTEXT_ATTESTATION,CORRECTION_ATTESTATION,canonical)
PATTERNS={k:re.compile(v) for k,v in {
 'email':r'(?i)\b[A-Z0-9._%+\-]+@[A-Z0-9.\-]+\.[A-Z]{2,}\b',
 'url':r'(?i)\b(?:https?://|ftp://|www\.)\S+',
 'domain':r'(?i)\b[a-z0-9\-]+\.(?:com|org|edu|gov|info|biz)\b|\b(?:[a-z0-9\-]+\.)+[a-z0-9\-]+\.(?:net|uk|de|at|io|us|ca|au)\b',
 'phone_like':r'(?<!\w)(?:\+?\d[\s().\-]*){7,15}(?!\w)',
 'ssn_like':r'\b\d{3}-\d{2}-\d{4}\b',
 'ip_like':r'\b(?:\d{1,3}\.){3}\d{1,3}\b',
 'street_address':r'(?i)\b\d{1,6}\s+[\w\-]+(?:\s+[\w\-]+){0,3}\s+(?:road|avenue|street|lane|drive|boulevard|court|place|way)\b',
 'private_path':r'(?:[A-Za-z]:\\|/(?:home|Users|var|etc|tmp|mnt)/)[^\s]+'
}.items()}
WORLDS={OLD:(2,'amber'),NEW:(4,'blue'),CROSS:(2,'blue'),OTHER:(4,'amber'),UNSUPPORTED:(3,'amber')}
SENTENCES={REPORT_MATRIX,REPORT_EMBEDDED,PLAN_MATRIX,PLAN_EMBEDDED}
ATTESTATIONS={SAME_ATTESTATION,DISTINCT_ATTESTATION,CONTEXT_ATTESTATION,'caller_attested_closed_operational_domain','caller_attested_controlled_measurement'}
PURPOSES={'seed-learning','boundary-seed','intervention','applicability','applicability-receipt-correction','boundary-receipt-correction'}

def walk(o,path):
 if isinstance(o,dict):
  for k,v in o.items():yield from walk(v,path+'/'+k)
 elif isinstance(o,list):
  for i,v in enumerate(o):yield from walk(v,path+'/'+str(i))
 elif isinstance(o,str):yield path,o

def verify_payload(text):
 obj=json.loads(text);assert canonical(obj)==text
 assert obj['schema']=='authored-lift-trace-v1' and obj['world'] in WORLDS and obj['load']==WORLDS[obj['world']][0] and obj['drive'] in range(8) and obj['purpose'] in PURPOSES
 h=v=0;trace=[];reached=False
 for _ in range(3):
  v+=obj['drive']-obj['load'];n=h+v
  if n<=0:h=v=0
  elif n>=6:h=6;v=0;reached=True
  else:h=n
  trace.append({'height':h,'velocity':v})
 assert trace==obj['trace'] and reached==obj['measured']==obj['reported']
 assert obj['synthetic_correction']==obj['purpose'].endswith('correction')
 return obj

def review(p):
 records=json.loads(p.read_text());counts=collections.Counter();risks=collections.Counter();reviewed=collections.Counter();source_text=set();artifacts=0;features=0;scopes=0;references=0;worlds=0
 for key,r in records.items():
  kind=r['kind'];v=r['value']
  if kind=='IdeaRawScopeOperatorBinding':
   scopes+=1;assert key in [f'a7h-raw-scope:{REPORT}',f'a7h-raw-scope:{PLAN}'] and v['policy_id']==PUBLIC_POLICY and v['world_commitment'] is False
   for o in v['spec']['observations']:assert o['sentence'] in SENTENCES and o['source']=='caller_attested_controlled_measurement'
  if kind=='IdeaRoleReferenceObservation':
   references+=1;assert v['document']==DOC and v['feedback']['attestation'] in (SAME_ATTESTATION,DISTINCT_ATTESTATION) and v['source_kind']=='caller_attested_local_reference' and v['world_commitment'] is False
  if kind=='IdeaWorld':worlds+=1;assert key.removeprefix('world:') in WORLDS
  if kind=='IdeaEvidenceArtifact':
   artifacts+=1;verify_payload(v['payload']);assert hashlib.sha256(v['payload'].encode()).hexdigest()==v['digest']
  if kind=='IdeaEvidenceLedger':assert key==f'evidence:{LEDGER}'
  for path,value in walk(r,key):
   counts['string_fields']+=1;field=path.rsplit('/',1)[1]
   if field in ('sentence','input','text','source_sentence'):
    source_text.add(value);assert value in SENTENCES,'unexpected new passage text'
   if field=='attestation':
    if value.startswith('{'):
     obj=json.loads(value);assert obj['schema']=='context-boundary-features-v1' and obj['features'] in [dict(load=x,marker=y) for x,y in WORLDS.values()];features+=1
    else:assert value in ATTESTATIONS,'unexpected attestation text'
   if field=='payload' and kind=='IdeaEvidenceArtifact':continue
   if field=='reason' and 'correction' in value.lower():assert value==CORRECTION_ATTESTATION
   assert not any(ord(c)<32 and c not in '\n\r\t' for c in value),'unexpected control character'
   # Structured source IDs and SHA-256s are not contact numbers.
   structural=bool(re.fullmatch(r'[0-9a-f]{64}',value) or re.fullmatch(r'artifact-[0-9a-f]{64}',value) or (value.startswith(('evidence:public-v7g-','role-reference:public-v7f-authored-role-demo:','negation-scope:public-v7f-controlled-scope:','concept-program:ctx-','concept-context:activation:ctx-','concept-implication:')) and all(c.isalnum() or c in '-:_' for c in value)))
   for k,pat in PATTERNS.items():
    if pat.search(value):
     if k=='phone_like' and structural:reviewed['generated_sequence_or_digest_id']+=1
     else:risks[k]+=1
   if len(value.encode())>500:reviewed['long_nonartifact_field']+=1
 assert scopes==2 and references==4 and worlds==5 and len(source_text)==4
 assert not risks,f'unreviewed risk matches {dict(risks)}'
 return {'new_records':len(records),'string_fields':counts['string_fields'],'scope_bindings':scopes,'authored_local_reference_attestations':references,'controlled_worlds':worlds,'verified_simulator_artifacts':artifacts,'verified_feature_packets':features,'authored_scope_text_values':len(source_text),'reviewed_false_positives':dict(reviewed),'unreviewed_risk_matches':dict(risks),'private_ledger_copied':False,'general_anonymization_guaranteed':False}
if __name__=='__main__':
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('records',type=pathlib.Path);a=p.parse_args();print(json.dumps(review(a.records),indent=2))
