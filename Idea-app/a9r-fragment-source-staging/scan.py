#!/usr/bin/env python3
"""A9r R1 source fragment acquisition. No corpus access on import."""
from __future__ import annotations
import argparse, collections, hashlib, importlib.util, itertools, json, os, pathlib, sys
HERE=pathlib.Path(__file__).resolve().parent
BASE=HERE.parent/'a9q-source-evidence/scanner/scan.py'
BASE_SHA='d7165504c83a7bc73e5562a847e06916c1c3550f86df13af51d083b82aefc6bd'
def file_sha(p):
    h=hashlib.sha256()
    with p.open('rb') as f:
        for b in iter(lambda:f.read(1048576),b''):h.update(b)
    return h.hexdigest()
if file_sha(BASE)!=BASE_SHA: raise ValueError('A9q parser source mismatch')
spec=importlib.util.spec_from_file_location('a9q_reference_parser',BASE)
q=importlib.util.module_from_spec(spec);sys.modules[spec.name]=q;spec.loader.exec_module(q)
SCHEMA='idea-a9r-ewt-train-fragments-v1'
PROTECTED=set('how many much few all any each every both neither either some no none not never here there where inside outside above below left right behind front near far between within visible invisible hidden see seen box boxes whose which who whom what this that these those another same other only except before after unless without under over'.split())|{"n't"}
PROTECTED_REL={'neg','mark','case','ref','acl','advcl','ccomp','xcomp','conj','cc','det','nummod','obl','vocative','discourse','expl'}
ABSTRACT={'NOUN','ADJ'}
def shape(t):return {'upos':t.upos,'xpos':t.xpos,'feats':t.feats}
def protected(t):
    return t.lemma.casefold() in PROTECTED or t.rel.split(':')[0] in PROTECTED_REL or t.upos not in ABSTRACT
def boundary(t,h,outgoing=False):
    return {'relation':t.rel,'endpoint_shape':shape(t if outgoing else h),'child_before_head':t.id<h.id,'adjacent':abs(t.id-h.id)==1}
def selected(s):
    return bool(s.mark()) or any(a.id<b.id for a in s.tokens if q.target(a,'how') for b in s.tokens if q.target(b,'many'))
def eligibility(s):
    if s.multiword or s.empty:return 'wrapper_or_empty'
    if len(s.tokens)>64 or len(s.text.encode('utf8'))>8192:return 'resource_domain'
    if any(t.lemma=='_' or t.xpos=='_' for t in s.tokens):return 'missing_lexical_field'
    if q.read_exact_spans(s) is None:return 'nonexact_utf8_spans'
    return 'eligible'
def projections(s):
    subsets={}
    def add(ids,kind):
        ids=tuple(sorted(ids))
        if len(ids)<len(s.tokens):
            if ids in subsets:q.require(subsets[ids]==kind,'projection family ambiguous')
            subsets[ids]=kind
    add([s.root().id],'root_singleton')
    for h in s.tokens:
        children=s.children(h.id)
        for t in children:
            add([h.id,t.id],'edge')
            for g in s.children(t.id):add([h.id,t.id,g.id],'chain2')
        for n in (2,3):
            for cs in itertools.combinations(children,n):add([h.id,*[c.id for c in cs]],f'star{n}')
    return sorted(subsets.items())
def make(s,ids,kind,mode,spans):
    ids=tuple(ids); local={x:i for i,x in enumerate(ids)}
    q.require(len(local)==len(ids) and 1<=len(ids)<=4 and len(ids)<len(s.tokens),'invalid projection subset')
    nodes=[];edges=[];slots={};stars=[]
    for i,tid in enumerate(ids):
        t=s.at(tid);h=s.at(t.head);children=s.children(tid)
        is_slot=mode=='abstract' and not protected(t)
        if is_slot:slots[str(i)]=q.raw(t.lemma)
        lex={'slot':i} if is_slot else {'lemma_sha256':q.raw(t.lemma)}
        if t.head in local:
            inc={'state':'consumed','head_vertex':local[t.head],'relation':t.rel}
            edges.append({'child':i,'head':local[t.head],'relation':t.rel})
        elif not t.head:inc={'state':'root','relation':'root'}
        else:inc={'state':'open',**boundary(t,h)}
        outbound=[]
        for c in children:
            if c.id not in local:outbound.append({'state':'open',**boundary(c,t,outgoing=True)})
        outbound.sort(key=q.canon)
        nodes.append({'vertex':i,'shape':shape(t),'lexical':lex,
                      'protected':protected(t),'incoming':inc,'outbound_open':outbound,
                      'outbound_state':'open' if outbound else 'closed_complete_basic_star'})
        def original(u):
            a,b=spans[u.id-1]
            return {'token':u.id,'row_sha256':u.row_sha,'shape':shape(u),'span':[a,b],
                    'surface_sha256':q.raw(u.form),'lemma_sha256':q.raw(u.lemma),
                    'head':u.head,'relation':u.rel}
        stars.append({'center':original(t),'governor':original(h) if h else None,
                      'all_basic_children':[original(c) for c in children]})
    if mode=='abstract' and not slots:return None
    q.require(len(edges)==len(ids)-1,'projection not connected')
    body={'kind':kind,'vertices':nodes,'edges':sorted(edges,key=lambda x:x['child']),
          'order_pairs':[{'before':i,'after':j,'adjacent':ids[j]==ids[i]+1}
                        for i,j in itertools.combinations(range(len(ids)),2)],
          'abstraction':mode,'scope':'unresolved','semantic_claim':False,'complete_basic_stars_only':True}
    witness={'fragment_sha256':q.digest(body),'document_sha256':q.raw(s.doc),'sentence_id_sha256':q.raw(s.sent),
             'source_block_sha256':s.block_sha,'annotation_sha256':s.annotation_sha,'source_text_sha256':q.raw(s.text),
             'original_mapping':list(ids),'slot_lemma_sha256':slots,'complete_star_receipts':stars}
    return body,witness
def verify_witness(s,body,w,spans):
    """Independent source-star/port replay; no projection constructor call."""
    q.require(w['fragment_sha256']==q.digest(body) and
              w['document_sha256']==q.raw(s.doc) and w['sentence_id_sha256']==q.raw(s.sent) and
              w['source_block_sha256']==s.block_sha and w['annotation_sha256']==s.annotation_sha and
              w['source_text_sha256']==q.raw(s.text),'witness source identity mismatch')
    ids=w['original_mapping'];vertices=body['vertices']
    q.require(ids==sorted(set(ids)) and len(ids)==len(vertices) and 1<=len(ids)<=4 and
              len(ids)<len(s.tokens) and all(1<=n<=len(s.tokens) for n in ids),'invalid source mapping')
    q.require(len(w['complete_star_receipts'])==len(ids),'missing source star receipt')
    index={v:i for i,v in enumerate(ids)}
    expected_edges=[];expect_slots={}
    for i,tid in enumerate(ids):
        row=s.tokens[tid-1];v=vertices[i];receipt=w['complete_star_receipts'][i]
        q.require(v['vertex']==i and v['shape']==shape(row) and v['protected']==protected(row),'typed vertex mismatch')
        is_slot=body['abstraction']=='abstract' and not protected(row)
        predicted_lex={'slot':i} if is_slot else {'lemma_sha256':q.raw(row.lemma)}
        q.require(v['lexical']==predicted_lex,'literal/slot mismatch')
        if is_slot:expect_slots[str(i)]=q.raw(row.lemma)
        def verify_original(obj,t):
            a,b=spans[t.id-1]
            q.require(obj=={'token':t.id,'row_sha256':t.row_sha,'shape':shape(t),'span':[a,b],
                        'surface_sha256':q.raw(t.form),'lemma_sha256':q.raw(t.lemma),'head':t.head,
                        'relation':t.rel} and s.text.encode('utf8')[a:b].decode('utf8')==t.form,
                        'original token/span/row receipt mismatch')
        verify_original(receipt['center'],row)
        children=[c for c in s.tokens if c.head==tid]
        q.require(len(receipt['all_basic_children'])==len(children),'incomplete source star')
        for child,obj in zip(children,receipt['all_basic_children']):verify_original(obj,child)
        if row.head:
            verify_original(receipt['governor'],s.tokens[row.head-1])
        else:q.require(receipt['governor'] is None,'root has governor receipt')
        if row.head in index:
            expected_edges.append({'child':i,'head':index[row.head],'relation':row.rel})
            q.require(v['incoming']=={'state':'consumed','head_vertex':index[row.head],'relation':row.rel},'wrong consumed incoming')
        elif not row.head:q.require(v['incoming']=={'state':'root','relation':'root'},'fake root')
        else:
            h=s.tokens[row.head-1]
            expected={'state':'open','relation':row.rel,'endpoint_shape':shape(h),
                   'child_before_head':tid<h.id,'adjacent':tid+1==h.id or h.id+1==tid}
            q.require(v['incoming']==expected,'wrong open incoming')
        omitted=[c for c in children if c.id not in index]
        actual=collections.Counter(q.canon(p) for p in v['outbound_open'])
        expected=collections.Counter(q.canon({'state':'open','relation':c.rel,'endpoint_shape':shape(c),
                         'child_before_head':c.id<tid,'adjacent':c.id+1==tid or tid+1==c.id}) for c in omitted)
        q.require(actual==expected and v['outbound_state']==('open' if omitted else 'closed_complete_basic_star'),
                   'unsupported outgoing port or false closure')
    q.require(body['edges']==expected_edges and len(expected_edges)==len(ids)-1 and
              w['slot_lemma_sha256']==expect_slots,'complete edge/slot mismatch')
    q.require(body['order_pairs']==[{'before':i,'after':j,'adjacent':ids[j]-ids[i]==1}
                 for i in range(len(ids)) for j in range(i+1,len(ids))],'order/adjacency mismatch')
    q.require(body['scope']=='unresolved' and body['semantic_claim'] is False and
              body['complete_basic_stars_only'] is True,'illegal source semantic claim')
    incoming=collections.Counter(e['head'] for e in expected_edges)
    kind=('root_singleton' if len(ids)==1 and vertices[0]['incoming']['state']=='root' else
           'edge' if len(ids)==2 else 'star2' if len(ids)==3 and max(incoming.values(),default=0)==2 else
           'chain2' if len(ids)==3 else 'star3' if len(ids)==4 and max(incoming.values(),default=0)==3 else None)
    q.require(kind is not None and body['kind']==kind,'wrong projection family')
    q.require(body['abstraction'] in ('literal','abstract') and
              (body['abstraction']!='abstract' or bool(expect_slots)),'invalid abstraction')
    return True
def replay_support(witnesses,body):
    docs={w['document_sha256'] for w in witnesses}
    slots={str(v['vertex']) for v in body['vertices'] if 'slot' in v['lexical']}
    q.require(all(set(w['slot_lemma_sha256'])==slots for w in witnesses),'slot witness mismatch')
    values={}
    for slot in slots:
        pairs={(w['document_sha256'],w['slot_lemma_sha256'][slot]) for w in witnesses}
        first=next(iter(pairs),None)
        diverse=bool(first and (any(d!=first[0] and l!=first[1] for d,l in pairs) or
            (any(d!=first[0] for d,l in pairs) and any(l!=first[1] for d,l in pairs))))
        values[slot]={'doc_count':len({d for d,l in pairs}),'lemma_count':len({l for d,l in pairs}),'cross_doc_distinct':diverse}
    return {'document_count':len(docs),'witness_count':len(witnesses),'slots':values,
            'reusable':len(docs)>=2 and all(v['cross_doc_distinct'] for v in values.values())}
def support_fast(witnesses,body):
    docs=set(); slots=collections.defaultdict(dict)
    for w in witnesses:
        d=w['document_sha256'];docs.add(d)
        for k,l in w['slot_lemma_sha256'].items():slots[k].setdefault(d,set()).add(l)
    result={}
    for k,groups in slots.items():
        union=set().union(*groups.values())
        result[k]={'doc_count':len(groups),'lemma_count':len(union),'cross_doc_distinct':len(groups)>=2 and len(union)>=2}
    return {'document_count':len(docs),'witness_count':len(witnesses),'slots':result,
            'reusable':len(docs)>=2 and all(v['cross_doc_distinct'] for v in result.values())}
def collect(data):
    denom=collections.Counter();docs=set();target_docs=set();eligible_docs=set();catalog={};seen=set()
    for s in q.parse_train(data):
        denom.update(sentences=1,basic_tokens=len(s.tokens),multiword_wrappers=s.multiword,empty_nodes=s.empty)
        docs.add(s.doc)
        if not selected(s):continue
        denom['selected_sentences']+=1;target_docs.add(s.doc)
        status=eligibility(s);denom['selected_'+status]+=1
        if status!='eligible':continue
        eligible_docs.add(s.doc);spans=q.read_exact_spans(s)
        for ids,kind in projections(s):
            denom['strict_subset_projections']+=1
            for mode in ('literal','abstract'):
                pair=make(s,ids,kind,mode,spans)
                if pair is None:continue
                body,w=pair;fid=q.digest(body)
                wid=q.digest(w)
                if wid in seen:continue
                seen.add(wid)
                q.require(len(seen)<=100000,'global witness cap; no partial output')
                # Reconstruct from exact present source and compare all immutable fields.
                q.require(verify_witness(s,body,w,spans),'source witness replay mismatch')
                row=catalog.setdefault(fid,{'body':body,'witnesses':[]})
                q.require(len(catalog)<=50000,'global catalog cap; no partial output')
                q.require(row['body']==body,'fragment hash collision')
                row['witnesses'].append(w)
    denom['documents']=len(docs);denom['selected_documents']=len(target_docs);denom['eligible_documents']=len(eligible_docs)
    by=collections.Counter();interfaces=collections.Counter();failures=collections.Counter()
    for fid,row in sorted(catalog.items()):
        row['witnesses'].sort(key=q.digest)
        row['support']=support_fast(row['witnesses'],row['body'])
        q.require(row['support']==replay_support(row['witnesses'],row['body']),'independent support replay mismatch')
        admission='reusable' if row['support']['reusable'] else 'not_admitting'
        by[(row['body']['kind'],row['body']['abstraction'],admission)]+=1
        vs=row['body']['vertices']
        interfaces[(row['body']['kind'],admission,sum(v['incoming']['state']=='open' for v in vs),
            sum(len(v['outbound_open']) for v in vs),sum(v['outbound_state']=='closed_complete_basic_star' for v in vs),
            len(row['support']['slots']))]+=1
        if row['support']['document_count']<2:failures['fewer_than_two_documents']+=1
        if any(not v['cross_doc_distinct'] for v in row['support']['slots'].values()):failures['insufficient_cross_doc_slot_diversity']+=1
    counts=[{'kind':a,'abstraction':b,'admission':c,'count':n} for (a,b,c),n in sorted(by.items())]
    return dict(denom),catalog,{'by_kind_abstraction_admission':counts,
           'by_interface_and_slot_arity':[{'kind':a,'admission':b,'open_incoming_count':c,'open_outgoing_count':d,
             'closed_basic_star_count':e,'slot_arity':f,'count':n} for (a,b,c,d,e,f),n in sorted(interfaces.items())],
           'support_failure_counts_nonexclusive':dict(failures)}
def authorization():
    return {'schema':'idea-a9r-root-fragment-acquisition-authorization-v1',
            'root_authorized_exact_train_content_access':True,'root_authorized_private_fragment_witnesses':True,
            'source_archive_sha256':q.ARCHIVE_SHA,'train_member':q.TRAIN_MEMBER,'license_member':q.LICENSE_MEMBER,
            'train_sha256':q.TRAIN_SHA,'license_sha256':q.LICENSE_SHA,'reference_parser_sha256':BASE_SHA,
            'scanner_sha256':file_sha(pathlib.Path(__file__)),'preregistration_sha256':file_sha(HERE/'PREREGISTRATION.md'),
            'authored_tests_sha256':file_sha(HERE/'test_authored.py'),'authored_mechanics_sha256':file_sha(HERE/'AUTHORED-MECHANICS.json')}
def main():
    p=argparse.ArgumentParser(description=__doc__)
    for key in ('authorization','archive','staging','out'):p.add_argument('--'+key,type=pathlib.Path,required=True)
    a=p.parse_args();expected=authorization()
    q.require(json.loads(a.authorization.read_bytes())==expected,'exact root authorization absent/mismatched')
    mechanics=json.loads((HERE/'AUTHORED-MECHANICS.json').read_bytes())
    for k in ('scanner_sha256','preregistration_sha256','authored_tests_sha256'):
        q.require(mechanics[k]==expected[k],'authored fixture source mismatch')
    q.require(mechanics['status']=='passed','authored fixtures did not pass')
    q.require(not a.out.exists(),'private destination already exists')
    path=q.extract_verified(a);data=path.read_bytes()
    q.require(len(data)==q.TRAIN_BYTES and q.sha(data)==q.TRAIN_SHA,'source changed after extraction')
    denom,catalog,counts=collect(data)
    for k,n in {**q.EXPECTED,'multiword_wrappers':2614,'empty_nodes':37}.items():q.require(denom[k]==n,'TRAIN denominator mismatch')
    a.out.mkdir(mode=0o700,parents=True,exist_ok=False)
    private={'schema':SCHEMA,'source':expected,'catalog':catalog}
    q.write_json(a.out/'PRIVATE-FRAGMENTS.json',private)
    aggregate={'schema':SCHEMA,'source':{'commit':q.COMMIT,'artifact_sha256':q.TRAIN_SHA,'license_sha256':q.LICENSE_SHA,
               'split':'prior-exposed TRAIN development only','license':'CC BY-SA 4.0 annotations; underlying source text private',
               'official_metadata':'https://github.com/UniversalDependencies/UD_English-EWT/tree/'+q.COMMIT},
               'denominator':denom,'counts':counts,'catalog_count':len(catalog),
               'witness_count':sum(len(v['witnesses']) for v in catalog.values()),
               'private_catalog_sha256':file_sha(a.out/'PRIVATE-FRAGMENTS.json'),'scanner_sha256':expected['scanner_sha256'],
               'preregistration_sha256':expected['preregistration_sha256'],
               'scope':'local basic syntax fragments only; no complete parse, meaning, independent evaluation or source authentication'}
    q.write_json(a.out/'AGGREGATE.json',aggregate)
    q.write_json(a.out/'RECEIPT.json',{'authorization':expected,'private_catalog_sha256':aggregate['private_catalog_sha256'],
         'aggregate_sha256':file_sha(a.out/'AGGREGATE.json'),'status':'passed','support_replay':'passed'})
if __name__=='__main__':main()
