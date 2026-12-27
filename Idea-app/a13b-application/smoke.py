#!/usr/bin/env python3
"""Authored, paired A13a/A13b raw-reader smoke (not human evaluation).
Usage: smoke.py A13A_IDEA A13B_IDEA RESTORED_V7J_DIRECTORY
"""
import argparse
import concurrent.futures
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile


def files(root):
    return {str(p.relative_to(root)): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(root.rglob('*')) if p.is_file() and not p.name.endswith('.lock')}


def rpc(binary, graph, requests):
    payload = ''.join(json.dumps(r, ensure_ascii=False)+'\n' for r in requests).encode()
    run = subprocess.run([str(binary), str(graph / 'idea.grafeo'), 'serve'],
                         input=payload, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                         timeout=900, check=True)
    results=[json.loads(line) for line in run.stdout.splitlines()]
    assert len(results)==len(requests)
    return run.stdout, results


def raw_span(text, span):
    raw=text.encode(); a,b=span['start_byte'],span['end_byte']
    assert 0<=a<b<=len(raw) and raw[a:b].decode()==span['text']


def checked_result(reply):
    assert reply['ok'] is True, reply.get('error')
    return reply['result']


def inspect_conditional(text, out):
    assert out['verified_answers']==[] and out['complete_answer_verified'] is False
    assert out['final_answer_verified'] is False and out['identity_confirmed'] is False
    assert out['world_commitment'] is False and out['asserted_world_fact'] is False
    mapped=out.get('a13b_conditional_original_coordinates',{}); rows=mapped.get('rows',[])
    hs=mapped.get('reference_hypotheses',[])
    for r in hs:
        assert r['conditional_not_answer'] is True and not r['identity_confirmed'] and not r['referent_census_exhaustive']
        for span in r['original_reference_grounds']:raw_span(text,span)
    for r in rows:
        assert r['conditional_not_answer'] is True
        for a in r['original_coordinate_answers']:
            for span in a['answer_spans']:raw_span(text,span)
        for c in r['original_class_evidence']:raw_span(text,c['original_class_span'])
    report=out.get('a13b_conditional_execution')
    if report is not None:
        assert report['complete_candidate_census'] is False and report['final_answer_verified'] is False
        assert report['identity_confirmed'] is False and report['world_commitment'] is False
    return {'status':out['status'],'mapped_reference_hypotheses':len(hs),'mapped_plan_rows':len(rows),
            'conditional_witness_count':sum(len(r['original_coordinate_answers']) for r in rows)}


def compare(cases,old_raw,new_legacy_raw,new_replies,before,graphs):
    assert old_raw==new_legacy_raw, 'Published A13a reader responses changed'
    old=[json.loads(line) for line in old_raw.splitlines()]
    assert len(old)==len(cases)==len(new_replies) and all(x['ok'] for x in old)
    result={}
    for (name,t,q),o,n in zip(cases,old,new_replies):
        result[name]={'a13a_status':checked_result(o)['status'],**inspect_conditional(t,checked_result(n))}
    emma=checked_result(new_replies[0]);assert checked_result(old[0])['status']=='unsupported_question'
    assert emma['status']=='conditional_a13b_witnesses'
    mp=emma['a13b_conditional_original_coordinates']
    assert mp['reference_hypotheses'][0]['original_reference_grounds'][0]['text']=='Emma'
    assert any(a['answer_spans'][0]['text']=='a book' for r in mp['rows'] for a in r['original_coordinate_answers'])
    for key in ['missing_name','missing_class','negation_scope','quoted_scope','unsupported_question']:
        assert result[key]['conditional_witness_count']==0
    assert result['missing_class']['mapped_reference_hypotheses']>=1
    for graph in graphs: assert files(graph)==before, f'Non-lock graph files changed: {graph.name}'
    return {'authored_only':True,'human_competence_certified':False,'a13a_rpc_byte_equal':len(cases),
            'unchanged_graph_files':len(before),'cases':result}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('baseline',type=Path);p.add_argument('candidate',type=Path);p.add_argument('graph',type=Path)
    a=p.parse_args(); baseline=a.baseline.resolve();candidate=a.candidate.resolve();graph=a.graph.resolve()
    cases=json.loads((Path(__file__).parent/'AUTHORED-CASES.json').read_text())
    legacy=[dict(op='a9-read-evidence-references',passage=t,question=q) for _,t,q in cases]
    current=[dict(op='a9-read-evidence-named-hypotheses',passage=t,question=q) for _,t,q in cases]
    before=files(graph); assert 'idea.grafeo' in before
    with tempfile.TemporaryDirectory(prefix='idea-a13b-smoke-') as tmp:
        b,c,n=[Path(tmp)/label for label in ('baseline','candidate-legacy','candidate-new')]
        for dest in [b,c,n]:shutil.copytree(graph,dest)
        with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
            jobs=[pool.submit(rpc,*args) for args in [(baseline,b,legacy),(candidate,c,legacy),(candidate,n,current)]]
            (old,_),(cur,_),(_,new)=[j.result() for j in jobs]
        print(json.dumps(compare(cases,old,cur,new,before,[graph,b,c,n]),ensure_ascii=False,indent=2))

if __name__=='__main__':main()
