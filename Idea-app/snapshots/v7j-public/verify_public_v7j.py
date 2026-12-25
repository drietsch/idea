#!/usr/bin/env python3
"""Cold read-only verification of reviewed public v7j archive, no new training."""
import argparse,pathlib,subprocess,time,json
from verify_inherited_v7h import Api,inventory,check
PROFILES=[('a9j-public-comp-a','two_pass_and_failure',15),('a9j-public-comp-b','both_overlap_and_external_scope',14)]
PROCEDURES=[
 ('proc-485d6364886936caf1295d6126c4b981d693cf46976a1e31de6c95be11b0eebc','nat',4,4,0),
 ('proc-0187a5039399b4c326c5dd2139190e962ddc4da475c0bd721f5bbc82581b93b8','bool',3,6,1),
 ('proc-ca17f4aa0a4a6e734ff00be2b94b7bffe901437cf88ee04a40744e7f89430740','bool',2,7,2)]
def world(u,r,s):return {'universe':u,'restrictor':r,'scope':s,'complete_membership':True}
WORLDS=[
 world(['unit-d','unit-a','unit-b','unit-c'],['unit-a','unit-b','unit-c'],['unit-a','unit-b','unit-d']),
 world(['unit-a','unit-b','unit-c'],['unit-a','unit-b'],['unit-a','unit-b']),
 world(['unit-a','unit-b'],[],['unit-a'])]
OUTSIDE=world(['guard-a','guard-b','guard-c','guard-d','guard-e'],['guard-a','guard-b'],['guard-a'])
def truth(profile,w):
 r,s=set(w['restrictor']),set(w['scope'])
 return len(r&s)>=2 and bool(r-s) if profile=='two_pass_and_failure' else bool(r&s) and bool(s-r)
def main():
 p=argparse.ArgumentParser(description=__doc__)
 for name in ('manifest','data','idea'):p.add_argument(name,type=pathlib.Path)
 p.add_argument('--v7g-verifier',required=True,type=pathlib.Path);p.add_argument('--v7f-verifier',required=True,type=pathlib.Path)
 a=p.parse_args();m=json.loads(a.manifest.read_text());db=a.data/'idea.grafeo';b=a.idea.resolve();t=time.monotonic();tests=[]
 before=inventory(a.data,m)
 inherited=json.loads(subprocess.run(['python3',str(pathlib.Path(__file__).with_name('verify_inherited_v7h.py')),str(a.manifest),str(a.data),str(b),'--v7g-verifier',str(a.v7g_verifier),'--v7f-verifier',str(a.v7f_verifier)],check=True,capture_output=True,text=True,timeout=1200).stdout)
 check(inherited['status']=='passed' and inherited['check_count']==41,'inherited v7h checks changed');tests+=inherited['checks']
 api=Api(b,db)
 try:
  for id,profile,n in PROFILES:
   x=api('procedural-status',id=id);check(x['status']=='active' and x['event_count']==n and x['survivor_count']==1 and x['independent_acquisition_replay'] is True,'procedural status')
   check(x['human_semantics_acquired'] is False and x['world_commitment'] is False and x['active_policy']['finite_program_proof']['worlds_checked']==340,'unearned procedural claim')
   tests.append(id+' active conditional finite policy and replay')
   for w in WORLDS:
    r=api('procedural-apply',id=id,world=w);check(r['answer'] is truth(profile,w) and r['status']=='conditional_bounded_operational_prediction','procedural answer')
    check(api('procedural-verify',id=id,world=w,receipt=r)['verified'] is True,'procedural receipt');tests.append(id+' conditional cold prediction and proof')
   r=api('procedural-apply',id=id,world=OUTSIDE);check(r['answer'] is None,'outside procedural domain answered')
   check(api('procedural-verify',id=id,world=OUTSIDE,receipt=r)['verified'] is True,'outside procedural receipt');tests.append(id+' outside finite universe abstention')
  inv=api('procedure-list');check(inv['total_procedures']==3 and not inv['truncated'],'procedure-list count')
  for i,(id,ty,compact,expanded,depth) in enumerate(PROCEDURES):
   d=api('procedure-status',id=id);check(d['current_valid'] and d['signature']['return_type']==ty and d['compact_nodes']==compact and d['expanded_nodes']==expanded and d['dependency_depth']==depth,'procedure exact shape')
   check(d['substitution_proof']['worlds_checked']==340 and d['search_benefit_claimed'] is False,'unearned library benefit')
   tests.append(id+' exact procedure type and provenance')
   for w in WORLDS:
    k=len(set(w['restrictor'])&set(w['scope']));expected=[{'type':'nat','value':k},{'type':'bool','value':k>0},{'type':'bool','value':k==0}][i]
    r=api('procedure-apply',id=id,world=w);check(r['result']==expected and r['status']=='conditional_bounded_procedure_result' and r['search_benefit_claimed'] is False,'procedure result')
    check(api('procedure-verify',id=id,world=w,receipt=r)['verified'] is True,'procedure receipt');tests.append(id+' exact typed cold result with replay')
   r=api('procedure-apply',id=id,world=OUTSIDE);check(r['status']=='abstain_outside_verified_finite_domain' and r['result'] is None,'outside procedure domain answered')
   check(api('procedure-verify',id=id,world=OUTSIDE,receipt=r)['verified'] is True,'outside procedure receipt');tests.append(id+' outside finite universe abstention')
 finally:api.close()
 check(inventory(a.data,m)==before,'read-only archive changed')
 print(json.dumps({'status':'passed','checks':tests,'check_count':len(tests),'inherited_checks':41,'procedural_status':2,'procedural_predictions':6,'procedural_outside_domain':2,'procedure_status':3,'procedure_predictions':9,'procedure_outside_domain':3,'logical_main_graph':m['logical_main_graph'],'all_manifest_files_byte_identical_after_read_only_checks':True,'new_independent_evaluation':False,'cold_cli_wall_seconds':round(time.monotonic()-t,3)},indent=2))
if __name__=='__main__':main()
