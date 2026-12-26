#!/usr/bin/env python3
"""Lossless compact source fixture transport, not a new oracle or output."""
import pathlib,json,hashlib
HERE=pathlib.Path(__file__).parent
def canon(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':'))
def h(b):return hashlib.sha256(b).hexdigest()
raw=(HERE/'AUTHORED-STRICT-OWNER-FIXTURES.json').read_bytes();assert h(raw)=='3addfd096d364c4df6b55e2313633f4aa95258303066c640a3902b8985a2648e'
data=json.loads(raw);roles=[];role_ix={};parts=[];part_ix={}
def index(v,vals,ix):
 key=canon(v)
 if key not in ix:ix[key]=len(vals);vals.append(v)
 return ix[key]
cases=[]
for c in data['cases']:
 cases.append([c['id'],[index(r,roles,role_ix) for r in c['expected_roles']],[[index(o['role'],roles,role_ix),o['owner_id'],o['component_id']] for o in c['observations']],c['valid'],None if c['expected_partition'] is None else index(c['expected_partition'],parts,part_ix)])
valid=[c[0] for c in cases if c[3]]
assert [(p['left'],p['right']) for p in data['pairs']]==[(l,r) for l in valid for r in valid]
bits=''.join('1' if p['equal'] else '0' for p in data['pairs'])
compact={'schema':'a9v-authored-strict-owner-compact-v1','full_sha256':h(raw),'roles':roles,'partitions':parts,'cases':cases,'pair_bits':bits,'full_schema':data['schema'],'summary':data['summary']}
# Independent round-trip byte proof before writing any artifact.
expanded={'schema':compact['full_schema'],'summary':compact['summary'],'cases':[{'id':i,'expected_roles':[roles[k] for k in rs],'observations':[{'role':roles[r],'owner_id':o,'component_id':c} for r,o,c in obs],'valid':valid,'expected_partition':None if p is None else parts[p]} for i,rs,obs,valid,p in cases],'pairs':[{'left':l,'right':r,'equal':bit=='1'} for (l,r),bit in zip(((l,r) for l in valid for r in valid),bits)]}
assert (canon(expanded)+'\n').encode()==raw
out=(canon(compact)+'\n').encode();p=HERE/'AUTHORED-STRICT-OWNER-COMPACT.json'
if p.exists():assert p.read_bytes()==out
else:
 with p.open('xb') as f:f.write(out)
print(len(out),h(out))
