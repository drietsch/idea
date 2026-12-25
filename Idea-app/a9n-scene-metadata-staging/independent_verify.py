#!/usr/bin/env python3
"""Independent column-wise check of scene metadata; no whole-row JSON decoding."""
import collections, hashlib, json, pathlib, re, sys
sha=lambda x:hashlib.sha256(x).hexdigest()
canon=lambda x:json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()
SCENE=re.compile(rb'"structured_rep"\s*:\s*\[')
ID=re.compile(rb'"identifier"\s*:\s*"([0-9]+-[0-3])"')
# Dedicated scene extraction, not the general scanner. JSON decoder begins at '['
# and terminates after the scene array. It never decodes another column.
def scene_column(line):
 m=SCENE.search(line)
 if not m or len(SCENE.findall(line))!=1:raise ValueError('unique scene field required')
 # For the pinned source scene schema, legal values use ASCII only. Find only the
 # complete outer array, so opaque following fields never enter decoder text.
 i=m.end()-1; start=i;depth=0;quoted=False;escaped=False
 for i in range(start,len(line)):
  c=line[i]
  if quoted:
   if escaped:escaped=False
   elif c==92:escaped=True
   elif c==34:quoted=False
  elif c==34:quoted=True
  elif c==91:depth+=1
  elif c==93:
   depth-=1
   if depth==0:return json.loads(line[start:i+1])
 raise ValueError('unterminated scene')
def run(root):
 train=root/'Phase40-preflight/train.json'; expected='4232e234aa1a9765206c578e60b370230d9ec07517a2b0d8973acc0176c399e2'
 if sha(train.read_bytes())!=expected or train.stat().st_size!=10434205:raise ValueError('transport mismatch')
 p=root/'Idea-app/a9n-scene-metadata-private'; result=json.loads((p/'METADATA-SUMMARY.json').read_bytes()); reg=p/'SCENE-REGISTRY-private.jsonl'
 if sha(reg.read_bytes())!=result['scene_registry_sha256']:raise ValueError('registry transport mismatch')
 h={k:collections.Counter() for k in ('boxes','box_objects','total_objects','types','colors','sizes','x_loc','y_loc')}; n=0
 with train.open('rb') as raw,reg.open('rb') as receipt:
  for line,rline in zip(raw,receipt,strict=True):
   matches=ID.findall(line)
   if len(matches)!=1:raise ValueError('unique identifier column required')
   oid=matches[0]; g=oid.split(b'-')[0];s=scene_column(line); r=json.loads(rline);n+=1
   ns=[len(b) for b in s]
   if r!={'identifier_sha256':sha(oid),'presentation_sha256':sha(g),'scene_sha256':sha(canon(s)),'box_object_counts':ns}:raise ValueError('scene digest or ID receipt mismatch')
   h['boxes'][len(s)]+=1;h['box_objects'].update(ns);h['total_objects'][sum(ns)]+=1
   if len(s)!=3 or any(k>8 for k in ns):raise ValueError('scene limit mismatch')
   for b in s:
    for o in b:
     if sorted(o)!=['color','size','type','x_loc','y_loc']:raise ValueError('object keys')
     if o['type'] not in ('circle','square','triangle') or o['color'] not in ('Black','Yellow','#0099ff'):raise ValueError('attribute')
     if type(o['size'])!=int or o['size'] not in (10,20,30):raise ValueError('size')
     for co in ('x_loc','y_loc'):
      if type(o[co])!=int or o[co]<0 or o[co]+o['size']>100:raise ValueError('coordinates')
     for k,v in [('types',o['type']),('colors',o['color']),('sizes',o['size']),('x_loc',o['x_loc']),('y_loc',o['y_loc'])]:h[k][v]+=1
 if n!=12410 or any({str(k):v for k,v in c.items()}!=result['histograms'][a] for a,c in h.items()):raise ValueError('independent histogram mismatch')
 print(json.dumps({'schema':'a9n-independent-metadata-audit-v1','rows':n,'exact_scene_receipts':n,'all_histograms_match':True,'source_sha256':expected,'scene_registry_sha256':result['scene_registry_sha256'],'sentence_label_eval_decoded':False,'candidate_selection_executed':False},sort_keys=True))
if __name__=='__main__':run(pathlib.Path.cwd())
