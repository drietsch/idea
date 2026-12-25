#!/usr/bin/env python3
"""Train-only isolated custodian. No label-derived selection or training.
Requires immutable source-only receipt. Candidate checker never opens vault."""
import argparse, collections, gzip, hashlib, json, os, pathlib, re
P=pathlib.Path
HERE=P(__file__).parent
ROOT=HERE.parent.parent
MODE='IDEA-A9J-NLVR-TRAIN-INTAKE-v1'
SOURCE=ROOT/'Phase40-preflight/train.json'
LICENSE=ROOT/'Phase40-preflight/LICENSE-source.md'
SOURCE_META=ROOT/'Phase40-preflight/SOURCE.md'
MODULE=ROOT/'Rust-Research/src/idea/a9_structured_scene.rs'
FALLBACK=ROOT/'Idea-app/A9J-EXPOSED-TRAIN-FALLBACK-PROTOCOL.md'
SOURCE_SHA='4232e234aa1a9765206c578e60b370230d9ec07517a2b0d8973acc0176c399e2'
SOURCE_BYTES=10_434_205
LICENSE_SHA='2cf54308df8230bd3e9f61c479416445c4775f26dd751906a29f0de170a95adf'
SOURCE_META_SHA='bc3fc9798052bff28a91c49bcd260fb14742dd546f6ad5720fd79eb8f6a53215'
MODULE_SHA='a082c69b628b462dd0da55dfaab68cdea6284fcf80a98579fcd4a817a11a4080'
EXPECTED_N=12410
CAP=36
SALT='IDEA-A9J-NLVR-TRAIN-INTAKE-v1|presentation-blind-sha-order|2026-12-25'
SOURCE_ID='cornell-nlvr-v1-train'
COLOR={'black':'Black','yellow':'Yellow','blue':'#0099ff'}
SHAPES={'circle','square','triangle'}
# Exact bounded lexical prefilter; no rewriting, inferred answer, label use,
# syntax proof or quantifier semantics. Independent raw regex spans retained.
DET=r'(?P<op>every|each|all|some|no)'
W=r'[ \t]+'
COL=r'black|yellow|blue'
SHP=r'circle|square|triangle'
BOX=re.compile(r'^[ \t]*'+DET+W+r'(?P<head>box|boxes)'+W+r'(?P<verb>contains|contain|has|have)'+W+r'(?P<article>a|an)'+W+r'(?:(?P<adj>'+COL+r')'+W+r')?(?P<scope>'+SHP+r')[ \t]*\.?[ \t]*$',re.IGNORECASE|re.ASCII)
OBJ=re.compile(r'^[ \t]*'+DET+W+r'(?:(?P<adj>'+COL+r')'+W+r')?(?P<head>circles?|squares?|triangles?)'+W+r'(?P<verb>is|are)'+W+r'(?P<scope>'+COL+r')[ \t]*\.?[ \t]*$',re.IGNORECASE|re.ASCII)
ID=re.compile(r'^[0-9]+-[0-3]$')

def fail(msg):raise ValueError(msg)
def require(ok,msg):
    if not ok:fail(msg)
def h(x):return hashlib.sha256(x.encode() if isinstance(x,str) else x).hexdigest()
def digest(p):
    d=hashlib.sha256()
    with P(p).open('rb') as f:
        for b in iter(lambda:f.read(1<<20),b''):d.update(b)
    return d.hexdigest()
def canon(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False)
def json_write(p,x):
    with P(p).open('x',encoding='utf-8') as f:json.dump(x,f,ensure_ascii=False,indent=2);f.write('\n')
def rows_write(p,rows):
    with P(p).open('x',encoding='utf-8') as f:
        for r in rows:f.write(canon(r)+'\n')
def rows_read(p):
    out={}
    with P(p).open(encoding='utf-8') as f:
        for line in f:
            r=json.loads(line);require(r['identifier'] not in out,'duplicate candidate ID');out[r['identifier']]=r
    return out
def norm(x):return {h(''.join(x.casefold().split())),h(''.join(c for c in x.casefold() if c.isalnum()))}

def lexical(text):
    if not isinstance(text,str) or not text.strip():return None,'empty_or_nonstring'
    if len(text.encode())>1024:return None,'raw_byte_budget'
    m=BOX.fullmatch(text);fam='box_contains'
    if m is None:m=OBJ.fullmatch(text);fam='object_attribute'
    if m is None:return None,'outside_exact_regex'
    words={k:v.lower() if v else None for k,v in m.groupdict().items()}
    # Explicit grammatical agreement, not semantic interpretation.
    if fam=='box_contains' and ((words['head']=='box')!=(words['verb'] in {'contains','has'})):
        return None,'subject_verb_agreement'
    if fam=='object_attribute' and (words['head'].endswith('s')!=(words['verb']=='are')):
        return None,'subject_verb_agreement'
    def span(k):
        a,b=m.span(k)
        return {'start_byte':len(text[:a].encode()),'end_byte':len(text[:b].encode()),'surface':text[a:b]}
    return {'family':fam,'words':words,'role_spans':{'operator':span('op'),'restrictor_head':span('head'),'predicate':span('verb'),'scope_head':span('scope')}},None

def scene_valid(scene):
    if not isinstance(scene,list) or len(scene)!=3 or any(not isinstance(b,list) or len(b)>8 for b in scene):return False
    if sum(map(len,scene))>64:return False
    for b in scene:
        for o in b:
            if not isinstance(o,dict) or set(o)!={'type','color','size','x_loc','y_loc'}:return False
            if o['type'] not in SHAPES or o['color'] not in COLOR.values() or type(o['size']) is not int or o['size'] not in {10,20,30}:return False
            if any(type(o[k]) is not int or not 0<=o[k]<=100-o['size'] for k in ('x_loc','y_loc')):return False
    return True

def choose(eligible):
    # Stable ID-only SHA order; first per presentation AND exact utterance.
    # No label or rater data available here. Do not retry replacements after
    # actual syntax/project errors.
    seen_groups=set();seen_text=set();selected=[];reasons={}
    for r in sorted(eligible,key=lambda x:(h(SALT+'|'+SOURCE_SHA+'|'+x['identifier']),x['identifier'])):
        if r['presentation_group'] in seen_groups:reason='presentation_group_already_selected'
        elif h(r['sentence']) in seen_text:reason='exact_sentence_already_selected'
        elif len(selected)>=CAP:reason='candidate_cap'
        else:
            reason='selected';selected.append(r);seen_groups.add(r['presentation_group']);seen_text.add(h(r['sentence']))
        reasons[r['identifier']]=reason
    return selected,reasons

def frozen(args):
    record=j=P(args.receipt)
    r=json.loads(record.read_text())
    require(r.get('mode')==MODE and r.get('intake_authorized') is True and r.get('durable_archive_library_file_id') and r.get('durable_archive_file_id'),'durable source-only freeze absent')
    require(digest(args.archive)==r.get('durable_archive_sha256'),'freeze archive mismatch')
    import zipfile
    with zipfile.ZipFile(args.archive) as z:
        raw=z.read('FREEZE-RECORD.json')
        require(h(raw)==r.get('freeze_record_sha256'),'embedded freeze record mismatch')
        f=json.loads(raw)
    require(f.get('mode')==MODE and f.get('source_sha256')==SOURCE_SHA and f.get('source_bytes')==SOURCE_BYTES,'wrong frozen source contract')
    paths={'intake_sha256':__file__,'test_sha256':HERE/'test_authored_intake.py','protocol_sha256':HERE/'PROTOCOL.md',
           'module_sha256':MODULE,'fallback_protocol_sha256':FALLBACK,'license_sha256':LICENSE,'source_meta_sha256':SOURCE_META}
    for key,p in paths.items():require(f.get(key)==digest(p),'freeze byte mismatch '+key)
    require(digest(LICENSE)==LICENSE_SHA and digest(SOURCE_META)==SOURCE_META_SHA and digest(MODULE)==MODULE_SHA,'source/grammar pin mismatch')
    require(SOURCE.resolve()==(ROOT.resolve()/'Phase40-preflight/train.json') and SOURCE.is_file() and not SOURCE.is_symlink(),'source path mismatch')
    require(SOURCE.stat().st_size==SOURCE_BYTES and digest(SOURCE)==SOURCE_SHA,'train source bytes mismatch')
    return f

def intake(args):
    f=frozen(args)
    eligible=[];registry=[];vault=[];all_ids=set();groups=set();text_hashes=set();id_hashes=set();reasons=collections.Counter()
    # Read only exact authorized train body after durable freeze. Label/evals
    # copied opaquely into a separate private vault; no values inspected,
    # normalized, selected upon, printed, or sent to candidate worker.
    with SOURCE.open(encoding='utf-8') as source:
        for line in source:
            x=json.loads(line);require(isinstance(x,dict),'train row must be object')
            require({'identifier','sentence','structured_rep','label','evals'}<=set(x),'missing train schema fields')
            i=x['identifier'];text=x['sentence'];scene=x['structured_rep']
            require(isinstance(i,str) and ID.fullmatch(i) is not None and i not in all_ids,'invalid/duplicate train ID')
            require(isinstance(text,str),'invalid train sentence field')
            all_ids.add(i);g=i.split('-',1)[0];groups.add(g)
            # All source endpoints logged; do not hash individual short labels
            # into candidate-visible data (which would leak the binary answer).
            text_hashes.update(norm(text));id_hashes.update({h(i),h('NLVR:'+i),h(g),h('NLVR:presentation:'+g),h(SOURCE_ID+':'+i)})
            vault.append({'identifier':i,'presentation_group':g,'label':x['label'],'evals':x['evals']})
            q,reason=lexical(text)
            if q is not None and not scene_valid(scene):q=None;reason='scene_schema_or_attribute_invalid'
            status='eligible_regex' if q is not None else reason
            reasons[status]+=1
            base={'identifier':i,'presentation_group':g,'row_id_sha256':h(i),'group_id_sha256':h(g),'source_sentence_sha256':h(text),
                  'eligibility':status,'selection':'not_eligible'}
            registry.append(base)
            if q is not None:
                eligible.append({'identifier':i,'presentation_group':g,'source':'nlvr_v1','source_id':SOURCE_ID,
                    'source_artifact_sha256':SOURCE_SHA,'source_license_sha256':LICENSE_SHA,'row_id_sha256':h(i),'group_id_sha256':h(g),
                    'sentence':text,'structured_rep':scene})
    require(len(registry)==EXPECTED_N and len(all_ids)==EXPECTED_N,'train row count mismatch')
    selected,selection=choose(eligible)
    for r in registry:
        if r['identifier'] in selection:r['selection']=selection[r['identifier']]
    # Separate private roots. The sanitized candidate package contains no gold,
    # annotation/rater values, label-derived digest or full source file.
    out=P(args.out);out.mkdir(mode=0o700,parents=False,exist_ok=False)
    (out/'custodian-vault').mkdir(mode=0o700);(out/'candidate-worker').mkdir(mode=0o700)
    vault_path=out/'custodian-vault/LABELS-private.jsonl';rows_write(vault_path,vault);os.chmod(vault_path,0o600)
    rows_write(out/'candidate-worker/INPUT.jsonl',selected);os.chmod(out/'candidate-worker/INPUT.jsonl',0o600)
    rows_write(out/'ALL-SOURCE-REGISTRY-private.jsonl',registry);os.chmod(out/'ALL-SOURCE-REGISTRY-private.jsonl',0o600)
    with gzip.open(out/'EXPOSURE.json.gz','wt') as z:json.dump({'source':'historical exposed NLVR train, new development intake only', 'text_sha256':sorted(text_hashes),'id_sha256':sorted(id_hashes)},z)
    summary={'mode':MODE,'source_rows':len(registry),'source_presentation_groups':len(groups),'eligibility_counts':dict(reasons),
             'regex_eligible_presentation_groups':len({r['presentation_group'] for r in eligible}),
             'selection_counts':dict(collections.Counter(selection.values())),
             'selected_rows':len(selected),'selected_presentation_groups':len({r['presentation_group'] for r in selected}),
             'cap':CAP,'label_values_inspected':False,'label_feedback_authorized':False,'previously_exposed_train_only':True,
             'candidate_input_sha256':digest(out/'candidate-worker/INPUT.jsonl'),'all_source_registry_sha256':digest(out/'ALL-SOURCE-REGISTRY-private.jsonl'),
             'exposure_sha256':digest(out/'EXPOSURE.json.gz')}
    json_write(out/'INTAKE-SUMMARY.json',summary)
    json_write(out/'custodian-vault/VAULT-RECEIPT.json',{'source_sha256':SOURCE_SHA,'rows':len(vault),'vault_sha256':digest(vault_path),'vault_bytes':vault_path.stat().st_size,
              'label_values_inspected':False,'label_feedback_authorized':False,'candidate_input_sha256':summary['candidate_input_sha256']})
    json_write(out/'candidate-worker/CANDIDATE-RECEIPT.json',{'mode':MODE,'source_sha256':SOURCE_SHA,'license_sha256':LICENSE_SHA,
                 'rows':len(selected),'input_sha256':summary['candidate_input_sha256'],'label_or_judgment_fields':False})
    print(json.dumps(summary,indent=2))

def attr(k,v):return {'kind':k,'value':v}
def expected_program(q):
    w=q['words']
    if q['family']=='box_contains':
        local=[attr('shape',w['scope'])]
        if w['adj']:local.append(attr('color',COLOR[w['adj']]))
        return {'kind':'box_contains','local_filter':local}
    restr=[attr('shape',w['head'].removesuffix('s') if w['head']!='circle' else w['head'])]
    if w['adj']:restr.append(attr('color',COLOR[w['adj']]))
    return {'kind':'object_attribute','restrictor':restr,'scope':attr('color',COLOR[w['scope']])}

def independent_membership(q,scene):
    # Direct independent set computation from exact source scene, never label.
    require(scene_valid(scene),'invalid scene')
    w=q['words'];objs={(i,j):o for i,box in enumerate(scene) for j,o in enumerate(box)}
    if q['family']=='box_contains':
        boxes=[f'box-{i}' for i in range(3)]
        matches={i for (i,j),o in objs.items() if o['type']==w['scope'] and (w['adj'] is None or o['color']==COLOR[w['adj']])}
        return {'universe':boxes,'restrictor':boxes,'scope':[f'box-{i}' for i in range(3) if i in matches],'complete_membership':True}
    if not 1<=len(objs)<=4:return None
    ids=lambda k:f'box-{k[0]}-object-{k[1]}'
    shape=w['head'].removesuffix('s')
    return {'universe':[ids(k) for k in objs],
            'restrictor':[ids(k) for k,o in objs.items() if o['type']==shape and (w['adj'] is None or o['color']==COLOR[w['adj']])],
            'scope':[ids(k) for k,o in objs.items() if o['color']==COLOR[w['scope']]],'complete_membership':True}

def scene_sha(scene):
    # Digest contract matches Rust serde Object field ordering; this is only
    # byte-binding, not the independent membership calculation above.
    ordered=[[{k:o[k] for k in ('type','color','size','x_loc','y_loc')} for o in b] for b in scene]
    return h(json.dumps(ordered,ensure_ascii=False,separators=(',',':')))

def verify_span(s,text):
    require(set(s)=={'start_byte','end_byte','surface'},'unexpected source span schema')
    a,b=s['start_byte'],s['end_byte'];data=text.encode()
    require(type(a) is int and type(b) is int and 0<=a<b<=len(data),'source span bounds')
    require(data[a:b].decode('utf-8',errors='strict')==s['surface'],'exact source span mismatch')

def check(row,result):
    text=row['sentence'];scene=row['structured_rep'];q,reason=lexical(text)
    require(q is not None and scene_valid(scene),'noneligible sanitized candidate')
    if not result.get('proposal_ok'):return 'proposal_engine_error',None
    p=result['proposal'];require(p.get('source_sha256')==h(text) and p.get('world_commitment') is False,'proposal source identity')
    cs=p.get('candidates');require(isinstance(cs,list),'missing candidate array')
    require(p.get('selected_candidate') is None and p.get('semantic_family_selected') is False and p.get('human_semantics_acquired') is False,'premature semantic selection')
    if len(cs)!=1:
        require(p.get('candidate_count',0)==len(cs),'candidate count mismatch')
        return ('no_syntax_candidate' if not cs else 'ambiguous_syntax_candidates'),None
    c=cs[0];require(p['status']=='syntactic_candidates_require_attestation' and p['candidate_count']==1,'unique syntax envelope')
    require(c['source_backed_syntax_only'] is True and c['candidate_selected'] is False and c['semantic_family'] is None and c['world_commitment'] is False,'candidate overclaim')
    pr=c['projection'];construction=c['construction']
    require(c['candidate_id']=='goc-'+h(canon(pr)) and c['construction_id']=='gop-'+h(canon(construction)) and pr['construction_id']==c['construction_id'],'candidate digest mismatch')
    require(pr['source_sha256']==h(text) and pr['local_membership_program']==expected_program(q),'raw regex/local program mismatch')
    require(pr['role_spans']==q['role_spans'],'raw role spans differ')
    require(construction['operator_lemma']==q['words']['op'] and construction['semantic_contract_supplied'] is False and construction['interpretation_exhaustive'] is False,'operator interpretation selected')
    require(pr['joint_parse_verified'] is False and pr['sense_resolved'] is False,'syntax receipt overclaim')
    for s in pr['role_spans'].values():verify_span(s,text)
    for x in pr['lexical_evidence']:verify_span(x['span'],text)
    if pr['terminal_punctuation'] is not None:verify_span(pr['terminal_punctuation']['span'],text)
    if not result.get('projection_ok'):return 'projection_engine_error',None
    x=result['projection'];require(x['source_sha256']==h(text) and x['scene_sha256']==scene_sha(scene),'projection source/scene mismatch')
    require(x['candidate_id']==c['candidate_id'] and x['construction_id']==c['construction_id'] and x['projection_sha256']==h(canon(pr)),'projection receipt binding mismatch')
    require(x['label_seen'] is False and x['target_operator_selected'] is False and x['independent_attestation_required'] is True and x['world_commitment'] is False,'projection overclaim')
    expected=independent_membership(q,scene)
    if expected is None:
        require(x['status']=='abstain_outside_complete_domain' and x['world'] is None,'outside domain not withheld')
        return 'outside_complete_domain',None
    require(x['status']=='conditional_complete_membership_requires_attestation' and x['independent_set_membership_replay'] is True,'membership receipt unsupported')
    require(x['world']==expected,'independent exact U/R/S mismatch')
    return 'independent_exact_membership',{'identifier':row['identifier'],'candidate_id':c['candidate_id'],'construction_id':c['construction_id'],
        'source_sha256':h(text),'scene_sha256':scene_sha(scene),'projection_receipt_sha256':h(canon(x)),
        'world_sha256':h(canon(expected)),'world':expected,'independent_membership_verified':True,
        'human_label_seen':False,'operator_semantics_acquired':False,'world_commitment':False}

def check_run(args):
    # Candidate worker package only; no vault path accepted by this command.
    candidates=rows_read(args.candidates);outputs=rows_read(args.outputs)
    require(set(candidates)==set(outputs),'candidate/output ID partition mismatch')
    r=json.loads(P(args.candidate_receipt).read_text());require(r['input_sha256']==digest(args.candidates) and r['rows']==len(candidates),'candidate receipt mismatch')
    counts=collections.Counter();receipts=[]
    for i,x in candidates.items():
        try:status,att=check(x,outputs[i])
        except (ValueError,TypeError,KeyError,AttributeError,IndexError,UnicodeDecodeError):status='independent_checker_rejected';att=None
        counts[status]+=1
        if att is not None:receipts.append(att)
    out=P(args.out);out.mkdir(mode=0o700,parents=False,exist_ok=False)
    rows_write(out/'MEMBERSHIP-ATTESTATIONS-private.jsonl',receipts)
    summary={'rows':len(candidates),'counts':dict(counts),'attestations':len(receipts),'candidate_sha256':digest(args.candidates),
             'outputs_sha256':digest(args.outputs),'attestation_sha256':digest(out/'MEMBERSHIP-ATTESTATIONS-private.jsonl'),
             'label_values_inspected':False,'human_operator_semantics_acquired':False,'development_only':True}
    json_write(out/'CHECK-SUMMARY.json',summary);print(json.dumps(summary,indent=2))

if __name__=='__main__':
    a=argparse.ArgumentParser(description=__doc__);subs=a.add_subparsers(dest='cmd',required=True)
    p=subs.add_parser('intake')
    for k in ('receipt','archive','out'):p.add_argument('--'+k,required=True)
    p=subs.add_parser('check')
    for k in ('candidates','candidate-receipt','outputs','out'):p.add_argument('--'+k,required=True)
    x=a.parse_args();{'intake':intake,'check':check_run}[x.cmd](x)
