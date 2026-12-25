#!/usr/bin/env python3
"""Administrative only; no model calls, no row contents parsed, no score or labels."""
import hashlib,json,pathlib,sys,zipfile
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
root=pathlib.Path.cwd();s=root/'Idea-app/a9o-intake-staging';d=root/'Idea-app/a9o-intake-private';db=root/'Idea-app/a9o-custodian-clone';auth=s/'ROOT-INTAKE-AUTHORIZATION.json'
a=json.loads(auth.read_bytes());binary=root/'graph-tools/a9o-root/idea-final';freeze=root/'graph-tools/a9o-root/frozen-intake-v1/CANDIDATE-FREEZE-MANIFEST.json'
if sha(binary)!=a['binary_sha256'] or sha(freeze)!=a['candidate_freeze_manifest_sha256'] or sha(s/'intake.py')!=a['intake_source_sha256']:raise ValueError('candidate/source freeze mismatch')
companion={str(p.relative_to(db)):sha(p) for p in db.rglob('*') if p.is_file() and not p.name.endswith('.idea.lock')}
if companion!=a['companion_sha256']:raise ValueError('graph companion bytes changed')
status=sys.argv[1];assert status in ('complete','incomplete')
files={p.name:sha(p) for p in d.iterdir() if p.is_file()};manifest=d/'SEALED-ELIGIBLE-MANIFEST.json'
if status=='complete':
 if not manifest.exists():raise ValueError('missing final eligible manifest')
 m=json.loads(manifest.read_bytes());sumr=json.loads((d/'SUMMARY.json').read_bytes())
 if set(m['files'])!=set(files)-{manifest.name} or any(files[k]!=v for k,v in m['files'].items()) or m['authorization_sha256']!=sha(auth) or sumr.get('projection_completion')!=True or sumr.get('labels_seen')!=False or sumr.get('feedback_executed')!=False:raise ValueError('incomplete or altered final manifest')
 if len(m['eligible_rows'])!=sumr['eligible_projected_rows']:raise ValueError('eligible row count mismatch')
 if len([k for k in files if k.startswith('ROW-')])!=sumr['selected_rows']:raise ValueError('selected projection row count mismatch')
else:
 if manifest.exists():raise ValueError('final manifest exists; do not misclassify complete')
 sumr={'projection_completion':False,'label_release_eligible':False,'labels_seen':False,'feedback_executed':False}
 for p in (d/'PREPROJECTION-SUMMARY.json',):
  if p.exists():sumr.update({k:v for k,v in json.loads(p.read_bytes()).items() if k not in ('projection_completion','label_release_eligible')})
count=lambda p:sum(1 for _ in p.open('rb')) if p.exists() else 0
receipt={'schema':'a9o-exact-private-intake-administrative-seal-v1','status':status,'label_release_eligible':status=='complete','candidate_binary_sha256':a['binary_sha256'],'candidate_freeze_manifest_sha256':a['candidate_freeze_manifest_sha256'],'candidate_freeze_archive_sha256':a['root_durable_freeze_archive_sha256'],'authorization_sha256':sha(auth),'physical_companions_exact':True,'graph_records':a['graph_records'],'graph_logical_sha256':a['graph_logical_sha256'],'source_eligibility_rows':count(d/'ALL-SOURCE-ELIGIBILITY-private.jsonl'),'unique_proposal_receipts':count(d/'UNIQUE-SENTENCE-PROPOSALS-private.jsonl'),'preselected_rows':count(d/'SELECTED-PREPROJECTION-private.jsonl'),'per_row_projection_receipt_files':len([k for k in files if k.startswith('ROW-')]),'consolidated_projection_rows':count(d/'ALL-PROJECTION-RECEIPTS-private.jsonl'),'file_sha256':files,'summary':sumr,'labels_seen':False,'feedback_executed':False,'no_retry':True}
extra=[auth,s/'PREPARED-AUTHORIZATION-NOT-APPROVED.json',s/'CLONE-AUDIT-private.json',s/'INTAKE-RUN-private.log',s/'SOURCE-FREEZE.json',freeze]
if (s/'FINAL-CLONE-AUDIT-private.json').exists():
 p=s/'FINAL-CLONE-AUDIT-private.json';z=json.loads(p.read_bytes());assert z['records']==a['graph_records'] and z['logical_sha256']==a['graph_logical_sha256'];extra.append(p);receipt['logical_after_exact']=True
else:receipt['logical_after_exact']=False
receipt['admin_file_sha256']={str(p.relative_to(root)):sha(p) for p in extra}
out=root/f'IDEA-A9o-intake-{status}-private-evidence.zip'; rp=s/f'ADMIN-{status.upper()}-SEAL.json';rp.write_text(json.dumps(receipt,sort_keys=True,indent=2)+'\n')
with zipfile.ZipFile(out,'x',zipfile.ZIP_DEFLATED) as z:
 for p in list(d.iterdir())+extra+[rp,pathlib.Path(__file__)]:
  if p.is_file():z.write(p,str(p.relative_to(root)))
print(json.dumps({'archive_sha256':sha(out),'archive_bytes':out.stat().st_size,'admin_receipt_sha256':sha(rp),'status':status,'receipt_counts':{k:v for k,v in receipt.items() if isinstance(v,int)},'summary':sumr},sort_keys=True))
