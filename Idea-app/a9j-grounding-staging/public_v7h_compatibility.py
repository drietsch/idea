#!/usr/bin/env python3
"""Read the released public graph and exercise newer A9j on a disposable copy.
No private graphs, raw corpora or frozen evaluation data.
"""
import json,hashlib,subprocess,pathlib,shutil,sys
P=pathlib.Path
engine,public_restore,manifest_path,clone,out=map(P,sys.argv[1:])
assert not clone.exists()and not out.exists()
manifest=json.load(manifest_path.open())
assert manifest['name']=='v7h-public' and manifest['cold_verified'] is True
h=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
prior={f['path']:f['sha256']for f in manifest['files']}
assert all(h(public_restore/k)==v for k,v in prior.items())
shutil.copytree(public_restore,clone,ignore=shutil.ignore_patterns('*.idea.lock'))
assert all(h(clone/k)==v for k,v in prior.items())
db=clone/'idea.grafeo';trace=[]
def audit():
 d=json.loads(subprocess.run([str(engine.resolve()),str(db.resolve()),'snapshot-audit'],check=True,capture_output=True,text=True).stdout)
 return {k:d[k] for k in ('records','logical_sha256')}
def session():
 return subprocess.Popen([str(engine.resolve()),str(db.resolve()),'serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,bufsize=1)
def call(p,op,**kw):
 q={'op':op,**kw};p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());trace.append({'request':q,'response':r});assert r['ok'],r;return r['result']
def close(p):p.stdin.close();assert p.wait(timeout=120)==0
before=audit();assert before=={'records':2293,'logical_sha256':manifest['logical_main_graph']['sha256']}
p=session()
try:
 old=call(p,'quantifier-status',id='a9h-opaque-a');assert old['status']=='active'
 catalog=call(p,'procedural-catalog');assert catalog['finite_behavior_classes']==17496 and catalog['independent_finite_behavior_checker_passed'] is True
 proposal=call(p,'grounded-operator-propose',sentence='Every dog is an animal.')
 spec={'schema':'idea-a9j-procedural-spec-v1','operator_symbol':'public-compat-opaque','closed_grammar_domain_attested':True,'operational_domain':'finite_complete_set_world_1_to_4_v1','grammar_version':'a9j-complete-two-literal-set-grammar-v1'}
 r=call(p,'procedural-simulate',id='public-compat-dev-inquiry',spec=spec,profile='mixed_required');s=r['status']
 assert s['status']=='active' and s['active_policy']['candidate']['composite'] is True
finally:close(p)
after=audit();assert after['records']==before['records']+s['event_count']+2
world={'universe':['unit-a','unit-b'],'restrictor':['unit-a','unit-b'],'scope':['unit-a'],'complete_membership':True}
pre={k:h(clone/k)for k in prior};p=session()
try:
 r=call(p,'procedural-apply',id='public-compat-dev-inquiry',world=world);assert r['answer'] is True
 v=call(p,'procedural-verify',id='public-compat-dev-inquiry',world=world,receipt=r);assert v['verified'] is True
finally:close(p)
assert pre=={k:h(clone/k)for k in prior} and all(h(public_restore/k)==x for k,x in prior.items())
summary={'classification':'post-freeze authored compatibility smoke on actual released public graph copy, not independent evaluation','app_binary_sha256':h(engine),'before':before,'after_disposable_copy':after,'existing_quantifier_active':True,'complete_catalog_behavior_classes':catalog['finite_behavior_classes'],'grounded_raw_syntax_status':proposal['status'],'grounded_source_backed_candidate_count':proposal['candidate_count'],'new_composed_control_measurements':s['event_count'],'cold_current_receipt_verified':True,'release_source_files_unchanged':True,'disposable_read_only_replay_unchanged':True}
out.mkdir(parents=True);(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');(out/'trace-private.json').write_text(json.dumps(trace,indent=2)+'\n');print(json.dumps(summary,indent=2))
