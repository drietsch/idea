import gzip, hashlib, json, pathlib, re
D=pathlib.Path(__file__).parent
old=json.load(gzip.open('Rust-English-semantic-exposure-hashes-through-phase37.json.gz','rt'))
t=set(old['text_sha256']);ids=set(old['id_sha256']);sha=lambda b:hashlib.sha256(b).hexdigest()
def add(s):
 s=s.casefold();t.update([sha(''.join(s.split()).encode()),sha(''.join(c for c in s if c.isalnum()).encode())])
for p in [pathlib.Path('Rust-Research/src/bin/phase38_revision.rs'),D/'world_oracle.py',D/'PROTOCOL.md']:
 for s in re.findall(r'"([^"\n]+)"',p.read_text()):add(s)
for o in json.load(open(D/'train-observations.json')):
 add(json.dumps(o,separators=(',',':'),sort_keys=True));ids.add(sha(f'phase38:train:{o["id"]}'.encode()))
for x in json.load(open(D/'test.json')):
 o=x['observation'];add(json.dumps(o,separators=(',',':'),sort_keys=True));ids.add(sha(f'phase38:test:{o["id"]}'.encode()))
for e in json.load(open(D/'audit.json'))['evidence']:ids.add(sha(f'phase38:feedback:{e["task"]}:{e["index"]}:{e["kind"]}'.encode()))
out={'count':len(t),'id_count':len(ids),'text_sha256':sorted(t),'id_sha256':sorted(ids),'through_phase':38};p=pathlib.Path('Rust-English-semantic-exposure-hashes-through-phase38.json.gz')
with p.open('wb')as f:
 with gzip.GzipFile(fileobj=f,mode='wb',mtime=0,compresslevel=3)as z:z.write(json.dumps(out,separators=(',',':')).encode())
print('text hashes',len(t),'id hashes',len(ids),'sha256',sha(p.read_bytes()),'bytes',p.stat().st_size)
