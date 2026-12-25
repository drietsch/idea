#!/usr/bin/env python3
"""Fresh reviewed v7f public seed from published v7d + pinned frame metadata.
No private graph input, arbitrary record copying, destructive DB edits or publishing.
The caller builds the exact tagged/commit checkout with Cargo --locked first.
"""
import argparse, hashlib, json, pathlib, re, subprocess, sys, time
SOURCE_COMMIT='42ffa4caaf4cf3a09dbd725bee1b384386f770c7'
BASE_ARCHIVE='66911d6f0188f74c881dea936ef1a9d8ad5ada77a6c8072894db695c71f0c516'
BASE_LOGICAL='5dbca5d6c099095282eaef99654368344ac8a37987f1bbaea56e5b8b7fa99098'
METADATA='bb541d530bf1caccc8f996ab21668b7232b9a85b74a8497bb08e560368aec2f7'
LICENSE='9348ddfd44da5a127c59141981954746a860ec8e03e0412cf3af7134af0f97e2'
SCOPE_ID='public-v7f-controlled-scope'
ROLE_ID='public-v7f-authored-role-demo'
# These deliberately synthetic names and authored sentences already occur in
# public A7f Rust development tests at SOURCE_COMMIT; no evaluation or user data.
DEMO=['Mávren arrived.','Mávren followed Tolvi.','Mávren was surrounded by Tolvi.']
PROBE={'roleset':'arrive.01','role':'ARG1','lemma':'arrive'}
SCOPE_FRAME={'family':'Report','boundary':'Embedded'}
SCOPE_WORLD={'actual':True,'report_positive':False,'report_negative':True,'plan_positive':False,'plan_negative':False,'population':[True,False]}

def sha(p):
 h=hashlib.sha256()
 with pathlib.Path(p).open('rb') as f:
  for b in iter(lambda:f.read(1024*1024),b''):h.update(b)
 return h.hexdigest()
def output(path,x):path.write_text(json.dumps(x,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
def run(bin,db,*args):
 p=subprocess.run([str(bin),str(db),*map(str,args)],check=True,capture_output=True,text=True)
 return json.loads(p.stdout)
def require(cond,msg):
 if not cond:raise ValueError(msg)

def main():
 p=argparse.ArgumentParser(description=__doc__)
 for name in ['source_checkout','idea_bin','v7d_manifest','restore_script','metadata_artifact','metadata_license','destination','receipts']:
  p.add_argument('--'+name.replace('_','-'),required=True,type=pathlib.Path)
 a=p.parse_args();dest=a.destination.absolute();receipt=a.receipts.absolute();receipt.mkdir(parents=True,exist_ok=False)
 commit=subprocess.check_output(['git','-C',str(a.source_checkout),'rev-parse','HEAD'],text=True).strip()
 require(commit==SOURCE_COMMIT,'source checkout differs from reviewed exact commit')
 require(not dest.exists(),'destination must be fresh')
 manifest=json.loads(a.v7d_manifest.read_text());require(manifest['archive']['sha256']==BASE_ARCHIVE and manifest['logical_main_graph']['sha256']==BASE_LOGICAL,'unexpected public v7d manifest')
 require(sha(a.metadata_artifact)==METADATA and sha(a.metadata_license)==LICENSE,'metadata artifact or license mismatch')
 start=time.monotonic();subprocess.run([sys.executable,str(a.restore_script),str(a.v7d_manifest),str(dest)],check=True);restore_seconds=time.monotonic()-start
 db=dest/'idea.grafeo';b=a.idea_bin.absolute();base=run(b,db,'snapshot-audit');require(base['logical_sha256']==BASE_LOGICAL and base['records']==1996,'public v7d logical seed mismatch');output(receipt/'base-audit.json',base)
 meta=run(b,db,'roleset-metadata-register',a.metadata_artifact.absolute(),a.metadata_license.absolute());require(meta['verified'] and meta['inserted']==1,'metadata registration failed');output(receipt/'metadata-register.json',meta)
 scope=run(b,db,'negation-scope-simulate',SCOPE_ID);require(scope['status']['status']=='active' and scope['status']['observations']==14 and scope['status']['raw_english_scope_acquired'] is False,'controlled scope acquisition mismatch');output(receipt/'scope-simulate.json',scope)
 sentences=receipt/'role-demo-sentences.json';output(sentences,DEMO);role=run(b,db,'role-document-observe',ROLE_ID,sentences);require(role['world_commitment'] is False and role['snapshot']['semantic_role_meanings_resolved'] is False,'role document asserted semantic truth');require(len(role['snapshot']['events'])>0,'empty authored role candidate graph');output(receipt/'role-document-observe.json',role)
 # Actual cold calls (fresh command process each time), no network/training pipelines.
 checks={}
 checks['roleset_metadata']=run(b,db,'roleset-metadata-summary');require(checks['roleset_metadata']['metadata']['rolesets']==10687 and checks['roleset_metadata']['metadata']['roles']==27084,'metadata count mismatch')
 checks['role_prior']=run(b,db,'role-prior-summary')
 checks['syntax_prior']=run(b,db,'syntax-summary')
 checks['lexical_prior']=run(b,db,'ewt-lexicon-summary')
 checks['wordnet_cabin']=run(b,db,'define','cabin');require(checks['wordnet_cabin']['term']=='cabin' and checks['wordnet_cabin']['sense_count']>=1 and checks['wordnet_cabin']['provenance']=='source:wordnet3.0-full','WordNet cabin mismatch')
 checks['scope_status']=run(b,db,'negation-scope-status',SCOPE_ID);require(checks['scope_status']['status']=='active' and checks['scope_status']['observations']==14,'cold scope mismatch')
 output(receipt/'scope-frame.json',SCOPE_FRAME);output(receipt/'scope-world.json',SCOPE_WORLD)
 checks['scope_apply']=run(b,db,'negation-scope-apply',SCOPE_ID,receipt/'scope-frame.json',receipt/'scope-world.json');require(checks['scope_apply']['status']=='conditional_typed_prediction' and checks['scope_apply']['answer'] is True and checks['scope_apply']['world_commitment'] is False,'conditional scope prediction mismatch')
 frame_unknown=dict(SCOPE_FRAME,boundary='Unknown');output(receipt/'scope-frame-unknown.json',frame_unknown);checks['scope_unknown']=run(b,db,'negation-scope-apply',SCOPE_ID,receipt/'scope-frame-unknown.json',receipt/'scope-world.json');require(checks['scope_unknown']['status']=='abstain_unknown_boundary','unknown scope not withheld')
 checks['raw_roles']=run(b,db,'a7f-semantics',DEMO[0]);require(any(c['roleset']=='arrive.01' and any(x['role']=='ARG1' and x['mention']['surface']=='Mávren' for x in c['arguments']) for c in checks['raw_roles']['candidates']),'raw role probe missing roleset-specific candidate')
 output(receipt/'role-demo-probe.json',PROBE);checks['role_document']=run(b,db,'role-document-view',ROLE_ID);checks['role_probe']=run(b,db,'role-document-probe',ROLE_ID,receipt/'role-demo-probe.json');require(any(x['argument']['phrase']['surface']=='Mávren' for x in checks['role_probe']['matches']) and checks['role_probe']['selected'] is None,'role document probe mismatch')
 checks['chart']=run(b,db,'chart-parse','A boy helped a dog.')
 # Verify every newly committed record was generated by the exact allowlisted
 # operations above; compare against public base kind totals.
 audit=run(b,db,'snapshot-audit');output(receipt/'final-audit.json',audit)
 role_root=f'role-document:{ROLE_ID}';scope_root=f'negation-scope:{SCOPE_ID}';meta_root='source:propbank-frames-v3.1-metadata-a7f'
 roots=[role_root,scope_root,meta_root];records={}
 for root in roots:
  r=run(b,db,'explain',root);records[root]=r['record']
  if root!=meta_root:
   for item in r['incoming']:
    k=item['key'];require(k.startswith(root+':'),'unexpected external incoming new-record reference');records[k]=run(b,db,'explain',k)['record']
 require(len(records)==audit['records']-base['records'],'unexpected extra/missing newly committed records')
 from collections import Counter
 counts=Counter(r['kind'] for r in records.values());delta={k:v-base['kinds'].get(k,0) for k,v in audit['kinds'].items() if v!=base['kinds'].get(k,0)};require(dict(counts)==delta,'new record kind audit mismatch')
 # Verify the only new evidence is controlled simulator and authored passage.
 obs=[r for r in records.values() if r['kind']=='IdeaNegationScopeObservation'];require(len(obs)==14 and all(r['value']['source']=='controlled_operational_simulator' and r['value']['mode']=='active' for r in obs),'non-simulated scope evidence')
 require(records[role_root]['value']['sentences']==DEMO,'unexpected role demo text')
 output(receipt/'new-records-private-audit.json',records);output(receipt/'cold-checks-private.json',checks)
 output(receipt/'build-receipt.json',{'source_commit':commit,'idea_binary_sha256':sha(b),'base_archive_sha256':BASE_ARCHIVE,'base_logical_sha256':BASE_LOGICAL,'restore_wall_seconds':round(restore_seconds,3),'logical_main_graph':{'records':audit['records'],'sha256':audit['logical_sha256']},'added_record_count':len(records),'added_kinds':dict(counts),'role_demo_sentences':DEMO,'role_demo_scope':'already-public authored development text','scope_control_evidence':'14 freshly simulated observations, not private/caller ledger','world_commitment':False,'new_independent_evaluation':False})
 print('Fresh public candidate graph:',dest)
if __name__=='__main__':main()
