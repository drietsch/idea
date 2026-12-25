"""Independent executable-program and learning evidence verifier.
Consumes answer-free emitted ASTs plus observed scenes. Does not call Rust,
does not consult the reference semantic programs for execution, and has no
parser. Excludes reference program annotations from the engine data."""
import argparse,collections,json,re,pathlib
def norm(s):
 s=s.lower()
 for a,b in [("isn't","is not"),("aren't","are not"),("doesn't","does not"),("don't","do not"),("what's","what is"),("that's","that is"),("grey","gray")]:s=s.replace(a,b)
 return ' '.join(x for x in re.split(r'[^\w]+',s.replace('_',' ')) if x)
def singular(s):
 t=norm(s).split()
 if not t:return ''
 y=t[-1];irregular=dict(men='man',women='woman',people='person',children='child',feet='foot',teeth='tooth',leaves='leaf',knives='knife',buses='bus')
 if y in irregular:y=irregular[y]
 elif y in ('glasses','pants','shorts','jeans','scissors','news','grass','glass','bus','dress','tennis'):pass
 elif len(y)>4 and y.endswith('ies'):y=y[:-3]+'y'
 elif len(y)>4 and y.endswith(('ches','shes','xes','sses')):y=y[:-2]
 elif len(y)>3 and y.endswith('s') and not y.endswith(('ss','us','is')):y=y[:-1]
 t[-1]=y;return ' '.join(t)
colors='white black green blue brown red gray yellow orange pink silver gold tan purple beige maroon cream navy cyan multicolored colorful'.split()+['light brown','dark brown','light blue','dark blue','light green','dark green',' turquoise']
types=dict(color=colors,material='wood metal glass plastic brick concrete leather paper ceramic stone rubber cloth fabric cotton wool silk iron steel cardboard porcelain'.split()+['stainless steel'],size='large small little big tiny huge medium'.split(),shape='round rectangular square oval triangular circular curved straight flat cylindrical'.split(),length=['long','short'],height=['tall','short'],pattern='striped plaid checkered dotted plain floral spotted'.split())
def unique(xs):
 x=set(xs)
 return next(iter(x)) if len(x)==1 and None not in x else None
def tag(a):
 if isinstance(a,str):return a,None
 assert len(a)==1;return next(iter(a.items()))
class Eval:
 def __init__(self,s,lex):
  self.s=s;self.o=s['objects'];self.lex=lex
  self.attr={i:{norm(v) for v in x['attributes']} for i,x in self.o.items()}
  self.names={i:singular(x['name']) for i,x in self.o.items()}
  self.edges=collections.defaultdict(set)
  for i,x in self.o.items():
   for e in x['relations']:self.edges[norm(e['name'])].add((i,e['object']))
 def heads(self,h):
  k,v=tag(h)
  if k=='Any':return set(self.o)
  if k=='Name':return {i for i,n in self.names.items() if n==v}
  if k=='Kind':return {i for i,n in self.names.items() if n==v or n in self.lex['kinds'].get(v,[])}
  raise ValueError(h)
 def side(self,i):
  x=self.o[i];z=(x['x']*2+x['w'])/(self.s['width']*2)
  return 'left' if z<.45 else 'right' if z>.55 else 'center'
 def edge(self,t):
  e=set().union(*(self.edges[k] for k in t['edges']))
  return {(y,x) for x,y in e} if t['reverse'] else e
 def select(self,a):
  x=self.heads(a['head'])
  for v,n in a['attrs']:
   t={i for i,attrs in self.attr.items() if v in attrs}
   x=x-t if n else x&t
  if a['side'] is not None:x={i for i in x if self.side(i)==a['side']}
  for _,t,b,_ in a['rels']:
   y=self.select(b);x&={i for i,j in self.edge(t) if j in y}
  return x
 def property(self,i,t):return unique(self.attr[i].intersection(types[t]))
 def predicate(self,i,p):
  k,v=tag(p)
  if k=='Attr':return (v[0] in self.attr[i])!=v[1]
  if k=='Name':return i in self.heads(v)
  if k=='Side':return self.side(i)==v
  if k=='Rel':
   _,t,b=v;y=self.select(b)
   if not y:return None
   return any(a==i and j in y for a,j in self.edge(t))
  raise ValueError(p)
 def consensus(self,a,f):return unique(f(i) for i in self.select(a))
 def eval(self,q):
  k,v=tag(q)
  if k=='Exists':return 'yes' if self.select(v) else 'no'
  if k=='Name':return self.consensus(v,lambda i:norm(self.o[i]['name']))
  if k=='Property':return self.consensus(v[1],lambda i:self.property(i,v[0]))
  if k=='Side':return self.consensus(v,lambda i:None if self.side(i)=='center' else self.side(i))
  if k=='Verify':return self.consensus(v[0],lambda i:{True:'yes',False:'no',None:None}[self.predicate(i,v[1])])
  if k=='Choose':
   a,b,c,x,y=v
   return self.consensus(a,lambda i:{(True,False):x,(False,True):y}.get((self.predicate(i,b),self.predicate(i,c))))
  if k=='Target':
   a,_,t,h=v;edge=self.edge(t);targets=self.heads(h)
   return self.consensus(a,lambda i:unique(norm(self.o[j]['name']) for x,j in edge if x==i and j in targets))
  if k=='Equal':
   t,a,b,d=v;x=self.consensus(a,lambda i:self.property(i,t));y=self.consensus(b,lambda i:self.property(i,t))
   return ('yes' if (x==y)!=d else 'no') if x is not None and y is not None else None
  if k=='Not':return {'yes':'no','no':'yes',None:None}[self.eval(v)]
  if k in ('And','Or'):
   a,b=map(self.eval,v)
   if k=='And':return 'no' if 'no' in (a,b) else 'yes' if a==b=='yes' else None
   return 'yes' if 'yes' in (a,b) else 'no' if a==b=='no' else None
  if k=='SceneValue':
   x=self.s.get(v[0]);return unique(o for o in v[1] if x is not None and norm(x).rstrip('s')==o.rstrip('s'))
  if k=='Scene':
   x=self.s.get(v[0]);return ('yes' if norm(x).rstrip('s')==v[1] else 'no') if x else None
  raise ValueError(q)
 def predict(self,programs):return unique(self.eval(q) for q in programs)
def rel_calls(q,bindings):
 learned=0;gap=0
 if isinstance(q,dict):
  for k,v in q.items():
   if k=='rels':
    for phrase,t,b,flag in v:
     if phrase in bindings and (t==bindings[phrase]['operator'] or (flag and t['edges']==bindings[phrase]['operator']['edges'])):learned+=1
     if flag:gap+=1
   elif k=='Rel' or k=='Target':
    phrase,t=(v[0],v[1]) if k=='Rel' else (v[1],v[2])
    if phrase in bindings and t==bindings[phrase]['operator']:learned+=1
   l,g=rel_calls(v,bindings);learned+=l;gap+=g
 elif isinstance(q,list):
  for v in q:
   l,g=rel_calls(v,bindings);learned+=l;gap+=g
 return learned,gap
def main():
 p=argparse.ArgumentParser();p.add_argument('--audit',required=True);p.add_argument('--data',required=True);p.add_argument('--report',required=True);p.add_argument('--training',action='store_true');p.add_argument('--out',required=True);a=p.parse_args()
 m=json.load(open(a.audit));d=json.load(open(a.data));r=json.load(open(a.report));rows={x['id']:x for x in d['rows']};assert len(rows)==len(d['rows'])
 metrics=collections.Counter()
 if a.training:
  by=collections.defaultdict(list);kinds=collections.defaultdict(set)
  for e in m['evidence']:
   rr=rows[e['id']];assert rr['scene']==e['scene'] and norm(rr['gold'])==e['gold']
   ops=m['candidate'][e['phrase']];assert len(ops)==len(e['outcomes'])==len(e['programs'])
   ev=Eval(d['scenes'][e['scene']],m['base'])
   for expected,programs in zip(e['outcomes'],e['programs']):
    assert expected==ev.predict(programs),(e['id'],e['phrase'],expected,ev.predict(programs));metrics['candidate_executions']+=1
   by[e['phrase']].append(e)
  for phrase,ops in m['candidate'].items():
   es=by[phrase];assert len({x['scene'] for x in es})==len(es)
   scores=[]
   for i in range(len(ops)):
    support=sum(v['outcomes'][i]==v['gold'] for v in es);contra=sum(v['outcomes'][i] not in (v['gold'],None) for v in es);scores.append((support,contra,i))
   scores.sort(key=lambda x:(-x[0],x[1],x[2]));s,c,i=scores[0];runner=scores[1][0] if len(scores)>1 else 0
   if s>=5 and s*5>=(s+c)*4 and s>=runner+3:
    assert m['bindings'][phrase]==dict(operator=ops[i],support=s,contradiction=c,runner_up=runner,evidence=len(es))
   else:assert phrase not in m['bindings']
   metrics['binding_decisions']+=1
  for e in m['type_evidence']:
   rr=rows[e['id']];assert rr['scene']==e['scene'] and singular(rr['gold'])==e['name'];assert any(singular(x['name'])==e['name'] for x in d['scenes'][e['scene']]['objects'].values())
   kinds[(e['kind'],e['name'])].add(e['scene'])
  learned=collections.defaultdict(set)
  for (k,n),ss in kinds.items():
   if len(ss)>=2:learned[k].add(n)
  assert {k:sorted(v) for k,v in learned.items()}==m['lex']['kinds'];metrics['type_edges']=sum(map(len,learned.values()));metrics['type_evidence']=len(m['type_evidence'])
 else:
  assert len(r['details'])==len(rows)
  for e in r['details']:
   x=rows[e['id']];assert e['scene']==x['scene'] and e['gold']==x['gold']
   ev=Eval(d['scenes'][e['scene']],m['lex'])
   pred=ev.predict(e['programs']);assert pred==e['prediction'],(e['id'],pred,e['prediction'],e['programs'])
   metrics['rows']+=1;metrics['programs']+=len(e['programs']);metrics['parsed']+=bool(e['programs']);metrics['answered']+=pred is not None;metrics['correct']+=pred==norm(x['gold'])
   l,g=rel_calls(e['programs'],m['bindings']);metrics['learned_relation_calls']+=l;metrics['gap_calls']+=g
  assert all(metrics[k]==r['metrics']['learned'][k] for k in ('parsed','answered','correct'))
 pathlib.Path(a.out).write_text(json.dumps(dict(metrics),indent=2));print(dict(metrics))
if __name__=='__main__':main()
