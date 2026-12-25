import json,pathlib
D=pathlib.Path(__file__).parent;m=json.load(open(D/'test-meta.json'));r=json.load(open(D/'test-report.json'));eligible=m['counts']['eligible'];out={}
for k,s in r['metrics'].items():
 assert s['n']==eligible
 out[k]={'n':eligible,'correct':s['correct'],'answered':s['answered'],'exact_all':s['correct']/eligible,'coverage':s['answered']/eligible,'accuracy_answered':s['correct']/max(s['answered'],1),'true_correct':s['true_correct'],'false_correct':s['false_correct']}
p=out['tree_selective'];f=out['tree_forced'];b=out['phase34_forced'];q=out['phase34_strict'];g={'fresh':eligible>=2000 and len(m['target_words'])>=16,'selective':p['accuracy_answered']>=.70 and p['coverage']>=.35,'forced':f['exact_all']>=.60,'forced_gain':f['exact_all']-b['exact_all']>=.025,'selective_gain':(p['accuracy_answered']>=q['accuracy_answered']-.02 and p['coverage']-q['coverage']>=.10) or (p['accuracy_answered']>=q['accuracy_answered']+.05 and p['coverage']>=q['coverage']-.05)};z={'metrics':out,'gates':g,'passed':sum(g.values())};(D/'score.json').write_text(json.dumps(z,indent=2));print(json.dumps(z,indent=2))
