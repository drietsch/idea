"""Approved audit-layout-only suffix; original frozen candidate and main run untouched.
Original actual_driver.py:190 put logs next to graph and physical() counted own RPC.
Only change physical layout: graph under graph/; exact original suffix commands.
No heldout rerun, no candidate source change, no altered semantics or denominator.
"""
import argparse,hashlib,json,pathlib,shutil,subprocess,sys
STAGE=pathlib.Path(__file__).resolve().parents[1]/'a12-raw-store-staging';sys.path.insert(0,str(STAGE));import actual_driver as d
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
def main():
 p=argparse.ArgumentParser();p.add_argument('binary',type=pathlib.Path);p.add_argument('first_out',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);p.add_argument('freeze',type=pathlib.Path);a=p.parse_args();f=json.loads(a.freeze.read_text())
 assert sha(a.binary)==f['binary_sha256'] and sha(pathlib.Path(__file__))==f['suffix_driver_sha256'] and sha(STAGE/'actual_driver.py')==f['original_driver_sha256'] and not a.out.exists()
 for n,h in f['first_actual_files'].items():assert sha(a.first_out/n)==h
 src=a.first_out/'graph/idea.grafeo';assert sha(src)==f['corrected_graph_sha256'];a.out.mkdir(parents=True);graph=a.out/'graph';graph.mkdir();sdb=graph/'idea.grafeo';shutil.copy2(src,sdb)
 assert d.physical(sdb)=={'idea.grafeo':f['corrected_graph_sha256']};sd=d.Driver(a.binary,sdb,a.out);sd.generation();old=sd.g;assert old==f['corrected_generation_sha256']
 # Identical intended original mutation/action sequence, new directory only.
 p=subprocess.run([a.binary,sdb,'evidence-init','raw-stale-control'],capture_output=True,text=True,timeout=180);assert p.returncode==0,p.stderr;d.write(a.out/'MUTATION.json',{'stdout':p.stdout,'before':old,'physical_after':d.physical(sdb)})
 sd.g=None;sd.generation();assert sd.g!=old;sd.call('status','raw-initial',ok=False);sd.log.close();sd.reads.close()
 assert d.physical(sdb)['idea.grafeo']!=f['corrected_graph_sha256']
 assert all(sha(a.first_out/n)==h for n,h in f['first_actual_files'].items())
 d.write(a.out/'SUFFIX-SUMMARY.json',{'schema':'a12-raw-external-stale-audit-layout-only-v1','original_corrected_generation':old,'original_corrected_graph_sha256':f['corrected_graph_sha256'],'mutated_generation':sd.g,'mutated_graph':d.physical(sdb),'external_stale_refused':True,'exact_original_main_unchanged':True,'candidate_unchanged':True,'heldout_rerun':False,'original_failure_preserved':True})
if __name__=='__main__':main()
