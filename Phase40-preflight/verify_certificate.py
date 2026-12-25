"""Independent Python parser and executable AST semantics for Phase40c."""
import json,re,pathlib,collections,sys
D=pathlib.Path(__file__).parent
m=json.load(open(D/'audit-c.json'));book=m['templates']
def parse(s):
 slots={'colors':[],'shapes':[],'sizes':[],'numbers':[]};words=[]
 nw=dict(zip(['zero','one','two','three','four','five','six','seven','eight','nine','ten'],range(11)));nw.update({'a':1,'an':1,**{str(i):i for i in range(11)}})
 aliases={'is':'be','are':'be','be':'be','contains':'contain','contain':'contain','containing':'contain','has':'have','have':'have','having':'have','objects':'object','object':'object','items':'object','item':'object','blocks':'object','block':'object','shapes':'object','shape':'object','boxes':'box','box':'box','towers':'tower','tower':'tower','each':'every','every':'every','base':'bottom','bottom':'bottom','topmost':'top','top':'top','gray':'gray','grey':'gray'}
 for w in re.findall(r'[^\W_]+',s.lower(),re.UNICODE):
  if w in ('black','yellow','blue'):
   words.append('C'+str(len(slots['colors'])));slots['colors'].append({'black':'Black','yellow':'Yellow','blue':'#0099ff'}[w])
  elif w in ('circle','circles','triangle','triangles','square','squares'):
   words.append('S'+str(len(slots['shapes'])));slots['shapes'].append(w.rstrip('s'))
  elif w in ('small','medium','large','big'):
   words.append('Z'+str(len(slots['sizes'])));slots['sizes'].append({'small':10,'medium':20,'large':30,'big':30}[w])
  elif w in nw:
   words.append('N'+str(len(slots['numbers'])));slots['numbers'].append(nw[w])
  elif w not in ('the','closely'):words.append(aliases.get(w,w))
 return ' '.join(words),slots
def abs_parse(key,slots):
 if any(len(slots[k])>1 for k in ('colors','shapes','sizes')):return None
 alias={'atleast':'at_least','atmost':'at_most','only':'exactly','contain':'with','have':'with','edge':'wall'}
 ws=[alias.get(w,w) for w in key.split()];clean=[];j=0
 while j<len(ws):
  if ws[j]=='at' and j+1<len(ws) and ws[j+1]in('least','most'):clean.append('at_'+ws[j+1]);j+=2;continue
  if ws[j]not in ('there','be','gray','which','that','present'):clean.append(ws[j])
  j+=1
 q={k:list(v)for k,v in slots.items()}
 for k,z in [('colors',''),('shapes',''),('sizes',0)]:
  if not q[k]:q[k]=[z]
 quant=lambda w:w in ('exactly','at_least','at_most','no','none','not','all','every','any')
 number=lambda w:w.startswith('N') and w[1:].isdigit()
 attr=lambda w:w in ('C0','S0','Z0','object')
 region_words=('touching','touch','wall','corner','top','bottom','left','right','side','on','at','of','center','middle')
 def marker(ws):
  a=[w for w in ws if quant(w)]
  return None if len(a)>2 else '+'.join(a)or'plain'
 def region(ws):
  a=[w for w in ws if w in region_words and w not in ('on','at','of')]
  return None if len(a)>3 else ' '.join(a)or'any'
 scope=next((i for i,w in enumerate(clean)if w in ('box','tower') and 'with'in clean),None)
 if scope is not None:
  i=scope;b=clean.index('with')
  if b<=i:return None
  outer=clean[:i];inner=clean[b+1:]
  if not all(quant(w)or number(w)for w in outer):return None
  if not all(quant(w)or number(w)or attr(w)or w in region_words for w in inner):return None
  a=[int(w[1:])for w in outer if number(w)];b=[int(w[1:])for w in inner if number(w)]
  if len(a)>1 or len(b)>1:return None
  q['numbers']=[slots['numbers'][a[0]]if a else 1,slots['numbers'][b[0]]if b else 1]
  x,y,z=marker(outer),marker(inner),region(inner)
  if None in (x,y,z):return None
  return f'@box {clean[i]} outer={x} inner={y} region={z}',q
 core=list(clean)
 if 'box'in clean:
  i=clean.index('box')
  if any(w in region_words for w in clean[:i]):
   if any(w not in ('box','of') for w in clean[i+1:]):return None
   core=core[:i]
   while core and (number(core[-1])or core[-1]=='of'):core.pop()
  else:return None
 if not all(quant(w)or number(w)or attr(w)or w in region_words for w in core) or not any(attr(w)for w in core):return None
 nums=[int(w[1:])for w in core if number(w)]
 if len(nums)>1:return None
 q['numbers']=[slots['numbers'][nums[0]]if nums else 1]
 x,y=marker(core),region(core)
 if None in (x,y):return None
 return f'@global quant={x} region={y}',q
def filt(f,o,b,s):
 for k,field,slot in [('color','color','colors'),('shape','type','shapes'),('size','size','sizes')]:
  if f[k] is not None and s[slot][f[k]] and o[field]!=s[slot][f[k]]:return False
 x,y,z=o['x_loc'],o['y_loc'],o['size'];r=f['region']
 return {'Any':True,'TopWall':y==0,'BottomWall':y+z==100,'LeftWall':x==0,'RightWall':x+z==100,'Wall':x==0 or y==0 or x+z==100 or y+z==100,'Corner':(x==0 or x+z==100)and(y==0 or y+z==100),'Topmost':all(y<=a['y_loc']for a in b),'Bottommost':all(y+z>=a['y_loc']+a['size']for a in b),'Center':abs(2*x+z-100)<=z and abs(2*y+z-100)<=z}[r]
def cmp(op,a,b):
 return {'Eq':a==b,'Ge':a>=b,'Le':a<=b,'Ne':a!=b}[op]
def threshold(t,s,n):
 if t=='All':return n
 if 'Num'in t:return s['numbers'][t['Num']]
 return t['Const']
def condition(c,b,s):
 return cmp(c['cmp'],sum(filt(c['filter'],o,b,s)for o in b),threshold(c['n'],s,len(b)))
def relation(r,a,b):
 ax,ay=2*a['x_loc']+a['size'],2*a['y_loc']+a['size']
 bx,by=2*b['x_loc']+b['size'],2*b['y_loc']+b['size']
 gx=max(a['x_loc']-b['x_loc']-b['size'],b['x_loc']-a['x_loc']-a['size'],0)
 gy=max(a['y_loc']-b['y_loc']-b['size'],b['y_loc']-a['y_loc']-a['size'],0)
 return {'Left':ax<bx,'Right':ax>bx,'Above':ay<by,'Below':ay>by,'UpperLeft':ax<bx and ay<by,'SameHeight':ay==by,'Touch':gx==0 and gy==0,'Near':gx+gy<=10}[r]
def eval_program(p,scene,s):
 k,v=next(iter(p.items()))
 if k=='Global':
  count=sum(filt(v['filter'],o,b,s)for b in scene for o in b)
  return cmp(v['cmp'],count,threshold(v['n'],s,sum(map(len,scene))))
 if k=='Boxes':
  c,op,t=v;return cmp(op,sum(condition(c,b,s)for b in scene),threshold(t,s,len(scene)))
 if k=='BoxesAnd':
  c,d,op,t=v;return cmp(op,sum(condition(c,b,s)and condition(d,b,s)for b in scene),threshold(t,s,len(scene)))
 if k=='Pair':
  f,r,g,op,t=v
  n=sum(filt(f,a,b,s)and any(i!=j and filt(g,z,b,s)and relation(r,a,z) for j,z in enumerate(b))for b in scene for i,a in enumerate(b))
  return cmp(op,n,threshold(t,s,sum(map(len,scene))))
 raise ValueError(k)
def keys(row):
 p=parse(row['sentence']);q=abs_parse(*p)
 return [p]+([q]if q else [])
def predicted(row):
 values=set()
 for k,s in keys(row):
  if k not in book:continue
  for p in book[k]['programs']:
   values.add(eval_program(p,row['structured_rep'],s))
   if len(values)>1:return None
 return next(iter(values))if len(values)==1 else None
def rows(f):
 return [json.loads(l)for l in open(f)if l.strip()]
train=rows(D/'train.json');g=collections.defaultdict(list)
for row in train:
 for k,s in keys(row):
  if k in book:g[k].append((row,s))
# Every supplied ground truth agrees with every retained program.
checked=0
for k,t in book.items():
 assert len(g[k])==t['observations'],(k,len(g[k]),t['observations'])
 for row,s in g[k]:
  label=row['label'].lower()=='true'
  for p in t['programs']:
   assert eval_program(p,row['structured_rep'],s)==label,(k,p,row['identifier'])
   checked+=1
r=rows(D/'test-novel.json')
rust=json.load(open(D/'test-report-c.json'))
same=answered=correct=0
for row,detail in zip(r,rust['detail']):
 assert row['identifier']==detail['id']
 pred=predicted(row);same+=pred==detail['prediction'];answered+=pred is not None;correct+=pred is not None and pred==(row['label']=='true')
z={'training_program_observations_verified':checked,'test_agreement':same,'test_total':len(r),'test_answered':answered,'test_correct':correct}
(D/'certificate-check.json').write_text(json.dumps(z,indent=2));print(json.dumps(z,indent=2))
