#!/usr/bin/env python3
"""Actual derived-form route/receipt checks on authored controls only."""
import argparse,copy,hashlib,json,pathlib,subprocess
P=pathlib.Path
ap=argparse.ArgumentParser()
ap.add_argument("engine")
ap.add_argument("db")
ap.add_argument("out")
args=ap.parse_args()
db=P(args.db);out=P(args.out);out.mkdir(parents=True,exist_ok=False)
surfaces=json.loads((P(__file__).parent/"exposed-authored-probes.json").read_text())["actual_surface_probes"]
def canon(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False)
def raw(b):return hashlib.sha256(b).hexdigest()
def sha(v):return raw(canon(v).encode())
def physical():return {f.relative_to(db.parent).as_posix():raw(f.read_bytes()) for f in db.parent.rglob('*') if f.is_file() and not f.name.endswith('.lock')}
def audit():
    r=subprocess.run([args.engine,str(db),"snapshot-audit"],encoding="utf-8",capture_output=True,check=True)
    return json.loads(r.stdout)
def save(name,v):
    (out/name).write_text(json.dumps(v,ensure_ascii=False,indent=2,sort_keys=True)+'\n')
def receipt(v,key,prefix):
    x=copy.deepcopy(v);got=x.pop(key)
    assert got==prefix+sha(x),(got,key)
def verify_candidate(c,surface):
    receipt(c,'candidate_id','morphq-')
    assert c['span']=={'start_byte':0,'end_byte':len(surface.encode()),'surface':surface}
    lemma=c['reading']['lemma'];assert c['reading']['upos']=='NOUN' and c['reading']['xpos']=='NNS'
    assert c['reading']['feats']=={'Number':'Plur'}
    assert c['source_attested_exact_form'] is False and c['sense_resolved'] is False
    assert c['human_semantics_acquired'] is False and c['world_commitment'] is False
    assert c['provenance_kind']=='derived_ewt_train_inflection_procedure'
    assert c['procedure_evidence'] and c['wordnet_noun_candidates']
    for r in c['procedure_evidence']:
        op=r['operation'];assert op['kind']=='bounded_suffix_edit'
        remove=op['remove_suffix'];append=op['append_suffix']
        assert lemma.endswith(remove) and lemma.endswith(r['guard_suffix']) and append
        stem=lemma[:-len(remove)] if remove else lemma
        assert stem+append==surface and surface.endswith(append)
        assert surface[:-len(append)]+remove==lemma
        assert max(len(remove),len(r['guard_suffix']))==r['structural_specificity']==c['structural_specificity']
        assert r['support']['distinct_training_lemmas']>=3 and r['support']['distinct_training_documents']>=3
        assert r['deterministic_support_application_replay_verified'] is True
        assert r['universal_inflection_proven'] is False
    for v in c['wordnet_noun_candidates']:
        assert v['part_of_speech']=='noun' and v['matched_lemma']==lemma
        assert v['sense_id'].startswith('n:') and v['sense_resolved'] is False and v['grounded'] is False
    w=c['wordnet_exception_veto_evidence']
    assert w['source_file']=='noun.exc' and w['veto_only'] is True
    assert w['positive_derivation_used'] is False and w['conflict'] is False
    for row in w['exact_records']:assert row['record_sha256']==sha(row['record'])
before=audit();phys=physical()
save('before-audit.json',before);save('before-physical.json',phys)
rows=[];admitted=[]
with (out/'engine-stderr.log').open('w',encoding='utf-8') as err:
    proc=subprocess.Popen([args.engine,str(db),'serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=err,
                          encoding='utf-8',bufsize=1)
    def rpc(op,ok=True,**kw):
        assert proc.stdin is not None and proc.stdout is not None
        proc.stdin.write(canon({'op':op,**kw})+'\n');proc.stdin.flush()
        line=proc.stdout.readline();assert line,(op,'no response')
        v=json.loads(line);assert v['ok'] is ok,(op,v)
        return v['result'] if ok else v['error']
    try:
        cat=rpc('a9q-morphology-catalog');save('catalog.json',cat)
        assert cat['status']=='learned_morphology_catalog'
        receipt(cat,'receipt_id','morphq-catalog-')
        cr=cat['catalog_receipt'];assert cr['source_split']=='train' and cr['classic_weights'] is False
        assert cr['reusable_rules']>0 and cr['admitted_rule_support_distinct_lemmas']>=3
        assert cr['source_support_application_replay_verified'] is True and cr['universal_inflection_proven'] is False
        held=cr['development_diagnostic']
        assert held['observed_dev_forms_used_for_rule_induction'] is False and held['rule_tuned_on_dev'] is False
        assert held['unique']==held['correct_unique']+held['wrong_unique']
        assert held['held_lemmas']==held['unique']+held['ambiguous']+held['unsupported']
        again=rpc('a9q-morphology-catalog');assert again==cat;save('catalog-repeat.json',again)
        for i,surface in enumerate(surfaces):
            p=rpc('a9q-morphology-propose',surface=surface);save(f'proposal-{i:02}.json',p)
            receipt(p,'receipt_id','morphq-receipt-')
            assert p['surface_sha256']==raw(surface.encode())
            assert p['source_attested_exact_form'] is False and p['human_semantics_acquired'] is False
            assert p['world_commitment'] is False and p['selected_candidate'] is None and p['classic_weights'] is False
            assert p['candidate_count']==len(p['candidates'])
            if 'catalog_receipt' in p:assert p['catalog_receipt']==cr
            yes=p['status']=='derived_noun_plural_candidate_requires_attestation'
            if yes:
                assert len(p['candidates'])==1
                verify_candidate(p['candidates'][0],surface)
                admitted.append((i,surface,p))
            if surface=='objects':
                assert p['status']=='abstain_competing_exact_lexical_reading' and not p['candidates']
                assert any(x['reading']['upos']=='VERB' for x in p['exact_ewt_evidence']['competing_nonplural_readings'])
            print(canon({'surface':surface,'status':p['status'],'reason':p['reason'],
                         'lemmas':[x['reading']['lemma'] for x in p['candidates']]}),flush=True)
            rows.append({'surface':surface,'status':p['status'],'reason':p['reason'],'candidate_count':p['candidate_count'],
                         'lemmas':[x['reading']['lemma'] for x in p['candidates']],'receipt_id':p['receipt_id']})
        # Verify every admitted derived receipt and one exact veto, no source
        # labels. The actual source graph is cold reopened by the stdio loop.
        selections=admitted+[(0,surfaces[0],json.loads((out/'proposal-00.json').read_text()))]
        for i,surface,p in selections:
            v=rpc('a9q-morphology-verify',surface=surface,receipt=p);save(f'verify-{i:02}.json',v)
            expected='verified_exact_derived_morphology_receipt' if p['status']=='derived_noun_plural_candidate_requires_attestation' else 'verified_exact_morphology_refusal'
            assert v['status']==expected and v['receipt_id']==p['receipt_id']
            assert v['deterministic_source_replay_verified'] is True and v['source_attested_exact_form'] is False
            bad=copy.deepcopy(p);bad['human_semantics_acquired']=True
            error=rpc('a9q-morphology-verify',ok=False,surface=surface,receipt=bad)
            assert 'exact A9q morphology receipt mismatch' in error
    finally:
        if proc.stdin is not None:proc.stdin.close()
        if proc.stdout is not None:proc.stdout.close()
        assert proc.wait()==0
after=audit();phys_after=physical();save('after-audit.json',after);save('after-physical.json',phys_after)
assert before==after and phys==phys_after
summ={'scope':'authored development forms only, no corpus/labels','engine_sha256':raw(P(args.engine).read_bytes()),
      'actual_probe_count':len(rows),'derived_unique_candidates':len(admitted),'verified_exact_derived_receipts':len(admitted),
      'verified_exact_refusal_receipts':1,'catalog_repeat_exact':True,'catalog':cr,'rows':rows,
      'graph_records':before['records'],'logical_sha256':before['logical_sha256'],'all_non_lock_files_unchanged':len(phys),
      'human_semantics_acquired':False,'world_commitment':False}
save('SUMMARY.json',summ)
print(canon({'actual_probe_count':len(rows),'derived_unique_candidates':len(admitted),'verified_exact_refusal_receipts':1,
             'graph_records':before['records'],'all_non_lock_files_unchanged':len(phys),
             'reason_counts':{k:sum(r['reason']==k for r in rows) for k in sorted({r['reason'] for r in rows})}}))
