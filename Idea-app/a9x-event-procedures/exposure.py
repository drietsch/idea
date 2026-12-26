#!/usr/bin/env python3
"""Private hash-only exposure delta from exact authored source/actual receipts."""
import argparse,pathlib,json,hashlib,re
p=argparse.ArgumentParser();p.add_argument('folder');a=p.parse_args();d=pathlib.Path(a.folder);text=set();ids=set()
def h(x):return hashlib.sha256(x.encode()).hexdigest()
def add(s):
 c=s.casefold();text.update(h(x)for x in (''.join(c.split()),''.join(x for x in c if x.isalnum()))if x);ids.add(h(s))
def rec(v):
 if isinstance(v,str):add(v)
 elif isinstance(v,dict):
  for k,x in v.items():add(k);rec(x)
 elif isinstance(v,list):
  for x in v:rec(x)
for p in d.iterdir():
 if p.suffix=='.json':rec(json.loads(p.read_bytes()))
 elif p.suffix=='.jsonl':
  for l in p.read_text().splitlines():rec(json.loads(l))
for p in pathlib.Path('Idea-app/a9x-event-procedures').glob('*'):
 if not p.is_file():continue
 for l in p.read_text().splitlines():
  if l.strip():add(l.strip())
for p in [pathlib.Path('Rust-Research/src/idea/a9x_event_procedures.rs'),pathlib.Path('Rust-Research/src/idea/a9_procedural_invent.rs'),pathlib.Path('Rust-Research/src/idea/a9l_procedure_library.rs')]:
 for l in p.read_text().splitlines():
  if l.strip():add(l.strip())
res={'scope':'A9x actual opaque acquisition, independent teacher audit, authored source and exact finite operator procedures. No new corpus.','count':len(text),'id_count':len(ids),'text_sha256':sorted(text),'id_sha256':sorted(ids)}
(d/'A9X-PROCEDURE-EXPOSURE-DELTA.json').write_text(json.dumps(res,sort_keys=True,separators=(',',':')))
print(len(text),len(ids),hashlib.sha256((d/'A9X-PROCEDURE-EXPOSURE-DELTA.json').read_bytes()).hexdigest())
