#!/usr/bin/env python3
"""Private A9w directory exposure delta, no new corpus access."""
import argparse,hashlib,json,os,pathlib,re,unicodedata
H=lambda b:hashlib.sha256(b if isinstance(b,bytes) else b.encode()).hexdigest()
HEX=re.compile(r'^[0-9a-f]{64}$')
def main():
 p=argparse.ArgumentParser();p.add_argument('evidence',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args()
 text=set();ids=set();seen=set()
 def add(s):
  if s in seen:return
  seen.add(s);c=s.casefold()
  text.update(H(x) for x in (s,' '.join(s.split()),' '.join(unicodedata.normalize('NFKC',s).casefold().split()),' '.join(unicodedata.normalize('NFC',s).casefold().split()),''.join(c.split()),''.join(x for x in c if x.isalnum())) if x)
  ids.add(H(s))
  if HEX.fullmatch(s):ids.add(s)
 def walk(v):
  if isinstance(v,str):add(v)
  elif isinstance(v,dict):
   for k,x in v.items():add(k);walk(x)
  elif isinstance(v,list):
   for x in v:walk(x)
 for f in a.evidence.rglob('*'):
  if not f.is_file() or 'EXPOSURE' in f.name:continue
  if f.suffix=='.json':
   b=f.read_bytes();walk(json.loads(b));add(H(b))
  elif f.suffix in ('.log','.py','.exit','.out'):
   s=f.read_text();add(H(s))
   for l in s.splitlines():
    if l.strip():add(l.strip())
 for f in pathlib.Path(__file__).parent.glob('*'):
  if f.suffix not in ('.md','.py','.json'):continue
  s=f.read_text();add(H(s))
  for l in s.splitlines():
   if l.strip():add(l.strip())
  for vs in re.findall(r'"([^"\n]*(?:\\.[^"\n]*)*)"|\x27([^\x27\n]*(?:\\.[^\x27\n]*)*)\x27',s):
   for x in vs:
    if x:add(x)
 result={'scope':'A9w complete private contextual directory conversion and exact audit from previously exposed A9v private inventories, all typed receipts and new source/docs hashes, no new corpus access','count':len(text),'id_count':len(ids),'text_sha256':sorted(text),'id_sha256':sorted(ids)}
 with os.fdopen(os.open(a.out,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600),'w')as f:json.dump(result,f,sort_keys=True,separators=(',',':'))
 print(result['count'],result['id_count'],H(a.out.read_bytes()))
if __name__=='__main__':main()
