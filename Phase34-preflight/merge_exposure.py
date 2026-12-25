import json,gzip,hashlib,pathlib
D=pathlib.Path(__file__).parent;old=json.load(gzip.open('Rust-English-semantic-exposure-hashes-through-phase33.json.gz','rt'));new=json.load(gzip.open(D/'exposure.json.gz','rt'));t=sorted(set(old['text_sha256'])|set(new['text_sha256']));i=sorted(set(old['id_sha256'])|set(new['id_sha256']));out={'count':len(t),'id_count':len(i),'text_sha256':t,'id_sha256':i,'through_phase':34};p=pathlib.Path('Rust-English-semantic-exposure-hashes-through-phase34.json.gz');
with p.open('wb')as f:
 with gzip.GzipFile(fileobj=f,mode='wb',mtime=0,compresslevel=3)as z:z.write(json.dumps(out,separators=(',',':')).encode())
print('text hashes',len(t),'id hashes',len(i),'sha256',hashlib.sha256(p.read_bytes()).hexdigest(),'bytes',p.stat().st_size)
