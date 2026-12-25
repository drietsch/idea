import json,pathlib
D=pathlib.Path(__file__).parent;r=json.load(open(D/'test-consensus.json'));i=json.load(open(D/'certificate-check.json'))
g={'novel_human':r['n']>=300,'accuracy_coverage':r['coverage']>=.40 and r['accuracy']>=.85,'overall':r['overall']>=.30,'independent_reuse':i['rows_checked']==r['n'] and i['correct']==r['correct'] and i['answered']==r['answered'] and i['learned_relation_program_uses']>0,'cold':(D/'cold-test.log').read_text().strip()=='byte-identical' and 'test result: ok' in (D/'unit-tests.log').read_text()}
s={'gates':g,'passed':sum(g.values()),'test':{k:v for k,v in r.items()if k!='details'},'full':{k:v for k,v in json.load(open(D/'test-full.json')).items()if k!='details'},'independent':i}
(D/'score.json').write_text(json.dumps(s,indent=2));print(json.dumps(s,indent=2))
