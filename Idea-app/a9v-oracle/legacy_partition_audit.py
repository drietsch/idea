#!/usr/bin/env python3
"""Independent exact normalized owner split of the pinned, already verified A9t legacy witness inventory.
No original corpus dependency or producer import. All detailed hashes stay private.
"""
import json,hashlib,collections as C,argparse,pathlib,os,itertools
PIN='63d732723729057de9bf1202a28aec00c4144673e99b5561cab5ca79ca61bd21'
def canonical(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
def h(v):return hashlib.sha256(v).hexdigest()
def d(v):return h(canonical(v))
def need(x,reason):
 if not x:raise ValueError(reason)
def owner_roles(prior,w):
 # Independently derive raw role list from each complete source star. Ignore mapped
 # consumed edges as ports, but include every actual open endpoint and mapped vertex.
 ids=w['original_mapping'];seen={};observations=[]
 for j,s in enumerate(w['complete_star_receipts']):
  t=s['center'];g=s['governor'];children=s['all_basic_children']
  need(t['id']==ids[j] and t['head']==(g['id'] if g else 0),'mapping')
  need(len({c['id'] for c in children})==len(children) and all(c['head']==t['id'] for c in children),'children')
  for tok in [t,*([g] if g else []),*children]:
   if tok['id'] in seen:need(seen[tok['id']]==tok,'repeated token disagreement')
   else:seen[tok['id']]=tok
  role_list=[(t,{'kind':'vertex','center':j,'shape':t['shape']})]
  if g and g['id'] not in ids:
   role_list.append((g,{'kind':'incoming','center':j,'relation':t['relation'],'endpoint_shape':g['shape'],'child_before_head':t['id']<g['id'],'adjacent':abs(t['id']-g['id'])==1}))
  for c in children:
   if c['id'] not in ids:
    role_list.append((c,{'kind':'outbound','center':j,'relation':c['relation'],'endpoint_shape':c['shape'],'child_before_head':c['id']<t['id'],'adjacent':abs(t['id']-c['id'])==1}))
  for tok,r in role_list:
   ctx=tok['context']
   if ctx['kind']=='plain':continue
   ow=tok['owner'];observations.append((ow['id'],tok['id'],{**r,'context':ctx},ow['alignment']))
 # Compare complete typed role inventory independently from the normalized old body.
 expected=[]
 for j,v in enumerate(prior['body']['vertices']):
  c=prior['contexts'][j]
  if c['kind']!='plain':expected.append({'kind':'vertex','center':j,'shape':v['shape'],'context':c})
  c=prior['incoming_contexts'][j]
  if c and c['kind']!='plain':
   expected.append({'kind':'incoming','center':j,**{k:x for k,x in v['incoming'].items() if k!='state'},'context':c})
  for p,c in zip(v['outbound_open'],prior['outbound_contexts'][j]):
   if c['kind']!='plain':expected.append({'kind':'outbound','center':j,**{k:x for k,x in p.items() if k!='state'},'context':c})
 need(C.Counter(map(canonical,expected))==C.Counter(canonical(o[2]) for o in observations),'role inventory')
 for a,b in itertools.combinations(observations,2):
  ao,at,ar,al=a;bo,bt,br,bl=b
  ac,bc=ar['context'],br['context']
  if at==bt:need(ao==bo,'component cross owner')
  if ao==bo:
   need((ac['variant_id'],ac['arity'],al)==(bc['variant_id'],bc['arity'],bl),'owner metadata')
   need((at==bt)==(ac['ordinal']==bc['ordinal']),'component ordinal')
  need(at!=bt or (ar['kind'],ar['center'])!=(br['kind'],br['center']),'duplicate same physical role')
 groups=[]
 for o in set(a[0] for a in observations):
  os=[a for a in observations if a[0]==o];c=os[0][2]['context']
  groups.append({'variant_id':c['variant_id'],'arity':c['arity'],'alignment':os[0][3],'roles':sorted([a[2] for a in os],key=canonical)})
 return sorted(groups,key=canonical)
def run(payload):
 output={};counts=C.Counter();allw=set()
 for fid,old in payload['entries'].items():
  body={k:old[k] for k in ('body','contexts','incoming_contexts','outbound_contexts')}
  need(d(body)==fid and sorted(old['witnesses'])==old['witness_sha256'],'legacy body/witness list')
  groups=C.defaultdict(list)
  for wid,w in old['witnesses'].items():
   need(d(w)==wid and wid not in allw and w['fragment_sha256']==fid,'old witness hash')
   allw.add(wid);p=owner_roles(old,w);need(p,'nonempty wrapper roles')
   pd=d(p);groups[pd].append((wid,w))
   counts['roles']+=sum(len(g['roles']) for g in p)
   counts['owner_groups']+=len(p)
  selection={}
  for pd,ws in groups.items():
   docs={w['group'] for _,w in ws};slots=[str(v['vertex']) for v in old['body']['vertices'] if 'slot' in v['lexical']]
   reuse=len(docs)>=2 and all(len({w['slot_lemma_sha256'][s] for _,w in ws})>=2 for s in slots)
   selection[pd]={'witness_sha256':sorted(wid for wid,_ in ws),'reusable':reuse}
   counts['partitions']+=1;counts['reusable_partitions']+=reuse;counts['reusable_partition_witnesses']+=reuse*len(ws)
  counts['split_bodies']+=len(groups)>1;counts['old_bodies']+=1;output[fid]=selection
 counts['witnesses']=len(allw);need(counts['old_bodies']==6464 and counts['witnesses']==6714,'prior denominator')
 return output,counts
def main():
 p=argparse.ArgumentParser();p.add_argument('old',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args()
 x=a.old.read_bytes();need(h(x)==PIN,'prior pin');m,c=run(json.loads(x))
 body=json.dumps(m,ensure_ascii=True,sort_keys=True,separators=(',',':')).encode()
 with os.fdopen(os.open(a.out,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600),'wb') as f:f.write(body)
 print(json.dumps({'counts':dict(c),'partition_map_sha256':h(body),'semantic_claim':False,'admission_authority':False},sort_keys=True))
if __name__=='__main__':main()
