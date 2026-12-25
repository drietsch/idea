#!/usr/bin/env python3
"""Cold-verify public v7h: inherited v7g checks plus read-only A9h/i checks."""
import argparse,hashlib,json,pathlib,subprocess,time

SOURCE='c4356b0f944c73846f1f2ecc20f47b937a708fc2'
LOGICAL='1aefcc740211fd7489ae0f8279f6055a538ef0234465ef5efe91fcd9dbba8181'
PROFILES=[('a9h-opaque-a','forall_restrictor_implies_scope',3,[False,True,None]),('a9h-opaque-b','exists_restrictor_and_scope',4,[True,False,None]),('a9h-opaque-c','no_intersection',3,[False,True,None]),('a9h-opaque-d','exists_restrictor_and_not_scope',3,[True,False,None])]
WORLDS=[
 {'universe':['a','b'],'restrictor':['a','b'],'scope':['a'],'complete_membership':True},
 {'universe':['a','b'],'restrictor':[],'scope':['a'],'complete_membership':True},
 {'universe':['a','b'],'restrictor':['a'],'scope':['a'],'complete_membership':False}
]
def check(cond,msg):
    if not cond:raise ValueError(msg)
def digest(p):
    h=hashlib.sha256()
    with pathlib.Path(p).open('rb') as f:
        for b in iter(lambda:f.read(1024*1024),b''):h.update(b)
    return h.hexdigest()
def canonical_sha(v):
    return hashlib.sha256(json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()).hexdigest()
def inventory(data,m):
    expected={f['path']:f for f in m['files']}
    actual={p.relative_to(data).as_posix():p for p in data.rglob('*') if p.is_file()}
    extras=set(actual)-set(expected)
    check(extras.issubset({'idea.grafeo.idea.lock'}),'unexpected physical file on cold graph')
    found={}
    for name,spec in expected.items():
        p=actual.get(name);check(p is not None and not p.is_symlink() and p.stat().st_size==spec['bytes'],'cold graph file missing or size changed: '+name)
        sha=digest(p);check(sha==spec['sha256'],'cold graph file hash changed: '+name);found[name]=sha
    return found
class Api:
    def __init__(self,b,db):self.p=subprocess.Popen([str(b),str(db),'serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,bufsize=1)
    def __call__(self,op,**args):
        self.p.stdin.write(json.dumps({'op':op,**args},ensure_ascii=False)+'\n');self.p.stdin.flush();r=json.loads(self.p.stdout.readline());check(r['ok'],f'{op}: {r.get("error")}');return r['result']
    def close(self):self.p.stdin.close();check(self.p.wait(timeout=120)==0,'protocol nonzero exit')
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('manifest',type=pathlib.Path);p.add_argument('data',type=pathlib.Path);p.add_argument('idea',type=pathlib.Path);p.add_argument('--v7g-verifier',type=pathlib.Path,required=True);p.add_argument('--v7f-verifier',type=pathlib.Path,required=True);p.add_argument('--private-smoke-receipts',type=pathlib.Path,help='optional authored smoke output; do not publish as part of graph release');a=p.parse_args()
    m=json.loads(a.manifest.read_text());db=a.data/'idea.grafeo';b=a.idea.absolute();t=time.monotonic();tests=[];trace=[]
    check(m['name']=='v7h-public' and m['base_source_commit']==SOURCE and m['logical_main_graph']=={'records':2293,'sha256':LOGICAL},'not expected v7h manifest')
    before=inventory(a.data,m)
    old=json.loads(subprocess.run(['python3',str(a.v7g_verifier),str(a.manifest),str(a.data),str(b),'--v7f-verifier',str(a.v7f_verifier)],capture_output=True,text=True,check=True,timeout=1200).stdout)
    check(old['status']=='passed' and old['check_count']==23,'inherited v7g application functionality changed');tests.extend(old['checks'])
    api=Api(b,db)
    try:
        for id,family,n,answers in PROFILES:
            x=api('quantifier-status',id=id);trace.append({'op':'quantifier-status','id':id,'result':x})
            check(x['status']=='active' and x['survivor_count']==1 and x['surviving_programs']==[family] and x['event_count']==n and x['independent_acquisition_replay'] is True,'cold acquired policy mismatch')
            check(all(x[k] is False for k in ('human_semantics_acquired','raw_english_mapping_acquired','world_commitment')),'unearned language/world commitment')
            tests.append(f'{id}: unique active operational program, independent acquisition replay')
            for i,(w,answer) in enumerate(zip(WORLDS,answers)):
                x=api('quantifier-apply',id=id,world=w)
                check(x['answer'] is answer and x['world_commitment'] is False and x['human_semantics_acquired'] is False and x['raw_english_mapping_acquired'] is False,'cold conditional prediction mismatch')
                check(x['status']==('abstain_incomplete_membership' if answer is None else 'conditional_operational_prediction'),'unsupported membership not withheld')
                check(x['independent_acquisition_replay'] is True,'acquisition replay absent')
                z=api('quantifier-verify',id=id,world=w,receipt=x)
                check(z['verified'] is True and z['answer'] is answer and z['world_commitment'] is False,'cold typed receipt mismatch')
                trace.append({'op':'quantifier-apply/verify','id':id,'world':w,'apply':x,'verify':z})
                tests.append(f'{id}: conditional operational world {i+1}, independently replayed exact receipt')
        # Exact publicly authored development fixture from A9i source test.
        block='  Néva helped a dog.  \n';passage=block+'\n'+'z'*(16384+1)+'.\n\n'+block
        q='Who helped a dog?';x=api('a9-read-evidence-windows',passage=passage,question=q)
        check(x['status']=='local_evidence_candidates' and x['withheld_block_count']==1 and x['scheduled_local_calls']==2 and x['local_evidence_candidate_count']==2,'long document local evidence candidate inventory')
        check(x['verified_answers']==[] and all(x[k] is False for k in ('globally_verified','complete_answer_verified','cross_window_identity_resolved','raw_text_persisted','world_commitment')),'long document claimed global answer/identity')
        rows=x['local_evidence_candidates'];check(len(rows)==2 and rows[0]['window_id']!=rows[1]['window_id'] and rows[0]['local_entity_key']==rows[1]['local_entity_key'],'identical local IDs collapsed across windows')
        raw=passage.encode();spans=[]
        for r in rows:
            check(r['globally_verified'] is False and r['complete_answer_verified'] is False,'local candidate represented as global answer')
            for s in r['answer_spans']:
                start,end=s['start_byte'],s['end_byte'];check(raw[start:end].decode()==s['text']=='Néva','original UTF-8 evidence span mismatch');spans.append((start,end))
        check(len(spans)==2 and spans[0][1]<spans[1][0],'repeated evidence spans overlap')
        check(all(w['local_receipt']['schema']=='idea-a9-evidence-reader-v1' and w['local_receipt_sha256']==canonical_sha(w['local_receipt']) for w in x['windows']),'window receipt digest mismatch')
        trace.append({'op':'a9-read-evidence-windows','passage':passage,'question':q,'result':x});tests.append('long-document exact UTF-8 local spans, separate windows/receipts, one oversized block withheld, no global conclusion')
        q='Who helped Néva?';x=api('a9-read-evidence-windows',passage=passage,question=q)
        check(x['local_evidence_candidates']==[] and all(w['unresolved'] is True for w in x['windows']) and x['globally_verified'] is False and x['raw_text_persisted'] is False,'unresolved conditional name question incorrectly asserted')
        trace.append({'op':'a9-read-evidence-windows','passage':passage,'question':q,'result':x});tests.append('long-document unresolved name question withheld')
    finally:api.close()
    after=inventory(a.data,m);check(before==after,'read-only cold checks changed physical graph')
    last=json.loads(subprocess.run([str(b),str(db),'snapshot-audit'],capture_output=True,text=True,check=True,timeout=120).stdout)
    check(last['records']==2293 and last['logical_sha256']==LOGICAL,'cold logical graph changed')
    if a.private_smoke_receipts:
        with a.private_smoke_receipts.open('x') as out:out.write(json.dumps(trace,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps({'status':'passed','checks':tests,'check_count':len(tests),'inherited_checks':23,'operational_status_checks':4,'conditional_predictions_with_exact_receipt_verification':12,'window_reader_checks':2,'cold_cli_wall_seconds':round(time.monotonic()-t,3),'logical_main_graph':m['logical_main_graph'],'all_manifest_files_byte_identical_after_read_only_checks':True,'new_independent_evaluation':False},indent=2))
if __name__=='__main__':main()
