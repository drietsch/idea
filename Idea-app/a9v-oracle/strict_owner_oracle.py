#!/usr/bin/env python3
"""Prospective source-realizable amendment to originally generic owner bag oracle.
Retains all v1 cases, while explicitly refusing repeated observation of one physical
component at the same local role location (a full tree cannot contain duplicate child rows).
The original v1 fixture and oracle remain immutable, and no producer outputs were run.
"""
import owner_oracle as old
import itertools as IT,json,pathlib,hashlib
orig=old.valid
def strict_expected(rs):
 singleton=[]
 for role in rs:
  if role.get('context',{}).get('kind')!='wrapper' or role.get('center',-1) not in range(4):return False
  if role['kind'] in ('vertex','incoming'):singleton.append((role['kind'],role['center']))
  shape=role.get('shape',role.get('endpoint_shape',{}))
  if not shape.get('upos') or not shape.get('xpos'):return False
  if role['kind']!='vertex' and role.get('relation') in ('','root',None):return False
 return len(singleton)==len(set(singleton))
def strict(rs,obs):
 if not strict_expected(rs) or not orig(rs,obs):return False
 for a,b in IT.combinations(obs,2):
  if a['component_id']==b['component_id'] and a['role']['kind']==b['role']['kind'] and a['role']['center']==b['role']['center']:return False
 return True
old.valid=strict
result=old.generate()
# Add controls not in original finite generic protocol (all cases remain).
r=old.role('vertex',0,0);s=old.role('vertex',0,1)
o=old.observation
extra=[('duplicate-singleton',[r,s],[o(r,'a'),o(s,'b')]),('out-of-domain-center',[old.role('vertex',4,0)],[o(old.role('vertex',4,0),'a')]),('empty-owner',[r],[dict(o(r,'a'),owner_id='')]),('empty-component',[r],[dict(o(r,'a'),component_id='')])]
for name,rs,obs in extra:
 assert not strict(rs,obs)
 result['cases'].append({'id':name,'expected_roles':rs,'observations':obs,'valid':False,'expected_partition':None})
result['schema']='a9v-authored-source-realizable-owner-oracle-v2'
result['summary']['cases']+=len(extra);result['summary']['invalid']+=len(extra)
p=pathlib.Path(__file__).with_name('AUTHORED-STRICT-OWNER-FIXTURES.json');body=(old.canonical(result)+'\n').encode()
if p.exists():assert p.read_bytes()==body
else:
 with p.open('xb') as f:f.write(body)
print(old.canonical(result['summary']),hashlib.sha256(body).hexdigest())
