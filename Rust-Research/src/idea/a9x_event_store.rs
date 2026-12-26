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
#[derive(Debug)]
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
  valid_id(id)?;let key=root_key(id);let rr=self.book.get(&key).ok_or("unknown A9x event-frame inquiry")?;
  let root:Root=serde_json::from_value(rr.value.clone())?;
  if *rr!=root_record(&root)?||root.pool_sha256!=sha(&core::pool(&[1,2,3]))?||exact_binding(&root.raw,&root.scene)?!=(root.binding_inventory.clone(),root.binding.clone()){return Err("A9x root replay mismatch".into())}
  self.a9x_snapshot_check(&root.scene)?;
  let ops=self.a9x_procedure_inventory()?;if ops!=root.operators{return Err("A9x procedure inventory changed or stale".into())}
  let obs_prefix=format!("{key}:obs:");let act_prefix=format!("{key}:activation:");
  let mut entries=Vec::new();let mut teachers=BTreeSet::new();
  for (i,(k,r))in self.book.iter().filter(|(k,_)|k.starts_with(&obs_prefix)).enumerate(){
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
  for(i,(k,r))in self.book.iter().filter(|(k,_)|k.starts_with(&act_prefix)).enumerate(){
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
