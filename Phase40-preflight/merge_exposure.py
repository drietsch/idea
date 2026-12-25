import gzip,hashlib,json,pathlib,re
D=pathlib.Path(__file__).parent
old=json.load(gzip.open('Rust-English-semantic-exposure-hashes-through-phase39.json.gz','rt'))
t=set(old['text_sha256']);ids=set(old['id_sha256']);sha=lambda b:hashlib.sha256(b).hexdigest()
def add(s):
 s=s.casefold();t.update([sha(''.join(s.split()).encode()),sha(''.join(c for c in s if c.isalnum()).encode())])
for split in ('train','dev','test'):
 for line in open(D/f'{split}.json'):
  if line.strip():
   r=json.loads(line);add(r['sentence']);ids.add(sha(f'nlvr:{split}:{r["identifier"]}'.encode()))
for p in [*pathlib.Path('Rust-Research/src/bin').glob('phase40*_nlvr.rs'),D/'PROTOCOL.md',D/'SOURCE.md']:
 for s in re.findall(r'"([^"\n]+)"',p.read_text()):add(s)
# The primary source search excerpt exposed one additional development example.
add('one of the grey square contains exactly one object which is black')
out={'count':len(t),'id_count':len(ids),'text_sha256':sorted(t),'id_sha256':sorted(ids),'through_phase':40};p=pathlib.Path('Rust-English-semantic-exposure-hashes-through-phase40.json.gz')
with p.open('wb')as f:
 with gzip.GzipFile(fileobj=f,mode='wb',mtime=0,compresslevel=3)as z:z.write(json.dumps(out,separators=(',',':')).encode())
print('text hashes',len(t),'id hashes',len(ids),'sha256',sha(p.read_bytes()),'bytes',p.stat().st_size)
