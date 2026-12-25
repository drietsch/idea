import gzip,json,hashlib,pathlib
D=pathlib.Path(__file__).parent
old=json.load(gzip.open('Rust-English-semantic-exposure-hashes-through-phase31.json.gz','rt'));assert old['count']==1704082
v=json.load(gzip.open(D/'exposure.json.gz','rt'));m=json.load(open(D/'test-meta.json'));text=set(old['text_sha256']);text.update(v['text_sha256']);ids=set(old['id_sha256']);ids.update(v['id_sha256']);sources=old['sources_sha256'].copy()
for h in ['train','dev','gen']:sources['phase32-COGS-'+h]=m[h+'_sha256']
r={**old,'count':len(text),'id_count':len(ids),'text_sha256':sorted(text),'id_sha256':sorted(ids),'sources_sha256':sources,'scope':old['scope']+'; Phase32 all COGS train+dev+gen input/target endpoints incl excluded, search excerpts and authored toy','id_normalization':old['id_normalization']+'; Phase32 COGS split and original row ordinal'}
out=pathlib.Path('Rust-English-semantic-exposure-hashes-through-phase32.json.gz')
with out.open('wb')as f:
 with gzip.GzipFile(fileobj=f,mode='wb',mtime=0,compresslevel=3)as z:z.write(json.dumps(r,separators=(',',':'),sort_keys=True).encode())
print(json.dumps({'text_hashes':len(text),'id_hashes':len(ids),'sha256':hashlib.sha256(out.read_bytes()).hexdigest(),'bytes':out.stat().st_size}))
