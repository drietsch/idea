#!/usr/bin/env python3
"""Label/program-opaque CLEVR-Humans TRAIN + exact CLEVR TRAIN scene preflight.
Development feasibility only: no human answer token semantics, no model invocation or row selection.
"""
import collections,gzip,json,math,os,pathlib,re,sys
from range_transport import H,C,sha_file,json_once,require,HERE,META
WS=b' \t\r\n'; CLOSED_LEDGER='81cded60d1ddae6fd10ecd97c8b79b51e41b960b711a76b94632ac4aa1f98f5e'; LEDGER_COUNTS=(6925997,3558990)
SHAPES={'cube','cylinder','sphere'};COLORS={'blue','brown','cyan','gray','green','purple','red','yellow'};MATERIALS={'metal','rubber'};SIZES={'large','small'}
OBJ_KEYS={'shape','color','material','size','3d_coords','pixel_coords','rotation'};SCENE_KEYS={'split','image_index','image_filename','objects','directions','relationships'}
DIRS={'left','right','front','behind','above','below'};RELS={'left','right','front','behind'}
Q_REQUIRED={'question','image_index','answer'};Q_OPTIONAL={'image_filename','question_index','question_id','split','program','question_family_index'}
SALT='idea-a9p-clevr-humans-train-image-partition-v1-2026-12-25'; PRIM=re.compile(rb'(?:true|false|null|-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?)\Z')

def unique(pairs):
 d={}
 for k,v in pairs:
  if k in d:raise ValueError('duplicate JSON key')
  d[k]=v
 return d
def dec(b):return json.loads(b,object_pairs_hook=unique,parse_constant=lambda _:(_ for _ in ()).throw(ValueError('nonfinite JSON value')))
def ws(b,i,end):
 while i<end and b[i] in WS:i+=1
 return i
def string_end(b,i,end):
 require(i<end and b[i]==34,'expected string boundary');i+=1
 while i<end:
  c=b[i]
  if c==34:return i+1
  if c==92:
   i+=1;require(i<end,'unterminated escape')
   if b[i]==117:require(i+4<end and all(x in b'0123456789abcdefABCDEF' for x in b[i+1:i+5]),'invalid unicode escape');i+=4
   else:require(b[i] in b'"\\/bfnrt','invalid JSON escape')
  else:require(c>=32,'control byte in string')
  i+=1
 raise ValueError('unterminated string')
def value_end(b,i,end):
 require(i<end,'missing JSON value')
 if b[i]==34:return string_end(b,i,end)
 if b[i] in b'[{':
  stack=[]
  while i<end:
   c=b[i]
   if c==34:i=string_end(b,i,end);continue
   if c in b'[{':stack.append(c)
   elif c in b']}':
    require(bool(stack) and (stack.pop(),c) in ((91,93),(123,125)),'unbalanced value')
    if not stack:return i+1
   i+=1
  raise ValueError('unterminated compound')
 j=i
 while j<end and b[j] not in WS+b',]}':j+=1
 require(bool(PRIM.fullmatch(b[i:j])),'invalid primitive JSON token boundary');return j

def fields(b,start,end):
 """Only field-name keys decoded; all value payloads remain offsets until explicitly selected."""
 i=ws(b,start,end);require(i<end and b[i]==123,'expected JSON object');i+=1;out={};i=ws(b,i,end)
 if i<end and b[i]==125:
  require(ws(b,i+1,end)==end,'object trailing bytes');return out
 while i<end:
  j=string_end(b,i,end);k=dec(b[i:j]);i=ws(b,j,end);require(type(k)==str and k not in out and i<end and b[i]==58,'duplicate key or colon missing');i=ws(b,i+1,end);j=value_end(b,i,end);out[k]=(i,j);i=ws(b,j,end)
  require(i<end,'unclosed object')
  if b[i]==125:require(ws(b,i+1,end)==end,'object trailing bytes');return out
  require(b[i]==44,'invalid object delimiter');i=ws(b,i+1,end);require(i<end and b[i]!=125,'object trailing comma')
 raise ValueError('unclosed object')
def array_rows(b,start,end):
 i=ws(b,start,end);require(i<end and b[i]==91,'expected row array');i=ws(b,i+1,end)
 if i<end and b[i]==93:require(ws(b,i+1,end)==end,'array trailing bytes');return
 while i<end:
  j=value_end(b,i,end);yield i,j;i=ws(b,j,end);require(i<end,'unclosed row array')
  if b[i]==93:require(ws(b,i+1,end)==end,'array trailing bytes');return
  require(b[i]==44,'invalid array delimiter');i=ws(b,i+1,end);require(i<end and b[i]!=93,'array trailing comma')
 raise ValueError('unclosed row array')
def decode_selected(b,f,names):return {k:dec(b[s:e]) for k,(s,e) in f.items() if k in names}
def root_array(b,key,require_info):
 f=fields(b,0,len(b));require(key in f and set(f)<={key,'info'} and (not require_info or 'info' in f),'unexpected root member schema')
 info={}
 if 'info' in f:
  ff=fields(b,*f['info']);require(set(ff)<={'split','date','version','license'},'unexpected info metadata key');info=decode_selected(b,ff,{'split','date','version','license'})
  require(all(type(v)==str for v in info.values()),'invalid info metadata value')
  if 'split' in info:require(info['split']=='train','nontrain root split refused')
  if 'license' in info:
   lic=''.join(c for c in info['license'].casefold() if c.isalnum());require(lic in ('creativecommonsattributionccby40','ccby40','creativecommonsattribution40international'), 'source license conflict')
  if require_info:require(info.get('split')=='train' and info.get('version')=='1.0' and 'license' in info,'scene source version/split/license not explicit')
 return f[key],info

def number(x):return type(x) in (int,float) and math.isfinite(x)
def vector(x):return type(x)==list and len(x)==3 and all(number(v) for v in x)
def validate_scene(b,s,e):
 f=fields(b,s,e);require(set(f)==SCENE_KEYS,'scene field schema mismatch')
 a=decode_selected(b,f,{'split','image_index','image_filename','directions','relationships'});i=a['image_index'];name=a['image_filename']
 require(a['split']=='train' and type(i)==int and 0<=i<70000 and name==f'CLEVR_train_{i:06d}.png','scene image identity/split mismatch')
 objs=[]
 for start,stop in array_rows(b,*f['objects']):
  ff=fields(b,start,stop);require(set(ff)==OBJ_KEYS,'object schema mismatch')
  o=decode_selected(b,ff,OBJ_KEYS);require(o['shape'] in SHAPES and o['color'] in COLORS and o['material'] in MATERIALS and o['size'] in SIZES,'unknown literal object attributes')
  require(vector(o['3d_coords']) and vector(o['pixel_coords']) and number(o['rotation']),'object coordinate/rotation invalid')
  objs.append({k:o[k] for k in ('shape','color','material','size')})
 n=len(objs);require(3<=n<=10,'declared 3..10 scene object bound violated')
 d=a['directions'];r=a['relationships'];require(type(d)==dict and set(d)==DIRS and all(vector(v) for v in d.values()),'direction vector schema mismatch')
 require(type(r)==dict and set(r)==RELS,'scene relation schema mismatch')
 for rel,rows in r.items():
  require(type(rows)==list and len(rows)==n,'relation rows incomplete')
  for j,targets in enumerate(rows):
   require(type(targets)==list and all(type(k)==int and 0<=k<n and k!=j for k in targets) and targets==sorted(set(targets)),'invalid relation local IDs')
 for x,y in [('left','right'),('front','behind')]:
  require(all((j in r[x][i])==(i in r[y][j]) for i in range(n) for j in range(n)),'inverse relation metadata inconsistent')
 return i,name,objs

def question(b,s,e,ord,artifact):
 f=fields(b,s,e);require(Q_REQUIRED<=set(f) and set(f)<=Q_REQUIRED|Q_OPTIONAL,'unexpected Human question schema')
 # Answer/program/family payloads are deliberately never passed to JSON decoder.
 a=decode_selected(b,f,{'question','image_index','image_filename','question_index','question_id','split'});q=a['question'];i=a['image_index']
 require(type(q)==str and q.strip() and len(q.encode('utf-8'))<=8192 and type(i)==int and 0<=i<70000,'invalid source question or train image index')
 if 'split' in a:require(a['split']=='train','nontrain question refused')
 if 'image_filename' in a:require(a['image_filename']==f'CLEVR_train_{i:06d}.png','question image filename/index mismatch')
 for k in ('question_index','question_id'):
  if k in a:require(type(a[k]) in (int,str) and str(a[k]) and len(str(a[k]))<=128,'malformed source question ID')
 id_=f'clevr-humans:train:{artifact}:ordinal:{ord}'
 return {'ordinal':ord,'row_id':id_,'image_index':i,'question':q,'source_id_fields':{k:str(a[k]) for k in ('question_index','question_id') if k in a},'program_field_present':'program' in f,'answer_field_present':True,'raw_row_sha256':H(b[s:e]),'byte_start':s,'byte_end':e}

def group_id(i):return f'clevr-v1.0:train:image:{i:06d}'
def partition(g):return 'reserved_confirmation' if int(H((SALT+'\x00'+g).encode()),16)%5==0 else 'acquisition'
def norm_hashes(x):return {H(n.encode()) for n in (''.join(x.casefold().split()),''.join(c for c in x.casefold() if c.isalnum())) if n}
# Narrow supplied whole-scene layout; no learned grammar claim.
FRAME=re.compile(r'^how\s+many\s+(?P<body>(?:[a-z]+\s+){0,3}(?:objects|cubes|cylinders|spheres))(?:\s+(?P<tail>are\s+there|are\s+in\s+the\s+(?:image|scene|picture)))?\s*\??$',re.I|re.ASCII)
HEADS={'objects':None,'cubes':'cube','cylinders':'cylinder','spheres':'sphere'}
ATTR={**{x:'color' for x in COLORS},**{x:'size' for x in SIZES},**{x:'material' for x in MATERIALS}}
def lexical(text):
 s=text.strip();m=FRAME.fullmatch(s)
 if not m:return None
 tok=m.group('body').casefold().split();head=tok[-1]
 if head not in HEADS or any(x not in ATTR for x in tok[:-1]):return None
 ks=[ATTR[x] for x in tok[:-1]]
 if len(set(ks))!=len(ks):return None
 a={k:v for k,v in zip(ks,tok[:-1])}
 if HEADS[head]:a['shape']=HEADS[head]
 tail=' '.join((m.group('tail') or '').casefold().split())
 return {'attributes':a,'literal_head':head,'modifier_order':ks,'frame':'bare_count' if not tail else tail.replace(' ','_'),'normalized_surface':' '.join(s.casefold().rstrip('?').split())}
def members(objs,attrs):
 universe=set(range(len(objs)));direct={i for i,o in enumerate(objs) if all(o.get(k)==v for k,v in attrs.items())};indexed=universe.copy()
 for k,v in attrs.items():indexed &= {i for i,o in enumerate(objs) if o[k]==v}
 require(indexed==direct and direct<=universe,'independent membership replay mismatch');return sorted(direct)

def ledger_matches(path,text_targets,id_targets,expected=(6925997,3558990)):
 """Stream only exact prior closed hash arrays; no A9k population or raw source."""
 hit={'text':set(),'id':set()};count={'text':0,'id':0};state=None;buf=b'';base=0;last=0
 pat=re.compile(rb'"text_sha256"\s*:\s*\[|"id_sha256"\s*:\s*\[|"([0-9a-f]{64})"|\]')
 with gzip.open(path,'rb') as f:
  while True:
   x=f.read(1024*1024);buf+=x;safe=len(buf) if not x else max(0,len(buf)-128)
   for m in pat.finditer(buf):
    e=base+m.end()
    if m.end()>safe:break
    if e<=last:continue
    last=e;tok=m.group()
    if tok.startswith(b'"text_sha256"'):require(state is None,'ledger nested hash array');state='text'
    elif tok.startswith(b'"id_sha256"'):require(state is None,'ledger nested hash array');state='id'
    elif tok==b']':state=None
    elif state is not None:
     h=m.group(1).decode();count[state]+=1
     if h in (text_targets if state=='text' else id_targets):hit[state].add(h)
   if not x:break
   cut=max(0,safe-128);buf=buf[cut:];base+=cut
 require((count['text'],count['id'])==expected,'closed ledger exact hash counts mismatch')
 return hit,count

def feasibility(rows,key):
 groups=collections.defaultdict(dict)
 for r in rows:
  k=r[key];g=r['group_id'];v=(r['partition'],r['count'])
  if g in groups[k]:require(groups[k][g]==v,'cohort disagrees on same image count')
  groups[k][g]=v
 out=[]
 for k,gs in groups.items():
  a=collections.Counter(c for part,c in gs.values() if part=='acquisition');r=collections.Counter(c for part,c in gs.values() if part=='reserved_confirmation')
  out.append({'cohort_sha256':k,'acquisition_groups':sum(a.values()),'reserved_groups':sum(r.values()),'acquisition_count_bins':dict(sorted(a.items())),'reserved_count_bins':dict(sorted(r.items())),'minimal_multi_bin_feasible':len(a)>=2 and bool(r),'zero_and_multi_bin_feasible':0 in a and len(a)>=3 and len(r)>=2,'full_declared_answer_domain_available':set(a)==set(range(11)),'all_bins_at_least_two_acquisition_groups':bool(a) and min(a.values())>=2})
 return sorted(out,key=lambda x:(-len(x['acquisition_count_bins']),-x['acquisition_groups'],x['cohort_sha256']))

def scan(auth,transport,out,ledger):
 a=dec(auth.read_bytes());trp=transport/'TRAIN-MEMBER-TRANSPORT-RECEIPT.json';tr=dec(trp.read_bytes());meta=dec(META.read_bytes())
 require(a.get('schema')=='idea-a9p-label-blind-train-preflight-authorization-v1' and a.get('root_authorized_label_blind_train_scan') is True and a.get('answer_decode_authorized') is False and a.get('functional_program_decode_authorized') is False and a.get('validation_test_member_access_authorized') is False and a.get('a9k_population_access_authorized') is False,'missing exact label-blind scan authorization')
 require(a.get('transport_receipt_sha256')==sha_file(trp) and a.get('scanner_source_sha256')==sha_file(pathlib.Path(__file__).resolve()) and a.get('protocol_sha256')==sha_file(HERE/'PROTOCOL.md') and a.get('source_metadata_sha256')==sha_file(META) and a.get('source_only_freeze_archive_sha256')==tr['source_only_freeze_archive_sha256'],'source/freeze/transport pin mismatch')
 require(tr['schema']=='idea-a9p-train-only-exact-member-receipt-v1' and tr['source_metadata_sha256']==sha_file(META) and tr['validation_test_member_data_read'] is False and tr['synthetic_question_member_data_read'] is False and tr['answer_functional_program_decoded'] is False and set(tr['members'])=={'human_train','scene_train'},'not exact train-only transport')
 require(a.get('prior_closed_ledger_sha256')==CLOSED_LEDGER and sha_file(ledger)==CLOSED_LEDGER,'wrong prior closed exposure ledger')
 raw={}
 for role,r in tr['members'].items():
  p=transport/r['file'];require(r['selected_member']['name'] in meta['transport'][role]['allowed_train_member_paths'] and r['other_member_data_read'] is False and r['crc32_verified'] is True and r['whole_archive_fetched'] is False and sha_file(p)==r['raw_member_sha256'] and p.stat().st_size==r['raw_bytes'],'exact authorized raw train member mismatch');raw[role]=p.read_bytes()
 out.mkdir(mode=0o700,parents=True,exist_ok=False)
 b=raw['scene_train'];arr,info=root_array(b,'scenes',True);scene={};hist=collections.Counter();attrs={k:collections.Counter() for k in ('shape','color','size','material')};scene_registry=[];total=0
 for ord,(s,e) in enumerate(array_rows(b,*arr)):
  try:
   i,name,objs=validate_scene(b,s,e);require(i not in scene,'duplicate scene image ID');sh=H(b[s:e]);g=group_id(i);scene[i]=(name,objs,sh);hist[len(objs)]+=1;total+=len(objs)
   for o in objs:
    for k in attrs:attrs[k][o[k]]+=1
   scene_registry.append({'image_id_sha256':H(g.encode()),'image_filename_sha256':H(name.encode()),'scene_raw_sha256':sh,'byte_start':s,'byte_end':e,'objects':len(objs),'partition':partition(g)})
  except Exception as ex:raise RuntimeError('scene metadata gate failed at ordinal '+str(ord)+': '+type(ex).__name__) from None
 require(set(scene)==set(range(70000)) and sum(hist.values())==70000 and total==sum(k*v for k,v in hist.items()) and all(sum(v.values())==total for v in attrs.values()),'complete source scene denominator/count reconciliation failed')
 b=raw['human_train'];arr,qinfo=root_array(b,'questions',False);artifact=tr['members']['human_train']['raw_member_sha256'];questions=[];lexrows=[];text_hash=set();id_hash=set();source_fields=collections.defaultdict(set);seen_groups=set();program_fields=0
 for ord,(s,e) in enumerate(array_rows(b,*arr)):
  try:
   q=question(b,s,e,ord,artifact);idx=q['image_index'];require(idx in scene,'Human question image missing from exact train scene population');name,objs,sh=scene[idx];g=group_id(idx);part=partition(g);seen_groups.add(g);program_fields+=q['program_field_present']
   for k,v in q['source_id_fields'].items():require(v not in source_fields[k],'duplicate optional question identifier');source_fields[k].add(v)
   th=norm_hashes(q['question']);rid=H(q['row_id'].encode());gid=H(g.encode());aliases={rid,gid,H(('clevr-humans:train:ordinal:'+str(ord)).encode()),H(('clevr-v1.0:train:filename:'+name).encode()),H(('clevr-v1.0:train:scene:'+sh).encode())}|{H(('clevr-humans:train:'+k+':'+v).encode()) for k,v in q['source_id_fields'].items()};text_hash|=th;id_hash|=aliases
   l=lexical(q['question']);record={'row_id_sha256':rid,'group_id_sha256':gid,'row_id':q['row_id'],'group_id':g,'image_filename_sha256':H(name.encode()),'scene_raw_sha256':sh,'question_raw_sha256':H(q['question'].encode()),'question_normalized_hashes':sorted(th),'id_alias_sha256':sorted(aliases),'partition':part,'raw_row_sha256':q['raw_row_sha256'],'question_byte_start':q['byte_start'],'question_byte_end':q['byte_end'],'lexically_eligible_for_supplied_count_layout':l is not None,'program_field_present_opaque':q['program_field_present']}
   questions.append(record)
   if l:
    mem=members(objs,l['attributes']);exact=H(q['question'].encode());form=H(l['normalized_surface'].encode());layout=H(C({'attributes':l['attributes'],'modifier_order':l['modifier_order'],'literal_head':l['literal_head'],'frame':l['frame']}));lexrows.append({**record,'exact_surface_cohort':exact,'normalized_form_cohort':form,'supplied_layout_cohort':layout,'attributes':l['attributes'],'count':len(mem),'complete_object_count':len(objs),'members_local_indices':mem,'scope':'supplied_whole_scene_count_hypothesis'})
  except Exception as ex:raise RuntimeError('Human question metadata gate failed at ordinal '+str(ord)+': '+type(ex).__name__) from None
 require(len(questions)==17817 and len({r['row_id_sha256'] for r in questions})==17817,'complete Human TRAIN denominator mismatch')
 # All 70,000 scenes were inspected as metadata; include their source identity aliases.
 for r in scene_registry:id_hash.update([r['image_id_sha256'],r['image_filename_sha256'],H(('clevr-v1.0:train:scene:'+r['scene_raw_sha256']).encode())])
 hits,counts=ledger_matches(ledger,text_hash,id_hash,LEDGER_COUNTS);prior_rows=0;prior_groups=set()
 for r in questions:
  hit=bool(set(r['question_normalized_hashes'])&hits['text'] or set(r['id_alias_sha256'])&hits['id']);r['prior_exposure_hit']=hit
  if hit:prior_rows+=1;prior_groups.add(r['group_id'])
 prior_by_id={r['row_id_sha256']:r['prior_exposure_hit'] for r in questions}
 for r in lexrows:r['prior_exposure_hit']=prior_by_id[r['row_id_sha256']]
 f={k:feasibility(lexrows,k) for k in ('exact_surface_cohort','normalized_form_cohort','supplied_layout_cohort')}
 def agg(xs):return {'cohorts':len(xs),'minimal_multi_bin_feasible':sum(x['minimal_multi_bin_feasible'] for x in xs),'zero_and_multi_bin_feasible':sum(x['zero_and_multi_bin_feasible'] for x in xs),'full_declared_answer_domain_available':sum(x['full_declared_answer_domain_available'] for x in xs),'max_acquisition_bins':max((len(x['acquisition_count_bins']) for x in xs),default=0),'max_reserved_bins':max((len(x['reserved_count_bins']) for x in xs),default=0)}
 summary={'schema':'idea-a9p-clevr-humans-train-label-blind-feasibility-v1','source_scene_rows':len(scene),'scene_objects':total,'scene_object_count_histogram':dict(sorted(hist.items())),'scene_object_bounds_observed':[min(hist),max(hist)],'declared_complete_scene_object_domain_max':10,'attribute_histograms':{k:dict(sorted(v.items())) for k,v in attrs.items()},'source_human_rows':len(questions),'source_human_image_groups':len(seen_groups),'all_human_questions_joined_train_scenes':True,'optional_program_fields_present_opaque':program_fields,'source_question_id_field_counts':{k:len(v) for k,v in source_fields.items()},'lexical_count_layout_rows':len(lexrows),'lexical_count_layout_image_groups':len({r['group_id'] for r in lexrows}),'lexical_partition_counts':dict(collections.Counter(r['partition'] for r in lexrows)),'count_bin_histogram':dict(sorted(collections.Counter(r['count'] for r in lexrows).items())),'cohort_feasibility':{k:agg(v) for k,v in f.items()},'prior_exposure_rows':prior_rows,'prior_exposure_image_groups':len(prior_groups),'prior_text_hash_hits':len(hits['text']),'prior_id_hash_hits':len(hits['id']),'closed_ledger_sha256':CLOSED_LEDGER,'development_only':True,'model_invoked':False,'candidate_selection_executed':False,'answer_functional_program_decoded':False,'validation_test_data_accessed':False,'human_answer_semantics_learned':False}
 def rowsfile(name,rows):
  fd=os.open(out/name,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
  with os.fdopen(fd,'wb') as stream:
   for r in rows:stream.write(C(r)+b'\n')
 rowsfile('SCENE-REGISTRY-private.jsonl',scene_registry);rowsfile('HUMAN-QUESTION-REGISTRY-private.jsonl',questions);rowsfile('LEXICAL-FEASIBILITY-private.jsonl',lexrows);json_once(out/'COHORT-FEASIBILITY-private.json',f);json_once(out/'SUMMARY.json',summary)
 json_once(out/'TRAIN-EXPOSURE-DELTA.json',{'scope':'all decoded CLEVR-Humans exact TRAIN question hashes + complete CLEVR TRAIN scene ID/digest aliases; no answer/eval/program values, no heldout, no A9k population','source_member_sha256':{k:v['raw_member_sha256'] for k,v in tr['members'].items()},'text_sha256':sorted(text_hash),'id_sha256':sorted(id_hash),'prior_text_hit_count':len(hits['text']),'prior_id_hit_count':len(hits['id'])})
 manifest={'schema':'idea-a9p-label-blind-train-preflight-manifest-v1','transport_receipt_sha256':sha_file(trp),'authorization_sha256':sha_file(auth),'source_metadata_sha256':sha_file(META),'scanner_source_sha256':sha_file(pathlib.Path(__file__).resolve()),'files':{p.name:sha_file(p) for p in out.iterdir()},'answers_decoded':False,'functional_programs_decoded':False,'candidate_selection_executed':False}
 json_once(out/'PREFLIGHT-MANIFEST.json',manifest);print(json.dumps(summary,sort_keys=True));return summary
if __name__=='__main__':
 if len(sys.argv)!=5:raise SystemExit('train_scan.py ROOT_SCAN_AUTH EXACT_TRAIN_TRANSPORT PRIVATE_OUT CLOSED_PRIOR_LEDGER')
 scan(*map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:]))
