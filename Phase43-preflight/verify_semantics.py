"""Independent evaluator of emitted typed programs, NOT gold-program
certification. Uses arithmetic and explicitly supplied scene observations,
not any Rust parser/evaluator. Human gold scores remain separate."""
import argparse,json,pathlib,collections
P=pathlib.Path(__file__).parent
class Unknown(Exception):pass
def rel(a,z,r,s):
 if a==z:return False
 p=s['objects'][a]['point'];q=s['objects'][z]['point']
 value={'left':lambda:p[0]+200000<q[0],'right':lambda:q[0]+200000<p[0],'front':lambda:p[1]+200000<q[1],'behind':lambda:q[1]+200000<p[1],'larger':lambda:p[2]>q[2],'smaller':lambda:p[2]<q[2]}[r]()
 if r in s['relations'] and (a in s['relations'][r][z])!=value:raise Unknown()
 return value
def ref(q,ids):
 if not ids or q=='One'and len(ids)!=1:raise Unknown()
 return ids
def resolve(p,s):
 ids=list(range(len(s['objects'])))
 for f in p['filters']:
  t,params=next(iter(f.items()))
  if t=='Attr':
   a,neg=params;ids=[i for i in ids if (s['objects'][i][a['attr'].lower()]==a['value'])!=neg]
  elif t=='Rel':
   r,v,q,reverse=params;rs=ref(q,resolve(v,s));result=[]
   for i in ids:
    vals=[rel(j,i,r,s)if reverse else rel(i,j,r,s)for j in rs]
    if (all(vals)if q=='All'else any(vals)):result.append(i)
   ids=result
  elif t=='Same':
   a,v,q,neg=params;rs=ref(q,resolve(v,s));a=a.lower()
   ids=[i for i in ids if i not in rs and (all if q=='All'else any)((s['objects'][i][a]==s['objects'][j][a])!=neg for j in rs)]
  else:raise AssertionError(t)
 if p['extreme']:
  if not ids:raise Unknown()
  a=p['extreme'];key=lambda i:s['objects'][i]['point'][{'Left':0,'Right':0,'Front':1,'Behind':1,'Small':2,'Large':2}[a]]*(-1 if a in ('Right','Behind','Large')else 1)
  z=min(key(i)for i in ids);ids=[i for i in ids if key(i)==z]
 return ids
def yn(x):return 'yes'if x else'no'
def cmp(a,b,c):return {'Gt':a>b,'Lt':a<b,'Eq':a==b,'Ge':a>=b,'Le':a<=b}[c]
def evaluate(p,s):
 r=lambda p:resolve(p,s);t,v=next(iter(p.items()))
 try:
  if t=='Count':return str(len(r(v)))
  if t=='Distinct':a,x=v;return str(len({s['objects'][i][a.lower()]for i in r(x)}))
  if t=='Exists':return yn(bool(r(v)))
  if t=='Number':x,c,n=v;return yn(cmp(len(r(x)),n,c))
  if t=='Property':
   a,x,unique=v;ids=r(x);vals={s['objects'][i][a.lower()]for i in ids}
   return next(iter(vals))if len(vals)==1 and (not unique or len(ids)==1)else None
  if t=='Compare':x,y,c=v;return yn(cmp(len(r(x)),len(r(y)),c))
  if t=='Diff':x,y=v;return str(max(0,len(r(x))-len(r(y))))
  if t=='Choice':
   x,y,a,b=v;xx,yy=len(r(x)),len(r(y));return a if xx>yy else b if yy>xx else None
  if t=='Check':
   x,y,m=v;xx=ref(m,r(x));yy=r(y);return yn((any if m=='Any'else all)(i in yy for i in xx))
  if t=='Equal':
   a,x,y,neg=v;xx=r(x);yy=r(y)
   if len(xx)!=1 or len(yy)!=1:return None
   return yn((s['objects'][xx[0]][a.lower()]==s['objects'][yy[0]][a.lower()])!=neg)
  raise AssertionError(t)
 except Unknown:return None
def check(data,report):
 d=json.loads(pathlib.Path(data).read_text());rr=json.loads(pathlib.Path(report).read_text());assert len(d['rows'])==len(rr['details'])
 n=0;good=0;answered=0;parsed=0;miss=[]
 for r,p in zip(d['rows'],rr['details']):
  assert r['id']==p['id'] and r['gold']==p['gold'] and r['question']==p['question'] and r['scene']==p['scene']
  a=[evaluate(x,d['scenes'][str(r['scene'])])for x in p['programs']];n+=len(a);parsed+=bool(a)
  ans=a[0]if a and all(x==a[0]for x in a)else None
  if ans!=p['prediction']:miss.append((r['id'],ans,p['prediction']))
  good+=ans==r['gold'];answered+=ans is not None
 assert not miss,miss[:10]
 assert good==rr['metrics']['learned']['correct'] and answered==rr['metrics']['learned']['answered']
 return dict(rows=len(d['rows']),programs=n,parsed=parsed,answered=answered,correct=good,all_predictions_agree=True)
def main():
 a=argparse.ArgumentParser();a.add_argument('data');a.add_argument('report');a.add_argument('--diagnostic',action='store_true');a.add_argument('--out',required=True);a=a.parse_args()
 result=check(a.data,a.report)
 if a.diagnostic:
  d={p['id']:p['prediction']for p in json.loads(pathlib.Path(a.report).read_text())['details']}
  groups=json.loads((P/'diagnostic-groups.json').read_text()); counters=collections.Counter()
  by=collections.defaultdict(collections.Counter)
  for g in groups:
   q=g['ids'];exp=[None if x=='__unknown__'else x for x in g['expected']];actual=[d[i]for i in q];family=g['group'].rsplit('-',1)[0]
   for count in (counters,by[family]):
    count['groups']+=1;count['base_correct']+=actual[0]==exp[0];count['relevant_change_correct']+=actual[0]==exp[0] and actual[1]==exp[1] and actual[0]!=actual[1]
    count['irrelevant_invariance_correct']+=actual[0]==exp[0] and actual[2]==exp[2] and actual[0]==actual[2]
    count['cases']+=len(actual);count['correct']+=sum(x==y for x,y in zip(actual,exp));count['ambiguous_total']+=sum(x is None for x in exp);count['ambiguous_correct']+=sum(x is None and y is None for x,y in zip(actual,exp))
  result.update(interventions=dict(counters),by_family={k:dict(v)for k,v in by.items()})
 pathlib.Path(a.out).write_text(json.dumps(result,indent=2)+'\n');print(result)
if __name__=='__main__':main()
