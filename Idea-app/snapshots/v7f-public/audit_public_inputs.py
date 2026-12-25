#!/usr/bin/env python3
"""Conservative public-input audit. Emits counts only, never raw metadata text.
Reviewed exceptions are numeric external class lists, an exact long generic
lexical definition, and synthetic controlled observation sequence numbers.
This is not a general anonymization guarantee; provenance review is separate.
"""
import argparse,collections,hashlib,json,pathlib,re
METADATA='bb541d530bf1caccc8f996ab21668b7232b9a85b74a8497bb08e560368aec2f7'
LONG_GENERIC_NAME='ab04ac5c169d076bece944ea3b448b3837e27b7ee10ba435861f69b596171684'
DEMO=['Mávren arrived.','Mávren followed Tolvi.','Mávren was surrounded by Tolvi.']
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
STRUCTURAL={'sha256','path','roleset_id','id','n','function_tag','ordinal','pos','version','resource','source_element','mapping_status','class','vncls','verbnet','framenet','vntheta','role'}
def hashes(b):return hashlib.sha256(b).hexdigest()
def walk(o,path):
 if isinstance(o,dict):
  for k,v in o.items():yield from walk(v,path+'/'+k)
 elif isinstance(o,list):
  for i,v in enumerate(o):yield from walk(v,path+'/'+str(i))
 elif isinstance(o,str):yield path,o
def keys(o,path):
 if isinstance(o,dict):
  for k,v in o.items():yield path+'/'+k,k;yield from keys(v,path+'/'+k)
 elif isinstance(o,list):
  for i,v in enumerate(o):yield from keys(v,path+'/'+str(i))
def metadata_audit(p):
 raw=p.read_bytes();assert hashes(raw)==METADATA;m=json.loads(raw);counts=collections.Counter();risks=collections.Counter();reviewed=collections.Counter();maxlen=0
 forbidden=[x for x,k in keys(m['rolesets'],'rolesets') if k.lower() in ('example','examples','text','note','sentence','source_sentence','annotation','corpus_rows')];assert not forbidden
 for path,value in walk(m['rolesets'],'rolesets'):
  counts['string_fields']+=1;field=path.rsplit('/',1)[1]
  if field in STRUCTURAL:
   counts['structural_string_fields']+=1
   if field=='sha256':assert re.fullmatch(r'[0-9a-f]{64}',value);continue
   if field=='path':assert re.fullmatch(r'frames/[^/]+\.xml',value);value=value[7:-4]
  else:
   counts['content_string_fields']+=1;maxlen=max(maxlen,len(value.encode()))
   if len(value.encode())>250:
    assert field=='name' and hashes(value.encode())==LONG_GENERIC_NAME,'unexpected long metadata text';reviewed['repeated_generic_lexical_definition']+=1
  assert not any(ord(c)<32 and c not in '\n\r\t' for c in value),'unexpected control character'
  for k,p in PATTERNS.items():
   if p.search(value):
    if k=='phone_like' and field=='verbnet' and re.fullmatch(r'[0-9.\- ]+',value):reviewed['numeric_verbnet_class_list']+=1
    else:risks[k]+=1
 assert not risks,f'unreviewed metadata risk categories: {dict(risks)}'
 return {'artifact_sha256':METADATA,'role_frame_documents':len(m['documents']),'rolesets':len(m['rolesets']),**counts,'max_content_utf8_bytes':maxlen,'forbidden_example_like_keys':0,'reviewed_false_positives':dict(reviewed),'unreviewed_risk_matches':dict(risks)}
def record_audit(p):
 m=json.loads(p.read_text());counts=collections.Counter();risks=collections.Counter();reviewed=collections.Counter();source_text=set()
 assert len(m)==30
 for key,r in m.items():
  assert key.startswith(('role-document:public-v7f-authored-role-demo','negation-scope:public-v7f-controlled-scope','source:propbank-frames-v3.1-metadata-a7f'))
  for path,value in walk(r,key):
   counts['string_fields']+=1
   if path.rsplit('/',1)[1] in ('input','text','sentence','context','source_sentence'):source_text.add(value)
   assert len(value.encode())<=250,'unexpected long new record text'
   for k,p in PATTERNS.items():
    if p.search(value):
     if k=='phone_like' and re.fullmatch(r'negation-scope:public-v7f-controlled-scope:obs:\d{8}',value):reviewed['controlled_scope_sequence_number']+=1
     else:risks[k]+=1
 assert source_text==set(DEMO+['\n'.join(DEMO)]),'unexpected passage/input text';assert not risks,f'unreviewed record risk categories: {dict(risks)}'
 return {'new_records':len(m),**counts,'authored_source_text_values':len(source_text),'reviewed_false_positives':dict(reviewed),'unreviewed_risk_matches':dict(risks)}
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('metadata',type=pathlib.Path);p.add_argument('new_records',type=pathlib.Path);a=p.parse_args();print(json.dumps({'scope':'exact admitted A7f metadata artifact and only 30 freshly generated public records; base v7d previously reviewed','metadata':metadata_audit(a.metadata),'new_records':record_audit(a.new_records),'raw_frame_examples_retained':False,'private_ledgers_included':False,'general_anonymization_guaranteed':False},indent=2))
if __name__=='__main__':main()
