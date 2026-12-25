#!/usr/bin/env python3
"""Cold-verify a restored public v7f seed using an exact-source IDEA binary.
Read-only queries only. No raw corpora, source downloads, or retraining.
"""
import argparse,json,pathlib,subprocess,tempfile,time
SCOPE='public-v7f-controlled-scope';DOC='public-v7f-authored-role-demo'
def check(cond,msg):
 if not cond:raise ValueError(msg)
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('manifest',type=pathlib.Path);p.add_argument('data',type=pathlib.Path);p.add_argument('idea',type=pathlib.Path);a=p.parse_args();m=json.loads(a.manifest.read_text());db=a.data/'idea.grafeo';b=a.idea.absolute();t=time.monotonic();tests=[]
 def run(*args):return json.loads(subprocess.run([str(b),str(db),*map(str,args)],check=True,capture_output=True,text=True).stdout)
 v=run('snapshot-audit');check(v['records']==m['logical_main_graph']['records'] and v['logical_sha256']==m['logical_main_graph']['sha256'],'logical graph mismatch');tests.append('exact main graph records and SHA-256')
 x=run('define','cabin');check(x['term']=='cabin' and x['sense_count']>=1 and x['provenance']=='source:wordnet3.0-full' and x['grounded'] is False,'WordNet cabin mismatch');tests.append('WordNet cabin lexical senses')
 x=run('syntax-summary');check(x['status']=='registered_syntax_prior' and x['metadata']['pattern_count']==31870,'EWT syntax mismatch');tests.append('EWT syntax 31,870 patterns')
 x=run('ewt-lexicon-summary');check(x['status']=='registered_lexical_prior' and x['metadata']['lexical_readings']==24066 and x['metadata']['public_release_filtered'] is True,'public lexical prior mismatch');tests.append('public filtered EWT lexical prior')
 x=run('role-prior-summary');check(x['status']=='registered_role_prior' and x['metadata']['family_inventory']['frames']['records']==4796 and x['metadata']['family_inventory']['partial_roles']['records']==6828,'PropBank role prior mismatch');tests.append('PropBank EWT observed role prior')
 x=run('roleset-metadata-summary');q=x['metadata'];check(x['status']=='registered_roleset_metadata_prior' and (q['documents'],q['rolesets'],q['roles'],q['aliases'],q['external_role_links'])==(7311,10687,27084,15575,13554) and q['artifact_sha256']==m['inventory']['propbank_frames_metadata_artifact_sha256'] and x['world_commitment'] is False,'metadata prior mismatch');tests.append('PropBank v3.1 roleset metadata exact inventory')
 x=run('roleset-metadata-by-id','chart.01');check(x['frame']['roleset_id']=='chart.01' and x['sense_resolved'] is False and x['world_commitment'] is False,'roleset explicit metadata mismatch');tests.append('roleset-local unresolved metadata')
 x=run('chart-parse','A boy helped a dog.');check(x['status']=='candidate' and x['provenance']['asserted_world_fact'] is False,'learned chart mismatch');tests.append('learned positive chart')
 x=run('a7f-semantics','Mávren arrived.');check(any(c['roleset']=='arrive.01' and any(r['role']=='ARG1' and r['mention']['surface']=='Mávren' for r in c['arguments']) for c in x['candidates']) and x['world_commitment'] is False,'raw role candidate mismatch');tests.append('raw semantic role candidate: arrive.01 ARG1')
 x=run('role-document-view',DOC);check(x['source']['text']=='Mávren arrived.\nMávren followed Tolvi.\nMávren was surrounded by Tolvi.' and x['world_commitment'] is False and x['semantic_role_meanings_resolved'] is False,'authored role document cold mismatch');tests.append('authored role document cold graph')
 x=run('negation-scope-status',SCOPE);check(x['status']=='active' and x['observations']==14 and x['raw_english_scope_acquired'] is False,'controlled scope mismatch');tests.append('controlled 14-observation scope policy')
 with tempfile.TemporaryDirectory(prefix='idea-v7f-check-') as td:
  td=pathlib.Path(td);frame=td/'frame.json';world=td/'world.json';probe=td/'probe.json';frame.write_text(json.dumps({'family':'Report','boundary':'Embedded'}));world.write_text(json.dumps({'actual':True,'report_positive':False,'report_negative':True,'plan_positive':False,'plan_negative':False,'population':[True,False]}));probe.write_text(json.dumps({'roleset':'arrive.01','role':'ARG1','lemma':'arrive'}));x=run('negation-scope-apply',SCOPE,frame,world);check(x['status']=='conditional_typed_prediction' and x['answer'] is True and x['world_commitment'] is False,'scope execution mismatch');tests.append('typed conditional scope execution')
  frame.write_text(json.dumps({'family':'Report','boundary':'Unknown'}));x=run('negation-scope-apply',SCOPE,frame,world);check(x['status']=='abstain_unknown_boundary' and x['answer'] is None,'unknown scope not withheld');tests.append('unknown scope abstention')
  x=run('role-document-probe',DOC,probe);check(x['status']=='passage_role_candidates' and x['selected'] is None and x['world_commitment'] is False and any(r['argument']['phrase']['surface']=='Mávren' for r in x['matches']),'cold role probe mismatch');tests.append('cold roleset-specific candidate probe')
 print(json.dumps({'status':'passed','checks':tests,'check_count':len(tests),'cold_cli_wall_seconds':round(time.monotonic()-t,3),'logical_main_graph':m['logical_main_graph'],'new_independent_evaluation':False},indent=2))
if __name__=='__main__':main()
