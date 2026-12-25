import json,pathlib,collections
D=pathlib.Path(__file__).parent
m=json.load(open(D/'book-consensus.json'));book=m['book']
def nval(p,args):
 k,v=next(iter(p.items()))
 if k=='Read':return args[v[0]][v[1]]
 if k=='Const':return v
 if k=='Abs':return abs(nval(v,args))
 if k=='Call':return spatial(v[0],[args[i]for i in v[1]])
 a,b=[nval(x,args)for x in v]
 return {'Add':a+b,'Sub':a-b,'Min':min(a,b),'Max':max(a,b)}[k]
def pred(p,args):
 k,v=next(iter(p.items()))
 if k=='Call':return bool(spatial(v[0],[args[i]for i in v[1]]))
 if k=='Lt':return nval(v[0],args)<nval(v[1],args)
 if k=='Eq':return nval(v[0],args)==nval(v[1],args)
 if k=='And':return pred(v[0],args)and pred(v[1],args)
 if k=='Or':return pred(v[0],args)or pred(v[1],args)
 raise ValueError(k)
def spatial(k,args):
 p=book[k]
 return nval(p['Numeric'],args)if 'Numeric'in p else int(pred(p['Boolean'],args))
def relation(k,a,b):
 def measure(o):return [2*o['x_loc']+o['size'],2*o['y_loc']+o['size'],o['size']**2]
 x,y=measure(a),measure(b)
 if k in ('left of','above','upper left of','larger than'):return bool(spatial(k,[x,y]))
 if k in ('right of','below'):return bool(spatial({'right of':'left of','below':'above'}[k],[y,x]))
 gx=max(0,a['x_loc']-b['x_loc']-b['size'],b['x_loc']-a['x_loc']-a['size'])
 gy=max(0,a['y_loc']-b['y_loc']-b['size'],b['y_loc']-a['y_loc']-a['size'])
 return gx+gy<=(1 if k=='touching'else 10)
def filt(f,o):
 return all(f[k]is None or f[k]==o[v]for k,v in [('color','color'),('shape','type'),('size','size')])
def region(r,o,b):
 x,y,z=o['x_loc'],o['y_loc'],o['size']
 return {'TopWall':y==0,'BottomWall':y+z==100,'LeftWall':x==0,'RightWall':x+z==100,'Wall':x==0 or y==0 or x+z==100 or y+z==100,'Corner':(x==0 or x+z==100)and(y==0 or y+z==100),'Topmost':all(y<=a['y_loc']for a in b),'Bottommost':all(y+z>=a['y_loc']+a['size']for a in b),'Center':abs(2*x+z-100)<=z and abs(2*y+z-100)<=z}[r]
def modifier(m,o,i,b):
 k,v=next(iter(m.items()))
 if k=='Region':return region(v,o,b)
 if k=='Rel':name,f=v;return any(j!=i and filt(f,a)and relation(name,o,a)for j,a in enumerate(b))
 if k=='Not':return not modifier(v,o,i,b)
 if k=='And':return all(modifier(q,o,i,b)for q in v)
 raise ValueError(k)
def quant(q,n,total):
 if q=='All':return n==total
 k,v=next(iter(q.items()));return {'Eq':n==v,'AtLeast':n>=v,'AtMost':n<=v}[k]
def tower(b):
 if not b or any(o['type']!='square'or o['x_loc']!=b[0]['x_loc']or o['size']!=b[0]['size']for o in b):return False
 b=sorted(b,key=lambda o:o['y_loc'])
 return b[-1]['y_loc']+b[-1]['size']==100 and all(0<=c['y_loc']-a['y_loc']-a['size']<=1 for a,c in zip(b,b[1:]))
def interp(p,scene):
 k,v=next(iter(p.items()))
 if k=='Count':
  q,f,m=v;selected=[(o,i,b)for b in scene for i,o in enumerate(b)if filt(f,o)]
  return quant(q,sum(m is None or modifier(m,o,i,b)for o,i,b in selected),len(selected))
 if k=='Boxes':
  q,t,c=v;b=[x for x in scene if not t or tower(x)]
  return quant(q,sum(interp(c,[x])for x in b),len(b))
 if k=='And':return all(interp(x,scene)for x in v)
 if k=='Or':return any(interp(x,scene)for x in v)
 if k=='Not':return not interp(v,scene)
 if k=='DistinctColors':return quant(v,len(set(o['color']for b in scene for o in b)),3)
 raise ValueError(k)
rows=[json.loads(l)for l in open(D/'hidden-novel.json')if l.strip()]
r=json.load(open(D/'test-consensus.json'));n=correct=answered=programs=ambiguous=used_rel=0
for row,d in zip(rows,r['details']):
 assert row['identifier']==d['id']
 v=set()
 for p in d['programs']:
  v.add(interp(p,row['structured_rep']));programs+=1
  if any(k in json.dumps(p)for k in ['"left of"','"right of"','"above"','"below"','"upper left of"','"larger than"']):used_rel+=1
 ans=next(iter(v))if len(v)==1 else None
 ambiguous+=len(v)>1
 assert ans==d['answer'];n+=1
 answered+=ans is not None;correct+=ans is not None and ans==(row['label']=='true')
z={'rows_checked':n,'programs_checked':programs,'answered':answered,'correct':correct,'ambiguous_abstained':ambiguous,'learned_relation_program_uses':used_rel,'prior_digest':m['prior']}
(D/'certificate-check.json').write_text(json.dumps(z,indent=2));print(json.dumps(z,indent=2))
