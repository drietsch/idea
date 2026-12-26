"""Prospective actual A12.4 authored-only Store gate. Never invoke until freeze.
Fresh clean public synthetic graph only; no role roots or private corpus imported.
All training/query wire has raw text and typed scenes, no supplied family/slot IDs.
"""
from pathlib import Path
from itertools import product
import argparse,copy,hashlib,json,shutil,subprocess,sys,time
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'a12-raw-core-staging'))
import independent as ind
import typed_pins
r=ind.ref
sha=lambda x: hashlib.sha256(x).hexdigest()
sha_file=lambda p: sha(p.read_bytes())
def write(p,x):p.write_text(json.dumps(x,ensure_ascii=False,sort_keys=True,indent=2)+'\n')
def typed(x):return {'sort':'entity','id':x}
def scene(split,i):
 d,e=r.scene(split,i); facts=[{'key':{'Direct':{'concept':c,'args':[typed(a),typed(b)]}},'truth':v,'complete_negative':not v} for (c,a,b),v in d.items()]
 facts += [{'key':{'EventRole':{'concept':'e0','event':event,'position':pos,'member':typed(a)}},'truth':v,'complete_negative':not v} for (event,pos,a),v in e.items()]
 return {'scope':{'ledger':f'raw-{split}-{i}','world':f'raw-{split}-world-{i}','extent':'raw-extent','revision':0},'domains':[{'sort':'entity','members':list(r.IDS),'complete':True}],'event_domains':[{'concept':'e0','event_ids':['e1','e2'],'complete':True}],'facts':facts}
def query(f,p,split,w):return {'text':r.raw(f,p),'scene':scene(split,w)}
def seal_scene(v,rp):
 h=ind.sha(v);s=dict(v);s['scope']=dict(v['scope'],artifact_sha256=h,revision_sha256=ind.sha({'scope':v['scope'],'scene_sha256':h}));s['registry_pin']=rp
 for k in ('domains','event_domains','facts'):
  p='witness_sha256' if k=='facts' else 'coverage_sha256';s[k]=[dict(x,**{p:ind.sha({'raw_scene_sha256':h,'kind':k,'row':x})}) for x in v[k]]
 return s

def start_payload():
 d=ind.fixture();return {'scope_contract':d['scope_contract'],'raw':sum(d['raw'],[]),'members':d['members'],'concepts':d['concepts'],'scenes':d['scenes'],'pool':[{k:v for k,v in x.items() if k!='family'} for x in d['pool']]}
def ext_payload():return {'scope_contract':'caller_attested_authored_fixture_only','parent':'raw-initial','raw':[r.raw(2,p) for p in r.PAIR_TRAIN],'scenes':[scene('extension-train',w) for w in range(8)],'pool':[{'text':r.raw(2,p),'scene_index':w} for p,w in product(r.PAIR_TRAIN,range(8))]}
def expected_extension():
 _,cs,rp,_,_,models,_,_,_,alive=ind.expected(); h=models[alive[0]]; ext=ext_payload(); pattern=next(p[1] for p in r.discover(ext['raw']) if not p[2]); ex=[r.Hypothesis(h.frames+(pattern,),h.aliases,h.models+(m,)) for m in r.PROGRAMS]; rows=[(p,w) for p,w in product(r.PAIR_TRAIN,range(8))]; values=[tuple(r.prediction(h,2,r.raw(2,p),r.scene('extension-train',w)) for p,w in rows) for h in ex];hist=[]
 while True:
  aa,j,ready=r.replay(values,hist)
  if j is None:break
  p,w=rows[j];hist.append((j,r.teacher(2,p,r.scene('extension-train',w)),None))
 assert ready and aa==[2] and [v[0] for v in hist]==[3,0,4]
 return ex,rows,values,hist,aa

def physical(db):return {p.name:sha_file(p) for p in db.parent.iterdir() if p.is_file() and not p.name.endswith('.lock')}
def verify_envelope(v):
 assert v['world_commitment'] is False and v['human_semantics_acquired'] is False and v['gold_syntax_supplied'] is False
 assert v['receipt_sha256']==ind.sha({k:x for k,x in v.items() if k!='receipt_sha256'})
class Driver:
 def __init__(self,binary,db,out):self.binary=binary;self.db=db;self.out=out;self.g=None;self.seq=0;self.log=(out/'RPC-RECORDS.jsonl').open('w');self.reads=(out/'READ-ONLY-CHECKS.jsonl').open('w')
 def run(self,req,ok=True,readonly=True):
  before=physical(self.db) if readonly else None; t=time.monotonic();p=subprocess.run([self.binary,self.db,'a12-raw-serve'],input=json.dumps(req,ensure_ascii=False)+'\n',text=True,capture_output=True,timeout=300);elapsed=time.monotonic()-t;assert p.returncode==0,(p.returncode,p.stderr[-1000:]);a=json.loads(p.stdout);self.seq+=1
  self.log.write(json.dumps({'sequence':self.seq,'request':req,'reply':a,'elapsed_seconds':elapsed},sort_keys=True,ensure_ascii=False)+'\n');self.log.flush()
  if readonly:
   after=physical(self.db);self.reads.write(json.dumps({'sequence':self.seq,'physical_before':before,'physical_after':after,'exact_no_write':before==after})+'\n');self.reads.flush();assert before==after
  assert a['ok']==ok,(req['op'],a.get('error'))
  v=a.get('result')
  if a['ok']:
   if req['op']=='generation':assert v['writes']==0
   else:verify_envelope(v)
   if req['op'] in ('start','extend','measure'):assert v['writes']==1 and v['generation_sha256']!=self.g;self.g=v['generation_sha256']
   else:assert v['writes']==0;assert self.g is None or v['generation_sha256']==self.g;self.g=v['generation_sha256']
  return v
 def generation(self):return self.run({'op':'generation'})
 def call(self,op,id,payload=None,ok=True,g=None):return self.run({'op':op,'id':id,'generation_sha256':g or self.g,'payload':payload},ok,readonly=(op not in ('start','extend','measure') or not ok))
 def book(self,name):
  before=physical(self.db);p=subprocess.run([self.binary,self.db,'question-book'],capture_output=True,text=True,timeout=180);assert p.returncode==0,p.stderr
  b=json.loads(p.stdout);assert b['logical_sha256']==self.g and physical(self.db)==before;write(self.out/f'BOOK-{name}.json',b);return b
 def status(self,id):return self.call('status',id)['payload']
 def acquire(self,id,history):
  teachers=[]
  for i,(wanted,label,_) in enumerate(history):
   a=self.call('next',id)['payload']; x=a['next_experiment']; p=x['experiment'];assert p['index']==wanted
   t={'id':f'm{i}','experiment':wanted,'label':label,'scope':p['scene']['scope'],'experiment_sha256':x['experiment_sha256'],'root_sha256':a['root_sha256'],'prior_learning_sha256':a['learning_sha256'],'authored_source':'independent_authored_fixture_teacher','supersedes':None}
   if i==0:
    bad=copy.deepcopy(t);bad['scope']['revision']+=1;self.call('measure',id,bad,False)
    bad=copy.deepcopy(t);bad['experiment_sha256']='a'*64;self.call('measure',id,bad,False)
    self.call('measure',id,t,False,g='0'*64)
   v=self.call('measure',id,t)['payload'];assert v['entry']['teacher']==t;teachers.append(t)
  return teachers,self.status(id)
 def census(self,id):
  m=self.call('audit-manifest',id)['payload'];counts=m['counts'];table_sha=m['status']['table_sha256']; data={}
  for sec,cap in [('families',3),('hypotheses',128),('scenes',4),('pool',64),('cells',8),('raw_refs',128)]:
   allrows=[]
   for off in range(0,counts[sec],cap):
    n=min(cap,counts[sec]-off);p=self.call('audit-chunk',id,{'section':sec,'offset':off,'count':n,'table_sha256':table_sha})['payload']; assert (p['section'],p['offset'],p['count'],p['total'],p['table_sha256'])==(sec,off,n,counts[sec],table_sha) and ind.sha(p['rows'])==p['rows_sha256'] and len(p['rows'])==n;allrows.extend(p['rows'])
   assert len(allrows)==counts[sec];data[sec]=allrows
  inv=m['inventory_meta']|{'families':data['families'],'hypotheses':data['hypotheses']}; tab=m['table_meta']|{'cells':data['cells'],'raw_refs':data['raw_refs']}
  result={'inventory':inv,'scenes':data['scenes'],'pool':data['pool'],'table':tab,'learning':m['status']['learning'],'manifest':m};assert typed_pins.audit(result);write(self.out/f'CENSUS-{id}.json',result);return result
 def hold(self,id,cases):
  receipts=[]
  for a in range(0,len(cases),12):
   chunk=cases[a:a+12];qq=[q for q,w in chunk];v=self.call('apply-batch',id,qq)['payload']['rows'];assert len(v)==len(chunk)
   for row,(q,want)in zip(v,chunk):verify_envelope(row);assert row['payload']['prediction']['answer'] is want and row['payload']['request_sha256']==typed_pins.digest(typed_pins.query(q));receipts.append(row)
   # Entire batch exact in a second cold process. All query fields rederived.
   assert self.call('apply-batch',id,qq)['payload']['rows']==v
  return receipts

def audit_extension(got,initial):
 ex,rows,values,hist,alive=expected_extension();m=got['manifest'];inv=got['inventory'];table=got['table'];p=ext_payload();rp=initial['inventory']['registry_pin'];cs=initial['inventory']['families'][0]['frames'][0]['root']['concepts']
 assert inv['families'][:2]==initial['inventory']['families'];fam=inv['families'][2];assert fam['raw']==p['raw'] and len(fam['frames'])==1
 assert fam['cuts']==[{'positions':list(pos),'pattern':list(pattern),'rejection':list(reject)} for pos,pattern,reject in r.discover(p['raw'])]
 assert inv['hypotheses']==[{'frame_indices':[0,0,0],'aliases':[[s,typed(i)] for s,i in h.aliases],'model_indices':[r.PROGRAMS.index(m) for m in h.models]} for h in ex]
 assert m['saved']['parent_raw_indices']==[1244]*8 and m['saved']['parent']['inventory_sha256']==initial['manifest']['saved']['inventory_sha256']
 sc=[seal_scene(s,rp) for s in p['scenes']];assert sc==got['scenes'];assert got['pool']==[dict(x,family=2) for x in p['pool']]
 # Complete normalized exact cell map for each of the 256 raw references.
 seen={}; keys=[];refs=[]
 for h in ex:
  row=[]
  for (pair,w) in rows:
   slots=tuple(dict(h.aliases)[r.WORDS[i]] for i in pair);mo=h.models[2];c,k,order=mo;key=(w,c,k,tuple(slots[i] for i in order));mi=r.PROGRAMS.index(mo)
   if key not in seen:seen[key]=len(keys);keys.append((key,mi,slots,r.predict(mo,slots,r.scene('extension-train',w))))
   row.append(seen[key])
  refs.append(row)
 assert table['raw_refs']==refs and len(table['cells'])==len(keys)
 for actual,(key,mi,slots,truth) in zip(table['cells'],keys):
  w,c,k,args=key;mo=r.PROGRAMS[mi];mid=ind.model_id(mo,cs);assert actual['key']=={'scene_index':w,'concept':c,'definition_pin':mid['definition_pin'],'program':mid['program'],'ordered_arguments':[typed(x) for x in args]}
  assert (actual['first_family'],actual['first_frame_index'],actual['first_model_index'],actual['first_slots'])==(2,0,mi,[typed(s) for s in slots]);assert actual['truth']==('True' if truth else 'False') and actual['request']==ind.finite_request(cs,sc[w],mo,slots)
  verify_finite(actual['finite_receipt'],actual['request'],table['generation'],truth,k)
 assert got['learning']['raw_survivors']==alive and got['learning']['status']=='ReadyConditional' and got['learning']['effective']==[[j,a] for j,a,_ in sorted(hist)]
 return {'raw_hypotheses':len(ex),'raw_refs':sum(map(len,refs)),'unique_cells':len(keys),'selected':[x[0] for x in hist],'survivors':alive}

def verify_finite(receipt,q,g,truth,k):
 nodes=1 if k=='direct' else 7;known=1 if k=='direct' else 4
 proof={'ordered_unknown_atoms':[],'known_relevant_atoms':known,'ground_formula_nodes':nodes,'completion_count':1,'evaluation_work':nodes,'true_count':int(truth),'false_count':int(not truth),'results_sha256':ind.sha([truth]),'first_true_mask':0 if truth else None,'first_false_mask':None if truth else 0,'unknown_mask_contract':'bit i is truth of ordered_unknown_atoms[i], enumerate numeric masks ascending'}
 want={'schema':'idea-a12-authored-finite-receipt-v1','request_sha256':ind.sha(q),'generation_sha256':g,'scope_contract':'caller_attested_authored_fixture_only','status':'conditional_true' if truth else 'conditional_false','answer':truth,'complete':True,'proof':proof,'world_commitment':False,'observations_persisted':False,'human_semantics_acquired':False,'formal_general_fol_proof':False,'writes':0};want['receipt_sha256']=ind.sha(want);assert receipt==want

def audit_query(row,q,f,pair,w,split,h,cs,rp):
 pred=row['payload']['prediction'];expected=r.teacher(f,pair,r.scene(split,w));assert pred['answer'] is expected and len(pred['rows'])==len(pred['cells'])==1 and pred['world_commitment'] is False
 slots=tuple(dict(h.aliases)[r.WORDS[i]] for i in pair);mo=h.models[f];c,k,order=mo;cell=pred['cells'][0];s=seal_scene(q['scene'],rp);assert row['payload']['scene']==s and row['payload']['prior']['eligible_closed_authored_prior_absence'] is True
 assert pred['rows'][0]['alias_slots']==[typed(x) for x in slots] and pred['rows'][0]['family_index']==f and pred['rows'][0]['model_index']==r.PROGRAMS.index(mo) and pred['rows'][0]['cell_index']==0
 assert pred['rows'][0]['span_bindings']==[{'index':j,'surface':v[0],'start_byte':v[1],'end_byte':v[2]} for j,v in enumerate(r.tokenize(q['text'])) if h.frames[f][j] is None]
 assert cell['key']=={'scene_index':0,'concept':c,'definition_pin':ind.model_id(mo,cs)['definition_pin'],'program':ind.model_id(mo,cs)['program'],'ordered_arguments':[typed(slots[i]) for i in order]}
 assert cell['request']==ind.finite_request(cs,s,mo,slots);verify_finite(cell['finite_receipt'],cell['request'],row['generation_sha256'],expected,k)

def check_book(base,final,roots):
 # Independent complete key and kind census, linked exact parent and measurement chains.
 before={r['key']:r['record'] for r in base['records']};after={r['key']:r['record'] for r in final['records']};assert all(after[k]==v for k,v in before.items());assert len(after)-len(before)==sum(1+len(h) for _,_,h in roots)
 expected=set()
 for id,saved,history in roots:
  k='a12-raw-authored:'+id;expected.add(k);links={'AUTHORED_PARENT':'a12-raw-authored:'+saved['parent']['parent_id']} if saved['parent'] else {}
  assert after[k]=={'kind':'IdeaA12AuthoredRawInquiry','links':links,'value':saved}
  for i,e in enumerate(history):
   child=f'{k}:m:{i:08}';expected.add(child);l={'AUTHORED_INQUIRY':k}
   if i:l['PREVIOUS']=f'{k}:m:{i-1:08}'
   old=e['teacher']['supersedes']
   if old:l['SUPERSEDES_MEASUREMENT']=f'{k}:m:{next(j for j,v in enumerate(history) if v["teacher"]["id"]==old):08}'
   assert after[child]=={'kind':'IdeaA12AuthoredRawMeasurement','links':l,'value':e}
 assert set(after)-set(before)==expected
 # Exact typed Book record order: kind,value,links; Value subobjects sorted.
 b={k:{'kind':v['kind'],'value':sort_value(v['value']),'links':sort_value(v['links'])} for k,v in sorted(after.items())};assert sha(json.dumps(b,ensure_ascii=False,separators=(',',':')).encode())==final['logical_sha256']
def sort_value(v):
 if isinstance(v,dict):return {k:sort_value(x) for k,x in sorted(v.items())}
 if isinstance(v,list):return [sort_value(x) for x in v]
 return v

def main():
 p=argparse.ArgumentParser();p.add_argument('binary',type=Path);p.add_argument('seed',type=Path);p.add_argument('out',type=Path);p.add_argument('freeze',type=Path);a=p.parse_args();freeze=json.loads(a.freeze.read_text())
 assert freeze['binary_sha256']==sha_file(a.binary) and freeze['seed_sha256']==sha_file(a.seed)== 'fa77862e59b5051ca850d7a75c29ce466f81cf9bd885928c9035e0265358a5f3' and freeze['driver_sha256']==sha_file(Path(__file__)) and freeze['fixture_sha256']==ind.sha(start_payload()) and freeze['extension_fixture_sha256']==ind.sha(ext_payload()) and freeze['no_actual_output_before_freeze'] is True
 assert not a.out.exists();a.out.mkdir(parents=True);graph=a.out/'graph';graph.mkdir();db=graph/'idea.grafeo';shutil.copy2(a.seed,db);d=Driver(a.binary,db,a.out);d.generation();base=d.book('base');basegen=d.g
 assert not any(v['key'].startswith(('a12-raw-authored:','a12-role-authored:')) for v in base['records'])
 _,cs,rp,_,_,models,_,_,hist,alive=ind.expected();start=d.call('start','raw-initial',start_payload())['payload'];assert (start['raw_model_count'],start['raw_reference_count'],start['proof_cell_count'])==(1728,110592,288)
 assert d.call('apply','raw-initial',query(0,r.PAIR_HELD[0],'held',0))['payload']['prediction']['answer'] is None
 teachers,st=d.acquire('raw-initial',hist);assert st['learning']['raw_survivors']==alive==[1244] and st['learning']['status']=='ReadyConditional'
 initial=d.census('raw-initial');ia=ind.audit(initial);write(a.out/'INITIAL-INDEPENDENT-AUDIT.json',ia)
 hold=[(f,p,w)for f,p,w in product(range(2),r.PAIR_HELD,range(12))];cases=[(query(f,p,'held',w),r.teacher(f,p,r.scene('held',w)))for f,p,w in hold];receipts=d.hold('raw-initial',cases)
 for (f,p,w),(q,_),receipt in zip(hold,cases,receipts):audit_query(receipt,q,f,p,w,'held',models[alive[0]],cs,rp)
 # Nonvacuous exact query receipt verification and tampered row/proof refusal.
 for i in (0,59,60,119):
  q,w=cases[i];receipt=receipts[i];d.call('verify','raw-initial',{'query':q,'receipt':receipt});bad=copy.deepcopy(receipt);bad['payload']['prediction']['rows'].pop();d.call('verify','raw-initial',{'query':q,'receipt':bad},False)
 controls=[];q=query(0,r.PAIR_HELD[0],'held',0)
 for text in ('Zev follows Tali.','Néva definitely follows Tali.','Néva does not follow Tali.','Néva follows Tali?'):
  v=copy.deepcopy(q);v['text']=text;controls.append(('unknown-raw',d.call('apply','raw-initial',v)['payload']['prediction']['answer']));assert controls[-1][1] is None
 for name in ('missing','conflict','incomplete'):
  v=copy.deepcopy(q);s=v['scene']
  if name=='missing':s['facts']=[]
  elif name=='conflict':f=copy.deepcopy(s['facts'][0]);f['truth']=not f['truth'];f['complete_negative']=not f['truth'];s['facts'].append(f)
  else:s['domains'][0]['complete']=False
  controls.append((name,d.call('apply','raw-initial',v)['payload']['prediction']['answer']));assert controls[-1][1] is None
 # Parent extension: no supplied new concept or role id. Aliases reused by full parent survivor closure.
 ex,erows,ev,eh,ea=expected_extension();d.call('extend','raw-extension',ext_payload());_,es=d.acquire('raw-extension',eh);assert es['learning']['raw_survivors']==ea==[2]
 extension=d.census('raw-extension');eaudit=audit_extension(extension,initial);write(a.out/'EXTENSION-INDEPENDENT-AUDIT.json',eaudit)
 he=list(product(r.PAIR_HELD,range(12)));ecases=[(query(2,p,'extension-held',w),r.teacher(2,p,r.scene('extension-held',w)))for p,w in he];ereceipts=d.hold('raw-extension',ecases)
 for (p,w),(q,_),receipt in zip(he,ecases,ereceipts):audit_query(receipt,q,2,p,w,'extension-held',ex[ea[0]],cs,rp)
 # New generation; extension must preserve parent meanings and previous receipts fail stale.
 for f,p,w in ((0,r.PAIR_HELD[0],0),(1,r.PAIR_HELD[-1],11)):
  q=query(f,p,'held',w);a1=d.call('apply','raw-initial',q);a2=d.call('apply','raw-extension',q);assert a1['payload']['prediction']['answer']==a2['payload']['prediction']['answer']==r.teacher(f,p,r.scene('held',w))
 d.call('verify','raw-initial',{'query':cases[0][0],'receipt':receipts[0]},False)
 b=d.book('ready');check_book(base,b,[('raw-initial',initial['manifest']['saved'],initial['manifest']['history']),('raw-extension',extension['manifest']['saved'],extension['manifest']['history'])]);ready_graph=physical(db)
 # Genuine replay correction changes same-event to pooled-event program, child stale.
 st=d.status('raw-initial');t=copy.deepcopy(teachers[-1]);t.update(id='correction',supersedes=t['id'],label=not t['label'],prior_learning_sha256=st['learning_sha256']);res=d.call('measure','raw-initial',t)['payload'];assert res['status']['learning']['raw_survivors']==[1246]
 witness=query(1,(0,0),'held',6);v=d.call('apply','raw-initial',witness);assert v['payload']['prediction']['answer'] is True and r.teacher(1,(0,0),r.scene('held',6)) is False
 d.call('status','raw-extension',ok=False);d.call('apply','raw-extension',ecases[0][0],False);d.call('verify','raw-initial',{'query':cases[0][0],'receipt':receipts[0]},False)
 corrected=d.census('raw-initial');b2=d.book('corrected');check_book(base,b2,[('raw-initial',corrected['manifest']['saved'],corrected['manifest']['history']),('raw-extension',extension['manifest']['saved'],extension['manifest']['history'])]);d.log.close();d.reads.close()
 # External graph mutation on a separate disposable clone proves source staleness.
 stale_dir=a.out/'stale-source';stale_dir.mkdir();sdb=stale_dir/'idea.grafeo';shutil.copy2(db,sdb);sd=Driver(a.binary,sdb,stale_dir);sd.generation();old=sd.g
 p=subprocess.run([a.binary,sdb,'evidence-init','raw-stale-control'],capture_output=True,text=True,timeout=180);assert p.returncode==0,p.stderr;write(stale_dir/'MUTATION.json',{'stdout':p.stdout,'before':old,'physical_after':physical(sdb)});sd.g=None;sd.generation();assert sd.g!=old;sd.call('status','raw-initial',ok=False);sd.log.close();sd.reads.close()
 assert sha_file(a.seed)==freeze['seed_sha256'];write(a.out/'SUMMARY.json',{'scope':'caller_attested_authored_fixture_only','initial_independent':ia,'extension_independent':eaudit,'heldout_correct':len(receipts),'extension_heldout_correct':len(ereceipts),'cold_exact_heldout':len(receipts)+len(ereceipts),'controls':controls,'correction_survivor':[1246],'stale_extension':True,'stale_external_source':True,'complete_book_audit':True,'all_readonly_physical_exact':True,'ready_graph':ready_graph,'corrected_graph':physical(db),'initial_generation':basegen,'final_generation':d.g,'seed_unchanged':True,'world_commitment':False,'human_semantics_acquired':False})
if __name__=='__main__':main()
