"""Combine preserved original main artifacts and separately frozen fixed-layout
suffix without mutating either; invoke unchanged pre-frozen whole post-audit.
No native candidate calls. Only aggregate summary generated from logged data,
not asserted as original driver exit0. All row matching by frozen independent
post_audit.py, which reconstructs complete censuses from original RPC records.
"""
import argparse,hashlib,json,pathlib,shutil,sys,collections
STAGE=pathlib.Path(__file__).resolve().parents[1]/'a12-raw-store-staging';sys.path.insert(0,str(STAGE));import post_audit as p
sha=lambda x:hashlib.sha256(x.read_bytes()).hexdigest()
def write(path,x):path.write_text(json.dumps(x,ensure_ascii=False,sort_keys=True,indent=2)+'\n')
def main():
 a=argparse.ArgumentParser();a.add_argument('first_out',type=pathlib.Path);a.add_argument('suffix',type=pathlib.Path);a.add_argument('view',type=pathlib.Path);a.add_argument('freeze',type=pathlib.Path);a.add_argument('seed',type=pathlib.Path);q=a.parse_args();f=json.loads(q.freeze.read_text());assert sha(pathlib.Path(__file__))==f['combined_audit_sha256'] and sha(STAGE/'post_audit.py')==f['original_post_audit_sha256'] and not q.view.exists()
 assert all(sha(q.first_out/n)==h for n,h in f['first_actual_files'].items());assert sha(q.seed)==f['seed_sha256'];suffix=p.load(q.suffix/'SUFFIX-SUMMARY.json');assert suffix['external_stale_refused'] and suffix['original_corrected_graph_sha256']==f['corrected_graph_sha256'] and suffix['original_corrected_generation']==f['corrected_generation_sha256'] and suffix['exact_original_main_unchanged']
 rr=p.logs(q.first_out/'RPC-RECORDS.jsonl');checks=p.logs(q.first_out/'READ-ONLY-CHECKS.jsonl');assert all(z['exact_no_write'] and z['physical_before']==z['physical_after']for z in checks)
 b=[z for z in rr if z['request']['op']=='apply-batch'];assert len(b)%2==0;cnt=collections.Counter();cold=0
 for left,right in zip(b[::2],b[1::2]):assert left['request']==right['request'] and left['reply']==right['reply'] and left['reply']['ok'];n=len(left['reply']['result']['payload']['rows']);cnt[left['request']['id']]+=n;cold+=n
 correction=[z for z in rr if z['request']['op']=='measure' and z['reply']['ok'] and z['request']['payload']['id']=='correction'];assert len(correction)==1;survivors=correction[0]['reply']['result']['payload']['status']['learning']['raw_survivors'];stale_child=any(z['request']['op']=='status' and z['request']['id']=='raw-extension' and not z['reply']['ok']for z in rr)
 sr=p.logs(q.suffix/'RPC-RECORDS.jsonl');sc=p.logs(q.suffix/'READ-ONLY-CHECKS.jsonl');assert len(sr)==3 and sr[0]['reply']['result']['generation_sha256']==f['corrected_generation_sha256'] and sr[1]['reply']['result']['generation_sha256']!=f['corrected_generation_sha256'] and not sr[2]['reply']['ok'] and all(z['exact_no_write'] and z['physical_before']==z['physical_after']for z in sc)
 q.view.mkdir(parents=True);(q.view/'stale-source').mkdir()
 for n in ('BOOK-base.json','BOOK-ready.json','BOOK-corrected.json','RPC-RECORDS.jsonl','READ-ONLY-CHECKS.jsonl','CENSUS-raw-initial.json','CENSUS-raw-extension.json'):
  shutil.copy2(q.first_out/n,q.view/n);assert sha(q.view/n)==f['first_actual_files'][n]
 for n in ('RPC-RECORDS.jsonl','READ-ONLY-CHECKS.jsonl','MUTATION.json'):shutil.copy2(q.suffix/n,q.view/'stale-source'/n)
 # Preliminary aggregate counts are row census only, proof correctness is then
 # independently asserted by unchanged post_audit. No first driver exit0 claim.
 aggregate={'schema':'a12-raw-remediated-combined-native-gate-v1','heldout_correct':cnt['raw-initial'],'extension_heldout_correct':cnt['raw-extension'],'cold_exact_heldout':cold,'correction_survivor':survivors,'stale_extension':stale_child,'stale_external_source':not sr[2]['reply']['ok'],'seed_unchanged':sha(q.seed)==f['seed_sha256'],'world_commitment':False,'human_semantics_acquired':False,'original_driver_exit':1,'original_failure':'audit counted own RPC log in stale clone directory (graph bytes unchanged)','separate_suffix_passed':True,'whole_gate_verified_after_combined_audit_only':False}
 write(q.view/'SUMMARY.json',aggregate);result=p.main(q.view);assert result['whole_gate'];write(q.view/'INDEPENDENT-AUDIT.json',result)
 aggregate.update(whole_gate_verified_after_combined_audit_only=True,independent_audit_sha256=sha(q.view/'INDEPENDENT-AUDIT.json'),complete_graph_book_and_readonly=result['exact_book'] and result['typed_digest_closure'],original_main_rpc_sha256=f['first_actual_files']['RPC-RECORDS.jsonl'],suffix_rpc_sha256=sha(q.suffix/'RPC-RECORDS.jsonl'))
 write(q.view/'SUMMARY.json',aggregate);assert all(sha(q.first_out/n)==h for n,h in f['first_actual_files'].items());print(json.dumps(result,sort_keys=True,indent=2))
if __name__=='__main__':main()
