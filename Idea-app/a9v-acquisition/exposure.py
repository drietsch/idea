#!/usr/bin/env python3
"""Private source and diagnostic exposure hashes; actual source preexisting only."""
from pathlib import Path
import argparse,hashlib,json,re,unicodedata,os
H=lambda b:hashlib.sha256(b if isinstance(b,bytes) else b.encode()).hexdigest()
HEX=re.compile(r'^[0-9a-f]{64}$')
def main():
 p=argparse.ArgumentParser();p.add_argument('train',type=Path);p.add_argument('evidence',type=Path);p.add_argument('out',type=Path);a=p.parse_args()
 b=a.train.read_bytes();assert H(b)=='d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143'
 text=set();ids=set();raw_seen=set()
 def add(s):
  if s in raw_seen:return
  raw_seen.add(s)
  c=s.casefold();text.update(H(x) for x in (s,' '.join(s.split()),' '.join(unicodedata.normalize('NFKC',s).casefold().split()),' '.join(unicodedata.normalize('NFC',s).casefold().split()),''.join(c.split()),''.join(x for x in c if x.isalnum())) if x)
  ids.add(H(s))
  if HEX.fullmatch(s):ids.add(s)
 def walk(v):
  if isinstance(v,str):add(v)
  elif isinstance(v,dict):
   for k,x in v.items():add(k);walk(x)
  elif isinstance(v,list):
   for x in v:walk(x)
 for line in b.decode().splitlines():
  if line.startswith('# text = '):add(line[len('# text = '):])
  elif line.startswith('# sent_id = '):add(line[len('# sent_id = '):])
  elif line.startswith('# newdoc id = '):add(line[len('# newdoc id = '):])
  elif line and not line.startswith('#'):
   for field in line.split('\t')[1:3]:add(field)
 for f in a.evidence.rglob('*.json'):
  if 'EXPOSURE' not in f.name:walk(json.loads(f.read_bytes()));add(H(f.read_bytes()))
 for f in Path(__file__).parent.glob('*'):
  if f.suffix not in ('.md','.py','.json'):continue
  s=f.read_text();add(H(s))
  for l in s.splitlines():
   if l.strip():add(l.strip())
  for v in re.findall(r'"([^"\n]*(?:\\.[^"\n]*)*)"|\x27([^\x27\n]*(?:\\.[^\x27\n]*)*)\x27',s):
   for x in v:
    if x:add(x)
 result={'scope':'A9v complete private local-star acquisition previously exposed exact EWT TRAIN, all typed receipts and source/docs hashes, no new corpus access','count':len(text),'id_count':len(ids),'text_sha256':sorted(text),'id_sha256':sorted(ids)}
 with os.fdopen(os.open(a.out,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600),'w')as f:json.dump(result,f,sort_keys=True,separators=(',',':'))
 print(result['count'],result['id_count'],H(a.out.read_bytes()))
if __name__=='__main__':main()
