#!/usr/bin/env python3
"""Independent full-tree/physical-ownership replay, no imports from acquisition scanner.
Inputs pinned previously exposed TRAIN, license and existing wrapper artifact only.
Output private hashes and aggregate counts; no raw source rows in the result.
"""
import argparse,collections as C,hashlib,json,pathlib,re,os
SOURCE='d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143'
LICENSE='b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7'
WRAPPER='9925aaa57006323d845f2a01382eab496590bead480d3e988f546581defd8eeb'
UPOS=set('ADJ ADP ADV AUX CCONJ DET INTJ NOUN NUM PART PRON PROPN PUNCT SCONJ SYM VERB X'.split())
REL=re.compile(r'^[a-z][a-z0-9]*(?::[a-z][a-z0-9]*)*$')
PROTECTED=set("how many much few all any each every both neither either some no none not never here there where inside outside above below left right behind front near far between within visible invisible hidden see seen box boxes whose which who whom what this that these those another same other only except before after unless without under over n't".split())
PROTECTED_REL=set('neg mark case ref acl advcl ccomp xcomp conj cc det nummod obl vocative discourse expl'.split())
PLAIN={'kind':'plain'}
def canon(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
def h(v):return hashlib.sha256(v if isinstance(v,bytes) else v.encode()).hexdigest()
def d(v):return h(canon(v))
def need(ok,reason):
 if not ok:raise ValueError(reason)
def props(s):
 if s=='_':return {}
 pairs=[v.split('=') for v in s.split('|')];need(all(len(p)==2 and p[0] and p[1] for p in pairs),'feature')
 result=dict(pairs);need(len(result)==len(pairs),'feature');return result
def parse(block,doc,wrapper_lookup):
 # Independently parse source as Unicode scalar strings then convert spans to UTF-8 bytes.
 ls=block.decode('utf-8').splitlines();ss=[l[12:] for l in ls if l.startswith('# sent_id = ')];ts=[l[9:] for l in ls if l.startswith('# text = ')]
 need(doc and len(ss)==len(ts)==1 and ss[0] and ts[0],'metadata')
 rows={};multis={};seen=set();text=ts[0]
 for ln in ls:
  if ln.startswith('#'):continue
  x=ln.split('\t');need(len(x)==10 and x[0] not in seen,'row');seen.add(x[0])
  if re.fullmatch(r'[1-9][0-9]*',x[0]):rows[int(x[0])]=(x,h(ln))
  elif re.fullmatch(r'[1-9][0-9]*-[1-9][0-9]*',x[0]):
   a,b=map(int,x[0].split('-'));need(a<b and a not in multis,'range');multis[a]=(b,x,h(ln))
  else:raise ValueError('empty_or_invalid_id')
 n=len(rows);need(n and set(rows)==set(range(1,n+1)),'consecutive')
 heads={};roots=[]
 for i,(x,_) in rows.items():
  need(all(x[j] and x[j]!='_' for j in (1,2,3,4,7)) and re.fullmatch(r'0|[1-9][0-9]*',x[6]),'typed')
  hd=int(x[6]);need(0<=hd<=n and hd!=i and ((hd==0)==(x[7]=='root')),'head')
  heads[i]=hd
  if not hd:roots.append(i)
 need(len(roots)==1,'root')
 # Independent tree reachability: invert every edge and visit once from the unique root.
 childmap={i:[] for i in rows}
 for i,hd in sorted(heads.items()):
  if hd:childmap[hd].append(i)
 frontier=roots[:];visited=set()
 while frontier:
  i=frontier.pop();need(i not in visited,'cycle');visited.add(i);frontier.extend(childmap[i])
 need(len(visited)==n,'disconnected_cycle')
 covered=[]
 for a,(b,_,__) in multis.items():
  need(b<=n,'range');covered.extend(range(a,b+1))
 need(len(set(covered))==len(covered),'overlap')
 # For each physical owner independently verify raw Unicode spans. No projection from an unverified global tree.
 tree=d([rows[i][1] for i in range(1,n+1)]);group=d([SOURCE,doc]);blocksha=h(block);sidsha=h(ss[0]);textsha=h(text)
 identity={'group':group,'sentence_id_sha256':sidsha,'source_text_sha256':textsha,'block_sha256':blocksha,'complete_tree_sha256':tree}
 offsets=[0]
 for c in text:offsets.append(offsets[-1]+len(c.encode()))
 pos=0;prev_no=False;owners={};ctx={};unsupported=set();shape={}
 i=1
 while i<=n:
  wrapper=i in multis
  j,x,parenthash=multis[i] if wrapper else (i,*rows[i])
  a=pos
  while a<len(text) and text[a].isspace():a+=1
  need(not prev_no or pos==a,'spaceafter')
  b=a+len(x[1]);need(x[1] and text[a:b]==x[1],'span')
  pos=b;prev_no='SpaceAfter=No' in x[9].split('|')
  nums=list(range(i,j+1));comps=[dict(zip(('form','lemma','upos','xpos','feats'),rows[k][0][1:6])) for k in nums]
  if len(x[1])>32 or (wrapper and not 2<=len(nums)<=4) or sum(len(c['form'].encode()) for c in comps)>128:unsupported.update(nums)
  exact=''.join(c['form'] for c in comps)==x[1]
  bounds=[0]
  for c in comps:bounds.append(bounds[-1]+len(c['form'].encode()))
  align={'kind':'exact_partition','ranges':[{'start':bounds[k],'end':bounds[k+1]} for k in range(len(nums))]} if exact else {'kind':'virtual_replace_whole'}
  variant={'kind':'wrapper' if wrapper else 'plain','surface':x[1],'components':comps,'alignment':align};vid=d(variant)
  witness={'group':group,'sentence_id_sha256':sidsha,'sentence_sha256':textsha,'block_sha256':blocksha,'parent_row_sha256':parenthash,'span':{'start':offsets[a],'end':offsets[b]},'component_rows':[rows[k][1] for k in nums],'component_ids':nums,'complete_tree_sha256':tree}
  oid=d(witness)
  if wrapper and not set(nums)&unsupported:
   assert vid in wrapper_lookup and wrapper_lookup[vid].get(oid)=={**witness,'id':oid},'missing_exact_wrapper_evidence'
  for ord,k in enumerate(nums):
   own={'id':oid,'span':witness['span'],'parent_row_sha256':parenthash,'complete_tree_sha256':tree,'alignment':align['kind'],'component_span':[offsets[a]+bounds[ord],offsets[a]+bounds[ord+1]] if exact else None}
   owners[k]=own
   ctx[k]={'kind':'wrapper','variant_id':vid,'ordinal':ord,'arity':len(nums),'virtual_component':not exact} if wrapper else PLAIN
  i=j+1
 need(not text[pos:].strip() and len(owners)==n,'span_tail')
 for i,(x,_) in rows.items():
  if not multis:break
  need(x[3] in UPOS and REL.fullmatch(x[7]),'typed_class')
  shape[i]={'upos':x[3],'xpos':x[4],'feats':props(x[5])}
 return rows,heads,childmap,owners,ctx,shape,identity,unsupported,bool(multis)
def make(parsed,ids,mode):
 rows,heads,children,owner,ctx,shape,identity,unsupported,_=parsed
 local={t:j for j,t in enumerate(ids)};vertices=[];edges=[];incctx=[];outctx=[];slots={};groups={};receipts=[]
 def role(i,kind,t,port=None):
  context=ctx[t]
  if context==PLAIN:return
  g=groups.setdefault(owner[t]['id'],{'variant_id':context['variant_id'],'arity':context['arity'],'alignment':owner[t]['alignment'],'roles':[]})
  payload={'kind':kind,'center':i,'context':context}
  if kind=='vertex':payload['shape']=shape[t]
  else:payload.update({k:v for k,v in port.items() if k!='state'})
  g['roles'].append(payload)
 def token(t):
  x,rowhash=rows[t]
  return {'id':t,'row_sha256':rowhash,'shape':shape[t],'lemma_sha256':h(x[2]),'form_sha256':h(x[1]),'head':heads[t],'relation':x[7],'context':ctx[t],'owner':owner[t]}
 for t in ids:
  i=local[t];x,_=rows[t];hd=heads[t];rel=x[7]
  protected=ctx[t]!=PLAIN or x[3] not in ('NOUN','ADJ') or x[2].casefold() in PROTECTED or rel.split(':')[0] in PROTECTED_REL
  lex={'lemma_sha256':h(x[2])}
  if mode=='abstract' and not protected:lex={'slot':i};slots[str(i)]=h(x[2])
  role(i,'vertex',t)
  if hd in local:
   incoming={'state':'consumed','head_vertex':local[hd],'relation':rel};edges.append({'child':i,'head':local[hd],'relation':rel});incctx.append(None)
  elif hd:
   incoming={'state':'open','relation':rel,'endpoint_shape':shape[hd],'child_before_head':t<hd,'adjacent':abs(t-hd)==1}
   incctx.append(ctx[hd]);role(i,'incoming',hd,incoming)
  else:incoming={'state':'root','relation':'root'};incctx.append(None)
  outs=[]
  for ch in children[t]:
   if ch in local:continue
   p={'state':'open','relation':rows[ch][0][7],'endpoint_shape':shape[ch],'child_before_head':ch<t,'adjacent':abs(ch-t)==1}
   outs.append((p,ctx[ch]));role(i,'outbound',ch,p)
  outs.sort(key=canon);outctx.append([c for p,c in outs])
  vertices.append({'vertex':i,'shape':shape[t],'lexical':lex,'protected':protected,'incoming':incoming,'outbound_open':[p for p,c in outs],'outbound_state':'open' if outs else 'closed_complete_basic_star'})
  receipts.append({'center':token(t),'governor':token(hd) if hd else None,'all_basic_children':[token(c) for c in children[t]]})
 if mode=='abstract' and not slots:return None
 # Equal owner descriptions retain full multiplicity; alpha-equivalent groups only.
 part=sorted([{**g,'roles':sorted(g['roles'],key=canon)} for g in groups.values()],key=canon)
 need(bool(part),'internal_plain_projection')
 body={'kind':'root_singleton' if len(ids)==1 else 'edge','vertices':vertices,'edges':edges,'order_pairs':[] if len(ids)==1 else [{'before':0,'after':1,'adjacent':ids[1]-ids[0]==1}],'abstraction':mode,'scope':'unresolved','semantic_claim':False,'complete_basic_stars_only':True}
 legacy={'body':body,'contexts':[ctx[t] for t in ids],'incoming_contexts':incctx,'outbound_contexts':outctx}
 fragment={**legacy,'owner_partition':part}
 witness={'fragment_sha256':d(fragment),**identity,'original_mapping':list(ids),'slot_lemma_sha256':slots,'complete_star_receipts':receipts}
 return d(fragment),d(legacy),witness,fragment
def scan(train,lookup):
 stats=C.Counter();reasons=C.Counter();docs=set();seen=set();catalog={};doc=None;denominator=[];projection_counts=C.Counter()
 for b in train.split(b'\n\n'):
  if not b.strip():continue
  stats['blocks']+=1
  for line in b.splitlines():
   if line.startswith(b'# newdoc id = '):doc=line[14:].decode();docs.add(doc)
  # Validity globally checked irrespective of wrapper or block length.
  den={'block_sha256':h(b),'status':'invalid','projections':[]};denominator.append(den)
  try:p=parse(b,doc,lookup)
  except (ValueError,UnicodeDecodeError) as e:
   reason=str(e) if not isinstance(e,UnicodeDecodeError) else 'utf8';reasons[reason]+=1;den['reason']=reason;continue
  rows,hd,children,owners,ctx,shape,identity,unsupported,has_wrapper=p
  sid=identity['sentence_id_sha256'];need(sid not in seen,'duplicate_sid');seen.add(sid)
  stats['valid_blocks']+=1
  if not has_wrapper:stats['valid_no_wrapper']+=1;den['status']='no_wrapper';continue
  den['status']='eligible';den['basic_tokens']=len(rows);den['complete_tree_sha256']=identity['complete_tree_sha256'];stats['valid_wrapper_blocks']+=1;stats['valid_wrapper_tokens']+=len(rows)
  for t,head in sorted(hd.items()):
   ids=(t,) if not head else tuple(sorted((t,head)))
   touched=set(ids)
   for i in ids:
    if hd[i]:touched.add(hd[i])
    touched.update(children[i])
   stats['all_wrapper_block_projections']+=1
   if touched&unsupported:
    stats['unsupported_touched_projection']+=1;projection_counts['unsupported_touched']+=2
    den['projections'].extend({'source_ids':list(ids),'mode':m,'status':'unsupported_touched'} for m in ('literal','abstract'));continue
   if all(ctx[i]==PLAIN for i in touched):
    stats['plain_only_projection']+=1;projection_counts['plain_only']+=2
    den['projections'].extend({'source_ids':list(ids),'mode':m,'status':'plain_only'} for m in ('literal','abstract'));continue
   stats['eligible_projection']+=1
   if any(len(children[i])+int(bool(hd[i]))>15 for i in ids):stats['degree_unplaceable_projection']+=1
   if len(rows)>16:stats['long_source_eligible_projection']+=1
   for mode in ('literal','abstract'):
    z=make(p,ids,mode)
    if z is None:
     projection_counts['no_abstract_slot']+=1;den['projections'].append({'source_ids':list(ids),'mode':mode,'status':'no_abstract_slot'});continue
    fid,legacy,w,fragment=z
    projection_counts['projected']+=1
    den['projections'].append({'source_ids':list(ids),'mode':mode,'status':'projected','body_sha256':fid,'witness_sha256':d(w),'legacy_body_sha256':legacy,'legacy_witness_sha256':d({**w,'fragment_sha256':legacy})})
    s=catalog.setdefault(fid,{'legacy_id':legacy,'fragment':fragment,'members':{}})
    need(s['fragment']==fragment,'body_collision')
    # Source mapping tuple sufficient to compare independently even if producer receipt adds fields.
    key=(identity['block_sha256'],tuple(ids),mode)
    need(key not in s['members'],'duplicate_witness')
    s['members'][key]=(w['group'],w['slot_lemma_sha256'],d(w))
 stats['documents']=len(docs);need(stats['documents']==540 and stats['blocks']==12544,'source_denominator')
 bylegacy=C.defaultdict(set);entries={};witnesses=0;reusable=0;reusable_w=0
 for fid,s in catalog.items():
  bylegacy[s['legacy_id']].add(fid);members=s['members'];groups={v[0] for v in members.values()};slots=set(next(iter(members.values()))[1])
  reuse=len(groups)>=2 and all(len({v[1][k] for v in members.values()})>=2 for k in slots)
  witnesses+=len(members);reusable+=reuse;reusable_w+=reuse*len(members)
  entries[fid]={'legacy_id':s['legacy_id'],'source_members':[[k[0],list(k[1]),k[2],v[2]] for k,v in sorted(members.items())],'reusable':reuse}
 stats.update({'bodies':len(entries),'witnesses':witnesses,'reusable_bodies':reusable,'reusable_witnesses':reusable_w,'legacy_classes':len(bylegacy),'owner_split_legacy_classes':sum(len(v)>1 for v in bylegacy.values()),'combined_with_base_43352':43352+len(entries),'combined_witnesses':46558+witnesses})
 return {'schema':'a9v-independent-full-source-replay-v1','counts':dict(stats),'invalid_reasons':dict(reasons),'projection_statuses':dict(projection_counts),'fits_caps':43352+len(entries)<=50000 and 46558+witnesses<=100000,'entries':entries,'denominator':denominator,'semantic_claim':False}
def main():
 ap=argparse.ArgumentParser();ap.add_argument('train',type=pathlib.Path);ap.add_argument('license',type=pathlib.Path);ap.add_argument('wrapper',type=pathlib.Path);ap.add_argument('output',type=pathlib.Path);a=ap.parse_args()
 t=a.train.read_bytes();l=a.license.read_bytes();w=a.wrapper.read_bytes();need((h(t),h(l),h(w))==(SOURCE,LICENSE,WRAPPER),'source_pin')
 lookup={v['id']:{x['id']:x for x in v['witnesses']} for v in json.loads(w)['variants'] if v['kind']=='wrapper'}
 result=scan(t,lookup)
 with os.fdopen(os.open(a.output,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600),'wb') as f:f.write(canon(result)+b'\n')
 print(json.dumps({k:v for k,v in result.items() if k not in ('entries','denominator')},sort_keys=True))
if __name__=='__main__':main()
