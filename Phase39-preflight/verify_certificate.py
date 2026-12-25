"""Independent JSON AST interpreter, supports typed learned numerics/relations."""
import json,pathlib,itertools
D=pathlib.Path(__file__).parent
m=json.load(open(D/'audit.json'));book=m['programs']
def value(node,objects,args,stack=()):
 k,v=next(iter(node.items()))
 if k=='Read':return objects[args[v[0]]][v[1]]
 if k=='Const':return v
 if k=='Call':
  name,perm=v
  assert name not in stack
  return program(name,objects,[args[i]for i in perm],stack+(name,))
 if k=='Abs':return abs(value(v,objects,args,stack))
 a,b=v
 u=lambda:value(a,objects,args,stack)
 w=lambda:value(b,objects,args,stack)
 if k=='And':return int(bool(u()) and bool(w()))
 if k=='Or':return int(bool(u()) or bool(w()))
 x,y=u(),w()
 return {'Add':lambda:x+y,'Sub':lambda:x-y,'Min':lambda:min(x,y),'Max':lambda:max(x,y),'Lt':lambda:int(x<y),'Eq':lambda:int(x==y)}[k]()
def program(name,objects,args,stack=()):
 return value(next(iter(book[name].values())),objects,args,stack)
checked=0;bad=0;tasks={}
for row in json.load(open(D/'test.json')):
 objects=row['observation']['objects']
 for q in row['queries']:
  y=program(q['task'],objects,q['order'])
  bad+=int(y!=q['gold']);checked+=1
  tasks[q['task']]=tasks.get(q['task'],0)+int(y==q['gold'])
feedback=0
for e in m['evidence']:
 if e['index'] is not None:
  n=e['task'];p=program(n,m['observations'][e['index']]['objects'],list(range(m['arity'][n])))
  assert p==e['value'];feedback+=1
# independent check of compositional relation invariants over full modest grid
proofs=0
for points in itertools.product(itertools.product(range(-2,3),repeat=2),repeat=3):
 o=[list(p)+[i+1]for i,p in enumerate(points)]
 d=lambda a,b:program('distance',o,[a,b])
 lt=lambda a,b:program('left of',o,[a,b])
 ab=lambda a,b:program('above',o,[a,b])
 assert d(0,1)==d(1,0) and d(0,2)<=d(0,1)+d(1,2)
 assert program('next to',o,[0,1])==(d(0,1)==1)
 assert program('upper left of',o,[0,1])==(lt(0,1) and ab(0,1))
 assert program('horizontally between',o,[0,1,2])==((lt(1,0) and lt(0,2)) or (lt(2,0) and lt(0,1)))
 proofs+=1
r={'checked':checked,'correct':checked-bad,'errors':bad,'task_correct':tasks,'feedback_verified':feedback,'finite_relation_cases':proofs}
(D/'certificate-check.json').write_text(json.dumps(r,indent=2));print(json.dumps(r,indent=2))
