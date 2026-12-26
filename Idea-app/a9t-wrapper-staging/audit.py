#!/usr/bin/env python3
"""Independent original TRAIN witness auditor; no runtime source access."""
import argparse,hashlib,json,pathlib,re,collections
H=lambda x: hashlib.sha256(x if isinstance(x,bytes) else x.encode('utf8')).hexdigest()
C=lambda x: json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode('utf8')
SOURCE='d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143'
LICENSE='b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7'
PAYLOAD='9925aaa57006323d845f2a01382eab496590bead480d3e988f546581defd8eeb'
class Excluded(Exception):pass
def guard(b,reason):
    if not b:raise Excluded(reason)
def collect(text,rows):
    """Use scalar-space cursor, require each physical token at exact cursor."""
    charcursor=0;last=None
    for c in rows:
        start=charcursor
        while charcursor<len(text) and text[charcursor].isspace():charcursor+=1
        if last is not None and 'SpaceAfter=No' in last[9].split('|'):guard(start==charcursor,'spaceafter_no_mismatch')
        begin=charcursor;charcursor+=len(c[1]);guard(c[1] and text[begin:charcursor]==c[1],'raw_parent_not_exact')
        yield c,(len(text[:begin].encode()),len(text[:charcursor].encode()))
        last=c
    guard(not text[charcursor:].strip(),'raw_unconsumed_nonwhitespace')
def verify(train,lic,payload,exclusion):
    b=train.read_bytes();assert H(b)==SOURCE and H(lic.read_bytes())==LICENSE and H(payload.read_bytes())==PAYLOAD
    cat=json.loads(payload.read_bytes()); excluded=json.loads(exclusion.read_bytes());assert len(excluded)==len({x['block_sha256'] for x in excluded})
    expected_excluded={x['block_sha256']:x['reason'] for x in excluded};actual_excluded={};group=None;seen=set();found=collections.defaultdict(dict);observed_plain=[];wrapper_surfaces=set();counts=collections.Counter()
    for block in filter(lambda x:x.strip(),b.split(b'\n\n')):
        counts['blocks']+=1
        block_hash=H(block)
        lines=block.decode().splitlines();group_lines=[x.split(' = ',1)[1] for x in lines if x.startswith('# newdoc id = ')]
        if group_lines:group=group_lines[-1]
        meta=lambda prefix:[x[len(prefix):] for x in lines if x.startswith(prefix)]
        sid=meta('# sent_id = ');ts=meta('# text = ')
        try:
            guard(group and len(sid)==len(ts)==1 and sid[0] and ts[0],'missing_exact_source_metadata');text=ts[0]
            rows=[l.split('\t') for l in lines if not l.startswith('#')];guard(all(len(x)==10 for x in rows) and len({x[0] for x in rows})==len(rows),'malformed_or_duplicate_row');guard(not any('.' in x[0] for x in rows),'empty_node_present')
            basics={int(x[0]):x for x in rows if re.fullmatch(r'[1-9]\d*',x[0])};multi={int(x[0].split('-')[0]):x for x in rows if re.fullmatch(r'[1-9]\d*-[1-9]\d*',x[0])}
            guard(len(basics)+len(multi)==len(rows),'invalid_basic_id');guard(basics and set(basics)==set(range(1,len(basics)+1)),'nonconsecutive_basic_ids')
            roots=[];heads={}
            for i,c in basics.items():
                guard(all(c[j] not in ('','_') for j in (1,2,3,4,7)) and re.fullmatch(r'0|[1-9]\d*',c[6]),'invalid_typed_basic_row')
                h=int(c[6]);guard(h in basics.keys()|{0} and h!=i and ((h==0)==(c[7]=='root')),'invalid_head_relation');heads[i]=h
                if h==0:roots.append(i)
            guard(len(roots)==1,'root_count')
            # Independently certify graph connectivity by growing from root,
            # unlike acquisition's parent-path cycle walk.
            reachable=set(roots)
            while True:
                next_=reachable|{i for i,h in heads.items() if h in reachable}
                if next_==reachable:break
                reachable=next_
            guard(len(reachable)==len(basics),'basic_cycle')
            skip_ids=set();physical=[];physical_ids={}
            for a,c in sorted(multi.items()):
                z=int(c[0].split('-')[1]);guard(a<z,'malformed_mwt_range');rr=set(range(a,z+1));guard(rr<=basics.keys() and not rr&skip_ids,'overlapping_or_invalid_mwt');skip_ids|=rr;physical_ids[c[0]]=list(range(a,z+1))
            for i in sorted(basics):
                if i in multi:physical.append(multi[i])
                if i not in skip_ids:physical.append(basics[i]);physical_ids[str(i)]=[i]
            source_rows=[];tree_hash=H(C([H('\t'.join(basics[i])) for i in sorted(basics)]))
            for c,(start,end) in collect(text,physical):
                ids=physical_ids[c[0]];kind='wrapper' if '-' in c[0] else 'plain';components=[dict(zip(('form','lemma','upos','xpos','feats'),basics[i][1:6])) for i in ids]
                if len(c[1])>32 or (kind=='wrapper' and not 2<=len(ids)<=4) or sum(len(x['form'].encode()) for x in components)>128:continue
                if ''.join(x['form'] for x in components)==c[1]:
                    # Prefix lengths derive identical ranges without mutable offset.
                    sizes=[len(x['form'].encode()) for x in components]
                    alignment={'kind':'exact_partition','ranges':[{'start':sum(sizes[:k]),'end':sum(sizes[:k+1])} for k in range(len(sizes))]}
                else:alignment={'kind':'virtual_replace_whole'}
                v={'kind':kind,'surface':c[1],'components':components,'alignment':alignment}
                vid=H(C(v));w={'group':H(C([SOURCE,group])),'sentence_id_sha256':H(sid[0]),'sentence_sha256':H(text),'block_sha256':block_hash,'parent_row_sha256':H('\t'.join(c)),'span':{'start':start,'end':end},'component_rows':[H('\t'.join(basics[i])) for i in ids],'component_ids':ids,'complete_tree_sha256':tree_hash};w['id']=H(C(w));source_rows.append((vid,v,w))
            guard(sid[0] not in seen,'duplicate_sentence_id');seen.add(sid[0]);counts['eligible']+=1
            for vid,v,w in source_rows:
                if v['kind']=='plain':observed_plain.append((vid,v,w))
                else:found[vid][w['id']]=w;wrapper_surfaces.add(v['surface']);counts['wrapper_rows']+=1
        except Excluded as e:actual_excluded[block_hash]=str(e)
    assert expected_excluded==actual_excluded,'exclusion inventory differs'
    for vid,v,w in observed_plain:
        if v['surface'] in wrapper_surfaces:found[vid][w['id']]=w;counts['plain_rows']+=1
    variants=cat['variants'];assert set(found)=={v['id'] for v in variants},'catalog variant omission or extra'
    assert len(variants)==len(found)
    for v in variants:
        vid=H(C({k:x for k,x in v.items() if k not in ('id','witnesses','reusable')}));assert v['id']==vid
        assert v['witnesses']==sorted(found[vid].values(),key=lambda x:x['id']),'exact witness set mismatch'
        assert v['reusable']==(len({x['group'] for x in v['witnesses']})>=2)
    print(json.dumps({'status':'independent_train_full_witness_inventory_exact','blocks':counts['blocks'],'eligible':counts['eligible'],'excluded':len(excluded),'wrapper_rows':counts['wrapper_rows'],'plain_rows':counts['plain_rows'],'variants':len(variants),'source_sha256':SOURCE,'catalog_sha256':PAYLOAD,'human_semantics_acquired':False},sort_keys=True))
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('train',type=pathlib.Path);p.add_argument('license',type=pathlib.Path);p.add_argument('payload',type=pathlib.Path);p.add_argument('exclusion',type=pathlib.Path);a=p.parse_args();verify(a.train,a.license,a.payload,a.exclusion)
