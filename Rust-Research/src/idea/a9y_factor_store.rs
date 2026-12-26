//! Persistent acquisition of reusable language factors from authenticated A9x
//! active policies and independently attested A8 scenes. The immutable source
//! receipt and each measurement are replayed; a change anywhere in the pinned
//! dependency generation removes authority instead of guessing new meanings.
use super::{Store,Book,Record as GraphRecord,Res,rec,sha,valid_id};
use super::a9x_event_core::{self as event,Binding,BindingInventory,FrameToken,Operator,Candidate,Measurement,World};
use super::a9x_event_evidence::GroundedScene;
use super::a9y_factor_core as core;
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Sha256,Digest};
use std::collections::{BTreeMap,BTreeSet};
const MAX_EVENTS:usize=64;
const MAX_BATCH:usize=4096;
const MAX_TEACHER_BYTES:usize=16384;
// Exact apply receipts must fit the existing bounded CLI receipt reader.
const MAX_VERIFY_RECEIPT_BYTES:usize=3*1024*1024;

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Teacher {id:String,payload:String,sha256:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Request {ledger:String,world:String,raw:String,label:Option<bool>,teacher:Teacher,#[serde(default)] supersedes:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Entry {request:Request,scene:GroundedScene,binding_inventory:BindingInventory,binding:Binding,world_signature:World,index:usize,challenge:bool,prior_learning_sha256:String}

fn root_key(id:&str)->String{format!("a9y-factor:{id}")}
fn entry_key(id:&str,n:usize)->String{format!("{}:obs:{n:08}",root_key(id))}
fn activation_key(id:&str,n:usize)->String{format!("{}:activation:{n:08}",root_key(id))}
fn ledger_key(s:&GroundedScene)->String{format!("evidence:{}",s.ledger)}
fn entry_record(id:&str,n:usize,e:&Entry,prior:&[Entry])->Res<GraphRecord>{
 let root=root_key(id);let ledger=ledger_key(&e.scene);let prev=n.checked_sub(1).map(|i|entry_key(id,i));
 let supersedes=e.request.supersedes.as_ref().map(|t|prior.iter().position(|p|&p.request.teacher.id==t).map(|i|entry_key(id,i)).ok_or("A9y unknown superseded measurement")).transpose()?;
 let mut links=vec![("FACTOR_INQUIRY",root.as_str()),("OBSERVATION_LEDGER",ledger.as_str())];
 if let Some(p)=prev.as_ref(){links.push(("PREVIOUS",p))}
 if let Some(p)=supersedes.as_ref(){links.push(("SUPERSEDES_MEASUREMENT",p))}
 let mut r=rec("IdeaA9yFactorMeasurement",serde_json::to_value(e)?,&links);
 for(i,ev)in e.scene.evidence.iter().enumerate(){r.links.insert(format!("OBSERVED_WITNESS_{i:03}"),format!("evidence:{}:r:{:08}",e.scene.ledger,ev.record_id));}
 Ok(r)
}
fn current_active(entries:&[Entry])->Vec<&Entry>{
 let old=entries.iter().filter_map(|e|e.request.supersedes.as_deref()).collect::<BTreeSet<_>>();
 entries.iter().filter(|e|!old.contains(e.request.teacher.id.as_str())).collect()
}
fn teacher_validate(r:&Request,scene:&GroundedScene)->Res<()>{
 valid_id(&r.teacher.id)?;
 if r.teacher.payload.len()>MAX_TEACHER_BYTES||format!("{:x}",Sha256::digest(r.teacher.payload.as_bytes()))!=r.teacher.sha256{return Err("A9y teacher payload digest or byte limit".into())}
 let v:Value=serde_json::from_str(&r.teacher.payload)?;
 let want=json!({"schema":"a9y-simulator-label-v1","raw":r.raw,"world":r.world,"ledger":r.ledger,"label":r.label,"scene_artifact_sha256":scene.scene_digest});
 if v!=want{return Err("A9y teacher artifact does not bind raw utterance, scene, label and locator".into())}Ok(())
}
fn exact_binding(raw:&str,scene:&GroundedScene)->Res<(BindingInventory,Binding)>{
 let aliases=scene.grounded_aliases()?;let i=event::binding_inventory(raw,&aliases)?;
 if i.hits.len()!=2||i.bindings.len()!=1{return Err("A9y unresolved alias cover, competing or extra independently grounded alias".into())}
 let b=i.bindings[0].clone();
 if event::a9x_raw_token_count(raw)?>16{return Err("A9y prospective 16 raw token bound".into())}
 Ok((i,b))
}
impl Store {
 fn a9y_snapshot_check(&self,s:&GroundedScene)->Res<()>{
  let actual=self.a9x_scene_at_revision(&s.ledger,&s.manifest.world,Some(s.revision))?;
  if actual!=*s{return Err("A9y exact historical grounded scene/artifact replay mismatch".into())}Ok(())
 }
 fn a9y_current_pins(&self,ids:&[String])->Res<Vec<Value>>{
  if ids.len()!=3||ids.iter().collect::<BTreeSet<_>>().len()!=3{return Err("A9y exactly three distinct source roots required".into())}
  ids.iter().map(|id|self.a9x_event_active_pin(id)).collect()
 }
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Root {
 source_ids:Vec<String>,source_pins:Vec<Value>,operators:Vec<Operator>,
 raw:String,scene:GroundedScene,binding_inventory:BindingInventory,binding:Binding,
 structural:core::StructureInventory,extension:Vec<core::Extension>,pool_sha256:String,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Activation {version:usize,through_events:usize,root_sha256:String,history_sha256:String,operator_sha256:String,learning:core::Learning}
struct Loaded {root:Root,entries:Vec<Entry>,activations:Vec<Activation>}
fn root_record(r:&Root)->Res<GraphRecord>{
 let mut links=BTreeMap::new();links.insert("GROUNDED_LEDGER".into(),ledger_key(&r.scene));
 for (i,pin) in r.source_pins.iter().enumerate(){
  links.insert(format!("SOURCE_POLICY_{i:03}"),pin["activation_key"].as_str().ok_or("A9y source activation link missing")?.to_string());
 }
 for(i,op)in r.operators.iter().enumerate(){
  let target=if let Some(id)=op.id.strip_prefix("a9j:"){format!("procedural-acquisition:{id}")}
  else if let Some(id)=op.id.strip_prefix("a9l:"){format!("procedure-library:{id}")}
  else{return Err("A9y unknown operator source namespace".into())};
  links.insert(format!("ACQUIRED_OPERATOR_{i:03}"),target);
 }
 for(i,ev)in r.scene.evidence.iter().enumerate(){links.insert(format!("OBSERVED_WITNESS_{i:03}"),format!("evidence:{}:r:{:08}",r.scene.ledger,ev.record_id));}
 Ok(GraphRecord{kind:"IdeaA9yFactorInquiry".into(),value:serde_json::to_value(r)?,links})
}
fn activation_record(id:&str,p:&Activation)->Res<GraphRecord>{
 let root=root_key(id);let old=p.version.checked_sub(1).map(|i|activation_key(id,i));
 let last=p.through_events.checked_sub(1).map(|i|entry_key(id,i)).ok_or("A9y activation without measurements")?;
 let mut links=vec![("FACTOR_INQUIRY",root.as_str()),("LAST_MEASUREMENT",last.as_str())];
 if let Some(o)=old.as_ref(){links.push(("REPLACES_ACTIVATION",o))}
 Ok(rec("IdeaA9yFactorActivation",serde_json::to_value(p)?,&links))
}
fn source_frames(source_ids:&[String],pins:&[Value],operators:&[Operator])->Res<Vec<core::SourceFrame>>{
 if source_ids.len()!=3||pins.len()!=3{return Err("A9y source pin inventory mismatch".into())}
 let mut result=Vec::new();
 for (id,pin) in source_ids.iter().zip(pins){
  if pin["schema"]!="idea-a9x-active-source-pin-v1"||pin["id"]!=*id||serde_json::from_value::<Vec<Operator>>(pin["operators"].clone())?!=operators{return Err("A9y source pin operator inventory mismatch".into())}
  if event::a9x_raw_token_count(pin["raw"].as_str().ok_or("A9y missing source raw")?)?>16{return Err("A9y source raw token bound".into())}
  result.push(core::SourceFrame{frame:serde_json::from_value(pin["frame"].clone())?,candidates:serde_json::from_value::<Vec<Candidate>>(pin["alive"].clone())?});
 }
 Ok(result)
}
fn learn(root:&Root,entries:&[Entry])->Result<core::Learning,String>{
 let m=current_active(entries).iter().map(|e|Measurement{index:e.index,label:e.request.label}).collect::<Vec<_>>();
 let mut l=core::replay_active_evidence(&root.extension,&root.operators,&m)?;
 // A corrected/superseded label remains an experiment event and the total
 // budget cannot be reset by supersession. At cap still report survivors.
 if entries.len()>=MAX_EVENTS{l.next=None}
 Ok(l)
}
fn learning_digest(root:&Root,entries:&[Entry])->Res<String>{
 let v=match learn(root,entries){Ok(l)=>json!({"learning":l}),Err(e)=>json!({"refusal":e})};sha(&v)
}
fn eligible(l:&core::Learning,entries:&[Entry])->bool{
 let a=current_active(entries);!l.alive.is_empty()&&l.behavior_classes==1&&l.next.is_none()&&a.iter().any(|e|e.request.label==Some(true))&&a.iter().any(|e|e.request.label==Some(false))
}
fn activation(root:&Root,entries:&[Entry],version:usize)->Res<Activation>{
 let l=learn(root,entries).map_err(|e|format!("A9y activation refused: {e}"))?;
 if !eligible(&l,entries){return Err("A9y activation requires complete exact attention and both measured outcomes".into())}
 Ok(Activation{version,through_events:entries.len(),root_sha256:sha(root)?,history_sha256:sha(&entries)?,operator_sha256:sha(&root.operators)?,learning:l})
}
impl Store {
 fn a9y_root_verify(&self,r:&Root)->Res<()> {
  self.a9y_snapshot_check(&r.scene)?;
  if exact_binding(&r.raw,&r.scene)?!=(r.binding_inventory.clone(),r.binding.clone())||r.pool_sha256!=sha(&event::pool(&[1,2,3]))? {return Err("A9y root binding or frozen pool mismatch".into())}
  let _=r.scene.world_signature(&r.binding.class_id,&r.binding.place_id)?;
  let pins=self.a9y_current_pins(&r.source_ids)?;
  let operators=self.a9x_procedure_inventory()?;
  if pins!=r.source_pins||operators!=r.operators{return Err("A9y pinned source policy or actual operator identity/proof generation changed; reacquisition required".into())}
  let sources=source_frames(&r.source_ids,&pins,&operators)?;
  let structural=core::discover(&sources,&operators)?;
  let extension=core::extend(&structural.models,&r.binding.frame,&operators)?;
  if structural!=r.structural||extension!=r.extension{return Err("A9y complete raw structural and extension inventory replay mismatch".into())}
  Ok(())
 }
 fn a9y_load(&self,id:&str)->Res<Loaded>{
  valid_id(id)?;let key=root_key(id);let rr=self.book.get(&key).ok_or("unknown A9y factor inquiry")?;
  let root:Root=serde_json::from_value(rr.value.clone())?;
  if *rr!=root_record(&root)?{return Err("A9y root record replay mismatch".into())}
  self.a9y_root_verify(&root)?;
  let obs_prefix=format!("{key}:obs:");let act_prefix=format!("{key}:activation:");
  let mut entries:Vec<Entry>=Vec::new();let mut teachers=BTreeSet::new();let pool=event::pool(&[1,2,3]);
  for (i,(k,r))in self.book.iter().filter(|(k,_)|k.starts_with(&obs_prefix)).enumerate(){
   if i>=MAX_EVENTS{return Err("A9y measurement event limit".into())}
   let e:Entry=serde_json::from_value(r.value.clone())?;
   self.a9y_snapshot_check(&e.scene)?;teacher_validate(&e.request,&e.scene)?;
   let expected=exact_binding(&e.request.raw,&e.scene)?;
   let sig=e.scene.world_signature(&expected.1.class_id,&expected.1.place_id)?;
   let index=pool.iter().position(|w|w==&sig).ok_or("A9y teaching signature outside fixed pool")?;
   if e.scene.ledger!=e.request.ledger||e.scene.manifest.world!=e.request.world||e.request.raw!=root.raw||expected!=(e.binding_inventory.clone(),e.binding.clone())||e.binding.frame!=root.binding.frame||e.world_signature!=sig||e.index!=index||e.prior_learning_sha256!=learning_digest(&root,&entries)?||!teachers.insert(e.request.teacher.id.clone())||*k!=entry_key(id,i)||*r!=entry_record(id,i,&e,&entries)?{return Err("A9y historical measurement replay mismatch".into())}
   if !e.challenge {
    if e.request.supersedes.is_some()||learn(&root,&entries)?.next!=Some(index){return Err("A9y historical active selection mismatch".into())}
   }else if let Some(old)=e.request.supersedes.as_ref(){
    let o=current_active(&entries).into_iter().find(|x|&x.request.teacher.id==old).ok_or("A9y historical supersession target inactive")?;
    if o.index!=index{return Err("A9y correction changes measured signature".into())}
   }
   entries.push(e);
  }
  let mut activations:Vec<Activation>=Vec::new();
  for(i,(k,r))in self.book.iter().filter(|(k,_)|k.starts_with(&act_prefix)).enumerate(){
   let a:Activation=serde_json::from_value(r.value.clone())?;
   if a.through_events>entries.len()||a.version!=i||activations.last().is_some_and(|p|p.through_events>=a.through_events)||a!=activation(&root,&entries[..a.through_events],i)?||*k!=activation_key(id,i)||*r!=activation_record(id,&a)?{return Err("A9y historical activation replay mismatch".into())}
   activations.push(a);
  }
  if self.book.keys().any(|k|k.starts_with(&format!("{key}:"))&&!k.starts_with(&obs_prefix)&&!k.starts_with(&act_prefix)){return Err("A9y unexpected namespace record".into())}
  Ok(Loaded{root,entries,activations})
 }
 fn a9y_live(&self,l:&Loaded)->Res<()>{
  let root=&l.root.scene;
  if self.a9x_scene(&root.ledger,&root.manifest.world)?!=*root{return Err("A9y root binding evidence stale; start a new inquiry".into())}
  for e in current_active(&l.entries){
   if self.a9x_scene(&e.scene.ledger,&e.scene.manifest.world)?!=e.scene{return Err("A9y active teaching scene stale; explicit reacquisition required".into())}
  }
  Ok(())
 }
 pub fn a9y_factor_start(&mut self,id:&str,source_ids:Value,raw:&str,ledger:&str,world:&str)->Res<Value>{
  valid_id(id)?;let source_ids:Vec<String>=serde_json::from_value(source_ids)?;
  let scene=self.a9x_scene(ledger,world)?;let (binding_inventory,binding)=exact_binding(raw,&scene)?;
  let _=scene.world_signature(&binding.class_id,&binding.place_id)?;
  let source_pins=self.a9y_current_pins(&source_ids)?;
  let operators=self.a9x_procedure_inventory()?;
  let sources=source_frames(&source_ids,&source_pins,&operators)?;
  let structural=core::discover(&sources,&operators)?;
  let extension=core::extend(&structural.models,&binding.frame,&operators)?;
  let root=Root{source_ids,source_pins,operators,raw:raw.into(),scene,binding_inventory,binding,structural,extension,pool_sha256:sha(&event::pool(&[1,2,3]))?};
  self.append(Book::from([(root_key(id),root_record(&root)?)]))?;self.a9y_factor_status(id)
 }
 fn a9y_report(&self,id:&str,l:&Loaded)->Res<Value>{
  let stale=self.a9y_live(l).err().map(|e|e.to_string());let result=learn(&l.root,&l.entries);
  let current=l.activations.last().filter(|a|a.through_events==l.entries.len()&&stale.is_none()&&result.as_ref().is_ok_and(|x|&a.learning==x));
  let status=if stale.is_some(){"stale_grounded_evidence"}else if result.is_err(){"contradictory_or_no_surviving_program"}else if current.is_some(){"active_conditional_behavior"}else if result.as_ref().is_ok_and(|x|eligible(x,&l.entries)){"eligible_for_activation"}else{"inquiry"};
  let next=result.as_ref().ok().and_then(|x|x.next).and_then(|i|event::pool(&[1,2,3]).get(i).cloned()).filter(|_|stale.is_none());
  Ok(json!({"schema":"idea-a9y-factor-status-v1","status":status,"id":id,"raw":l.root.raw,"frame":l.root.binding.frame,
   "source_pins":l.root.source_pins,"operators":l.root.operators,"structural":l.root.structural,"extension":l.root.extension,
   "root_sha256":sha(&l.root)?,"root_binding_inventory":l.root.binding_inventory,"root_scene":l.root.scene,
   "training_pool_sha256":l.root.pool_sha256,"training_pool_size":event::pool(&[1,2,3]).len(),"learning":result.as_ref().ok(),"next_world":next,"refusal_reason":stale.or_else(||result.err()),
   "activation":current,"event_count":l.entries.len(),"active_measurements":current_active(&l.entries).len(),"events":l.entries,"history_sha256":sha(&l.entries)?,
   "source_authentication_claimed":false,"human_semantics_acquired":false,"gold_syntax_supplied":false,"world_commitment":false}))
 }
 pub fn a9y_factor_status(&self,id:&str)->Res<Value>{
  match self.a9y_load(id){Ok(l)=>self.a9y_report(id,&l),Err(e)=>Ok(json!({"status":"abstain_unverified_current_inquiry","id":id,"reason":e.to_string(),"answer":null,"human_semantics_acquired":false,"world_commitment":false}))}
 }
 pub fn a9y_factor_next(&self,id:&str)->Res<Value>{self.a9y_factor_status(id)}
 fn a9y_measure(&mut self,id:&str,request:Value,challenge:bool)->Res<Value>{
  let l=self.a9y_load(id)?;if l.entries.len()>=MAX_EVENTS{return Err("A9y history event limit".into())}
  let r:Request=serde_json::from_value(request)?;
  if l.entries.iter().any(|e|e.request.teacher.id==r.teacher.id){return Err("A9y duplicate teacher measurement ID".into())}
  let scene=self.a9x_scene(&r.ledger,&r.world)?;teacher_validate(&r,&scene)?;
  let (binding_inventory,binding)=exact_binding(&r.raw,&scene)?;
  if r.raw!=l.root.raw||binding.frame!=l.root.binding.frame{return Err("A9y raw teaching frame mismatch".into())}
  let world_signature=scene.world_signature(&binding.class_id,&binding.place_id)?;
  let index=event::pool(&[1,2,3]).iter().position(|w|w==&world_signature).ok_or("A9y teaching world outside frozen pool")?;
  if !challenge {
   self.a9y_live(&l)?;
   if r.supersedes.is_some()||learn(&l.root,&l.entries)?.next!=Some(index){return Err("A9y not selected active experiment".into())}
  }else if let Some(old)=r.supersedes.as_ref(){
   let o=current_active(&l.entries).into_iter().find(|e|&e.request.teacher.id==old).ok_or("A9y correction target not active")?;
   if o.index!=index{return Err("A9y challenge must retain measured signature for supersession".into())}
  }
  let e=Entry{request:r,scene,binding_inventory,binding,world_signature,index,challenge,prior_learning_sha256:learning_digest(&l.root,&l.entries)?};
  let n=l.entries.len();self.append(Book::from([(entry_key(id,n),entry_record(id,n,&e,&l.entries)?)]))?;self.a9y_factor_status(id)
 }
 pub fn a9y_factor_observe(&mut self,id:&str,request:Value)->Res<Value>{self.a9y_measure(id,request,false)}
 pub fn a9y_factor_challenge(&mut self,id:&str,request:Value)->Res<Value>{self.a9y_measure(id,request,true)}
 pub fn a9y_factor_activate(&mut self,id:&str)->Res<Value>{
  let l=self.a9y_load(id)?;self.a9y_live(&l)?;
  if l.activations.last().is_some_and(|a|a.through_events==l.entries.len()){return self.a9y_report(id,&l)}
  let a=activation(&l.root,&l.entries,l.activations.len())?;
  self.append(Book::from([(activation_key(id,a.version),activation_record(id,&a)?)]))?;self.a9y_factor_status(id)
 }
 fn a9y_active<'a>(&self,l:&'a Loaded)->Res<&'a Activation>{
  self.a9y_live(l)?;let a=l.activations.last().filter(|a|a.through_events==l.entries.len()).ok_or("A9y active conditional policy unavailable")?;
  if learn(&l.root,&l.entries)?!=a.learning{return Err("A9y current exact policy mismatch".into())}Ok(a)
 }
}

#[derive(Clone,Debug,Serialize)]
struct Grounding {binding_index:usize,interpretations:Vec<core::InterpretationAlternative>,world_signature:Option<World>,world_refusal:Option<String>}
fn query_groundings(raw:&str,scene:&GroundedScene,models:&[core::Model])->Res<(BindingInventory,Vec<Grounding>)>{
 if event::a9x_raw_token_count(raw)?>16{return Err("A9y prospective 16 raw token bound".into())}
 let inventory=event::binding_inventory(raw,&scene.grounded_aliases()?)?;
 if inventory.bindings.len().checked_mul(models.len()).is_none_or(|x|x>4096){return Err("A9y complete query grounding/model product exceeds 4096; no partial authority".into())}
 let mut groundings=Vec::new();
 for (i,b) in inventory.bindings.iter().enumerate(){
  let interpreted=core::interpretation_inventory(models,&b.frame)?;
  let (world_signature,world_refusal)=match scene.world_signature(&b.class_id,&b.place_id){Ok(w)=>(Some(w),None),Err(e)=>(None,Some(e.to_string()))};
  groundings.push(Grounding{binding_index:i,interpretations:interpreted,world_signature,world_refusal});
 }
 Ok((inventory,groundings))
}
fn full_binding(inventory:&BindingInventory,groundings:&[Grounding])->bool{
 inventory.hits.len()==2&&inventory.bindings.len()==1&&groundings.len()==1&&groundings[0].world_signature.is_some()
}
fn query_candidates(g:&Grounding)->Option<Vec<Candidate>>{
 let out=g.interpretations.iter().map(|x|x.candidate.clone()).collect::<Option<Vec<Candidate>>>()?;
 if out.is_empty(){None}else{Some(out)}
}
impl Store {
 pub fn a9y_factor_apply(&self,id:&str,ledger:&str,world:&str,raw:&str)->Res<Value>{
  let mut v=match (||->Res<Value>{
   let l=self.a9y_load(id)?;let a=self.a9y_active(&l)?;
   let scene=self.a9x_scene(ledger,world)?;let models=a.learning.models();
   let (inventory,groundings)=query_groundings(raw,&scene,&models)?;
   let mut status="abstain_unresolved_alias_or_grounding";let mut answer=None;let mut signature=None;let mut candidates=None;
   if full_binding(&inventory,&groundings){
    let g=&groundings[0];signature=g.world_signature.clone();candidates=query_candidates(g);
    if candidates.is_some(){
     answer=core::consensus(&models,&inventory.bindings[0].frame,&l.root.operators,signature.as_ref().unwrap())?;
     status=if answer.is_some(){"conditional_executable_answer"}else{"abstain_model_disagreement"};
    }else{status="abstain_incomplete_model_interpretation";}
   }
   Ok(json!({"schema":"idea-a9y-factor-receipt-v1","status":status,"id":id,"ledger":ledger,"world":world,"raw":raw,
    "scene_digest":scene.scene_digest,"scene_revision":scene.revision,"scene_revision_digest":scene.revision_digest,"scene_evidence":scene.evidence,
    "binding_inventory":inventory,"groundings":groundings,"world_signature":signature,"answer":answer,"candidate_inventory":candidates,"model_inventory":models,
    "source_pin_sha256":sha(&l.root.source_pins)?,"root_sha256":a.root_sha256,"history_sha256":a.history_sha256,"operator_sha256":a.operator_sha256,"activation_version":a.version,
    "conditional_on_complete_attested_observation":true,"human_semantics_acquired":false,"gold_syntax_supplied":false,"world_commitment":false}))
  })(){Ok(v)=>v,Err(e)=>json!({"schema":"idea-a9y-factor-receipt-v1","status":"abstain_unverified_grounded_or_program_evidence","id":id,"ledger":ledger,"world":world,"raw":raw,"answer":null,"reason":e.to_string(),"human_semantics_acquired":false,"world_commitment":false})};
  v["receipt_sha256"]=json!(sha(&v)?);
  let bytes=serde_json::to_vec(&v)?.len();
  if bytes>MAX_VERIFY_RECEIPT_BYTES {
   let oversized_sha256=v["receipt_sha256"].clone();
   v=json!({"schema":"idea-a9y-factor-receipt-v1","status":"abstain_oversized_exact_verification_receipt","id":id,"ledger":ledger,"world":world,"raw":raw,
    "answer":null,"reason":"complete exact receipt exceeds existing CLI verification byte bound; no partial authority","complete_receipt_bytes":bytes,"complete_receipt_sha256":oversized_sha256,
    "human_semantics_acquired":false,"world_commitment":false});
   v["receipt_sha256"]=json!(sha(&v)?);
  }
  Ok(v)
 }
 pub fn a9y_factor_verify(&self,id:&str,ledger:&str,world:&str,raw:&str,receipt:Value)->Res<Value>{
  let v=self.a9y_factor_apply(id,ledger,world,raw)?;
  if v!=receipt{return Err("A9y exact current factor receipt mismatch".into())}
  Ok(json!({"status":"verified_exact_current_factor_receipt","proposal_status":v["status"],"receipt_sha256":v["receipt_sha256"],"answer":v["answer"],"human_semantics_acquired":false,"world_commitment":false}))
 }
 pub fn a9y_factor_batch(&self,id:&str,ledger:&str,world:&str,raw:&str,worlds:Value)->Res<Value>{
  let worlds:Vec<World>=serde_json::from_value(worlds)?;
  if worlds.is_empty()||worlds.len()>MAX_BATCH{return Err("A9y typed finite batch bound".into())}
  let l=self.a9y_load(id)?;let a=self.a9y_active(&l)?;let scene=self.a9x_scene(ledger,world)?;let models=a.learning.models();
  let (inventory,groundings)=query_groundings(raw,&scene,&models)?;
  let candidates=if full_binding(&inventory,&groundings){query_candidates(&groundings[0])}else{None};
  let mut results=Vec::with_capacity(worlds.len());
  for w in worlds{
   let answer=if candidates.is_some(){core::consensus(&models,&inventory.bindings[0].frame,&l.root.operators,&w)?}else{None};
   results.push(json!({"world":w,"answer":answer}));
  }
  let mut v=json!({"schema":"idea-a9y-finite-factor-batch-v1","status":if candidates.is_some(){"conditional_finite_signature_evaluation"}else{"abstain_unresolved_alias_or_model"},
   "id":id,"ledger":ledger,"world":world,"raw":raw,"alias_scene_digest":scene.scene_digest,"binding_inventory":inventory,"groundings":groundings,"candidate_inventory":candidates,"model_inventory":models,
   "count":results.len(),"results":results,"source_pin_sha256":sha(&l.root.source_pins)?,"root_sha256":a.root_sha256,"operator_sha256":a.operator_sha256,"history_sha256":a.history_sha256,"activation_version":a.version,
   "actual_a8_occupancy_attested_for_batch":false,"human_semantics_acquired":false,"world_commitment":false});
  v["receipt_sha256"]=json!(sha(&v)?);Ok(v)
 }
}

// STAGED PATCH: place this impl in canonical a9y_factor_store.rs only after
// A9y freeze/gates have concluded. No A9y policy behavior modified.
impl Store {
 pub(crate) fn a9y_interval_source_pin(&self,id:&str)->Res<Value>{
  let l=self.a9y_load(id)?;let a=self.a9y_active(&l)?;
  let rk=root_key(id);let ak=activation_key(id,a.version);
  let root_record_sha256=sha(self.book.get(&rk).ok_or("A9z missing replayed A9y root")?)?;
  let activation_record_sha256=sha(self.book.get(&ak).ok_or("A9z missing replayed A9y activation")?)?;
  let inv=self.a9x_procedure_inventory_report()?;
  let mut history=Vec::new();
  for(i,e)in l.entries.iter().enumerate(){
   let key=entry_key(id,i);let record_sha256=sha(self.book.get(&key).ok_or("A9z missing replayed A9y measurement")?)?;
   history.push(json!({"record_key":key,"record_sha256":record_sha256,"raw":e.request.raw,
    "ledger":e.request.ledger,"world":e.request.world,"scene_digest":e.scene.scene_digest,"index":e.index,
    "world_signature":e.world_signature,"label":e.request.label,"teacher_id":e.request.teacher.id,"teacher_sha256":e.request.teacher.sha256,
    "supersedes":e.request.supersedes,"challenge":e.challenge,"prior_learning_sha256":e.prior_learning_sha256}));
  }
  Ok(json!({"schema":"idea-a9y-active-source-pin-v1","id":id,"root_key":rk,"activation_key":ak,
   "root_sha256":a.root_sha256,"root_record_sha256":root_record_sha256,"activation_record_sha256":activation_record_sha256,
   "source_pins":l.root.source_pins,"source_pin_sha256":sha(&l.root.source_pins)?,"raw":l.root.raw,"frame":l.root.binding.frame,
   "root_scene_digest":l.root.scene.scene_digest,"structural_inventory_sha256":sha(&l.root.structural)?,
   "initial_extension_sha256":sha(&l.root.extension)?,"models":a.learning.models(),"alive":a.learning.alive,
   "history":history,"history_sha256":a.history_sha256,"through_events":a.through_events,"activation_version":a.version,
   "operators":l.root.operators,"operator_sha256":a.operator_sha256,"operator_inventory_sha256":inv["inventory_sha256"],
   "dependency_record_generation_sha256":inv["dependency_record_generation_sha256"],
   "source_authentication_claimed":false,"human_semantics_acquired":false,"world_commitment":false}))
 }
}
