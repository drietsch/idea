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
#[derive(Clone,Serialize)]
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
  super::a10_work::memo_res("a9z-projection-v1",&(ledger,world,at),||{super::a10_work::projection(ledger,world,at)?;self.a9z_scene_at_uncached(ledger,world,at)})
 }
 fn a9z_scene_at_uncached(&self,ledger:&str,world:&str,at:Option<usize>)->Res<evidence::ProjectedScene>{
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
  super::a10_work::memo_res("a9z-policy-load-v1",&id,||{let k=root_key(id);let p=format!("{k}:");super::a10_work::historical(std::iter::once(k.clone()).chain(self.book.range(p.clone()..).take_while(|(x,_)|x.starts_with(&p)).map(|(x,_)|x.clone())))?;self.a9z_load_uncached(id)})
 }
 fn a9z_load_uncached(&self,id:&str)->Res<Loaded>{
  valid_id(id)?;let key=root_key(id);let rr=self.book.get(&key).ok_or("unknown A9z interval inquiry")?;
  let root:Root=serde_json::from_value(rr.value.clone())?;
  if *rr!=root_record(&root)?{return Err("A9z root record replay mismatch".into())}
  self.a9z_root_verify(&root)?;
  let obs_prefix=format!("{key}:obs:");let act_prefix=format!("{key}:activation:");
  let mut entries:Vec<Entry>=Vec::new();let mut teachers=BTreeSet::new();let pool=core::signature_pool(4,&[1,2,3])?;
  for (i,(k,r))in self.book.range(obs_prefix.clone()..).take_while(|(k,_)|k.starts_with(&obs_prefix)).enumerate(){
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
  for(i,(k,r))in self.book.range(act_prefix.clone()..).take_while(|(k,_)|k.starts_with(&act_prefix)).enumerate(){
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
// A10 staged interval applicability and exact authority probe. Append to
// a9z_interval_store.rs only after prior freeze. Historical descriptor replay
// is independent of current proof liveness; it never grants affirmative truth.
const A10_Z_MAX_ROWS:usize=4096;

fn a10_z_result(disposition:&str,reason:&str,scope:Value,rows:Vec<Value>,authority:Value)->Value{
 json!({"disposition":disposition,"reason":reason,"scope":scope,"rows":rows,"authority":authority,
        "work":{"historical_records":0,"truth_evaluations":0,"manifest_projections":0}})
}
fn a10_z_physical(ledger:&str,world:&str,b:&core::BoundFrame)->Value{
 json!({"ledger":ledger,"world":world,"kind":"interval","interval_id":b.interval_id,
        "start":b.endpoints[0],"end":b.endpoints[1],"class_id":b.class_id,"place_id":b.place_id})
}
fn a10_z_scope_consensus(rows:&[Value])->Value{
 let Some(first)=rows.first().map(|x|&x["scope"])else{return Value::Null};
 if rows.iter().all(|x|x["scope"]==*first){first.clone()}else{Value::Null}
}
fn a10_z_row(id:&str,binding_index:usize,hypothesis_index:usize,i:&core::Interpretation,scope:Value,answer:Option<bool>)->Value{
 json!({"identity":{"family":"a9z","inquiry_id":id,"binding_index":binding_index,"hypothesis_index":hypothesis_index,
                    "hypothesis":i.hypothesis,"q_phrase":i.q_phrase,"t_phrase":i.t_phrase,
                    "operator_id":i.operator_id,"operator_evidence_id":i.operator_evidence_id},
        "answer":answer,"scope":scope})
}
fn a10_z_compatible(i:&core::Interpretation)->bool{i.operator_id.is_some()&&i.operator_evidence_id.is_some()&&i.refusal.is_none()}
fn a10_z_interval_matches(extent:Option<&Value>,b:&core::BoundFrame)->bool{
 extent.is_none_or(|e|e["kind"]=="interval"&&e["interval_id"]==b.interval_id&&e["start"]==b.endpoints[0]&&e["end"]==b.endpoints[1])
}
fn a10_z_conflicting_labels(entries:&[Entry])->bool{
 let mut labels=BTreeMap::new();
 current_active(entries).into_iter().any(|e|e.request.label.is_some_and(|label|labels.insert(e.index,label).is_some_and(|old|old!=label)))
}
// Raw descriptor product only. No actual truth evaluations or implicit
// selection; every existing binding and every supplied raw hypothesis appears.
enum A10ZInventoryError{ProductCap,Unresolved(String)}
impl A10ZInventoryError{fn diagnostic(&self)->String{match self{Self::ProductCap=>"complete interval binding/model product exceeds cap".into(),Self::Unresolved(e)=>e.clone()}}}
fn a10_z_inventory(scene:&evidence::ProjectedScene,raw:&str,l:&Loaded,alive:&[core::Hypothesis])
 ->Result<(core::BindingInventory,Vec<Vec<core::Interpretation>>),A10ZInventoryError> {
 let a=aliases(scene).map_err(|e|A10ZInventoryError::Unresolved(e.to_string()))?;
 let inv=core::binding_inventory(raw,&a).map_err(A10ZInventoryError::Unresolved)?;
 if inv.bindings.len().checked_mul(alive.len()).is_none_or(|n|n>A10_Z_MAX_ROWS){return Err(A10ZInventoryError::ProductCap)}
 let rows=inv.bindings.iter().map(|b|core::interpretation_inventory(&l.root.models,alive,b,&l.root.operators))
  .collect::<Result<Vec<_>,_>>().map_err(A10ZInventoryError::Unresolved)?;
 if rows.iter().any(|r|r.len()!=alive.len()){return Err(A10ZInventoryError::Unresolved("A10 interval incomplete interpretation inventory".into()))}
 Ok((inv,rows))
}
fn a10_z_null_rows(id:&str,ledger:&str,world:&str,inv:&core::BindingInventory,parts:&[Vec<core::Interpretation>])->Vec<Value>{
 inv.bindings.iter().zip(parts).enumerate().flat_map(|(bi,(b,part))|part.iter().enumerate().map(move |(hi,i)|
  a10_z_row(id,bi,hi,i,a10_z_physical(ledger,world,b),None))).collect()
}

impl Store {
 // Authenticate exact immutable source descriptor references without imposing
 // current source liveness. This is only for historical applicability, never
 // executable authority. Full current A9y source replay is separately required
 // for a candidate. Every old A9x/y scene named by those source pins is cold
 // replayed at its exact historic A8 prefix and compared byte-for-value.
 fn a10_z_source_scene(&self,v:&Value)->Res<Value>{
  let ledger=v["ledger"].as_str().ok_or("A10 source scene ledger missing")?;
  let world=v["manifest"]["world"].as_str().ok_or("A10 source scene world missing")?;
  let revision=v["revision"].as_u64().ok_or("A10 source scene revision missing")?.try_into()?;
  let scene=self.a9x_scene_at_revision(ledger,world,Some(revision))?;
  if serde_json::to_value(&scene)?!=*v{return Err("A10 linked historical source scene replay mismatch".into())}
  Ok(json!({"ledger":ledger,"world":world,"revision":revision,"revision_digest":v["revision_digest"],"scene_digest":v["scene_digest"],"scene":v}))
 }
 fn a10_z_record<'a>(&'a self,key:&str,kind:&str,commit:&Value)->Res<&'a GraphRecord>{
  super::a10_work::historical(std::iter::once(key.to_owned()))?;
  let r=self.book.get(key).ok_or("A10 linked source descriptor record missing")?;
  if r.kind!=kind||commit.as_str()!=Some(sha(r)?.as_str()){return Err("A10 linked source descriptor record kind/hash mismatch".into())}Ok(r)
 }
 fn a10_z_historical_source(&self,pin:&Value,id:&str,is_y:bool)->Res<Value>{
  valid_id(id)?;
  let(schema,prefix,root_kind,act_kind,event_kind)=if is_y{
   ("idea-a9y-active-source-pin-v1","a9y-factor","IdeaA9yFactorInquiry","IdeaA9yFactorActivation","IdeaA9yFactorMeasurement")
  }else{("idea-a9x-active-source-pin-v1","a9x-event","IdeaA9xEventFrameInquiry","IdeaA9xEventFrameActivation","IdeaA9xEventFrameMeasurement")};
  let rk=format!("{prefix}:{id}");let version=pin["activation_version"].as_u64().ok_or("A10 source activation version missing")?;
  let through=pin["through_events"].as_u64().ok_or("A10 source through-events missing")?;
  if version>=256||through==0||through>if is_y{64}else{256}{return Err("A10 linked source version/history bound".into())}
  let ak=format!("{rk}:activation:{version:08}");
  if pin["schema"]!=schema||pin["id"]!=id||pin["root_key"]!=rk||pin["activation_key"]!=ak{return Err("A10 source schema or root/activation key mismatch".into())}
  let root=self.a10_z_record(&rk,root_kind,&pin["root_record_sha256"])?;
  let activation=self.a10_z_record(&ak,act_kind,&pin["activation_record_sha256"])?;
  if pin["operators"]!=root.value["operators"]||pin["raw"]!=root.value["raw"]||pin["frame"]!=root.value["binding"]["frame"]||
   pin["root_scene_digest"]!=root.value["scene"]["scene_digest"]||pin["alive"]!=activation.value["learning"]["alive"]||
   pin["activation_version"]!=activation.value["version"]||pin["through_events"]!=activation.value["through_events"]||
   pin["history_sha256"]!=activation.value["history_sha256"]||pin["operator_sha256"]!=activation.value["operator_sha256"]{
   return Err("A10 linked source identity/frame/program/activation descriptor differs from actual records".into())
  }
  let inquiry_edge=if is_y{"FACTOR_INQUIRY"}else{"FRAME_INQUIRY"};
  // The actual source module constructors and record hash establish exact
  // edges; also check root and last-measurement links explicitly here.
  let last=format!("{rk}:obs:{:08}",through-1);
  if activation.links.get(inquiry_edge)!=Some(&rk)||activation.links.get("LAST_MEASUREMENT")!=Some(&last){return Err("A10 source activation links mismatch".into())}
  if version>0&&activation.links.get("REPLACES_ACTIVATION")!=Some(&format!("{rk}:activation:{:08}",version-1)){return Err("A10 source predecessor activation link mismatch".into())}
  let root_scene=self.a10_z_source_scene(&root.value["scene"])?;
  let history=pin["history"].as_array().ok_or("A10 source historical descriptor missing")?;
  if history.len()!=through as usize{return Err("A10 source historical descriptor cardinality mismatch".into())}
  let mut records=Vec::new();
  for(i,h)in history.iter().enumerate(){
   let key=format!("{rk}:obs:{i:08}");if h["record_key"]!=key{return Err("A10 source historical measurement position mismatch".into())}
   let row=self.a10_z_record(&key,event_kind,&h["record_sha256"])?;
   if row.links.get(inquiry_edge)!=Some(&rk)||(i>0&&row.links.get("PREVIOUS")!=Some(&format!("{rk}:obs:{:08}",i-1))){return Err("A10 source historical measurement edge mismatch".into())}
   for field in ["raw","ledger","world","label","supersedes"] {if h[field]!=row.value["request"][field]{return Err("A10 source historical request descriptor mismatch".into())}}
   for field in ["index","world_signature","challenge","prior_learning_sha256"] {if h[field]!=row.value[field]{return Err("A10 source historical evidence descriptor mismatch".into())}}
   if h["teacher_id"]!=row.value["request"]["teacher"]["id"]||h["teacher_sha256"]!=row.value["request"]["teacher"]["sha256"]||h["scene_digest"]!=row.value["scene"]["scene_digest"]{
    return Err("A10 source historical teacher or scene descriptor mismatch".into())
   }
   records.push(json!({"key":key,"kind":row.kind,"links":row.links,"record_sha256":h["record_sha256"],"scene":self.a10_z_source_scene(&row.value["scene"])?}));
  }
  let mut dependencies=Vec::new();
  if is_y{
   let source_ids=root.value["source_ids"].as_array().ok_or("A10 prior factor source IDs missing")?;
   let sources=pin["source_pins"].as_array().ok_or("A10 prior factor source pin inventory missing")?;
   if source_ids.len()!=3||sources.len()!=3||pin["source_pins"]!=root.value["source_pins"]||pin["root_sha256"]!=activation.value["root_sha256"]{return Err("A10 prior factor dependency descriptor mismatch".into())}
   let mut seen=BTreeSet::new();
   for (src,p)in source_ids.iter().zip(sources){let sid=src.as_str().ok_or("A10 invalid dependency ID")?;if !seen.insert(sid){return Err("A10 duplicate linked dependency".into())}dependencies.push(self.a10_z_historical_source(p,sid,false)?);}
  }
  // The pin holds complete raw model/alive/operator identities; old records
  // retained in this descriptor independently attest their provenance. It does
  // NOT claim a historical or current proof evaluation for those source models.
  Ok(json!({"schema":"a10-z-historical-source-descriptor-v1","id":id,"family":if is_y{"a9y"}else{"a9x"},
    "source_pin_sha256":sha(pin)?,"complete_source_pin_in_interval_root":true,"root_key":rk,"root_record_kind":root.kind,"root_record_links":root.links,"root_record_sha256":pin["root_record_sha256"],"root_scene":root_scene,
    "activation_key":ak,"activation_record_kind":activation.kind,"activation_record_links":activation.links,"activation_record_sha256":pin["activation_record_sha256"],"activation_value":activation.value,
    "measurements":records,"source_descriptors":dependencies,"current_proof_validity_claimed":false}))
 }
 // Same historical root/child and correction validation as a9z_load, without
 // assuming current proof generation. Recompute the exact old interval
 // hypothesis grammar and all active-selection/activation prefixes. Root-level
 // A10 meters calls to core vector generation and A8 scene replay globally.
 fn a10_z_historical_load(&self,id:&str)->Res<(Loaded,Value)>{
  valid_id(id)?;let key=root_key(id);let prefix=format!("{key}:");
  super::a10_work::historical(std::iter::once(key.clone()).chain(self.book.range(prefix.clone()..).take_while(|(k,_)|k.starts_with(&prefix)).map(|(k,_)|k.clone())))?;
  let rr=self.book.get(&key).ok_or("A10 missing interval root")?;
  let root:Root=serde_json::from_value(rr.value.clone())?;
  if *rr!=root_record(&root)?{return Err("A10 interval root record replay mismatch".into())}
  let scene=self.a9z_historical_scene(&root.scene)?;let(inventory,binding)=exact_binding(&root.raw,&scene)?;
  let pool=core::signature_pool(4,&[1,2,3])?;
  if inventory!=root.binding_inventory||binding!=root.binding||scope(&scene,&binding)?!=root.scope||training_signature(&scene,&binding)?!=root.initial_signature||!pool.contains(&root.initial_signature)||root.pool_sha256!=sha(&pool)?{return Err("A10 interval historical root binding/scope/pool mismatch".into())}
  let descriptor=self.a10_z_historical_source(&root.source_pin,&root.source_id,true)?;
  if source_data(&root.source_pin,&root.source_id,&root.operators)?!=root.models||core::hypotheses(&root.models,&binding,&root.operators)?!=root.hypotheses{return Err("A10 interval historical descriptor model/hypothesis replay mismatch".into())}
  let obs_prefix=format!("{key}:obs:");let act_prefix=format!("{key}:activation:");
  let mut entries:Vec<Entry>=Vec::new();let mut teachers=BTreeSet::new();let mut obs_records=Vec::new();let mut act_records=Vec::new();
  for(i,(k,r))in self.book.range(obs_prefix.clone()..).take_while(|(k,_)|k.starts_with(&obs_prefix)).enumerate(){
   if i>=MAX_EVENTS{return Err("A10 interval historical measurement bound".into())}
   let e:Entry=serde_json::from_value(r.value.clone())?;
   let scene=self.a9z_historical_scene(&e.scene)?;teacher_validate(&e.request,&e.scene)?;
   let expected=exact_binding(&e.request.raw,&scene)?;let sig=training_signature(&scene,&expected.1)?;
   let index=pool.iter().position(|w|w==&sig).ok_or("A10 interval historical teaching signature outside fixed pool")?;
   if e.scene.ledger!=e.request.ledger||e.scene.world!=e.request.world||e.request.raw!=root.raw||expected!=(e.binding_inventory.clone(),e.binding.clone())||
    e.binding.before_class!=root.binding.before_class||e.binding.between_class_place!=root.binding.between_class_place||e.binding.tail!=root.binding.tail||
    scope(&scene,&e.binding)?!=e.scope||e.world_signature!=sig||e.index!=index||e.prior_learning_sha256!=learning_digest(&root,&entries)?||
    !teachers.insert(e.request.teacher.id.clone())||*k!=entry_key(id,i)||*r!=entry_record(id,i,&e,&entries)?{return Err("A10 interval historical measurement replay mismatch".into())}
   if !e.challenge{
    if e.request.supersedes.is_some()||learn(&root,&entries)?.next!=Some(index){return Err("A10 interval historical active selection mismatch".into())}
   }else if let Some(old)=e.request.supersedes.as_ref(){
    let o=current_active(&entries).into_iter().find(|x|&x.request.teacher.id==old).ok_or("A10 interval historical correction target inactive")?;
    if o.index!=index{return Err("A10 interval correction changes measured signature".into())}
   }
   obs_records.push(json!({"key":k,"record":r,"record_sha256":sha(r)?}));entries.push(e);
  }
  let mut activations:Vec<Activation>=Vec::new();
  for(i,(k,r))in self.book.range(act_prefix.clone()..).take_while(|(k,_)|k.starts_with(&act_prefix)).enumerate(){
   if i>=MAX_EVENTS{return Err("A10 interval historical activation bound".into())}
   let a:Activation=serde_json::from_value(r.value.clone())?;
   if a.through_events>entries.len()||a.version!=i||activations.last().is_some_and(|p|p.through_events>=a.through_events)||a!=activation(&root,&entries[..a.through_events],i)?||*k!=activation_key(id,i)||*r!=activation_record(id,&a)?{return Err("A10 interval historical activation replay mismatch".into())}
   act_records.push(json!({"key":k,"record":r,"record_sha256":sha(r)?}));activations.push(a);
  }
  let prefix=format!("{key}:");
  if self.book.range(prefix.clone()..).take_while(|(k,_)|k.starts_with(&prefix)).any(|(k,_)|!k.starts_with(&obs_prefix)&&!k.starts_with(&act_prefix)){return Err("A10 interval unknown child namespace".into())}
  let auth=json!({"schema":"a10-z-historical-policy-v1","id":id,"root_key":key,"root_record":rr,"root_record_sha256":sha(rr)?,
                "historical_measurements":obs_records,"historical_activations":act_records,"historical_root_child_records":1+entries.len()+activations.len(),
                "historical_source_descriptor":descriptor,"historical_policy_replay_proved":true,"current_proof_validity_claimed":false});
  Ok((Loaded{root,entries,activations},auth))
 }

 pub(super) fn a10_probe_z(&self,id:&str,question:&str,ledger:&str,world:&str,extent:Option<&serde_json::Value>)->Res<Value>{
  let(l,mut authority)=match self.a10_z_historical_load(id){
   Ok(v)=>v,Err(e)=>return Ok(a10_z_result("unresolved","integrity_unverified_historical_descriptor",Value::Null,vec![],json!({"schema":"a10-z-probe-failure-v1","id":id,"diagnostic":e.to_string(),"historical_policy_replay_proved":false})))
  };
  authority["query_extent"]=extent.cloned().unwrap_or(Value::Null);
  // The enclosing A10 request authenticates the explicit typed extent against
  // actual current manifest inventory before calling probes. Point/interval
  // disjointness is independent of stale procedure truth, but never-active
  // inquiries must still be verified current before being excluded.
  if !l.activations.is_empty()&&extent.is_some_and(|e|e["kind"]=="point_ticks"){
   authority["exclusion_proof"]=json!({"type":"typed_family_disjoint","family":"interval","authenticated_explicit_extent":extent});
   return Ok(a10_z_result("excluded","typed_extent_disjoint",Value::Null,vec![],authority));
  }
  // Applicability preflight: current actual interval scene and complete alias
  // product. Missing/failed scene never proves absence or no-frame match.
  let scene_result=self.a9z_scene_at(ledger,world,None);
  let mut preflight=None;
  if let Ok(scene)=&scene_result{
   authority["query_scene"]=json!(ScenePin::new(scene)?);
   match a10_z_inventory(scene,question,&l,&l.root.hypotheses){
    Ok((i,parts))=>{authority["binding_inventory"]=json!(i);authority["all_historical_hypothesis_interpretations"]=json!(parts);preflight=Some((i,parts));},
    Err(e)=>{
     authority["query_binding_diagnostic"]=json!(e.diagnostic());
     if matches!(e,A10ZInventoryError::ProductCap){return Ok(a10_z_result("unresolved","candidate_product_cap",Value::Null,vec![],authority));}
    }
   }
   // A complete, independently authenticated alias inventory with zero legal
   // covers rules out every interval hypothesis without relying on proof state.
   if !l.activations.is_empty()&&preflight.as_ref().is_some_and(|(i,_)|i.bindings.is_empty()){
    authority["exclusion_proof"]=json!({"type":"complete_no_legal_alias_cover","all_alias_hits_retained":true,"historical_root_hypotheses":l.root.hypotheses});
    return Ok(a10_z_result("excluded","verified_no_compatible_interval_cover",Value::Null,vec![],authority));
   }
  }else if let Err(e)=&scene_result{authority["query_scene_diagnostic"]=json!(e.to_string());}
  let blocker_rows=||preflight.as_ref().map(|(i,p)|a10_z_null_rows(id,ledger,world,i,p)).unwrap_or_default();
  let blocked=|disposition:&str,reason:&str,mut auth:Value,diagnostic:Option<String>|{
   if let Some(d)=diagnostic{auth["authority_diagnostic"]=json!(d)}let rows=blocker_rows();let s=a10_z_scope_consensus(&rows);a10_z_result(disposition,reason,s,rows,auth)
  };
  // Live source authority: same exact current source loader and complete
  // proof-linked operator inventory as A9z. The old descriptor alone never
  // warrants lexical exclusion based on a stale model assignment.
  let (pin,models,operators)=match self.a9z_source_data(&l.root.source_id){Ok(x)=>x,Err(e)=>return Ok(blocked(if l.activations.is_empty(){"unresolved"}else{"stale"},"current_source_replay_failed",authority,Some(e.to_string())))};
  if pin!=l.root.source_pin||models!=l.root.models||operators!=l.root.operators{
   authority["changed_current_source_pin"]=json!(pin);authority["changed_current_operators"]=json!(operators);authority["changed_current_source_models"]=json!(models);
   return Ok(blocked(if l.activations.is_empty(){"unresolved"}else{"stale"},"current_source_or_proof_pin_changed",authority,None));
  }
  // Full machine source evidence is already retained in root_record.value;
  // current replay proved exact Value/typed model and operator equality. This
  // avoids duplicating the same immutable source pin multiple times in receipts.
  authority["current_source_equality"]=json!({"exact_pin":true,"exact_models":true,"exact_operators":true,
   "pin_path":"root_record.value.source_pin","models_path":"root_record.value.models","operators_path":"root_record.value.operators"});
  authority["current_proof_validity_claimed"]=json!(true);
  // A verified root with no activation has no semantic authority, irrespective
  // of the current query's spelling. Historical malformed roots already fail.
  if l.activations.is_empty(){
   if let Err(e)=self.a9z_live(&l){return Ok(blocked("unresolved","never_activated_root_live_evidence_unverified",authority,Some(e.to_string())))}
   if a10_z_conflicting_labels(&l.entries){return Ok(blocked("unresolved","contradictory_active_evidence",authority,None))}
   if let Err(e)=learn(&l.root,&l.entries){return Ok(blocked("unresolved","never_activated_learning_unverified",authority,Some(e)))}
   authority["exclusion_proof"]=json!({"type":"verified_never_activated","activation_count":0});
   return Ok(a10_z_result("excluded","verified_no_activation",Value::Null,vec![],authority));
  }
  // Exclude only an exhaustive current authenticated no-factor-match. If one
  // model interprets and another does not, preserve both as blocking rows.
  if preflight.as_ref().is_some_and(|(i,p)|!i.bindings.is_empty()&&!p.iter().flatten().any(a10_z_compatible)){
   authority["exclusion_proof"]=json!({"type":"complete_no_compatible_root_factor","all_raw_hypotheses_checked":true});
   return Ok(a10_z_result("excluded","verified_no_compatible_interval_factor",Value::Null,vec![],authority));
  }
  if let Err(e)=self.a9z_live(&l){return Ok(blocked("stale","current_grounded_policy_evidence_changed",authority,Some(e.to_string())))}
  if a10_z_conflicting_labels(&l.entries){return Ok(blocked("unresolved","contradictory_active_evidence",authority,None))}
  let learning=match learn(&l.root,&l.entries){Ok(v)=>v,Err(e)=>return Ok(blocked("unresolved","current_learning_replay_refused",authority,Some(e)))};
  authority["current_learning"]=json!(learning);
  let Some(active)=l.activations.last().filter(|a|a.through_events==l.entries.len())else{return Ok(blocked("stale","current_activation_missing_after_revision",authority,None))};
  if active.learning!=learning{return Ok(blocked("unresolved","current_activation_exact_replay_mismatch",authority,None))}
  authority["active_activation"]=json!({"key":activation_key(id,active.version),"activation":active,"record_sha256":sha(self.book.get(&activation_key(id,active.version)).ok_or("A10 active activation record missing")?)?});
  authority["active_raw_hypotheses"]=json!(active.learning.alive);
  let scene=match scene_result{Ok(s)=>s,Err(_)=>return Ok(blocked("unresolved","query_interval_scene_unresolved",authority,None))};
  if preflight.is_none(){return Ok(blocked("unresolved","complete_historical_interpretation_inventory_refused",authority,None));}
  let (inventory,parts)=match a10_z_inventory(&scene,question,&l,&active.learning.alive){Ok(v)=>v,Err(e)=>{
   let reason=if matches!(&e,A10ZInventoryError::ProductCap){"candidate_product_cap"}else{"complete_active_interpretation_inventory_refused"};
   return Ok(blocked("unresolved",reason,authority,Some(e.diagnostic())));
  }};
  authority["binding_inventory"]=json!(inventory);authority["active_interpretation_inventory"]=json!(parts);
  if inventory.bindings.is_empty()||!parts.iter().flatten().any(a10_z_compatible){
   authority["exclusion_proof"]=json!({"type":"complete_no_compatible_active_interpretation","all_raw_active_hypotheses_checked":true});
   return Ok(a10_z_result("excluded","verified_no_compatible_active_interval_interpretation",Value::Null,vec![],authority));
  }
  if inventory.bindings.iter().any(|b|!a10_z_interval_matches(extent,b)){
   authority["extent_conflict"]=json!({"authenticated_extent":extent,"raw_bound_scopes":inventory.bindings.iter().map(|b|a10_z_physical(ledger,world,b)).collect::<Vec<_>>(),"no_scope_reinterpretation":true});
   let rows=a10_z_null_rows(id,ledger,world,&inventory,&parts);return Ok(a10_z_result("unresolved","explicit_interval_extent_disagrees_with_raw_binding",a10_z_scope_consensus(&rows),rows,authority));
  }
  // Query evaluation through the exact existing physical-scope executor. It
  // returns all model alternatives and member/completion proofs, not a vote.
  let mut rows=Vec::new();let mut grounds=Vec::new();let mut scope_failed=false;let mut mixed=false;
  for (bi,(b,part))in inventory.bindings.iter().zip(&parts).enumerate(){
   let physical=a10_z_physical(ledger,world,b);
   let(s,evaluation,refusal)=match scope(&scene,b){
    Ok(s)=>match core::evaluate_scope(&l.root.models,&active.learning.alive,b,&l.root.operators,&s){Ok(e)=>(Some(s),Some(e),None),Err(e)=>(Some(s),None,Some(e))},
    Err(e)=>(None,None,Some(e.to_string())),
   };
   if evaluation.is_none(){scope_failed=true;}
   if let Some(e)=&evaluation{if e.interpretation_evaluations.len()!=part.len()||e.interpretation_evaluations.iter().zip(part).any(|(r,i)|r.interpretation!=*i){return Err("A10 interval evaluator lost or changed raw interpretation rows".into())}}
   for (hi,i) in part.iter().enumerate(){if !a10_z_compatible(i){mixed=true;}let answer=evaluation.as_ref().and_then(|e|e.interpretation_evaluations[hi].answer);rows.push(a10_z_row(id,bi,hi,i,physical.clone(),answer));}
   grounds.push(Grounding{binding_index:bi,scope:s,interpretation_inventory:part.clone(),evaluation,refusal});
  }
  authority["groundings"]=json!(grounds);
  // Each Grounding carries the exact active interpretation inventory; avoid
  // an additional duplicate full array after successful evaluation.
  authority.as_object_mut().ok_or("A10 malformed authority object")?.remove("active_interpretation_inventory");
  authority["active_interpretation_inventory_path"]=json!("groundings[].interpretation_inventory");
  let s=a10_z_scope_consensus(&rows);
  let (disposition,reason)=if inventory.refusal.is_some(){("unresolved","ambiguous_missing_or_extra_interval_alias_cover")}
   else if mixed{("unresolved","incomplete_interval_model_interpretations")}
   else if scope_failed{("unresolved","interval_physical_scope_or_evaluation_unresolved")}
   else{("candidate","current_applicable_interval_models")};
  Ok(a10_z_result(disposition,reason,s,rows,authority))
 }
}

// A10b is an additive user-confirmed same-span interval partition. This is
// deliberately separate from a10_probe_z and legacy exact_binding, which
// still refuse conflicting raw alias covers. Caller supplies a trusted,
// freshly replayed unscoped probe from the SAME active read-only generation;
// we rederive the entire raw inventory and selected physical evaluation here.
impl Store {
 pub(super) fn a10b_confirm_interval_probe(&self,id:&str,question:&str,ledger:&str,world:&str,
    extent:&Value,selected_scope:&Value,original:&Value,probe_index:usize)->Res<Value>{
  if !super::a10_work::is_active()||!self.read_only||
     original["disposition"]!="unresolved"||original["reason"]!="ambiguous_missing_or_extra_interval_alias_cover"{
   return Err("A10b expected fresh current ambiguous interval probe and read-only meter".into())
  }
  let a0=&original["authority"];
  // Complete original live source/proof/history already independently replayed
  // by A10. Recheck actual exact loader, root and active policy here, with
  // generation-local proof/vector caches, never cached final answers.
  let l=self.a9z_load(id)?;let active=self.a9z_active(&l)?;
  let key=root_key(id);let record=self.book.get(&key).ok_or("A10b missing current interval root")?;
  let ak=activation_key(id,active.version);let ar=self.book.get(&ak).ok_or("A10b missing active interval record")?;
  let expected_activation=json!({"key":ak,"activation":active,"record_sha256":sha(ar)?});
  if a0["root_key"]!=key||a0["root_record"]!=serde_json::to_value(record)?||
     a0["root_record_sha256"]!=sha(record)?||a0["active_activation"]!=expected_activation||
     a0["active_raw_hypotheses"]!=serde_json::to_value(&active.learning.alive)?||
     a0["current_proof_validity_claimed"]!=true{
   return Err("A10b fresh full authority differs from actual current interval policy".into())
  }
  let scene=self.a9z_scene_at(ledger,world,None)?;
  if a0["query_scene"]!=serde_json::to_value(ScenePin::new(&scene)?)?{
   return Err("A10b fresh full query scene differs from current verified scene".into())
  }
  let(inventory,parts)=a10_z_inventory(&scene,question,&l,&active.learning.alive)
      .map_err(|e|e.diagnostic())?;
  if a0["binding_inventory"]!=serde_json::to_value(&inventory)?{
   return Err("A10b exact complete raw alias inventory mismatch".into())
  }
  let n=inventory.bindings.len();
  if !(2..=8).contains(&n)||inventory.hits.len()!=n+2||inventory.refusal.as_deref()!=Some("ambiguous_missing_or_extra_alias_cover"){
   return Err("A10b nonselectable alias product".into())
  }
  let ch=inventory.hits.iter().filter(|h|h.alias.kind==core::AnchorKind::Class).collect::<Vec<_>>();
  let ph=inventory.hits.iter().filter(|h|h.alias.kind==core::AnchorKind::Place).collect::<Vec<_>>();
  let ih=inventory.hits.iter().filter(|h|h.alias.kind==core::AnchorKind::Interval).collect::<Vec<_>>();
  if ch.len()!=1||ph.len()!=1||ih.len()!=n{return Err("A10b hidden hit or competing class/place".into())}
  let h0=ih[0];let b0=&inventory.bindings[0];
  if ih.iter().any(|h|h.token_span!=h0.token_span||h.byte_span!=h0.byte_span||h.alias.phrase!=h0.alias.phrase)||
     ih.iter().map(|h|&h.alias.identity).collect::<BTreeSet<_>>().len()!=n||
     inventory.bindings.iter().any(|b|b.class_alias!=b0.class_alias||b.place_alias!=b0.place_alias||
       b.before_class!=b0.before_class||b.between_class_place!=b0.between_class_place||b.tail!=b0.tail||
       b.interval_alias.phrase!=h0.alias.phrase||ih.iter().filter(|h|h.alias==b.interval_alias).count()!=1){
   return Err("A10b different lexical spans, referents or factor residuals".into())
  }
  let p0=parts.first().and_then(|p|p.first()).ok_or("A10b missing active interpretation")?;
  if parts.len()!=n||parts.iter().any(|p|p!=&parts[0]||p.iter().any(|i|!a10_z_compatible(i)||
       i.operator_id!=p0.operator_id||i.operator_evidence_id!=p0.operator_evidence_id||i.hypothesis.program!=p0.hypothesis.program)){
   return Err("A10b competing executable meaning or incomplete model bijection".into())
  }
  let chosen=inventory.bindings.iter().enumerate().filter(|(_,b)|a10_z_interval_matches(Some(extent),b)).collect::<Vec<_>>();
  if chosen.len()!=1{return Err("A10b selected extent not exactly one complete raw cover".into())}
  let(bi,b)=chosen[0];let physical=a10_z_physical(ledger,world,b);
  if &physical!=selected_scope{return Err("A10b selected descriptor physical scope mismatch".into())}
  let grounds=a0["groundings"].as_array().ok_or("A10b missing complete full groundings")?;
  let rows=original["rows"].as_array().ok_or("A10b missing complete full raw rows")?;
  let hyps=active.learning.alive.len();
  if grounds.len()!=n||rows.len()!=n.checked_mul(hyps).ok_or("A10b row product overflow")?{
   return Err("A10b incomplete prior raw row product".into())
  }
  let mut selected_row_indices=vec![];let mut disjoint_row_indices=vec![];
  for (j,(bound,part))in inventory.bindings.iter().zip(&parts).enumerate(){
   let g=&grounds[j];let s=a10_z_physical(ledger,world,bound);
   if g["binding_index"]!=j||g["interpretation_inventory"]!=serde_json::to_value(part)?||
      !g["refusal"].is_null()||!g["scope"].is_object(){
    return Err("A10b full grounding identity or validity mismatch".into())
   }
   let ev=g["evaluation"]["interpretation_evaluations"].as_array().ok_or("A10b missing full evaluated model rows")?;
   if ev.len()!=hyps{return Err("A10b incomplete evaluated model rows".into())}
   for (hi,i) in part.iter().enumerate(){
    if ev[hi]["interpretation"]!=serde_json::to_value(i)?{return Err("A10b changed raw model interpretation".into())}
    let answer:Option<bool>=serde_json::from_value(ev[hi]["answer"].clone())?;
    let row_index=j*hyps+hi;
    if rows[row_index]!=a10_z_row(id,j,hi,i,s.clone(),answer){return Err("A10b old current row identity/evaluation mismatch".into())}
    if j==bi{selected_row_indices.push(row_index)}else{
     if a10_z_interval_matches(Some(extent),bound){return Err("A10b disjoint row still matches selected extent".into())}
     disjoint_row_indices.push(row_index);
    }
   }
  }
  if selected_row_indices.len()!=hyps||selected_row_indices.len()+disjoint_row_indices.len()!=rows.len(){
   return Err("A10b complete disjoint partition cardinality mismatch".into())
  }
  // Re-evaluate the exact selected current scope, including positive
  // transition witnesses, explicit negative completeness and count completion.
  // This is a new evaluator invocation; original diagnostics alone do not
  // grant authority, and all other original rows stay visible in the receipt.
  let scope=scope(&scene,b)?;
  let evaluation=core::evaluate_scope(&l.root.models,&active.learning.alive,b,&l.root.operators,&scope)?;
  let selected_grounding=Grounding{binding_index:bi,scope:Some(scope),interpretation_inventory:parts[bi].clone(),evaluation:Some(evaluation.clone()),refusal:None};
  let selected_grounding=serde_json::to_value(&selected_grounding)?;
  if selected_grounding!=grounds[bi]{return Err("A10b fresh selected evaluation differs from exact current scope".into())}
  let selected_rows=parts[bi].iter().enumerate().map(|(hi,i)|a10_z_row(id,bi,hi,i,physical.clone(),evaluation.interpretation_evaluations[hi].answer)).collect::<Vec<_>>();
  if selected_rows.iter().zip(&selected_row_indices).any(|(row,j)|row!=&rows[*j]){
   return Err("A10b selected raw row recomputation mismatch".into())
  }
  let partition=json!({"root_key":key,"original_probe_index":probe_index,"selected_binding_index":bi,
   "selected_scope":physical,"selected_grounding":selected_grounding,"selected_rows":selected_rows,
   "selected_row_indices":selected_row_indices,"disjoint_row_indices":disjoint_row_indices,
   "raw_row_count":rows.len(),"selected_extent":extent,
   "disjoint_reason":"excluded_by_user_selected_extent","full_raw_rows_path":format!("current_authority.probes[{probe_index}].probe.rows"),
   "full_alias_inventory_path":format!("current_authority.probes[{probe_index}].probe.authority.binding_inventory"),
   "all_raw_rows_retained":true,"selected_scope_freshly_evaluated":true,
   "same_span_and_meaning_replayed":true});
  let authority=json!({"kind":"a10b_selected_interval_authority","original_probe_index":probe_index,
   "original_authority_sha256":sha(a0)?,"selected_binding_index":bi,
   "selected_grounding_sha256":sha(&partition["selected_grounding"])?,
   "selected_row_indices":partition["selected_row_indices"],"disjoint_row_indices":partition["disjoint_row_indices"],
   "full_raw_rows_retained_in_current_authority":true,"selected_physical_evaluation_replayed":true});
  let probe=a10_z_result("candidate","current_user_selected_interval_models",physical,selected_rows,authority);
  Ok(json!({"partition":partition,"probe":probe}))
 }
}
