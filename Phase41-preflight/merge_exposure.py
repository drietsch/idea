import gzip,hashlib,json,pathlib,re
D=pathlib.Path(__file__).parent
old=json.load(gzip.open('Rust-English-semantic-exposure-hashes-through-phase40.json.gz','rt'))
t=set(old['text_sha256']);ids=set(old['id_sha256']);sha=lambda b:hashlib.sha256(b).hexdigest()
def add(s):
 s=s.casefold();t.update([sha(''.join(s.split()).encode()),sha(''.join(c for c in s if c.isalnum()).encode())])
for line in open(D/'hidden.json'):
 if line.strip():
  r=json.loads(line);add(r['sentence']);ids.add(sha(f'nlvr:hidden:{r["identifier"]}'.encode()))
for p in [pathlib.Path('Rust-Research/src/bin/phase41_grammar.rs'),D/'PROTOCOL.md']:
 for s in re.findall(r'"([^"\n]+)"',p.read_text()):add(s)
out={'count':len(t),'id_count':len(ids),'text_sha256':sorted(t),'id_sha256':sorted(ids),'through_phase':41};p=pathlib.Path('Rust-English-semantic-exposure-hashes-through-phase41.json.gz')
with p.open('wb')as f:
 with gzip.GzipFile(fileobj=f,mode='wb',mtime=0,compresslevel=3)as z:z.write(json.dumps(out,separators=(',',':')).encode())
print('text hashes',len(t),'id hashes',len(ids),'sha256',sha(p.read_bytes()),'bytes',p.stat().st_size)
