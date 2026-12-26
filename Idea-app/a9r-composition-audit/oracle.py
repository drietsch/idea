#!/usr/bin/env python3
"""Independent tree-first exhaustive oracle for tiny authored fragment cases.
No runtime code, Grafeo, human corpus, learned grammar or candidate responses.
"""
from collections import Counter
from itertools import combinations, product
import hashlib, json


def canonical(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
def sha(x):return hashlib.sha256(canonical(x)).hexdigest()
def raw_hash(s):return hashlib.sha256(s.encode()).hexdigest()
def shape_key(s):return canonical(s)

def paths(raw, tokens):
    # All position-complete non-whitespace segmentations. UTF8 byte offsets, no truncation.
    b=raw.encode(); spans={}
    for i,t in enumerate(tokens):
        start,end=t['start_byte'],t['end_byte']
        assert 0<=start<end<=len(b) and b[start:end].decode()==t['surface']
        spans.setdefault(start,[]).append((i,end))
    ws={}; at=0
    for c in raw:
        size=len(c.encode());
        if c.isspace():ws[at]=at+size
        at+=size
    def go(at,p):
        while at in ws: at=ws[at]
        if at==len(b): yield tuple(p);return
        for i,end in sorted(spans.get(at,[])):
            yield from go(end,p+[i])
    return list(go(0,[]))


def placements(fragment, path, tokens, reading_choices):
    body=fragment['body']; vertices=body['vertices'];n=len(path)
    for selected in combinations(range(n),len(vertices)):
        mapping={v['vertex']:i for v,i in zip(vertices,selected)}
        good=True
        for v in vertices:
            i=mapping[v['vertex']];r=reading_choices[i]
            if shape_key(v['shape'])!=shape_key(r['shape']):good=False;break
            l=v['lexical']
            if 'lemma_sha256' in l and l['lemma_sha256']!=raw_hash(r['lemma']):good=False;break
        if not good: continue
        for x in body['order_pairs']:
            i,j=mapping[x['before']],mapping[x['after']]
            if i>=j or (j-i==1)!=x['adjacent']:good=False;break
        if good:
            internal=frozenset((mapping[e['child']],mapping[e['head']],e['relation']) for e in body['edges'])
            roots=frozenset(mapping[v['vertex']] for v in vertices if v['incoming']['state']=='root')
            yield (mapping,internal,roots,fragment['support']['reusable'] and all(reading_choices[i]['admitted'] for i in selected),body)


def endpoint(i,j,rel,readings,which):
    other=j if which=='head' else i
    return {'state':'open','relation':rel,'endpoint_shape':readings[other]['shape'],'child_before_head':i<j,'adjacent':abs(i-j)==1}


def compatible(p,tree,root,readings):
    m,internal,roots,reusable,body=p
    if not internal<=tree or (roots and roots!={root}):return False
    covered=set(m.values())
    outgoing={i:[] for i in covered}
    for child,head,rel in tree:
        if head in covered and child not in covered:outgoing[head].append(endpoint(child,head,rel,readings,'child'))
    for v in body['vertices']:
        i=m[v['vertex']];incoming=v['incoming']
        inc=[(c,h,r) for c,h,r in tree if c==i]
        kind=incoming['state']
        if kind=='root':
            if i!=root or inc:return False
        elif len(inc)!=1:return False
        elif kind=='consumed':
            c,h,r=inc[0]
            if h!=m[incoming['head_vertex']] or r!=incoming['relation']:return False
        elif kind=='open':
            c,h,r=inc[0]
            if h in covered or canonical(endpoint(c,h,r,readings,'head'))!=canonical(incoming):return False
        else:raise ValueError('bad incoming')
        if Counter(map(canonical,outgoing[i]))!=Counter(map(canonical,v['outbound_open'])):return False
        if v['outbound_state']== 'closed_complete_basic_star' and outgoing[i]:return False
        # All internal child edges must be explicit, not hidden within own vertices.
        expected_internal={e for e in tree if e[1]==i and e[0] in covered}
        if expected_internal!={e for e in internal if e[1]==i}:return False
    return True


def rooted(tree,root,n):
    parent={c:h for c,h,r in tree}
    if len(tree)!=n-1 or len(parent)!=n-1 or root in parent:return False
    for i in range(n):
        seen=set()
        while i!=root:
            if i in seen or i not in parent:return False
            seen.add(i);i=parent[i]
    return True


def completed_cover(ps,tree,root,n,require_reusable):
    # Every compatible fragment is consistent with the SAME global complete tree,
    # hence the union itself witnesses a compatible placement family if complete.
    chosen=[p for p in ps if p[3] or not require_reusable]
    return (set().union(*(set(p[0].values()) for p in chosen))==set(range(n)) and
            set().union(*(p[1] for p in chosen))==set(tree) and
            root in set().union(*(p[2] for p in chosen)))


def predict(case):
    tokens=case['tokens'];fragments=case['catalogue'];trees={};investigated=0
    for path in paths(case['raw'],tokens):
        n=len(path)
        for selected in product(*(tokens[i]['readings'] for i in path)):
            ps=[p for f in fragments for p in placements(f,path,tokens,selected)]
            edge_universe=set().union(*(p[1] for p in ps))
            root_universe=set().union(*(p[2] for p in ps))
            for root in root_universe:
                options=[sorted(e for e in edge_universe if e[0]==i) for i in range(n) if i!=root]
                for edges in product(*options):
                    investigated+=1
                    tree=frozenset(edges)
                    if not rooted(tree,root,n): continue
                    valid=[p for p in ps if compatible(p,tree,root,selected)]
                    if not completed_cover(valid,tree,root,n,False):continue
                    result={'span_indices':list(path),'readings':[x['id'] for x in selected],'root':root,'edges':[list(e) for e in sorted(tree)],'admitted':completed_cover(valid,tree,root,n,True)}
                    k=sha({x:y for x,y in result.items() if x!='admitted'})
                    if k in trees:trees[k]['admitted']|=result['admitted']
                    else:trees[k]=result
    result=sorted(trees.values(),key=canonical)
    if len(result)>1:status='distinct_tree_alternatives'
    elif len(result)==1:status='unique_reusable' if result[0]['admitted'] else 'nonadmitting_complete_alternative'
    else:status='no_complete_tree'
    return {'status':status,'trees':result,'exhaustive':True,'enumerated_edge_combinations':investigated}
