"""Independent finite role/typed proof/graph audit. Does not import native learner or driver.
Only exact prospective authored fixtures and public seed clone exports.
"""
from pathlib import Path
from itertools import permutations
import hashlib,json,sys
def canon(v):
 if isinstance(v,dict):return {k:canon(v[k]) for k in sorted(v)}
 if isinstance(v,list):return [canon(x) for x in v]
 return v
def digest(v,sort=True):
 return hashlib.sha256(json.dumps(canon(v) if sort else v,separators=(',',':'),ensure_ascii=False).encode()).hexdigest()
def typed(v,keys):return {k:v[k] for k in keys.split()}
def tid(t):return typed(t,'sort id')
def troot(r):
 d=typed(r,'id registry_pin frame_pin frame slot_sorts concepts')
 d['concepts']=[{**typed(c,'id definition_pin roles kind'),'roles':[typed(x,'id sort') for x in c['roles']]} for c in r['concepts']]
 return d
def tlearning(l):
 d=typed(l,"inventory survivors behavior_classes next effective status work")
 d["inventory"]={"alternatives":[typed(x,"concept program ordered_slots rejection") for x in l["inventory"]["alternatives"]],"models":[typed(x,"concept definition_pin program ordered_slots") for x in l["inventory"]["models"]]}
 return d
def tscope(s):return typed(s,'ledger world extent revision artifact_sha256 revision_sha256')
def tkey(k):
 name,val=next(iter(k.items()));d=typed(val,'concept args' if name=='Direct' else 'concept event position member')
 if name=='Direct':d['args']=[tid(x) for x in d['args']]
 else:d['member']=tid(d['member'])
 return {name:d}
def tex(ex):
 d=typed(ex,'id scene slots');s=typed(ex['scene'],'scope registry_pin domains event_domains facts')
 s['scope']=tscope(s['scope']);s['domains']=[typed(x,'sort members complete coverage_sha256') for x in s['domains']]
 s['event_domains']=[typed(x,'concept event_ids complete coverage_sha256') for x in s['event_domains']]
 s['facts']=[{**typed(f,'key truth witness_sha256 complete_negative'),'key':tkey(f['key'])} for f in s['facts']]
 d['scene']=s;d['slots']=[tid(t) for t in ex['slots']];return d
def seal_root(raw):
 c=[{**x,'definition_pin':digest(x)} for x in raw['concepts']]
 return {**raw,'concepts':c,'registry_pin':digest(c),'frame_pin':digest({'frame':raw['frame'],'slot_sorts':raw['slot_sorts']})}
def seal_ex(raw,r):
 s=raw['scene'];h=digest(s);sc=s['scope'];ext={**sc,'artifact_sha256':h,'revision_sha256':digest({'scope':sc,'scene_sha256':h})}
 s={**s,'scope':ext,'registry_pin':r['registry_pin']}
 for k in ('domains','event_domains','facts'):
  p='witness_sha256' if k=='facts' else 'coverage_sha256'
  s[k]=[{**x,p:digest({'raw_scene_sha256':h,'kind':k,'row':x})} for x in s[k]]
 return {**raw,'scene':s}
def book(v):
 b={x['key']:x['record'] for x in v['records']};assert len(b)==v['record_count']
 assert book_hash(b)==v['logical_sha256'];return b
def book_hash(b):
 return digest({k:{'kind':b[k]['kind'],'value':canon(b[k]['value']),'links':canon(b[k]['links'])} for k in sorted(b)},False)
def inv(r):
 alternatives=[];models=[]
 for c in r['concepts']:
  for p in (['Direct'] if c['kind']=='Direct' else ['SameEvent','PooledRoles']):
   for o in permutations(range(len(r['slot_sorts']))):
    rej='arity_mismatch' if len(c['roles'])!=len(o) else ('sort_mismatch' if any(x['sort']!=r['slot_sorts'][i] for x,i in zip(c['roles'],o)) else None)
    a={'concept':c['id'],'program':p,'ordered_slots':list(o),'rejection':rej};alternatives.append(a)
    if rej is None: models.append({k:v for k,v in a.items() if k!='rejection'}|{'definition_pin':c['definition_pin']})
 return {'alternatives':alternatives,'models':models}
def and3(v):return False if False in v else (None if None in v else True)
def or3(v):return True if True in v else (None if None in v else False)
def predict(m,ex):
 s=ex['scene'];facts={}
 for f in s['facts']:
  k=digest(f['key']);a=f['truth']
  if k in facts and facts[k]!=a:return None
  facts[k]=a
 if any(not x['complete'] for x in s['domains']+s['event_domains']):return None
 args=[ex['slots'][i] for i in m['ordered_slots']]
 c=m['concept'];p=m['program']
 if p=='Direct':return facts.get(digest({'Direct':{'concept':c,'args':args}}))
 events=next(x['event_ids'] for x in s['event_domains'] if x['concept']==c)
 rows=[[facts.get(digest({'EventRole':{'concept':c,'event':ev,'position':j,'member':x}})) for j,x in enumerate(args)] for ev in events]
 return or3([and3(x) for x in rows]) if p=='SameEvent' else and3([or3([row[j] for row in rows]) for j in range(len(args))])
def state(vectors,eff):
 alive=[i for i,v in enumerate(vectors) if all(label is None or v[j] is None or v[j]==label for j,label in eff.items())]
 if not alive:return alive,0,None,'Contradicted'
 classes=set(tuple(vectors[i]) for i in alive)
 choices=[]
 for j in range(len(vectors[0])):
  if j not in eff: choices.append((min(sum(v[j] is True for v in classes),sum(v[j] is False for v in classes)),j))
 best=max((x[0] for x in choices),default=0);n=next((j for score,j in choices if score==best),None) if best else None
 both=True in eff.values() and False in eff.values()
 if n is None and not both:
  for target in [False,True]:
   if target in eff.values():continue
   n=next((j for j in range(len(vectors[0])) if j not in eff and all(v[j] is target for v in classes)),None)
   if n is not None:break
 status='Learning' if n is not None else ('ReadyConditional' if both and len(classes)==1 and all(None not in v for v in classes) else 'Unresolved')
 return alive,len(classes),n,status
def check_learning(l,r,pool,eff):
 models=inv(r);assert l['inventory']==models
 v=[[predict(m,e) for e in pool] for m in models['models']]
 alive,num,n,st=state(v,eff)
 assert (l['survivors'],l['behavior_classes'],l['next'],l['status'])==(alive,num,n,st)
 assert l['effective']==[[i,eff[i]] for i in sorted(eff)]
 return models['models'],alive,n,st
def projection(r,m,e):
 s=e['scene'];dom={d['sort']:{'members':d['members'],'complete':d['complete']} for d in s['domains']}
 sig=[];names={};es={}
 for i,c in enumerate(r['concepts']):
  cid=c['id'];roles=c['roles']
  if c['kind']=='Direct':
   rel='direct'+str(i);names[(cid,0)]=rel
   sig.append({'id':rel,'arguments':[{'position':j,'sort':a['sort'],'role':a['id']} for j,a in enumerate(roles)]})
  else:
   sort='a12event'+str(i);es[cid]=sort;ed=next(x for x in s['event_domains'] if x['concept']==cid);dom[sort]={'members':ed['event_ids'],'complete':ed['complete']}
   for j,a in enumerate(roles):
    rel=f'event{i}role{j}';names[(cid,j)]=rel
    sig.append({'id':rel,'arguments':[{'position':0,'sort':sort,'role':'event_identity'},{'position':1,'sort':a['sort'],'role':'role_member'}]})
 obs=[]
 for f in s['facts']:
  k=f['key'];d=next(iter(k.values()))
  if 'Direct' in k:rel=names[(d['concept'],0)];args=[x['id'] for x in d['args']]
  else:rel=names[(d['concept'],d['position'])];args=[d['event'],d['member']['id']]
  obs.append({'atom':{'relation':rel,'args':args},'truth':f['truth'],'extent':'witnessed_positive' if f['truth'] else 'declared_complete_negative'})
 args=[{'kind':'const',**e['slots'][i]} for i in m['ordered_slots']]
 cid=m['concept'];p=m['program']
 if p=='Direct':form={'op':'atom','relation':names[(cid,0)],'args':args}
 else:
  atoms=[{'op':'atom','relation':names[(cid,j)],'args':[{'kind':'var','binder':0 if p=='SameEvent' else j},x]} for j,x in enumerate(args)]
  form={'op':'exists','binder':0,'sort':es[cid],'body':{'op':'and','items':atoms}} if p=='SameEvent' else {'op':'and','items':[{'op':'exists','binder':j,'sort':es[cid],'body':a} for j,a in enumerate(atoms)]}
 return {'schema':'idea-a12-finite-request-v1','snapshot':{'schema':'idea-a12-authored-typed-snapshot-v1','scope_contract':'caller_attested_authored_fixture_only','world_id':s['scope']['world'],'extent_id':s['scope']['extent'],'revision':s['scope']['revision'],'domains':dom,'signatures':sig,'observations':obs},'formula':form}
def finite(q,receipt,generation):
 s=q['snapshot'];d=s['domains'];facts={};conf=False
 for o in s['observations']:
  a=o['atom'];k=(a['relation'],tuple(a['args']));v=o['truth'];conf|=k in facts and facts[k]!=v;facts[k]=v
 proof=None;ans=None
 if conf:status='abstain_conflicting_evidence'
 elif any(not x['complete'] for x in d.values()):status='abstain_incomplete_domain'
 else:
  atoms=set();nodes=0
  def walk(f,env,mask=None,u=None):
   nonlocal nodes
   if mask is None:nodes+=1
   op=f['op']
   if op=='atom':
    k=(f['relation'],tuple(env[x['binder']] if x['kind']=='var' else x['id'] for x in f['args']))
    if mask is None:atoms.add(k);return False
    return facts[k] if k in facts else bool(mask&(1<<u.index(k)))
   if op=='exists':vals=[walk(f['body'],env|{f['binder']:x},mask,u) for x in sorted(d[f['sort']]['members'])];return any(vals)
   if op=='and':return all([walk(x,env,mask,u) for x in f['items']])
   raise AssertionError(op)
  walk(q['formula'],{});u=sorted(atoms-set(facts));vals=[walk(q['formula'],{},i,u) for i in range(1<<len(u))]
  yes=sum(vals);no=len(vals)-yes;ans=True if no==0 else (False if yes==0 else None)
  status='conditional_true' if ans is True else ('conditional_false' if ans is False else 'abstain_unresolved_evidence')
  proof={'ordered_unknown_atoms':[{'relation':x,'args':list(a)} for x,a in u],'known_relevant_atoms':len(atoms)-len(u),'ground_formula_nodes':nodes,'completion_count':len(vals),'evaluation_work':nodes*len(vals),'true_count':yes,'false_count':no,'results_sha256':digest(vals),'first_true_mask':next((i for i,x in enumerate(vals) if x),None),'first_false_mask':next((i for i,x in enumerate(vals) if not x),None),'unknown_mask_contract':'bit i is truth of ordered_unknown_atoms[i], enumerate numeric masks ascending'}
 want={'schema':'idea-a12-authored-finite-receipt-v1','request_sha256':digest(q),'generation_sha256':generation,'scope_contract':'caller_attested_authored_fixture_only','status':status,'answer':ans,'complete':proof is not None,'proof':proof,'world_commitment':False,'observations_persisted':False,'human_semantics_acquired':False,'formal_general_fol_proof':False,'writes':0}
 want['receipt_sha256']=digest(want);assert receipt==want
 return ans
def check_rows(r,models,e,indices,rows,g):
 assert [x['raw_model_index'] for x in rows]==indices
 for i,x in zip(indices,rows):
  m=models[i];q=projection(r,m,e);a=predict(m,e)
  assert x['model']==m and x['request']==q and x['truth']==('Unknown' if a is None else ('True' if a else 'False'))
  assert finite(q,x['finite_receipt'],g)==a
 return len(rows)
def main(part):
 b0=book(json.loads((part/'BOOK-BEFORE.json').read_text()));actual=book(json.loads((part/'BOOK-AFTER.json').read_text()))
 b=dict(b0);external=book_hash(b);states={};last_receipt={};last_learning={};counts={'roots':0,'measurements':0,'corrections':0,'finite_model_receipts':0,'conditional_queries':0,'unresolved_queries':0,'verified_queries':0,'refusals':0}
 for line in (part/'actual/RPC-RECORDS.jsonl').read_text().splitlines():
  a=json.loads(line);q=a['request'];reply=a['reply'];op=q['op'];g=book_hash(b)
  if op=='generation':assert reply['ok'] and reply['result']['generation_sha256']==g;continue
  if not reply['ok']:counts['refusals']+=1;continue
  assert q['generation_sha256']==g;v=reply['result'];k='a12-role-authored:'+q['id'];payload=v.get('payload')
  if op=='verify':
   assert v['generation_sha256']==g and v['receipt_sha256']==last_receipt[k]['receipt_sha256'] and v['status']=='verified_exact_current_authored_receipt';counts['verified_queries']+=1;continue
  assert v['receipt_sha256']==digest({x:y for x,y in v.items() if x!='receipt_sha256'})
  assert v['world_commitment'] is False and v['human_semantics_acquired'] is False
  if op=='start':
   r=seal_root(q['payload']['root']);pool=[seal_ex(e,r) for e in q['payload']['pool']]
   assert payload['root']==r and payload['pool']==pool
   rr={'kind':'IdeaA12AuthoredRoleInquiry','value':{'external_generation':external,'input':q['payload'],'root':r,'pool':pool},'links':{}}
   assert actual[k]==rr;b[k]=rr;states[k]=(r,pool,{},[])
   counts['roots']+=1
  else:r,pool,eff,history=states[k]
  r,pool,eff,history=states[k]
  models,alive,n,st=state_data(r,pool,eff)
  if op=='measure':
   t=q['payload'];i=t['experiment'];corr=t['supersedes'];e=pool[i]
   assert t['root_sha256']==digest(troot(r),False) and t['experiment_sha256']==digest(tex(e),False) and t['scope']==e['scene']['scope']
   entry=payload['entry'];assert entry['teacher']==t
   assert entry["prior_learning_sha256"]==digest(tlearning(last_learning[k]),False)
   expect_label=(i==4 if q['id']=='direct' else i==0)
   if corr:assert t['label'] is not expect_label and next(x['id'] for x in reversed(history) if x['experiment']==i)==corr;counts['corrections']+=1
   else:assert t['label'] is expect_label and i==n
   te=typed(t,'id experiment label scope experiment_sha256 root_sha256 supersedes authored_source');te['scope']=tscope(te['scope'])
   assert entry['measurement']=={'id':t['id'],'experiment':i,'scope':t['scope'],'label':t['label'],'teacher_sha256':digest(te,False),'supersedes':corr}
   counts['finite_model_receipts']+=check_rows(r,models,e,list(range(len(models))),entry['selected_model_checks'],external)
   j=len(history);key=f'{k}:m:{j:08}';links={'AUTHORED_INQUIRY':k}
   if j:links['PREVIOUS']=f'{k}:m:{j-1:08}'
   if corr:links['SUPERSEDES_MEASUREMENT']=f'{k}:m:{next(z for z,x in enumerate(history) if x["id"]==corr):08}'
   rr={'kind':'IdeaA12AuthoredRoleMeasurement','value':entry,'links':links};assert actual[key]==rr;b[key]=rr;eff[i]=t['label'];history.append(t);counts['measurements']+=1
  assert v['generation_sha256']==book_hash(b) and v['writes']==(1 if op in ['start','measure'] else 0)
  models,alive,n,st=check_learning(payload['learning'],r,pool,eff)
  last_learning[k]=payload["learning"]
  if "root_sha256" in payload:assert payload["root_sha256"]==digest(troot(r),False)
  if op=='apply':
   e=seal_ex(q['payload'],r);p=payload['prediction'];indices=alive if st=='ReadyConditional' else []
   expected=[predict(models[i],e) for i in indices]
   assert p['alternatives']==[[i,'Unknown' if a is None else ('True' if a else 'False')] for i,a in zip(indices,expected)]
   ans=expected[0] if expected and len(set(expected))==1 else None
   assert p['answer']==ans and payload['query_sha256']==digest(tex(e),False)
   counts['finite_model_receipts']+=check_rows(r,models,e,indices,payload['typed_model_checks'],g)
   last_receipt[k]=v;counts['conditional_queries' if ans is not None else 'unresolved_queries']+=1
 assert b==actual and len(b)-len(b0)==11
 assert counts['roots']==2 and counts['measurements']==9 and counts['corrections']==2 and counts['verified_queries']==7
 return counts
def state_data(r,pool,eff):
 models=inv(r)['models'];vectors=[[predict(m,e) for e in pool] for m in models]
 a,b,c,d=state(vectors,eff);return models,a,c,d
def control(part):
 b0=book(json.loads((part/'BOOK-BEFORE.json').read_text()));actual=book(json.loads((part/'BOOK-AFTER.json').read_text()))
 assert all(actual[k]==v for k,v in b0.items())
 added=set(actual)-set(b0);assert added=={'a12-role-authored:control','a12-role-authored:control:m:00000000','evidence:a12-role-control-external'}
 b=dict(b0);w=0;refusals=0;external=False;stale=0
 for line in (part/'actual/RPC-RECORDS.jsonl').read_text().splitlines():
  a=json.loads(line)
  if 'external_mutation' in a:
   assert a['returncode']==0 and not external;b['evidence:a12-role-control-external']=actual['evidence:a12-role-control-external'];external=True;continue
  q=json.loads(a['raw_request']);reply=a['reply'];op=q['op'];g=book_hash(b)
  if not reply['ok']:
   refusals+=1
   if external and op!='generation':stale+=1
   continue
  v=reply['result']
  if op=='generation':assert v['generation_sha256']==g;continue
  assert q['generation_sha256']==g and op in ['start','next','measure'] and not external
  if op=='start':b['a12-role-authored:control']=actual['a12-role-authored:control'];w+=1
  if op=='measure':b['a12-role-authored:control:m:00000000']=actual['a12-role-authored:control:m:00000000'];w+=1
  assert v['generation_sha256']==book_hash(b)
 assert b==actual and w==2 and external and stale==4 and refusals>=16
 return {'role_writes':w,'synthetic_external_empty_ledger_writes':1,'refusals':refusals,'stale_external_refusals':stale}
if __name__=='__main__':
 path=Path(sys.argv[1]);counts=main(path/'main');controls=control(path/'controls');(path/'INDEPENDENT-AUDIT.json').write_text(json.dumps({'schema':'a12-role-independent-oracle-v1','passed':True,'counts':counts,'controls':controls,'human_semantics_acquired':False},indent=2)+'\n');print(counts,controls)
