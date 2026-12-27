#!/usr/bin/env python3
"""Authored regression for two locally built IDEA executables. No corpus access.
Usage: smoke.py BASELINE_IDEA CANDIDATE_IDEA RESTORED_V7J_DIRECTORY
The graph input is copied, never opened in-place. Results are authored-only.
"""
import argparse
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
    lines=run.stdout.splitlines(); vals=[json.loads(line) for line in lines]
    assert len(vals)==len(requests)
    return run.stdout, vals


def checked_result(reply):
    assert reply['ok'] is True, reply.get('error')
    return reply['result']


def raw_span(text, span):
    raw=text.encode(); a,b=span['start_byte'],span['end_byte']
    assert 0<=a<b<=len(raw)
    assert raw[a:b].decode()==span['text']


def check_conditional(text, out):
    assert out['verified_answers']==[] and out['complete_answer_verified'] is False
    assert out['world_commitment'] is False and out['asserted_world_fact'] is False
    for a in out.get('legacy_selected_graph_witnesses', []):
        for span in a['answer_spans']: raw_span(text,span)
    for r in out.get('open_passage_references', []):
        assert not r['identity_confirmed'] and not r['antecedent_domain_closed']
        raw_span(text,r['mention'])
        for c in r['candidates']: raw_span(text,c['introduction'])
    if 'a13_conditional_execution' in out:
        q=out['a13_conditional_execution']
        assert q['complete_candidate_census'] is False and q['final_answer_verified'] is False
        assert q['world_commitment'] is False
        for row in out['a13_conditional_original_coordinates'].get('rows', []):
            assert row['conditional_not_answer'] is True
            for ans in row['original_coordinate_answers']:
                for span in ans['answer_spans']: raw_span(text,span)
            for cls in row['original_class_evidence']: raw_span(text,cls['original_class_span'])


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('baseline',type=Path);p.add_argument('candidate',type=Path);p.add_argument('graph',type=Path)
    a=p.parse_args(); baseline=a.baseline.resolve();candidate=a.candidate.resolve();graph=a.graph.resolve()
    cases=json.loads((Path(__file__).parent/'AUTHORED-CASES.json').read_text())
    legacy=[dict(op='a9-read-evidence',passage=t,question=q) for _,t,q in cases]
    current=[dict(op='a9-read-evidence-references',passage=t,question=q) for _,t,q in cases]
    before=files(graph); assert 'idea.grafeo' in before
    with tempfile.TemporaryDirectory(prefix='idea-a13-smoke-') as tmp:
        b,c=Path(tmp)/'baseline',Path(tmp)/'candidate';shutil.copytree(graph,b);shutil.copytree(graph,c)
        braw,br=rpc(baseline,b,legacy); craw,cr=rpc(candidate,c,legacy)
        assert braw==craw, 'Legacy JSONL outputs changed'
        assert all(r['ok'] for r in br) and len(br)==len(cases)
        _,new=rpc(candidate,c,current); result={}
        for (name,t,q),reply in zip(cases,new):
            out=checked_result(reply);check_conditional(t,out)
            result[name]={'legacy_status':out['legacy_selected_graph_status'],'status':out['status'],
                 'legacy_selected_graph_witnesses':len(out['legacy_selected_graph_witnesses']),
                 'retained_open_passage_references':len(out.get('open_passage_references',[])),
                 'conditional_a13_witnesses':out.get('a13_conditional_execution',{}).get('positive_witnesses_emitted',0)}
        definite=checked_result(new[1]);assert br[1]['result']['status']=='unsupported_passage'
        assert definite['legacy_selected_graph_witnesses'][0]['answer_spans'][0]['text']=='Néva'
        assert len(definite['open_passage_references'])==1
        assert definite['open_passage_references'][0]['mention']['text']=='the dog'
        for i in [2,4]: assert not checked_result(new[i])['legacy_selected_graph_witnesses']
        assert files(b)==before and files(c)==before and files(graph)==before
        print(json.dumps({'authored_only':True,'human_competence_certified':False,
             'legacy_rpc_byte_equal':len(cases),'unchanged_graph_files':len(before),'cases':result},ensure_ascii=False,indent=2))

if __name__=='__main__':main()
