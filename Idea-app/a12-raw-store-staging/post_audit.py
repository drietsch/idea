"""Independent post-run read-only audit of full native A12.4 raw Store artifacts.
Imports only authored reference + independent projection/digest helpers; no Rust
runtime or graph writes. Full prospective before actual outputs. The driver
contains fixture construction and proof verification helpers reused exactly.
"""
import argparse,json,pathlib,collections
import actual_driver as d
import typed_pins
x=d.ind;r=x.ref

def load(p):return json.loads(p.read_text())
def logs(p):return [json.loads(s)for s in p.read_text().splitlines() if s]
def main(out):
 s=load(out/'SUMMARY.json');rr=logs(out/'RPC-RECORDS.jsonl');checks=logs(out/'READ-ONLY-CHECKS.jsonl');assert [z['sequence']for z in rr]==list(range(1,len(rr)+1));phys={z['sequence']:z for z in checks};assert len(phys)==len(checks)
 generation=None;write_ops=[];successes=collections.Counter();errors=[];read_count=0
 for row in rr:
  q=row['request'];a=row['reply'];op=q['op'];seq=row['sequence'];mut=op in ('start','extend','measure') and a['ok']
  if mut: assert seq not in phys
  else:
   v=phys[seq];assert v['exact_no_write'] is True and v['physical_before']==v['physical_after'];read_count+=1
  if not a['ok']:
   errors.append((row['sequence'],op,q.get('id'),a.get('error')));assert isinstance(a.get('error'),str) and a['error'];continue
  v=a['result'];successes[op]+=1
  if op=='generation':assert v['writes']==0 and (generation is None or generation==v['generation_sha256']);generation=v['generation_sha256'];continue
  assert q['generation_sha256']==generation;d.verify_envelope(v)
  if mut:assert v['writes']==1 and v['generation_sha256']!=generation;generation=v['generation_sha256'];write_ops.append((op,q['id'],q['payload']))
  else:assert v['writes']==0 and v['generation_sha256']==generation
 assert read_count==len(checks)
 initial=load(out/'CENSUS-raw-initial.json'); # corrected census overwrites this file? Driver saves separate initial before correction below.
 # Audited prior exact manifest/cells must be reconstructed from same-generation logs,
 # not whichever recent census file is left after correction.
 censuses=[];current=None;rows={}
 for rr0 in rr:
  if not rr0['reply']['ok']:continue
  q=rr0['request'];op=q['op'];v=rr0['reply']['result']
  if op=='audit-manifest':
   assert current is None;current=(q['id'],v['generation_sha256'],v['payload']);rows={k:[]for k in current[2]['counts']}
  elif op=='audit-chunk':
   assert current and current[0]==q['id'] and current[1]==v['generation_sha256'];m=current[2];p=v['payload'];sec=p['section'];assert p['table_sha256']==m['status']['table_sha256'] and p['offset']==len(rows[sec]) and p['count']==len(p['rows']) and p['total']==m['counts'][sec] and x.sha(p['rows'])==p['rows_sha256'];rows[sec].extend(p['rows'])
   if all(len(rows[k])==n for k,n in m['counts'].items()):
    z={'inventory':m['inventory_meta']|{'families':rows['families'],'hypotheses':rows['hypotheses']},'scenes':rows['scenes'],'pool':rows['pool'],'table':m['table_meta']|{'cells':rows['cells'],'raw_refs':rows['raw_refs']},'learning':m['status']['learning'],'manifest':m};assert typed_pins.audit(z);censuses.append((current[0],current[1],z));current=None
 assert current is None and [c[0]for c in censuses]==['raw-initial','raw-extension','raw-initial'];initial=censuses[0][2];extension=censuses[1][2];corrected=censuses[2][2];assert corrected==load(out/'CENSUS-raw-initial.json') and extension==load(out/'CENSUS-raw-extension.json')
 ia=x.audit(initial);ea=d.audit_extension(extension,initial);assert corrected['inventory']==initial['inventory'] and corrected['table']==initial['table'] and corrected['learning']['raw_survivors']==[1246]
 inp,cs,rp,_,_,models,_,_,hist,alive=x.expected();ex,_,_,eh,ea0=d.expected_extension()
 assert [(a,b)for a,b,_ in write_ops]==[('start','raw-initial')]+[('measure','raw-initial')]*11+[('extend','raw-extension')]+[('measure','raw-extension')]*3+[('measure','raw-initial')]
 assert write_ops[0][2]==d.start_payload() and write_ops[12][2]==d.ext_payload()
 for z,h in ((initial,hist),(extension,eh)):
  assert [(e['teacher']['experiment'],e['teacher']['label'],e['teacher']['supersedes'])for e in z['manifest']['history']]==[(j,a,None)for j,a,_ in h]
 old=initial['manifest']['history'][-1]['teacher'];cor=corrected['manifest']['history'][-1]['teacher'];assert cor['supersedes']==old['id'] and cor['experiment']==old['experiment'] and cor['label'] is (not old['label']);assert corrected['manifest']['history'][:-1]==initial['manifest']['history']
 # Every actual heldout batch exactly twice via fresh process and independent proof.
 batches=[z for z in rr if z['request']['op']=='apply-batch'];assert len(batches)==30
 held=[(f,p,w)for f,p,w in d.product(range(2),r.PAIR_HELD,range(12))];extheld=[(2,p,w)for p,w in d.product(r.PAIR_HELD,range(12))]
 combined=[('raw-initial','held',held,models[alive[0]]),('raw-extension','extension-held',extheld,ex[ea0[0]])];bi=0;cells=0
 for id,split,cases,h in combined:
  for off in range(0,len(cases),12):
   a,b=batches[bi:bi+2];bi+=2;qq=[d.query(f,p,split,w)for f,p,w in cases[off:off+12]];assert a['request']==b['request'] and a['request']['id']==id and a['request']['payload']==qq and a['reply']==b['reply'] and a['reply']['ok'];rs=a['reply']['result']['payload']['rows'];assert len(rs)==len(qq)
   for rec,q,(f,p,w)in zip(rs,qq,cases[off:off+12]):d.verify_envelope(rec);d.audit_query(rec,q,f,p,w,split,h,cs,rp);cells+=1
 assert cells==180 and bi==len(batches)
 base=load(out/'BOOK-base.json');ready=load(out/'BOOK-ready.json');bcor=load(out/'BOOK-corrected.json');d.check_book(base,base,[]);d.check_book(base,ready,[('raw-initial',initial['manifest']['saved'],initial['manifest']['history']),('raw-extension',extension['manifest']['saved'],extension['manifest']['history'])]);d.check_book(base,bcor,[('raw-initial',corrected['manifest']['saved'],corrected['manifest']['history']),('raw-extension',extension['manifest']['saved'],extension['manifest']['history'])]);assert bcor['logical_sha256']==generation
 assert base['logical_sha256']=='dfc75fe2c81d30fa73082d6c2775c1dd93e416cded3d8ade239f43b83fc6b2b3' and base['record_count']==1343
 # Verify specific adverse outcomes and exact nonvacuous tamper controls.
 applies=[z for z in rr if z['request']['op']=='apply' and z['reply']['ok']];unanswered=[z for z in applies if z['reply']['result']['payload']['prediction']['answer'] is None];assert len(unanswered)==8 # one preactivation + seven control queries
 witness=d.query(1,(0,0),'held',6);changed=[z for z in applies if z['request']['payload']==witness and z['reply']['result']['payload']['prediction']['answer'] is True];assert len(changed)==1
 verify=[z for z in rr if z['request']['op']=='verify'];assert sum(z['reply']['ok']for z in verify)==4 and sum(not z['reply']['ok']for z in verify)==6
 for i in range(4):
  a,b=verify[2*i:2*i+2];assert a['reply']['ok'] and not b['reply']['ok'];assert a['request']['payload']['query']==b['request']['payload']['query'];u=a['request']['payload']['receipt'];v=b['request']['payload']['receipt'];assert len(u['payload']['prediction']['rows'])==len(v['payload']['prediction']['rows'])+1 and u!=v
 assert any(z[1:3]==('status','raw-extension')for z in errors) and any(z[1:3]==('apply','raw-extension')for z in errors)
 stale=logs(out/'stale-source'/'RPC-RECORDS.jsonl');assert [v['request']['op']for v in stale]==['generation','generation','status'];assert stale[0]['reply']['result']['generation_sha256']!=stale[1]['reply']['result']['generation_sha256'] and not stale[2]['reply']['ok'];assert all(v['exact_no_write']for v in logs(out/'stale-source'/'READ-ONLY-CHECKS.jsonl'))
 assert s['heldout_correct']==120 and s['extension_heldout_correct']==60 and s['cold_exact_heldout']==180 and s['correction_survivor']==[1246] and s['stale_extension'] and s['stale_external_source'] and s['seed_unchanged'] and not s['world_commitment'] and not s['human_semantics_acquired']
 return {'schema':'a12-raw-independent-full-native-post-audit-v1','whole_gate':True,'raw_hypotheses':1728,'raw_references':110592,'initial_typed_cells':288,'initial_active_labels':11,'extension_active_labels':3,'initial_correct':120,'extension_correct':60,'cold_exact':180,'typed_receipts_independently_recomputed':180+288+ea['unique_cells'],'initial_raw_survivor':[1244],'extension_raw_survivor':[2],'corrected_raw_survivor':[1246],'scope_refusals':len(unanswered),'errors':errors,'read_only_exact_checks':read_count,'successful_writes':len(write_ops),'exact_book':True,'typed_digest_closure':True,'stale_child_and_external':True,'no_human_or_world_claim':True,'main_rpc_count':len(rr),'rpc_successes':dict(successes)}
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('out',type=pathlib.Path);a=p.parse_args();print(json.dumps(main(a.out),sort_keys=True,indent=2))
