//! Finite R5 controller over current, replayed A8 scene and teacher observations.
//! The policy is conditional on caller-attested field observations and labels.
//! No target scope is accepted as input; no semantic binding or graph write.
use super::{Res,Store,sha,valid_id};
use super::evidence::{Assessment,Entity,Event,Extent,Record,RecordId,Status,Time,Truth,World};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const SCOPES:[&str;6]=["whole_existing","whole_visible","referenced_box_existing",
 "referenced_box_visible","referenced_group_existing","referenced_group_visible"];
const LABEL:&str="a9t-scope-teacher-observation-v1";
const PRED:&str="a9t-scope-teacher-response";
const MAX_CASES:usize=64;
const CAP:usize=4;
type Ids=BTreeSet<String>;

#[derive(Debug,Clone,Copy,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
enum Mode{Count,JointBool}
#[derive(Debug,Clone,Copy,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(untagged)]
enum Answer{Count(u8),Bool(bool)}
#[derive(Debug,Deserialize)]
#[serde(deny_unknown_fields)]
struct Request{construction_id:String,mode:Mode,teacher_ledger:String,
 training:Vec<Value>,pool:Vec<Value>,application:Option<Value>}
#[derive(Debug,Deserialize)]
#[serde(deny_unknown_fields)]
struct Label{schema:String,source_id:String,source_kind:String,construction_id:String,
 mode:Mode,scene_request_sha256:String,scene_receipt_id:String,answer:Answer,
 artifact_sha256:String,row_sha256:String,group_sha256:String,license_sha256:String,
 authority_receipt_sha256:String}
fn hash_ok(x:&str)->bool{x.len()==64&&x.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn str_at<'a>(v:&'a Value,k:&str)->Res<&'a str>{v[k].as_str().ok_or_else(||format!("missing scope field {k}").into())}
fn ids(v:&Value)->Res<Ids>{
 let xs:Vec<String>=serde_json::from_value(v.clone())?;
 let n=xs.len();let set=xs.into_iter().collect::<Ids>();
 if set.len()!=n{return Err("repeated object identity".into())}Ok(set)
}
#[derive(Debug,Clone,Copy,Serialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="snake_case",tag="op",content="arg")]
enum Nat{Count,Const(bool),Eq(u8),Lt(u8),Le(u8),Gt(u8),Ge(u8)}
impl Nat{
 fn run(self,n:u8)->Answer{
  match self{Self::Count=>Answer::Count(n),Self::Const(x)=>Answer::Bool(x),
    Self::Eq(k)=>Answer::Bool(n==k),Self::Lt(k)=>Answer::Bool(n<k),Self::Le(k)=>Answer::Bool(n<=k),
    Self::Gt(k)=>Answer::Bool(n>k),Self::Ge(k)=>Answer::Bool(n>=k)}
 }
}
#[derive(Clone,Copy,Debug,Serialize,PartialEq,Eq)]
struct Program{scope:usize,numeric:Nat}
fn catalogue(mode:Mode)->Vec<Program>{
 let ops=if mode==Mode::Count{vec![Nat::Count]}else{
  let mut raw=vec![Nat::Const(false),Nat::Const(true)];
  for k in 0..=4{raw.extend([Nat::Eq(k),Nat::Lt(k),Nat::Le(k),Nat::Gt(k),Nat::Ge(k)]);}
  let mut classes=BTreeMap::new();
  for a in raw{let table:[Answer;5]=std::array::from_fn(|i|a.run(i as u8));classes.entry(table).or_insert(a);}
  classes.into_values().collect()
 };
 (0..6).flat_map(|scope|ops.iter().map(move|&numeric|Program{scope,numeric})).collect()
}
fn program_json(p:Program)->Value{json!({"scope_candidate":SCOPES[p.scope],"numeric":p.numeric})}
fn members(proj:&Value,scope:usize)->Res<Option<Ids>>{
 if proj["conditional_candidate_evidence_ready"][SCOPES[scope]]!=true{return Ok(None)}
 let literal=ids(&proj["literal_member_ids"])?;
 let extent=match scope/2{
  0=>ids(&proj["present_ids"])?,
  1=>{let b=str_at(&proj["box_reference"],"unique_attested_candidate_id")?;ids(&proj["box_members"][b])?},
  _=>{let g=str_at(&proj["group_reference"],"unique_attested_candidate_id")?;ids(&proj["groups"][g]["known_member_ids"])?},
 };
 let visible=ids(&proj["visible_present_ids"])?;
 let mut out:Ids=literal.intersection(&extent).cloned().collect();
 if scope%2==1{out=out.intersection(&visible).cloned().collect();}
 let independent:Ids=ids(&proj["present_ids"])?.into_iter().filter(|id|literal.contains(id)&&extent.contains(id)&&(scope%2==0||visible.contains(id))).collect();
 if independent!=out{return Err("independent scope set replay mismatch".into())}
 Ok(Some(out))
}
struct Scene{request:Value,receipt:Value,groups:BTreeSet<String>,kind:String,counts:[Option<u8>;6]}
impl Scene{
 fn load(store:&Store,request:Value)->Res<Self>{
  let receipt=store.scope_neutral_scene_project(request.clone())?;
  if receipt["status"]!="conditional_scope_neutral_literal_evidence_ready"||
     receipt["source_authentication_independently_verified"]!=false||
     receipt["human_semantics_acquired"]!=false||receipt["semantic_scope_resolved"]!=false||
     receipt["a8_scope_witness_replayed"]!=true{return Err("scene evidence incomplete or contradictory".into())}
  let proj=&receipt["projection"];
  if ids(&proj["present_ids"])?.len()>CAP{return Err("scene outside R5 count bound".into())}
  let mut counts=[None;6];
  for (i,c) in counts.iter_mut().enumerate(){*c=members(proj,i)?.map(|s|s.len()as u8);}
  let pairs:Vec<[String;2]>=serde_json::from_value(receipt["source_groups"].clone())?;
  let groups:BTreeSet<String>=pairs.into_iter().map(|p|p[1].clone()).collect();
  let kinds:Vec<String>=serde_json::from_value(receipt["source_kinds"].clone())?;
  if groups.is_empty()||kinds.len()!=1{return Err("scene missing exact source group/kind".into())}
  Ok(Self{request,receipt,groups,kind:kinds[0].clone(),counts})
 }
 fn summary(&self)->Value{
  json!({"request_sha256":self.receipt["request_sha256"],"scene_receipt_id":self.receipt["receipt_id"],
  "scene_revision_sha256":self.receipt["ledger_revision_sha256"],"scene_source_groups":self.receipt["source_groups"],
  "counts":self.counts,"source_kind":self.kind})
 }
 fn event(&self,construction:&str)->Res<Event>{
  Ok(Event{world:World(str_at(&self.request,"world")?.into()),predicate:PRED.into(),
   agent:Entity(construction.into()),theme:Entity(format!("scene-{}",str_at(&self.receipt,"request_sha256")?)),
   time:Time(str_at(&self.request,"time_id")?.into()),recipient:Some(Entity(str_at(&self.request,"observer_id")?.into()))})
 }
}
fn valid_answer(mode:Mode,a:Answer)->bool{
 matches!((mode,a),(Mode::Count,Answer::Count(0..=4))|(Mode::JointBool,Answer::Bool(_)))
}
fn independently_active(records:&[Record],e:&Event)->(Vec<RecordId>,Vec<RecordId>){
 let old: BTreeSet<_>=records.iter().filter_map(|r|if let Record::Supersession{old,..}=r{Some(*old)}else{None}).collect();
 let mut pos=vec![];let mut neg=vec![];
 for(i,r)in records.iter().enumerate(){
  if let Record::Observed(o)=r{if &o.event==e&&!old.contains(&RecordId(i)){
   match o.truth{Truth::Positive=>pos.push(RecordId(i)),Truth::Negative=>neg.push(RecordId(i))}
  }}
 }(pos,neg)
}
fn label(store:&Store,r:&Request,scene:&Scene,view:&Value,records:&[Record])->Res<(Option<Answer>,Value)>{
 let event=scene.event(&r.construction_id)?;
 let assessed=store.evidence_assess(&r.teacher_ledger,serde_json::to_value(&event)?)?;
 let a:Assessment=serde_json::from_value(assessed["assessment"].clone())?;
 let(pos,neg)=independently_active(records,&event);
 let status=match (pos.is_empty(),neg.is_empty()){(true,true)=>Status::Unknown,(false,true)=>Status::Supported,(true,false)=>Status::Refuted,(false,false)=>Status::Conflict};
 if view["revision_digest"]!=assessed["revision_digest"]||a.revision!=records.len()||
 a.positive!=pos||a.negative!=neg||a.status!=status{return Err("teacher ledger independent replay mismatch".into())}
 let mut witnesses=vec![];let mut answers=BTreeSet::new();let mut seen=BTreeSet::new();
 for index in pos{
  let Record::Observed(o)=&records[index.0]else{return Err("teacher observation absent".into())};
  if o.extent!=Extent::WitnessedOccurrence||o.artifact!=LABEL{return Err("wrong teacher observation type".into())}
  let key=format!("evidence:{}:artifact:{}",r.teacher_ledger,o.artifact_digest);
  let a=store.book.get(&key).ok_or("teacher artifact absent")?;
  let payload=a.value["payload"].as_str().ok_or("teacher artifact payload absent")?;
  if payload.len()>16*1024||a.kind!="IdeaEvidenceArtifact"||raw_sha(payload)!=o.artifact_digest{return Err("teacher artifact integrity/bound".into())}
  let p:Label=serde_json::from_str(payload)?;
  if p.schema!=LABEL||p.source_id!=o.source||p.source_kind!=scene.kind||
   p.construction_id!=r.construction_id||p.mode!=r.mode||
   p.scene_request_sha256!=scene.receipt["request_sha256"]||p.scene_receipt_id!=scene.receipt["receipt_id"]||
   !scene.groups.contains(&p.group_sha256)||o.evidence_locator!=format!("a9t-teacher-row-{}",p.row_sha256)||
   !valid_answer(r.mode,p.answer)||
   [&p.artifact_sha256,&p.row_sha256,&p.group_sha256,&p.license_sha256,&p.authority_receipt_sha256].into_iter().any(|s|!hash_ok(s))||
   !seen.insert((p.artifact_sha256.clone(),p.row_sha256.clone()))
   {return Err("teacher label scene, group, revision or provenance mismatch".into())}
  let (si,s)=records.iter().enumerate().find(|(_,s)|matches!(s,Record::Source(q) if q.id==o.source&&q.world==event.world)).ok_or("teacher registered source absent")?;
  if scene.receipt["witnesses"].as_array().ok_or("scene witnesses absent")?.iter().any(|w|w["lineage"]["source_id"]==o.source){
   return Err("teacher and scene source must be distinct declared identities".into())
  }
  answers.insert(p.answer);
  witnesses.push(json!({"index":index.0,"source_index":si,"source_sha256":sha(s)?,
  "observation_sha256":sha(&records[index.0])?,"artifact_digest":o.artifact_digest,
  "group_sha256":p.group_sha256,"artifact_sha256":p.artifact_sha256,"row_sha256":p.row_sha256,
  "license_sha256":p.license_sha256,"authority_receipt_sha256":p.authority_receipt_sha256,"answer":p.answer}));
 }
 let exactly=if status==Status::Supported&&answers.len()==1{answers.first().copied()}else{None};
 Ok((exactly,json!({"event":event,"assessment":a,"witnesses":witnesses,"answer":exactly,
 "teacher_status":if answers.len()>1{"contradictory_labels"}else{match status{Status::Unknown=>"unknown",Status::Supported=>"supported",Status::Refuted=>"refuted",Status::Conflict=>"conflict"}}})))
}
impl Store{
 pub fn scope_controller_run(&self,request:Value)->Res<Value>{
  if serde_json::to_vec(&request)?.len()>128*1024{return Err("scope controller input bound".into())}
  let r:Request=serde_json::from_value(request.clone())?;
  valid_id(&r.construction_id)?;valid_id(&r.teacher_ledger)?;
  if !r.teacher_ledger.starts_with("a9t-scope-teacher-")||r.training.len()+r.pool.len()>MAX_CASES||
    r.training.is_empty()&&r.pool.is_empty(){return Err("scope controller ledger/case bound".into())}
  let prefix=format!("evidence:{}:r:",r.teacher_ledger);
  if self.book.range(prefix.clone()..).take_while(|(k,_)|k.starts_with(&prefix)).take(513).count()>512{
   return Err("teacher ledger bound".into())
  }
  let hp=format!("evidence:{}:hypotheses:",r.teacher_ledger);
  if self.book.range(hp.clone()..).next().is_some_and(|(k,_)|k.starts_with(&hp)){return Err("dedicated teacher ledger cannot contain hypothesis sets".into())}
  let ap=format!("evidence:{}:artifact:",r.teacher_ledger);
  let mut total=0usize;let mut n=0usize;
  for (_,v) in self.book.range(ap.clone()..).take_while(|(k,_)|k.starts_with(&ap)){
   n+=1;let len=v.value["payload"].as_str().ok_or("teacher artifact payload absent")?.len();
   total=total.checked_add(len).ok_or("teacher artifact aggregate overflow")?;
   if n>512||len>16*1024||total>4*1024*1024{return Err("teacher artifact aggregate bound".into())}
  }
  let view=self.evidence_view(&r.teacher_ledger)?;
  if view["schema"]!="a8-v1"||view["source_attestation"]!="caller_supplied_not_independently_authenticated"{return Err("teacher ledger origin contract".into())}
  let records:Vec<Record>=serde_json::from_value(view["records"].clone())?;
  if records.iter().any(|v|!matches!(v,Record::Source(_)|Record::Observed(_)|Record::Supersession{..})){return Err("non-observation teacher records prohibited".into())}
  let mut training=vec![];let mut pool=vec![];let mut seen=BTreeSet::new();let mut groups=BTreeSet::new();
  let mut kind:Option<String>=None;let mut literal:Option<Value>=None;
  for (inputs,output) in [(&r.training,&mut training),(&r.pool,&mut pool)]{
   for req in inputs{
    if req["ledger"]==r.teacher_ledger{return Err("scene and teacher ledgers must be separate".into())}
    let s=Scene::load(self,req.clone())?;
    if s.counts.iter().any(Option::is_none){return Err("all six acquisition scopes require complete evidence".into())}
    if !seen.insert(str_at(&s.receipt,"request_sha256")?.to_owned())||!groups.is_disjoint(&s.groups){
     return Err("repeat case or overlapping declared source groups".into())
    }
    groups.extend(s.groups.iter().cloned());
    if kind.as_ref().is_some_and(|k|k!=&s.kind)||literal.as_ref().is_some_and(|x|x!=&req["literal"]){return Err("mixed declared source kind or literal acquisition contract".into())}
    kind=Some(s.kind.clone());literal=Some(req["literal"].clone());
    output.push(s);
   }
  }
  let cat=catalogue(r.mode);let mut remaining=cat.clone();let mut labeled=vec![];let mut blockage=false;let mut answer_set=BTreeSet::new();
  let mut distinct_designs=BTreeSet::new();let mut labeled_counts=vec![];
  for s in &training{
   let(a,e)=label(self,&r,s,&view,&records)?;
   if let Some(a)=a{remaining.retain(|p|p.numeric.run(s.counts[p.scope].unwrap())==a);
    distinct_designs.insert(s.counts);answer_set.insert(a);labeled_counts.push(s.counts);
   }else{blockage=true;}
   labeled.push(json!({"scene":s.summary(),"label":e}));
  }
  let ready=!blockage&&remaining.len()==1&&distinct_designs.len()>=3&&answer_set.len()>=2&&
    labeled_counts.iter().any(|c|c[remaining[0].scope]==Some(0));
  let status=if blockage{"abstain_unresolved_or_conflicting_teacher_response"}
   else if remaining.is_empty(){"abstain_no_compatible_program"}
   else if ready{"conditional_finite_policy_ready"}else{"abstain_underdetermined_or_insufficient_distinct_designs"};
  // Only actual stored scene observations constitute the pool. Read no pool
  // response payload: any current label occurrence excludes it before selection.
  let mut choices=vec![];let mut candidates=vec![];
  for (i,s) in pool.iter().enumerate(){
   let e=s.event(&r.construction_id)?;let(pos,neg)=independently_active(&records,&e);
   let eligible=pos.is_empty()&&neg.is_empty();
   let mut partition=BTreeMap::<Answer,usize>::new();
   for p in &remaining{*partition.entry(p.numeric.run(s.counts[p.scope].unwrap())).or_default()+=1;}
   let elim=remaining.len().saturating_sub(partition.values().max().copied().unwrap_or(0));
   let support=if remaining.len()==1&&!distinct_designs.contains(&s.counts){
    let p=remaining[0];let n=s.counts[p.scope].unwrap();
    if n==0&&!labeled_counts.iter().any(|c|c[p.scope]==Some(0)){3}
    else if !answer_set.contains(&p.numeric.run(n)){2}else if distinct_designs.len()<3{1}else{0}
   }else{0};
   candidates.push(json!({"scene":s.summary(),"eligible_unobserved":eligible,
     "partitions":partition.iter().map(|(a,n)|json!({"answer":a,"programs":n})).collect::<Vec<_>>(),
     "worst_case_elimination":elim,"corroboration_priority":support}));
   if eligible&&(elim>0||support>0){choices.push((std::cmp::Reverse(elim),std::cmp::Reverse(support),i))}
  }
  choices.sort();let next=if !ready&&!blockage&&!remaining.is_empty(){
   choices.first().map(|(_,_,i)|json!({"pool_index":i,"scene":pool[*i].summary()}))
  }else{None};
  let application=if let Some(req)=&r.application{
   if !ready{json!({"status":"abstain_no_current_policy"})}
   else{
    if req["ledger"]==r.teacher_ledger||literal.as_ref()!=Some(&req["literal"]){return Err("application literal or ledger contract mismatch".into())}
    match Scene::load(self,req.clone()){
     Ok(s) if kind.as_ref()==Some(&s.kind)=>{
      let p=remaining[0];match members(&s.receipt["projection"],p.scope)?{
       Some(m)=>json!({"status":"conditional_finite_policy_application","scene":s.summary(),"members":m,"conditional_answer":p.numeric.run(m.len() as u8)}),
       None=>json!({"status":"abstain_application_scope_evidence_incomplete","scene":s.summary()})
      }
     },
     _=>json!({"status":"abstain_application_scene_evidence_incomplete_or_conflicting"})
    }
   }
  }else{Value::Null};
  let mut out=json!({"schema":"idea-a9t-scope-controller-v1","status":status,"request_sha256":sha(&request)?,
   "teacher_revision":view["revision"],"teacher_revision_sha256":view["revision_digest"],"mode":r.mode,
   "catalogue_program_count":cat.len(),"catalogue_sha256":sha(&cat)?,"remaining_programs":remaining.into_iter().map(program_json).collect::<Vec<_>>(),
   "training":labeled,"distinct_design_count":distinct_designs.len(),"distinct_response_count":answer_set.len(),
   "policy_ready":ready,"pool":candidates,"next":next,"application":application,
   "source_authentication_independently_verified":false,"source_completeness_independently_verified":false,
   "source_group_independence_authenticated":false,"teacher_response_authenticity_authenticated":false,
   "semantic_scope_resolved":false,"human_semantics_acquired":false,"world_commitment":false,"graph_written":false});
  out["receipt_id"]=json!(format!("a9t-scope-{}",sha(&out)?));
  if serde_json::to_vec(&out)?.len()>2*1024*1024{return Err("scope controller receipt bound".into())}
  Ok(out)
 }
 pub fn scope_controller_verify(&self,request:Value,receipt:Value)->Res<Value>{
  if serde_json::to_vec(&receipt)?.len()>2*1024*1024||self.scope_controller_run(request)?!=receipt{return Err("current exact scope controller receipt mismatch".into())}
  Ok(json!({"status":"verified_exact_current_scope_controller_receipt","receipt_id":receipt["receipt_id"],
   "human_semantics_acquired":false,"semantic_scope_resolved":false,"graph_written":false}))
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 use std::{path::PathBuf,time::{SystemTime,UNIX_EPOCH}};
 const T:&str="a9t-scope-teacher-authored";
 const C:&str="opaque-authored-control";
 struct Tmp(PathBuf);
 impl Tmp{fn new()->Self{let p=std::env::temp_dir().join(format!("idea-a9t-scope-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));std::fs::create_dir(&p).unwrap();Self(p)}}
 impl Drop for Tmp{fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
 fn observe(s:&mut Store,ledger:&str,event:Value,src:&str,artifact:&str,locator:String,p:Value,old:Option<usize>)->usize{
  let payload=serde_json::to_string(&p).unwrap();let digest=raw_sha(&payload);
  let o=json!({"source":src,"artifact":artifact,"artifact_digest":digest,"evidence_locator":locator,
   "event":event,"truth":"Positive","extent":"WitnessedOccurrence"});
  let a=json!({"payload":payload,"digest":digest});
  let m=if let Some(i)=old{json!({"op":"correct","old":i,"replacement":o,"artifact":a,"reason":"authored corrected observation"})}
   else{json!({"op":"observe","observation":o,"artifact":a})};
  s.evidence_apply(ledger,m).unwrap()["revision"].as_u64().unwrap() as usize-1
 }
 fn source(s:&mut Store,ledger:&str,id:&str){
  s.evidence_apply(ledger,json!({"op":"source","source":{"id":id,"world":"w","attestation":"author fixture only"}})).unwrap();
 }
 fn make_scene(s:&mut Store,name:&str,cells:&[(bool,bool,bool)],group:&str,ambiguity:bool)->Value{
  let ledger=format!("a9s-scope-{name}");
  s.evidence_init(&ledger).unwrap();source(s,&ledger,"scene-source");
  let items=(0..cells.len()).map(|i|format!("obj-{i}")).collect::<Vec<_>>();
  let layout=json!({"object_ids":items,"box_ids":["left","right"]});
  let scene_hash=sha(&layout).unwrap();let group_hash=raw_sha(group);
  let r=json!({"ledger":ledger,"world":"w","scene_id":name,"observer_id":"observer","time_id":"time",
   "context_sha256":raw_sha("context"),"raw_scene_sha256":scene_hash,"literal":{"shape":"circle","color":"Black"}});
  let objects=cells.iter().enumerate().map(|(i,(b,_,v))|json!({"object_id":items[i],"exists":true,"shape":"circle","color":"Black","visible":v,
   "box_assignment":{"kind":"box","id":if *b{"left"}else{"right"}}})).collect::<Vec<_>>();
  let members=cells.iter().enumerate().filter(|(_,(_,g,_))|*g).map(|(i,_)|items[i].clone()).collect::<Vec<_>>();
  let mut l=layout;l["kind"]=json!("explicit_identities");
  let p=json!({"schema":"idea-a9s-scope-neutral-observation-packet-v1","world":"w","scene_id":name,"observer_id":"observer","time_id":"time",
   "context_sha256":r["context_sha256"],"raw_scene_sha256":scene_hash,"lineage":{"source_id":"scene-source","source_kind":"authored_development_control",
    "artifact_sha256":raw_sha("scene-artifact"),"license_sha256":raw_sha("authored"),"row_sha256":raw_sha(name),"group_sha256":group_hash,"authority_receipt_sha256":raw_sha("authored authority")},
   "layout":l,"inventory":{"complete":true,"present_ids":items},"objects":objects,
   "groups":[{"group_id":"g","complete_member_ids":members,"memberships":[]}],"complete_box_catalog":["left","right"],
   "box_reference":{"complete":true,"candidates":if ambiguity{json!(["left","right"])}else{json!(["left"])}},
   "group_reference":{"complete":true,"candidates":["g"]}});
  let e=json!({"world":"w","predicate":"a9s-scope-neutral-scene-observation","agent":name,
   "theme":format!("context-{}",r["context_sha256"].as_str().unwrap()),"time":"time","recipient":"observer"});
  observe(s,&ledger,e,"scene-source","idea-a9s-scope-neutral-observation-packet-v1",format!("a9s-scope-row-{}",raw_sha(name)),p,None);
  r
 }
 fn put_label(s:&mut Store,req:&Value,answer:Value,row:&str,old:Option<usize>)->usize{
  put_mode_label(s,req,answer,row,old,"count")
 }
 fn put_mode_label(s:&mut Store,req:&Value,answer:Value,row:&str,old:Option<usize>,mode:&str)->usize{
  let scene=Scene::load(s,req.clone()).unwrap();
  let hash=raw_sha(row);
  let p=json!({"schema":LABEL,"source_id":"teacher","source_kind":"authored_development_control",
   "construction_id":C,"mode":mode,"scene_request_sha256":scene.receipt["request_sha256"],
   "scene_receipt_id":scene.receipt["receipt_id"],"answer":answer,"artifact_sha256":raw_sha("teacher-artifact"),
   "license_sha256":raw_sha("authored"),"row_sha256":hash,"group_sha256":scene.groups.first().unwrap(),"authority_receipt_sha256":raw_sha("teacher authored")});
  observe(s,T,serde_json::to_value(scene.event(C).unwrap()).unwrap(),"teacher",LABEL,format!("a9t-teacher-row-{hash}"),p,old)
 }
 fn request(training:Vec<Value>,pool:Vec<Value>,application:Option<Value>)->Value{
  json!({"construction_id":C,"mode":"count","teacher_ledger":T,"training":training,"pool":pool,"application":application})
 }
 #[test]
 fn real_store_current_revision_acquisition_selection_and_application(){
  let tmp=Tmp::new();let db=tmp.0.join("idea.grafeo");let mut s=Store::open(&db).unwrap();
  s.evidence_init(T).unwrap();source(&mut s,T,"teacher");
  let a=make_scene(&mut s,"zero",&[],"a",false);
  let b=make_scene(&mut s,"two",&[(true,false,false),(false,true,true)],"b",false);
  let c=make_scene(&mut s,"one",&[(false,false,false)],"c",false);
  let d=make_scene(&mut s,"apply",&[(true,true,true),(false,false,false),(false,false,true)],"d",true);
  let q=request(vec![],vec![a.clone(),b.clone(),c.clone()],None);
  let out=s.scope_controller_run(q.clone()).unwrap();
  assert_eq!(out["catalogue_program_count"],6);assert!(out["next"].is_object());assert_eq!(out["policy_ready"],false);
  put_label(&mut s,&a,json!(0),"zero",None);put_label(&mut s,&b,json!(2),"two",None);
  let q=request(vec![a.clone(),b.clone()],vec![c.clone()],None);
  let out=s.scope_controller_run(q).unwrap();assert_eq!(out["remaining_programs"].as_array().unwrap().len(),1);assert_eq!(out["policy_ready"],false);assert!(out["next"].is_object());
  let old=put_label(&mut s,&c,json!(1),"one",None);
  let q=request(vec![a.clone(),b.clone(),c.clone()],vec![],Some(d));
  let before=s.evidence_view(T).unwrap();let out=s.scope_controller_run(q.clone()).unwrap();
  assert_eq!(out["policy_ready"],true);assert_eq!(out["application"]["conditional_answer"],3);
  assert_eq!(out["remaining_programs"][0]["scope_candidate"],"whole_existing");assert_eq!(out["human_semantics_acquired"],false);assert_eq!(out["semantic_scope_resolved"],false);
  assert_eq!(s.evidence_view(T).unwrap(),before);
  s.close().unwrap();let mut s=Store::open(&db).unwrap();
  assert_eq!(s.scope_controller_run(q.clone()).unwrap(),out);
  assert!(s.scope_controller_verify(q.clone(),out.clone()).is_ok());
  let mut tampered=out.clone();tampered["application"]["conditional_answer"]=json!(2);assert!(s.scope_controller_verify(q.clone(),tampered).is_err());
  put_label(&mut s,&c,json!(0),"one-fixed",Some(old));
  let changed=s.scope_controller_run(q.clone()).unwrap();assert_eq!(changed["policy_ready"],false);
  assert!(s.scope_controller_verify(q,out).is_err());s.close().unwrap();
 }
 #[test]
 fn actual_store_distinct_group_conflict_and_ambiguity_refusals(){
  let tmp=Tmp::new();let db=tmp.0.join("idea.grafeo");let mut s=Store::open(&db).unwrap();
  s.evidence_init(T).unwrap();source(&mut s,T,"teacher");
  let a=make_scene(&mut s,"a",&[(true,false,false)],"shared",false);
  let b=make_scene(&mut s,"b",&[(false,true,true)],"shared",false);
  assert!(s.scope_controller_run(request(vec![],vec![a.clone(),b],None)).is_err());
  let amb=make_scene(&mut s,"amb",&[(true,true,true)],"amb",true);
  assert!(s.scope_controller_run(request(vec![],vec![amb],None)).is_err());
  put_label(&mut s,&a,json!(1),"a1",None);put_label(&mut s,&a,json!(0),"a2",None);
  let out=s.scope_controller_run(request(vec![a],vec![],None)).unwrap();
  assert_eq!(out["status"],"abstain_unresolved_or_conflicting_teacher_response");assert_eq!(out["policy_ready"],false);assert!(out["next"].is_null());
  s.close().unwrap();
 }
 #[test]
 fn actual_store_joint_bool_acquires_scope_and_numeric_truth_table(){
  let tmp=Tmp::new();let db=tmp.0.join("idea.grafeo");let mut s=Store::open(&db).unwrap();
  s.evidence_init(T).unwrap();source(&mut s,T,"teacher");
  let mut scenes=vec![];
  for n in 0..=4{
   let name=format!("joint-{n}");let cells=vec![(false,false,false);n];
   let scene=make_scene(&mut s,&name,&cells,&name,false);
   put_mode_label(&mut s,&scene,json!(n==2),&name,None,"joint_bool");scenes.push(scene);
  }
  let app=make_scene(&mut s,"joint-apply",&[(true,true,true),(false,false,false)],"joint-app",false);
  let mut q=request(scenes,vec![],Some(app));q["mode"]=json!("joint_bool");
  let out=s.scope_controller_run(q.clone()).unwrap();
  assert_eq!(out["catalogue_program_count"],78);
  assert_eq!(out["policy_ready"],true);assert_eq!(out["remaining_programs"][0]["scope_candidate"],"whole_existing");
  assert_eq!(out["remaining_programs"][0]["numeric"],json!({"op":"eq","arg":2}));
  assert_eq!(out["application"]["conditional_answer"],true);
  s.close().unwrap();let s=Store::open(&db).unwrap();assert_eq!(s.scope_controller_run(q).unwrap(),out);s.close().unwrap();
 }
 #[test]
 fn finite_numeric_classes_and_scope_counts(){
  assert_eq!(catalogue(Mode::Count).len(),6);assert_eq!(catalogue(Mode::JointBool).len(),78);
 }
}
