#!/usr/bin/env python3
"""Authored actual question/scene smoke. A real admitted EWT candidate is mandatory for projection."""
import argparse,hashlib,json,pathlib,subprocess
P=pathlib.Path; canon=lambda x:json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False).encode();raw=lambda x:hashlib.sha256(x.encode() if isinstance(x,str) else x).hexdigest();jd=lambda x:raw(canon(x));sha=lambda p:raw(p.read_bytes())
def run(b,db,o):
 o.mkdir(exist_ok=False,parents=True);b=str(b.resolve());db=db.resolve();i=0
 def call(op,**kw):
  nonlocal i;i+=1;p=o/f'{i:02}-{op}.json';req={'op':op,**kw};p.with_suffix('.request.json').write_bytes(canon(req));r=subprocess.run([b,str(db),'serve'],input=canon(req)+b'\n',capture_output=True,timeout=90);assert r.returncode==0 and len(r.stdout.splitlines())==1;d=json.loads(r.stdout);p.write_bytes(canon(d));assert d['ok'],d.get('error');return d['result']
 def files():return {str(p.relative_to(db.parent)):sha(p) for p in db.parent.rglob('*') if p.is_file() and not p.name.endswith('.idea.lock')}
 before=files();positive=None;statuses=[]
 for q in ['How many objects are there?','How many things are there?','How many items are there?']:
  s=call('nat-count-question-syntax-propose',question=q);statuses.append({'question':q,'status':s['status'],'candidates':len(s['candidates'])});
  if s['status']=='syntax_candidates_require_attestation' and len(s['candidates'])==1 and positive is None:positive=(q,s['candidates'][0])
 out={'authored_only':True,'syntax_statuses':statuses,'actual_scene_projection':False,'human_semantics_acquired':False,'labels_seen':False}
 if positive:
  q,c=positive;attrs=c['projection']['restrictor_attributes'];shape=next((x['value'] for x in attrs if x['kind']=='shape'),'cube');color=next((x['value'] for x in attrs if x['kind']=='color'),'red');objs=[dict(shape=shape,color=color,size='small',material='rubber'),dict(shape=shape,color=color,size='large',material='metal')];source=dict(source_id='authored-a9p-question-http-smoke',source_kind='authored_development_control',artifact_sha256=raw('authored-a9p-question-artifact'),license_sha256=raw('authored-a9p-question-license'),row_sha256=raw('authored-a9p-question-row'),group_sha256=raw('authored-a9p-question-group'),question_sha256=raw(q),objects_sha256=jd(objs),source_scene_sha256=jd({'authored_objects':objs}),candidate_id=c['candidate_id'],construction_id=c['construction_id'],scope='whole_scene',membership_contract='clevr_literal_shape_color_v1',complete_scene_attested=True,whole_scene_scope_attested=True,literal_membership_attested=True,attestation_sha256=raw('authored-a9p-question-attested'))
  req=dict(question=q,candidate_id=c['candidate_id'],objects=objs,source=source);p=call('nat-count-question-scene-project',request=req);assert p['status']=='conditional_complete_question_count_world_verified' and p['count']==2 and p['label_seen']==False and p['answer_token_interpreted']==False and p['measurement_written']==False;v=call('nat-count-question-scene-verify',request=req,receipt=p);assert v['status']=='verified_exact_conditional_question_count_projection';out.update(actual_scene_projection=True,verified_count=2,exact_replay_verified=True)
 assert files()==before;out['physical_companions_unchanged']=True;(o/'SUMMARY.json').write_bytes(canon(out));print(json.dumps(out))
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('binary',type=P);p.add_argument('db',type=P);p.add_argument('out',type=P);a=p.parse_args();run(a.binary,a.db,a.out)
