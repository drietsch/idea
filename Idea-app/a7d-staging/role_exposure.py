#!/usr/bin/env python3
"""Private A7d training source exposure delta; no raw text in output."""
import gzip,hashlib,json,pathlib
from collections import defaultdict
P=pathlib.Path(__file__).parent
manifest=json.load(open(P/'private/pb-train-manifest.json'))
assert manifest['split']=='train' and manifest['commit']=='4abade0b53ce4a181e1d98b3518101c1a44d395a'
T=set();I=set();groups=set()
def h(x):return hashlib.sha256(x.encode()).hexdigest()
def keys(x):
 x=x.casefold();T.update([h(''.join(x.split())),h(''.join(c for c in x if c.isalnum()))])
def id(k,s):
 x=h(f"{manifest['source']}/{manifest['commit']}/EWT/train/{k}/{s}")
 I.update([h(s),x])
 if k=='document':groups.add(x)
for f in manifest['files']:
 b=(P/'private/pb-train'/f"{f['doc']}.gold_skel").read_bytes()
 assert hashlib.sha256(b).hexdigest()==f['sha256']
 id('document',f['doc']);I.add(h(f['path']))
 for l in b.decode().splitlines():
  if not l.strip() or l.startswith('#'):continue
  r=l.split();assert r[3]=='[WORD]'
  if r[2]=='0':id('sentence',f"{f['doc']}-{int(r[1])+1:04d}");I.add(h(r[0]+'/'+r[1]))
  if r[7]!='-':
   id('predicate',f"{f['doc']}-{int(r[1])+1:04d}/{r[2]}")
   keys(r[6]);keys(r[7])
for s in ('Ivy rested.','Ivy','rested','rest','rest.99','ARG1','ARG2','sample-x','sample-x-0001','d-0001'):
 keys(s)
for s in ('sample-x','sample-x-0001','d','d-0001','idea-a7d-authored-role-unit-tests'):I.add(h(s))
out={"source":"PB EWT TRAIN annotation source; underlying UD TRAIN already in A7 ledger; authored unit probes","count":len(T),"id_count":len(I),"document_group_count":len(groups),"text_sha256":sorted(T),"id_sha256":sorted(I),"document_group_sha256":sorted(groups)}
with open(P/'private/role-exposure-delta.json.gz','xb') as f:
 with gzip.GzipFile(fileobj=f,mode='wb',mtime=0,filename='') as g:g.write(json.dumps(out,sort_keys=True,separators=(',',':')).encode())
print({k:v for k,v in out.items() if not isinstance(v,list)})
