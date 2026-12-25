#!/usr/bin/env python3
"""Authored reference learning fixture using actual persistent IDEA protocol.
Use a disposable copy of the exact prior graph, or an explicitly named new
canonical working version. No independent corpus/text or world identity.
"""
import argparse,copy,hashlib,json,pathlib,subprocess
p=argparse.ArgumentParser();p.add_argument('engine',type=pathlib.Path);p.add_argument('db',type=pathlib.Path);p.add_argument('report',type=pathlib.Path);p.add_argument('--already-observed',action='store_true');a=p.parse_args()
if a.report.exists():raise SystemExit('refusing to overwrite evidence')
DOC='a7i-reference-demo'
SENTENCES=['Néva helped Oril.','She helped him.','Néva arrived.']
ATTESTATIONS=[
 'In this authored demonstration, She does not refer to Oril.',
 'In this authored demonstration, She refers to the first Néva.',
 'In this authored demonstration, both occurrences of Néva refer to the same person.',
 'Deliberate contradictory test: She does not refer to the last Néva.',
 'Correction: She refers to the last Néva in this authored demonstration.',
 'Invalid cross-document candidate test.',
 'Invalid stale revision test.',
]
rows=[]
p=subprocess.Popen([str(a.engine.resolve()),str(a.db.resolve()),'serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def call(op,expect=True,**args):
 request=dict(op=op,**args);p.stdin.write(json.dumps(request,ensure_ascii=False)+'\n');p.stdin.flush();line=p.stdout.readline()
 if not line:raise RuntimeError('IDEA exited before reply')
 r=json.loads(line);rows.append({'request':request,'reply':r});assert r['ok']==expect,(op,r)
 return r.get('result',r)
def ref(op,**args):return call(op,id=DOC,**args)
def feedback(t,c,same,attestation,supersedes=None,expect=True):return call('role-reference-feedback',expect=expect,id=DOC,feedback={'target':t,'candidate':c,'same':same,'attestation':attestation,'supersedes':supersedes})
try:
 snap=ref('role-document-view') if a.already_observed else ref('role-document-observe',sentences=SENTENCES)['snapshot']
 assert snap['source']['text']=='\n'.join(SENTENCES) and snap['world_commitment'] is False
 mentions={ (m['sentence_index'],m['phrase']['surface']):m['id'] for m in snap['mentions']}
 assert len(mentions)==5 and len(snap['events'])==9
 first,oril,she,him,last=[mentions[x]for x in [(0,'Néva'),(0,'Oril'),(1,'She'),(1,'him'),(2,'Néva')]]
 before=ref('role-reference-status',target=she);assert before['status']=='unresolved_reference' and len(before['prior_mentions'])==2 and before['exhaustive'] is False
 q=ref('role-reference-next',target=she);assert q['status']=='ask_reference_confirmation' and q['candidate']['id']==oril
 # First exclusion still leaves an OPEN candidate set and no inferred referent.
 n=feedback(she,oril,False,ATTESTATIONS[0]);assert n['status']['status']=='unresolved_reference' and n['pair']['status']=='supported_distinct_reference'
 q=ref('role-reference-next',target=she);assert q['candidate']['id']==first
 yes=feedback(she,first,True,ATTESTATIONS[1]);assert yes['status']['status']=='supported_local_identity' and yes['pair']['status']=='supported_same_reference'
 ne=ref('role-reference-pair',target=she,candidate=oril);w=ne['witness'];assert ref('role-reference-verify',witness=w)['verified'] is True
 forged=copy.deepcopy(w);forged['steps'][0]['same']=not forged['steps'][0]['same'];assert ref('role-reference-verify',witness=forged)['verified'] is False
 # Same spelling remains insufficient until explicitly attested.
 assert ref('role-reference-pair',target=first,candidate=last)['status']=='unresolved_reference'
 feedback(first,last,True,ATTESTATIONS[2]);chain=ref('role-reference-pair',target=she,candidate=last);assert chain['status']=='supported_same_reference' and len(chain['witness']['steps'])==2
 assert ref('role-reference-verify',witness=chain['witness'])['verified'] is True
 bad=feedback(she,last,False,ATTESTATIONS[3]);assert bad['status']['status']=='conflicting_reference_evidence';assert bad['pair']['witness'] is None
 assert ref('role-reference-verify',witness=chain['witness'])['verified'] is False
 corrected=feedback(she,last,True,ATTESTATIONS[4],bad['observation']);assert corrected['status']['status']=='supported_local_identity' and corrected['status']['historical_observations']==5
 assert len(corrected['status']['active_observations'])==4 and len(corrected['status']['local_equivalence_class'])==3
 assert ref('role-reference-verify',witness=corrected['pair']['witness'])['verified'] is True
 old=call('explain',key=bad['observation']);assert old['record']['value']['feedback']['same'] is False
 feedback(she,'role-document:other:sentence:0:mention:0:2:0:2',True,ATTESTATIONS[5],expect=False)
 feedback(she,last,True,ATTESTATIONS[6],bad['observation'],expect=False)
 final=ref('role-reference-status',target=she);assert final==corrected['status'];assert ref('role-document-view')==snap
 assert all(r['reply'].get('result',{}).get('world_commitment',False) is False for r in rows)
finally:
 p.stdin.close();assert p.wait(timeout=30)==0
cold=json.loads(subprocess.check_output([str(a.engine.resolve()),str(a.db.resolve()),'role-reference-status',DOC,she],text=True));assert cold==final
result={'classification':'authored development integration; not independent English comprehension score','document':DOC,'sentences':SENTENCES,'attestations':ATTESTATIONS,'candidate_events':len(snap['events']),'local_mentions':len(mentions),'assertions_passed':True,'cold_persistence_exact':True,'actual_protocol_requests':len(rows),'final_status':final,'requests_and_replies':rows}
a.report.write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');print(json.dumps({k:result[k]for k in ('classification','candidate_events','local_mentions','assertions_passed','cold_persistence_exact','actual_protocol_requests')}))
