#!/usr/bin/env python3
"""Exact prior-exposed NLVR train scene metadata; sentence/label/evals never decoded."""
import collections, hashlib, json, os, pathlib, re, sys
ROOT=pathlib.Path('.').resolve()
PINS={
 'Phase40-preflight/train.json':'4232e234aa1a9765206c578e60b370230d9ec07517a2b0d8973acc0176c399e2',
 'Phase40-preflight/SOURCE.md':'bc3fc9798052bff28a91c49bcd260fb14742dd546f6ad5720fd79eb8f6a53215',
 'Phase40-preflight/LICENSE-source.md':'2cf54308df8230bd3e9f61c479416445c4775f26dd751906a29f0de170a95adf',
 'Idea-app/a9j-human-intake-private/ALL-SOURCE-REGISTRY-private.jsonl':'c2fdd7c94de1060f2be76b009fe467d4b9a221296e8b40f6692bdc2dae119bc7'}
ROW_KEYS={'sentence','identifier','directory','label','structured_rep','evals'}
SELECT={'identifier','directory','structured_rep'}
OBJ_KEYS={'type','color','size','x_loc','y_loc'}
SHAPES={'circle','square','triangle'}; COLORS={'Black','Yellow','#0099ff'}; SIZES={10,20,30}
WS=b' \t\r\n'
def sha(b): return hashlib.sha256(b).hexdigest()
def canon(x): return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False).encode()
def unique(pairs):
 d={}
 for k,v in pairs:
  if k in d: raise ValueError('duplicate key')
  d[k]=v
 return d
def ws(b,i):
 while i<len(b) and b[i] in WS:i+=1
 return i
def string_end(b,i):
 if b[i]!=34: raise ValueError('expected JSON string')
 i+=1
 while i<len(b):
  if b[i]==34:return i+1
  if b[i]==92:i+=2
  else:i+=1
 raise ValueError('unterminated string')
def value_end(b,i):
 """Byte-level boundaries only: skipped semantics are never decoded or materialized."""
 if b[i]==34:return string_end(b,i)
 if b[i] in b'[{':
  stack=[]
  while i<len(b):
   c=b[i]
   if c==34:i=string_end(b,i);continue
   if c in b'[{':stack.append(c)
   elif c in b']}':
    if not stack or (stack.pop(),c) not in ((91,93),(123,125)):raise ValueError('unbalanced value')
    if not stack:return i+1
   i+=1
  raise ValueError('unterminated compound')
 while i<len(b) and b[i] not in WS+b',}':i+=1
 return i
def select_row(line):
 """No json.loads of whole rows; no sentence, label, evals value escapes this function."""
 i=ws(line,0); assert line[i]==123;i+=1
 fields={}; seen=set()
 while 1:
  i=ws(line,i)
  if line[i]==125:i+=1;break
  j=string_end(line,i); k=json.loads(line[i:j]);i=ws(line,j)
  if k in seen or line[i]!=58:raise ValueError('duplicate field or missing colon')
  seen.add(k);i=ws(line,i+1);j=value_end(line,i)
  if k in SELECT:fields[k]=json.loads(line[i:j],object_pairs_hook=unique)
  i=ws(line,j)
  if line[i]==44:i+=1;continue
  if line[i]==125:i+=1;break
  raise ValueError('invalid row delimiter')
 if ws(line,i)!=len(line) or seen!=ROW_KEYS or set(fields)!=SELECT:raise ValueError('row schema')
 return fields

def verify_scene(scene):
 if type(scene)!=list or len(scene)!=3:raise ValueError('three explicit box lists required')
 if any(type(box)!=list or len(box)>8 for box in scene):raise ValueError('box schema or declared object cap')
 for box in scene:
  for o in box:
   if type(o)!=dict or set(o)!=OBJ_KEYS:raise ValueError('object field schema')
   if type(o['type'])!=str or o['type'] not in SHAPES or type(o['color'])!=str or o['color'] not in COLORS:raise ValueError('unknown shape/color')
   if any(type(o[k])!=int for k in ('size','x_loc','y_loc')):raise ValueError('non-integral field')
   s=o['size']; x=o['x_loc'];y=o['y_loc']
   if s not in SIZES or not 0<=x<=100-s or not 0<=y<=100-s:raise ValueError('invalid declared coordinate range')
 # identities are position pairs, NOT coordinate/attribute equality
 return {(bi,oi):o for bi,box in enumerate(scene) for oi,o in enumerate(box)}

def scan(out):
 for p,h in PINS.items():
  if sha((ROOT/p).read_bytes())!=h:raise RuntimeError('source metadata pin mismatch: '+p)
 train=ROOT/next(iter(PINS));assert train.stat().st_size==10434205
 registry={}
 for line in (ROOT/next(reversed(PINS))).open('rb'):
  row=json.loads(line,object_pairs_hook=unique); i=row['identifier'];g=row['presentation_group']
  if i in registry:raise ValueError('duplicate registry ID')
  registry[i]=g
 if len(registry)!=12410 or len(set(registry.values()))!=3163:raise ValueError('registry count mismatch')
 seen=set();groups=collections.defaultdict(list);hist={k:collections.Counter() for k in ('boxes','box_objects','total_objects','types','colors','sizes','x_loc','y_loc')}
 independent_hist=collections.Counter(); independent_box=collections.Counter(); independent_total=0; positions=0; same_box_attr_dup=0; same_box_loc_dup=0; dirs=collections.Counter()
 scene_hashes=set(); records=[]
 with train.open('rb') as f:
  for n,line in enumerate(f,1):
   try:
    r=select_row(line); i=r['identifier']; d=r['directory']; s=r['structured_rep']
    if type(i)!=str or not re.fullmatch(r'[0-9]+-[0-3]',i) or i in seen or i not in registry:raise ValueError('invalid/duplicate/unregistered ID')
    group=i.split('-')[0]
    if registry[i] not in (group,'train:'+group,'nlvr:train:'+group,'nlvr_v1:train:'+group):raise ValueError('registry group mismatch')
    if type(d) not in (int,str) or not re.fullmatch(r'[0-9]+',str(d)):raise ValueError('directory malformed')
    ids=verify_scene(s);seen.add(i);groups[group].append((i,str(d)));dirs[str(d)]+=1
    hist['boxes'][len(s)]+=1;hist['box_objects'].update(map(len,s));hist['total_objects'][len(ids)]+=1
    independent_hist[sum(map(len,s))]+=1;independent_box.update([len(b) for b in s]); independent_total+=sum(map(len,s));positions+=len(ids)
    for box in s:
     same_box_attr_dup+=len(box)-len({canon(o) for o in box})
     same_box_loc_dup+=len(box)-len({(o['x_loc'],o['y_loc']) for o in box})
    for o in ids.values():
     for source,target in (('type','types'),('color','colors'),('size','sizes'),('x_loc','x_loc'),('y_loc','y_loc')):hist[target][o[source]]+=1
    h=sha(canon(s));scene_hashes.add(h); records.append({'identifier_sha256':sha(i.encode()),'presentation_sha256':sha(group.encode()),'scene_sha256':h,'box_object_counts':list(map(len,s))})
   except Exception as e:raise RuntimeError('metadata validation failed at source row '+str(n)+': '+type(e).__name__+' '+str(e)) from None
 if seen!=set(registry) or len(groups)!=3163 or any(len(v)>4 or len({d for _,d in v})!=1 for v in groups.values()):raise ValueError('presentation group consistency failed')
 if hist['total_objects']!=independent_hist or hist['box_objects']!=independent_box or positions!=independent_total or positions!=sum(k*v for k,v in hist['box_objects'].items()) or positions!=sum(k*v for k,v in hist['total_objects'].items()):raise ValueError('independent counting disagrees')
 if any(sum(hist[k].values())!=positions for k in ('types','colors','sizes','x_loc','y_loc')):raise ValueError('attribute totals mismatch')
 result={'schema':'a9n-nlvr-train-scene-metadata-v1','source_sha256':PINS[next(iter(PINS))], 'source_bytes':train.stat().st_size,'prior_registry_sha256':PINS[next(reversed(PINS))],'rows':len(seen),'presentation_groups':len(groups),'unique_exact_scene_hashes':len(scene_hashes),'complete_scene_validation':True,'label_eval_sentence_decoded':False,'candidate_selection_executed':False,'histograms':{k:dict(sorted(v.items())) for k,v in hist.items()},'bounds':{k:{'min':min(hist[k]),'max':max(hist[k])} for k in ('boxes','box_objects','total_objects','sizes','x_loc','y_loc')},'objects':positions,'same_box_duplicate_exact_object_entries':same_box_attr_dup,'same_box_duplicate_coordinate_entries':same_box_loc_dup,'directory_count':len(dirs),'group_size_histogram':dict(sorted(collections.Counter(map(len,groups.values())).items())),'independent_count_check':True,'scene_registry_sha256':sha(b''.join(canon(x)+b'\n' for x in records))}
 out.mkdir(exist_ok=True,parents=True)
 for name,data in [('METADATA-SUMMARY.json',canon(result)+b'\n'),('SCENE-REGISTRY-private.jsonl',b''.join(canon(x)+b'\n' for x in records))]:
  fd=os.open(out/name,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
  with os.fdopen(fd,'wb') as f:f.write(data)
 print(json.dumps({k:v for k,v in result.items() if k not in ('histograms',)},sort_keys=True));return result
if __name__=='__main__':scan(ROOT/sys.argv[1])
