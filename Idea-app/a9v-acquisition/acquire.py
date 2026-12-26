#!/usr/bin/env python3
"""A9v complete local contextual stars, private feasibility inventory only."""
import argparse,collections,hashlib,importlib.util,json,os,pathlib,re,sys
HERE=pathlib.Path(__file__).resolve().parent
S=importlib.util.spec_from_file_location('a9t_star',HERE.parent/'a9t-star-staging/acquire.py')
a=importlib.util.module_from_spec(S);sys.modules[S.name]=a;S.loader.exec_module(a)
w,r,q=a.w,a.r,a.q
BASE=43352
BASE_WITNESSES=46558
SCHEMA='idea-a9v-local-complete-star-feasibility-v1'
def require(x,msg):
    if not x:raise ValueError(msg)
def context_payload(raw,group):
    sid,variants,nmw=w.parse(raw,group)
    if not nmw:return None,'no_wrapper'
    rows={}; physical=[]; covered=set()
    text=next(x[len(b'# text = '):] for x in raw.splitlines() if x.startswith(b'# text = '))
    for b in raw.splitlines():
        if b.startswith(b'#'):continue
        row=b.decode().split('\t'); k=row[0]
        if '-' in k:
            x,y=map(int,k.split('-'));ids=list(range(x,y+1));physical.append(ids);covered.update(ids)
        elif re.fullmatch(r'[1-9][0-9]*',k):
            tid,form,lemma,upos,xpos,fs,head,rel,_,_=row
            require(upos in q.UPOS and q.REL.fullmatch(rel) is not None,'typed_row_invalid')
            t=q.Token(int(tid),form,lemma,upos,xpos,q.feats_parse(fs),int(head),rel,w.sha(b))
            rows[t.id]=t
            if t.id not in covered:physical.append([t.id])
    require(len(physical)==len(variants),'physical_parent_count')
    ctx={}; owners={}
    for ids,(v,z) in zip(physical,variants):
        if v is None:
            for tid in ids:ctx[tid]=None
            continue
        require(ids==z['component_ids'],'physical_parent_ids')
        for i,tid in enumerate(ids):
            ctx[tid]=a.plain if v['kind']=='plain' else {'kind':'wrapper','variant_id':w.sha(w.canon(v)),'ordinal':i,'arity':len(v['components']),'virtual_component':v['alignment']['kind']!='exact_partition'}
            owner={k:z[k] for k in ('id','span','parent_row_sha256','complete_tree_sha256')}
            owner['alignment']=v['alignment']['kind']
            if v['alignment']['kind']=='exact_partition':
                rr=v['alignment']['ranges'][i]; owner['component_span']=[z['span']['start']+rr['start'],z['span']['start']+rr['end']]
                require(text[slice(*owner['component_span'])]==rows[tid].form.encode(),'exact_component_bytes')
            else:owner['component_span']=None
            owners[tid]=owner
    require(set(ctx)==set(rows),'physical_owner_missing')
    return {'rows':rows,'contexts':ctx,'owners':owners,'source_length':len(text),'source':{'group':w.sha(w.canon([w.SOURCE,group])),'sentence_id_sha256':w.sha(sid),'source_text_sha256':w.sha(text),'block_sha256':w.sha(raw),'complete_tree_sha256':w.sha(w.canon([rows[i].row_sha for i in sorted(rows)]))}},'eligible'
def neighbors(d,ids):
    rows=d['rows']
    return set(ids)|{rows[i].head for i in ids if rows[i].head}|{x.id for x in rows.values() if x.head in ids}
def partition(f,z):
    groups={}
    def add(tok,role):
        c=tok['context']
        if c==a.plain:return
        g=groups.setdefault(tok['owner']['id'],{'variant_id':c['variant_id'],'arity':c['arity'],'alignment':tok['owner']['alignment'],'roles':[]})
        require((g['variant_id'],g['arity'],g['alignment'])==(c['variant_id'],c['arity'],tok['owner']['alignment']),'owner_conflicting_descriptor')
        g['roles'].append({**role,'context':c})
    mapped=set(z['original_mapping'])
    for i,star in enumerate(z['complete_star_receipts']):
        t=star['center']; add(t,{'kind':'vertex','center':i,'shape':t['shape']})
        h=star['governor']
        if h and h['id'] not in mapped:
            add(h,{'kind':'incoming','center':i,'relation':t['relation'],'endpoint_shape':h['shape'],'child_before_head':t['id']<h['id'],'adjacent':abs(t['id']-h['id'])==1})
        for c in star['all_basic_children']:
            if c['id'] not in mapped:
                add(c,{'kind':'outbound','center':i,'relation':c['relation'],'endpoint_shape':c['shape'],'child_before_head':c['id']<t['id'],'adjacent':abs(t['id']-c['id'])==1})
    for g in groups.values():g['roles'].sort(key=w.canon)
    return sorted(groups.values(),key=w.canon)
def project(d,ids,mode):
    if any(d['contexts'][i] is None for i in neighbors(d,ids)):return None
    v=a.project(d,ids,mode)
    if v is None:return None
    old,f,z=v;a.verify(d,old,f,z)
    legacy_wid=w.sha(w.canon(z))
    f={**f,'owner_partition':partition(f,z)}
    fid=w.sha(w.canon(f));z={**z,'fragment_sha256':fid}
    wid=w.sha(w.canon(z))
    return fid,f,wid,z,old,legacy_wid
def collect(data,legacy,expected=(12544,540)):
    counts=collections.Counter();reason=collections.Counter();projection_counts=collections.Counter();groups=set();catalog={};seen=set();group=None;sids=set();ledger=[];legacy_seen=set();legacy_parent=collections.defaultdict(set)
    legacy_pairs={(body,wid) for body,e in legacy.items() for wid in e['witnesses']}
    for block in data.split(b'\n\n'):
        if not block.strip():continue
        counts['blocks']+=1
        for line in block.splitlines():
            if line.startswith(b'# newdoc id = '):group=line[len(b'# newdoc id = '):].decode();groups.add(group)
        rec={'block_sha256':w.sha(block),'projections':[]}
        try:d,status=context_payload(block,group)
        except (ValueError,UnicodeDecodeError) as e:
            status=str(e) if not isinstance(e,UnicodeDecodeError) else 'utf8';d=None
        reason[status]+=1;rec['status']=status
        if d is None:ledger.append(rec);continue
        require(d['source']['sentence_id_sha256'] not in sids,'duplicate_eligible_sentence');sids.add(d['source']['sentence_id_sha256'])
        rows=d['rows']; counts['eligible_tokens']+=len(rows)
        rec['complete_tree_sha256']=d['source']['complete_tree_sha256']
        rec['source_bytes']=d['source_length'];rec['basic_tokens']=len(rows)
        counts['long_source_blocks']+=len(rows)>16 or d['source_length']>1024
        projs=[(t.id,) if t.head==0 else tuple(sorted((t.id,t.head))) for t in rows.values()]
        for ids in projs:
            for mode in ('literal','abstract'):
                p={'source_ids':list(ids),'mode':mode};rec['projections'].append(p)
                n=neighbors(d,ids)
                if any(d['contexts'][i] is None for i in n):status='unsupported_touched'
                elif all(d['contexts'][i]==a.plain for i in n):status='plain_only'
                else:
                    v=project(d,ids,mode)
                    if v is None:status='no_abstract_slot'
                    else:
                        fid,f,wid,z,old,owid=v;status='projected'
                        p.update(body_sha256=fid,witness_sha256=wid,legacy_body_sha256=old,legacy_witness_sha256=owid)
                        entry=catalog.setdefault(fid,{'fragment':f,'witnesses':{}})
                        require(entry['fragment']==f,'hash_collision')
                        require(wid not in seen,'duplicate_witness')
                        seen.add(wid);entry['witnesses'][wid]=z
                        if (old,owid) in legacy_pairs:legacy_seen.add((old,owid));legacy_parent[old].add(fid)
                        if len(rows)>16 or d['source_length']>1024:counts['long_source_witnesses']+=1
                p['status']=status;projection_counts[status]+=1
        ledger.append(rec)
    counts['documents']=len(groups);require((counts['blocks'],counts['documents'])==expected,'denominator_mismatch')
    require(legacy_seen==legacy_pairs,'legacy_witness_missing')
    counts['legacy_witnesses_verified']=len(legacy_seen)
    counts['legacy_bodies_split']=sum(len(s)>1 for s in legacy_parent.values())
    counts['new_bodies_without_prior_legacy_witness']=len(set(catalog)-set().union(*legacy_parent.values()))
    result={}
    for fid,x in catalog.items():
        f=x['fragment']; ws=x['witnesses']; s=a.support(f,list(ws.values()))
        result[fid]={**f,'support':s,'witness_sha256':sorted(ws),'witnesses':ws}
        counts['catalog_bodies']+=1; counts['witnesses']+=len(ws);counts['reusable_bodies']+=s['reusable'];counts['reusable_witnesses']+=len(ws)*s['reusable']
    counts['base_catalog_bodies']=BASE
    counts['combined_body_count']=counts['catalog_bodies']+BASE
    counts['body_excess']=max(0,counts['combined_body_count']-50000)
    counts['base_catalog_witnesses']=BASE_WITNESSES
    counts['combined_witness_count']=counts['witnesses']+BASE_WITNESSES
    counts['witness_excess']=max(0,counts['combined_witness_count']-100000)
    return result,ledger,dict(counts),dict(reason),dict(projection_counts)
def main():
    p=argparse.ArgumentParser();p.add_argument('train',type=pathlib.Path);p.add_argument('license',type=pathlib.Path);p.add_argument('legacy',type=pathlib.Path);p.add_argument('output',type=pathlib.Path);a0=p.parse_args()
    b=a0.train.read_bytes();require(w.sha(b)==w.SOURCE and w.sha(a0.license.read_bytes())==w.LICENSE,'source_pin')
    old=a0.legacy.read_bytes();require(w.sha(old)=='63d732723729057de9bf1202a28aec00c4144673e99b5561cab5ca79ca61bd21','legacy_pin')
    result,ledger,counts,reason,proj=collect(b,json.loads(old)['entries'])
    a0.output.mkdir(mode=0o700,parents=True,exist_ok=False)
    payload={'schema':SCHEMA,'source_sha256':w.SOURCE,'license_sha256':w.LICENSE,'scanner_sha256':w.sha(pathlib.Path(__file__).read_bytes()),'prereg_sha256':w.sha((HERE/'PREREGISTRATION.md').read_bytes()),'entries':result,'diagnostic_only':True}
    out=a0.output/'PRIVATE-FEASIBILITY-INVENTORY.json';w.write_private(out,payload)
    ld=a0.output/'PRIVATE-DENOMINATOR.json';w.write_private(ld,ledger)
    aggregate={'schema':SCHEMA,'counts':counts,'exclusion_reasons':reason,'projection_statuses':proj,'private_sha256':w.sha(out.read_bytes()),'private_denominator_sha256':w.sha(ld.read_bytes()),'source_sha256':w.SOURCE,'license_sha256':w.LICENSE,'scanner_sha256':payload['scanner_sha256'],'prereg_sha256':payload['prereg_sha256'],'body_cap_pass':counts['combined_body_count']<=50000,'witness_cap_pass':counts['combined_witness_count']<=100000,'runtime_authorized':False,'semantic_claim':False}
    w.write_private(a0.output/'AGGREGATE.json',aggregate);print(json.dumps(aggregate,sort_keys=True))
if __name__=='__main__':main()
