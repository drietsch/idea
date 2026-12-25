import json,gzip,hashlib,pathlib,collections
D=pathlib.Path(__file__).parent
sha=lambda b:hashlib.sha256(b).hexdigest()
def hashes(s):
 s=s.casefold();return {sha(''.join(s.split()).encode()),sha(''.join(c for c in s if c.isalnum()).encode())}
old=json.load(gzip.open('Rust-English-semantic-exposure-hashes-through-phase31.json.gz','rt'));assert old['count']==1704082
prior=set(old['text_sha256']);new=set();ids=set()
def rows(n):return [x.split('\t')for x in (D/(n+'.tsv')).read_text().splitlines()]
for n in ['train','dev']:
 for i,x in enumerate(rows(n)):
  assert len(x)==3;new.update(hashes(x[0]));new.update(hashes(x[1]));ids.add(sha(f'phase32:cogs:{n}:{i+1}'.encode()))
for s in (D/'search-exposure.txt').read_text().splitlines():new.update(hashes(s))
for s in ['A fox chased a mouse .','A fox chased a mouse on a rug .','A dog chased a rabbit on a mat .','A rabbit chased a fox .','A fox on a rug chased a mouse .']:new.update(hashes(s))
prior.update(new)
raw=(D/'gen.tsv').read_bytes();assert hashlib.sha1(b'blob '+str(len(raw)).encode()+b'\0'+raw).hexdigest()=='a54a3c9b5f46464daf9b10fc6df7133796f1f293'
s=collections.Counter();categories=collections.Counter();selected=[];seen=set()
for i,x in enumerate(rows('gen')):
 assert len(x)==3
 h=hashes(x[0])|hashes(x[1]);new.update(h);ids.add(sha(f'phase32:cogs:gen:{i+1}'.encode()));s['source']+=1
 if h&prior:s['prior_or_train_dev_overlap']+=1;continue
 key=hashes(x[0])
 if seen&key:s['duplicate_input']+=1;continue
 seen.update(key);categories[x[2]]+=1;selected.append({'id':f'gen-{i+1:05d}','s':x[0],'g':x[1],'tag':x[2]})
s['eligible']=len(selected);(D/'test.json').write_text(json.dumps(selected,ensure_ascii=False,separators=(',',':')))
with (D/'exposure.json.gz').open('wb')as f:
 with gzip.GzipFile(fileobj=f,mode='wb',mtime=0,compresslevel=3)as z:z.write(json.dumps({'text_sha256':sorted(new),'id_sha256':sorted(ids)},separators=(',',':')).encode())
meta={'counts':dict(s),'categories':dict(categories),'source_blob_sha1':'a54a3c9b5f46464daf9b10fc6df7133796f1f293','gen_sha256':sha(raw),'test_sha256':sha((D/'test.json').read_bytes()),'train_sha256':sha((D/'train.tsv').read_bytes()),'dev_sha256':sha((D/'dev.tsv').read_bytes()),'exposure_sha256':sha((D/'exposure.json.gz').read_bytes())}
(D/'test-meta.json').write_text(json.dumps(meta,indent=2));print(json.dumps(meta))
