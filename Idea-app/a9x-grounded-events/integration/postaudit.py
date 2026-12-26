#!/usr/bin/env python3
"""Independent post-run receipt/denominator audit; useful even on interrupted runs.
Does not infer missing outputs or replace the gate. Prior frozen teacher only.
"""
import argparse,json,pathlib
from teacher import FRAMES,HELDOUT_FRAMES,TRAIN,TEST,scene,teacher,digest
from audit import IndependentAudit

def main():
 p=argparse.ArgumentParser();p.add_argument('out',type=pathlib.Path);a=p.parse_args();rows=[json.loads(s)for s in (a.out/'RPC-RECORDS.jsonl').read_text().splitlines()]
 assert all(r['sequence']==i for i,r in enumerate(rows));frames=[]
 for f,raw in enumerate(FRAMES):
  id=f'a9x-actual-frame-{f}';mine=[r for r in rows if r['request'].get('id')==id];start=next((r for r in mine if r['request']['op']=='a9x-event-start' and r['response'].get('ok')),None)
  if start is None:frames.append({'frame':f,'seen':False,'batch_denominator':len(TEST),'batch_processed':0});continue
  ops=start['response']['result']['operators'];audit=IndependentAudit(ops)
  for r in mine:
   if r['request']['op']!='a9x-event-observe' or not r['response'].get('ok'):continue
   req=r['request']['request'];selected=audit.choice();assert selected is not None
   sc=scene(selected['world'],req['world']);y=teacher(raw,sc['manifest'],sc['cells']);assert y==req['label'];audit.observe(selected['index'],y)
   l=r['response']['result']['learning'];assert set(audit.alive)=={(tuple(x['mask']),x['operator_id']) for x in l['alive']}
  acquisitions=[r for r in mine if r['request']['op']=='a9x-event-activate' and r['response'].get('ok')]
  predictions=[];physical=[]
  for r in mine:
   if not r['response'].get('ok'):continue
   req=r['request'];res=r['response']['result']
   if req['op']=='a9x-event-batch':
    for w,x in zip(req['worlds'],res['results']):
     assert x['world']==w and audit.predict(w)==x['answer'];sc=scene(w,'oracle',True);y=teacher(HELDOUT_FRAMES[f],sc['manifest'],sc['cells']);predictions.append((tuple(w),y,x['answer']))
   if req['op']=='a9x-event-apply' and req.get('world','').startswith(f'a9x-actual-held-{f}-'):
    n=int(req['world'].rsplit('-',1)[1]);sc=scene(TEST[n],req['world'],True);y=teacher(req['raw'],sc['manifest'],sc['cells']);physical.append({'index':n,'answer':res['answer'],'teacher':y,'receipt_sha256':res.get('receipt_sha256')})
  got=[w for w,y,x in predictions];assert got==list(TEST[:len(got)])
  # Multiple cold apply receipts for each physical scene must be exactly equal.
  distinct={}
  for x in physical:
   n=x['index'];assert n not in distinct or distinct[n]==x;distinct[n]=x
  frames.append({'frame':f,'seen':True,'teaching_labels':len(audit.rows),'alive':len(audit.alive),'acquisition_completed':audit.choice()is None and bool(acquisitions),'batch_denominator':len(TEST),'batch_processed':len(predictions),'batch_answered':sum(x is not None for w,y,x in predictions),'batch_correct':sum(y==x for w,y,x in predictions),'batch_results_sha256':digest(predictions),'actual_A8_heldout_distinct':len(distinct),'actual_A8_heldout_correct':sum(x['answer']==x['teacher']for x in distinct.values())})
 summary={'schema':'a9x-independent-post-run-audit-v1','full_expected_batch_denominator':len(TEST)*len(FRAMES),'frames':frames,'total_logged_rpc_calls':len(rows),'all_batch_rows_checked':sum(f['batch_processed']for f in frames),'independent_human_test':False}
 print(json.dumps(summary,indent=2,sort_keys=True))
if __name__=='__main__':main()
