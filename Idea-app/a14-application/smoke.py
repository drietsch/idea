#!/usr/bin/env python3
"""Authored native A14 CLI and strict transport tests, no corpus or external action.
Usage: smoke.py IDEA_BINARY RESTORED_V7J_DIRECTORY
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


def execute(binary, db, *args, want_ok=True, stdin=None):
    r=subprocess.run([str(binary),str(db),*map(str,args)],input=stdin,stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=300)
    if want_ok:
        assert r.returncode==0,r.stderr.decode(errors='replace')
        return json.loads(r.stdout)
    assert r.returncode!=0 and not r.stdout, (r.returncode,r.stdout[:100],r.stderr[:300])
    return r.stderr.decode(errors='replace')


def request(case):
    return {'schema':'idea-a14-dialogue-intent-request-v1','prefix':[{'actor':a,'text':t} for a,t in case['prefix']],'target':case['target']}


def inspect(case, r):
    assert r['final_intent_verified'] is False and r['external_action'] is False and r['world_commitment'] is False and r['writes']==0
    # Resource refusal uses a compact envelope and may omit the human-census field;
    # it explicitly withholds complete scaffold census and may never assert it.
    if r['status']=='unknown_resource_limit':
        assert r.get('complete_human_semantic_census') in (False,None) and r['candidate_census_complete_in_scaffold'] is False
    else: assert r['complete_human_semantic_census'] is False
    assert r['observations_persisted'] is False
    turns=case['prefix']+[['user',case['target']]]
    assert len(r['turn_census'])==len(turns)
    for i,((actor,text),turn) in enumerate(zip(turns,r['turn_census'])):
        b=text.encode(); assert turn['turn']==i and turn['actor']==actor and turn['byte_count']==len(b)
        assert turn['text_sha256']==hashlib.sha256(b).hexdigest()
        for token in turn.get('tokens',[]):
            assert token['turn']==i and token['actor']==actor
            a,z=token['start_byte'],token['end_byte'];assert 0<=a<z<=len(b) and b[a:z].decode()==token['text']
    cs=r['candidates']; ex=case['expected']
    if ex in ('true','false'):
        want=ex=='true';assert len(cs)==1 and r['status']=='conditional_intent_candidates'; intent=cs[0]['intent']
        assert intent['conditional_constraints_satisfied'] is want and intent['plan_reference']['exhaustive'] is False
        assert intent['constraint_evaluations'][0]['comparison']['finite_receipt']['answer'] is want
        assert r['referent_scope_open'] is True and not r['candidate_census_complete_in_scaffold']
    elif ex=='revision_two':
        assert len(cs)==2
        olds=set()
        for c in cs:
            v=c['intent']['revision_verification'];rev=c['intent']['revision'];assert v['typed_path_substitution_verified'] is True and v['other_paths_preserved'] is True and v['old_record_retained'] is True
            assert rev['target_identity_open'] is True;olds.add(rev['old_constraint'])
        assert len(olds)==2 and r['referent_scope_open'] is True
    elif ex=='open_four':
        combos={(c['intent']['target_plan'],c['intent']['constraint']['boundary']['id']) for c in cs}
        assert len(cs)==len(combos)==4 and r['referent_scope_open'] is True
        assert all(c['intent']['plan_reference']['identity_confirmed'] is False and c['intent']['date_reference']['referent_identity_confirmed'] is False for c in cs)
    elif ex=='open_zero':
        assert cs==[] and r['referent_scope_open'] is True and r['status']=='abstain_unsupported_or_unresolved_current'
    elif ex=='incomplete_open':
        assert len(cs)>=1 and r['context_complete'] is False and r['referent_scope_open'] is True and r['candidate_census_complete_in_scaffold'] is False
        assert any(t['status']=='historical_symbolic_check_not_executed' for t in r['turn_census'])
    elif ex=='resource':
        assert cs==[] and r['status']=='unknown_resource_limit' and r['candidate_census_complete_in_scaffold'] is False
    else:
        assert ex=='abstain' and cs==[] and r['status']=='abstain_unsupported_or_unresolved_current'
    return {'status':r['status'],'candidates':len(cs),'context_complete':r['context_complete'],'referent_scope_open':r['referent_scope_open'],'proof_cells':r.get('proof_cells',0)}


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('idea',type=Path);p.add_argument('graph',type=Path)
    args=p.parse_args();binary=args.idea.resolve();seed=args.graph.resolve();seed_before=files(seed)
    cases=json.loads((Path(__file__).parent/'AUTHORED-CASES.json').read_text());result={}
    with tempfile.TemporaryDirectory(prefix='idea-a14-smoke-') as name:
        root=Path(name);fresh=root/'fresh';fresh.mkdir();db=fresh/'idea.grafeo';execute(binary,db,'init');fresh_before=files(fresh)
        copied=root/'restored';shutil.copytree(seed,copied);public_db=copied/'idea.grafeo'
        control=root/'control';control.mkdir()
        first_req=first_receipt=None
        for case in cases:
            q=root/(case['id']+'.json');q.write_text(json.dumps(request(case),ensure_ascii=False)+'\n')
            r=execute(binary,db,'dialogue-intent-propose',q);result[case['id']]=inspect(case,r)
            receipt=root/(case['id']+'.receipt.json');receipt.write_text(json.dumps(r,ensure_ascii=False)+'\n');v=execute(binary,db,'dialogue-intent-verify',q,receipt)
            assert v['conditional_replay_verified'] is True and v['final_intent_verified'] is False and v['writes']==0
            if first_req is None:first_req,first_receipt=q,receipt
        g=execute(binary,public_db,'dialogue-intent-propose',first_req);inspect(cases[0],g)
        pr=root/'public.receipt.json';pr.write_text(json.dumps(g,ensure_ascii=False)+'\n');assert execute(binary,public_db,'dialogue-intent-verify',first_req,pr)['conditional_replay_verified'] is True
        stale=execute(binary,db,'dialogue-intent-verify',first_req,pr,want_ok=False)
        tamper=json.loads(first_receipt.read_text());tamper['candidates'][0]['intent']['conditional_constraints_satisfied']=False
        tp=root/'tamper.json';tp.write_text(json.dumps(tamper));execute(binary,db,'dialogue-intent-verify',first_req,tp,want_ok=False)
        bad=[('duplicate',b'{"schema":"idea-a14-dialogue-intent-request-v1","prefix":[{"actor":"user","actor":"assistant","text":"hi"}],"target":"Check that date."}'),('trailing',first_req.read_bytes()+b'{}'),('oversize',b' '*32769),('unknown-field',json.dumps({**request(cases[0]),'gold':{}}).encode())]
        for label,content in bad:
            q=root/(label+'.json');q.write_bytes(content);execute(binary,db,'dialogue-intent-propose',q,want_ok=False)
        receipt=root/'oversize-receipt.json';receipt.write_bytes(b' '*(2*1024*1024+1));execute(binary,db,'dialogue-intent-verify',first_req,receipt,want_ok=False)
        execute(binary,db,'dialogue-intent-propose',root,want_ok=False)
        execute(binary,db,'dialogue-intent-propose',first_req,'extra',want_ok=False)
        execute(binary,db,'dialogue-intent-verify',first_req,want_ok=False)
        assert files(fresh)==fresh_before and files(copied)==seed_before and files(seed)==seed_before
        # Generic service refusal is checked on a separate fresh disposable graph.
        control_db=control/'idea.grafeo';execute(binary,control_db,'init');cb=files(control)
        res=execute(binary,control_db,'serve',stdin=b'{"op":"dialogue-intent-propose","request":{}}\n');assert res['ok'] is False
        assert files(control)==cb
        print(json.dumps({'authored_only':True,'human_competence_certified':False,'authored_cases':result,'replays_verified':len(cases),'restored_graph_propose_replay_verified':True,'restored_graph_files_unchanged':len(seed_before),'fresh_graph_files_unchanged':len(fresh_before),'transport_and_replay_negative_controls':10,'generic_writable_service_refused':True},ensure_ascii=False,indent=2))

if __name__=='__main__':main()
