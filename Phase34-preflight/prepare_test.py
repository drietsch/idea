import json,gzip,hashlib,pathlib,re,zipfile,collections
D=pathlib.Path(__file__).parent
sha=lambda b:hashlib.sha256(b).hexdigest()
def hashes(s):
 s=s.casefold();return {sha(''.join(s.split()).encode()),sha(''.join(c for c in s if c.isalnum()).encode())}
old=json.load(gzip.open('Rust-English-semantic-exposure-hashes-through-phase33.json.gz','rt'));assert old['count']==2037588
prior=set(old['text_sha256']);new=set();ids=set()
# Every dictionary gloss/example and lexical phrase used as prior is exposed.
for f in (D/'wn/dict').glob('data.*'):
 for line in f.read_text().splitlines():
  if not line or not line[0].isdigit() or ' | ' not in line:continue
  left,right=line.split(' | ',1);t=left.split();n=int(t[3],16);new.update(hashes(right));
  for x in right.split('"'):new.update(hashes(x))
  for j in range(n):new.update(hashes(t[4+2*j].replace('_',' ')))
  ids.add(sha(f'phase34:wordnet3:{f.name}:{t[0]}'.encode()))
for s in (D/'wn/dict/frames.vrb').read_text().splitlines():new.update(hashes(s))
for s in (D/'search-exposure.txt').read_text().splitlines():new.update(hashes(s))
for s in re.findall(r'"([^"\n]+)"',pathlib.Path('Rust-Research/src/bin/phase34_senses.rs').read_text()):new.update(hashes(s))
with zipfile.ZipFile(D/'trial.zip')as z:
 for n in z.namelist():
  if not n.endswith('.data'):continue
  for x in json.loads(z.read(n)):
   for k in ('sentence1','sentence2'):new.update(hashes(x[k]))
   ids.add(sha(f'phase34:mcl-trial:{n}:{x["id"]}'.encode()))
prior.update(new)
def checked(path,digest):
 raw=path.read_bytes();assert hashlib.sha1(b'blob '+str(len(raw)).encode()+b'\0'+raw).hexdigest()==digest;return sha(raw)
adata=checked(D/'all-datasets.zip','0eee1026c78092f9a291cff13e23838e19be11c8');agold=checked(D/'test-gold.zip','dea94da2dad1caa59b5fee3931b9b0e4fa303e85')
a=zipfile.ZipFile(D/'all-datasets.zip');b=zipfile.ZipFile(D/'test-gold.zip');print('data members',a.namelist(),'gold members',b.namelist())
data=[n for n in a.namelist()if n.endswith('test.en-en.data')and '__MACOSX'not in n];gold=[n for n in b.namelist()if n.endswith('test.en-en.gold')and '__MACOSX'not in n];assert len(data)==len(gold)==1,(data,gold)
labels={x['id']:x['tag']for x in json.loads(b.read(gold[0]))};source=json.loads(a.read(data[0]));assert {x['id']for x in source}==set(labels)
# Training/dev in the all-data bundle are NOT read by the model. Quarantine
# every source endpoint in the archive including foreign languages and splits.
non_test=set();members={}
for n in a.namelist():
 if not n.endswith('.data') or '__MACOSX'in n:continue
 rows=json.loads(a.read(n));members[n]=len(rows)
 for x in rows:
  h=hashes(x['sentence1'])|hashes(x['sentence2']);new.update(h);ids.add(sha(f'phase34:mcl:{n}:{x["id"]}'.encode()))
  if n!=data[0] and ('train' in n or 'dev' in n):non_test.update(h)
# Strict novelty also excludes overlap with source train/development even though unused.
prior.update(non_test);s=collections.Counter();chosen=[];seen=set()
for x in source:
 s['source']+=1;h=hashes(x['sentence1'])|hashes(x['sentence2']);
 if h&prior:s['prior_or_train_dev_overlap']+=1;continue
 # A shared sentence across distinct benchmark pairs is permitted (pair-level
 # test, each inference independent); only duplicate ordered/unordered pair excluded.
 pair=sha(('\0'.join(sorted([x['sentence1'].casefold(),x['sentence2'].casefold()]))+'\0'+x['lemma'].casefold()).encode())
 if pair in seen:s['duplicate_pair']+=1;continue
 seen.add(pair);q=dict(x);q['tag']=labels[x['id']];assert q['tag']in ('T','F');chosen.append(q)
s['eligible']=len(chosen);(D/'test.json').write_text(json.dumps(chosen,separators=(',',':'),ensure_ascii=False))
with (D/'exposure.json.gz').open('wb')as f:
 with gzip.GzipFile(fileobj=f,mode='wb',mtime=0,compresslevel=3)as z:z.write(json.dumps({'text_sha256':sorted(new),'id_sha256':sorted(ids)},separators=(',',':')).encode())
meta={'counts':dict(s),'test_data_member':data[0],'test_gold_member':gold[0],'members':members,'all_archive_sha256':adata,'gold_archive_sha256':agold,'test_sha256':sha((D/'test.json').read_bytes()),'exposure_sha256':sha((D/'exposure.json.gz').read_bytes()),'labels':dict(collections.Counter(x['tag']for x in chosen))};(D/'test-meta.json').write_text(json.dumps(meta,indent=2));print(json.dumps(meta))
