import json,pathlib
D=pathlib.Path(__file__).parent
l=json.load(open(D/'learn-report.json'));r=json.load(open(D/'test-report.json'));i=json.load(open(D/'certificate-check.json'))
g={'selective_revision':l['changed']==['cabin','office'] and i['falsified']==['cabin','office'] and len(i['unchanged'])==4 and len(i['revalidated'])==4,
   'action_invention':l['rent_reuse']>=1 and i['rent_calls']>=1 and r['tasks']['rent']['correct']==2048,
   'explicit_context':r['worlds']==2048 and r['correct']==r['total']==i['correct']==i['total']==26624 and r['old_cabin_proof']['conditional_proof'] and r['new_cabin_proof']['conditional_proof'],
   'unknown_context':r['unknown_correct']==r['unknown_total']==i['unknown_correct']==i['unknown_total']==14336 and r['abstentions']==i['abstentions']>2048,
   'cold_graph':r['version_graph']['cold_verified'] and r['version_graph']['revised_links']==['cabin','office'] and l['version_graph']==r['version_graph'] and (D/'cold-test.log').read_text().strip()=='byte-identical'}
z={'gates':g,'passed':sum(g.values()),'learning':l,'evaluation':r,'independent':i}
(D/'score.json').write_text(json.dumps(z,indent=2));print(json.dumps(z,indent=2))
