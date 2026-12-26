#!/usr/bin/env python3
"""Independent authored small finite tree oracle. No Rust output or corpus read."""
import argparse,collections,hashlib,itertools,json,pathlib
raw=lambda s:hashlib.sha256(s.encode()).hexdigest()
canon=lambda x:json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'))
H=lambda x:raw(canon(x))
rust_tuple_hash=lambda x:raw(json.dumps(x,ensure_ascii=False,sort_keys=False,separators=(',',':')))
PLAIN={'kind':'plain'}
def require(x,m):
 if not x:raise ValueError(m)
def shape(upos):return {'upos':upos,'xpos':upos,'feats':{}}
def typed(form,lemma,upos,admitted=True,ctx=None):
 return {'form':form,'lemma':lemma,'upos':upos,'xpos':upos,'feats':{},'admitted':admitted,'context':ctx or PLAIN}
def token(surface,readings=None,variants=None):
 return {'surface':surface,'readings':readings or [],'variants':variants or []}
def simple(form,upos='NOUN',lemma=None,admitted=True):
 return token(form,[typed(form,lemma or form,upos,admitted)])
def variant(surface,components,reusable=True,virtual=False):
 cs=[{'form':t[0],'lemma':t[1],'upos':t[2],'xpos':t[2],'feats':'_'} for t in components]
 ranges=[];at=0
 for c in cs:
  nxt=at+len(c['form'].encode());ranges.append({'start':at,'end':nxt});at=nxt
 if not virtual:require(''.join(c['form']for c in cs)==surface,'authored incomplete exact partition')
 else:require(''.join(c['form'] for c in cs)!=surface,'virtual equal surface')
 base={'kind':'wrapper','surface':surface,'components':cs,'alignment':{'kind':'virtual_replace_whole'} if virtual else {'kind':'exact_partition','ranges':ranges}}
 id=H(base);ws=[]
 for i in range(2 if reusable else 1):
  h=lambda s:raw('authored-u-oracle:'+id+':'+str(i)+':'+s)
  w={'group':h('group'),'sentence_id_sha256':h('sentence_id'),'sentence_sha256':h('sentence'),'block_sha256':h('block'),'parent_row_sha256':h('parent'),'span':{'start':0,'end':len(surface.encode())},'component_rows':[h('row'+str(j)) for j in range(len(cs))],'component_ids':list(range(1,len(cs)+1)),'complete_tree_sha256':h('complete tree')}
  ws.append({**w,'id':H(w)})
 return {**base,'id':id,'witnesses':sorted(ws,key=lambda w:w['id']),'reusable':reusable}
def wc_components(v):
 return [typed(c['form'],c['lemma'],c['upos'],v['reusable'] and v['alignment']['kind']!='virtual_replace_whole',{'kind':'wrapper','variant_id':v['id'],'ordinal':i,'arity':len(v['components']),'virtual_component':v['alignment']['kind']=='virtual_replace_whole'}) for i,c in enumerate(v['components'])]
def physical(name,tokens):
 text=' '.join(t['surface'] for t in tokens); spans=[]; at=0; variants={}; options=[]
 for i,t in enumerate(tokens):
  surf=t['surface']; start=at;end=start+len(surf.encode());at=end+1
  rs=[]; plain=[]
  for t0 in t['readings']:
   key={'start':start,'end':end,'surface':surf,'lemma':t0['lemma'],'lemma_sha256':raw(t0['lemma']),'upos':t0['upos'],'xpos':t0['xpos'],'feats':t0['feats']}
   r={**key,'provenance':'authored_test_only','admitted':t0['admitted'],'source_attested_exact_form':False,'evidence':{'authored_test_only':True,'nonce':name+':'+str(i)+':'+str(len(rs))}}
   rid='a9r-read-'+H(r);rs.append({**r,'id':rid})
   plain.append({**t0,'class_id':'a9s-class-'+H(key),'member_ids':[rid],'admitted_member_ids':[rid] if r['admitted'] else []})
  opts=[]
  if plain:
   opts.append({'variant_id':None,'components':[plain],'ownership':[{'ordinal':0,'raw_start':start,'raw_end':end,'virtual_component':False}],'unresolved':False,'weak_wrapper':False})
  for v in t['variants']:
   variants[v['id']]=v;virt=v['alignment']['kind']=='virtual_replace_whole'; cs=[]
   for j,c in enumerate(wc_components(v)):
    # Rust serializes typed Component in declared field order, not generic JSON Value order.
    src=v['components'][j]; comp={k:src[k] for k in ('form','lemma','upos','xpos','feats')}
    cs.append([{**c,'class_id':'a9tc-class-'+rust_tuple_hash([i,v['id'],j,comp]),'member_ids':[z['id'] for z in v['witnesses']],'admitted_member_ids':[z['id'] for z in v['witnesses']] if c['admitted'] else []}])
   own=[{'ordinal':j,'raw_start':None if virt else start+v['alignment']['ranges'][j]['start'],'raw_end':None if virt else start+v['alignment']['ranges'][j]['end'],'virtual_component':virt} for j in range(len(cs))]
   opts.append({'variant_id':v['id'],'components':cs,'ownership':own,'unresolved':False,'weak_wrapper':virt or not v['reusable']})
  if not opts: opts=[{'variant_id':None,'components':[],'ownership':[],'unresolved':True,'weak_wrapper':False}]
  options.append(opts)
  spans.append({'start':start,'end':end,'text':surf,'kind':'word','orthographic':True,'readings':rs,'wrappers':[],'morphology':None})
 source={'schema':'idea-a9r-raw-lexical-lattice-v1','status':'lexical_lattice_candidates','text_sha256':raw(text),'source_artifact_sha256':raw('authored-u-oracle-artifact:'+name),'tokens':spans,'diagnostics':[],'classic_weights':False,'human_semantics_acquired':False,'world_commitment':False}
 source['receipt_id']='a9r-lattice-'+H(source)
 wc={'schema':'idea-a9t-wrapper-catalog-v1','source_sha256':'d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143','license_sha256':'b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7','prereg_sha256':'98d19e197b75e62d7464021f27a07172f48b5344fdde8258579f3fe3e0acda8f','variants':sorted(variants.values(),key=lambda x:x['id'])}
 paths=[]
 for selected in itertools.product(*options):
  ids=[x['variant_id'] for x in selected]; contexts=[x for x in ids if x is not None]
  paths.append({'variant_ids':ids,'components':sum([x['components'] for x in selected],[]),'ownership':[x['ownership']for x in selected],'unresolved':any(x['unresolved']for x in selected),'weak_wrapper':any(x['weak_wrapper'] for x in selected) or len(contexts)!=len(set(contexts))})
 return text,source,wc,paths
def port(child,head,kind,cs,relation,external):
 return ({'state':'open','relation':relation,'endpoint_shape':shape(cs[external]['upos']),'child_before_head':child<head,'adjacent':abs(child-head)==1},cs[external]['context'])
def fragment(cs,parents,ids,reusable=True,slots=()):
 # Project each actual full center-star from invented complete source trees.
 mp={j:i for i,j in enumerate(ids)}; vertices=[]; contexts=[]; incoming=[]; outbound=[]; edges=[]
 for i,j in enumerate(ids):
  c=cs[j]; p=parents[j]; oc=None
  if p is None:inc={'state':'root','relation':'root'}
  elif p[0] in mp:
   inc={'state':'consumed','head_vertex':mp[p[0]],'relation':p[1]};edges.append({'child':i,'head':mp[p[0]],'relation':p[1]})
  else:inc,oc=port(j,p[0],'in',cs,p[1],p[0])
  pp=sorted([port(z,j,'out',cs,q[1],z) for z,q in enumerate(parents) if q is not None and q[0]==j and z not in mp],key=canon)
  vertices.append({'vertex':i,'shape':shape(c['upos']),'lexical':{'slot':i} if j in slots else {'lemma_sha256':raw(c['lemma'])},'protected':(c['upos']=='VERB' or c['context']!=PLAIN) and j not in slots,'incoming':inc,'outbound_open':[x for x,_ in pp],'outbound_state':'open' if pp else 'closed_complete_basic_star'})
  contexts.append(c['context']);incoming.append(oc);outbound.append([x for _,x in pp])
 body={'kind':'root_singleton' if len(ids)==1 else 'edge','vertices':vertices,'edges':sorted(edges,key=lambda x:x['child']),'order_pairs':[] if len(ids)==1 else [{'before':0,'after':1,'adjacent':ids[1]-ids[0]==1}],'abstraction':'abstract' if any(j in slots for j in ids) else 'literal','scope':'unresolved','semantic_claim':False,'complete_basic_stars_only':True}
 details={'body':body,'contexts':contexts,'incoming_contexts':incoming,'outbound_contexts':outbound}
 private_context=any(c!=PLAIN for c in contexts+list(filter(None,incoming))+sum(outbound,[]))
 if not private_context:details={'body':body}
 fid=H(details if private_context else body)
 count=2 if reusable else 1
 ss={str(i):{'doc_count':count,'lemma_count':count,'cross_doc_distinct':reusable} for i,j in enumerate(ids) if j in slots}
 e={**details,'support':{'document_count':count,'witness_count':count,'slots':ss,'reusable':reusable},'witness_sha256':sorted(raw('authored-u-fragment:'+fid+':'+str(i)) for i in range(count))}
 return private_context,fid,e
def full(cs,parents,reusable=True,slots=()):
 require(len(cs)==len(parents),'source tree arity')
 return [fragment(cs,parents,(j,) if p is None else tuple(sorted((j,p[0]))),reusable,slots) for j,p in enumerate(parents)]
def project_input(name,tokens,entries):
 text,source,wc,paths=physical(name,tokens);plain={};stars={}
 for is_star,fid,e in entries:
  m=stars if is_star else plain
  if fid not in m or (not m[fid]['support']['reusable'] and e['support']['reusable']):m[fid]=e
 cat={'catalog_sha256':raw('authored-plain:'+name),'aggregate_sha256':raw('authored-agg:'+name),'receipt_sha256':raw('authored-receipt:'+name),'entries':plain}
 sc={'catalog_sha256':raw('authored-star:'+name),'entries':stars}
 return {'name':name,'text':text,'source':source,'wrapper':wc,'base_catalog':cat,'star_catalog':sc},paths
def explicit_parents(body,m):
 out={m[e['child']]:(m[e['head']],e['relation']) for e in body['edges']}
 for v in body['vertices']:
  if v['incoming']['state']=='root':out[m[v['vertex']]]=None
 return out
def context_at(e,i,kind,j=None):
 if 'contexts' not in e:return PLAIN
 if kind=='vertex':return e['contexts'][i]
 if kind=='incoming':return e['incoming_contexts'][i]
 return e['outbound_contexts'][i][j]
def instance_choices(cs,entries):
 # Enumerates all injective assignments, not producer indexing/domain filtering.
 out=[]
 for fid,e in entries.items():
  b=e['body'];n=len(b['vertices'])
  for m in itertools.permutations(range(len(cs)),n):
   if any(not (m[o['before']]<m[o['after']] and ((m[o['after']]-m[o['before']]==1)==o['adjacent']))for o in b['order_pairs']):continue
   slot_lemmas={};ok=True
   for i,j in enumerate(m):
    v=b['vertices'][i];c=cs[j]
    if v['shape']!=shape(c['upos']) or context_at(e,i,'vertex')!=c['context']:ok=False;break
    if 'lemma_sha256' in v['lexical']:
     if v['lexical']['lemma_sha256']!=raw(c['lemma']):ok=False;break
    else:
     slot=v['lexical']['slot']
     if slot in slot_lemmas and slot_lemmas[slot]!=c['lemma']:ok=False;break
     slot_lemmas[slot]=c['lemma']
   if not ok:continue
   out.append((fid,e,m,explicit_parents(b,m)))
 return out
def compatible(cs,parents,e,m,explicit):
 if any(parents[p]!=head for p,head in explicit.items()):return False
 b=e['body']
 for i,pos in enumerate(m):
  v=b['vertices'][i];p=parents[pos]; inc=v['incoming']
  if inc['state']=='open':
   if p is None or p[0] in m:return False
   port_in,ctx=port(pos,p[0],'in',cs,p[1],p[0])
   if (port_in,ctx)!=(inc,context_at(e,i,'incoming')):return False
  consumed={m[edge['child']] for edge in b['edges'] if edge['head']==i}
  observed=[]
  for child,q in enumerate(parents):
   if q is not None and q[0]==pos and child not in consumed:
    if child in m:return False
    observed.append(port(child,pos,'out',cs,q[1],child))
  expected=[(x,context_at(e,i,'outbound',j)) for j,x in enumerate(v['outbound_open'])]
  if collections.Counter(map(canon,observed))!=collections.Counter(map(canon,expected)):return False
 return True
def is_tree(parents):
 if sum(p is None for p in parents)!=1:return False
 for start in range(len(parents)):
  seen=set();j=start
  while parents[j] is not None:
   if j in seen:return False
   seen.add(j);j=parents[j][0]
 return True
def oracle(inp,paths):
 entries={**inp['base_catalog']['entries'],**inp['star_catalog']['entries']};rels=set()
 for e in entries.values():
  for v in e['body']['vertices']:
   if v['incoming']['state']!='root':rels.add(v['incoming']['relation'])
   rels.update(x['relation'] for x in v['outbound_open'])
 require(len(rels)<=2,'authored oracle relation bound')
 result=[];assignments=0;trees=0;missing=False;unresolved=False;winventory=[]
 for p in paths:
  winventory.append({'variant_ids':p['variant_ids'],'ownership':p['ownership'],'component_classes':[sorted(c['class_id'] for c in x)for x in p['components']]})
  unresolved|=p['unresolved'] or p['weak_wrapper']
  if p['unresolved'] or not p['components']:continue
  start=len(result)
  n=len(p['components']);require(n<=5,'authored oracle component bound')
  options=[[None]+[(j,k) for j in range(n)if j!=i for k in sorted(rels)]for i in range(n)]
  for cs in itertools.product(*p['components']):
   placements=instance_choices(cs,entries);class_ids=[c['class_id']for c in cs]
   for parents in itertools.product(*options):
    assignments+=1
    if not is_tree(parents):continue
    trees+=1
    all_p=set();all_t=set();good_p=set();good_t=set();all_inst=[];good_inst=[];protected=False
    for fid,e,m,xp in placements:
     if not compatible(cs,parents,e,m,xp):continue
     all_t.update(m);all_p.update(xp)
     inst={'fragment_id':fid,'mapping':list(m),'class_ids':[class_ids[i]for i in m]};all_inst.append(inst)
     protected|=any(v['protected'] for v in e['body']['vertices'])
     if e['support']['reusable'] and all(cs[i]['admitted'] for i in m):
      good_p.update(xp);good_t.update(m);good_inst.append(inst)
    if len(all_p)!=n or len(all_t)!=n:continue
    lexical=all(c['admitted'] for c in cs)
    result.append({'variant_ids':p['variant_ids'],'span_indices':list(range(n)),'class_ids':class_ids,'root':parents.index(None),'edges':[{'child':i,'head':q[0],'relation':q[1]} for i,q in enumerate(parents)if q is not None],
     'instances':sorted(all_inst,key=canon),'proof_instances':sorted(good_inst,key=canon),'reusable_cover':len(good_p)==n and len(good_t)==n,'lexical_admitted':lexical,'protected':protected,'class_evidence':[{'span_index':i,'class_id':c['class_id'],'member_ids':c['member_ids'],'admitted_member_ids':c['admitted_member_ids']}for i,c in enumerate(cs)]})
  missing|=len(result)==start
 status='abstain_unresolved_component_path' if unresolved else 'abstain_no_complete_syntax' if not result else 'abstain_unresolved_star_path' if missing else 'abstain_ambiguous_syntax' if len(result)>1 else 'abstain_unadmitted_syntax' if not(result[0]['lexical_admitted']and result[0]['reusable_cover']) else 'syntax_candidate_requires_independent_verification'
 result.sort(key=canon);require(len(result)==len({canon(x)for x in result}),'duplicate oracle candidate')
 return {'status':status,'candidates':result,'path_inventory':sorted(winventory,key=canon),'checked_assignments':assignments,'wellformed_trees':trees}
def case(name,toks,entries):
 inp,paths=project_input(name,toks,entries);inp['expected']=oracle(inp,paths);return inp
def examples():
 res=[]; R='dep'; e=lambda j:(j,R)
 t=[simple('Zavra','VERB')];cs=[t[0]['readings'][0]]
 res.append(case('singleton_root',t,full(cs,[None])))
 t=[simple('Felu'),simple('Naru'),simple('Tefi'),simple('Borra','VERB')];cs=[q['readings'][0]for q in t];par=[e(3),e(3),e(3),None]
 f=full(cs,par)
 res.append(case('duplicate_open_ports_three_children',t,f))
 res.append(case('duplicate_port_deficit',t[1:],f))
 wrong=[simple('Felu','ADJ'),*t[1:]]
 res.append(case('endpoint_shape_unavailable',wrong,f))
 # The two different source roots each demand exactly one child; target must
 # attach both children (all direct explicit edges observed, no arity-2 root).
 t=[simple('Lemu'),simple('Sopa','VERB'),simple('Dira')];cs=[q['readings'][0]for q in t]
 f=full(cs[:2],[e(1),None])+full(cs[1:],[None,e(0)])
 res.append(case('mandatory_child_conflicts_closed_projected_stars',t,f))
 t=[simple('Hamu'),simple('Ravo','VERB')];cs=[q['readings'][0]for q in t];p=[e(1),None]
 res.append(case('plausible_open_port_without_explicit_edge',t,[fragment(cs,p,(1,))]))
 res.append(case('weak_only_complete_cover',t,full(cs,p,False)))
 t=[simple('Nezu'),simple('Pora'),simple('Wavo','VERB')];cs=[q['readings'][0]for q in t];p=[e(2),e(2),None];q=[e(1),e(2),None]
 res.append(case('optional_child_two_exact_trees',t,full(cs,p)+full(cs,q)))
 res.append(case('weak_competing_tree_retained',t,full(cs,p)+full(cs,q,False)))
 t=[token('Jazu',[typed('Jazu','jazu-one','NOUN'),typed('Jazu','jazu-two','NOUN')]),simple('Veku','VERB')];cs=[q['readings'][0]for q in t];p=[e(1),None]
 res.append(case('literal_class_binding_not_shape_alone',t,full(cs,p)))
 res.append(case('slot_class_competitors',t,full(cs,p,True,slots=(0,))))
 v=variant('Züta',[('Zü','zu-one','NOUN'),('ta','ta-one','ADJ')])
 w=variant('Züta',[('Zü','zu-two','NOUN'),('ta','ta-two','ADJ')])
 t=[token('Züta',variants=[v,w]),simple('Navo','VERB')];cs=wc_components(v)+[t[1]['readings'][0]];p=[e(2),e(2),None]
 f=full(cs,p)
 res.append(case('same_surface_distinct_wrapper_context_missing_cover',t,f))
 t=[token('Züta',variants=[v]),simple('Navo','VERB')]
 res.append(case('exact_wrapper_context_complete_cover',t,f))
 # Alter only endpoint ordinal (same shape achieved by same typed nominal shape);
 # wrong context remains structurally valid but impossible, independent oracle
 # must not silently match port by POS alone. Use two same-shape wrapper components.
 v=variant('Miko',[('Mi','mi','NOUN'),('ko','ko','NOUN')])
 t=[token('Miko',variants=[v]),simple('Ruva','VERB')];cs=wc_components(v)+[t[1]['readings'][0]];p=[e(2),e(2),None]
 f=full(cs,p); altered=[]
 for is_star,fid,x in f:
  x=json.loads(canon(x))
  if is_star:
   for row in x['outbound_contexts']:
    for c in row:
     if c['kind']=='wrapper':c['ordinal']=1-c['ordinal']
   fid=H({k:x[k] for k in ('body','contexts','incoming_contexts','outbound_contexts')})
  altered.append((is_star,fid,x))
 res.append(case('wrong_open_endpoint_wrapper_ordinal',t,altered))
 t=[token('Miko',variants=[v]),token('Miko',variants=[v])];cs=wc_components(v)+wc_components(v);p=[e(3),e(0),e(3),None]
 res.append(case('repeated_wrapper_variant_unresolved',t,full(cs,p)))
 vv=variant('Miko',[('Miu','mi','NOUN'),('ko','ko','NOUN')],False,True)
 t=[token('Miko',variants=[v,vv]),simple('Ruva','VERB')];cs=wc_components(v)+[t[1]['readings'][0]];p=[e(2),e(2),None]
 res.append(case('virtual_weak_wrapper_competitor',t,full(cs,p)))
 t=[simple('Galu','VERB'),simple('Zeto','VERB')];cs=[q['readings'][0]for q in t]
 res.append(case('two_incompatible_closed_roots',t,full(cs[:1],[None])+full(cs[1:],[None])))
 # Rootless projected edges from invented complete source tree of three;
 # only the non-root edge projection is retained, target lacks source root.
 t=[simple('Hulo'),simple('Kavi')];cs=[q['readings'][0]for q in t]+[typed('Zava','zava','VERB')]
 res.append(case('source_root_absent_from_projection',t,[fragment(cs,[e(1),e(2),None],(0,1))]))
 # explicit cycle possible if retaining one projection from each acyclic source tree
 # (each requires other vertex's open incoming governor outside projection, hence
 # direct cycle cannot have compatible complete star evidence).
 cs=[typed('Hulo','Hulo','NOUN'),typed('Kavi','Kavi','NOUN'),typed('Zava','zava','VERB')]
 res.append(case('opposed_source_edges_no_licensed_cycle',t,[fragment(cs,[e(1),e(2),None],(0,1)),fragment(cs,[e(2),e(0),None],(0,1))]))
 return res
def main():
 p=argparse.ArgumentParser();p.add_argument('out',type=pathlib.Path);a=p.parse_args();cases=examples()
 doc={'schema':'idea-a9u-constraint-oracle-v1','classification':'invented test-only corpus-free fixtures','cases':cases}
 a.out.write_text(json.dumps(doc,ensure_ascii=False,sort_keys=True,separators=(',',':'))+'\n')
 print(json.dumps({'cases':len(cases),'assignments':sum(c['expected']['checked_assignments']for c in cases),'wellformed_trees':sum(c['expected']['wellformed_trees']for c in cases),'candidates':sum(len(c['expected']['candidates'])for c in cases),'case_counts':[(c['name'],c['expected']['status'],len(c['expected']['candidates']))for c in cases]},sort_keys=True))
if __name__=='__main__':main()
