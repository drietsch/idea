"""Run only after native binary/source and independent audit freeze. No data downloads."""
from pathlib import Path
import hashlib,json,shutil,subprocess,sys
binary,seed,freeze,driver,controls,out=map(Path,sys.argv[1:])
assert not out.exists();out.mkdir(parents=True)
seal=json.loads(freeze.read_text())
def h(p):return hashlib.sha256(p.read_bytes()).hexdigest()
assert h(binary)==seal['binary_sha256'] and h(seed)==seal['seed_sha256']
assert h(driver)==seal['driver_sha256'] and h(controls)==seal['extra_controls_sha256']
def export(db,dest):
 p=subprocess.run([binary,db,'question-book'],capture_output=True,text=True,timeout=180)
 assert p.returncode==0,p.stderr
 data=json.loads(p.stdout);dest.write_text(json.dumps(data,sort_keys=True,separators=(',',':'))+'\n')
 return data
for label,script in [('main',driver),('controls',controls)]:
 part=out/label;part.mkdir();db=part/'idea.grafeo';shutil.copyfile(seed,db);assert h(db)==h(seed)
 before=export(db,part/'BOOK-BEFORE.json')
 assert h(db)==h(seed) and before['record_count']==seal['seed_records'] and before['logical_sha256']==seal['seed_logical_sha256']
 args=[sys.executable,script,binary,db]
 if label=='controls':args.append(driver)
 args.append(part/'actual')
 p=subprocess.run(args,capture_output=True,text=True,timeout=1800)
 (part/'DRIVER-STDOUT.log').write_text(p.stdout);(part/'DRIVER-STDERR.log').write_text(p.stderr)
 assert p.returncode==0,(label,p.stderr[-2000:])
 after=export(db,part/'BOOK-AFTER.json')
 a={v['key']:v['record'] for v in before['records']};b={v['key']:v['record'] for v in after['records']}
 assert all(k in b and v==b[k] for k,v in a.items())
 added={k:b[k] for k in b.keys()-a.keys()}
 for k,r in added.items():
  if label=='main':assert k.startswith('a12-role-authored:'),(k,r['kind'])
  else:assert k.startswith('a12-role-authored:control') or k=='evidence:a12-role-control-external',(k,r['kind'])
 assert len(added)==(11 if label=='main' else 3),list(added)
 (part/'WRITE-SCOPE.json').write_text(json.dumps({'before':before['logical_sha256'],'after':after['logical_sha256'],'before_records':len(a),'after_records':len(b),'added':sorted(added),'prior_records_identical':True,'original_seed_sha256':h(seed),'clone_sha256':h(db)},indent=2)+'\n')
 assert h(seed)==seal['seed_sha256']
(out/'CEILING.json').write_text(json.dumps({'both_drivers_complete':True,'original_seed_unchanged':True,'previous_graph_records_identical':True,'independent_audit_required':True,'no_human_semantics_claim':True},indent=2)+'\n')
