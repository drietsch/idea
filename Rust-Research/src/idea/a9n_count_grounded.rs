//! A9n provenance-linked passive measurement. The actual label-blind syntax
//! and scene verifier runs before an external attested truth constrains the
//! existing opaque Nat catalog. Both records commit in one immutable batch.
//! No raw sentence, scene objects, row/group IDs or duplicate truth persist
//! in the bridge records. External custodian digests are NOT authentication.
use super::{Book,Record,Res,Store,rec,sha};
use super::a9n_count_acquire::nat_count_prepare_start;
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::BTreeSet;

const ROOT_SCHEMA:&str="idea-a9n-grounded-count-inquiry-v1";
const LINK_SCHEMA:&str="idea-a9n-grounded-count-measurement-v1";
const ATTEST:&str="caller_attested_grounded_count_annotation_v1";
const CONTRACT:&str="nlvr_literal_shape_color_v1";
pub(super) const HUMAN:&str="caller_attested_grounded_count_observation";
const AUTHORED:&str="authored_development_control";
pub(super) const NLVR_SOURCE:&str="cornell-nlvr-v1-train";
pub(super) const NLVR_ARTIFACT:&str="4232e234aa1a9765206c578e60b370230d9ec07517a2b0d8973acc0176c399e2";
pub(super) const NLVR_LICENSE:&str="2cf54308df8230bd3e9f61c479416445c4775f26dd751906a29f0de170a95adf";
pub(super) const NLVR_DOMAIN:&str="5ef1ef9c29fa1e92ca796f4bfe418d98d7b69b7debb237992ff5768b4da7e7df";
const NLVR_AUDIT:&str="06fcc932faa46b859cf55d1ae273b6fbf162cd17f0ce6f3d2478fac2a0e5cc1d";
fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn hash_ok(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn id_ok(s:&str)->bool{!s.is_empty()&&s.len()<=80&&s.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'-'|b'_'|b'.'))}
fn raw_id_ok(s:&str)->bool{!s.is_empty()&&s.len()<=512&&!s.chars().any(|c|c.is_control())}
fn prefixed_hash(s:&str,prefix:&str)->bool{s.strip_prefix(prefix).is_some_and(hash_ok)}
fn str_field<'a>(v:&'a Value,k:&str)->Res<&'a str>{v[k].as_str().ok_or_else(||format!("missing grounded field {k}").into())}
fn hash_field(v:&Value,k:&str)->Res<String>{let s=str_field(v,k)?;if !hash_ok(s){return Err(format!("invalid grounded digest {k}").into())}Ok(s.into())}
fn usize_field(v:&Value,k:&str)->Res<usize>{Ok(v[k].as_u64().ok_or_else(||format!("missing grounded integer {k}"))?.try_into()?)}
fn core_key(id:&str)->String{format!("nat-count:{id}")}
fn core_event_key(id:&str,n:usize)->String{format!("nat-count:{id}:measurement:{n:03}")}
pub(super) fn grounded_key(id:&str)->String{format!("nat-count-grounded:{id}")}
fn link_key(id:&str,n:usize)->String{format!("{}:measurement:{n:03}",grounded_key(id))}
fn source_kind_ok(source_id:&str,kind:&str,artifact:&str,license:&str,domain:&str)->bool{
 if !id_ok(source_id)||![artifact,license,domain].into_iter().all(hash_ok){return false}
 match kind{
  HUMAN=>source_id==NLVR_SOURCE&&artifact==NLVR_ARTIFACT&&license==NLVR_LICENSE&&domain==NLVR_DOMAIN,
  AUTHORED=>source_id!=NLVR_SOURCE&&artifact!=NLVR_ARTIFACT&&license!=NLVR_LICENSE&&domain!=NLVR_DOMAIN,
  _=>false
 }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Lineage{
 source_id:String,source_kind:String,artifact_sha256:String,license_sha256:String,
 row_sha256:String,group_sha256:String,scene_sha256:String,sentence_sha256:String,
 projection_sha256:String,syntax_projection_sha256:String,candidate_id:String,construction_id:String,
 source_custodian_receipt_sha256:String,source_domain_receipt_sha256:String,
 source_lineage_sha256:String,projection_request_sha256:String,projection_receipt_id:String,
}
impl Lineage{
 fn valid(&self)->bool{
  source_kind_ok(&self.source_id,&self.source_kind,&self.artifact_sha256,&self.license_sha256,&self.source_domain_receipt_sha256)&&
  [&self.row_sha256,&self.group_sha256,&self.scene_sha256,&self.sentence_sha256,&self.projection_sha256,
   &self.syntax_projection_sha256,&self.source_custodian_receipt_sha256,&self.source_lineage_sha256,&self.projection_request_sha256].into_iter().all(|s|hash_ok(s))&&
  prefixed_hash(&self.candidate_id,"natc-")&&prefixed_hash(&self.construction_id,"natc-scope-")&&prefixed_hash(&self.projection_receipt_id,"natcs-")
 }
}
#[derive(Clone,Debug)]
struct Verified{
 lineage:Lineage,construction_symbol_sha256:String,opaque_symbol_sha256:String,
 supplied_domain_sha256:String,max_count:usize,world:Value,count:usize,
}
fn verify_projection(store:&Store,request:&Value,claim:&Value,row_id:&str,group_id:&str,domain:&str)->Res<Verified>{
 if !raw_id_ok(row_id)||!raw_id_ok(group_id)||!hash_ok(domain){return Err("invalid transient row/group identifier or source-domain digest".into())}
 // Actual strict label-blind verifier: replay live syntax proposal and full
 // indexed membership. No caller-supplied count or target formula admitted.
 let v=store.nat_count_scene_verify(request.clone(),claim.clone())?;
 if v["status"]!="verified_exact_conditional_count_projection"||v["independent_membership_replay"]!=true||
    v["receipt_id"]!=claim["receipt_id"]||v["request_sha256"]!=claim["request_sha256"]||v["measurement_written"]!=false||
    claim["status"]!="conditional_complete_count_world_verified"||claim["independent_membership_replay"]!=true||
    claim["label_seen"]!=false||claim["target_program_selected"]!=false||claim["numeral_interpreted"]!=false||
    claim["human_semantics_acquired"]!=false||claim["world_commitment"]!=false||claim["measurement_written"]!=false{
  return Err("only exact verified label-blind conditional projection can be measured".into())
 }
 let s=&request["source"];let dom=&claim["domain_receipt"]["domain"];
 let supplied_domain_sha256=hash_field(&claim["domain_receipt"],"domain_sha256")?;
 if sha(dom)?!=supplied_domain_sha256||dom["scope"]!="whole_scene"||dom["membership_contract"]!=CONTRACT||
    dom["boxes"]!=3||dom["max_objects_per_box"]!=8||dom["max_complete_objects"]!=24||
    dom["all_or_future_source_maximum_established"]!=false||
    dom["historical_train_label_blind_metadata"]["metadata_summary_sha256"]!=NLVR_DOMAIN||
    dom["historical_train_label_blind_metadata"]["independent_audit_sha256"]!=NLVR_AUDIT{
  return Err("exact supplied finite whole-scene domain receipt mismatch".into())
 }
 let max_count=usize_field(dom,"max_complete_objects")?;
 let lineage=Lineage{
  source_id:str_field(s,"source_id")?.into(),source_kind:str_field(s,"source_kind")?.into(),
  artifact_sha256:hash_field(s,"artifact_sha256")?,license_sha256:hash_field(s,"license_sha256")?,
  row_sha256:hash_field(s,"row_sha256")?,group_sha256:hash_field(s,"group_sha256")?,
  scene_sha256:hash_field(claim,"scene_sha256")?,sentence_sha256:hash_field(claim,"source_sha256")?,
  projection_sha256:sha(claim)?,syntax_projection_sha256:hash_field(claim,"syntax_projection_sha256")?,
  candidate_id:str_field(claim,"candidate_id")?.into(),construction_id:str_field(claim,"construction_id")?.into(),
  source_custodian_receipt_sha256:hash_field(s,"attestation_sha256")?,source_domain_receipt_sha256:domain.into(),
  source_lineage_sha256:hash_field(claim,"source_lineage_sha256")?,projection_request_sha256:hash_field(claim,"request_sha256")?,
  projection_receipt_id:str_field(claim,"receipt_id")?.into()};
 if !lineage.valid()||lineage.row_sha256!=raw_sha(row_id)||lineage.group_sha256!=raw_sha(group_id)||
    s["sentence_sha256"]!=lineage.sentence_sha256||s["scene_sha256"]!=lineage.scene_sha256||
    s["candidate_id"]!=lineage.candidate_id||request["candidate_id"]!=lineage.candidate_id||
    s["construction_id"]!=lineage.construction_id||s["scope"]!="whole_scene"||s["membership_contract"]!=CONTRACT||
    s["complete_scene_attested"]!=true||s["whole_scene_scope_attested"]!=true||s["literal_membership_attested"]!=true||
    sha(request)?!=lineage.projection_request_sha256||sha(s)?!=lineage.source_lineage_sha256{
  return Err("exact transient row/group/source/candidate/projection lineage mismatch".into())
 }
 let construction_symbol_sha256=hash_field(claim,"construction_symbol_sha256")?;
 let opaque_symbol_sha256=hash_field(claim,"opaque_symbol_sha256")?;
 if construction_symbol_sha256!=raw_sha(&lineage.construction_id){return Err("construction symbol digest mismatch".into())}
 let world=claim["world"].clone();let count=usize_field(claim,"count")?;
 if world["scope"]!="whole_scene"||world["complete_membership"]!=true||
    world["members"].as_array().is_none_or(|x|x.len()!=count)||
    world["complete_ids"].as_array().is_none_or(|x|x.len()>max_count){
  return Err("projection complete count world mismatch".into())
 }
 Ok(Verified{lineage,construction_symbol_sha256,opaque_symbol_sha256,supplied_domain_sha256,max_count,world,count})
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct BankRow {
 row_sha256:String,group_sha256:String,sentence_sha256:String,scene_sha256:String,
 candidate_id:String,construction_id:String,projection_sha256:String,syntax_projection_sha256:String,
 source_custodian_receipt_sha256:String,partition:String,
}
impl BankRow {
 fn from_lineage(l:&Lineage,partition:&str)->Self{Self{
  row_sha256:l.row_sha256.clone(),group_sha256:l.group_sha256.clone(),sentence_sha256:l.sentence_sha256.clone(),
  scene_sha256:l.scene_sha256.clone(),candidate_id:l.candidate_id.clone(),construction_id:l.construction_id.clone(),
  projection_sha256:l.projection_sha256.clone(),syntax_projection_sha256:l.syntax_projection_sha256.clone(),
  source_custodian_receipt_sha256:l.source_custodian_receipt_sha256.clone(),partition:partition.into()}}
 fn valid(&self,construction_id:&str)->bool{
  self.construction_id==construction_id&&prefixed_hash(&self.candidate_id,"natc-")&&
   [&self.row_sha256,&self.group_sha256,&self.sentence_sha256,&self.scene_sha256,&self.projection_sha256,
    &self.syntax_projection_sha256,&self.source_custodian_receipt_sha256].into_iter().all(|x|hash_ok(x))&&
   matches!(self.partition.as_str(),"acquisition"|"reserved_confirmation")
 }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Bank{
 eligible_manifest_sha256:String,bank:Vec<BankRow>,bank_sha256:String,
}
impl Bank{
 fn check(&self,l:&Lineage)->Res<()>{
  if !hash_ok(&self.eligible_manifest_sha256)||!hash_ok(&self.bank_sha256)||
    sha(&serde_json::to_value(&self.bank)?)?!=self.bank_sha256||
    !(2..=36).contains(&self.bank.len())||self.bank.windows(2).any(|w|w[0].row_sha256>=w[1].row_sha256)||
    self.bank.iter().any(|r|!r.valid(&l.construction_id))||
    self.bank.iter().map(|r|&r.group_sha256).collect::<BTreeSet<_>>().len()!=self.bank.len()||
    !self.bank.iter().any(|r|r.partition=="reserved_confirmation")||
    !self.allows(l){
   return Err("invalid sealed label-blind bank, duplicate groups, absent reserved partition, or first projection is not an acquisition row".into())
  }Ok(())
 }
 fn allows(&self,l:&Lineage)->bool{
  let row=BankRow::from_lineage(l,"acquisition");
  self.bank.binary_search_by(|r|r.row_sha256.cmp(&l.row_sha256)).ok().is_some_and(|i|self.bank[i]==row)
 }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Start{
 projection_request:Value,projection_receipt:Value,row_id:String,presentation_group_id:String,
 source_domain_receipt_sha256:String,persist_inquiry:bool,
 #[serde(default)] eligible_manifest_sha256:Option<String>,
 #[serde(default)] bank:Option<Vec<BankRow>>,
 #[serde(default)] bank_sha256:Option<String>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct GroundRoot{
 schema:String,id:String,binding_sha256:String,core_root_sha256:String,
 scope:String,membership_contract:String,max_count:usize,supplied_domain_sha256:String,
 construction_symbol_sha256:String,opaque_symbol_sha256:String,first_projection:Lineage,
 #[serde(default,skip_serializing_if="Option::is_none")] sealed_bank:Option<Bank>,
}
impl GroundRoot{
 fn binding(&self)->Res<String>{sha(&json!({"construction_id":self.first_projection.construction_id,
  "scope":self.scope,"membership_contract":self.membership_contract,"max_count":self.max_count,
  "supplied_domain_sha256":self.supplied_domain_sha256,"source_domain_receipt_sha256":self.first_projection.source_domain_receipt_sha256,
  "source_id":self.first_projection.source_id,"source_kind":self.first_projection.source_kind,
  "artifact_sha256":self.first_projection.artifact_sha256,"license_sha256":self.first_projection.license_sha256}))}
 fn valid(&self,id:&str)->Res<()>{
  if self.schema!=ROOT_SCHEMA||self.id!=id||!id_ok(id)||self.scope!="whole_scene"||self.membership_contract!=CONTRACT||self.max_count!=24||
    !self.first_projection.valid()||!hash_ok(&self.core_root_sha256)||!hash_ok(&self.supplied_domain_sha256)||
    !hash_ok(&self.opaque_symbol_sha256)||self.construction_symbol_sha256!=raw_sha(&self.first_projection.construction_id)||
    self.binding_sha256!=self.binding()?{return Err("stored grounded inquiry mismatch".into())}
  if self.first_projection.source_kind==HUMAN && (id!=format!("natg-{}",self.binding_sha256)||self.sealed_bank.is_none()){
   return Err("human inquiry requires exact opaque ID and sealed label-blind acquisition/reserved bank".into())
  }
  if let Some(bank)=&self.sealed_bank{bank.check(&self.first_projection)?;}
  Ok(())
 }
 fn matches_lineage(&self,l:&Lineage)->bool{
  self.first_projection.construction_id==l.construction_id&&self.first_projection.source_id==l.source_id&&
    self.first_projection.source_kind==l.source_kind&&self.first_projection.artifact_sha256==l.artifact_sha256&&
    self.first_projection.license_sha256==l.license_sha256&&self.first_projection.source_domain_receipt_sha256==l.source_domain_receipt_sha256
 }
 fn allows_measurement(&self,l:&Lineage,measurement_id:&str)->bool{
  (self.first_projection.source_kind!=HUMAN||measurement_id==format!("natm-{}",l.row_sha256))
    && self.sealed_bank.as_ref().is_none_or(|b|b.allows(l))
 }
 fn matches_projection(&self,v:&Verified)->bool{
  self.matches_lineage(&v.lineage)&&self.construction_symbol_sha256==v.construction_symbol_sha256&&
    self.opaque_symbol_sha256==v.opaque_symbol_sha256&&self.supplied_domain_sha256==v.supplied_domain_sha256&&self.max_count==v.max_count
 }
 fn record(&self)->Res<Record>{
  let k=core_key(&self.id);Ok(rec("IdeaNatCountGroundedInquiry",json!({
   "grounded_root":self,"grounded_root_sha256":sha(self)?,"raw_source_text_persisted":false,
   "raw_scene_objects_persisted":false,"raw_row_group_ids_persisted":false,"source_domain_custodian_authenticated":false,
   "human_binding_confirmation_required":true,"human_semantics_acquired":false,"world_commitment":false
  }),&[("GROUNDED_NAT_COUNT_ROOT",&k)]))
 }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Annotation{
 source_id:String,source_kind:String,artifact_sha256:String,license_sha256:String,row_sha256:String,group_sha256:String,
 scene_sha256:String,projection_sha256:String,syntax_projection_sha256:String,sentence_sha256:String,candidate_id:String,construction_id:String,
 source_custodian_receipt_sha256:String,source_domain_receipt_sha256:String,annotation_custodian_receipt_sha256:String,
 truth:Option<bool>,attestation:String,
}
impl Annotation{
 fn from_link(l:&Lineage,annotation_custodian_receipt_sha256:String,truth:Option<bool>)->Self{
  Self{source_id:l.source_id.clone(),source_kind:l.source_kind.clone(),artifact_sha256:l.artifact_sha256.clone(),license_sha256:l.license_sha256.clone(),
   row_sha256:l.row_sha256.clone(),group_sha256:l.group_sha256.clone(),scene_sha256:l.scene_sha256.clone(),projection_sha256:l.projection_sha256.clone(),
   syntax_projection_sha256:l.syntax_projection_sha256.clone(),sentence_sha256:l.sentence_sha256.clone(),candidate_id:l.candidate_id.clone(),
   construction_id:l.construction_id.clone(),source_custodian_receipt_sha256:l.source_custodian_receipt_sha256.clone(),source_domain_receipt_sha256:l.source_domain_receipt_sha256.clone(),
   annotation_custodian_receipt_sha256,truth,attestation:ATTEST.into()}
 }
 fn check(&self,l:&Lineage)->Res<()>{
  if !hash_ok(&self.annotation_custodian_receipt_sha256)||self.annotation_custodian_receipt_sha256==l.source_custodian_receipt_sha256||
     self.annotation_custodian_receipt_sha256==l.source_domain_receipt_sha256||
     self!=&Self::from_link(l,self.annotation_custodian_receipt_sha256.clone(),self.truth){
   return Err("annotation receipt differs from exact projection/source/domain lineage".into())
  }Ok(())
 }
 fn digest(&self)->Res<String>{sha(&serde_json::to_value(self)?)}
 fn core_source(&self)->Res<Value>{Ok(json!({
  "source_id":self.source_id,"source_kind":self.source_kind,"artifact_sha256":self.artifact_sha256,
  "license_sha256":self.license_sha256,"row_sha256":self.row_sha256,"group_sha256":self.group_sha256,
  "scene_sha256":self.scene_sha256,"projection_sha256":self.projection_sha256,"annotation_sha256":self.digest()?,
  "complete_world_attested":true,"interpretation_attested":true
 }))}
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Observe{
 measurement_id:String,projection_request:Value,projection_receipt:Value,row_id:String,presentation_group_id:String,
 annotation_receipt:Annotation,annotation_receipt_sha256:String,persist_measurement:bool
}
fn parse_observe(request:Value)->Res<Observe>{
 if serde_json::to_vec(&request)?.len()>256*1024{return Err("grounded measurement request budget".into())}
 if request["annotation_receipt"].get("truth").is_none(){return Err("explicit annotation truth true/false/null required".into())}
 let o:Observe=serde_json::from_value(request)?;
 if !id_ok(&o.measurement_id)||!o.persist_measurement{return Err("explicit grounded measurement identity and persistence permission required".into())}
 if !hash_ok(&o.annotation_receipt_sha256)||o.annotation_receipt.digest()?!=o.annotation_receipt_sha256{
  return Err("caller-sealed annotation packet digest mismatch (including exact truth/null)".into())
 }Ok(o)
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Link{
 schema:String,id:String,ordinal:usize,measurement_id:String,grounded_root_sha256:String,core_observation_sha256:String,
 previous_link_history_sha256:String,typed_world_sha256:String,projection:Lineage,
 annotation_custodian_receipt_sha256:String,annotation_receipt_sha256:String,
}
impl Link{
 fn record(&self)->Res<Record>{
  let root=grounded_key(&self.id);let event=core_event_key(&self.id,self.ordinal);
  let prev=(self.ordinal>0).then(||link_key(&self.id,self.ordinal-1));
  let mut links=vec![("GROUNDED_COUNT_INQUIRY",root.as_str()),("EXACT_NAT_COUNT_MEASUREMENT",event.as_str())];
  if let Some(p)=prev.as_ref(){links.push(("PREVIOUS_GROUNDED_COUNT_LINK",p.as_str()));}
  Ok(rec("IdeaNatCountGroundedMeasurementLink",json!({"grounded_link":self,"grounded_link_sha256":sha(self)?,
   "raw_source_text_persisted":false,"raw_scene_objects_persisted":false,"raw_row_group_ids_persisted":false,
   "duplicate_truth_persisted":false,"annotation_truth_independently_verified":false,"source_identity_independently_verified":false,
   "human_binding_confirmation_required":true,"human_semantics_acquired":false,"world_commitment":false}),&links))
 }
 fn check(&self,root:&GroundRoot,prior:&[Link],core:&Record)->Res<()>{
  let obs=&core.value["observation"];
  let truth:Option<bool>=serde_json::from_value(obs.get("truth").ok_or("core truth field missing")?.clone())?;
  let annotation=Annotation::from_link(&self.projection,self.annotation_custodian_receipt_sha256.clone(),truth);
  annotation.check(&self.projection)?;
  if self.schema!=LINK_SCHEMA||self.id!=root.id||self.ordinal!=prior.len()||!id_ok(&self.measurement_id)||
    self.grounded_root_sha256!=sha(root)?||!self.projection.valid()||!root.matches_lineage(&self.projection)||!root.allows_measurement(&self.projection,&self.measurement_id)||
    self.previous_link_history_sha256!=sha(&prior)?||self.annotation_receipt_sha256!=annotation.digest()?||
    core.kind!="IdeaNatCountMeasurement"||obs["ordinal"].as_u64()!=Some(self.ordinal as u64)||
    obs["measurement_id"]!=self.measurement_id||obs["root_sha256"]!=root.core_root_sha256||
    obs["source"]!=annotation.core_source()?||self.core_observation_sha256!=str_field(&core.value,"observation_sha256")?||
    self.typed_world_sha256!=sha(&obs["world"])?||!obs["supersedes_measurement_id"].is_null()||!obs["supersedes_ordinal"].is_null()||
    prior.iter().any(|p|p.measurement_id==self.measurement_id||p.projection.group_sha256==self.projection.group_sha256||
      (p.projection.artifact_sha256==self.projection.artifact_sha256&&p.projection.row_sha256==self.projection.row_sha256)||
      p.annotation_custodian_receipt_sha256==self.annotation_custodian_receipt_sha256){
   return Err("grounded measurement link/core chain or replay identity mismatch".into())
  }Ok(())
 }
}
/// Cold link verification using committed records only. Deliberately does
/// not call Nat status/load (which calls this hook), and cannot authenticate
/// external source/annotation without original material. A separate exact
/// raw receipt replay route is provided below.
pub(super) fn replay_grounded_link_records(store:&Store,id:&str)->Res<()>{
 let _=load_grounded(store,id)?;Ok(())
}
fn load_grounded(store:&Store,id:&str)->Res<(GroundRoot,Vec<Link>)>{
 if !id_ok(id){return Err("invalid grounded inquiry ID".into())}
 let r=store.book.get(&grounded_key(id)).ok_or("unknown grounded inquiry")?;
 let root:GroundRoot=serde_json::from_value(r.value["grounded_root"].clone())?;root.valid(id)?;
 if *r!=root.record()?{return Err("stored grounded inquiry record mismatch".into())}
 let core=store.book.get(&core_key(id)).ok_or("missing core Nat inquiry")?;
 let cr=&core.value["root"];
 if core.kind!="IdeaNatCountInquiry"||core.value["root_sha256"]!=root.core_root_sha256||
    cr["id"]!=id||cr["scope"]!=root.scope||cr["max_count"]!=root.max_count||
    cr["opaque_symbol_sha256"]!=root.construction_symbol_sha256||
    cr["declared_domain_receipt_sha256"]!=root.first_projection.source_domain_receipt_sha256{
  return Err("grounded root/core Nat binding mismatch".into())
 }
 // A construction/domain/source binding may not be duplicated under a new
 // inquiry ID. This is a local graph check, not external source identity.
 for(k,other) in store.book.iter().filter(|(_,r)|r.kind=="IdeaNatCountGroundedInquiry"){
  if *k!=grounded_key(id)&&other.value["grounded_root"]["binding_sha256"]==root.binding_sha256{
   return Err("duplicate exact grounded construction/domain/source binding".into())
  }
 }
 let prefix=format!("{}:measurement:",grounded_key(id));let cp=format!("{}:measurement:",core_key(id));
 let mut links=Vec::new();
 for(k,r) in store.book.iter().filter(|(k,_)|k.starts_with(&prefix)){
  let l:Link=serde_json::from_value(r.value["grounded_link"].clone())?;
  let core=store.book.get(&core_event_key(id,links.len())).ok_or("orphan grounded projection link")?;
  l.check(&root,&links,core)?;
  if *k!=link_key(id,l.ordinal)||*r!=l.record()?{return Err("stored exact grounded link record mismatch".into())}
  links.push(l);
 }
 if store.book.keys().filter(|k|k.starts_with(&cp)).count()!=links.len(){return Err("core grounded measurement missing exact provenance link".into())}
 Ok((root,links))
}
fn build_link(root:&GroundRoot,prior:&[Link],o:&Observe,v:&Verified,core:&Record)->Res<Link>{
 if !root.matches_projection(v){return Err("measurement construction/domain/source differs from inquiry binding".into())}
 o.annotation_receipt.check(&v.lineage)?;
 let obs=&core.value["observation"];
 if obs["world"]!=v.world||obs["count"].as_u64()!=Some(v.count as u64)||obs["truth"]!=json!(o.annotation_receipt.truth){
  return Err("core Nat typed world/truth differs from exact replayed projection annotation".into())
 }
 let l=Link{schema:LINK_SCHEMA.into(),id:root.id.clone(),ordinal:prior.len(),measurement_id:o.measurement_id.clone(),
  grounded_root_sha256:sha(root)?,core_observation_sha256:hash_field(&core.value,"observation_sha256")?,
  previous_link_history_sha256:sha(&prior)?,typed_world_sha256:sha(&v.world)?,projection:v.lineage.clone(),
  annotation_custodian_receipt_sha256:o.annotation_receipt.annotation_custodian_receipt_sha256.clone(),
  annotation_receipt_sha256:o.annotation_receipt.digest()?};
 l.check(root,prior,core)?;Ok(l)
}
fn measurement_receipt(l:&Link)->Res<Value>{
 let mut v=json!({"schema":"idea-a9n-grounded-count-measurement-receipt-v1","status":"grounded_measurement_committed",
  "grounded_link":l,"grounded_link_sha256":sha(l)?,"records_committed":2,
  "annotation_truth_independently_verified":false,"source_identity_independently_verified":false,
  "human_binding_confirmation_required":true,"human_semantics_acquired":false,"world_commitment":false});
 v["measurement_receipt_sha256"]=json!(sha(&v)?);Ok(v)
}
impl Store{
 pub fn nat_count_grounded_start(&mut self,id:&str,spec:Value)->Res<Value>{
  if !id_ok(id)||self.book.contains_key(&core_key(id))||self.book.contains_key(&grounded_key(id)){
   return Err("new exact grounded inquiry ID required".into())
  }
  if serde_json::to_vec(&spec)?.len()>256*1024{return Err("grounded inquiry request budget".into())}
  let s:Start=serde_json::from_value(spec)?;
  if !s.persist_inquiry{return Err("explicit grounded inquiry persistence permission required".into())}
  let v=verify_projection(self,&s.projection_request,&s.projection_receipt,&s.row_id,&s.presentation_group_id,&s.source_domain_receipt_sha256)?;
  let sealed_bank=match (s.eligible_manifest_sha256,s.bank,s.bank_sha256){
   (Some(eligible_manifest_sha256),Some(bank),Some(bank_sha256))=>Some(Bank{eligible_manifest_sha256,bank,bank_sha256}),
   (None,None,None)=>None,
   _=>return Err("complete label-blind bank seal required; partial seal refused".into())
  };
  let(core_k,core)=nat_count_prepare_start(id,json!({"opaque_symbol":v.lineage.construction_id,"scope":"whole_scene",
   "max_count":v.max_count,"declared_domain_receipt_sha256":s.source_domain_receipt_sha256,"persist_inquiry":true}))?;
  let mut root=GroundRoot{schema:ROOT_SCHEMA.into(),id:id.into(),binding_sha256:String::new(),
   core_root_sha256:hash_field(&core.value,"root_sha256")?,scope:"whole_scene".into(),membership_contract:CONTRACT.into(),
   max_count:v.max_count,supplied_domain_sha256:v.supplied_domain_sha256,construction_symbol_sha256:v.construction_symbol_sha256,
   opaque_symbol_sha256:v.opaque_symbol_sha256,first_projection:v.lineage,sealed_bank};
  root.binding_sha256=root.binding()?;root.valid(id)?;
  if self.book.values().any(|r|r.kind=="IdeaNatCountGroundedInquiry"&&r.value["grounded_root"]["binding_sha256"]==root.binding_sha256){
   return Err("exact grounded construction/domain/source binding already exists".into())
  }
  // Core root + separate binding are visible only after a single commit edge.
  self.append(Book::from([(core_k,core),(grounded_key(id),root.record()?)]))?;
  self.nat_count_grounded_status(id)
 }
 pub fn nat_count_grounded_observe(&mut self,id:&str,request:Value)->Res<Value>{
  let (root,prior)=load_grounded(self,id)?;
  let o=parse_observe(request)?;
  let v=verify_projection(self,&o.projection_request,&o.projection_receipt,&o.row_id,&o.presentation_group_id,&o.annotation_receipt.source_domain_receipt_sha256)?;
  if !root.matches_projection(&v)||!root.allows_measurement(&v.lineage,&o.measurement_id){
   return Err("measurement differs from exact inquiry construction/domain/source or sealed acquisition bank/opaque ID".into())
  }
  o.annotation_receipt.check(&v.lineage)?;
  let (k,core)=self.nat_count_prepare_measurement(id,json!({
   "measurement_id":o.measurement_id,"world":v.world,"truth":o.annotation_receipt.truth,
   "source":o.annotation_receipt.core_source()?,"persist_measurement":true
  }),false)?;
  if k!=core_event_key(id,prior.len()){return Err("unexpected core measurement key".into())}
  let l=build_link(&root,&prior,&o,&v,&core)?;
  // Validate both exact records before mutation and commit together. The
  // generic feedback API is blocked on this inquiry marker.
  let n=self.append(Book::from([(k,core),(link_key(id,l.ordinal),l.record()?)]))?;
  if n!=2{return Err("grounded measurement batch did not append exactly two records".into())}
  Ok(json!({"status":"grounded_measurement_recorded","records_appended":n,"measurement_receipt":measurement_receipt(&l)?,
   "nat_status":self.nat_count_status(id)?,"nat_status_informational":true,"annotation_truth_independently_verified":false,
   "human_binding_confirmation_required":true,"human_semantics_acquired":false,"world_commitment":false}))
 }
 pub fn nat_count_grounded_status(&self,id:&str)->Res<Value>{
  let(root,links)=load_grounded(self,id)?;
  Ok(json!({"schema":ROOT_SCHEMA,"status":"grounded_count_inquiry_replayed","grounded_root":root,"grounded_root_sha256":sha(&root)?,
   "grounded_links":links,"link_history_sha256":sha(&links)?,"linked_measurement_count":links.len(),
   "nat_status":self.nat_count_status(id)?,"stored_link_replay_verified":true,"raw_source_replayed":false,
   "source_identity_independently_verified":false,"annotation_truth_independently_verified":false,
   "human_binding_confirmation_required":true,"human_semantics_acquired":false,"world_commitment":false}))
 }
 /// Exact historical raw projection + annotation replay; no append, no
 /// external custodian authentication, no claim of acquired human meaning.
 pub fn nat_count_grounded_verify(&self,id:&str,request:Value,receipt:Value)->Res<Value>{
  // Also replay the original Nat catalog/history, not merely the bridge
  // metadata. Core load invokes the (read-only) linked-record audit hook.
  self.nat_count_status(id)?;
  let(root,links)=load_grounded(self,id)?;let o=parse_observe(request)?;
  let l=links.iter().find(|x|x.measurement_id==o.measurement_id).ok_or("unknown grounded measurement")?;
  // Only the immutable subreceipt is accepted. An outer response contains
  // informational then-current Nat status, which may change and is NOT
  // verified here. Exact equality also rejects extra fields.
  let exact=measurement_receipt(l)?;
  if receipt!=exact{return Err("exact grounded measurement subreceipt mismatch; outer Nat status not a receipt".into())}
  let v=verify_projection(self,&o.projection_request,&o.projection_receipt,&o.row_id,&o.presentation_group_id,&o.annotation_receipt.source_domain_receipt_sha256)?;
  let core=self.book.get(&core_event_key(id,l.ordinal)).ok_or("missing exact Nat observation")?;
  if build_link(&root,&links[..l.ordinal],&o,&v,core)?!=*l{return Err("exact historical grounded projection/annotation replay mismatch".into())}
  Ok(json!({"status":"verified_exact_historical_grounded_measurement_receipt","grounded_link_sha256":sha(l)?,
   "measurement_receipt_sha256":exact["measurement_receipt_sha256"],"informational_nat_status_verified":false,
   "measurement_id":l.measurement_id,"projection_receipt_replayed":true,"stored_link_replay_verified":true,
   "source_identity_independently_verified":false,"annotation_truth_independently_verified":false,
   "human_binding_confirmation_required":true,"human_semantics_acquired":false,"world_commitment":false}))
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 fn authored_domain()->String{raw_sha("a9n-bridge-authored-domain-custodian-v1")}
 fn scene(counts:[usize;3])->Value{
  json!((0..3).map(|b|(0..4).map(|i|json!({
   "type":if i<counts[b]{"circle"}else{"triangle"},"color":"#0099ff",
   "size":10,"x_loc":i*12,"y_loc":b*12
  })).collect::<Vec<_>>()).collect::<Vec<_>>())
 }
 fn projection(store:&Store,sentence:&str,counts:[usize;3],row:&str,group:&str)->(Value,Value){
  let p=store.nat_count_syntax_propose(sentence).unwrap();
  assert_eq!(p["status"],"syntax_candidates_require_attestation","{p}");
  let cs=p["candidates"].as_array().unwrap();assert_eq!(cs.len(),1,"{p}");
  let c=&cs[0];let sc=scene(counts);
  let request=json!({"sentence":sentence,"candidate_id":c["candidate_id"],"structured_rep":sc,
   "source":{"source_id":"a9n-bridge-authored-source","source_kind":AUTHORED,
    "artifact_sha256":raw_sha("a9n-bridge-authored-artifact-v1"),"license_sha256":raw_sha("a9n-bridge-authored-license-v1"),
    "row_sha256":raw_sha(row),"group_sha256":raw_sha(group),"sentence_sha256":raw_sha(sentence),"scene_sha256":sha(&sc).unwrap(),
    "candidate_id":c["candidate_id"],"construction_id":c["construction_id"],"scope":"whole_scene","membership_contract":CONTRACT,
    "complete_scene_attested":true,"whole_scene_scope_attested":true,"literal_membership_attested":true,
    "attestation_sha256":raw_sha(&format!("a9n-bridge-authored-source-attestation:{row}"))}});
  let r=store.nat_count_scene_project(request.clone()).unwrap();
  assert_eq!(r["status"],"conditional_complete_count_world_verified","{r}");
  assert_eq!(r["count"],counts.into_iter().sum::<usize>());
  assert_eq!(store.nat_count_scene_verify(request.clone(),r.clone()).unwrap()["status"],"verified_exact_conditional_count_projection");
  (request,r)
 }
 fn start_spec(r:Value,p:Value,row:&str,group:&str)->Value{
  json!({"projection_request":r,"projection_receipt":p,"row_id":row,"presentation_group_id":group,
    "source_domain_receipt_sha256":authored_domain(),"persist_inquiry":true})
 }
 fn measure_spec(r:Value,p:Value,row:&str,group:&str,id:&str,truth:Option<bool>)->Value{
  let s=&r["source"];
  let a=json!({"source_id":s["source_id"],"source_kind":s["source_kind"],"artifact_sha256":s["artifact_sha256"],"license_sha256":s["license_sha256"],
   "row_sha256":s["row_sha256"],"group_sha256":s["group_sha256"],"scene_sha256":p["scene_sha256"],"projection_sha256":sha(&p).unwrap(),
   "syntax_projection_sha256":p["syntax_projection_sha256"],"sentence_sha256":p["source_sha256"],"candidate_id":p["candidate_id"],"construction_id":p["construction_id"],
   "source_custodian_receipt_sha256":s["attestation_sha256"],"source_domain_receipt_sha256":authored_domain(),
   "annotation_custodian_receipt_sha256":raw_sha(&format!("a9n-bridge-authored-label-custodian:{row}")),"truth":truth,"attestation":ATTEST});
  json!({"measurement_id":id,"projection_request":r,"projection_receipt":p,"row_id":row,"presentation_group_id":group,
   "annotation_receipt_sha256":sha(&a).unwrap(),"annotation_receipt":a,"persist_measurement":true})
 }
 fn reseal(v:&mut Value){v["annotation_receipt_sha256"]=json!(sha(&v["annotation_receipt"]).unwrap())}
 #[test] fn sealed_truth_null_and_source_kind_fail_closed(){
  let l=Lineage{source_id:"authored-only".into(),source_kind:AUTHORED.into(),artifact_sha256:raw_sha("authored-artifact"),
   license_sha256:raw_sha("authored-license"),row_sha256:raw_sha("authored-row"),group_sha256:raw_sha("authored-group"),scene_sha256:raw_sha("authored-scene"),
   sentence_sha256:raw_sha("authored-sentence"),projection_sha256:raw_sha("authored-projection"),syntax_projection_sha256:raw_sha("authored-syntax"),
   candidate_id:format!("natc-{}",raw_sha("authored-candidate")),construction_id:format!("natc-scope-{}",raw_sha("authored-construct")),
   source_custodian_receipt_sha256:raw_sha("authored-custodian"),source_domain_receipt_sha256:authored_domain(),
   source_lineage_sha256:raw_sha("authored-lineage"),projection_request_sha256:raw_sha("authored-request"),projection_receipt_id:format!("natcs-{}",raw_sha("authored-receipt"))};
  let a=Annotation::from_link(&l,raw_sha("authored-label-custodian"),None);a.check(&l).unwrap();
  let packet=json!({"measurement_id":"authored-measure","projection_request":null,"projection_receipt":null,"row_id":"authored-row","presentation_group_id":"authored-group",
   "annotation_receipt":a,"annotation_receipt_sha256":a.digest().unwrap(),"persist_measurement":true});
  assert!(parse_observe(packet.clone()).is_ok());
  let mut changed=packet.clone();changed["annotation_receipt"]["truth"]=json!(true);assert!(parse_observe(changed).is_err());
  let mut missing=packet;missing["annotation_receipt"].as_object_mut().unwrap().remove("truth");assert!(parse_observe(missing).is_err());
  assert!(!source_kind_ok("authored-only",AUTHORED,NLVR_ARTIFACT,&raw_sha("authored-license"),&authored_domain()));
  assert!(!source_kind_ok("authored-only",AUTHORED,&raw_sha("authored-artifact"),&raw_sha("authored-license"),NLVR_DOMAIN));
  assert!(source_kind_ok(NLVR_SOURCE,HUMAN,NLVR_ARTIFACT,NLVR_LICENSE,NLVR_DOMAIN));
 }
 #[test] fn synthetic_bank_partition_and_identity_is_exact(){
  // Digest-only simulated metadata, deliberately no real corpus or labels.
  let mk=|row:&str,group:&str,part:&str| {
   let l=Lineage{source_id:NLVR_SOURCE.into(),source_kind:HUMAN.into(),artifact_sha256:NLVR_ARTIFACT.into(),
    license_sha256:NLVR_LICENSE.into(),row_sha256:raw_sha(row),group_sha256:raw_sha(group),
    scene_sha256:raw_sha(&format!("synthetic-bank-scene:{row}")),sentence_sha256:raw_sha("synthetic-bank-sentence"),
    projection_sha256:raw_sha(&format!("synthetic-bank-projection:{row}")),syntax_projection_sha256:raw_sha("synthetic-bank-syntax"),
    candidate_id:format!("natc-{}",raw_sha("synthetic-bank-candidate")),construction_id:format!("natc-scope-{}",raw_sha("synthetic-bank-construct")),
    source_custodian_receipt_sha256:raw_sha(&format!("synthetic-bank-custodian:{row}")),source_domain_receipt_sha256:NLVR_DOMAIN.into(),
    source_lineage_sha256:raw_sha("synthetic-bank-lineage"),projection_request_sha256:raw_sha("synthetic-bank-request"),
    projection_receipt_id:format!("natcs-{}",raw_sha("synthetic-bank-receipt"))};
   let r=BankRow::from_lineage(&l,part);(l,r)
  };
  let(l,a)=mk("synthetic-acquisition-row","synthetic-acquisition-group","acquisition");
  let(reserved,r)=mk("synthetic-reserved-row","synthetic-reserved-group","reserved_confirmation");
  let mut bank=Bank{eligible_manifest_sha256:raw_sha("synthetic-bank-eligible-manifest"),bank:vec![a,r],bank_sha256:String::new()};
  bank.bank.sort_by(|x,y|x.row_sha256.cmp(&y.row_sha256));
  let seal=|b:&mut Bank|b.bank_sha256=sha(&serde_json::to_value(&b.bank).unwrap()).unwrap();
  seal(&mut bank);assert!(bank.check(&l).is_ok());assert!(bank.allows(&l));assert!(!bank.allows(&reserved));
  assert!(bank.check(&reserved).is_err());
  let mut forged=l.clone();forged.projection_sha256=raw_sha("synthetic-bank-changed-projection");assert!(!bank.allows(&forged));
  let mut wrong=bank.clone();wrong.bank.reverse();seal(&mut wrong);assert!(wrong.check(&l).is_err());
  let mut wrong=bank.clone();wrong.bank.iter_mut().find(|r|r.partition=="reserved_confirmation").unwrap().group_sha256=l.group_sha256.clone();
  seal(&mut wrong);assert!(wrong.check(&l).is_err());
  let mut wrong=bank.clone();wrong.bank.iter_mut().find(|r|r.partition=="reserved_confirmation").unwrap().partition="acquisition".into();
  seal(&mut wrong);assert!(wrong.check(&l).is_err());
  let mut wrong=bank.clone();wrong.bank[0].scene_sha256=raw_sha("synthetic-bank-changed-scene");assert!(wrong.check(&l).is_err());
  let mut root=GroundRoot{schema:ROOT_SCHEMA.into(),id:"invalid".into(),binding_sha256:String::new(),
   core_root_sha256:raw_sha("synthetic-bank-core"),scope:"whole_scene".into(),membership_contract:CONTRACT.into(),
   max_count:24,supplied_domain_sha256:raw_sha("synthetic-bank-domain"),construction_symbol_sha256:raw_sha(&l.construction_id),
   opaque_symbol_sha256:raw_sha("synthetic-bank-opaque"),first_projection:l.clone(),sealed_bank:Some(bank)};
  root.binding_sha256=root.binding().unwrap();assert!(root.valid("invalid").is_err());
  root.id=format!("natg-{}",root.binding_sha256);assert!(root.valid(&root.id).is_ok());
  assert!(!root.allows_measurement(&l,"raw-measure-id"));
  assert!(root.allows_measurement(&l,&format!("natm-{}",l.row_sha256)));
  assert!(!root.allows_measurement(&reserved,&format!("natm-{}",reserved.row_sha256)));
  root.sealed_bank=None;assert!(root.valid(&root.id).is_err());
 }
 #[test] fn actual_grounded_passive_atomic_and_cold_replay(){
  let Some(p)=std::env::var_os("IDEA_A9N_GROUNDED_SMOKE_DB")else{
   eprintln!("no disposable registered development DB; A9n actual grounded smoke not run");return
  };
  let path=std::path::PathBuf::from(p);
  let sentence="There are two blue circles.";
  let mut s=Store::open(&path).unwrap();let before=s.book.len();
  let (req,pr)=projection(&s,sentence,[0,0,0],"a9n-bridge-private-row-0","a9n-bridge-private-group-0");
  let start=start_spec(req.clone(),pr.clone(),"a9n-bridge-private-row-0","a9n-bridge-private-group-0");
  let r=s.nat_count_grounded_start("a9n-bridge-authored-inquiry",start.clone()).unwrap();
  let id="a9n-bridge-authored-inquiry";
  assert_eq!(s.book.len(),before+2);assert_eq!(r["linked_measurement_count"],0);
  assert_eq!(r["nat_status"]["root"]["opaque_symbol_sha256"],pr["construction_symbol_sha256"]);
  assert_ne!(r["nat_status"]["root"]["opaque_symbol_sha256"],pr["opaque_symbol_sha256"]);
  let b=s.book.clone();assert!(s.nat_count_grounded_start("a9n-bridge-duplicate-inquiry",start).is_err());assert_eq!(s.book,b);
  let m0=measure_spec(req,pr,"a9n-bridge-private-row-0","a9n-bridge-private-group-0","a9n-m0",Some(false));
  let mut wrong=m0.clone();wrong["annotation_receipt"]["truth"]=json!(true);assert!(s.nat_count_grounded_observe(id,wrong).is_err());
  let mut wrong=m0.clone();wrong["annotation_receipt"]["candidate_id"]=json!(format!("natc-{}",raw_sha("fabricated-candidate")));reseal(&mut wrong);assert!(s.nat_count_grounded_observe(id,wrong).is_err());
  let mut wrong=m0.clone();wrong["annotation_receipt"]["syntax_projection_sha256"]=json!(raw_sha("fabricated-syntax"));reseal(&mut wrong);assert!(s.nat_count_grounded_observe(id,wrong).is_err());
  let mut wrong=m0.clone();wrong["presentation_group_id"]=json!("a9n-bridge-forged-group");assert!(s.nat_count_grounded_observe(id,wrong).is_err());
  let mut wrong=m0.clone();wrong["projection_receipt"]["count"]=json!(1);assert!(s.nat_count_grounded_observe(id,wrong).is_err());
  let mut wrong=m0.clone();wrong["annotation_receipt"]["source_custodian_receipt_sha256"]=json!(raw_sha("fabricated-custodian"));reseal(&mut wrong);assert!(s.nat_count_grounded_observe(id,wrong).is_err());
  assert!(s.nat_count_observe(id,json!({})).is_err());assert!(s.nat_count_challenge(id,json!({})).is_err());assert_eq!(s.book,b);
  let r0=s.nat_count_grounded_observe(id,m0.clone()).unwrap();assert_eq!(r0["records_appended"],2);
  assert_eq!(s.book.len(),before+4);assert_eq!(r0["nat_status"]["measurement_count"],1);
  let proof=r0["measurement_receipt"].clone();
  assert_eq!(s.nat_count_grounded_verify(id,m0.clone(),proof.clone()).unwrap()["status"],"verified_exact_historical_grounded_measurement_receipt");
  assert!(s.nat_count_grounded_verify(id,m0.clone(),r0.clone()).is_err());
  let mut forged=proof.clone();forged["nat_status"]=json!({"status":"human_meaning_claimed"});
  assert!(s.nat_count_grounded_verify(id,m0.clone(),forged).is_err());
  let mut forged=proof.clone();forged["extra"]=json!(true);
  assert!(s.nat_count_grounded_verify(id,m0.clone(),forged).is_err());
  let mut changed=m0.clone();changed["annotation_receipt"]["truth"]=json!(true);reseal(&mut changed);
  assert!(s.nat_count_grounded_verify(id,changed,proof.clone()).is_err());
  assert!(s.nat_count_grounded_observe(id,m0.clone()).is_err());
  let (req,pr)=projection(&s,sentence,[1,0,0],"a9n-bridge-private-row-duplicate","a9n-bridge-private-group-0");
  let duplicate=measure_spec(req,pr,"a9n-bridge-private-row-duplicate","a9n-bridge-private-group-0","a9n-duplicate",Some(false));
  let after0=s.book.clone();assert!(s.nat_count_grounded_observe(id,duplicate).is_err());assert_eq!(s.book,after0);
  for (n,counts,label) in [(1,[1,0,0],Some(false)),(2,[1,1,0],Some(true)),(3,[1,1,1],Some(false)),(4,[2,1,1],None)]{
   let row=format!("a9n-bridge-private-row-{n}");let group=format!("a9n-bridge-private-group-{n}");
   let(req,pr)=projection(&s,sentence,counts,&row,&group);
   let m=measure_spec(req,pr,&row,&group,&format!("a9n-m{n}"),label);
   let r=s.nat_count_grounded_observe(id,m).unwrap();assert_eq!(r["records_appended"],2);
  }
  let st=s.nat_count_grounded_status(id).unwrap();
  assert_eq!(st["linked_measurement_count"],5);assert_eq!(st["nat_status"]["remaining_count"],1);
  assert_eq!(st["nat_status"]["active_unknown_measurements"],1);assert_eq!(st["nat_status"]["status"],"ready_for_activation");
  let act=s.nat_count_activate(id).unwrap();assert_eq!(act["human_binding_confirmation_required"],true);
  assert_eq!(act["human_semantics_acquired"],false);assert_eq!(act["status"],"active_finite_count_program");
  let(req,pr)=projection(&s,sentence,[1,1,0],"a9n-bridge-private-row-apply","a9n-bridge-private-group-apply");
  let result=s.nat_count_apply(id,pr["world"].clone()).unwrap();assert_eq!(result["answer"],true);assert_eq!(result["human_binding_confirmation_required"],true);
  assert_eq!(s.nat_count_grounded_verify(id,m0.clone(),proof.clone()).unwrap()["projection_receipt_replayed"],true);
  let private=serde_json::to_string(&s.book.iter().filter(|(k,_)|k.starts_with(&grounded_key(id))||k.starts_with(&core_key(id))).collect::<Vec<_>>()).unwrap();
  assert!(!private.contains(sentence));assert!(!private.contains("a9n-bridge-private-row-"));
  assert!(!private.contains("a9n-bridge-private-group-"));assert!(!private.contains("#0099ff"));
  let link_json=serde_json::to_string(&st["grounded_links"]).unwrap();
  assert!(!link_json.contains("\"truth\":"));assert!(!link_json.contains("\"world\":"));
  let count=s.book.len();let status=s.nat_count_grounded_status(id).unwrap();drop(req);
  s.close().unwrap();
  let physical=std::fs::read(&path).unwrap();let s=Store::open(&path).unwrap();
  assert_eq!(s.book.len(),count);assert_eq!(s.nat_count_grounded_status(id).unwrap(),status);
  assert_eq!(s.nat_count_grounded_verify(id,m0,proof).unwrap()["stored_link_replay_verified"],true);
  assert_eq!(s.nat_count_apply(id,pr["world"].clone()).unwrap(),result);
  s.close().unwrap();assert_eq!(std::fs::read(&path).unwrap(),physical);
 }
}
