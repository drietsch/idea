import json,pathlib,collections
D=pathlib.Path(__file__).parent
a=json.load(open(D/'test-report-a.json'));c=json.load(open(D/'test-report-c.json'));i=json.load(open(D/'certificate-check.json'))
rows=[json.loads(l)for l in open(D/'test-novel.json')if l.strip()]
groups=collections.defaultdict(list)
for row,detail in zip(rows,c['detail']):groups[row['sentence'].casefold()].append((detail['gold'],detail['prediction']))
contrast=[g for g in groups.values()if len(set(x[0]for x in g))>1]
correct_contrast=sum(all(p==y for y,p in g)for g in contrast)
g={'novel_human':c['total']>=350,'coverage_and_precision':c['selective_accuracy']>=.85 and c['coverage']>=.15,'improvement':c['overall']-a['overall']>=.02,'independent':i['test_agreement']==i['test_total']==c['total'] and i['test_correct']==c['correct'] and i['training_program_observations_verified']>0,'cold_native':(D/'cold-test.log').read_text().strip()=='byte-identical' and (D/'unit-tests.log').read_text().count('test result: ok')==3}
def summary(d):return {k:v for k,v in d.items()if k!='detail'}
s={'gates':g,'passed':sum(g.values()),'test_a':summary(a),'test_c':summary(c),'test_all_c':summary(json.load(open(D/'test-all-report-c.json'))),'independent':i,'contrastive_sentence_groups':len(contrast),'fully_correct_contrastive_groups':correct_contrast}
(D/'score.json').write_text(json.dumps(s,indent=2));print(json.dumps(s,indent=2))
