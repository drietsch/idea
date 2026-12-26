#!/usr/bin/env python3
"""Hash-only private provenance delta; no raw public outputs."""
from pathlib import Path
import argparse,hashlib,json,re,unicodedata
H=lambda b:hashlib.sha256(b if isinstance(b,bytes) else b.encode()).hexdigest()
HEX=re.compile(r'^[0-9a-f]{64}$')
def main():
 p=argparse.ArgumentParser();p.add_argument('train',type=Path);p.add_argument('catalog',type=Path);p.add_argument('out',type=Path);a=p.parse_args()
 b=a.train.read_bytes();assert H(b)=='d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143'
 c=a.catalog.read_bytes();assert H(c)=='63d732723729057de9bf1202a28aec00c4144673e99b5561cab5ca79ca61bd21'
 text=set();ids=set()
 def add(s):
  text.add(H(s));text.add(H(' '.join(s.split())));text.add(H(' '.join(unicodedata.normalize('NFKC',s).casefold().split())))
  text.add(H(' '.join(unicodedata.normalize('NFC',s).casefold().split())))
  if HEX.fullmatch(s):ids.add(s);ids.add(H(s))
 def walk(v):
  if isinstance(v,str):add(v)
  elif isinstance(v,dict):
   for k,x in v.items():add(k);walk(x)
  elif isinstance(v,list):
   for x in v:walk(x)
 for line in b.decode().splitlines():
  if line.startswith('# text = '):add(line[len('# text = '):])
  elif line.startswith('# sent_id = '):ids.add(H(line[len('# sent_id = '):]));add(line[len('# sent_id = '):])
  elif line.startswith('# newdoc id = '):ids.add(H(line[len('# newdoc id = '):]));add(line[len('# newdoc id = '):])
  elif line and not line.startswith('#'):
   fields=line.split('\t')
   for field in fields[1:3]:add(field)
 walk(json.loads(c))
 result={'scope':'A9t exact prior-exposed EWT TRAIN contextual stars, all typed private witness identifiers, no new corpus access','count':len(text),'id_count':len(ids),'text_sha256':sorted(text),'id_sha256':sorted(ids)}
 a.out.write_text(json.dumps(result,sort_keys=True,separators=(',',':'))+'\n');a.out.chmod(0o600)
 print(result['count'],result['id_count'],H(a.out.read_bytes()))
if __name__=='__main__':main()
