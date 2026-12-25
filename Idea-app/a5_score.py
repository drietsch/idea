"""Independent SQuAD-style evaluator; raw labels remain private."""
import json,re,string,sys,collections,pathlib
P=pathlib.Path("Idea-app/a5-private")
def norm(s):return re.sub(r'\b(a|an|the)\b',' ',s.lower().translate(str.maketrans('','',string.punctuation))).split()
def score(p,g):
    p,g=norm(p),norm(g)
    em=int(p==g)
    if not p or not g:return em,float(em)
    n=sum((collections.Counter(p)&collections.Counter(g)).values())
    return em,2*n/(len(p)+len(g))
mode,cmd=sys.argv[1:3]
rows={r['id']:r for x in open(P/(mode+'.jsonl')) if (r:=json.loads(x))}
if cmd=='inputs':
    with open(P/(mode+'-inputs.jsonl'),'w') as f:
        for r in rows.values():f.write(json.dumps({**r,'answers':[]},ensure_ascii=False)+'\n')
    sys.exit(0)
preds={r['id']:r for x in open(P/(mode+'-predictions.jsonl')) if(r:=json.loads(x))}
assert rows.keys()==preds.keys()
report={}
for m,span in [('answer','span'),('baseline','baseline_span')]:
    groups=collections.defaultdict(list)
    for k,r in rows.items():
        p=preds[k];a=p[m];s=p[span];ctx=r['context'].encode()
        if s is None:assert a==''
        else:
            assert 0<=s['sentence_start']<=s['start']<s['end']<=s['sentence_end']<=len(ctx)
            assert ctx[s['start']:s['end']].decode()==a
        gs=r['answers'] or [''];em=max(score(a,g)[0] for g in gs);f1=max(score(a,g)[1] for g in gs)
        for group in ('all','answerable' if r['answers'] else 'unanswerable','frame:'+p['frame']):
            groups[group].append((em,f1,bool(s)))
    report[m]={}
    for group,values in groups.items():
        n=len(values);answered=sum(v[2] for v in values)
        report[m][group]={'n':n,'exact':sum(v[0] for v in values)/n,'f1':sum(v[1] for v in values)/n,'coverage':answered/n,'exact_when_answered':sum(v[0] for v in values if v[2])/max(1,answered)}
print(json.dumps(report,indent=2))
