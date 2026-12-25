import json,gzip,hashlib,pathlib,re,collections
D=pathlib.Path(__file__).parent
sha=lambda x:hashlib.sha256(x).hexdigest()
def hashes(s):
 s=s.casefold();return {sha(''.join(s.split()).encode()),sha(''.join(c for c in s if c.isalnum()).encode())}
old=json.load(gzip.open('Rust-English-semantic-exposure-hashes-through-phase34.json.gz','rt'));assert old['count']==2555465
prior=set(old['text_sha256']);new=set();ids=set()
for p in ('train','dev'):
 for x in json.load(open(D/(p+'.json'))):
  for k in ('sentence1','sentence2'):new.update(hashes(x[k]))
  ids.add(sha(f'phase35:mcl:{p}:{x["id"]}'.encode()))
for s in (D/'search-exposure.txt').read_text().splitlines():new.update(hashes(s))
for s in re.findall(r'"([^"\n]+)"',pathlib.Path('Rust-Research/src/bin/phase35_evidence.rs').read_text()):new.update(hashes(s))
prior.update(new)
raw=(D/'coarse-test.jsonl').read_bytes();rows=[json.loads(s) for s in raw.decode().splitlines() if s.strip()];assert len(rows)==2798
s=collections.Counter();chosen=[];words=collections.Counter();seen=set()
for i,x in enumerate(rows):
 s['source']+=1;h=hashes(x['sentence1'])|hashes(x['sentence2']);new.update(h);ids.add(sha(f'phase35:grain-coarse:{x.get("id",i)}'.encode()));
 if h&prior:s['prior_overlap']+=1;continue
 w=x['word'].casefold();pair=sha(('\0'.join(sorted([x['sentence1'].casefold(),x['sentence2'].casefold()]))+'\0'+w).encode());
 if pair in seen:s['duplicate_pair']+=1;continue
 a,b=map(int,x['target_index'].split('-'));match=[]
 for text,j in [(x['sentence1'],a),(x['sentence2'],b)]:
  t=list(re.finditer(r'\S+',text));
  if j>=len(t)or j<0:break
  token=t[j].group().casefold();
  if token not in {w,w+'s',w+'es',(w[:-1]+'ies' if w.endswith('y')else w)}:break
  match.append((t[j].start(),t[j].end()))
 if len(match)!=2:s['invalid_target_index']+=1;continue
 seen.add(pair);words[w]+=1;assert x['label'] in ('True','False');chosen.append({'id':f'grain-coarse-{x.get("id",i)}','lemma':w,'pos':'NOUN','sentence1':x['sentence1'],'sentence2':x['sentence2'],'start1':match[0][0],'end1':match[0][1],'start2':match[1][0],'end2':match[1][1],'tag':'T' if x['label']=='True' else 'F'})
s['eligible']=len(chosen);(D/'test.json').write_text(json.dumps(chosen,separators=(',',':'),ensure_ascii=False))
with (D/'exposure.json.gz').open('wb')as f:
 with gzip.GzipFile(fileobj=f,mode='wb',mtime=0,compresslevel=3)as z:z.write(json.dumps({'text_sha256':sorted(new),'id_sha256':sorted(ids)},separators=(',',':')).encode())
meta={'counts':dict(s),'target_words':dict(words),'labels':dict(collections.Counter(x['tag']for x in chosen)),'source_sha256':sha(raw),'test_sha256':sha((D/'test.json').read_bytes()),'exposure_sha256':sha((D/'exposure.json.gz').read_bytes())};(D/'test-meta.json').write_text(json.dumps(meta,indent=2));print(json.dumps(meta))
