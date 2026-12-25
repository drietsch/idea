import gzip,hashlib,json,pathlib,re
D=pathlib.Path(__file__).parent
old=json.load(gzip.open('Rust-English-semantic-exposure-hashes-through-phase42.json.gz','rt'))
t=set(old['text_sha256']);ids=set(old['id_sha256']);del old
sha=lambda b:hashlib.sha256(b).hexdigest()
def add(s):
 s=s.casefold();t.update([sha(''.join(s.split()).encode()),sha(''.join(c for c in s if c.isalnum()).encode())])
for split in ('train','val'):
 for r in json.loads((D/f'{split}-all-exposures.json').read_text()):
  add(r['question']);ids.add(sha(r['id'].encode()));ids.add(sha(f'clevr-humans:{split}:scene:{r["scene"]}'.encode()))
for r in json.loads((D/'diagnostic.json').read_text())['rows']:add(r['question']);ids.add(sha(r['id'].encode()))
for s in json.loads((D/'pretest-exposures.json').read_text()):add(s)
for p in [pathlib.Path('Rust-Research/src/bin/phase43_human.rs'),D/'PROTOCOL.md',D/'diagnostic.py',D/'verify_semantics.py',D/'verify_learning.py']:
 for s in re.findall(r'"([^"\n]+)"',p.read_text()):add(s)
out={'count':len(t),'id_count':len(ids),'text_sha256':sorted(t),'id_sha256':sorted(ids),'through_phase':43};p=pathlib.Path('Rust-English-semantic-exposure-hashes-through-phase43.json.gz')
with p.open('wb')as f:
 with gzip.GzipFile(fileobj=f,mode='wb',mtime=0,compresslevel=3)as z:z.write(json.dumps(out,separators=(',',':')).encode())
print('text hashes',len(t),'id hashes',len(ids),'sha256',sha(p.read_bytes()),'bytes',p.stat().st_size)
