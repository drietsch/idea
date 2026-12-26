#!/usr/bin/env python3
"""Prior-exposed TRAIN only, private exact contextual complete star acquisition."""
import argparse,collections,hashlib,importlib.util,json,os,pathlib,re,sys
HERE=pathlib.Path(__file__).resolve().parent
def load(name,path):
    spec=importlib.util.spec_from_file_location(name,path); m=importlib.util.module_from_spec(spec);sys.modules[name]=m;spec.loader.exec_module(m);return m
w=load('wrapper_scan',HERE.parent/'a9t-wrapper-staging/acquire.py')
r=load('old_fragment_scan',HERE.parent/'a9r-fragment-source-staging/scan.py')
q=r.q
SCHEMA='idea-a9t-typed-star-catalog-v1'
plain={'kind':'plain'}
def require(x,msg):
    if not x:raise ValueError(msg)
def context_payload(raw,group):
    sid,variants,nmw=w.parse(raw,group)
    if not nmw:return None,'no_wrapper'
    rows={}
    text=next(x[len(b'# text = '):] for x in raw.splitlines() if x.startswith(b'# text = '))
    if len(text)>1024:return None,'source_bytes'
    for b in raw.splitlines():
        if b.startswith(b'#'):continue
        row=b.decode().split('\t')
        if re.fullmatch(r'[1-9][0-9]*',row[0]):
            tid,form,lemma,upos,xpos,fs,head,rel,_,_=row
            require(upos in q.UPOS and q.REL.fullmatch(rel) is not None,'typed_row_invalid')
            t=q.Token(int(tid),form,lemma,upos,xpos,q.feats_parse(fs),int(head),rel,w.sha(b))
            rows[t.id]=t
    if len(rows)>16:return None,'basic_token_cap'
    ctx={}; owners={}
    for v,z in variants:
        if v is None:return None,'bounded_component'
        for i,tid in enumerate(z['component_ids']):
            ctx[tid]=plain if v['kind']=='plain' else {'kind':'wrapper','variant_id':w.sha(w.canon(v)),'ordinal':i,'arity':len(v['components']),'virtual_component':v['alignment']['kind']!='exact_partition'}
            owner={k:z[k] for k in ('id','span','parent_row_sha256','complete_tree_sha256')}
            owner['alignment']=v['alignment']['kind']
            if v['alignment']['kind']=='exact_partition':
                rr=v['alignment']['ranges'][i]; owner['component_span']=[z['span']['start']+rr['start'],z['span']['start']+rr['end']]
                require(text[slice(*owner['component_span'])]==rows[tid].form.encode(),'exact_component_bytes')
            else:owner['component_span']=None
            owners[tid]=owner
    require(set(ctx)==set(rows),'physical_owner_missing')
    return {'rows':rows,'contexts':ctx,'owners':owners,'source':{'group':w.sha(w.canon([w.SOURCE,group])),'sentence_id_sha256':w.sha(sid),'source_text_sha256':w.sha(text),'block_sha256':w.sha(raw),'complete_tree_sha256':w.sha(w.canon([rows[i].row_sha for i in sorted(rows)]))}},'eligible'
def project(d,ids,mode):
    rows=d['rows']; C=d['contexts']; own=d['owners']; local={j:i for i,j in enumerate(ids)}
    vs=[]; es=[]; ins=[]; outs=[]; contexts=[]; slots={}; evidence=[]
    for i,tid in enumerate(ids):
        t=rows[tid]; children=[u for u in rows.values() if u.head==tid]; h=rows.get(t.head)
        p=r.protected(t) or C[tid]!=plain
        use_slot=mode=='abstract' and not p
        lex={'slot':i} if use_slot else {'lemma_sha256':w.sha(t.lemma)}
        if use_slot:slots[str(i)]=w.sha(t.lemma)
        ic=None
        if t.head in local:
            inc={'state':'consumed','head_vertex':local[t.head],'relation':t.rel}
            es.append({'child':i,'head':local[t.head],'relation':t.rel})
        elif t.head==0:inc={'state':'root','relation':'root'}
        else:inc={'state':'open',**r.boundary(t,h)};ic=C[t.head]
        pairs=sorted([({'state':'open',**r.boundary(c,t,True)},C[c.id]) for c in children if c.id not in local],key=w.canon)
        pp=[x for x,c in pairs]; pc=[c for x,c in pairs]
        vs.append({'vertex':i,'shape':r.shape(t),'lexical':lex,'protected':p,'incoming':inc,'outbound_open':pp,'outbound_state':'open' if pp else 'closed_complete_basic_star'})
        contexts.append(C[tid]);ins.append(ic);outs.append(pc)
        def tok(x):
            return {'id':x.id,'row_sha256':x.row_sha,'shape':r.shape(x),'lemma_sha256':w.sha(x.lemma),'form_sha256':w.sha(x.form),'head':x.head,'relation':x.rel,'context':C[x.id],'owner':own[x.id]}
        evidence.append({'center':tok(t),'governor':tok(h) if h else None,'all_basic_children':[tok(c) for c in children]})
    if mode=='abstract' and not slots:return None
    if all(c==plain for c in contexts) and all(c is None or c==plain for c in ins) and all(c==plain for cc in outs for c in cc):return None
    b={'kind':'root_singleton' if len(ids)==1 else 'edge','vertices':vs,'edges':sorted(es,key=lambda e:e['child']),'order_pairs':[] if len(ids)==1 else [{'before':0,'after':1,'adjacent':ids[1]==ids[0]+1}], 'abstraction':mode,'scope':'unresolved','semantic_claim':False,'complete_basic_stars_only':True}
    fragment={'body':b,'contexts':contexts,'incoming_contexts':ins,'outbound_contexts':outs}
    fid=w.sha(w.canon(fragment)); witness={'fragment_sha256':fid,**d['source'],'original_mapping':list(ids),'slot_lemma_sha256':slots,'complete_star_receipts':evidence}
    return fid,fragment,witness
def verify(d,fid,f,z):
    # Independent witness replay from complete basic IDs; geometry checked by parser.
    require(w.sha(w.canon(f))==fid and z['fragment_sha256']==fid,'body_id')
    ids=z['original_mapping']; rows=d['rows']; C=d['contexts']; b=f['body']; ix={j:i for i,j in enumerate(ids)}
    expected_edges=[]
    for i,tid in enumerate(ids):
        row=rows[tid]; v=b['vertices'][i]; s=z['complete_star_receipts'][i]
        require(s['center']['id']==tid and s['center']['row_sha256']==row.row_sha and v['shape']==r.shape(row) and f['contexts'][i]==C[tid],'center')
        children=[u for u in rows.values() if u.head==tid]
        require([c['id'] for c in s['all_basic_children']]==[c.id for c in children],'incomplete_source_star')
        require((s['governor']['id'] if s['governor'] else 0)==row.head,'governor')
        if row.head in ix:
            require(v['incoming']=={'state':'consumed','head_vertex':ix[row.head],'relation':row.rel},'consumed'); expected_edges.append({'child':i,'head':ix[row.head],'relation':row.rel})
        elif row.head:
            head=rows[row.head];require(v['incoming']=={'state':'open','relation':row.rel,'endpoint_shape':r.shape(head),'child_before_head':tid<row.head,'adjacent':abs(row.head-tid)==1} and f['incoming_contexts'][i]==C[row.head],'open_incoming')
        else:require(v['incoming']=={'state':'root','relation':'root'},'root')
        exp=collections.Counter(w.canon([{'state':'open','relation':c.rel,'endpoint_shape':r.shape(c),'child_before_head':c.id<tid,'adjacent':abs(c.id-tid)==1},C[c.id]]) for c in children if c.id not in ix)
        got=collections.Counter(w.canon([x,c]) for x,c in zip(v['outbound_open'],f['outbound_contexts'][i]))
        require(exp==got and v['outbound_state']==('open' if exp else 'closed_complete_basic_star'),'complete_outgoing')
    require(expected_edges==b['edges'] and len(expected_edges)==len(ids)-1,'explicit_edges')
def support(f, witnesses):
    adapted=[{'document_sha256':z['group'],'slot_lemma_sha256':z['slot_lemma_sha256']} for z in witnesses]
    a=r.support_fast(adapted,f['body']);require(a==r.replay_support(adapted,f['body']),'support_disagreement');return a
def collect(data):
    counts=collections.Counter();reason=collections.Counter(); groups=set(); catalog={}; seen=set(); group=None; sids=set()
    for block in data.split(b'\n\n'):
        if not block.strip():continue
        counts['blocks']+=1
        for line in block.splitlines():
            if line.startswith(b'# newdoc id = '):group=line[len(b'# newdoc id = '):].decode();groups.add(group)
        try:d,status=context_payload(block,group)
        except (ValueError,UnicodeDecodeError) as e:
            reason[str(e) if not isinstance(e,UnicodeDecodeError) else 'utf8']+=1;continue
        reason[status]+=1
        if d is None:continue
        require(d['source']['sentence_id_sha256'] not in sids,'duplicate_eligible_sentence');sids.add(d['source']['sentence_id_sha256'])
        rows=d['rows']; counts['eligible_tokens']+=len(rows)
        projs=[(t.id,) if t.head==0 else tuple(sorted((t.id,t.head))) for t in rows.values()]
        for ids in projs:
            for mode in ('literal','abstract'):
                v=project(d,ids,mode)
                if v is None:continue
                fid,f,z=v;verify(d,fid,f,z);wid=w.sha(w.canon(z))
                if wid in seen:continue
                seen.add(wid);entry=catalog.setdefault(fid,{'fragment':f,'witnesses':{}})
                require(entry['fragment']==f,'hash_collision');entry['witnesses'][wid]=z
                require(len(catalog)<=50000 and len(seen)<=100000,'caps_no_partial')
    counts['documents']=len(groups);require(counts['blocks']==12544 and counts['documents']==540,'denominator_mismatch')
    result={}
    for fid,x in catalog.items():
        f=x['fragment']; ws=x['witnesses']; s=support(f,list(ws.values()))
        result[fid]={**f,'support':s,'witness_sha256':sorted(ws),'witnesses':ws}
        counts['catalog_bodies']+=1; counts['witnesses']+=len(ws);counts['reusable_bodies']+=s['reusable'];counts['reusable_witnesses']+=len(ws)*s['reusable']
    return result,dict(counts),dict(reason)
def main():
    p=argparse.ArgumentParser();p.add_argument('train',type=pathlib.Path);p.add_argument('license',type=pathlib.Path);p.add_argument('output',type=pathlib.Path);a=p.parse_args()
    b=a.train.read_bytes();require(w.sha(b)==w.SOURCE and w.sha(a.license.read_bytes())==w.LICENSE,'source_pin')
    result,counts,reason=collect(b)
    a.output.mkdir(mode=0o700,parents=True,exist_ok=False)
    payload={'schema':SCHEMA,'source_sha256':w.SOURCE,'license_sha256':w.LICENSE,'scanner_sha256':w.sha(pathlib.Path(__file__).read_bytes()),'prereg_sha256':w.sha((HERE/'PREREGISTRATION.md').read_bytes()),'wrapper_scanner_sha256':w.sha(pathlib.Path(w.__file__).read_bytes()),'entries':result}
    out=a.output/'PRIVATE-STARS.json';w.write_private(out,payload)
    aggregate={'schema':SCHEMA,'counts':counts,'exclusion_reasons':reason,'private_sha256':w.sha(out.read_bytes()),'source_sha256':w.SOURCE,'license_sha256':w.LICENSE,'scanner_sha256':payload['scanner_sha256'],'prereg_sha256':payload['prereg_sha256'],'wrapper_scanner_sha256':payload['wrapper_scanner_sha256'],'semantic_claim':False}
    w.write_private(a.output/'AGGREGATE.json',aggregate);print(json.dumps(aggregate,sort_keys=True))
if __name__=='__main__':main()
