"""Frozen synthetic held-out test: new attributes/names/paraphrases and
unobserved truth combinations. The engine receives no labels. Independently
check typed output and truth table, not just answer accuracy."""
import argparse,pathlib,json,itertools,subprocess
from train_coordination import world,teacher
P=pathlib.Path(__file__).parent
def table(connector):
 return sum((1<<i) for i,(a,b) in enumerate(itertools.product([False,True],repeat=2)) if teacher(connector,a,b))
def main():
 a=argparse.ArgumentParser();a.add_argument('binary');a=a.parse_args()
 subprocess.run(['sha256sum','-c',str(P/'freeze.sha256')],check=True)
 rows=[];gold={}
 fields=[(('material','shape'),('bottle','desk','dog')),(('texture','pattern'),('cabin','house','office')),(('weight','height'),('apple','plate','bowl'))]
 for j,(attrs,names) in enumerate(fields):
  for connector in ('and','or'):
   for i,bits in enumerate(itertools.product([False,True,None],repeat=4)):
    for alt in (False,True):
     k=f'held-{j}-{connector}-{i}-{int(alt)}';rows.append(world(k,connector,bits,attrs,names,alt))
     gold[k]=dict(answer=teacher(connector,*bits[:2]),frame=dict(subject=names[0],reference=names[1],distractor=names[2],attrs=list(attrs),connector=connector),rule=dict(table=table(connector),bindings=[False,False]),bits=bits)
 # No supplied semantics for novel connector or malformed input; don't
 # guess a table. Such input tests abstention separately from missing facts.
 for i,bits in enumerate(itertools.product([False,True],repeat=4)):
  for k in ('unknown-connector','malformed'):
   id=f'{k}-{i}';r=world(id,'xor',bits,fields[0][0],fields[0][1])
   if k=='malformed':r['question']=r['question'].replace(' xor shape','')
   rows.append(r);gold[id]=dict(answer=None,frame=None,rule=None,bits=bits,unknown=True)
 path=P/'held-pool.json';path.write_text(json.dumps(rows,indent=2));(P/'held-gold.json').write_text(json.dumps(gold,indent=2))
 result=P/'held-report.json';subprocess.run([a.binary,'--mode','eval','--data',str(path),'--memory',str(P/'memory'),'--out',str(result)],check=True)
 records=json.load(open(result))['rows'];cnt=dict(total=len(records),correct=0,typed_correct=0,known=0,known_correct=0,unknown=0,unknown_correct=0,missing=0,missing_correct=0,opaque=0,opaque_correct=0)
 for r in records:
  g=gold[r['id']];assert r['answer'] in (None,True,False)
  cnt['correct']+=r['answer']==g['answer']
  if g.get('unknown'):
   cnt['opaque']+=1;cnt['opaque_correct']+=r['answer'] is None and r['rule'] is None;continue
  cnt['typed_correct']+=r['frame']==g['frame'] and r['rule']==g['rule']
  k='known' if g['answer'] is not None else 'unknown';cnt[k]+=1;cnt[k+'_correct']+=r['answer']==g['answer']
  if None in g['bits'][:2]:cnt['missing']+=1;cnt['missing_correct']+=r['answer']==g['answer']
 # Independently validate every active selection/evidence against all 64
 # candidate programs including alternative reference bindings.
 original=json.load(open(P/'train-pool.json'));index={r['id']:r for r in original}
 for mode in ('choose','passive'):
  logs=json.load(open(P/f'{mode}-inquiries.json'))
  hypotheses={k:list(itertools.product(range(16),[False,True],[False,True])) for k in ('and','or')}
  used=set()
  def predictions(r,hs):
   connector=r['question'].split(' same ')[1].split()[1]
   ob=r['objects'];f=[]
   for table,alt1,alt2 in hs:
    x=ob['book']['color']==ob['lamp' if alt1 else 'chair']['color'];y=ob['book']['size']==ob['lamp' if alt2 else 'chair']['size'];f.append(bool(table&(1<<(2*int(x)+int(y)))))
   return connector,f
  for e in logs:
   id=e['id'];r=index[id];k=e['connector'];hs=hypotheses[k];kk,pr=predictions(r,hs);assert k==kk and id not in used
   assert e['before']==len(hs) and e['yes']==sum(pr) and e['no']==len(pr)-sum(pr)
   if mode=='choose':
    gain=0
    for o in original:
     if o['id'] in used:continue
     k2=o['question'].split(' same ')[1].split()[1];h2=hypotheses[k2]
     if len(h2)<=1:continue
     _,v=predictions(o,h2);gain=max(gain,min(sum(v),len(v)-sum(v)))
    assert min(e['yes'],e['no'])==gain
   used.add(id)
   x=r['objects']['book']['color']==r['objects']['chair']['color'];y=r['objects']['book']['size']==r['objects']['chair']['size'];assert teacher(k,x,y)==e['answer']
   hypotheses[k]=[h for h,v in zip(hs,pr) if v==e['answer']]
   assert hypotheses[k]
  assert all(len(v)==1 for v in hypotheses.values())
  cnt[mode+'_inquiries']=len(logs);cnt[mode+'_unique_rules']={k:v[0] for k,v in hypotheses.items()}
 (P/'certificate.json').write_text(json.dumps(cnt,indent=2));print(json.dumps(cnt))
if __name__=='__main__':main()
