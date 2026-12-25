//! A9n bounded opaque Nat-program acquisition, no English numeral decoding.
//! Supplied count and comparison primitives; exact finite behavior discovery.
//! Caller-attested source measurements are not independently authenticated.
use super::{Book,Record,Res,Store,rec,sha};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const GRAMMAR:&str="a9n_nat_comparison_v1";
const MAX_N:usize=24;
const MAX_EVENTS:usize=96;
const MAX_GROUPS:usize=36;
fn hash(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn id_ok(s:&str)->bool{!s.is_empty()&&s.len()<=80&&s.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'-'|b'_'|b'.'))}
fn hash_ok(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn key(id:&str)->String{format!("nat-count:{id}")}
fn event_key(id:&str,i:usize)->String{format!("{}:measurement:{i:03}",key(id))}
fn policy_key(id:&str,d:&str)->String{format!("{}:policy:{d}",key(id))}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="snake_case")]
enum Op{Eq,Lt,Le,Gt,Ge}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum Ast{Constant{value:bool},Compare{op:Op,k:usize}}
impl Ast{
 fn size(&self)->usize{match self{Self::Constant{..}=>1,Self::Compare{..}=>3}}
 fn execute(&self,n:usize,m:usize)->Res<bool>{if n>m{return Err("outside declared Nat domain".into())}Ok(match self{Self::Constant{value}=>*value,Self::Compare{op,k}=>{if *k>m{return Err("constant outside declared Nat domain".into())}match op{Op::Eq=>n==*k,Op::Lt=>n<*k,Op::Le=>n<=*k,Op::Gt=>n>*k,Op::Ge=>n>=*k}}})}
 // Independent finite set-of-counts interpretation. No learned target AST
 // supplied to acquisition; this checks every candidate across the domain.
 fn independent(&self,m:usize)->Res<Vec<bool>>{
  let allowed:BTreeSet<_>=match self{Self::Constant{value:true}=>(0..=m).collect(),Self::Constant{value:false}=>BTreeSet::new(),Self::Compare{op,k}=>{
   if *k>m{return Err("constant out of domain".into())}
   match op{Op::Eq=>std::iter::once(*k).collect(),Op::Lt=>(0..*k).collect(),Op::Le=>(0..=*k).collect(),Op::Gt=>(*k+1..=m).collect(),Op::Ge=>(*k..=m).collect()}
  }};Ok((0..=m).map(|n|allowed.contains(&n)).collect())
 }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
struct Candidate{id:String,ast:Ast,behavior:Vec<bool>,equivalent_ast_count:usize}
#[derive(Clone,Debug,Serialize)]
struct Catalog{grammar:&'static str,max_count:usize,generated_asts:usize,candidates:Vec<Candidate>,all_ast_receipt_sha256:String,catalog_sha256:String}
fn catalog(m:usize)->Res<Catalog>{
 if !(1..=MAX_N).contains(&m){return Err("declared maximum must be 1..24".into())}
 let mut asts=vec![Ast::Constant{value:false},Ast::Constant{value:true}];for k in 0..=m{for op in [Op::Eq,Op::Lt,Op::Le,Op::Gt,Op::Ge]{asts.push(Ast::Compare{op,k})}}
 let mut groups=BTreeMap::<Vec<bool>,Vec<Ast>>::new();let mut receipts=vec![];
 for a in &asts{let direct=(0..=m).map(|n|a.execute(n,m)).collect::<Res<Vec<_>>>()?;let check=a.independent(m)?;if direct!=check{return Err("independent Nat program mismatch".into())}receipts.push((a.clone(),direct.clone()));groups.entry(direct).or_default().push(a.clone());}
 let mut candidates=vec![];
 for (behavior,mut a) in groups{a.sort_by_key(|x|(x.size(),serde_json::to_string(x).expect("serializable AST")));let ast=a[0].clone();let id=format!("natp-{}",sha(&(GRAMMAR,m,&ast,&behavior))?);candidates.push(Candidate{id,ast,behavior,equivalent_ast_count:a.len()});}
 candidates.sort_by(|a,b|a.id.cmp(&b.id));if candidates.iter().map(|x|x.equivalent_ast_count).sum::<usize>()!=asts.len(){return Err("incomplete behavior quotient".into())}
 let all_ast_receipt_sha256=sha(&receipts)?;let catalog_sha256=sha(&(GRAMMAR,m,asts.len(),&candidates,&all_ast_receipt_sha256))?;Ok(Catalog{grammar:GRAMMAR,max_count:m,generated_asts:asts.len(),candidates,all_ast_receipt_sha256,catalog_sha256})
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Start{opaque_symbol:String,max_count:usize,scope:String,declared_domain_receipt_sha256:String,persist_inquiry:bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Root{schema:String,id:String,opaque_symbol_sha256:String,max_count:usize,scope:String,declared_domain_receipt_sha256:String,catalog_sha256:String,all_ast_receipt_sha256:String}
impl Root{
 fn start(id:&str,s:Start)->Res<Self>{if !id_ok(id)||s.opaque_symbol.is_empty()||s.opaque_symbol.len()>128||s.scope!="whole_scene"||!hash_ok(&s.declared_domain_receipt_sha256)||!s.persist_inquiry{return Err("invalid exact opaque inquiry/domain or persistence permission".into())}let c=catalog(s.max_count)?;Ok(Self{schema:GRAMMAR.into(),id:id.into(),opaque_symbol_sha256:hash(&s.opaque_symbol),max_count:s.max_count,scope:s.scope,declared_domain_receipt_sha256:s.declared_domain_receipt_sha256,catalog_sha256:c.catalog_sha256,all_ast_receipt_sha256:c.all_ast_receipt_sha256})}
 fn check(&self,id:&str)->Res<Catalog>{let c=catalog(self.max_count)?;if self.schema!=GRAMMAR||self.id!=id||!id_ok(id)||self.scope!="whole_scene"||!hash_ok(&self.opaque_symbol_sha256)||!hash_ok(&self.declared_domain_receipt_sha256)||self.catalog_sha256!=c.catalog_sha256||self.all_ast_receipt_sha256!=c.all_ast_receipt_sha256{return Err("Nat inquiry root/domain mismatch".into())}Ok(c)}
 fn record(&self)->Res<Record>{Ok(rec("IdeaNatCountInquiry",json!({"root":self,"root_sha256":sha(self)?,"raw_symbol_persisted":false,"human_semantics_acquired":false,"world_commitment":false}),&[]))}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct World{scope:String,complete_ids:Vec<String>,members:Vec<String>,complete_membership:bool}
impl World{
 fn normalize(mut self,m:usize)->Res<Self>{if self.scope!="whole_scene"||!self.complete_membership||self.complete_ids.len()>m||self.members.len()>self.complete_ids.len(){return Err("incomplete or out-of-domain count scope".into())}for v in [&mut self.complete_ids,&mut self.members]{if v.iter().any(|id|!id_ok(id)){return Err("invalid member identity".into())}v.sort();if v.windows(2).any(|s|s[0]==s[1]){return Err("duplicate object identity".into())}}if self.members.iter().any(|id|self.complete_ids.binary_search(id).is_err()){return Err("membership outside complete world".into())}Ok(self)}
 fn count(&self)->usize{self.members.len()}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Source{source_id:String,source_kind:String,artifact_sha256:String,license_sha256:String,row_sha256:String,group_sha256:String,scene_sha256:String,projection_sha256:String,annotation_sha256:String,complete_world_attested:bool,interpretation_attested:bool}
impl Source{
 fn check(&self)->Res<()>{if !id_ok(&self.source_id)||!matches!(self.source_kind.as_str(),"authored_development_control"|"caller_attested_grounded_count_observation")||!self.complete_world_attested||!self.interpretation_attested||[&self.artifact_sha256,&self.license_sha256,&self.row_sha256,&self.group_sha256,&self.scene_sha256,&self.projection_sha256,&self.annotation_sha256].iter().any(|x|!hash_ok(x)){return Err("complete explicit source/projection attestation required".into())}Ok(())}
 fn standalone_ok(&self)->bool{
  use super::a9n_count_grounded::{NLVR_SOURCE,NLVR_ARTIFACT,NLVR_LICENSE};
  self.source_kind=="authored_development_control"&&self.source_id!=NLVR_SOURCE&&
   self.artifact_sha256!=NLVR_ARTIFACT&&self.license_sha256!=NLVR_LICENSE
 }
 fn group(&self)->(&str,&str){(&self.artifact_sha256,&self.group_sha256)}
 fn same_row(&self,o:&Self)->bool{self.source_id==o.source_id&&self.source_kind==o.source_kind&&self.artifact_sha256==o.artifact_sha256&&self.license_sha256==o.license_sha256&&self.row_sha256==o.row_sha256&&self.group_sha256==o.group_sha256&&self.scene_sha256==o.scene_sha256&&self.projection_sha256==o.projection_sha256}
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Feedback{measurement_id:String,world:World,truth:Option<bool>,source:Source,#[serde(default)] supersedes_measurement_id:Option<String>,persist_measurement:bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Observation{schema:String,ordinal:usize,measurement_id:String,root_sha256:String,previous_history_sha256:String,world:World,count:usize,truth:Option<bool>,source:Source,supersedes_measurement_id:Option<String>,supersedes_ordinal:Option<usize>}
impl Observation{
 fn record(&self,id:&str)->Res<Record>{let root=key(id);let previous=(self.ordinal>0).then(||event_key(id,self.ordinal-1));let supersedes=self.supersedes_ordinal.map(|n|event_key(id,n));let mut l=vec![("NAT_COUNT_INQUIRY",root.as_str())];if let Some(p)=previous.as_ref(){l.push(("PREVIOUS_NAT_COUNT_MEASUREMENT",p.as_str()));}if let Some(p)=supersedes.as_ref(){l.push(("SUPERSEDES_NAT_COUNT_MEASUREMENT",p.as_str()));}Ok(rec("IdeaNatCountMeasurement",json!({"observation":self,"observation_sha256":sha(self)?,"source_identity_independently_verified":false,"judgment_truth_verified":false,"world_commitment":false}),&l))}
}
fn active(entries:&[Observation])->Vec<&Observation>{let superseded=entries.iter().filter_map(|x|x.supersedes_measurement_id.as_deref()).collect::<BTreeSet<_>>();entries.iter().filter(|x|!superseded.contains(x.measurement_id.as_str())).collect()}
fn validate_measurement(root:&Root,prior:&[Observation],e:&Observation)->Res<()>{
 if e.schema!=GRAMMAR||e.ordinal!=prior.len()||e.root_sha256!=sha(root)?||e.previous_history_sha256!=sha(&prior)?||e.world.clone().normalize(root.max_count)?!=e.world||e.count!=e.world.count()||!id_ok(&e.measurement_id)||prior.iter().any(|p|p.measurement_id==e.measurement_id)||prior.len()>=MAX_EVENTS{return Err("Nat measurement chain/identity/world mismatch".into())}e.source.check()?;
 if let Some(old)=&e.supersedes_measurement_id{
  let record=active(prior).into_iter().find(|x|&x.measurement_id==old).ok_or("correction must supersede latest active measurement")?;
  if record.world!=e.world||!record.source.same_row(&e.source)||e.supersedes_ordinal!=Some(record.ordinal){return Err("correction changed complete world/source row or group".into())}
 }else{
  if e.supersedes_ordinal.is_some(){return Err("orphan correction ordinal".into())}
  let groups=prior.iter().map(|x|x.source.group()).collect::<BTreeSet<_>>();if groups.len()>=MAX_GROUPS||groups.contains(&e.source.group())||prior.iter().any(|p|p.source.artifact_sha256==e.source.artifact_sha256&&p.source.row_sha256==e.source.row_sha256){return Err("source row/group already measured or fixed group budget exhausted".into())}
 }Ok(())
}
struct Version<'a>{remaining:Vec<&'a Candidate>,conflicts:Vec<usize>,known_groups:usize,known_true:bool,known_false:bool,known_zero:bool,unknown:usize}
fn version<'a>(c:&'a Catalog,entries:&[Observation])->Version<'a>{
 let a=active(entries);let mut labels=BTreeMap::<usize,BTreeSet<bool>>::new();let mut groups=BTreeSet::new();let mut unknown=0;
 for x in a{if let Some(t)=x.truth{labels.entry(x.count).or_default().insert(t);groups.insert(x.source.group());}else{unknown+=1}}
 let conflicts=labels.iter().filter(|(_,l)|l.len()>1).map(|(n,_)|*n).collect();let remaining=c.candidates.iter().filter(|h|labels.iter().all(|(n,l)|l.iter().all(|t|h.behavior[*n]==*t))).collect();
 Version{remaining,conflicts,known_groups:groups.len(),known_true:labels.values().any(|x|x.contains(&true)),known_false:labels.values().any(|x|x.contains(&false)),known_zero:labels.contains_key(&0),unknown}
}
fn ready(v:&Version)->bool{v.remaining.len()==1&&v.conflicts.is_empty()&&v.known_groups>=3&&v.known_true&&v.known_false&&v.known_zero}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Policy{schema:String,root_sha256:String,history_sha256:String,catalog_sha256:String,candidate:Candidate,measurement_count:usize,known_groups:usize,known_true:bool,known_false:bool,known_zero:bool}
fn policy(root:&Root,c:&Catalog,entries:&[Observation])->Res<Option<Policy>>{let v=version(c,entries);if !ready(&v){return Ok(None)}Ok(Some(Policy{schema:GRAMMAR.into(),root_sha256:sha(root)?,history_sha256:sha(&entries)?,catalog_sha256:c.catalog_sha256.clone(),candidate:v.remaining[0].clone(),measurement_count:entries.len(),known_groups:v.known_groups,known_true:v.known_true,known_false:v.known_false,known_zero:v.known_zero}))}
impl Policy{fn record(&self,id:&str)->Res<Record>{let root=key(id);let tip=event_key(id,self.measurement_count.checked_sub(1).ok_or("empty Nat policy")?);Ok(rec("IdeaNatCountPolicy",json!({"policy":self,"policy_sha256":sha(self)?,"finite_domain_only":true,"human_semantics_acquired":false,"world_commitment":false}),&[("NAT_COUNT_INQUIRY",&root),("NAT_COUNT_HISTORY_TIP",&tip)]))}}
struct State{root:Root,catalog:Catalog,entries:Vec<Observation>,current:Option<Policy>}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Available{available_counts:Vec<usize>}
/// Prepare the exact existing root record without appending; the grounded
/// bridge links it atomically with its separate immutable source binding.
pub(super) fn nat_count_prepare_start(id:&str,spec:Value)->Res<(String,Record)>{
 let root=Root::start(id,serde_json::from_value(spec)?)?;Ok((key(id),root.record()?))
}
impl Store{
 pub fn nat_count_catalog(&self,max_count:usize)->Res<Value>{let c=catalog(max_count)?;Ok(json!({"schema":GRAMMAR,"catalog":c,"finite_domain_only":true,"human_semantics_acquired":false}))}
 pub fn nat_count_start(&mut self,id:&str,spec:Value)->Res<Value>{
  if self.book.contains_key(&super::a9n_count_grounded::grounded_key(id)){return Err("grounded inquiry requires linked API".into())}
  if id.starts_with("natg-")||spec["declared_domain_receipt_sha256"]==super::a9n_count_grounded::NLVR_DOMAIN{
   return Err("human source/domain requires linked sealed-bank inquiry".into())
  }
  let (k,r)=nat_count_prepare_start(id,spec)?;self.append(Book::from([(k,r)]))?;self.nat_count_status(id)}
 fn nat_count_load(&self,id:&str)->Res<State>{
  if !id_ok(id){return Err("invalid Nat inquiry ID".into())}let root_record=self.book.get(&key(id)).ok_or("unknown Nat inquiry")?;let root:Root=serde_json::from_value(root_record.value["root"].clone())?;let c=root.check(id)?;if *root_record!=root.record()?{return Err("stored Nat root mismatch".into())}
  let is_grounded=self.book.contains_key(&super::a9n_count_grounded::grounded_key(id));
  if !is_grounded&&(id.starts_with("natg-")||root.declared_domain_receipt_sha256==super::a9n_count_grounded::NLVR_DOMAIN){
   return Err("standalone Nat root cannot claim human grounded domain".into())
  }
  let mut entries=vec![];let prefix=format!("{}:measurement:",key(id));for (k,r) in self.book.iter().filter(|(k,_)|k.starts_with(&prefix)){let e:Observation=serde_json::from_value(r.value["observation"].clone())?;validate_measurement(&root,&entries,&e)?;if !is_grounded&&!e.source.standalone_ok(){
   return Err("standalone Nat measurement cannot claim human source or reserved pins".into())
  }if *k!=event_key(id,e.ordinal)||*r!=e.record(id)?{return Err("stored Nat measurement mismatch".into())}entries.push(e);}
  // Grounded roots must replay exactly one immutable provenance link for
  // every core observation; a direct or orphan measurement cannot activate.
  if self.book.contains_key(&super::a9n_count_grounded::grounded_key(id)){super::a9n_count_grounded::replay_grounded_link_records(self,id)?;}
  let current_hash=sha(&entries)?;let prefix=format!("{}:policy:",key(id));let mut current=None;for(k,r)in self.book.iter().filter(|(k,_)|k.starts_with(&prefix)){
   let p:Policy=serde_json::from_value(r.value["policy"].clone())?;let mut found=false;for n in 0..=entries.len(){if sha(&&entries[..n])?==p.history_sha256{if policy(&root,&c,&entries[..n])?.as_ref()!=Some(&p){return Err("historical Nat policy replay mismatch".into())}found=true;break}}
   if !found||*k!=policy_key(id,&p.history_sha256)||*r!=p.record(id)?{return Err("stored Nat policy mismatch".into())}if p.history_sha256==current_hash{current=Some(p)}
  }Ok(State{root,catalog:c,entries,current})
 }
 pub fn nat_count_status(&self,id:&str)->Res<Value>{let s=self.nat_count_load(id)?;let v=version(&s.catalog,&s.entries);let status=if !v.conflicts.is_empty(){"conflicting_observations"}else if v.remaining.is_empty(){"no_compatible_program"}else if s.current.is_some(){"active_finite_count_program"}else if ready(&v){"ready_for_activation"}else{"underdetermined_or_insufficient_evidence"};Ok(json!({"schema":GRAMMAR,"id":id,"status":status,"root":s.root,"history_sha256":sha(&s.entries)?,"measurement_count":s.entries.len(),"active_known_groups":v.known_groups,"known_true":v.known_true,"known_false":v.known_false,"known_zero":v.known_zero,"active_unknown_measurements":v.unknown,"conflicting_counts":v.conflicts,"remaining_candidates":v.remaining,"remaining_count":v.remaining.len(),"active_policy":s.current,"independent_replay":true,"source_identity_independently_verified":false,"human_binding_confirmation_required":true,"human_semantics_acquired":false,"world_commitment":false}))}
 /// Read-only acquisition feasibility input. Replay actual immutable state
 /// through the existing catalog/history validator, and expose only surviving
 /// finite behavior classes, support gates and consumed group digests. No
 /// raw observations, annotation labels, source rows, scenes or policy writes.
 pub(super) fn nat_count_feasibility_snapshot(&self,id:&str)->Res<Value>{
  let s=self.nat_count_load(id)?;let v=version(&s.catalog,&s.entries);
  let used=s.entries.iter().map(|x|x.source.group()).collect::<BTreeSet<_>>();
  Ok(json!({"schema":GRAMMAR,"id":id,"root_sha256":sha(&s.root)?,"history_sha256":sha(&s.entries)?,"max_count":s.root.max_count,"scope":s.root.scope,"declared_domain_receipt_sha256":s.root.declared_domain_receipt_sha256,"catalog_sha256":s.catalog.catalog_sha256,"all_ast_receipt_sha256":s.catalog.all_ast_receipt_sha256,"catalog_behavior_count":s.catalog.candidates.len(),"grounded":self.book.contains_key(&super::a9n_count_grounded::grounded_key(id)),"consumed_groups":used.iter().map(|(artifact,group)|json!({"artifact_sha256":artifact,"group_sha256":group})).collect::<Vec<_>>(),"remaining_group_budget":MAX_GROUPS.saturating_sub(used.len()),"remaining_event_budget":MAX_EVENTS.saturating_sub(s.entries.len()),"measurement_count":s.entries.len(),"active_known_groups":v.known_groups,"known_true":v.known_true,"known_false":v.known_false,"known_zero":v.known_zero,"active_unknown_measurements":v.unknown,"conflicting_counts":v.conflicts,"remaining_candidates":v.remaining,"active_policy_present":s.current.is_some(),"mathematical_policy_readiness":ready(&v),"human_binding_confirmation_required":true,"independent_replay":true,"world_commitment":false}))
 }
 pub fn nat_count_next(&self,id:&str,request:Value)->Res<Value>{let a:Available=serde_json::from_value(request)?;let s=self.nat_count_load(id)?;let v=version(&s.catalog,&s.entries);let xs=a.available_counts.into_iter().collect::<BTreeSet<_>>();if xs.iter().any(|n|*n>s.root.max_count){return Err("available count outside declared domain".into())}
  let mut choices=vec![];if v.conflicts.is_empty(){for n in xs{let t=v.remaining.iter().filter(|h|h.behavior[n]).count();let f=v.remaining.len()-t;choices.push((t.min(f),n,t,f));}}choices.sort_by_key(|x|(std::cmp::Reverse(x.0),x.1));let selection=if let Some(x)=choices.first().filter(|x|x.0>0){Some(json!({"count":x.1,"worst_case_elimination":x.0,"true_hypotheses":x.2,"false_hypotheses":x.3,"selection_id":format!("nat-exp-{}",sha(&(id,&s.catalog.catalog_sha256,sha(&s.entries)?,x))?)}))}else{None};
  Ok(json!({"schema":GRAMMAR,"status":if selection.is_some(){"distinguishing_count_available"}else if ready(&v){"ready_for_activation"}else{"abstain_no_informative_available_count"},"id":id,"history_sha256":sha(&s.entries)?,"catalog_sha256":s.catalog.catalog_sha256,"selection":selection,"required_zero_witness":!v.known_zero,"required_known_groups":3usize.saturating_sub(v.known_groups),"label_seen_by_selector":false,"human_semantics_acquired":false}))
 }
 /// Prepare and validate the same exact observation record used by the
 /// generic APIs. Grounded bridge appends this record and its provenance
 /// link in one immutable committed batch; no partial core observation.
 pub(super) fn nat_count_prepare_measurement(&self,id:&str,request:Value,correction:bool)->Res<(String,Record)>{
  if request.get("truth").is_none(){return Err("explicit true/false/null measurement required".into())}let f:Feedback=serde_json::from_value(request)?;if !f.persist_measurement||f.supersedes_measurement_id.is_some()!=correction{return Err("wrong measurement/correction mode or missing persistence permission".into())}let s=self.nat_count_load(id)?;if !self.book.contains_key(&super::a9n_count_grounded::grounded_key(id))&&!f.source.standalone_ok(){
   return Err("standalone Nat measurement requires authored source, excluding reserved human source pins".into())
  }let w=f.world.normalize(s.root.max_count)?;let supersedes_ordinal=f.supersedes_measurement_id.as_ref().and_then(|id|s.entries.iter().find(|p|&p.measurement_id==id).map(|p|p.ordinal));let e=Observation{schema:GRAMMAR.into(),ordinal:s.entries.len(),measurement_id:f.measurement_id,root_sha256:sha(&s.root)?,previous_history_sha256:sha(&s.entries)?,count:w.count(),world:w,truth:f.truth,source:f.source,supersedes_measurement_id:f.supersedes_measurement_id,supersedes_ordinal};validate_measurement(&s.root,&s.entries,&e)?;Ok((event_key(id,e.ordinal),e.record(id)?))
 }
 fn nat_count_commit(&mut self,id:&str,request:Value,correction:bool)->Res<Value>{
  if self.book.contains_key(&super::a9n_count_grounded::grounded_key(id)){return Err("grounded measurements require atomically linked verified projection and annotation; direct generic feedback refused".into())}
  let(k,r)=self.nat_count_prepare_measurement(id,request,correction)?;self.append(Book::from([(k,r)]))?;self.nat_count_status(id)
 }
 pub fn nat_count_observe(&mut self,id:&str,request:Value)->Res<Value>{self.nat_count_commit(id,request,false)}
 pub fn nat_count_challenge(&mut self,id:&str,request:Value)->Res<Value>{self.nat_count_commit(id,request,true)}
 pub fn nat_count_activate(&mut self,id:&str)->Res<Value>{let s=self.nat_count_load(id)?;let p=policy(&s.root,&s.catalog,&s.entries)?.ok_or("unique full-domain behavior, both labels, zero witness and three groups required")?;self.append(Book::from([(policy_key(id,&p.history_sha256),p.record(id)?)]))?;self.nat_count_status(id)}
 pub fn nat_count_apply(&self,id:&str,world:Value)->Res<Value>{let s=self.nat_count_load(id)?;let request_sha256=sha(&world)?;let w:World=serde_json::from_value(world)?;let history=sha(&s.entries)?;let base=json!({"schema":GRAMMAR,"id":id,"root_sha256":sha(&s.root)?,"history_sha256":history,"catalog_sha256":s.catalog.catalog_sha256,"request_world_sha256":request_sha256,"raw_source_verified":false,"human_semantics_acquired":false,"world_commitment":false,"answer":null});let mut out=base;
  if self.book.contains_key(&super::a9n_count_grounded::grounded_key(id)){out["human_binding_confirmation_required"]=json!(true);}
  if w.complete_ids.len()>s.root.max_count||w.members.len()>s.root.max_count{out["status"]=json!("abstain_outside_declared_count_domain");return Ok(out)}
  let Ok(w)=w.normalize(s.root.max_count)else{out["status"]=json!("abstain_incomplete_or_invalid_membership");return Ok(out)};
  let Some(p)=s.current else{out["status"]=json!("abstain_no_current_policy");return Ok(out)};let n=w.count();let a=p.candidate.ast.execute(n,s.root.max_count)?;let independent=p.candidate.ast.independent(s.root.max_count)?;if independent!=p.candidate.behavior||a!=independent[n]{return Err("independent Nat AST/behavior mismatch".into())}
  out["status"]=json!("conditional_finite_count_prediction");out["answer"]=json!(a);out["count"]=json!(n);out["world_sha256"]=json!(sha(&w)?);out["policy_sha256"]=json!(sha(&p)?);out["program"]=json!(p.candidate);out["verified_full_count_domain"]=json!([0,s.root.max_count]);Ok(out)
 }
 pub fn nat_count_verify(&self,id:&str,world:Value,receipt:Value)->Res<Value>{let exact=self.nat_count_apply(id,world)?;if exact!=receipt{return Err("current exact finite count receipt mismatch".into())}let applied=exact["status"]=="conditional_finite_count_prediction";Ok(json!({"status":if applied{"verified_exact_current_finite_count_receipt"}else{"verified_exact_current_finite_count_refusal"},"independent_table_ast_replay":applied,"refusal_is_not_false":!applied,"human_semantics_acquired":false,"world_commitment":false}))}
}

#[cfg(test)]
mod tests{
 use super::*;
 use std::{fs,path::PathBuf,time::{SystemTime,UNIX_EPOCH}};
 fn spec(symbol:&str)->Value{json!({"opaque_symbol":symbol,"max_count":12,"scope":"whole_scene","declared_domain_receipt_sha256":hash("authored-domain-0-12"),"persist_inquiry":true})}
 fn w(n:usize,total:usize)->Value{let ids=(0..total).map(|i|format!("object-{i:02}")).collect::<Vec<_>>();json!({"scope":"whole_scene","complete_ids":ids,"members":ids.iter().take(n).collect::<Vec<_>>(),"complete_membership":true})}
 fn fb(id:&str,group:&str,n:usize,truth:Option<bool>)->Value{json!({"measurement_id":id,"world":w(n,12),"truth":truth,"source":{"source_id":"authored-nat-source","source_kind":"authored_development_control","artifact_sha256":hash("authored-nat-source-artifact"),"license_sha256":hash("authored-source-license"),"row_sha256":hash(group),"group_sha256":hash(group),"scene_sha256":hash(&format!("scene-{group}")),"projection_sha256":hash(&format!("project-{group}")),"annotation_sha256":hash(&format!("{truth:?}")),"complete_world_attested":true,"interpretation_attested":true},"persist_measurement":true})}
 struct Temp(PathBuf);impl Temp{fn new()->Self{let p=std::env::temp_dir().join(format!("idea-a9n-nat-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&p).unwrap();Self(p)}}impl Drop for Temp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
 #[test]
 fn complete_catalog_and_opaque_invariance(){for max in 1..=24{let c=catalog(max).unwrap();assert_eq!(c.generated_asts,2+5*(max+1));assert_eq!(c.candidates.len(),3*max+1);for h in c.candidates{assert_eq!(h.behavior,h.ast.independent(max).unwrap());for n in 0..=max{assert_eq!(h.behavior[n],h.ast.execute(n,max).unwrap());}}}let a=Root::start("same",serde_json::from_value(spec("opaque-zeta")).unwrap()).unwrap();let b=Root::start("same",serde_json::from_value(spec("opaque-77")).unwrap()).unwrap();assert_ne!(a.opaque_symbol_sha256,b.opaque_symbol_sha256);assert_eq!(a.catalog_sha256,b.catalog_sha256);assert!(catalog(25).is_err());}
 #[test]
 fn actual_store_acquisition_correction_and_cold_replay(){let t=Temp::new();let path=t.0.join("nat.grafeo");let receipt;let corrected;{
  let mut s=Store::open(&path).unwrap();let a=s.nat_count_start("lab",spec("opaque-zeta")).unwrap();assert_eq!(a["remaining_count"],37);let n=s.nat_count_next("lab",json!({"available_counts":[12,5,0,1]})).unwrap();assert_eq!(n,s.nat_count_next("lab",json!({"available_counts":[0,1,5,12,5]})).unwrap());assert!(n["selection"]["worst_case_elimination"].as_u64().unwrap()>0);
  s.nat_count_observe("lab",fb("unknown","unknown-group",3,None)).unwrap();assert_eq!(s.nat_count_status("lab").unwrap()["remaining_count"],37);assert!(s.nat_count_activate("lab").is_err());
  for (id,g,n,label) in [("m0","g0",0,false),("m5","g5",5,true),("m4","g4",4,false),("m6","g6",6,false)]{s.nat_count_observe("lab",fb(id,g,n,Some(label))).unwrap();}
  let st=s.nat_count_status("lab").unwrap();assert_eq!(st["remaining_count"],1);assert_eq!(st["status"],"ready_for_activation");assert_eq!(st["active_known_groups"],4);assert_eq!(st["human_binding_confirmation_required"],true);
  let mut dup=fb("duplicate","g5",5,Some(true));dup["source"]["source_id"]=json!("laundered-source-id");assert!(s.nat_count_observe("lab",dup).is_err());
  s.nat_count_activate("lab").unwrap();receipt=s.nat_count_apply("lab",w(5,12)).unwrap();assert_eq!(receipt["answer"],true);assert_eq!(receipt["count"],5);assert!(s.nat_count_verify("lab",w(5,12),receipt.clone()).is_ok());for k in 0..=12{assert_eq!(s.nat_count_apply("lab",w(k,12)).unwrap()["answer"],k==5);}
  let refusal=s.nat_count_apply("lab",w(5,13)).unwrap();assert_eq!(refusal["status"],"abstain_outside_declared_count_domain");assert!(s.nat_count_verify("lab",w(5,14),refusal.clone()).is_err());assert_eq!(s.nat_count_verify("lab",w(5,13),refusal).unwrap()["status"],"verified_exact_current_finite_count_refusal");let mut bad=w(5,12);bad["members"]=json!(["unobserved"]);assert_eq!(s.nat_count_apply("lab",bad).unwrap()["status"],"abstain_incomplete_or_invalid_membership");
  s.nat_count_observe("lab",fb("conflict","conflict-group",5,Some(false))).unwrap();assert_eq!(s.nat_count_status("lab").unwrap()["status"],"conflicting_observations");assert!(s.nat_count_verify("lab",w(5,12),receipt.clone()).is_err());assert!(s.nat_count_activate("lab").is_err());
  let mut c=fb("correction","conflict-group",5,Some(true));c["supersedes_measurement_id"]=json!("conflict");s.nat_count_challenge("lab",c.clone()).unwrap();assert!(s.nat_count_challenge("lab",c).is_err());assert_eq!(s.nat_count_apply("lab",w(5,12)).unwrap()["status"],"abstain_no_current_policy");s.nat_count_activate("lab").unwrap();corrected=s.nat_count_apply("lab",w(5,12)).unwrap();assert_ne!(receipt["policy_sha256"],corrected["policy_sha256"]);
  }
  let before=fs::read(&path).unwrap();{let s=Store::open(&path).unwrap();assert_eq!(s.nat_count_apply("lab",w(5,12)).unwrap(),corrected);assert!(s.nat_count_verify("lab",w(5,12),receipt).is_err());assert!(s.nat_count_verify("lab",w(5,12),corrected).is_ok());}assert_eq!(fs::read(&path).unwrap(),before);
 }
 #[test]
 fn standalone_reserved_source_and_cold_forgery_refused(){
  use super::super::a9n_count_grounded::{HUMAN,NLVR_SOURCE,NLVR_ARTIFACT,NLVR_LICENSE,NLVR_DOMAIN};
  let t=Temp::new();let path=t.0.join("nat.grafeo");let mut s=Store::open(&path).unwrap();
  let mut domain=spec("opaque-authored-control");domain["declared_domain_receipt_sha256"]=json!(NLVR_DOMAIN);
  assert!(s.nat_count_start("standalone-domain-forged",domain).is_err());
  assert!(s.nat_count_start("natg-forged",spec("opaque-authored-control")).is_err());
  s.nat_count_start("standalone-control",spec("opaque-authored-control")).unwrap();
  let before=s.book.clone();let mut human=fb("synthetic-human-metadata","synthetic-human-group",2,None);
  human["source"]["source_kind"]=json!(HUMAN);
  assert!(s.nat_count_observe("standalone-control",human.clone()).is_err());
  for (field,pin) in [("source_id",NLVR_SOURCE),("artifact_sha256",NLVR_ARTIFACT),("license_sha256",NLVR_LICENSE)]{
   let mut x=fb("synthetic-pin-metadata","synthetic-pin-group",2,None);x["source"][field]=json!(pin);
   assert!(s.nat_count_observe("standalone-control",x).is_err());
  }
  assert_eq!(s.book,before);
  // Construct an exact internally shaped legacy record to test cold
  // rejection of a persisted bypass, not only the public write endpoint.
  let state=s.nat_count_load("standalone-control").unwrap();let f:Feedback=serde_json::from_value(human).unwrap();
  let world=f.world.normalize(state.root.max_count).unwrap();
  let e=Observation{schema:GRAMMAR.into(),ordinal:0,measurement_id:f.measurement_id,root_sha256:sha(&state.root).unwrap(),
   previous_history_sha256:sha(&state.entries).unwrap(),count:world.count(),world,truth:f.truth,source:f.source,
   supersedes_measurement_id:None,supersedes_ordinal:None};
  let id="standalone-control";
  s.append(Book::from([(event_key(id,0),e.record(id).unwrap())])).unwrap();
  assert!(s.nat_count_status(id).is_err());s.close().unwrap();
  let x=Store::open(&path).unwrap();assert!(x.nat_count_status(id).is_err());x.close().unwrap();
 }
 #[test]
 fn constant_or_missing_zero_cannot_activate(){let c=catalog(4).unwrap();let r=Root::start("lab",serde_json::from_value(spec("opaque-77")).unwrap()).unwrap();assert!(!ready(&version(&c,&[])));assert!(r.check("other").is_err());let mut bad=w(3,5);bad["complete_ids"]=json!(["a","a"]);assert!(serde_json::from_value::<World>(bad).unwrap().normalize(12).is_err());let mut request=fb("m","g",2,None);request["target"]=json!(2);assert!(serde_json::from_value::<Feedback>(request).is_err());}
}
