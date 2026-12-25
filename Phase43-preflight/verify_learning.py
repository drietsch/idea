"""Re-evaluate every recorded candidate meaning independently against the
training scene/answer; reconstruct discrete acceptance decisions and provenance.
No validation data or gold programs."""
import argparse,pathlib,json,collections,hashlib
from verify_semantics import evaluate
P=pathlib.Path(__file__).parent
def consensus(q,s):
 a=[evaluate(x,s)for x in q]
 return a[0]if a and all(x==a[0]for x in a)else None
def main():
 a=argparse.ArgumentParser();a.add_argument('--out',required=True);a=a.parse_args()
 train=json.loads((P/'train.json').read_text());m=json.loads((P/'audit.json').read_text())
 assert hashlib.sha256((P/'train.json').read_bytes()).hexdigest()==m['training_sha']
 prev=json.loads(pathlib.Path('Phase42-preflight/audit.json').read_text())
 assert m['rule']==prev['rules'][0] and m['book']==prev['book']
 rows={r['id']:r for r in train['rows']};ev=m['evidence'];pcount=0;candidate_count=0;seen=set()
 for e in ev:
  r=rows[e['id']];assert all(r[k]==e[k]for k in ('id','scene','question','gold'))
  assert (e['word'],e['scene'])not in seen;seen.add((e['word'],e['scene']))
  assert (e['round']==1)==(not e['context'])
  for k,v in e['context'].items():
   assert k in m['bindings'] and m['bindings'][k]['round']<e['round'] and m['bindings'][k]['atom']==v
  for k,p in e['programs'].items():
   assert consensus(p,train['scenes'][str(e['scene'])])==e['predictions'][k],(e['id'],k)
   pcount+=len(p);candidate_count+=1
  outcomes={x for x in e['predictions'].values()if x is not None};assert len(outcomes)>=2 and e['gold']in outcomes
 selected={}
 for rnd in (1,2):
  for word in sorted({e['word']for e in ev if e['round']<=rnd}):
   if word in selected:continue
   ee=[e for e in ev if e['word']==word and e['round']<=rnd]
   scores=[]
   for k in ee[0]['predictions']:
    s=sum(e['predictions'][k]==e['gold']for e in ee);c=sum(e['predictions'][k] is not None and e['predictions'][k]!=e['gold']for e in ee);scores.append((s,c,k))
   scores.sort(key=lambda t:(-t[0],t[1],t[2]));s,c,k=scores[0];runner=scores[1][0]
   if s>=5 and s*5>=(s+c)*4 and s>=runner+3:selected[word]=dict(value=k,round=rnd,support=s,contradiction=c,runner_up=runner)
 assert set(selected)==set(m['bindings'])
 for k,v in selected.items():
  b=m['bindings'][k];assert v['value']==b['atom']['value'];assert all(v[a]==b[a]for a in ('round','support','contradiction','runner_up'))
 out=dict(training_rows=len(rows),unique_scene_evidence=len(ev),candidate_outcomes=candidate_count,independently_executed_programs=pcount,accepted=len(selected),round1=sum(x['round']==1 for x in selected.values()),round2=sum(x['round']==2 for x in selected.values()),prior_program_book_and_grammar_match=True,all_binding_decisions_reproduced=True)
 pathlib.Path(a.out).write_text(json.dumps(out,indent=2)+'\n');print(out)
if __name__=='__main__':main()
