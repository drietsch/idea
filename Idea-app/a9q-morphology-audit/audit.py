#!/usr/bin/env python3
"""Independent TRAIN-only morphology audit. No application import or model call."""
import argparse, collections, hashlib, json, pathlib, re

TRAIN='d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143'
LICENSE='b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7'
SPLIT='a9q-ewt-train-lemma-development-v1'

def sha(b): return hashlib.sha256(b).hexdigest()
def digest(x):return sha(json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode())
def hold(lemma): return hashlib.sha256((SPLIT+':'+lemma).encode()).digest()[0]%5==0
def word(s): return re.fullmatch('[a-z]{2,40}',s) is not None

def scan(text):
    groups={}; doc=None; docs=set(); sids=set(); n_tokens=0; wrappers=0; enhanced=0
    # Independent sentence/block parsing; doc comments can occur only before sentence provenance.
    for block in re.split(r'\n[\t ]*\n',text.replace('\r\n','\n')):
        sid=None; has_text=False; tokens={}
        for line in block.splitlines():
            if not line: continue
            if line.startswith('# newdoc id = '):
                assert sid is None and not tokens;doc=line.removeprefix('# newdoc id = ')
            elif line.startswith('# sent_id = '):
                assert sid is None; sid=line.removeprefix('# sent_id = ')
            elif line.startswith('# text = '):has_text=True
            elif line.startswith('#'):continue
            else:
                c=line.split('\t');assert len(c)==10
                if re.fullmatch(r'\d+-\d+',c[0]):wrappers+=1;continue
                if re.fullmatch(r'\d+\.\d+',c[0]):enhanced+=1;continue
                assert re.fullmatch(r'\d+',c[0]) and c[0] not in tokens
                pairs=[] if c[5]=='_' else [tuple(x.split('=',1)) for x in c[5].split('|')]
                assert all(len(x)==2 for x in pairs) and len({k for k,v in pairs})==len(pairs)
                tokens[c[0]]=(c[1],c[2],c[3],c[4],tuple(sorted(pairs)))
        if not tokens:
            assert sid is None; continue
        assert doc and sid and has_text and sid not in sids
        docs.add(doc);sids.add(sid);n_tokens+=len(tokens)
        for row in tokens.values():
            n,ss,dd=groups.setdefault(row,[0,set(),set()]);groups[row][0]=n+1;ss.add(sid);dd.add(doc)
    return groups,{'sentences':len(sids),'documents':len(docs),'basic_tokens':n_tokens,'multiword_wrappers':wrappers,'empty_enhanced':enhanced,'lexical_readings':len(groups)}

def edit(a,b):
    if not(word(a) and word(b)) or a==b:return None
    # Independent search over all possible preserved prefixes; retain longest.
    valid=[n for n in range(2,min(len(a),len(b))+1) if a[:n]==b[:n]]
    if not valid:return None
    n=max(valid);removed=a[n:];added=b[n:]
    return (removed,added) if len(removed)<=4 and 1<=len(added)<=6 else None

def apply(key,lemma):
    remove,append,guard=key
    if not word(lemma) or not lemma.endswith(guard):return None
    match=re.fullmatch(r'([a-z]{2,})'+re.escape(remove),lemma)
    if match is None:return None
    out=match.group(1)+append
    return out if word(out) else None

def calculate(groups):
    p={k:v for k,v in groups.items() if k[2:4]==('NOUN','NNS') and dict(k[4]).get('Number')=='Plur'}
    train=collections.defaultdict(set);dev=collections.defaultdict(set);training_docs=set();dev_docs=set();all_docs=set();bounded=clean=0
    candidates=collections.defaultdict(set)
    for key,(n,ss,dd) in p.items():
        form,lemma,_,_,fs=key;all_docs.update(dd)
        if not(word(form) and word(lemma)) or any(dict(fs).get(x)=='Yes' for x in ('Typo','Abbr','Foreign')):continue
        clean+=1
        bucket,docs=(dev,dev_docs) if hold(lemma) else (train,training_docs)
        bucket[lemma].add(form);docs.update(dd)
        e=edit(lemma,form)
        if e is None:continue
        bounded+=1
        if hold(lemma):continue
        for guard_len in range(min(3,len(lemma)-1)+1):
            guard=lemma[len(lemma)-guard_len:]
            rule=(*e,guard);assert apply(rule,lemma)==form
            candidates[rule].add(key)
    rules={};support_lemmas=set();support_docs=set();support_rows=set();n_exceptions=0
    for rule,records in candidates.items():
        lemmas={k[1] for k in records};docs=set().union(*(p[k][2] for k in records))
        if len(lemmas)<3 or len(docs)<3:continue
        exceptions={l for l,known in train.items() if (pred:=apply(rule,l)) is not None and pred not in known}
        rules[rule]=exceptions;n_exceptions+=bool(exceptions);support_lemmas.update(lemmas);support_docs.update(docs);support_rows.update(records)
    counts=collections.Counter();held=[]
    for l,known in sorted(dev.items()):
        predictions=collections.defaultdict(set)
        for rule,exceptions in rules.items():
            f=apply(rule,l)
            if f is not None and l not in exceptions:
                assert l not in train
                score=max(len(rule[0]),len(rule[2]));predictions[score].add(f)
        top=sorted(predictions[max(predictions)]) if predictions else []
        status='unsupported' if not top else ('ambiguous' if len(top)>1 else ('correct_unique' if top[0] in known else 'wrong_unique'))
        counts[status]+=1;held.append({'lemma':l,'observed_forms':sorted(known),'predicted_forms':top,'status':status})
    summary={'source_plural_rows':len(p),'source_plural_occurrences':sum(v[0] for v in p.values()),'clean_exact_lowercase_rows':clean,'excluded_from_edit_training_rows':len(p)-clean,'bounded_nonidentity_edit_rows':bounded,'source_distinct_documents':len(all_docs),'training_lemmas':len(train),'development_held_lemmas':len(dev),'generated_rule_keys':len(candidates),'reusable_rules':len(rules),'training_distinct_pairs':sum(map(len,train.values())),'development_distinct_pairs':sum(map(len,dev.values())),'training_distinct_documents':len(training_docs),'development_distinct_documents':len(dev_docs),'admitted_rule_support_distinct_lemmas':len(support_lemmas),'admitted_rule_support_distinct_documents':len(support_docs),'admitted_rule_support_distinct_source_records':len(support_rows),'rules_with_training_exceptions':n_exceptions,'development_diagnostic':{k:counts[k] for k in ('correct_unique','wrong_unique','ambiguous','unsupported')},'independent_catalog_digest':digest([[*k,sorted(v)] for k,v in sorted(rules.items())]),'independent_held_result_digest':digest(held)}
    summary['development_diagnostic'].update({'held_lemmas':len(dev),'unique':counts['correct_unique']+counts['wrong_unique'],'abstained_lemmas':counts['ambiguous']+counts['unsupported']})
    assert sum(counts.values())==len(dev)
    return summary,held

def main():
    p=argparse.ArgumentParser();p.add_argument('--train',required=True,type=pathlib.Path);p.add_argument('--license',required=True,type=pathlib.Path);p.add_argument('--authorization',required=True,type=pathlib.Path);p.add_argument('--output',required=True,type=pathlib.Path);a=p.parse_args()
    auth=json.loads(a.authorization.read_bytes());assert auth=={'authorized_exact_exposed_train_morphology_audit':True,'train_sha256':TRAIN,'license_sha256':LICENSE,'audit_sha256':sha(pathlib.Path(__file__).read_bytes()),'dev_test_access':False,'model_access':False}
    b=a.train.read_bytes();assert len(b)==15034493 and sha(b)==TRAIN and sha(a.license.read_bytes())==LICENSE
    groups,inventory=scan(b.decode('utf-8'));assert inventory['sentences']==12544 and inventory['documents']==540 and inventory['basic_tokens']==204578 and inventory['lexical_readings']==24570
    summary,held=calculate(groups)
    a.output.mkdir(mode=0o700,parents=False,exist_ok=False)
    for filename,obj in [('AGGREGATE.json',{'scope':'already exposed EWT TRAIN internal lemma diagnostic; not independent human validation','train_sha256':TRAIN,'license_sha256':LICENSE,'audit_sha256':auth['audit_sha256'],'source_inventory':inventory,'audit':summary}),('PRIVATE-HELD-RESULTS.json',held)]:
        with (a.output/filename).open('x') as f:json.dump(obj,f,ensure_ascii=False,sort_keys=True,indent=2);f.write('\n')
    print(json.dumps(inventory|summary,sort_keys=True))
if __name__=='__main__':main()
