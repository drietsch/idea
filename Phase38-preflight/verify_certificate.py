"""Independent executable-program and revision certificate evaluation."""
import json, pathlib, hashlib, itertools
D=pathlib.Path(__file__).parent
before=json.load(open(D.parent/'Phase36-preflight/audit.json'))
after=json.load(open(D/'audit.json'))
learn=json.load(open(D/'learn-report.json'))
rows=json.load(open(D/'test.json'))
old,new=before['programs'],after['programs']
def evaluate(programs, name, o, stack=()):
    if name in stack: raise AssertionError('cycle')
    def atom(a):
        if 'Bool' in a:
            key,val=a['Bool'];return o['facts'].get(key)==val
        if 'AreaLE' in a:return o['area'] is not None and o['area']<=a['AreaLE']
        if 'CountLE' in a:return o['occupancy']<=a['CountLE']
        if 'Call' in a:return evaluate(programs,a['Call'],o,stack+(name,))
        raise ValueError(a)
    return any(all(atom(a) for a in term) for term in programs[name]['terms'])
tasks=list(new)
correct=total=uc=un=abst=0
for row in rows:
    o=row['observation']
    for task in tasks:
        ans=[]
        for ctx,k in [('old',old),('new',new)]:
            if task not in k:ans.append(None);continue
            val=evaluate(k,task,o)
            correct+=val==row[ctx][task];total+=1;ans.append(val)
        implied=ans[0] if ans[0]==ans[1] else None
        a,b=row['old'].get(task),row['new'].get(task)
        expected=a if a==b else None
        uc+=implied==expected;un+=1;abst+=implied is None
# Independently verify counterexample observations falsify inherited procedures.
falsified=[]; revalidated=[]
for e in after['evidence']:
    if e['kind']=='inherited_falsified':
        o=after['observations'][e['index']]
        target=e['task']
        # original definition called with already revised earlier dependencies
        candidate=dict(new);candidate[target]=old[target]
        assert evaluate(candidate,target,o)==e['predicted']
        assert evaluate(new,target,o)==e['value'] and e['predicted']!=e['value']
        falsified.append(target)
    elif e['kind']=='inherited_revalidated':
        assert old[e['task']]==new[e['task']]
        revalidated.append(e['task'])
    elif e['index']!=2**64-1:
        assert evaluate(new,e['task'],after['observations'][e['index']])==e['value']
proofs={}
for ctx,book,mem in [('old',old,before),('new',new,after)]:
    fields=sorted(mem['observations'][0]['facts'])
    areas={0};counts={0}
    for p in book.values():
        for t in p['terms']:
            for a in t:
                if 'AreaLE'in a:areas.update([a['AreaLE'],a['AreaLE']+1])
                if 'CountLE'in a:counts.update([a['CountLE'],a['CountLE']+1])
    checked=0
    for bits in itertools.product((False,True),repeat=len(fields)):
        facts=dict(zip(fields,bits))
        if any(facts[x['a']] and facts[x['b']] for x in mem['invariants']):continue
        for area,n in itertools.product([None]+list(areas),counts):
            o={'facts':facts,'area':area,'occupancy':n}
            assert not evaluate(book,'cabin',o) or evaluate(book,'house',o)
            checked+=1
    proofs[ctx]=checked
result={'correct':correct,'total':total,'unknown_correct':uc,'unknown_total':un,'abstentions':abst,'falsified':sorted(falsified),'revalidated':sorted(revalidated),'proof_valuations':proofs,'revised':sorted(k for k in old if old[k]!=new[k]),'unchanged':sorted(k for k in old if old[k]==new[k]),'rent_calls':sum('Call'in a for t in new['rent']['terms'] for a in t)}
(D/'certificate-check.json').write_text(json.dumps(result,indent=2));print(json.dumps(result,indent=2))
