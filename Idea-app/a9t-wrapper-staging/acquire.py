#!/usr/bin/env python3
"""Private TRAIN-only literal wrapper acquisition. No runtime corpus dependency."""
import argparse, collections, hashlib, json, os, pathlib, re
SOURCE='d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143'
LICENSE='b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7'
PREREG='98d19e197b75e62d7464021f27a07172f48b5344fdde8258579f3fe3e0acda8f'
def sha(x): return hashlib.sha256(x if isinstance(x,bytes) else x.encode()).hexdigest()
def canon(x): return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
def reject(reason): raise ValueError(reason)
def parse(raw,group):
    text=raw.decode('utf-8'); lines=text.splitlines()
    ids=[l[len('# sent_id = '):] for l in lines if l.startswith('# sent_id = ')]
    ts=[l[len('# text = '):] for l in lines if l.startswith('# text = ')]
    if len(ids)!=1 or not ids[0] or len(ts)!=1 or not ts[0] or not group: reject('missing_exact_source_metadata')
    rows={}; wrappers={}; rawrows={}; seen_ids=set()
    for l in lines:
        if l.startswith('#'): continue
        c=l.split('\t')
        if len(c)!=10 or c[0] in seen_ids: reject('malformed_or_duplicate_row')
        seen_ids.add(c[0]); rawrows[c[0]]=l
        if '.' in c[0]: reject('empty_node_present')
        if re.fullmatch(r'[1-9]\d*-[1-9]\d*',c[0]):
            a,b=map(int,c[0].split('-'))
            if a>=b or a in wrappers: reject('malformed_mwt_range')
            wrappers[a]=(b,c)
        elif re.fullmatch(r'[1-9]\d*',c[0]): rows[int(c[0])]=c
        else: reject('invalid_basic_id')
    n=len(rows)
    if n==0 or sorted(rows)!=list(range(1,n+1)): reject('nonconsecutive_basic_ids')
    hd={}
    for i,c in rows.items():
        if any(not c[j] or c[j]=='_' for j in (1,2,3,4,7)) or not re.fullmatch(r'0|[1-9]\d*',c[6]): reject('invalid_typed_basic_row')
        h=int(c[6]); hd[i]=h
        if h>n or h==i or ((h==0)!=(c[7]=='root')): reject('invalid_head_relation')
    if sum(h==0 for h in hd.values())!=1: reject('root_count')
    for i in rows:
        visited=set()
        while i:
            if i in visited: reject('basic_cycle')
            visited.add(i); i=hd[i]
    occupied=set()
    for a,(b,c) in sorted(wrappers.items()):
        rr=set(range(a,b+1))
        if b>n or occupied&rr: reject('overlapping_or_invalid_mwt')
        occupied |= rr
    tree_sha=sha(canon([sha(rawrows[str(i)]) for i in range(1,n+1)]))
    source=ts[0].encode(); pos=0; prev_no=False; out=[]; i=1
    while i<=n:
        if i in wrappers: b,c=wrappers[i]; kind='wrapper'
        else: b=i; c=rows[i]; kind='plain'
        j=pos
        while j<len(source):
            try:
                # Decode at a scalar boundary; byte stepping only through one scalar.
                first=source[j:].decode('utf-8')[0]
            except UnicodeDecodeError: reject('raw_boundary_invalid')
            if not first.isspace(): break
            j+=len(first.encode())
        if prev_no and j!=pos: reject('spaceafter_no_mismatch')
        form=c[1]; rawform=form.encode(); k=j+len(rawform)
        if not rawform or source[j:k]!=rawform: reject('raw_parent_not_exact')
        comps=[dict(zip(('form','lemma','upos','xpos','feats'),rows[x][1:6])) for x in range(i,b+1)]
        if len(form)<=32 and (kind=='plain' or 2<=len(comps)<=4) and sum(len(x['form'].encode()) for x in comps)<=128:
            if ''.join(x['form'] for x in comps)==form:
                ranges=[]; offset=0
                for item in comps:
                    end=offset+len(item['form'].encode());ranges.append({'start':offset,'end':end});offset=end
                alignment={'kind':'exact_partition','ranges':ranges}
            else: alignment={'kind':'virtual_replace_whole'}
            v={'kind':kind,'surface':form,'components':comps,'alignment':alignment}
            w={'group':sha(canon([SOURCE,group])),'sentence_id_sha256':sha(ids[0]),'sentence_sha256':sha(source),'block_sha256':sha(raw),'parent_row_sha256':sha(rawrows[c[0]]),'span':{'start':j,'end':k},'component_rows':[sha(rawrows[str(x)]) for x in range(i,b+1)],'component_ids':list(range(i,b+1)),'complete_tree_sha256':tree_sha}
            w['id']=sha(canon(w));out.append((v,w))
        else:
            out.append((None,{'kind':kind,'reason':'literal_domain_bound'}))
        pos=k; prev_no='SpaceAfter=No' in c[9].split('|'); i=b+1
    if source[pos:].decode().strip(): reject('raw_unconsumed_nonwhitespace')
    return ids[0],out,len(wrappers)
def write_private(path,obj):
    fd=os.open(path,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
    with os.fdopen(fd,'wb') as f:f.write(canon(obj)+b'\n')
def run(train,license,outdir):
    b=train.read_bytes()
    assert sha(b)==SOURCE and sha(license.read_bytes())==LICENSE and sha(pathlib.Path(__file__).with_name('PREREGISTRATION.md').read_bytes())==PREREG
    group=None; seen=set(); exclusions=[]; reason=collections.Counter(); counts=collections.Counter(); plain=[]; variants={}; wrappers_surfaces=set()
    def add(v,w):
        vid=sha(canon(v)); v['id']=vid
        if vid not in variants:variants[vid]={**v,'witnesses':{}}
        variants[vid]['witnesses'][w['id']]=w
    for block in b.split(b'\n\n'):
        if not block.strip():continue
        counts['blocks_total']+=1
        for line in block.splitlines():
            if line.startswith(b'# newdoc id = '):group=line[len(b'# newdoc id = '):].decode()
        try:
            sid,rows,nmw=parse(block,group)
            if sid in seen:reject('duplicate_sentence_id')
            seen.add(sid);counts['eligible_blocks']+=1;counts['eligible_wrapper_rows_before_bounds']+=nmw
            for v,w in rows:
                if v is None:
                    counts['bounded_out_'+w['kind']]+=1;continue
                if v['kind']=='wrapper':
                    wrappers_surfaces.add(v['surface']);add(v,w);counts['wrapper_observations']+=1
                else:plain.append((v,w))
        except (ValueError,UnicodeDecodeError) as e:
            key=str(e) if isinstance(e,ValueError) and not isinstance(e,UnicodeDecodeError) else 'invalid_utf8'
            reason[key]+=1;exclusions.append({'block_sha256':sha(block),'reason':key})
    for v,w in plain:
        if v['surface'] in wrappers_surfaces:add(v,w);counts['plain_competitor_observations']+=1
    for v in variants.values():
        v['witnesses']=sorted(v['witnesses'].values(),key=lambda x:x['id'])
        v['reusable']=len({w['group'] for w in v['witnesses']})>=2
        counts['variants_'+v['kind']]+=1;counts['reusable_'+v['kind']]+=v['reusable'];counts['alignment_'+v['alignment']['kind']]+=1
        if v['kind']=='wrapper':counts['wrapper_alignment_'+v['alignment']['kind']]+=1
    variants=sorted(variants.values(),key=lambda x:x['id']); bysurface=collections.Counter(v['surface'] for v in variants)
    counts['surface_count']=len(bysurface);counts['surface_multivariant']=sum(n>1 for n in bysurface.values());counts['surface_over_proposal_cap']=sum(n>16 for n in bysurface.values());counts['max_surface_variants']=max(bysurface.values(),default=0)
    payload={'schema':'idea-a9t-wrapper-catalog-v1','source_sha256':SOURCE,'license_sha256':LICENSE,'prereg_sha256':PREREG,'variants':variants}
    outdir.mkdir(parents=True,mode=0o700,exist_ok=False)
    f=outdir/'PRIVATE-WRAPPERS.json';write_private(f,payload);write_private(outdir/'PRIVATE-EXCLUSIONS.json',exclusions)
    aggregate={'schema':'idea-a9t-wrapper-acquisition-aggregate-v1','counts':dict(counts),'excluded_reason_counts':dict(reason),'payload_sha256':sha(f.read_bytes()),'source_sha256':SOURCE,'license_sha256':LICENSE,'prereg_sha256':PREREG,'scanner_sha256':sha(pathlib.Path(__file__).read_bytes()),'semantic_claim':False,'generalization_claim':False,'virtual_alignment_claim':False}
    write_private(outdir/'AGGREGATE.json',aggregate);print(json.dumps(aggregate,sort_keys=True))
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('train',type=pathlib.Path);p.add_argument('license',type=pathlib.Path);p.add_argument('output',type=pathlib.Path);a=p.parse_args();run(a.train,a.license,a.output)
