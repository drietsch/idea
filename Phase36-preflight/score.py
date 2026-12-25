import json,pathlib
D=pathlib.Path(__file__).parent;l=json.load(open(D/'learn-report.json'));r=json.load(open(D/'test-report.json'));ind=json.load(open(D/'certificate-check.json'));ctx=r['context_queries'];g={
 'synthesized':len(l['programs'])==6 and l['evidence_counts']['all_training_worlds_verified']==6 and l['evidence_counts']['counterexample']+l['evidence_counts']['distinguishing_experiment']<=100,
 'heldout':r['worlds']==2048 and r['all_task_correct']==r['all_task_total']==12288,
 'reuse_proof':any('Call'in a and a['Call']=='house'for t in l['programs']['cabin']['terms']for a in t) and r['proof']['conditional_proof'] and ind['proof_checked'],
 'context':all(x['correct_sense_count'] and x['denotation_correct']==x['denotation_total']for x in ctx)and ctx[-1]['resolution']['status']=='abstain',
 'invariant_verification':r['new_world_invariant_violations']==0 and ind['proof_checked'] and ind['worlds']==r['worlds'] and l['memory_digest']==r['memory_digest']}
z={'gates':g,'passed':sum(g.values()),'tasks':r['tasks'],'context_queries':ctx,'programs':r['programs'],'proof':r['proof'],'evidence':l['evidence_counts'],'oracle_checks':l['oracle_checks'],'certificate':ind};(D/'score.json').write_text(json.dumps(z,indent=2));print(json.dumps(z,indent=2))
