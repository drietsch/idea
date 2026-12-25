#!/usr/bin/env python3
"""Read only pinned official EWT TRAIN list + Git metadata; download TRAIN annotations only."""
import concurrent.futures,hashlib,json,pathlib,urllib.request
P=pathlib.Path(__file__).parent
COMMIT="4abade0b53ce4a181e1d98b3518101c1a44d395a"
BASE=f"https://raw.githubusercontent.com/propbank/propbank-release/{COMMIT}/"
TRAIN_LIST="e2a0dc8d778e524f78ce4003f4fdf2872a7ceb76f9effef9881ced0301bf6a9d"
raw=(P/'private/PB-ewt-train-list.txt').read_bytes();assert hashlib.sha256(raw).hexdigest()==TRAIN_LIST
ud=P.parent/'a7-staging/private/ewt/en_ewt-ud-train.conllu'
assert hashlib.sha256(ud.read_bytes()).hexdigest()=="d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143"
docids={s.removeprefix('# newdoc id = ') for s in ud.read_text().splitlines() if s.startswith('# newdoc id = ')}
tree=json.load(open(P/'private/PB-tree-metadata.json')); assert not tree['truncated']
blobs={r['path']:r['sha'] for r in tree['tree'] if r['type']=='blob'}
jobs=[]
for row in raw.decode().splitlines():
 if not row.strip():continue
 genre,folder,name=row.strip().split('/')
 assert folder=='00' and name.endswith('.xml') and '..' not in row
 doc=genre+'-'+name[:-4]
 path='data/google/ewt/'+row.strip()+'.gold_skel'
 if doc in docids and path in blobs:jobs.append((path,doc,blobs[path]))
assert len({d for _,d,_ in jobs})==len(jobs)
dest=P/'private/pb-train';dest.mkdir(exist_ok=True)
def fetch(job):
 path,doc,blob=job;file=dest/(doc+'.gold_skel')
 try:
  b=file.read_bytes() if file.exists() else urllib.request.urlopen(BASE+path,timeout=25).read()
  gh=hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest()
  if gh!=blob:raise ValueError('Git blob mismatch')
  if not file.exists():file.write_bytes(b)
  return {"path":path,"doc":doc,"git_blob_sha1":blob,"sha256":hashlib.sha256(b).hexdigest(),"bytes":len(b)}
 except Exception as e:return {"path":path,"doc":doc,"error":str(e)}
print("TRAIN allowlist intersect current UD TRAIN:",len(jobs),"of",len(docids),flush=True)
rows=[]
with concurrent.futures.ThreadPoolExecutor(max_workers=12) as ex:
 for n,r in enumerate(ex.map(fetch,jobs),1):
  rows.append(r)
  if n%50==0:print("completed",n,"of",len(jobs),flush=True)
good=[r for r in rows if 'sha256' in r]
bad=[r for r in rows if 'error' in r]
out={"source":"propbank/propbank-release","commit":COMMIT,"split":"train","train_list_sha256":TRAIN_LIST,
     "eligible_jobs":len(jobs),"downloaded":len(good),"failed":bad,"files":good}
(P/'private/pb-train-manifest.json').write_text(json.dumps(out,sort_keys=True,indent=2))
print("Downloaded",len(good),"failed",len(bad),flush=True)
