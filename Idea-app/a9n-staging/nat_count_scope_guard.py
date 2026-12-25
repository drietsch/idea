#!/usr/bin/env python3
"""Authored scope contradiction test on the actual typed count CLI, no corpus."""
import argparse,hashlib,itertools,json,pathlib,subprocess
P=pathlib.Path
sha=lambda x: hashlib.sha256(x if isinstance(x,bytes) else x.encode()).hexdigest()
canon=lambda x:json.dumps(x,sort_keys=True,separators=(',',':'))
def main():
 p=argparse.ArgumentParser();p.add_argument('binary',type=P);p.add_argument('fixture',type=P);p.add_argument('out',type=P);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=False); db=a.out/'scope.grafeo';b=a.binary.resolve();f=json.loads(a.fixture.read_text());trace=[]
 def run(op,*args,ok=True):
  cli=[str(b),str(db.resolve()),op];req=[]
  for i,v in enumerate(args):
   if isinstance(v,dict):
    fp=a.out/f'request-{len(trace):03}-{i}.json';fp.write_text(canon(v));cli.append(str(fp.resolve()));req.append(v)
   else:cli.append(str(v));req.append(v)
  r=subprocess.run(cli,capture_output=True,text=True,timeout=60);out=json.loads(r.stdout) if r.returncode==0 else None;trace.append(dict(op=op,request=req,result=out,exit=r.returncode,stderr=r.stderr));assert (r.returncode==0)==ok,(op,r.stderr);return out
 def expected(v):return [sum(v)==2, any(x==2 for x in v),any(x>=2 for x in v),max(v)==2]
 worlds=[]
 for row in f['cases']:
  v=row['box_member_counts'];assert expected(v)==[row['labels'][k] for k in ('whole_equal_2','any_box_equal_2','any_box_ge_2','max_box_equal_2')]
  for q in set(itertools.permutations(v)):assert expected(q)==expected(v)
  ids=[f"{row['case_id']}-box-{i}-object-{j}" for i in range(3) for j in range(4)]
  members=[f"{row['case_id']}-box-{i}-object-{j}" for i,n in enumerate(v) for j in range(n)]
  w=dict(scope='whole_scene',complete_ids=ids,members=members,complete_membership=True);worlds.append(w)
 before=run('snapshot-audit');spec=dict(opaque_symbol='opaque-box-scope-contradiction',max_count=12,scope='whole_scene',declared_domain_receipt_sha256=sha('authored-scope12'),persist_inquiry=True);start=run('nat-count-start','scope-guard',spec)
 for i,row in enumerate(f['cases'][:2]):
  label=row['labels']['any_box_equal_2'];g=row['presentation_group'];source=dict(source_id='authored-scope-guard',source_kind='authored_development_control',artifact_sha256=sha(a.fixture.read_bytes()),license_sha256=sha('original-authored-fixture'),row_sha256=sha(row['case_id']),group_sha256=sha(g),scene_sha256=sha(canon(row)),projection_sha256=sha(canon(worlds[i])),annotation_sha256=sha(canon(label)),complete_world_attested=True,interpretation_attested=True)
  st=run('nat-count-observe','scope-guard',dict(measurement_id=row['case_id'],world=worlds[i],truth=label,source=source,persist_measurement=True))
  if i==0:assert st['status']!='conflicting_observations'
 assert st['status']=='conflicting_observations' and st['remaining_count']==0
 run('nat-count-activate','scope-guard',ok=False)
 for w in worlds:
  refusal=run('nat-count-apply','scope-guard',w);assert refusal['answer'] is None
  assert run('nat-count-verify','scope-guard',w,refusal)['status']=='verified_exact_current_finite_count_refusal'
 run('nat-count-verify','scope-guard',worlds[0],refusal,ok=False)
 after=run('snapshot-audit');physical=sha(db.read_bytes());assert run('snapshot-audit')==after and sha(db.read_bytes())==physical
 summary=dict(schema='authored-nat-scope-guard-result-v1',binary_sha256=sha(b.read_bytes()),fixture_sha256=sha(a.fixture.read_bytes()),before_records=before['records'],after_records=after['records'],logical_sha256=after['logical_sha256'],physical_sha256=physical,six_reference_cases=6,permutation_invariance=True,same_count_opposite_label_conflict=True,activation_refused=True,exact_refusals=6,wrong_world_refusal_rejected=True,cold_unchanged=True,raw_scope_guard='requires subsequent raw syntax bridge control',human_labels_seen=0,corpus_rows_read=0)
 (a.out/'trace-private.json').write_text(json.dumps(trace,indent=2));(a.out/'summary.json').write_text(json.dumps(summary,indent=2));print(json.dumps(summary,indent=2))
if __name__=='__main__':main()
