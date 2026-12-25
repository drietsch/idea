import collections, gzip, hashlib, json, pathlib, re, zipfile
D=pathlib.Path(__file__).parent
sha=lambda b:hashlib.sha256(b).hexdigest()
def hashes(s):
 s=s.casefold();return {sha(''.join(s.split()).encode()),sha(''.join(c for c in s if c.isalnum()).encode())}
old=json.load(gzip.open('Rust-English-semantic-exposure-hashes-through-phase32.json.gz','rt'));assert old['count']==1896487
prior=set(old['text_sha256']);new=set();ids=set()
def rows(raw):
 return [x.split('\t')for x in raw.decode('utf-8-sig').splitlines() if x.strip()]
for n in ['train','dev']:
 for i,x in enumerate(rows((D/(n+'.tsv')).read_bytes())):
  assert len(x)==3,x;new.update(hashes(x[0]));new.update(hashes(x[1]));ids.add(sha(f'phase33:slog:cogs:{n}:{i+1}'.encode()))
for s in (D/'search-exposure.txt').read_text().splitlines():new.update(hashes(s))
# All authored source literals are quarantined conservatively, including toy LF.
for s in re.findall(r'"([^"\n]+)"',pathlib.Path('Rust-Research/src/bin/phase33_chart.rs').read_text()):new.update(hashes(s))
prior.update(new)
raw=(D/'generalization_sets.zip').read_bytes();assert hashlib.sha1(b'blob '+str(len(raw)).encode()+b'\0'+raw).hexdigest()=='3ad76c5ad2a1662aee7eb0bb46a7bf5fbabbde1f'
z=zipfile.ZipFile(D/'generalization_sets.zip');members=[p for p in z.namelist() if p.endswith('.tsv') and not p.startswith('__MACOSX/')];print('source members',members)
chosen=[p for p in members if 'cogs' in p.lower() and ('gen' in pathlib.Path(p).name.lower() or 'generalization' in p.lower())];assert len(chosen)==1,chosen
s=collections.Counter();categories=collections.Counter();selected=[];seen=set();member_meta={}
for member in members:
 data=z.read(member,pwd=b'SLOG');a=rows(data);member_meta[member]={'rows':len(a),'sha256':sha(data)}
 for i,x in enumerate(a):
  assert len(x)==3,(member,i,x);h=hashes(x[0])|hashes(x[1]);new.update(h);ids.add(sha(f'phase33:slog:{member}:{i+1}'.encode()))
  if member!=chosen[0]:continue
  s['source']+=1
  if h&prior:s['prior_or_train_dev_overlap']+=1;continue
  key=hashes(x[0]);
  if seen&key:s['duplicate_input']+=1;continue
  seen.update(key);categories[x[2]]+=1;selected.append({'id':f'gen-{i+1:05d}','s':x[0],'g':x[1],'tag':x[2]})
s['eligible']=len(selected);(D/'test.json').write_text(json.dumps(selected,ensure_ascii=False,separators=(',',':')))
with (D/'exposure.json.gz').open('wb')as f:
 with gzip.GzipFile(fileobj=f,mode='wb',mtime=0,compresslevel=3)as z:z.write(json.dumps({'text_sha256':sorted(new),'id_sha256':sorted(ids)},separators=(',',':')).encode())
meta={'counts':dict(s),'categories':dict(categories),'member':chosen[0],'members':member_meta,'zip_blob_sha1':'3ad76c5ad2a1662aee7eb0bb46a7bf5fbabbde1f','zip_sha256':sha(raw),'test_sha256':sha((D/'test.json').read_bytes()),'train_sha256':sha((D/'train.tsv').read_bytes()),'dev_sha256':sha((D/'dev.tsv').read_bytes()),'exposure_sha256':sha((D/'exposure.json.gz').read_bytes())}
(D/'test-meta.json').write_text(json.dumps(meta,indent=2));print(json.dumps(meta))
