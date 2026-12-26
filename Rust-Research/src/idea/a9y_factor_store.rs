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
#[derive(Clone,Serialize)]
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
  super::a10_work::memo_res("a9y-policy-load-v1",&id,||{let k=root_key(id);let p=format!("{k}:");super::a10_work::historical(std::iter::once(k.clone()).chain(self.book.range(p.clone()..).take_while(|(x,_)|x.starts_with(&p)).map(|(x,_)|x.clone())))?;self.a9y_load_uncached(id)})
 }
 fn a9y_load_uncached(&self,id:&str)->Res<Loaded>{
  valid_id(id)?;let key=root_key(id);let rr=self.book.get(&key).ok_or("unknown A9y factor inquiry")?;
  let root:Root=serde_json::from_value(rr.value.clone())?;
  if *rr!=root_record(&root)?{return Err("A9y root record replay mismatch".into())}
  self.a9y_root_verify(&root)?;
  let obs_prefix=format!("{key}:obs:");let act_prefix=format!("{key}:activation:");
  let mut entries:Vec<Entry>=Vec::new();let mut teachers=BTreeSet::new();let pool=event::pool(&[1,2,3]);
  for (i,(k,r))in self.book.range(obs_prefix.clone()..).take_while(|(k,_)|k.starts_with(&obs_prefix)).enumerate(){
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
  for(i,(k,r))in self.book.range(act_prefix.clone()..).take_while(|(k,_)|k.starts_with(&act_prefix)).enumerate(){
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
// A10 STAGED additive probe: append inside canonical a9y_factor_store.rs
// only after prior freeze. Historical lexical no-match is proved via a
// conservative *superset* of all scaffold cuts from verified source frame
// descriptors, not historical operator assignments that could be stale.
fn a10_y_result(disposition:&str,reason:&str,scope:Option<Value>,rows:Vec<Value>,authority:Value)->Value{
 json!({"disposition":disposition,"reason":reason,"scope":scope,"rows":rows,"authority":authority,
  // Shared A10 request-local exact-generation instrumentation meters actual
  // historical record, query/teaching truth, and A8 projection work centrally.
  "work":{"historical_records":0,"truth_evaluations":0,"manifest_projections":0}})
}
fn a10_y_scope(scene:&GroundedScene,b:&Binding)->Value{
 json!({"ledger":scene.ledger,"world":scene.manifest.world,"kind":"point_ticks","ticks":scene.manifest.times,"class_id":b.class_id,"place_id":b.place_id})
}
fn a10_y_common_scope(scopes:&[Value])->Option<Value>{
 if scopes.len()==1{Some(scopes[0].clone())}else{None}
}
fn a10_y_pin_graph_records(book:&Book,id:&str)->Res<Option<Vec<Value>>>{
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
type A10YPhrase=Vec<String>;
fn a10_y_regions(frame:&[FrameToken])->Res<[A10YPhrase;3]>{
 if frame.len()>16{return Err("A10 A9y historical residual frame bound".into())}
 let mut r=[vec![],vec![],vec![]];let mut k=0;
 for x in frame {
  match x{
   FrameToken::Raw{text} if !text.is_empty()=>r[k].push(text.clone()),
   FrameToken::Hole{anchor:event::AnchorKind::Class} if k==0=>k=1,
   FrameToken::Hole{anchor:event::AnchorKind::Place} if k==1=>k=2,
   _=>return Err("A10 A9y historical frame hole order".into()),
  }
 }
 if k!=2||r[0].is_empty()||r[1].is_empty(){return Err("A10 A9y missing required historical factor region".into())}Ok(r)
}
fn a10_y_cuts(xs:&[&A10YPhrase])->Vec<(A10YPhrase,A10YPhrase)>{
 if xs.is_empty(){return vec![]};let n=xs.iter().map(|x|x.len()).min().unwrap_or(0);
 let mut out=vec![];
 for p in 0..n{for s in 0..n-p{
  let pre=&xs[0][..p];let suf=&xs[0][xs[0].len()-s..];
  if xs.iter().all(|x|x.starts_with(pre)&&x.ends_with(suf)){out.push((pre.to_vec(),suf.to_vec()));}
 }}
 out
}
fn a10_y_middle(x:&[String],p:&[String],s:&[String])->Option<A10YPhrase>{
 if x.len()<=p.len()+s.len()||!x.starts_with(p)||!x.ends_with(s){return None}
 Some(x[p.len()..x.len()-s.len()].to_vec())
}
#[derive(Clone,Debug,Serialize)]
struct A10YLexicalShape {prefix0:A10YPhrase,suffix0:A10YPhrase,prefix1:A10YPhrase,suffix1:A10YPhrase,tail:A10YPhrase,swap:bool,q_phrases:BTreeSet<A10YPhrase>,t_phrases:BTreeSet<A10YPhrase>}
fn a10_y_split(shape:&A10YLexicalShape,r:&[A10YPhrase;3])->Option<(A10YPhrase,A10YPhrase)>{
 if r[2]!=shape.tail{return None}
 let a=a10_y_middle(&r[0],&shape.prefix0,&shape.suffix0)?;let b=a10_y_middle(&r[1],&shape.prefix1,&shape.suffix1)?;
 Some(if shape.swap{(b,a)}else{(a,b)})
}
// All shared literal scaffolds (both role assignments) from historical source
// frames, retaining every potential lexical factor from the source frames and
// the extension frame. No operator ID, point mask or teacher truth used.
// This is an overapproximation: inconsistent factor semantics are *not*
// removed, so no-match is sound even if a source/procedure pin later changed.
fn a10_y_lexical_superset(frames:&[Vec<FrameToken>],extension:&[FrameToken])->Res<Vec<A10YLexicalShape>>{
 if frames.len()!=3{return Err("A10 A9y historical source frame denominator".into())}
 let r=frames.iter().map(|f|a10_y_regions(f)).collect::<Res<Vec<_>>>()?;let e=a10_y_regions(extension)?;
 if r.iter().any(|x|x[2]!=r[0][2]){return Err("A10 A9y inconsistent historical literal tails".into())}
 let p0=a10_y_cuts(&r.iter().map(|x|&x[0]).collect::<Vec<_>>());let p1=a10_y_cuts(&r.iter().map(|x|&x[1]).collect::<Vec<_>>());
 let total=p0.len().checked_mul(p1.len()).and_then(|n|n.checked_mul(2)).ok_or("A10 A9y historical lexical product overflow")?;
 if total>4096||total==0{return Err("A10 A9y historical lexical product bound".into())}
 let mut out=vec![];
 for (a,b) in p0{for (c,d) in &p1{for swap in [false,true]{
  let mut shape=A10YLexicalShape{prefix0:a.clone(),suffix0:b.clone(),prefix1:c.clone(),suffix1:d.clone(),tail:r[0][2].clone(),swap,q_phrases:BTreeSet::new(),t_phrases:BTreeSet::new()};
  // Every real extended model must parse all three sources AND its root
  // extension frame. Retain even models with 0 or 2 new factors (superset).
  let cuts=r.iter().chain(std::iter::once(&e)).map(|x|a10_y_split(&shape,x)).collect::<Option<Vec<_>>>();
  if let Some(cuts)=cuts{for(q,t)in cuts{shape.q_phrases.insert(q);shape.t_phrases.insert(t);}out.push(shape);}
 }}}
 if out.is_empty(){return Err("A10 A9y no historically plausible lexical scaffold".into())}Ok(out)
}
fn a10_y_possible_shapes(shapes:&[A10YLexicalShape],f:&[FrameToken])->Vec<usize>{
 let Ok(r)=a10_y_regions(f)else{return vec![]};
 shapes.iter().enumerate().filter_map(|(i,s)|a10_y_split(s,&r).filter(|(q,t)|s.q_phrases.contains(q)&&s.t_phrases.contains(t)).map(|_|i)).collect()
}
impl Store {
 // Authenticate historical A9y root + actual A8 historical scene, and every
 // linked A9x source frame descriptor independently. Historical source
 // activation records and ordered compact pin rows must match immutable
 // actual graph records. This does not certify stale historical operator
 // meanings; the lexical superset never consumes those values.
 fn a10_y_descriptor(&self,id:&str)->Res<(Root,Value,Vec<A10YLexicalShape>)>{
  valid_id(id)?;let rk=root_key(id);super::a10_work::historical(std::iter::once(rk.clone()))?;let record=self.book.get(&rk).ok_or("A10 missing A9y root record")?;
  let root:Root=serde_json::from_value(record.value.clone())?;
  if *record!=root_record(&root)?||root.pool_sha256!=sha(&event::pool(&[1,2,3]))?||exact_binding(&root.raw,&root.scene)?!=(root.binding_inventory.clone(),root.binding.clone()){
   return Err("A10 historical A9y raw descriptor replay mismatch".into())
  }
  self.a9y_snapshot_check(&root.scene)?;let _=root.scene.world_signature(&root.binding.class_id,&root.binding.place_id)?;
  if root.source_ids.len()!=3||root.source_pins.len()!=3||root.source_ids.iter().collect::<BTreeSet<_>>().len()!=3{return Err("A10 A9y historical source descriptor count".into())}
  let mut source_descriptors=vec![];let mut frames=vec![];
  for (source_id,pin) in root.source_ids.iter().zip(&root.source_pins){
   let d=self.a10_x_historical_descriptor(source_id)?;
   if pin["schema"]!="idea-a9x-active-source-pin-v1"||pin["id"]!=*source_id||pin["root_key"]!=d["root_key"]||pin["root_record_sha256"]!=d["root_record_sha256"]||pin["frame"]!=d["frame"]||pin["raw"]!=d["raw"]||pin["root_scene_digest"]!=d["historical_scene"]["scene_digest"]{
    return Err("A10 A9y historical source descriptor pin mismatch".into())
   }
   // Validate every exact historical source policy record key/hash against
   // the actual Book; current policy may have appended later revisions.
   let version=pin["activation_version"].as_u64().ok_or("A10 missing historical source activation version")?;
   let key=format!("a9x-event:{source_id}:activation:{version:08}");
   super::a10_work::historical(std::iter::once(key.clone()))?;
   let a=self.book.get(&key).ok_or("A10 missing historical source activation record")?;
   if pin["activation_key"]!=key||pin["activation_record_sha256"]!=sha(a)?||a.kind!="IdeaA9xEventFrameActivation"||a.value["version"]!=version||a.value["through_events"]!=pin["through_events"]||a.value["history_sha256"]!=pin["history_sha256"]||a.value["learning"]["alive"]!=pin["alive"]||a.value["operator_sha256"]!=pin["operator_sha256"]{
    return Err("A10 A9y historical source activation record mismatch".into())
   }
   let history=pin["history"].as_array().ok_or("A10 missing historical source compact history")?;
   if history.len()>256||pin["through_events"].as_u64()!=Some(history.len() as u64){return Err("A10 A9y source history pin denominator mismatch".into())}
   for (n,h) in history.iter().enumerate(){
    let key=format!("a9x-event:{source_id}:obs:{n:08}");super::a10_work::historical(std::iter::once(key.clone()))?;let r=self.book.get(&key).ok_or("A10 missing historical source measurement record")?;
    if h["record_key"]!=key||h["record_sha256"]!=sha(r)?||r.kind!="IdeaA9xEventFrameMeasurement"{return Err("A10 A9y source history record pin mismatch".into())}
   }
   frames.push(serde_json::from_value::<Vec<FrameToken>>(d["frame"].clone())?);
   source_descriptors.push(json!({"descriptor":d,"historical_activation_key":key,"historical_activation_record":a,"historical_history_pins":history}));
  }
  // Historical raw structure must also reproduce exactly from the actual
  // source candidate pins and historical operator IDs. This is a shape and
  // identity consistency check only, not current executable authority.
  let sources=source_frames(&root.source_ids,&root.source_pins,&root.operators)?;
  let structural=core::discover(&sources,&root.operators)?;
  let extension=core::extend(&structural.models,&root.binding.frame,&root.operators)?;
  if structural!=root.structural||extension!=root.extension{return Err("A10 A9y historical raw structure/extension replay mismatch".into())}
  let shapes=a10_y_lexical_superset(&frames,&root.binding.frame)?;
  let descriptor=json!({"schema":"idea-a10-a9y-historical-lexical-superset-v1","id":id,"root_key":rk,"root_record_sha256":sha(record)?,"raw":root.raw,"frame":root.binding.frame,
   "historical_binding_inventory":root.binding_inventory,"historical_scene":root.scene,"historical_source_descriptors":source_descriptors,
   "lexical_superset":shapes,"historical_raw_structure_replayed":true,"operator_values_used_for_exclusion":false,"current_semantic_authority_claimed":false});
  Ok((root,descriptor,shapes))
 }
 pub(super) fn a10_probe_y(&self,id:&str,question:&str,ledger:&str,world:&str,extent:Option<&Value>)->Res<Value>{
  let graph_records=match a10_y_pin_graph_records(&self.book,id)?{Some(v)=>v,None=>return Ok(a10_y_result("unresolved","work_cap_preflight_refusal",None,vec![],json!({"family":"a9y","id":id,"complete_authority_record_list_exceeds_receipt_cap":true})))};let ever_activated=graph_records.iter().any(|r|r["record"]["kind"]=="IdeaA9yFactorActivation");
  let mut authority=json!({"family":"a9y","id":id,"ever_activated":ever_activated,"root_and_child_records":graph_records,"current_historical_replay":false,"query_scene":null,"query_binding_inventory":null,"candidate_scopes":[],"program_inventory":null,"human_semantics_acquired":false,"world_commitment":false});
  let (_historical_root,descriptor,shapes)=match self.a10_y_descriptor(id){Ok(x)=>x,Err(e)=>{
   authority["descriptor_error"]=json!(e.to_string());return Ok(a10_y_result("unresolved","unverified_historical_descriptor",None,vec![],authority))
  }};
  authority["historical_descriptor"]=descriptor;
  if !ever_activated{
   let l=match self.a9y_load(id){Ok(l) if l.activations.is_empty()=>l,Ok(_)=>return Ok(a10_y_result("unresolved","activation_inventory_mismatch",None,vec![],authority)),Err(e)=>{
    authority["history_error"]=json!(e.to_string());return Ok(a10_y_result("unresolved","unverified_never_activated_inquiry",None,vec![],authority))
   }};
   authority["current_historical_replay"]=json!(true);authority["history_entry_count"]=json!(l.entries.len());authority["activation_count"]=json!(0);
   if let Err(e)=self.a9y_live(&l){authority["live_error"]=json!(e.to_string());return Ok(a10_y_result("unresolved","unverified_never_activated_inquiry",None,vec![],authority))}
   authority["current_semantic_authority"]=json!(false);return Ok(a10_y_result("excluded","verified_never_activated_inquiry",None,vec![],authority))
  }
  if extent.is_some_and(|e|e["kind"]=="interval"){
   authority["authenticated_extent"]=json!(extent);return Ok(a10_y_result("excluded","incompatible_extent_family",None,vec![],authority))
  }
  let scene=match self.a9x_scene(ledger,world){Ok(s)=>s,Err(e)=>{
   authority["query_scene_error"]=json!(e.to_string());return Ok(a10_y_result("unresolved","unresolved_query_scene",None,vec![],authority))
  }};
  authority["query_scene"]=serde_json::to_value(&scene)?;
  if let Some(e)=extent {
   if e["kind"]!="point_ticks"||e["ticks"]!=serde_json::to_value(&scene.manifest.times)?{
    authority["authenticated_extent"]=e.clone();return Ok(a10_y_result("unresolved","incompatible_explicit_extent",None,vec![],authority))
   }
  }
  let inv=match scene.grounded_aliases().and_then(|a|Ok(event::binding_inventory(question,&a)?)){
   Ok(i)=>i,Err(e)=>{authority["binding_error"]=json!(e.to_string());return Ok(a10_y_result("unresolved","unresolved_query_binding_inventory",None,vec![],authority))}
  };
  authority["query_binding_inventory"]=serde_json::to_value(&inv)?;
  if inv.bindings.len().checked_mul(shapes.len()).is_none_or(|n|n>4096){return Ok(a10_y_result("unresolved","candidate_product_cap_or_empty",None,vec![],authority))}
  let potential=inv.bindings.iter().enumerate().map(|(i,b)|(i,a10_y_possible_shapes(&shapes,&b.frame))).collect::<Vec<_>>();
  authority["lexical_superset_matches"]=json!(potential);
  let scopes=potential.iter().filter(|(_,indices)|!indices.is_empty()).map(|(i,_)|a10_y_scope(&scene,&inv.bindings[*i])).collect::<Vec<_>>();
  let scope=a10_y_common_scope(&scopes);authority["candidate_scopes"]=json!(scopes);
  if scopes.is_empty(){return Ok(a10_y_result("excluded","no_compatible_factor_scaffold",None,vec![],authority))}
  let l=match self.a9y_load(id){Ok(l)=>l,Err(e)=>{
   authority["history_error"]=json!(e.to_string());return Ok(a10_y_result("stale","potentially_applicable_unverified_history",scope,vec![],authority))
  }};
  authority["current_historical_replay"]=json!(true);authority["history_entry_count"]=json!(l.entries.len());authority["activation_count"]=json!(l.activations.len());
  let current_learning=learn(&l.root,&l.entries);
  authority["current_learning_disposition"]=json!(if current_learning.is_ok(){"consistent"}else if super::a10_work::snapshot().blocked{"work_cap_preflight_refusal"}else{"contradictory_or_no_surviving_program"});
  authority["contradictory_active_evidence"]=json!(current_learning.is_err()&&!super::a10_work::snapshot().blocked);
  let a=match self.a9y_active(&l){Ok(a)=>a,Err(e)=>{
   authority["active_error"]=json!(e.to_string());return Ok(a10_y_result("stale","potentially_applicable_stale_activation",scope,vec![],authority))
  }};
  let mut proofs=self.a9x_procedure_inventory_report()?;
  if let Some(m)=proofs.as_object_mut(){m.remove("independent_program_proofs_replayed_this_request");m.remove("exact_unchanged_record_generation_cache_used");}
  authority["program_inventory"]=proofs;authority["source_pins"]=serde_json::to_value(&l.root.source_pins)?;authority["operators"]=serde_json::to_value(&l.root.operators)?;
  authority["active_policy"]=serde_json::to_value(a)?;authority["active_policy_key"]=json!(activation_key(id,a.version));
  authority["source_root_sha256"]=json!(sha(&l.root)?);
  let models=a.learning.models();authority["model_inventory"]=serde_json::to_value(&models)?;
  if inv.bindings.len().checked_mul(models.len()).is_none_or(|x|x>4096)||models.is_empty(){return Ok(a10_y_result("unresolved","candidate_product_cap_or_empty",scope,vec![],authority))}
  let ambiguous=inv.hits.len()!=2||inv.bindings.len()!=1;
  let mut grounds=vec![];let mut rows=vec![];let mut matched_scopes=vec![];let mut predicted=0usize;let mut incomplete=false;let mut missing=false;
  for(i,b)in inv.bindings.iter().enumerate(){
   let interpretations=core::interpretation_inventory(&models,&b.frame)?;
   let any=interpretations.iter().any(|x|x.candidate.is_some());
   let w=scene.world_signature(&b.class_id,&b.place_id);
   let (sig,refusal)=match &w{Ok(w)=>(Some(w.clone()),None),Err(e)=>(None,Some(e.to_string()))};
   grounds.push(json!({"binding_index":i,"interpretations":interpretations,"world_signature":sig,"world_refusal":refusal,"any_compatible_model":any}));
   // A wholly nonmatching binding is an explicit rejected alternative in
   // authority, but not a possible proposition scope row. A binding with at
   // least one compatible model retains ALL model rows (including refusals).
   if !any{continue}
   let s=a10_y_scope(&scene,b);matched_scopes.push(s.clone());
   if w.is_err(){missing=true}
   if interpretations.iter().any(|x|x.candidate.is_none()){incomplete=true}
   for it in interpretations {
    let answer=if !ambiguous{if let(Some(p),Ok(w))=(&it.candidate,&w){predicted+=1;Some(event::predict(&l.root.operators,p,w)?)}else{None}}else{None};
    rows.push(json!({"identity":{"family":"a9y","root_id":id,"activation_version":a.version,"binding_index":i,"model_index":it.model_index,"model":models[it.model_index],"candidate":it.candidate},"answer":answer,"scope":s}));
   }
  }
  authority["groundings"]=json!(grounds);authority["candidate_scopes"]=json!(matched_scopes);authority["query_truth_evaluations"]=json!(predicted);
  let scope=a10_y_common_scope(&matched_scopes);
  if matched_scopes.is_empty(){return Ok(a10_y_result("excluded","no_compatible_factor_model",None,vec![],authority))}
  let (disposition,reason)=if ambiguous{("unresolved","ambiguous_alias_cover")}else if incomplete{("unresolved","incomplete_model_interpretation")}else if missing{("unresolved","incomplete_point_grounding")}else{("candidate","current_complete_candidate")};
  Ok(a10_y_result(disposition,reason,scope,rows,authority))
 }
}
