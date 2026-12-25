import json,pathlib
D=pathlib.Path(__file__).parent
l=json.load(open(D/'learn-report.json'));r=json.load(open(D/'test-report.json'));i=json.load(open(D/'certificate-check.json'))
t=r['tasks'];v=json.dumps(l['programs']['distance'])
g={'numeric_invention':'Add'in v and 'Abs'in v and t['distance']['correct']==2048,
 'exact_relations':r['correct']==r['total']==14336 and all(0<x['nonzero_gold']<2048 for k,x in t.items()if k!='distance'),
 'reusable_relations':'distance'in t['next to']['calls'] and len(t['upper left of']['calls'])>=2 and len(t['horizontally between']['calls'])>=1 and r['correct']==14336,
 'controlled_english':r['permutation_correct']==r['permutation_total']==86016 and r['unknown_abstained']==r['unknown_total']==6144,
 'cold_independent':i['correct']==i['checked']==r['permutation_direct_correct']==86016 and (D/'cold-test.log').read_text().strip()=='byte-identical' and 'test result: ok' in (D/'unit-tests.log').read_text() and r['digest']==l['digest']}
z={'gates':g,'passed':sum(g.values()),'learning':l,'evaluation':r,'independent':i}
(D/'score.json').write_text(json.dumps(z,indent=2));print(json.dumps(z,indent=2))
