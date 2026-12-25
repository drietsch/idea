"""After freeze only: human-authored semantic interventions in independent
synthetic real-object graphs. Gold outcomes specified by intended relations,
not copied from learned hypotheses. Not a natural-language benchmark."""
import argparse,pathlib,json,subprocess,copy
P=pathlib.Path(__file__).parent
def obj(name,attrs,x,y):
 return dict(name=name,attributes=attrs,x=x,y=y,w=30,h=30,relations=[])
def scene():
 return dict(width=200,height=150,objects={'m':obj('man',['young'],20,20),'h':obj('hat',['blue'],20,2),'b':obj('book',['red','small'],65,48),'c':obj('chair',['black','wood'],130,50),'d':obj('dog',['brown'],150,90),'t':obj('table',['white'],90,60)})
def add(s,x,y,r):s['objects'][x]['relations'].append(dict(object=y,name=r))
def main():
 subprocess.run(['sha256sum','-c',str(P/'freeze.sha256')],check=True)
 rows=[];scenes={};groups=[]
 def group(name,q,cases):
  ids=[]
  for label,s,gold in cases:
   sid=f'p44-diagnostic-{name}-{label}';ids.append(sid);scenes[sid]=s;rows.append(dict(id=sid,scene=sid,question=q,gold=gold if gold is not None else '__abstain__'))
  groups.append(dict(name=name,ids=ids,expected=[g for _,_,g in cases]))
 for name,phrase,x,y,r in [('wearing','wearing','m','h','wearing'),('holding','holding','m','b','holding'),('on','on top of','b','c','on top of'),('left','to the left of','b','c','to the left of'),('in','inside','b','c','inside'),('near','next to','b','c','next to'),('hold-verb','hold','m','b','holding')]:
  s=scene();q=f"Is the {s['objects'][x]['name']} {phrase} the {s['objects'][y]['name']}?"
  if name=="hold-verb":q="Does the man hold the book?"
  add(s,x,y,r);irr=copy.deepcopy(s);add(irr,'d','t','near');neg=scene();rev=scene();add(rev,y,x,r)
  group(name,q,[('positive',s,'yes'),('relevant-removed',neg,'no'),('irrelevant-added',irr,'yes'),('reverse',rev,'no' if name not in ('near',) else 'yes')])
 s=scene();add(s,'m','b','holding');c=copy.deepcopy(s);c['objects']['b']['attributes']=['blue','small'];irr=copy.deepcopy(s);irr['objects']['d']['attributes']=['purple'];amb=copy.deepcopy(s);add(amb,'m','h','holding');missing=copy.deepcopy(s);missing['objects']['b']['attributes']=['small']
 group('object-gap','What color is the object that the man is holding?',[('positive',s,'red'),('relevant-color',c,'blue'),('irrelevant-color',irr,'red'),('ambiguous',amb,None),('missing',missing,None)])
 for typ,q,missing_gold in [('both','Are there both books and chairs?','no'),('either','Are there either books or chairs?','yes')]:
  s=scene();b=copy.deepcopy(s);b['objects'].pop('b');c=copy.deepcopy(s);c['objects'].pop('b');c['objects'].pop('c');irr=copy.deepcopy(s);irr['objects']['h']['attributes']=['red']
  group(typ,q,[('positive',s,'yes'),('relevant-one-removed',b,missing_gold),('both-removed',c,'no'),('irrelevant',irr,'yes')])
 s=scene();s['objects']['c']['attributes']=['red','wood'];b=copy.deepcopy(s);b['objects']['c']['attributes']=['blue','wood'];irr=copy.deepcopy(s);irr['objects']['d']['attributes']=['blue'];missing=copy.deepcopy(s);missing['objects']['c']['attributes']=['wood']
 group('equal','Are the book and the chair the same color?',[('positive',s,'yes'),('relevant',b,'no'),('irrelevant',irr,'yes'),('missing',missing,None)])
 s=scene();b=copy.deepcopy(s);b['objects']['b']['attributes']=['blue','small'];irr=copy.deepcopy(s);irr['objects']['h']['attributes']=['red'];amb=copy.deepcopy(s);amb['objects']['b2']=obj('book',['blue'],100,80)
 group('attribute','What color is the book?',[('positive',s,'red'),('relevant',b,'blue'),('irrelevant',irr,'red'),('ambiguous',amb,None)])
 (P/'diagnostic.json').write_text(json.dumps(dict(rows=rows,scenes=scenes),indent=2));(P/'diagnostic-groups.json').write_text(json.dumps(groups,indent=2));print('groups',len(groups),'cases',len(rows))
if __name__=='__main__':main()
