#!/usr/bin/env python3
"""Hash only explicitly supplied authored development JSON traces."""
import argparse,hashlib,json,pathlib
def main():
 a=argparse.ArgumentParser(description=__doc__);a.add_argument('--out',type=pathlib.Path,required=True);a.add_argument('traces',nargs='+',type=pathlib.Path);a=a.parse_args()
 texts=set();ids=set();source={}
 def h(s):return hashlib.sha256(s.encode()).hexdigest()
 def text(s):return h(''.join(c for c in s.casefold() if c.isalnum()))
 def walk(x):
  if isinstance(x,str):
   if x:texts.add(text(x));ids.add(h(x))
  elif isinstance(x,(list,dict)):
   texts.add(text(json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'))))
   if isinstance(x,dict):
    for k,v in x.items():walk(k);walk(v)
   else:
    for v in x:walk(v)
 for p in a.traces:
  source[str(p)]=hashlib.sha256(p.read_bytes()).hexdigest();walk(json.loads(p.read_text()))
 a.out.write_text(json.dumps({'source':'authored development requests, source-backed projection/receipt values and local IDs only; not independent corpus or human labels','source_sha256':source,
  'text_sha256':sorted(texts),'id_sha256':sorted(ids),'count':len(texts),'id_count':len(ids)},indent=2)+'\n')
 print(len(texts),len(ids))
if __name__=='__main__':main()
