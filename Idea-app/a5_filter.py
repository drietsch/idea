"""Private dataset processing. Run train before freeze; test only after freeze."""
import hashlib,json,gzip,re,sys,pathlib,collections
P=pathlib.Path("Idea-app/a5-private")
def h(s): return hashlib.sha256(s.encode()).hexdigest()
def keys(s):
    s=s.casefold()
    return {h(''.join(s.split())),h(''.join(c for c in s if c.isalnum()))}
def canon(s):return ''.join(s.casefold().split())
def segments(p):return [p,*re.split(r'(?<=[.!?])\s+',p)]
def pid(q):return h('squad2:'+q['id'])
mode=sys.argv[1]
assert mode in ('train','test')
old=json.load(gzip.open("Rust-English-IDEA-A4-exposure-ledger-final.json.gz","rt"))
seen=set(old['text_sha256']); ids=set(old['id_sha256']); del old
if mode=='test':
    delta=json.load(gzip.open(P/'train-delta.json.gz','rt'))
    seen.update(delta['text_sha256']);ids.update(delta['id_sha256']);titles=set(delta['article_titles']);del delta
else:titles=set()
data=json.load(open(P/('train-v2.0.json' if mode=='train' else 'dev-v2.0.json')))
new=set(); newids=set(); newtitles=set(); stats=collections.Counter(); counts=collections.Counter()
files={s:open(P/(s+'.jsonl'),'w') for s in (['acquire','development'] if mode=='train' else ['test'])}
for article in data['data']:
    title=canon(article['title']); newtitles.add(title);new.update(keys(article['title']))
    fold='test' if mode=='test' else ('development' if int(h(title),16)%5==0 else 'acquire')
    limit={'development':5000,'acquire':20000,'test':10**9}[fold]
    for part in article['paragraphs']:
        context=part['context']; kk=set().union(*(keys(s) for s in segments(context)))
        qs=part['qas']; qkeys=set().union(*(keys(q['question']) for q in qs))
        exclude=bool(kk&seen or qkeys&seen) or title in titles
        new.update(kk|qkeys)
        for q in qs:
            qi=pid(q);newids.add(qi);stats['input_questions']+=1
            answers=[] if q['is_impossible'] else [a['text'] for a in q['answers']]
            for field in ('answers','plausible_answers'):
                for a in q.get(field,[]): new.update(keys(a['text']))
            if exclude or qi in ids:
                stats['excluded_overlap']+=1; continue
            if counts[fold]>=limit:
                stats['excluded_cap']+=1;continue
            row={'id':q['id'],'context':context,'question':q['question'],'answers':answers}
            files[fold].write(json.dumps(row,ensure_ascii=False)+'\n');counts[fold]+=1
            stats[fold+'_impossible']+=not answers
for f in files.values(): f.close()
with gzip.open(P/(mode+'-delta.json.gz'),'wt') as f:json.dump({'text_sha256':sorted(new),'id_sha256':sorted(newids),'article_titles':sorted(newtitles)},f,separators=(',',':'))
print(json.dumps({'counts':counts,'stats':stats,'delta_text':len(new),'delta_ids':len(newids),'articles':len(newtitles)},indent=2))
