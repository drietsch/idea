#!/usr/bin/env python3
"""Read-only final application smoke on the source-only authored probe list."""
import argparse,hashlib,json,pathlib,subprocess
P=pathlib.Path
ap=argparse.ArgumentParser()
ap.add_argument("engine")
ap.add_argument("db")
ap.add_argument("out")
args=ap.parse_args()
out=P(args.out);out.mkdir(parents=True,exist_ok=False)
db=P(args.db)
questions=json.loads((P(__file__).parent/"exposed-authored-probes.json").read_text())["questions"]
def sha_bytes(b):return hashlib.sha256(b).hexdigest()
def canon(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False)
def sha(v):return sha_bytes(canon(v).encode())
def physical():
    return {f.relative_to(db.parent).as_posix():sha_bytes(f.read_bytes()) for f in db.parent.rglob('*') if f.is_file() and not f.name.endswith('.lock')}
def audit():
    r=subprocess.run([args.engine,str(db),"snapshot-audit"],encoding="utf-8",capture_output=True,check=True)
    return json.loads(r.stdout)
def save(name,v):
    (out/name).write_text(json.dumps(v,ensure_ascii=False,indent=2,sort_keys=True)+'\n')
def exact_span(question,span):
    b=question.encode('utf-8')
    start,end=span['start_byte'],span['end_byte']
    assert 0<=start<end<=len(b)
    assert b[start:end].decode('utf-8')==span['surface']
before=audit();phys=physical()
save('before-audit.json',before);save('before-physical.json',phys)
requests=[{'op':'nat-count-question-syntax-propose','question':q} for q in questions]
# One persistent process, no corpus/labels/scene. Cold audit after process exit.
r=subprocess.run([args.engine,str(db),'serve'],input=''.join(canon(x)+'\n' for x in requests),
    encoding='utf-8',capture_output=True,check=True)
lines=r.stdout.splitlines();assert len(lines)==len(questions)
rows=[]
for i,(q,l) in enumerate(zip(questions,lines)):
    response=json.loads(l);assert response['ok'] is True,(q,response)
    v=response['result'];assert v['schema']=='idea-a9p-count-question-syntax-proposals-v1'
    assert v['source_sha256']==sha_bytes(q.encode('utf-8'))
    assert v['answer'] is None and v['numeric_value_assigned'] is False
    assert v['answer_token_parse'] is False and v['label_seen'] is False
    assert v['human_semantics_acquired'] is False and v['world_commitment'] is False
    assert v['selected_candidate'] is None and v['query_kind_supplied_not_grounded'] is True
    for t in v.get('exact_token_evidence',[]):exact_span(q,t['span'])
    assert v['candidate_count']==len(v['candidates'])
    for c in v['candidates']+v['competing_locative_candidates']:
        pr=c['projection'];co=c['construction']
        assert c['candidate_id']=='natq-'+sha(pr)
        assert c['construction_id']=='natq-scope-'+sha(co)==pr['construction_id']
        assert pr['source_sha256']==v['source_sha256']
        assert pr['scope_requires_attestation'] is True
        assert pr['whole_scope_independently_verified'] is False
        assert pr['joint_parse_verified'] is False
        assert pr['answer'] is None and pr['numeric_value_assigned'] is False
        for sp in pr['role_spans'].values():
            if sp is not None:exact_span(q,sp)
        for t in pr['lexical_evidence']:exact_span(q,t['span'])
        assert pr['membership_contract']=='clevr_literal_shape_color_v1'
        assert c['candidate_selected'] is False and c['world_commitment'] is False
    if v['status']=='syntax_candidates_require_attestation':
        assert len(v['candidates'])==1 and not v['competing_locative_candidates']
        assert v['candidates'][0]['scope']=='whole_scene'
    elif v['status']!='abstain_ambiguous_source_backed_syntax':
        assert not v['candidates'] and not v['competing_locative_candidates']
    save(f'proposal-{i:02}.json',v)
    rows.append({'question':q,'source_sha256':v['source_sha256'],'status':v['status'],'reason':v['reason'],
                 'candidate_count':v['candidate_count'],'token_issues':v.get('token_issues',[]),
                 'diagnostic':v.get('diagnostic',{}),'receipt_sha256':sha(v)})
after=audit();phys_after=physical()
save('after-audit.json',after);save('after-physical.json',phys_after)
assert before==after and phys==phys_after
summary={'scope':'authored development questions only, no source corpus/labels/scenes',
         'engine_sha256':sha_bytes(P(args.engine).read_bytes()),'question_count':len(rows),
         'conditional_unique_candidates':sum(x['status']=='syntax_candidates_require_attestation' for x in rows),
         'unresolved':sum(x['status']!='syntax_candidates_require_attestation' for x in rows),
         'graph_records':before['records'],'logical_sha256':before['logical_sha256'],
         'all_non_lock_files_unchanged':len(phys),'world_commitment':False,'rows':rows}
save('SUMMARY.json',summary)
print(canon({'question_count':summary['question_count'],'conditional_unique_candidates':summary['conditional_unique_candidates'],
             'unresolved':summary['unresolved'],'graph_records':summary['graph_records'],'all_non_lock_files_unchanged':len(phys),
             'reason_counts':{k:sum(x['reason']==k for x in rows) for k in sorted({x['reason'] for x in rows})}}))
