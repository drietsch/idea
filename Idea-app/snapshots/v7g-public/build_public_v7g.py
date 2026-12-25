#!/usr/bin/env python3
"""Fresh v7g public seed from published v7f + only authored operational demos.
No private graph input, arbitrary record copying, external corpus or publishing.
The caller builds the exact reviewed source commit with Cargo --locked first.
"""
import argparse,collections,hashlib,json,pathlib,subprocess,sys,time
SOURCE_COMMIT='2be20193208b1086de65453f4ec3bdf6f365dd6a'
SOURCE_TREE='8a6f502ee9d739eedf7acf32c2717556cc1f0b039ba94f89b8195bde46583753'
BASE_ARCHIVE='24ce11d6ee87cb200b7b246b9e245a45663e4b954b487fe65ff7d121254633f4'
BASE_LOGICAL='216266383a30bba7c42cfc2bbb00305ae615d02546c6613b5167595781ed25c3'
BASE_RECORDS=2026
PUBLIC_POLICY='public-v7f-controlled-scope';DOC='public-v7f-authored-role-demo'
REPORT='public-v7g-report-scope';PLAN='public-v7g-plan-scope';LEDGER='public-v7g-controlled-lift';B0='public-v7g-boundary-v0';B1='public-v7g-boundary-v1'
LIGHT='public-v7g-light';HEAVY='public-v7g-heavy';OLD='public-v7g-seed-light';NEW='public-v7g-seed-heavy';CROSS='public-v7g-crossed-light';OTHER='public-v7g-crossed-heavy';UNSUPPORTED='public-v7g-unsupported'
LABEL='lift reaches platform';TARGET={'predicate':'lift','theme':'platform','time':'three-ticks','recipient':None}
REPORT_MATRIX='She did not say that he helped a dog.';REPORT_EMBEDDED='She said that he did not help a dog.'
PLAN_MATRIX='She did not plan to arrive.';PLAN_EMBEDDED='He planned not to help a dog.'
REPORT_APPLY='He said that she did not help a dog.';PLAN_APPLY=PLAN_MATRIX
BOUNDARY_QUESTION=f'In world {CROSS}, with load 2 and marker blue, does rig-3 lift platform during three-ticks?'
BOUNDARY_UNKNOWN_QUESTION=f'Under load 3 and marker amber in world {UNSUPPORTED}, which context applies?'
SAME_ATTESTATION='Authored fictional demo: these exact mentions refer to the same fictional entity.'
DISTINCT_ATTESTATION='Authored fictional demo: these exact mentions refer to distinct fictional entities.'
CONTEXT_ATTESTATION='Authored controlled reference seed context.'
CORRECTION_ATTESTATION='Authored synthetic same-truth source correction for provenance revision.'

def sha_bytes(b):return hashlib.sha256(b).hexdigest()
def sha(p):
 h=hashlib.sha256()
 with pathlib.Path(p).open('rb') as f:
  for b in iter(lambda:f.read(1024*1024),b''):h.update(b)
 return h.hexdigest()
def canonical(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':'))
def output(path,x):path.write_text(json.dumps(x,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
def require(cond,msg):
 if not cond:raise ValueError(msg)
class Api:
 def __init__(self,bin,db,trace=None):
  self.p=subprocess.Popen([str(bin),str(db),'serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,bufsize=1);self.trace=trace
 def __call__(self,op,expect_error=False,**args):
  req={'op':op,**args};self.p.stdin.write(canonical(req)+'\n');self.p.stdin.flush();line=self.p.stdout.readline();require(bool(line),'IDEA protocol closed');r=json.loads(line)
  if self.trace is not None:self.trace.append({'request':req,'ok':r['ok']})
  if expect_error:require(not r['ok'],f'{op} unexpectedly succeeded');return r
  if not r['ok']:raise ValueError(f'{op}: {r["error"]}')
  return r['result']
 def close(self):self.p.stdin.close();require(self.p.wait()==0,'IDEA protocol process failed')

def world(actual,rp,rn,pp,pn,pop):return {'actual':actual,'report_positive':rp,'report_negative':rn,'plan_positive':pp,'plan_negative':pn,'population':pop}
def operational_truth(family,boundary,w):
 # Independent complete-log simulation channel, not learner predictions.
 if family=='Report':return (not w['report_positive']) if boundary=='Matrix' else w['report_negative']
 if family=='Plan':return (not w['plan_positive']) if boundary=='Matrix' else w['plan_negative']
 raise ValueError('unsupported toy observation family')
def scope_acquire(api):
 require(api('negation-scope-status',id=PUBLIC_POLICY)['status']=='active','published v7f scope policy absent')
 specs=[(REPORT,'Report',[(REPORT_MATRIX,'Matrix',world(True,False,False,True,False,[True,False])),(REPORT_EMBEDDED,'Embedded',world(False,True,True,False,False,[False,True]))]),(PLAN,'Plan',[(PLAN_MATRIX,'Matrix',world(False,True,False,False,False,[False,True])),(PLAN_EMBEDDED,'Embedded',world(True,False,False,True,True,[True,False]))])]
 results={}
 for binding,family,cases in specs:
  obs=[{'id':f'{family.lower()}-{boundary.lower()}','sentence':sentence,'world':w,'truth':operational_truth(family,boundary,w),'source':'caller_attested_controlled_measurement'} for sentence,boundary,w in cases]
  spec={'closed_family_domain':['Report','Plan'],'domain_attestation':'caller_attested_closed_operational_domain','observations':obs}
  result=api('a7h-scope-acquire',id=binding,policy=PUBLIC_POLICY,spec=spec);require(result['records_appended']==1 and result['outcome']['status']=='learned_operational_operator_family' and result['outcome']['learned_family']==family and result['world_commitment'] is False,f'{family} operational binding not learned');results[family]=result
 return results

def reference_demo(api):
 snap=api('role-document-view',id=DOC);require(snap['source']['text']=='Mávren arrived.\nMávren followed Tolvi.\nMávren was surrounded by Tolvi.','unexpected public authored role document')
 groups={name:sorted([m for m in snap['mentions'] if m['head']['surface']==name],key=lambda m:m['phrase']['start_byte']) for name in ['Mávren','Tolvi']};require(len(groups['Mávren'])==3 and len(groups['Tolvi'])==2,'unexpected public authored mention inventory')
 a,b,c=[m['id'] for m in groups['Mávren']];d,e=[m['id'] for m in groups['Tolvi']]
 before=api('role-reference-status',id=DOC,target=c);require(before['status']=='unresolved_reference','unearned prior identity')
 for x,y,same in [(b,a,True),(c,b,True),(e,d,True),(b,d,False)]:
  f={'target':x,'candidate':y,'same':same,'attestation':SAME_ATTESTATION if same else DISTINCT_ATTESTATION,'supersedes':None};r=api('role-reference-feedback',id=DOC,feedback=f);require(r['world_commitment'] is False,'reference feedback asserted truth')
 same=api('role-reference-pair',id=DOC,target=c,candidate=a);different=api('role-reference-pair',id=DOC,target=c,candidate=e)
 require(same['status']=='supported_same_reference' and len(same['witness']['steps'])==2,'transitive equality missing')
 require(different['status']=='supported_distinct_reference','distinct identity witness missing')
 require(api('role-reference-verify',id=DOC,witness=same['witness'])['verified'] and api('role-reference-verify',id=DOC,witness=different['witness'])['verified'],'reference witness invalid')
 return {'same_pair':[c,a],'different_pair':[c,e],'same_witness':same['witness'],'different_witness':different['witness'],'feedback_count':4}

def rig(d):return f'rig-{d}'
def features(load,marker):return {'load':load,'marker':marker}
def make_world(api,w,load,marker):
 api('observe',id=w,world={'objects':{rig(d):{'drive':str(d)} for d in range(8)},'complete_objects':True})
 packet={'schema':'context-boundary-features-v1','features':features(load,marker)};r=api('evidence-apply',id=LEDGER,mutation={'op':'source','source':{'id':w,'world':w,'attestation':canonical(packet)}})
 return r['revision']-1

def lift_observe(api,w,load,drive,purpose,correction=None):
 # Independent controlled finite state transition simulator; same supplied
 # physical recipe as public source test, not truth table learned by model.
 h=v=0;trace=[];reached=False
 for _ in range(3):
  v+=drive-load;nxt=h+v
  if nxt<=0:h=v=0
  elif nxt>=6:h=6;v=0;reached=True
  else:h=nxt
  trace.append({'height':h,'velocity':v})
 truth=reached if correction is None else correction[1]
 payload={'schema':'authored-lift-trace-v1','world':w,'purpose':purpose,'load':load,'drive':drive,'trace':trace,'measured':reached,'reported':truth,'synthetic_correction':correction is not None}
 payload=canonical(payload);digest=sha_bytes(payload.encode());artifact={'payload':payload,'digest':digest}
 event={'world':w,'agent':rig(drive),**TARGET};o={'source':w,'artifact':f'artifact-{digest}','artifact_digest':digest,'evidence_locator':'/trace','event':event,'truth':'Positive' if truth else 'Negative','extent':'WitnessedOccurrence' if truth else 'FullNegativeCoverage'}
 mutation={'op':'observe','observation':o,'artifact':artifact} if correction is None else {'op':'correct','old':correction[0],'replacement':o,'artifact':artifact,'reason':CORRECTION_ATTESTATION}
 r=api('evidence-apply',id=LEDGER,mutation=mutation);return r['revision']-(2 if correction is not None else 1)

def seed(api,w,c,load,marker):
 source=make_world(api,w,load,marker);api('context-register',id=c,descriptor=features(load,marker));api('context-bind',world=w,context=c,ledger=LEDGER,source_index=source,attestation=CONTEXT_ATTESTATION)
 inquiry=f'public-v7g-seed-inquiry-{c}';step=api('context-start',id=inquiry,label=LABEL,world=w,context=c,target=TARGET);count=0
 while step['status']=='ask':
  d=int(step['experiment']['entity'].removeprefix('rig-'));index=lift_observe(api,w,load,d,'seed-learning');step=api('context-feedback',id=inquiry,world=w,entity=rig(d),ledger=LEDGER,observation=index,active=True);count+=1
  require(count<=8,'seed active inquiry budget')
 require(step['status']=='learned','reference program not identified');p=api('context-activate',id=inquiry);return source,p['activated'],inquiry

def spec(previous=None):return {'label':LABEL,'target':TARGET,'domains':{'load':{'kind':'integer','values':[2,4]},'marker':{'kind':'category','values':['amber','blue']}},'references':[{'context':LIGHT,'world':OLD},{'context':HEAVY,'world':NEW}],'probes':[{'id':rig(d),'entities':[rig(d),rig(d)]} for d in range(8)],'supersedes':previous}
def case(api,id,name,w,d,index,purpose,experiment=None):return api('boundary-measure',id=id,spec={'id':name,'world':w,'entity':rig(d),'probe':rig(d),'observation':index,'purpose':purpose,'experiment':experiment})
def bind(api,id,w,load):
 indices=[]
 for d in range(8):
  index=lift_observe(api,w,load,d,'applicability');case(api,id,f'check-{w}-{d}',w,d,index,'applicability');indices.append(index)
 api('boundary-bind',id=id,world=w);return indices

def context_demo(api):
 api('evidence-init',id=LEDGER)
 old,p0,i0=seed(api,OLD,LIGHT,2,'amber');new,p1,i1=seed(api,NEW,HEAVY,4,'blue');cross=make_world(api,CROSS,2,'blue');other=make_world(api,OTHER,4,'amber');unknown=make_world(api,UNSUPPORTED,3,'amber')
 api('boundary-start',id=B0,spec=spec());
 for w,i in [(OLD,old),(NEW,new),(CROSS,cross),(OTHER,other),(UNSUPPORTED,unknown)]:api('boundary-world',id=B0,world=w,ledger=LEDGER,source_index=i)
 ia=lift_observe(api,OLD,2,3,'boundary-seed');ib=lift_observe(api,NEW,4,3,'boundary-seed');case(api,B0,'seed-a',OLD,3,ia,'boundary');status=case(api,B0,'seed-b',NEW,3,ib,'boundary');require(len(status['surviving_candidates'])==2,'expected two correlated boundary hypotheses')
 require(api('boundary-infer',id=B0,world=CROSS)['status']=='ambiguous_context','unearned context before intervention');require(api('boundary-infer',id=B0,world=UNSUPPORTED)['status']=='unsupported_feature_domain','unsupported domain incorrectly assigned')
 for name,load,marker in [('correlated-a',2,'amber'),('correlated-b',4,'blue')]:api('boundary-experiment',id=B0,spec={'id':name,'features':features(load,marker),'probe':'rig-3'})
 require(api('boundary-next',id=B0)['status']=='ambiguous_no_distinguishing_permitted_experiment','correlated experiments incorrectly distinguish')
 api('boundary-experiment',id=B0,spec={'id':'cross-probe','features':features(2,'blue'),'probe':'rig-3'});require(api('boundary-next',id=B0)['choice']['experiment']['id']=='cross-probe','active cross-probe not selected')
 ic=lift_observe(api,CROSS,2,3,'intervention');case(api,B0,'cross-case',CROSS,3,ic,'boundary','cross-probe');act=api('boundary-activate',id=B0);require(act['activation']['boundary']=={'op':'greater','feature':'load','cut':2,'second_when_true':True},'unexpected learned boundary')
 require(api('boundary-member',id=B0,world=CROSS,entity='rig-3')['status']=='missing_derived_binding','unearned applicability');cross_cases=bind(api,B0,CROSS,2);other_cases=bind(api,B0,OTHER,4)
 q0=api('boundary-member',id=B0,world=CROSS,entity='rig-3');q1=api('boundary-member',id=B0,world=OTHER,entity='rig-3');require(q0['answer'] is True and q1['answer'] is False,'crossed-context predictions mismatch')
 # Same-truth synthetic corrections deliberately test evidence identity
 # invalidation, not a purported second real physical observation.
 corrected=lift_observe(api,CROSS,2,7,'applicability-receipt-correction',(cross_cases[7],True));require(api('boundary-member',id=B0,world=CROSS,entity='rig-3')['status']=='binding_evidence_challenged','applicability correction did not challenge prior binding');require(api('boundary-member',id=B0,world=OTHER,entity='rig-3')==q1,'unrelated binding changed')
 ic2=lift_observe(api,CROSS,2,3,'boundary-receipt-correction',(ic,True));require(api('boundary-status',id=B0)['status']=='boundary_challenged','old boundary activation not challenged')
 api('boundary-start',id=B1,spec=spec(B0));
 for w,i in [(OLD,old),(NEW,new),(CROSS,cross),(OTHER,other),(UNSUPPORTED,unknown)]:api('boundary-world',id=B1,world=w,ledger=LEDGER,source_index=i)
 case(api,B1,'seed-a',OLD,3,ia,'boundary');case(api,B1,'seed-b',NEW,3,ib,'boundary');case(api,B1,'corrected',CROSS,3,ic2,'boundary');api('boundary-activate',id=B1)
 for d in range(8):case(api,B1,f'revised-cross-check-{d}',CROSS,d,corrected if d==7 else cross_cases[d],'applicability')
 api('boundary-bind',id=B1,world=CROSS)
 for d in range(8):case(api,B1,f'revised-other-check-{d}',OTHER,d,other_cases[d],'applicability')
 api('boundary-bind',id=B1,world=OTHER)
 q=api('boundary-member',id=B1,world=CROSS,entity='rig-3');other_q=api('boundary-member',id=B1,world=OTHER,entity='rig-3');require(q['answer'] is True and other_q['answer'] is False,'revised typed boundary mismatch')
 return {'reference_programs':[p0,p1],'reference_inquiries':[i0,i1],'old_boundary':B0,'active_boundary':B1,'ledger':LEDGER,'worlds':[OLD,NEW,CROSS,OTHER,UNSUPPORTED],'contexts':[LIGHT,HEAVY],'cross':q,'other':other_q,'ledger_revision':api('evidence-view',id=LEDGER)['revision']}

def audit_new(api,base_api,base_audit,final_audit,context):
 # Traverse only new reachable nodes; an actual base lookup excludes any old
 # public source node, even when linked by a newly induced implication.
 roots=[f'a7h-raw-scope:{REPORT}',f'a7h-raw-scope:{PLAN}',f'role-reference:{DOC}',f'evidence:{LEDGER}',f'context-boundary:{B0}',f'context-boundary:{B1}']+[f'world:{w}' for w in context['worlds']]+[f'concept-context:context:{c}' for c in context['contexts']]+[f'concept-inquiry:{i}' for i in context['reference_inquiries']]+context['reference_programs']
 queue=collections.deque(roots);seen=set();records={}
 # Generic newly induced implications/program activations may not have our
 # namespace. They are admitted only through the exact new graph edge and
 # if truly absent from the known published base.
 while queue:
  k=queue.popleft()
  if k in seen:continue
  seen.add(k)
  if 'public-v7g-' not in k and not k.startswith(f'role-reference:{DOC}'):
   # avoid an exception for expected absent keys
   try:base_api('explain',key=k);continue
   except ValueError as e:require('unknown graph record' in str(e),f'base audit error: {e}')
  r=api('explain',key=k);records[k]=r['record']
  for t in r['record']['links'].values():queue.append(t)
  for x in r['incoming']:queue.append(x['key'])
 require(len(records)==final_audit['records']-base_audit['records'],f'unexpected new record inventory: {len(records)} vs {final_audit["records"]-base_audit["records"]}')
 counts=collections.Counter(r['kind'] for r in records.values());delta={k:v-base_audit['kinds'].get(k,0) for k,v in final_audit['kinds'].items() if v!=base_audit['kinds'].get(k,0)};require(dict(counts)==delta,'new record kinds differ from actual append delta')
 return records,dict(counts)

def main():
 p=argparse.ArgumentParser(description=__doc__)
 for name in ['source_checkout','idea_bin','v7f_manifest','restore_script','destination','receipts']:
  p.add_argument('--'+name.replace('_','-'),required=True,type=pathlib.Path)
 a=p.parse_args();dest=a.destination.absolute();receipt=a.receipts.absolute();receipt.mkdir(parents=True,exist_ok=False)
 commit=subprocess.check_output(['git','-C',str(a.source_checkout),'rev-parse','HEAD'],text=True).strip();require(commit==SOURCE_COMMIT,'source checkout differs from reviewed exact commit')
 tracked=subprocess.check_output(['git','-C',str(a.source_checkout),'ls-files','-z','Rust-Research']).decode().split('\x00');tracked=sorted((x for x in tracked if x),key=pathlib.PurePosixPath)
 tree=[{'path':x,'bytes':(a.source_checkout/x).stat().st_size,'sha256':sha(a.source_checkout/x)} for x in tracked]
 require(len(tree)==76 and sha_bytes(canonical(tree).encode())==SOURCE_TREE,'tracked Rust source tree differs from reviewed receipt')
 require(not dest.exists(),'destination must be fresh');m=json.loads(a.v7f_manifest.read_text());require(m['archive']['sha256']==BASE_ARCHIVE and m['logical_main_graph']['sha256']==BASE_LOGICAL,'unexpected public v7f manifest')
 start=time.monotonic();subprocess.run([sys.executable,str(a.restore_script),str(a.v7f_manifest),str(dest)],check=True);restore_seconds=time.monotonic()-start
 # Separate baseline restore for audit key existence checks, no private graph.
 base=receipt/'base-public-audit-copy';subprocess.run([sys.executable,str(a.restore_script),str(a.v7f_manifest),str(base)],check=True,stdout=subprocess.DEVNULL)
 b=a.idea_bin.absolute();trace=[];api=Api(b,dest/'idea.grafeo',trace);base_api=Api(b,base/'idea.grafeo');
 def cli_audit(db):return json.loads(subprocess.run([str(b),str(db),'snapshot-audit'],check=True,capture_output=True,text=True).stdout)
 ba=cli_audit(dest/'idea.grafeo');require(ba['logical_sha256']==BASE_LOGICAL and ba['records']==BASE_RECORDS,'base graph logical mismatch');output(receipt/'base-audit.json',ba)
 scope=scope_acquire(api);output(receipt/'scope-bindings.json',scope)
 reference=reference_demo(api);output(receipt/'reference-demo.json',reference)
 context=context_demo(api);output(receipt/'controlled-context.json',context)
 # Cold API queries reopen the DB on every request by design; check exact
 # bindings and source provenance, not unrestricted English correctness.
 report=api('a7h-scope-apply',id=REPORT,policy=PUBLIC_POLICY,sentence=REPORT_APPLY,world=world(True,False,True,True,False,[False,True,True]));require(report['status']=='conditional_raw_scope_prediction' and report['answer'] is True and report['acquisition_replay_verified'] is True,'cold Report binding failed')
 plan=api('a7h-scope-apply',id=PLAN,policy=PUBLIC_POLICY,sentence=PLAN_APPLY,world=world(True,False,False,False,True,[True,False,True]));require(plan['status']=='conditional_raw_scope_prediction' and plan['answer'] is True and plan['acquisition_replay_verified'] is True,'cold Plan binding failed')
 q=api('boundary-ask-english',id=B1,question=BOUNDARY_QUESTION);require(q['answer'] is True,'cold explicit-context English query failed')
 uq=api('boundary-ask-english',id=B1,question=BOUNDARY_UNKNOWN_QUESTION);require(uq['answer'] is None,'unsupported feature domain not withheld')
 output(receipt/'cold-new-checks-private.json',{'report':report,'plan':plan,'context_question':q,'unsupported_question':uq})
 final=cli_audit(dest/'idea.grafeo');output(receipt/'final-audit.json',final)
 records,counts=audit_new(api,base_api,ba,final,context);output(receipt/'new-records-private-audit.json',records);output(receipt/'api-trace-private.json',trace)
 api.close();base_api.close()
 output(receipt/'build-receipt.json',{'source_commit':commit,'idea_binary_sha256':sha(b),'base_archive_sha256':BASE_ARCHIVE,'base_logical_sha256':BASE_LOGICAL,'restore_wall_seconds':round(restore_seconds,3),'logical_main_graph':{'records':final['records'],'sha256':final['logical_sha256']},'added_record_count':len(records),'added_kinds':counts,'scope_binding_count':2,'reference_feedback_count':4,'context_ledger_revision':context['ledger_revision'],'world_commitment':False,'new_independent_evaluation':False})
 print('Fresh public candidate graph:',dest)
if __name__=='__main__':main()
