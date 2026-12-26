#!/usr/bin/env python3
"""Private normalized exposure accounting for this authored implementation and smoke."""
import argparse,hashlib,json,pathlib,re
P=pathlib.Path
H=lambda b:hashlib.sha256(b).hexdigest()
t=set();i=set()
def add(s):
 c=s.casefold();t.update(H(x.encode()) for x in (''.join(c.split()),''.join(x for x in c if x.isalnum())) if x);i.add(H(s.encode()))
def rec(v):
 if isinstance(v,str):add(v)
 elif isinstance(v,dict):
  for k,x in v.items():add(k);rec(x)
 elif isinstance(v,list):
  for x in v:rec(x)
def main():
 p=argparse.ArgumentParser();p.add_argument('smoke_dir',type=P);p.add_argument('output',type=P);a=p.parse_args()
 files=[P('Rust-Research/src/idea')/n for n in ('a9u_application.rs','a9t_warm_catalog.rs','a9v_warm_context.rs')]
 files+=list(P('Idea-app/a9v-warm-context').glob('*.py'))+list(P('Idea-app/a9v-warm-context').glob('*.md'))
 for f in files:
  s=f.read_text();add(H(s.encode()))
  for l in s.splitlines():
   if l.strip():add(l.strip())
  for v in re.findall(r'"([^"\n]*(?:\\.[^"\n]*)*)"',s)+re.findall(r'`([^`\n]+)`',s):add(v)
 for f in a.smoke_dir.glob('*.json'):
  add(H(f.read_bytes()));rec(json.loads(f.read_text()))
 d={'scope':'A9v warm-context authored sources, already exposed authored query receipts and result accounting; private digest-only delta, no new corpus accessed','count':len(t),'id_count':len(i),'text_sha256':sorted(t),'id_sha256':sorted(i)}
 a.output.write_text(json.dumps(d,sort_keys=True,separators=(',',':')))
 print(a.output,len(t),len(i),H(a.output.read_bytes()))
if __name__=='__main__':main()
