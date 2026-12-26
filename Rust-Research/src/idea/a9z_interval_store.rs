//! STAGED canonical Store adapter. Do not copy into canonical application
//! while A9y candidate freeze active. Requires staged core/evidence modules
//! plus the separate A9y live source-pin extension. Only actual Store may
//! construct evidence/scope pins; callers never supply projected scenes.
use super::{Store,Book,Record as GraphRecord,Res,rec,sha,valid_id};
use super::a9z_interval_core as core;
use super::a9z_interval_evidence as evidence;
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Sha256,Digest};
use std::collections::{BTreeMap,BTreeSet};
const MAX_EVENTS:usize=64;
const MAX_TEACHER_BYTES:usize=16384;
const MAX_VERIFY_RECEIPT_BYTES:usize=3*1024*1024;

// Pin only exact serialized authenticated projections. The evidence module
// intentionally does not Deserialize ProjectedScene from untrusted JSON.
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct ScenePin {ledger:String,world:String,revision:usize,revision_digest:String,scene_digest:String,projected:Value}
impl ScenePin {
 fn new(s:&evidence::ProjectedScene)->Res<Self>{
  Ok(Self{ledger:s.ledger().into(),world:s.manifest().world.clone(),revision:s.revision(),revision_digest:s.revision_digest().into(),scene_digest:s.scene_digest().into(),projected:serde_json::to_value(s)?})
 }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Root {source_id:String,source_pin:Value,models:Vec<core::SourceModel>,operators:Vec<core::Operator>,raw:String,scene:ScenePin,binding_inventory:core::BindingInventory,binding:core::BoundFrame,scope:core::VerifiedScope,initial_signature:core::Signature,hypotheses:Vec<core::Hypothesis>,pool_sha256:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Teacher {id:String,payload:String,sha256:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Request {ledger:String,world:String,raw:String,label:Option<bool>,teacher:Teacher,#[serde(default)] supersedes:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Entry {request:Request,scene:ScenePin,binding_inventory:core::BindingInventory,binding:core::BoundFrame,scope:core::VerifiedScope,world_signature:core::Signature,index:usize,challenge:bool,prior_learning_sha256:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Activation {version:usize,through_events:usize,root_sha256:String,history_sha256:String,operator_sha256:String,learning:core::Learning}
struct Loaded {root:Root,entries:Vec<Entry>,activations:Vec<Activation>}
fn root_key(id:&str)->String{format!("a9z-interval:{id}")}
fn entry_key(id:&str,n:usize)->String{format!("{}:obs:{n:08}",root_key(id))}
fn activation_key(id:&str,n:usize)->String{format!("{}:activation:{n:08}",root_key(id))}
fn ledger_key(s:&ScenePin)->String{format!("evidence:{}",s.ledger)}
fn scene_links(s:&ScenePin,links:&mut BTreeMap<String,String>)->Res<()>{
 let records=s.projected["evidence"].as_array().ok_or("A9z missing exact scene evidence")?;
 for(i,r)in records.iter().enumerate(){
  let n=r["record_id"].as_u64().ok_or("A9z invalid evidence record id")?;
  links.insert(format!("OBSERVED_WITNESS_{i:03}"),format!("evidence:{}:r:{n:08}",s.ledger));
 }
 Ok(())
}
fn root_record(r:&Root)->Res<GraphRecord>{
 let mut links=BTreeMap::new();links.insert("GROUNDED_LEDGER".into(),ledger_key(&r.scene));
 links.insert("SOURCE_POLICY".into(),r.source_pin["activation_key"].as_str().ok_or("A9z source policy activation key missing")?.to_string());
 for(i,op)in r.operators.iter().enumerate(){
  let target=if let Some(id)=op.id.strip_prefix("a9j:"){format!("procedural-acquisition:{id}")}
  else if let Some(id)=op.id.strip_prefix("a9l:"){format!("procedure-library:{id}")}
  else{return Err("A9z unknown operator source namespace".into())};
  links.insert(format!("ACQUIRED_OPERATOR_{i:03}"),target);
 }
 scene_links(&r.scene,&mut links)?;
 Ok(GraphRecord{kind:"IdeaA9zIntervalInquiry".into(),value:serde_json::to_value(r)?,links})
}
fn entry_record(id:&str,n:usize,e:&Entry,prior:&[Entry])->Res<GraphRecord>{
 let root=root_key(id);let ledger=ledger_key(&e.scene);let prev=n.checked_sub(1).map(|i|entry_key(id,i));
 let supersedes=e.request.supersedes.as_ref().map(|t|prior.iter().position(|p|&p.request.teacher.id==t).map(|i|entry_key(id,i)).ok_or("A9z unknown superseded measurement")).transpose()?;
 let mut links=vec![("INTERVAL_INQUIRY",root.as_str()),("OBSERVATION_LEDGER",ledger.as_str())];
 if let Some(p)=prev.as_ref(){links.push(("PREVIOUS",p))}
 if let Some(p)=supersedes.as_ref(){links.push(("SUPERSEDES_MEASUREMENT",p))}
 let mut r=rec("IdeaA9zIntervalMeasurement",serde_json::to_value(e)?,&links);scene_links(&e.scene,&mut r.links)?;Ok(r)
}
fn activation_record(id:&str,p:&Activation)->Res<GraphRecord>{
 let root=root_key(id);let old=p.version.checked_sub(1).map(|i|activation_key(id,i));
 let last=p.through_events.checked_sub(1).map(|i|entry_key(id,i)).ok_or("A9z activation without measurements")?;
 let mut links=vec![("INTERVAL_INQUIRY",root.as_str()),("LAST_MEASUREMENT",last.as_str())];
 if let Some(o)=old.as_ref(){links.push(("REPLACES_ACTIVATION",o))}
 Ok(rec("IdeaA9zIntervalActivation",serde_json::to_value(p)?,&links))
}
fn current_active(entries:&[Entry])->Vec<&Entry>{
 let old=entries.iter().filter_map(|e|e.request.supersedes.as_deref()).collect::<BTreeSet<_>>();
 entries.iter().filter(|e|!old.contains(e.request.teacher.id.as_str())).collect()
}
fn learn(root:&Root,entries:&[Entry])->Result<core::Learning,String>{
 let m=current_active(entries).iter().map(|e|core::Measurement{index:e.index,label:e.request.label}).collect::<Vec<_>>();
 let mut l=core::replay_active_evidence(&root.hypotheses,&root.operators,&m)?;
 // Preserve total history budget even after supersession.
 if entries.len()>=MAX_EVENTS{l.next=None;l.eligible=l.both_polarities&&l.behavior_classes==1}
 Ok(l)
}
fn learning_digest(root:&Root,entries:&[Entry])->Res<String>{let v=match learn(root,entries){Ok(l)=>json!({"learning":l}),Err(e)=>json!({"refusal":e})};sha(&v)}
fn activation(root:&Root,entries:&[Entry],version:usize)->Res<Activation>{
 let l=learn(root,entries).map_err(|e|format!("A9z activation refused: {e}"))?;
 if !l.eligible||l.alive.is_empty()||l.behavior_classes!=1||l.next.is_some()||!l.both_polarities{return Err("A9z activation requires one resolved behavior class, exact attention completion and both outcomes".into())}
 Ok(Activation{version,through_events:entries.len(),root_sha256:sha(root)?,history_sha256:sha(&entries)?,operator_sha256:sha(&root.operators)?,learning:l})
}
fn teacher_validate(r:&Request,scene:&ScenePin)->Res<()>{
 valid_id(&r.teacher.id)?;
 if r.teacher.payload.len()>MAX_TEACHER_BYTES||format!("{:x}",Sha256::digest(r.teacher.payload.as_bytes()))!=r.teacher.sha256{return Err("A9z teacher payload digest or byte limit".into())}
 let v:Value=serde_json::from_str(&r.teacher.payload)?;
 let want=json!({"schema":"a9z-simulator-label-v1","raw":r.raw,"world":r.world,"ledger":r.ledger,"label":r.label,"scene_artifact_sha256":scene.scene_digest});
 if v!=want{return Err("A9z teacher artifact does not bind raw utterance, exact projected interval scene, label and locator".into())}Ok(())
}
fn source_data(pin:&Value,id:&str,current:&[core::Operator])->Res<Vec<core::SourceModel>>{
 if pin["schema"]!="idea-a9y-active-source-pin-v1"||pin["id"]!=id||serde_json::from_value::<Vec<core::Operator>>(pin["operators"].clone())?!=current{return Err("A9z active source operator pin mismatch".into())}
 let models:Vec<core::SourceModel>=serde_json::from_value(pin["models"].clone())?;
 if models.is_empty()||models.len()>core::MAX_MODELS{return Err("A9z source raw model inventory bound".into())}
 let raw_alive=pin["alive"].as_array().ok_or("A9z missing source raw alive inventory")?;
 if raw_alive.len()!=models.len(){return Err("A9z exact raw source model identity count mismatch".into())}
 for(s,m)in raw_alive.iter().zip(&models){if s["model"]!=serde_json::to_value(m)?{return Err("A9z exact raw source model identity mismatch".into())}}
 Ok(models)
}
fn aliases(scene:&evidence::ProjectedScene)->Res<Vec<core::Alias>>{
 scene.grounded_aliases()?.iter().map(|a| {
  let (kind,endpoints)=match a.kind{
   evidence::AliasKind::Class=>(core::AnchorKind::Class,None),
   evidence::AliasKind::Place=>(core::AnchorKind::Place,None),
   evidence::AliasKind::Interval=>{let i=scene.manifest().intervals.iter().find(|i|i.id==a.id).ok_or("A9z interval alias endpoint missing")?;(core::AnchorKind::Interval,Some([i.start,i.end]))},
  };
  Ok(core::Alias{phrase:a.text.clone(),identity:a.id.clone(),evidence_id:a.evidence_id.clone(),kind,endpoints})
 }).collect()
}
fn exact_binding(raw:&str,scene:&evidence::ProjectedScene)->Res<(core::BindingInventory,core::BoundFrame)>{
 let inventory=core::binding_inventory(raw,&aliases(scene)?)?;let binding=inventory.exact()?.clone();Ok((inventory,binding))
}
fn scope(scene:&evidence::ProjectedScene,b:&core::BoundFrame)->Res<core::VerifiedScope>{
 let objects:Vec<core::VerifiedIntervalObject>=serde_json::from_value(serde_json::to_value(scene.object_views(&b.class_id,&b.place_id,&b.interval_id)?)?)?;
 let exact=scene.manifest().intervals.iter().find(|i|i.id==b.interval_id).ok_or("A9z no bound interval")?;
 if b.endpoints!=[exact.start,exact.end]{return Err("A9z exact bound interval mismatch".into())}
 let scope_pin=sha(&(scene.ledger(),&scene.manifest().world,scene.revision(),scene.revision_digest(),scene.scene_digest(),&b.class_id,&b.place_id,&b.interval_id,b.endpoints,&objects))?;
 let s=core::VerifiedScope{scope_pin,class_id:b.class_id.clone(),place_id:b.place_id.clone(),interval_id:b.interval_id.clone(),start:exact.start,end:exact.end,objects};
 core::validate_scope(&s)?;Ok(s)
}
fn training_signature(scene:&evidence::ProjectedScene,b:&core::BoundFrame)->Res<core::Signature>{
 Ok(scene.complete_signature(&b.class_id,&b.place_id,&b.interval_id,4)?)
}
impl Store {
 // Input comes exclusively from actual A8 cold graph replay, never from an
 // API caller-supplied projection. Artifact links, source pins and digests
 // are independently verified by the evidence module.
 fn a9z_scene_at(&self,ledger:&str,world:&str,at:Option<usize>)->Res<evidence::ProjectedScene>{
  let view=self.evidence_view(ledger)?;
  Ok(evidence::project_verified_view(ledger,world,at,view,|digest|{
   let key=format!("evidence:{ledger}:artifact:{digest}");
   let actual=self.book.get(&key).ok_or_else(||"A9z missing immutable A8 artifact".to_string())?;
   serde_json::from_value(serde_json::to_value(actual).map_err(|e|e.to_string())?).map_err(|e|e.to_string())
  })?)
 }
 pub fn a9z_scene_view(&self,ledger:&str,world:&str)->Res<Value>{Ok(serde_json::to_value(self.a9z_scene_at(ledger,world,None)?)?)}
 /// A8's existing validated, bounded source+observe mutation batch. A
 /// semantically incomplete or conflicting scene can be persisted as A8
 /// evidence, but only the separate checked projection grants scope authority.
 pub fn a9z_evidence_ingest(&mut self,ledger:&str,mutations:Value)->Res<Value>{
  valid_id(ledger)?;let mutations:Vec<Value>=serde_json::from_value(mutations)?;
  if mutations.is_empty()||mutations.len()>128{return Err("A9z A8 instrument mutation batch bound".into())}
  if mutations.iter().any(|m|!matches!(m["op"].as_str(),Some("source"|"observe"))){return Err("A9z instrument batch accepts only actual A8 source/observe records".into())}
  if !self.book.contains_key(&format!("evidence:{ledger}")){self.evidence_init(ledger)?;}
  self.evidence_ingest_batch(ledger,mutations)
 }
 pub fn a9z_source_pin(&self,id:&str)->Res<Value>{self.a9y_interval_source_pin(id)}
 fn a9z_historical_scene(&self,p:&ScenePin)->Res<evidence::ProjectedScene>{
  let scene=self.a9z_scene_at(&p.ledger,&p.world,Some(p.revision))?;
  if ScenePin::new(&scene)?!=*p{return Err("A9z exact historical A8 projected scene mismatch".into())}Ok(scene)
 }
 fn a9z_live_scene(&self,p:&ScenePin)->Res<()> {
  if ScenePin::new(&self.a9z_scene_at(&p.ledger,&p.world,None)?)?!=*p{return Err("A9z current interval evidence changed: stale scene pin".into())}Ok(())
 }
 fn a9z_source_data(&self,id:&str)->Res<(Value,Vec<core::SourceModel>,Vec<core::Operator>)>{
  valid_id(id)?;let pin=self.a9y_interval_source_pin(id)?;
  // Translate exact current A9j/A9l replayed IDs/tables. A9y source pin must
  // agree with every raw applicable operator, including equal-table IDs.
  let operators:Vec<core::Operator>=serde_json::from_value(serde_json::to_value(self.a9x_procedure_inventory()?)?)?;
  let models=source_data(&pin,id,&operators)?;Ok((pin,models,operators))
 }
 fn a9z_root_verify(&self,r:&Root)->Res<()> {
  let scene=self.a9z_historical_scene(&r.scene)?;
  let (inventory,binding)=exact_binding(&r.raw,&scene)?;
  let pool=core::signature_pool(4,&[1,2,3])?;
  if inventory!=r.binding_inventory||binding!=r.binding||scope(&scene,&binding)?!=r.scope||training_signature(&scene,&binding)?!=r.initial_signature||!pool.contains(&r.initial_signature)||r.pool_sha256!=sha(&pool)?{return Err("A9z root binding, projected scope, signature or frozen pool mismatch".into())}
  let (pin,models,operators)=self.a9z_source_data(&r.source_id)?;
  if pin!=r.source_pin||models!=r.models||operators!=r.operators{return Err("A9z source model, policy or exact executable proof generation stale".into())}
  if core::hypotheses(&models,&binding,&operators)?!=r.hypotheses{return Err("A9z new interval hypothesis product replay differs".into())}
  Ok(())
 }
 fn a9z_load(&self,id:&str)->Res<Loaded>{
  valid_id(id)?;let key=root_key(id);let rr=self.book.get(&key).ok_or("unknown A9z interval inquiry")?;
  let root:Root=serde_json::from_value(rr.value.clone())?;
  if *rr!=root_record(&root)?{return Err("A9z root record replay mismatch".into())}
  self.a9z_root_verify(&root)?;
  let obs_prefix=format!("{key}:obs:");let act_prefix=format!("{key}:activation:");
  let mut entries:Vec<Entry>=Vec::new();let mut teachers=BTreeSet::new();let pool=core::signature_pool(4,&[1,2,3])?;
  for (i,(k,r))in self.book.iter().filter(|(k,_)|k.starts_with(&obs_prefix)).enumerate(){
   if i>=MAX_EVENTS{return Err("A9z total measurement event limit".into())}
   let e:Entry=serde_json::from_value(r.value.clone())?;
   let scene=self.a9z_historical_scene(&e.scene)?;teacher_validate(&e.request,&e.scene)?;
   let expected=exact_binding(&e.request.raw,&scene)?;let sig=training_signature(&scene,&expected.1)?;
   let index=pool.iter().position(|w|w==&sig).ok_or("A9z teaching signature outside fixed complete pool")?;
   if e.scene.ledger!=e.request.ledger||e.scene.world!=e.request.world||e.request.raw!=root.raw||expected!=(e.binding_inventory.clone(),e.binding.clone())||e.binding.before_class!=root.binding.before_class||e.binding.between_class_place!=root.binding.between_class_place||e.binding.tail!=root.binding.tail||scope(&scene,&e.binding)?!=e.scope||e.world_signature!=sig||e.index!=index||e.prior_learning_sha256!=learning_digest(&root,&entries)?||!teachers.insert(e.request.teacher.id.clone())||*k!=entry_key(id,i)||*r!=entry_record(id,i,&e,&entries)?{return Err("A9z historical measurement replay mismatch".into())}
   if !e.challenge {
    if e.request.supersedes.is_some()||learn(&root,&entries)?.next!=Some(index){return Err("A9z historical active selection mismatch".into())}
   }else if let Some(old)=e.request.supersedes.as_ref(){
    let o=current_active(&entries).into_iter().find(|x|&x.request.teacher.id==old).ok_or("A9z historical supersession target inactive")?;
    if o.index!=index{return Err("A9z correction changes measured signature".into())}
   }
   entries.push(e);
  }
  let mut activations:Vec<Activation>=Vec::new();
  for(i,(k,r))in self.book.iter().filter(|(k,_)|k.starts_with(&act_prefix)).enumerate(){
   let a:Activation=serde_json::from_value(r.value.clone())?;
   if a.through_events>entries.len()||a.version!=i||activations.last().is_some_and(|p|p.through_events>=a.through_events)||a!=activation(&root,&entries[..a.through_events],i)?||*k!=activation_key(id,i)||*r!=activation_record(id,&a)?{return Err("A9z historical activation replay mismatch".into())}
   activations.push(a);
  }
  if self.book.keys().any(|k|k.starts_with(&format!("{key}:"))&&!k.starts_with(&obs_prefix)&&!k.starts_with(&act_prefix)){return Err("A9z unexpected namespace record".into())}
  Ok(Loaded{root,entries,activations})
 }
 fn a9z_live(&self,l:&Loaded)->Res<()>{
  self.a9z_live_scene(&l.root.scene)?;
  for e in current_active(&l.entries){self.a9z_live_scene(&e.scene)?;}
  Ok(())
 }
 pub fn a9z_start(&mut self,id:&str,source_id:&str,raw:&str,ledger:&str,world:&str)->Res<Value>{
  valid_id(id)?;let scene=self.a9z_scene_at(ledger,world,None)?;
  let(binding_inventory,binding)=exact_binding(raw,&scene)?;
  let scope=scope(&scene,&binding)?;let initial_signature=training_signature(&scene,&binding)?;
  let pool=core::signature_pool(4,&[1,2,3])?;if !pool.contains(&initial_signature){return Err("A9z root binding outside fixed training signature pool".into())}
  let (source_pin,models,operators)=self.a9z_source_data(source_id)?;
  let hypotheses=core::hypotheses(&models,&binding,&operators)?;
  let root=Root{source_id:source_id.into(),source_pin,models,operators,raw:raw.into(),scene:ScenePin::new(&scene)?,binding_inventory,binding,scope,initial_signature,hypotheses,pool_sha256:sha(&pool)?};
  self.append(Book::from([(root_key(id),root_record(&root)?)]))?;self.a9z_status(id)
 }
 fn a9z_report(&self,id:&str,l:&Loaded)->Res<Value>{
  let stale=self.a9z_live(l).err().map(|e|e.to_string());let result=learn(&l.root,&l.entries);
  let current=l.activations.last().filter(|a|a.through_events==l.entries.len()&&stale.is_none()&&result.as_ref().is_ok_and(|x|&a.learning==x));
  let status=if stale.is_some(){"stale_grounded_evidence"}else if result.is_err(){"contradictory_or_no_surviving_program"}else if current.is_some(){"active_conditional_behavior"}else if result.as_ref().is_ok_and(|x|x.eligible){"eligible_for_activation"}else{"inquiry"};
  let pool=core::signature_pool(4,&[1,2,3])?;
  let next=result.as_ref().ok().and_then(|x|x.next).and_then(|i|pool.get(i).cloned()).filter(|_|stale.is_none());
  Ok(json!({"schema":"idea-a9z-interval-status-v1","status":status,"id":id,"raw":l.root.raw,"binding":l.root.binding,
   "source_pin":l.root.source_pin,"operators":l.root.operators,"source_models":l.root.models,"hypotheses":l.root.hypotheses,
   "root_sha256":sha(&l.root)?,"root_binding_inventory":l.root.binding_inventory,"root_scene":l.root.scene,"root_scope":l.root.scope,"initial_signature":l.root.initial_signature,
   "training_pool_sha256":l.root.pool_sha256,"training_pool_size":pool.len(),"learning":result.as_ref().ok(),"next_world":next,"refusal_reason":stale.or_else(||result.err()),
   "activation":current,"event_count":l.entries.len(),"active_measurements":current_active(&l.entries).len(),"events":l.entries,"history_sha256":sha(&l.entries)?,
   "source_authentication_claimed":false,"human_semantics_acquired":false,"gold_syntax_supplied":false,"world_commitment":false}))
 }
 pub fn a9z_status(&self,id:&str)->Res<Value>{
  match self.a9z_load(id){Ok(l)=>self.a9z_report(id,&l),Err(e)=>Ok(json!({"status":"abstain_unverified_current_inquiry","id":id,"reason":e.to_string(),"answer":null,"human_semantics_acquired":false,"world_commitment":false}))}
 }
 pub fn a9z_next(&self,id:&str)->Res<Value>{self.a9z_status(id)}
 fn a9z_measure(&mut self,id:&str,request:Value,challenge:bool)->Res<Value>{
  let l=self.a9z_load(id)?;if l.entries.len()>=MAX_EVENTS{return Err("A9z history event limit".into())}
  let r:Request=serde_json::from_value(request)?;
  if l.entries.iter().any(|e|e.request.teacher.id==r.teacher.id){return Err("A9z duplicate teacher measurement ID".into())}
  let scene=self.a9z_scene_at(&r.ledger,&r.world,None)?;let scene_pin=ScenePin::new(&scene)?;teacher_validate(&r,&scene_pin)?;
  let(binding_inventory,binding)=exact_binding(&r.raw,&scene)?;
  if r.raw!=l.root.raw||binding.before_class!=l.root.binding.before_class||binding.between_class_place!=l.root.binding.between_class_place||binding.tail!=l.root.binding.tail{return Err("A9z raw teaching frame mismatch".into())}
  let scope=scope(&scene,&binding)?;let world_signature=training_signature(&scene,&binding)?;
  let index=core::signature_pool(4,&[1,2,3])?.iter().position(|w|w==&world_signature).ok_or("A9z teaching world outside fixed complete signature pool")?;
  if !challenge {
   self.a9z_live(&l)?;
   if r.supersedes.is_some()||learn(&l.root,&l.entries)?.next!=Some(index){return Err("A9z not selected active experiment".into())}
  }else if let Some(old)=r.supersedes.as_ref(){
   let o=current_active(&l.entries).into_iter().find(|e|&e.request.teacher.id==old).ok_or("A9z correction target not active")?;
   if o.index!=index{return Err("A9z explicit correction must retain measured signature for supersession".into())}
  }
  let e=Entry{request:r,scene:scene_pin,binding_inventory,binding,scope,world_signature,index,challenge,prior_learning_sha256:learning_digest(&l.root,&l.entries)?};
  let n=l.entries.len();self.append(Book::from([(entry_key(id,n),entry_record(id,n,&e,&l.entries)?)]))?;self.a9z_status(id)
 }
 pub fn a9z_observe(&mut self,id:&str,request:Value)->Res<Value>{self.a9z_measure(id,request,false)}
 pub fn a9z_challenge(&mut self,id:&str,request:Value)->Res<Value>{self.a9z_measure(id,request,true)}
 pub fn a9z_activate(&mut self,id:&str)->Res<Value>{
  let l=self.a9z_load(id)?;self.a9z_live(&l)?;
  if l.activations.last().is_some_and(|a|a.through_events==l.entries.len()){return self.a9z_report(id,&l)}
  let a=activation(&l.root,&l.entries,l.activations.len())?;
  self.append(Book::from([(activation_key(id,a.version),activation_record(id,&a)?)]))?;self.a9z_status(id)
 }
 fn a9z_active<'a>(&self,l:&'a Loaded)->Res<&'a Activation>{
  self.a9z_live(l)?;let a=l.activations.last().filter(|a|a.through_events==l.entries.len()).ok_or("A9z active conditional interval policy unavailable")?;
  if learn(&l.root,&l.entries)?!=a.learning{return Err("A9z current exact interval policy mismatch".into())}Ok(a)
 }
}
#[derive(Clone,Debug,Serialize)]
struct Grounding {binding_index:usize,scope:Option<core::VerifiedScope>,interpretation_inventory:Vec<core::Interpretation>,evaluation:Option<core::ScopeEvaluation>,refusal:Option<String>}
fn query_groundings(raw:&str,scene:&evidence::ProjectedScene,l:&Loaded,a:&Activation)->Res<(core::BindingInventory,Vec<Grounding>)>{
 let inventory=core::binding_inventory(raw,&aliases(scene)?)?;
 if inventory.bindings.len().checked_mul(a.learning.alive.len()).is_none_or(|x|x>4096){return Err("A9z complete binding/model product exceeds 4096; no partial authority".into())}
 let mut grounds=Vec::new();
 for (i,b) in inventory.bindings.iter().enumerate(){
  let interpretation_inventory=core::interpretation_inventory(&l.root.models,&a.learning.alive,b,&l.root.operators)?;
  let (scope,evaluation,refusal)=match scope(scene,b){
   Ok(s)=>match core::evaluate_scope(&l.root.models,&a.learning.alive,b,&l.root.operators,&s){Ok(e)=>(Some(s),Some(e),None),Err(e)=>(Some(s),None,Some(e))},
   Err(e)=>(None,None,Some(e.to_string())),
  };
  grounds.push(Grounding{binding_index:i,scope,interpretation_inventory,evaluation,refusal});
 }
 Ok((inventory,grounds))
}
fn receipt(mut v:Value)->Res<Value>{v["receipt_sha256"]=json!(sha(&v)?);Ok(v)}
impl Store {
 pub fn a9z_apply(&self,id:&str,ledger:&str,world:&str,raw:&str)->Res<Value>{
  let v=match (||->Res<Value>{
   let l=self.a9z_load(id)?;let a=self.a9z_active(&l)?;
   let scene=self.a9z_scene_at(ledger,world,None)?;
   let (binding_inventory,groundings)=query_groundings(raw,&scene,&l,a)?;
   let bound=binding_inventory.exact().is_ok()&&groundings.len()==1;
   let answer=if bound{groundings[0].evaluation.as_ref().and_then(|e|e.answer)}else{None};
   let status=if answer.is_some(){"conditional_executable_answer"}else if !bound{"abstain_unresolved_alias_cover"}else{"abstain_incomplete_or_disagreeing_interval_evidence"};
   Ok(json!({"schema":"idea-a9z-interval-receipt-v1","status":status,"id":id,"ledger":ledger,"world":world,"raw":raw,
    "scene":ScenePin::new(&scene)?,"scene_digest":scene.scene_digest(),"scene_revision":scene.revision(),"scene_revision_digest":scene.revision_digest(),
    "binding_inventory":binding_inventory,"groundings":groundings,"answer":answer,"source_models":l.root.models,"alive_hypotheses":a.learning.alive,
    "source_pin_sha256":sha(&l.root.source_pin)?,"root_sha256":a.root_sha256,"history_sha256":a.history_sha256,"operator_sha256":a.operator_sha256,"activation_version":a.version,
    "conditional_on_typed_attested_interval_evidence":true,"complete_all_member_logs_claimed":false,"human_semantics_acquired":false,"gold_syntax_supplied":false,"world_commitment":false}))
  })(){Ok(v)=>v,Err(e)=>json!({"schema":"idea-a9z-interval-receipt-v1","status":"abstain_unverified_grounded_or_program_evidence","id":id,"ledger":ledger,"world":world,"raw":raw,"answer":null,"reason":e.to_string(),"human_semantics_acquired":false,"world_commitment":false})};
  let v=receipt(v)?;let bytes=serde_json::to_vec(&v)?.len();
  if bytes>MAX_VERIFY_RECEIPT_BYTES{return receipt(json!({"schema":"idea-a9z-interval-receipt-v1","status":"abstain_oversized_exact_verification_receipt","id":id,"ledger":ledger,"world":world,"raw":raw,"answer":null,
   "reason":"complete exact receipt exceeds existing CLI verification byte bound; no partial authority","complete_receipt_bytes":bytes,"complete_receipt_sha256":v["receipt_sha256"],"human_semantics_acquired":false,"world_commitment":false}))}
  Ok(v)
 }
 pub fn a9z_verify(&self,id:&str,ledger:&str,world:&str,raw:&str,provided:Value)->Res<Value>{
  let v=self.a9z_apply(id,ledger,world,raw)?;
  if v!=provided{return Err("A9z exact current interval receipt mismatch".into())}
  Ok(json!({"status":"verified_exact_current_interval_receipt","proposal_status":v["status"],"receipt_sha256":v["receipt_sha256"],"answer":v["answer"],"human_semantics_acquired":false,"world_commitment":false}))
 }
 pub fn a9z_batch(&self,id:&str,ledger:&str,world:&str,raw:&str,worlds:Value)->Res<Value>{
  let worlds:Vec<core::Signature>=serde_json::from_value(worlds)?;
  let l=self.a9z_load(id)?;let a=self.a9z_active(&l)?;let scene=self.a9z_scene_at(ledger,world,None)?;
  let (binding_inventory,binding)=exact_binding(raw,&scene)?;
  let length=clock_length(&scene)?;
  let evaluation=core::evaluate_signature_batch(&l.root.models,&a.learning.alive,&binding,&l.root.operators,length,&worlds)?;
  let rows=worlds.iter().zip(&evaluation.answers).map(|(w,y)|json!({"world":w,"answer":y})).collect::<Vec<_>>();
  receipt(json!({"schema":"idea-a9z-finite-signature-batch-v1","status":"conditional_finite_signature_evaluation","id":id,"ledger":ledger,"world":world,"raw":raw,
   "length":length,"endpoints":binding.endpoints,"alias_scene_digest":scene.scene_digest(),"binding_inventory":binding_inventory,"interpretation_inventory":evaluation.interpretation_inventory,
   "count":evaluation.count,"answers":evaluation.answers,"results":rows,"worlds_sha256":sha(&worlds)?,"source_pin_sha256":sha(&l.root.source_pin)?,"root_sha256":a.root_sha256,"history_sha256":a.history_sha256,"operator_sha256":a.operator_sha256,"activation_version":a.version,
   "actual_a8_occupancy_attested_for_batch":false,"human_semantics_acquired":false,"world_commitment":false}))
 }
}
fn clock_length(scene:&evidence::ProjectedScene)->Res<u8>{
 let clock=scene.manifest().clock;if clock[0]!=0||!matches!(clock[1],3|4){return Err("A9z typed batch requires exactly declared 4- or 5-point clock".into())}Ok(clock[1]+1)
}

/// Private-to-Store authentication state for one complete fixed typed heldout
/// denominator. Owns only typed input pool and replayed meanings, NOT output
/// predictions. The immutable borrow holds the actual Store instance and its
/// exclusive cooperative writer lock for the entire stream generation.
/// A service must keep this guard alive and allow *only* matching stream batch
/// and close requests until dropped. No mutable Store borrow can coexist.
pub struct A9zReadBatch<'a>{
 _locked_store:&'a Store,manifest:Value,models:Vec<core::SourceModel>,operators:Vec<core::Operator>,alive:Vec<core::Hypothesis>,binding:core::BoundFrame,pool:Vec<core::Signature>,next_offset:usize,chunk_count:usize,chain_sha256:String,
}
impl Store {
 /// Canonical service uses a physically read-only Grafeo handle protected by
 /// the unchanged cooperative exclusive database lock.
 pub fn a9z_open_read_only_locked(path:&std::path::Path)->Res<Self>{Self::open_read_only_locked(path)}
 pub fn a9z_batch_open(&self,id:&str,ledger:&str,world:&str,raw:&str)->Res<A9zReadBatch<'_>>{
  let l=self.a9z_load(id)?;let a=self.a9z_active(&l)?;let scene=self.a9z_scene_at(ledger,world,None)?;
  let (binding_inventory,binding)=exact_binding(raw,&scene)?;
  if clock_length(&scene)?!=5{return Err("A9z complete heldout stream requires the fixed 5-point clock".into())}
  if !matches!(binding.endpoints,[0,4]|[1,3]){return Err("A9z heldout stream interval outside frozen two windows".into())}
  let models=l.root.models.clone();let operators=l.root.operators.clone();let alive=a.learning.alive.clone();
  let interpretation_inventory=core::interpretation_inventory(&models,&alive,&binding,&operators)?;
  let pool=core::signature_pool(5,&[4])?;
  if pool.len()!=714120{return Err("A9z heldout full fixed denominator mismatch".into())}
  let mut manifest=json!({"schema":"idea-a9z-finite-stream-manifest-v1","status":"pinned_read_only_finite_stream","id":id,"ledger":ledger,"world":world,"raw":raw,
    "length":5,"endpoints":binding.endpoints,"denominator":pool.len(),"pool_sha256":sha(&pool)?,"max_chunk":core::MAX_BATCH,
    "alias_scene":ScenePin::new(&scene)?,"binding_inventory":binding_inventory,"source_pin":l.root.source_pin,"source_pin_sha256":sha(&l.root.source_pin)?,
    "root_sha256":a.root_sha256,"history_sha256":a.history_sha256,"operator_sha256":a.operator_sha256,"activation_version":a.version,
    "source_models":models,"operators":operators,"alive_hypotheses":alive,"interpretation_inventory":interpretation_inventory,
    "actual_a8_occupancy_attested_for_batch":false,"human_semantics_acquired":false,"world_commitment":false});
  let manifest_sha256=sha(&manifest)?;manifest["manifest_sha256"]=json!(manifest_sha256);manifest["stream_id"]=json!(manifest_sha256);
  let chain_sha256=sha(&("a9z-stream-chain-v1",&manifest_sha256))?;
  Ok(A9zReadBatch{_locked_store:self,manifest,models,operators,alive,binding,pool,next_offset:0,chunk_count:0,chain_sha256})
 }
}
impl A9zReadBatch<'_>{
 pub fn manifest(&self)->Value{self.manifest.clone()}
 fn stream_id(&self,id:&str)->Res<()> {if self.manifest["stream_id"]!=id{return Err("A9z stream identifier mismatch".into())}Ok(())}
 pub fn evaluate_chunk(&mut self,stream_id:&str,offset:usize,worlds:Value)->Res<Value>{
  self.stream_id(stream_id)?;let worlds:Vec<core::Signature>=serde_json::from_value(worlds)?;
  let end=verify_stream_slice(&self.pool,self.next_offset,offset,&worlds)?;
  let result=core::evaluate_signature_batch(&self.models,&self.alive,&self.binding,&self.operators,5,&worlds)?;
  if result.count!=worlds.len()||result.answers.len()!=worlds.len()||serde_json::to_value(&result.interpretation_inventory)?!=self.manifest["interpretation_inventory"]{return Err("A9z complete fixed stream interpretation or row count changed".into())}
  let worlds_sha256=sha(&worlds)?;let prior=self.chain_sha256.clone();
  let mut v=json!({"schema":"idea-a9z-finite-stream-chunk-v1","status":"conditional_finite_signature_evaluation","stream_id":stream_id,"manifest_sha256":self.manifest["manifest_sha256"],
    "offset":offset,"next_offset":end,"count":result.count,"worlds_sha256":worlds_sha256,"answers":result.answers,"interpretation_inventory":result.interpretation_inventory,"previous_chain_sha256":prior,
    "actual_a8_occupancy_attested_for_batch":false,"human_semantics_acquired":false,"world_commitment":false});
  let chunk_body_sha256=sha(&v)?;let chain=sha(&(&prior,offset,result.count,&worlds_sha256,&chunk_body_sha256))?;
  v["chunk_body_sha256"]=json!(chunk_body_sha256);v["chain_sha256"]=json!(chain);let v=receipt(v)?;
  // Only successful complete chunk advances the ordered denominator.
  self.chain_sha256=chain;self.next_offset=end;self.chunk_count+=1;Ok(v)
 }
 pub fn ready_to_finish(&self,stream_id:&str)->Res<()> {
  self.stream_id(stream_id)?;
  if self.next_offset!=self.pool.len(){return Err("A9z stream close denied completion: denominator incomplete".into())}Ok(())
 }
 pub fn finish(self,stream_id:&str)->Res<Value>{
  self.ready_to_finish(stream_id)?;
  receipt(json!({"schema":"idea-a9z-finite-stream-close-v1","status":"complete_fixed_signature_stream","stream_id":stream_id,"manifest_sha256":self.manifest["manifest_sha256"],
   "denominator":self.pool.len(),"verified_offsets":self.next_offset,"chunk_count":self.chunk_count,"pool_sha256":self.manifest["pool_sha256"],"final_chain_sha256":self.chain_sha256,
   "actual_a8_occupancy_attested_for_batch":false,"human_semantics_acquired":false,"world_commitment":false}))
 }
}

fn verify_stream_slice(pool:&[core::Signature],next:usize,offset:usize,worlds:&[core::Signature])->Res<usize>{
 let end=offset.checked_add(worlds.len()).ok_or("A9z stream offset overflow")?;
 if worlds.is_empty()||worlds.len()>core::MAX_BATCH||offset!=next||end>pool.len()||&pool[offset..end]!=worlds{return Err("A9z stream requires exact next bounded slice of frozen full ordered pool".into())}Ok(end)
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn exact_stream_slices_never_admit_missing_or_reordered_rows(){
  let p=vec![vec![16],vec![17],vec![18],vec![19]];
  assert_eq!(verify_stream_slice(&p,0,0,&p[..2]).unwrap(),2);
  assert_eq!(verify_stream_slice(&p,2,2,&p[2..]).unwrap(),4);
  assert!(verify_stream_slice(&p,0,1,&p[1..3]).is_err());
  assert!(verify_stream_slice(&p,2,0,&p[..2]).is_err());
  assert!(verify_stream_slice(&p,0,0,&[p[1].clone(),p[0].clone()]).is_err());
  assert!(verify_stream_slice(&p,0,0,&[]).is_err());
  assert!(verify_stream_slice(&p,4,4,&[vec![16]]).is_err());
  assert!(verify_stream_slice(&p,usize::MAX,usize::MAX,&[vec![16]]).is_err());
  let big=vec![vec![16];core::MAX_BATCH+1];assert!(verify_stream_slice(&big,0,0,&big).is_err());
 }
 #[test] fn receipt_hash_commits_complete_body_and_detects_tampering(){
  let mut v=receipt(json!({"answers":[true,null,false],"chain_sha256":"chain","offset":7})).unwrap();
  let h=v.as_object_mut().unwrap().remove("receipt_sha256").unwrap();assert_eq!(h,sha(&v).unwrap());
  v["answers"][1]=json!(false);assert_ne!(h,sha(&v).unwrap());
 }
}
