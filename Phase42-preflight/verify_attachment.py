"""Independent executable certificate: derive grammar from the four explicit
surface forms with anchored regex; evaluate with independent trivalent
truth tables and mathematical coordinate formulas, not Rust or oracle code."""
import argparse, json, pathlib, re, hashlib
P=pathlib.Path(__file__).parent
Rel=r'(?:touches|is next to|is left of|is above|is larger than)'
N=r'(square|circle|triangle|hexagon|diamond)'
C=r'(red|blue|yellow|green|purple)'
Q=r'(every|some|no)'
M=r'(?:that|which)'
patterns=[
 ('subject_relation',rf'{Q} {N} {M} ({Rel}) a {N} is {C}'),
 ('object_color',rf'{Q} {N} ({Rel}) a {N} {M} is {C}'),
 ('subject_color',rf'{Q} {N} {M} is {C} ({Rel}) a {N}'),
 ('object_relative',rf'{Q} {N} {M} a {N} ({Rel}) is {C}')]
relations={'touches':'next to','is next to':'next to','is left of':'left of','is above':'above','is larger than':'larger than'}
def compile_sentence(s):
 s=s.lower().rstrip('.')
 for kind,p in patterns:
  m=re.fullmatch(p,s)
  if not m:continue
  if kind=='subject_color':q,a,c,r,b=m.groups()
  elif kind=='object_relative':q,a,b,r,c=m.groups()
  else:q,a,r,b,c=m.groups()
  return dict(head=int(kind=='object_color'),relative_relation=kind in ('subject_relation','object_relative'),reverse=kind=='object_relative',restrict=True,quant=q.capitalize(),nouns=[a,b],color=c,relation=relations[r])
 raise AssertionError(s)
# Encoded False, True, Unknown. Truth-order F < U < T, unlike numeric codes.
order={0:0,2:1,1:2}
def conjunction(*xs):return min(xs,key=order.__getitem__,default=1)
def disjunction(*xs):return max(xs,key=order.__getitem__,default=0)
def neg(x):return [1,0,2][x]
def predicate(x,y,op):
 if x['id']==y['id']:return 0
 if x['point'] is None or y['point'] is None:return 2
 ax,ay,az=x['point'];bx,by,bz=y['point']
 return int({'next to':sum(map(abs,(ax-bx,ay-by)))==1,'left of':ax<bx,'above':ay<by,'larger than':az>bz}[op])
def colored(x,c):return 2 if x['color'] is None else int(x['color']==c)
def evaluate(p,observation):
 a,b=p['nouns'];objs=observation['objects'];guarantees=[];witnesses=[]
 for x in objs:
  if x['shape']!=a:continue
  cand=[y for y in objs if y['shape']==b and x['id']!=y['id']]
  def r(y):return predicate(y,x,p['relation']) if p['reverse'] else predicate(x,y,p['relation'])
  if p['head']==1:guard,conclusion=1,disjunction(*(conjunction(r(y),colored(y,p['color'])) for y in cand))
  elif p['relative_relation']:guard,conclusion=disjunction(*(r(y) for y in cand)),colored(x,p['color'])
  else:guard,conclusion=colored(x,p['color']),disjunction(*(r(y) for y in cand))
  guarantees.append(disjunction(neg(guard),conclusion));witnesses.append(conjunction(guard,conclusion))
 return {'Every':conjunction(*guarantees),'Some':disjunction(*witnesses),'No':neg(disjunction(*witnesses))}[p['quant']]
def main():
 a=argparse.ArgumentParser();a.add_argument('--test');a.add_argument('--predictions');a.add_argument('--output',required=True);args=a.parse_args()
 audit=json.loads((P/'audit.json').read_text());train=json.loads((P/'train-observations.json').read_text())
 assert audit['observations']==train
 assert hashlib.sha256((P/'train-observations.json').read_bytes()).hexdigest()==audit['training_sha']
 assert audit['rules']==[dict(head='Previous',relative='FollowingPredicate',direction='GapAware',scope='Restrict')]
 for e in audit['evidence']:
  if e['index'] is not None:
   o=train[e['index']];assert evaluate(compile_sentence(o['sentence']),o)==e['value']
 counts=dict(training_feedback=sum(e['index'] is not None for e in audit['evidence']),observations=len(train),rules=len(audit['rules']))
 if args.test:
  test=json.loads(pathlib.Path(args.test).read_text());report=json.loads(pathlib.Path(args.predictions).read_text());assert len(test)==len(report['details'])
  novel=set(r['sentence'].casefold() for r in train);ns=0;contrasts=0;unknown=0;relation_calls=0
  for r,d in zip(test,report['details']):
   o=r['observation'];assert o['id']==d['id'];assert o['sentence']==d['sentence']
   p=compile_sentence(o['sentence']);assert d['programs']==[p],(o,d,p)
   independent=evaluate(p,o);assert r['gold']==independent==d['gold']==d['prediction'],(o,d,independent)
   ns+=o['sentence'].casefold() not in novel;contrasts+=o['id'].startswith('contrast-');unknown+=independent==2
   relation_calls+=sum(x['shape']==p['nouns'][0] and y['shape']==p['nouns'][1] and x['id']!=y['id'] and x['point'] is not None and y['point'] is not None for x in o['objects'] for y in o['objects'])
  counts.update(test_programs=len(test),test_truth=len(test),novel_surface_rows=ns,contrast_rows=contrasts,unknown_gold=unknown,grounded_relation_calls=relation_calls)
 pathlib.Path(args.output).write_text(json.dumps(counts,indent=2)+'\n');print(counts)
if __name__=='__main__':main()
