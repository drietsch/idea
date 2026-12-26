//! Durable conditional raw-frame acquisition. Grounded evidence is distinct
//! from teacher judgments; executable operator identities are actual verified
//! prior procedures, never labels assigned by the learner.
use super::{Store,Book,Record as GraphRecord,Res,rec,sha,valid_id};
use super::a9x_event_core::{self as core,Binding,BindingInventory,FrameToken,Operator,Measurement,Learning,World};
use super::a9x_event_evidence::GroundedScene;
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Sha256,Digest};
use std::collections::{BTreeMap,BTreeSet};
const MAX_EVENTS:usize=256;
const MAX_BATCH:usize=4096;
const MAX_TEACHER_BYTES:usize=16384;
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Root{raw:String,scene:GroundedScene,binding_inventory:BindingInventory,binding:Binding,operators:Vec<Operator>,pool_sha256:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Teacher{id:String,payload:String,sha256:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Request{ledger:String,world:String,raw:String,label:Option<bool>,teacher:Teacher,#[serde(default)]supersedes:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Entry{request:Request,scene:GroundedScene,binding_inventory:BindingInventory,binding:Binding,world_signature:World,index:usize,challenge:bool,prior_learning_sha256:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Activation{version:usize,through_events:usize,history_sha256:String,operator_sha256:String,learning:Learning,unique_raw_program:bool}
#[derive(Debug,Clone,Serialize)]
struct Loaded{root:Root,entries:Vec<Entry>,activations:Vec<Activation>}
fn root_key(id:&str)->String{format!("a9x-event:{id}")}
fn entry_key(id:&str,n:usize)->String{format!("{}:obs:{n:08}",root_key(id))}
fn activation_key(id:&str,n:usize)->String{format!("{}:activation:{n:08}",root_key(id))}
fn ledger_key(scene:&GroundedScene)->String{format!("evidence:{}",scene.ledger)}
fn root_record(r:&Root)->Res<GraphRecord>{
 let mut links=BTreeMap::new();links.insert("GROUNDED_LEDGER".into(),ledger_key(&r.scene));
 for(i,op)in r.operators.iter().enumerate(){
  let target=if let Some(id)=op.id.strip_prefix("a9j:"){format!("procedural-acquisition:{id}")}else if let Some(id)=op.id.strip_prefix("a9l:"){format!("procedure-library:{id}")}else{return Err("A9x unknown operator source namespace".into())};
  links.insert(format!("ACQUIRED_OPERATOR_{i:03}"),target);
 }
 if let Some(m)=r.scene.evidence.first(){links.insert("GROUNDED_MANIFEST".into(),format!("evidence:{}:r:{:08}",r.scene.ledger,m.record_id));}
 Ok(GraphRecord{kind:"IdeaA9xEventFrameInquiry".into(),value:serde_json::to_value(r)?,links})
}
fn entry_record(id:&str,n:usize,e:&Entry,prior:&[Entry])->Res<GraphRecord>{
 let root=root_key(id);let ledger=ledger_key(&e.scene);let prev=n.checked_sub(1).map(|i|entry_key(id,i));
 let supersedes=e.request.supersedes.as_ref().map(|t|prior.iter().position(|p|&p.request.teacher.id==t).map(|i|entry_key(id,i)).ok_or("unknown superseded measurement")).transpose()?;
 let mut links=vec![("FRAME_INQUIRY",root.as_str()),("OBSERVATION_LEDGER",ledger.as_str())];
 if let Some(p)=prev.as_ref(){links.push(("PREVIOUS",p))}
 if let Some(p)=supersedes.as_ref(){links.push(("SUPERSEDES_MEASUREMENT",p))}
 let mut record=rec("IdeaA9xEventFrameMeasurement",serde_json::to_value(e)?,&links);
 for(i,ev)in e.scene.evidence.iter().enumerate(){record.links.insert(format!("OBSERVED_WITNESS_{i:03}"),format!("evidence:{}:r:{:08}",e.scene.ledger,ev.record_id));}
 Ok(record)
}
fn activation_record(id:&str,p:&Activation)->Res<GraphRecord>{
 let root=root_key(id);let old=p.version.checked_sub(1).map(|i|activation_key(id,i));let last=p.through_events.checked_sub(1).map(|i|entry_key(id,i)).ok_or("activation without measurements")?;
 let mut links=vec![("FRAME_INQUIRY",root.as_str()),("LAST_MEASUREMENT",last.as_str())];if let Some(o)=old.as_ref(){links.push(("REPLACES_ACTIVATION",o))}
 Ok(rec("IdeaA9xEventFrameActivation",serde_json::to_value(p)?,&links))
}
fn current_active(entries:&[Entry])->Vec<&Entry>{
 let old=entries.iter().filter_map(|e|e.request.supersedes.as_deref()).collect::<BTreeSet<_>>();
 entries.iter().filter(|e|!old.contains(e.request.teacher.id.as_str())).collect()
}
fn learn(operators:&[Operator],entries:&[Entry])->Result<Learning,String>{
 let m=current_active(entries).iter().map(|e|Measurement{index:e.index,label:e.request.label}).collect::<Vec<_>>();
 core::replay_active_evidence(operators,&m)
}
fn learning_digest(operators:&[Operator],entries:&[Entry])->Res<String>{
 let v=match learn(operators,entries){Ok(l)=>json!({"learning":l}),Err(e)=>json!({"refusal":e})};sha(&v)
}
fn eligible(l:&Learning,entries:&[Entry])->bool{
 let a=current_active(entries);!l.alive.is_empty()&&l.behavior_classes==1&&l.next.is_none()&&a.iter().any(|e|e.request.label==Some(true))&&a.iter().any(|e|e.request.label==Some(false))
}
fn activation(operators:&[Operator],entries:&[Entry],version:usize)->Res<Activation>{
 let l=learn(operators,entries).map_err(|e|format!("A9x activation refused: {e}"))?;
 if !eligible(&l,entries){return Err("A9x activation requires finished exact attention and both measured outcomes".into())}
 Ok(Activation{version,through_events:entries.len(),history_sha256:sha(&entries)?,operator_sha256:sha(&operators)?,unique_raw_program:l.alive.len()==1,learning:l})
}
fn teacher_validate(r:&Request,scene:&GroundedScene)->Res<()>{
 valid_id(&r.teacher.id)?;
 if r.teacher.payload.len()>MAX_TEACHER_BYTES||format!("{:x}",Sha256::digest(r.teacher.payload.as_bytes()))!=r.teacher.sha256{return Err("A9x teacher payload digest or byte limit".into())}
 let v:Value=serde_json::from_str(&r.teacher.payload)?;
 let want=json!({"schema":"a9x-simulator-label-v1","raw":r.raw,"world":r.world,"ledger":r.ledger,"label":r.label,"scene_artifact_sha256":scene.scene_digest});
 if v!=want{return Err("A9x teacher artifact does not bind raw utterance, scene, label and locator".into())}Ok(())
}
fn exact_binding(raw:&str,scene:&GroundedScene)->Res<(BindingInventory,Binding)>{
 let aliases=scene.grounded_aliases()?;let i=core::binding_inventory(raw,&aliases)?;
 if i.hits.len()!=2||i.bindings.len()!=1{return Err("A9x unresolved alias cover".into())}
 let b=i.bindings[0].clone();Ok((i,b))
}
impl Store{
 // Authenticate a stored historical scene against the immutable prefix of
 // its actual A8 ledger. Live suitability is separately required for all
 // active evidence; historical superseded observations remain inspectable.
 fn a9x_snapshot_check(&self,s:&GroundedScene)->Res<()>{
  let actual=self.a9x_scene_at_revision(&s.ledger,&s.manifest.world,Some(s.revision))?;
  if actual!=*s{return Err("A9x exact historical grounded scene/artifact replay mismatch".into())}Ok(())
 }
 fn a9x_event_load(&self,id:&str)->Res<Loaded>{
  super::a10_work::memo_res("a9x-policy-load-v1",&id,||{let k=root_key(id);let p=format!("{k}:");super::a10_work::historical(std::iter::once(k.clone()).chain(self.book.range(p.clone()..).take_while(|(x,_)|x.starts_with(&p)).map(|(x,_)|x.clone())))?;self.a9x_event_load_uncached(id)})
 }
 fn a9x_event_load_uncached(&self,id:&str)->Res<Loaded>{
  valid_id(id)?;let key=root_key(id);let rr=self.book.get(&key).ok_or("unknown A9x event-frame inquiry")?;
  let root:Root=serde_json::from_value(rr.value.clone())?;
  if *rr!=root_record(&root)?||root.pool_sha256!=sha(&core::pool(&[1,2,3]))?||exact_binding(&root.raw,&root.scene)?!=(root.binding_inventory.clone(),root.binding.clone()){return Err("A9x root replay mismatch".into())}
  self.a9x_snapshot_check(&root.scene)?;
  let ops=self.a9x_procedure_inventory()?;if ops!=root.operators{return Err("A9x procedure inventory changed or stale".into())}
  let obs_prefix=format!("{key}:obs:");let act_prefix=format!("{key}:activation:");
  let mut entries=Vec::new();let mut teachers=BTreeSet::new();
  for (i,(k,r))in self.book.range(obs_prefix.clone()..).take_while(|(k,_)|k.starts_with(&obs_prefix)).enumerate(){
   if i>=MAX_EVENTS{return Err("A9x measurement limit".into())}
   let e:Entry=serde_json::from_value(r.value.clone())?;
   self.a9x_snapshot_check(&e.scene)?;teacher_validate(&e.request,&e.scene)?;
   let expected=exact_binding(&e.request.raw,&e.scene)?;
   let sig=e.scene.world_signature(&expected.1.class_id,&expected.1.place_id)?;
   let pool=core::pool(&[1,2,3]);let index=pool.iter().position(|w|w==&sig).ok_or("A9x teaching signature outside fixed pool")?;
   if e.scene.ledger!=e.request.ledger||e.scene.manifest.world!=e.request.world||expected!=(e.binding_inventory.clone(),e.binding.clone())||e.binding.frame!=root.binding.frame||e.world_signature!=sig||e.index!=index||e.prior_learning_sha256!=learning_digest(&root.operators,&entries)?||!teachers.insert(e.request.teacher.id.clone())||*k!=entry_key(id,i)||*r!=entry_record(id,i,&e,&entries)?{return Err("A9x historical measurement replay mismatch".into())}
   if !e.challenge {
    if e.request.supersedes.is_some()||learn(&root.operators,&entries)?.next!=Some(index){return Err("A9x historical active selection mismatch".into())}
   }else if let Some(old)=e.request.supersedes.as_ref(){
    let o=current_active(&entries).into_iter().find(|x|&x.request.teacher.id==old).ok_or("A9x historical supersession target inactive")?;
    if o.index!=index{return Err("A9x correction changes measured signature".into())}
   }
   entries.push(e);
  }
  let mut activations:Vec<Activation>=Vec::new();
  for(i,(k,r))in self.book.range(act_prefix.clone()..).take_while(|(k,_)|k.starts_with(&act_prefix)).enumerate(){
   let a:Activation=serde_json::from_value(r.value.clone())?;
   if a.through_events>entries.len()||a.version!=i||activations.last().is_some_and(|p|p.through_events>=a.through_events)||a!=activation(&root.operators,&entries[..a.through_events],i)?||*k!=activation_key(id,i)||*r!=activation_record(id,&a)?{return Err("A9x historical activation replay mismatch".into())}
   activations.push(a)
  }
  if self.book.keys().any(|k|k.starts_with(&format!("{key}:"))&&!k.starts_with(&obs_prefix)&&!k.starts_with(&act_prefix)){return Err("A9x unexpected namespace record".into())}
  Ok(Loaded{root,entries,activations})
 }
 fn a9x_live(&self,l:&Loaded)->Res<()>{
  let root=&l.root.scene;
  if self.a9x_scene(&root.ledger,&root.manifest.world)?!=*root{return Err("A9x root binding evidence stale; start a new inquiry".into())}
  for e in current_active(&l.entries){
   if self.a9x_scene(&e.scene.ledger,&e.scene.manifest.world)?!=e.scene{return Err("A9x active teaching scene stale; explicit reacquisition required".into())}
  }
  Ok(())
 }
 pub fn a9x_event_start(&mut self,id:&str,raw:&str,ledger:&str,world:&str)->Res<Value>{
  valid_id(id)?;let scene=self.a9x_scene(ledger,world)?;let (binding_inventory,binding)=exact_binding(raw,&scene)?;
  let _=scene.world_signature(&binding.class_id,&binding.place_id)?;
  let operators=self.a9x_procedure_inventory()?;let _=core::candidates(&operators)?;
  let r=Root{raw:raw.into(),scene,binding_inventory,binding,operators,pool_sha256:sha(&core::pool(&[1,2,3]))?};
  self.append(Book::from([(root_key(id),root_record(&r)?)]))?;self.a9x_event_status(id)
 }
 fn a9x_report(&self,id:&str,l:&Loaded)->Res<Value>{
  let stale=self.a9x_live(l).err().map(|e|e.to_string());
  let result=learn(&l.root.operators,&l.entries);
  let current=l.activations.last().filter(|a|a.through_events==l.entries.len()&&stale.is_none()&&result.as_ref().is_ok_and(|x|&a.learning==x));
  let status=if stale.is_some(){"stale_grounded_evidence"}else if result.is_err(){"contradictory_or_no_surviving_program"}else if current.is_some(){"active_conditional_behavior"}else if result.as_ref().is_ok_and(|x|eligible(x,&l.entries)){"eligible_for_activation"}else{"inquiry"};
  let next=result.as_ref().ok().and_then(|x|x.next).and_then(|i|core::pool(&[1,2,3]).get(i).cloned()).filter(|_|stale.is_none());
  Ok(json!({"schema":"idea-a9x-event-frame-status-v1","status":status,"id":id,"frame":l.root.binding.frame,"operators":l.root.operators,"training_pool_sha256":l.root.pool_sha256,
   "training_pool_size":core::pool(&[1,2,3]).len(),"learning":result.as_ref().ok(),"next_world":next,"refusal_reason":stale.or_else(||result.err()),
   "activation":current,"event_count":l.entries.len(),"active_measurements":current_active(&l.entries).len(),"history_sha256":sha(&l.entries)?,
   "source_authentication_claimed":false,"human_semantics_acquired":false,"gold_syntax_supplied":false,"world_commitment":false}))
 }
 pub fn a9x_event_status(&self,id:&str)->Res<Value>{
  match self.a9x_event_load(id){Ok(l)=>self.a9x_report(id,&l),Err(e)=>Ok(json!({"status":"abstain_unverified_current_inquiry","id":id,"reason":e.to_string(),"answer":null,"human_semantics_acquired":false,"world_commitment":false}))}
 }
 pub fn a9x_event_next(&self,id:&str)->Res<Value>{self.a9x_event_status(id)}
 fn a9x_event_measure(&mut self,id:&str,request:Value,challenge:bool)->Res<Value>{
  let l=self.a9x_event_load(id)?;if l.entries.len()>=MAX_EVENTS{return Err("A9x history event limit".into())}
  let r:Request=serde_json::from_value(request)?;
  if l.entries.iter().any(|e|e.request.teacher.id==r.teacher.id){return Err("A9x duplicate teacher measurement ID".into())}
  let scene=self.a9x_scene(&r.ledger,&r.world)?;teacher_validate(&r,&scene)?;
  let(binding_inventory,binding)=exact_binding(&r.raw,&scene)?;
  if binding.frame!=l.root.binding.frame{return Err("A9x raw frame mismatch".into())}
  let world_signature=scene.world_signature(&binding.class_id,&binding.place_id)?;
  let index=core::pool(&[1,2,3]).iter().position(|w|w==&world_signature).ok_or("A9x teaching world outside frozen pool")?;
  if !challenge{
   self.a9x_live(&l)?;
   if r.supersedes.is_some()||learn(&l.root.operators,&l.entries)?.next!=Some(index){return Err("A9x not selected active experiment".into())}
  }else if let Some(old)=r.supersedes.as_ref(){
   let o=current_active(&l.entries).into_iter().find(|e|&e.request.teacher.id==old).ok_or("A9x correction target not active")?;
   if o.index!=index{return Err("A9x challenge must retain measured signature for supersession".into())}
  }
  let e=Entry{request:r,scene,binding_inventory,binding,world_signature,index,challenge,prior_learning_sha256:learning_digest(&l.root.operators,&l.entries)?};
  let n=l.entries.len();self.append(Book::from([(entry_key(id,n),entry_record(id,n,&e,&l.entries)?)]))?;self.a9x_event_status(id)
 }
 pub fn a9x_event_observe(&mut self,id:&str,request:Value)->Res<Value>{self.a9x_event_measure(id,request,false)}
 pub fn a9x_event_challenge(&mut self,id:&str,request:Value)->Res<Value>{self.a9x_event_measure(id,request,true)}
 pub fn a9x_event_activate(&mut self,id:&str)->Res<Value>{
  let l=self.a9x_event_load(id)?;self.a9x_live(&l)?;
  if l.activations.last().is_some_and(|a|a.through_events==l.entries.len()){return self.a9x_report(id,&l)}
  let a=activation(&l.root.operators,&l.entries,l.activations.len())?;
  self.append(Book::from([(activation_key(id,a.version),activation_record(id,&a)?)]))?;self.a9x_event_status(id)
 }
 fn a9x_active<'a>(&self,l:&'a Loaded)->Res<&'a Activation>{
  self.a9x_live(l)?;let a=l.activations.last().filter(|a|a.through_events==l.entries.len()).ok_or("A9x active conditional policy unavailable")?;
  if learn(&l.root.operators,&l.entries)?!=a.learning{return Err("A9x current exact policy mismatch".into())}Ok(a)
 }
 // A9y consumes only a cold-replayed, live active policy. Source roots,
 // ordered history, exact activation and whole current proof generation all
 // participate in the immutable dependency pin. No change to A9x activation.
 pub(crate) fn a9x_event_active_pin(&self,id:&str)->Res<Value>{
  let l=self.a9x_event_load(id)?;let a=self.a9x_active(&l)?;
  let k=activation_key(id,a.version);let rk=root_key(id);
  let root_sha256=sha(self.book.get(&rk).ok_or("missing replayed root")?)?;
  let activation_record_sha256=sha(self.book.get(&k).ok_or("missing replayed activation")?)?;
  let mut history=Vec::new();
  for (i,e) in l.entries.iter().enumerate(){
   let key=entry_key(id,i);
   history.push(json!({"record_key":key,"record_sha256":sha(self.book.get(&key).ok_or("missing replayed measurement")?)?,
     "raw":e.request.raw,"ledger":e.request.ledger,"world":e.request.world,"index":e.index,
     "world_signature":e.world_signature,"label":e.request.label,"teacher_id":e.request.teacher.id,
     "teacher_sha256":e.request.teacher.sha256,"scene_digest":e.scene.scene_digest,
     "scene_revision":e.scene.revision,"scene_revision_digest":e.scene.revision_digest,
     "supersedes":e.request.supersedes,"challenge":e.challenge,"prior_learning_sha256":e.prior_learning_sha256}));
  }
  let inv=self.a9x_procedure_inventory_report()?;
  Ok(json!({"schema":"idea-a9x-active-source-pin-v1","id":id,"root_key":rk,"root_record_sha256":root_sha256,
    "activation_key":k,"activation_record_sha256":activation_record_sha256,
    "frame":l.root.binding.frame,"raw":l.root.raw,"root_scene_digest":l.root.scene.scene_digest,
    "root_scene_ledger":l.root.scene.ledger,"root_scene_world":l.root.scene.manifest.world,
    "root_scene_revision":l.root.scene.revision,"root_scene_revision_digest":l.root.scene.revision_digest,
    "operators":l.root.operators,"alive":a.learning.alive,"history_sha256":a.history_sha256,
    "history":history,"activation_version":a.version,"operator_sha256":a.operator_sha256,
    "operator_inventory_sha256":inv["inventory_sha256"],"dependency_record_generation_sha256":inv["dependency_record_generation_sha256"],
    "training_pool_sha256":l.root.pool_sha256,"through_events":a.through_events,
    "source_authentication_claimed":false,"human_semantics_acquired":false,"world_commitment":false}))
 }
 pub fn a9y_source_pin(&self,id:&str)->Res<Value>{self.a9x_event_active_pin(id)}
 pub fn a9x_event_apply(&self,id:&str,ledger:&str,world:&str,raw:&str)->Res<Value>{
  let mut v=match (||->Res<Value>{
   let l=self.a9x_event_load(id)?;let a=self.a9x_active(&l)?;
   let scene=self.a9x_scene(ledger,world)?;let (inventory,binding)=exact_binding(raw,&scene)?;
   if binding.frame!=l.root.binding.frame{return Err("A9x unknown raw frame".into())}
   let w=scene.world_signature(&binding.class_id,&binding.place_id)?;
   let answer=core::consensus(&l.root.operators,&a.learning.alive,&w)?;
   Ok(json!({"schema":"idea-a9x-event-frame-receipt-v1","status":if answer.is_some(){"conditional_executable_answer"}else{"abstain_program_disagreement"},"id":id,"ledger":ledger,"world":world,"raw":raw,"scene_digest":scene.scene_digest,
    "binding_inventory":inventory,"world_signature":w,"answer":answer,"operator_sha256":a.operator_sha256,"history_sha256":a.history_sha256,"activation_version":a.version,
    "surviving_raw_programs":a.learning.alive.len(),"unique_raw_program":a.unique_raw_program,"conditional_on_complete_attested_observation":true,"human_semantics_acquired":false,"gold_syntax_supplied":false,"world_commitment":false}))
  })(){Ok(v)=>v,Err(e)=>json!({"schema":"idea-a9x-event-frame-receipt-v1","status":"abstain_unverified_grounded_or_program_evidence","id":id,"ledger":ledger,"world":world,"raw":raw,"answer":null,"reason":e.to_string(),"human_semantics_acquired":false,"world_commitment":false})};
  v["receipt_sha256"]=json!(sha(&v)?);Ok(v)
 }
 pub fn a9x_event_verify(&self,id:&str,ledger:&str,world:&str,raw:&str,receipt:Value)->Res<Value>{
  let v=self.a9x_event_apply(id,ledger,world,raw)?;
  if v!=receipt{return Err("A9x exact current event receipt mismatch".into())}Ok(json!({"status":"verified_exact_current_event_receipt","proposal_status":v["status"],"receipt_sha256":v["receipt_sha256"],"answer":v["answer"],"human_semantics_acquired":false,"world_commitment":false}))
 }
 pub fn a9x_event_batch(&self,id:&str,worlds:Value)->Res<Value>{
  let worlds:Vec<World>=serde_json::from_value(worlds)?;if worlds.is_empty()||worlds.len()>MAX_BATCH{return Err("A9x typed finite batch bound".into())}
  let l=self.a9x_event_load(id)?;let a=self.a9x_active(&l)?;
  let mut results=Vec::with_capacity(worlds.len());
  for w in worlds{let answer=core::consensus(&l.root.operators,&a.learning.alive,&w)?;results.push(json!({"world":w,"answer":answer}));}
  let mut v=json!({"schema":"idea-a9x-finite-signature-batch-v1","status":"conditional_finite_signature_evaluation","id":id,"count":results.len(),"results":results,"operator_sha256":a.operator_sha256,"history_sha256":a.history_sha256,
   "actual_a8_occupancy_attested_for_batch":false,"human_semantics_acquired":false,"world_commitment":false});v["receipt_sha256"]=json!(sha(&v)?);Ok(v)
 }
}
// A10 STAGED additive probe: append inside canonical a9x_event_store.rs only
// after the prior A9z candidate is frozen and all A10 source gates are set.
// This keeps legacy a9x_event_apply semantics and authority unchanged.
fn a10_x_result(disposition:&str,reason:&str,scope:Option<Value>,rows:Vec<Value>,authority:Value,_query_truth_evaluations:usize)->Value{
 json!({"disposition":disposition,"reason":reason,"scope":scope,"rows":rows,"authority":authority,
  // Historical records / A8 projection and training-vector work are metered
  // by the A10 request-local exact-generation instrumentation, not again here.
  "work":{"historical_records":0,"truth_evaluations":0,"manifest_projections":0}})
}
fn a10_x_scope(scene:&GroundedScene,b:&Binding)->Value{
 json!({"ledger":scene.ledger,"world":scene.manifest.world,"kind":"point_ticks","ticks":scene.manifest.times,"class_id":b.class_id,"place_id":b.place_id})
}
fn a10_x_common_scope(scopes:&[Value])->Option<Value>{
 if scopes.len()==1{Some(scopes[0].clone())}else{None}
}
fn a10_x_pin_graph_records(book:&Book,id:&str)->Res<Option<Vec<Value>>>{
 let rk=root_key(id);let p=format!("{rk}:");
 let exact=book.get_key_value(&rk).into_iter().chain(book.range(p.clone()..).take_while(|(k,_)|k.starts_with(&p))).collect::<Vec<_>>();
 // Charge actual distinct direct historical record reads, even when no-match
 // excludes without invoking a full policy loader. Shared metering dedups.
 super::a10_work::historical(exact.iter().map(|(k,_)|(*k).clone()))?;
 let mut rows=Vec::new();let mut bytes=2usize;
 for (key,record) in exact{
  let row=json!({"key":key,"record":record});
  let n=serde_json::to_vec(&row)?.len().checked_add(1).ok_or("A10 point authority byte overflow")?;
  bytes=bytes.checked_add(n).ok_or("A10 point authority byte overflow")?;
  // The exact record list alone cannot fit the existing complete 2 MiB
  // receipt. Refuse atomically before keeping a potentially huge prefix.
  if bytes>super::a10_question_core::MAX_RECEIPT_BYTES{return Ok(None)}
  rows.push(row);
 }
 Ok(Some(rows))
}
impl Store {
 // Historical raw frame descriptor does not need current program semantics:
 // it is the exact independently re-projected historical A8 root scene and
 // raw alias cover, plus actual immutable root record/kind/edges. It can
 // prove a frame mismatch even if the historical operator proof became stale.
 fn a10_x_descriptor(&self,id:&str)->Res<Root>{
  valid_id(id)?;let rk=root_key(id);super::a10_work::historical(std::iter::once(rk.clone()))?;let record=self.book.get(&rk).ok_or("A10 missing A9x root record")?;
  let root:Root=serde_json::from_value(record.value.clone())?;
  if *record!=root_record(&root)?||root.pool_sha256!=sha(&core::pool(&[1,2,3]))?||exact_binding(&root.raw,&root.scene)?!=(root.binding_inventory.clone(),root.binding.clone()){
   return Err("A10 historical A9x raw descriptor replay mismatch".into())
  }
  self.a9x_snapshot_check(&root.scene)?;
  let _=core::candidates(&root.operators)?;
  let _=root.scene.world_signature(&root.binding.class_id,&root.binding.place_id)?;
  Ok(root)
 }
 // Sibling A9y applicability may consume this descriptor to prove a lexical
 // no-match over a superset of every historical source scaffold, without
 // assuming stale operator values are current. No semantic authority granted.
 pub(super) fn a10_x_historical_descriptor(&self,id:&str)->Res<Value>{
  let r=self.a10_x_descriptor(id)?;let rk=root_key(id);
  let record=self.book.get(&rk).ok_or("A10 missing authenticated A9x historical root")?;
  Ok(json!({"schema":"idea-a10-a9x-historical-descriptor-v1","id":id,"root_key":rk,"root_record":record,"root_record_sha256":sha(record)?,
   "raw":r.raw,"frame":r.binding.frame,"historical_binding_inventory":r.binding_inventory,"historical_scene":r.scene,
   "historical_descriptor_replayed":true,"current_semantic_authority_claimed":false}))
 }
 pub(super) fn a10_probe_x(&self,id:&str,question:&str,ledger:&str,world:&str,extent:Option<&Value>)->Res<Value>{
  let graph_records=match a10_x_pin_graph_records(&self.book,id)?{Some(v)=>v,None=>return Ok(a10_x_result("unresolved","work_cap_preflight_refusal",None,vec![],json!({"family":"a9x","id":id,"complete_authority_record_list_exceeds_receipt_cap":true}),0))};
  let ever_activated=graph_records.iter().any(|r|r["record"]["kind"]=="IdeaA9xEventFrameActivation");
  let mut authority=json!({"family":"a9x","id":id,"ever_activated":ever_activated,"root_and_child_records":graph_records,"current_historical_replay":false,"query_scene":null,"query_binding_inventory":null,"candidate_scopes":[],"program_inventory":null,"human_semantics_acquired":false,"world_commitment":false});
  let descriptor=match self.a10_x_historical_descriptor(id){Ok(x)=>x,Err(e)=>{
   authority["descriptor_error"]=json!(e.to_string());
   return Ok(a10_x_result("unresolved","unverified_historical_descriptor",None,vec![],authority,0))
  }};
  let frame:Vec<FrameToken>=serde_json::from_value(descriptor["frame"].clone())?;
  authority["historical_descriptor"]=descriptor;
  // A never-activated root must be a complete verified inquiry, even if its
  // lexical frame looks irrelevant. A malformed never-activated root blocks.
  let loaded_never=if !ever_activated {
   match self.a9x_event_load(id){
    Ok(l) if l.activations.is_empty()=>Some(l),
    Ok(_)=>return Ok(a10_x_result("unresolved","activation_inventory_mismatch",None,vec![],authority,0)),
    Err(e)=>{authority["history_error"]=json!(e.to_string());return Ok(a10_x_result("unresolved","unverified_never_activated_inquiry",None,vec![],authority,0))}
   }
  }else{None};
  if let Some(l)=loaded_never.as_ref(){
   authority["current_historical_replay"]=json!(true);authority["history_entry_count"]=json!(l.entries.len());authority["activation_count"]=json!(0);
   if let Err(e)=self.a9x_live(l){authority["live_error"]=json!(e.to_string());return Ok(a10_x_result("unresolved","unverified_never_activated_inquiry",None,vec![],authority,0))}
   authority["current_semantic_authority"]=json!(false);
   return Ok(a10_x_result("excluded","verified_never_activated_inquiry",None,vec![],authority,0))
  }
  // Extent is independently authenticated by the A10 controller before it
  // reaches this adapter. A typed interval is disjoint from all point frames.
  if extent.is_some_and(|e|e["kind"]=="interval"){
   authority["authenticated_extent"]=json!(extent);
   return Ok(a10_x_result("excluded","incompatible_extent_family",None,vec![],authority,0))
  }
  let scene=match self.a9x_scene(ledger,world){Ok(s)=>s,Err(e)=>{
   authority["query_scene_error"]=json!(e.to_string());
   return Ok(a10_x_result("unresolved","unresolved_query_scene",None,vec![],authority,0))
  }};
  authority["query_scene"]=serde_json::to_value(&scene)?;
  if let Some(e)=extent {
   if e["kind"]!="point_ticks"||e["ticks"]!=serde_json::to_value(&scene.manifest.times)?{
    authority["authenticated_extent"]=e.clone();return Ok(a10_x_result("unresolved","incompatible_explicit_extent",None,vec![],authority,0))
   }
  }
  let inv=match scene.grounded_aliases().and_then(|a|Ok(core::binding_inventory(question,&a)?)){
   Ok(i)=>i,Err(e)=>{authority["binding_error"]=json!(e.to_string());return Ok(a10_x_result("unresolved","unresolved_query_binding_inventory",None,vec![],authority,0))}
  };
  authority["query_binding_inventory"]=serde_json::to_value(&inv)?;
  let matches=inv.bindings.iter().enumerate().filter(|(_,b)|b.frame==frame).collect::<Vec<_>>();
  authority["matching_binding_indices"]=json!(matches.iter().map(|(i,_)|i).collect::<Vec<_>>());
  // Complete verified alias inventory plus historical frame equality is a
  // sound lexical no-match; no stale program values were needed.
  if matches.is_empty(){return Ok(a10_x_result("excluded","no_compatible_frame",None,vec![],authority,0))}
  let scopes=matches.iter().map(|(_,b)|a10_x_scope(&scene,b)).collect::<Vec<_>>();
  let scope=a10_x_common_scope(&scopes);authority["candidate_scopes"]=json!(scopes);
  // Use exact original loader. A stale historical operator namespace, an
  // invalid history, or any unavailable relevant proof blocks rather than
  // parsing a legacy apply error or falling back to another policy.
  let l=match self.a9x_event_load(id){Ok(l)=>l,Err(e)=>{
   authority["history_error"]=json!(e.to_string());
   return Ok(a10_x_result("stale","potentially_applicable_unverified_history",scope,vec![],authority,0))
  }};
  authority["current_historical_replay"]=json!(true);authority["history_entry_count"]=json!(l.entries.len());authority["activation_count"]=json!(l.activations.len());
  // Full exact history/activation records already retained once in authority.root_and_child_records.
  let current_learning=learn(&l.root.operators,&l.entries);
  authority["current_learning_disposition"]=json!(if current_learning.is_ok(){"consistent"}else if super::a10_work::snapshot().blocked{"work_cap_preflight_refusal"}else{"contradictory_or_no_surviving_program"});
  authority["contradictory_active_evidence"]=json!(current_learning.is_err()&&!super::a10_work::snapshot().blocked);
  let a=match self.a9x_active(&l){Ok(a)=>a,Err(e)=>{
   authority["active_error"]=json!(e.to_string());
   return Ok(a10_x_result("stale","potentially_applicable_stale_activation",scope,vec![],authority,0))
  }};
  // Full stable proof inventory, with cache hit/miss telemetry removed from
  // semantic receipt: identical current generation gives identical bytes.
  let mut proofs=self.a9x_procedure_inventory_report()?;
  if let Some(m)=proofs.as_object_mut(){m.remove("independent_program_proofs_replayed_this_request");m.remove("exact_unchanged_record_generation_cache_used");}
  authority["program_inventory"]=proofs;
  authority["active_policy"]=serde_json::to_value(a)?;authority["active_policy_key"]=json!(activation_key(id,a.version));
  authority["source_root_sha256"]=json!(sha(&l.root)?);authority["operators"]=serde_json::to_value(&l.root.operators)?;
  let product=matches.len().checked_mul(a.learning.alive.len()).ok_or("A10 A9x candidate product arithmetic")?;
  if product>4096||a.learning.alive.is_empty(){return Ok(a10_x_result("unresolved","candidate_product_cap_or_empty",scope,vec![],authority,0))}
  let ambiguous=inv.hits.len()!=2||inv.bindings.len()!=1;
  let mut rows=Vec::new();let mut predicted=0usize;let mut worlds=Vec::new();let mut missing=false;
  for (i,b) in matches {
   let s=a10_x_scope(&scene,b);
   let w=scene.world_signature(&b.class_id,&b.place_id);
   if let Err(e)=&w{missing=true;worlds.push(json!({"binding_index":i,"world_signature":null,"refusal":e.to_string()}));}
   if let Ok(w)=&w{worlds.push(json!({"binding_index":i,"world_signature":w,"refusal":null}));}
   for (j,p) in a.learning.alive.iter().enumerate(){
    // Legacy exact alias contract does not grant Boolean authority when
    // competing/extra hits exist. Preserve every raw candidate and scope.
    let answer=if !ambiguous{if let Ok(w)=&w{predicted+=1;Some(core::predict(&l.root.operators,p,w)?)}else{None}}else{None};
    rows.push(json!({"identity":{"family":"a9x","root_id":id,"activation_version":a.version,"binding_index":i,"program_index":j,"program":p},"answer":answer,"scope":s}));
   }
  }
  authority["world_signatures"]=json!(worlds);authority["query_truth_evaluations"]=json!(predicted);
  let (disposition,reason)=if ambiguous{("unresolved","ambiguous_alias_cover")}else if missing{("unresolved","incomplete_point_grounding")}else{("candidate","current_complete_candidate")};
  Ok(a10_x_result(disposition,reason,scope,rows,authority,predicted))
 }
}
