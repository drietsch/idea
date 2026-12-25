#!/usr/bin/env python3
"""Cold-verify public v7g (read-only APIs, exact-source binary)."""
import argparse,json,pathlib,subprocess,time,tempfile
POLICY='public-v7f-controlled-scope';DOC='public-v7f-authored-role-demo';REPORT='public-v7g-report-scope';PLAN='public-v7g-plan-scope';B0='public-v7g-boundary-v0';B1='public-v7g-boundary-v1';CROSS='public-v7g-crossed-light';OTHER='public-v7g-crossed-heavy';UNSUPPORTED='public-v7g-unsupported';LEDGER='public-v7g-controlled-lift'
REPORT_APPLY='He said that she did not help a dog.';PLAN_APPLY='She did not plan to arrive.'
BOUNDARY_QUESTION=f'In world {CROSS}, with load 2 and marker blue, does rig-3 lift platform during three-ticks?'
BOUNDARY_UNKNOWN_QUESTION=f'Under load 3 and marker amber in world {UNSUPPORTED}, which context applies?'
def check(b,msg):
 if not b:raise ValueError(msg)
class Api:
 def __init__(self,b,db):self.p=subprocess.Popen([str(b),str(db),'serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,bufsize=1)
 def __call__(self,op,**args):
  self.p.stdin.write(json.dumps({'op':op,**args},ensure_ascii=False)+'\n');self.p.stdin.flush();r=json.loads(self.p.stdout.readline());check(r['ok'],f'{op}: {r.get("error")}');return r['result']
 def close(self):self.p.stdin.close();check(self.p.wait()==0,'protocol failed')
def world(actual,rp,rn,pp,pn,pop):return {'actual':actual,'report_positive':rp,'report_negative':rn,'plan_positive':pp,'plan_negative':pn,'population':pop}
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('manifest',type=pathlib.Path);p.add_argument('data',type=pathlib.Path);p.add_argument('idea',type=pathlib.Path);p.add_argument('--v7f-verifier',type=pathlib.Path,required=True);a=p.parse_args();m=json.loads(a.manifest.read_text());db=a.data/'idea.grafeo';b=a.idea.absolute();t=time.monotonic();tests=[]
 # Reuse previously reviewed v7f cold-check implementation. Public v7g
 # manifest retains the exact base-prior inventory and updated logical SHA.
 base=json.loads(subprocess.run(['python3',str(a.v7f_verifier),str(a.manifest),str(a.data),str(b)],capture_output=True,text=True,check=True).stdout)
 check(base['status']=='passed' and base['check_count']==14,'base v7f functionality changed');tests.extend(base['checks'])
 api=Api(b,db)
 for binding,family,sentence,w in [(REPORT,'Report',REPORT_APPLY,world(True,False,True,True,False,[False,True,True])),(PLAN,'Plan',PLAN_APPLY,world(True,False,False,False,True,[True,False,True]))]:
  x=api('a7h-scope-status',id=binding);check(x['outcome']['status']=='learned_operational_operator_family' and x['outcome']['learned_family']==family and x['world_commitment'] is False,'raw scope binding mismatch')
  x=api('a7h-scope-apply',id=binding,policy=POLICY,sentence=sentence,world=w);check(x['status']=='conditional_raw_scope_prediction' and x['answer'] is True and x['acquisition_replay_verified'] is True and x['world_commitment'] is False,'conditional raw scope execution mismatch');tests.append(f'{family} operational binding and cold acquisition replay')
 snap=api('role-document-view',id=DOC);groups={name:sorted([x for x in snap['mentions'] if x['head']['surface']==name],key=lambda x:x['phrase']['start_byte']) for name in ['Mávren','Tolvi']};check(len(groups['Mávren'])==3 and len(groups['Tolvi'])==2,'authored mention inventory mismatch');aa,bb,cc=[x['id'] for x in groups['Mávren']];dd,ee=[x['id'] for x in groups['Tolvi']]
 for target,candidate,expected in [(cc,aa,'supported_same_reference'),(cc,ee,'supported_distinct_reference')]:
  r=api('role-reference-pair',id=DOC,target=target,candidate=candidate);check(r['status']==expected and r['global_identity_inferred'] is False and r['world_commitment'] is False,'local reference evidence mismatch');check(api('role-reference-verify',id=DOC,witness=r['witness'])['verified'] is True,'reference proof mismatch');tests.append(f'cold local reference evidence: {expected}')
 check(api('role-reference-status',id=DOC,target=cc)['historical_observations']==4,'reference feedback count mismatch')
 old=api('boundary-status',id=B0);new=api('boundary-status',id=B1);check(old['status']=='boundary_challenged' and new['status']=='activated','context boundary revision not preserved');tests.append('historical challenged and active revised boundary')
 x=api('boundary-member',id=B1,world=CROSS,entity='rig-3');y=api('boundary-member',id=B1,world=OTHER,entity='rig-3');check(x['answer'] is True and y['answer'] is False,'crossed-context predictions mismatch');tests.append('typed crossed-context predictions and independent applicability receipts')
 x=api('boundary-ask-english',id=B1,question=BOUNDARY_QUESTION);check(x['answer'] is True and x['world_commitment'] is False,'explicit-context English query mismatch');tests.append('cold explicit-context English query')
 x=api('boundary-ask-english',id=B1,question=BOUNDARY_UNKNOWN_QUESTION);check(x['answer'] is None,'unsupported context not withheld');tests.append('unsupported feature/context question abstention')
 x=api('evidence-view',id=LEDGER);check(x['revision']==m['inventory']['controlled_context_ledger_revision'],'controlled evidence ledger revision mismatch');tests.append('controlled source observation and correction history')
 api.close();print(json.dumps({'status':'passed','checks':tests,'check_count':len(tests),'cold_cli_wall_seconds':round(time.monotonic()-t,3),'logical_main_graph':m['logical_main_graph'],'new_independent_evaluation':False},indent=2))
if __name__=='__main__':main()
