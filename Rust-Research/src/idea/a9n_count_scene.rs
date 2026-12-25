//! A9n label-blind full-scene cardinality projection, separately from Nat
//! acquisition. No corpus loader, numeral decoder, target formula, judgment,
//! measurement write or language activation. Exact caller attestation is not
//! independent source authentication or proof of the human interpretation.
use super::{Res,Store,sha};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const SCHEMA:&str="idea-a9n-full-count-scene-projection-v1";
const CONTRACT:&str="nlvr_literal_shape_color_v1";
const MAX_BOX:usize=8;
const MAX_SCENE:usize=24; // supplied Nat core bound, NOT measured NLVR source max.
const NLVR_SOURCE:&str="cornell-nlvr-v1-train";
const NLVR_ARTIFACT:&str="4232e234aa1a9765206c578e60b370230d9ec07517a2b0d8973acc0176c399e2";
const NLVR_LICENSE:&str="2cf54308df8230bd3e9f61c479416445c4775f26dd751906a29f0de170a95adf";
fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn hash_ok(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn id_ok(s:&str)->bool{!s.is_empty()&&s.len()<=80&&s.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'-'|b'_'|b'.'))}

// Exact previously reviewed original scene-field contract. No geometry meaning
// is inferred. No hidden or discarded fields: strict Deserialize rejects them.
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Object{#[serde(rename="type")]kind:String,color:String,size:i64,x_loc:i64,y_loc:i64}
impl Object{
 fn valid(&self)->bool{matches!(self.kind.as_str(),"circle"|"triangle"|"square")&&matches!(self.color.as_str(),"Black"|"Yellow"|"#0099ff")&&matches!(self.size,10|20|30)&&self.x_loc>=0&&self.y_loc>=0&&self.x_loc<=100-self.size&&self.y_loc<=100-self.size}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum Attribute{Shape{value:String},Color{value:String}}
impl Attribute{
 fn supported(&self)->bool{match self{Self::Shape{value}=>matches!(value.as_str(),"circle"|"triangle"|"square"),Self::Color{value}=>matches!(value.as_str(),"Black"|"Yellow"|"#0099ff")}}
 fn matches(&self,o:&Object)->bool{match self{Self::Shape{value}=>value==&o.kind,Self::Color{value}=>value==&o.color}}
}
fn checked_attrs(mut a:Vec<Attribute>)->Option<Vec<Attribute>>{
 if a.iter().any(|a|!a.supported())||a.iter().filter(|x|matches!(x,Attribute::Shape{..})).count()!=1||a.iter().filter(|x|matches!(x,Attribute::Color{..})).count()>1||!(1..=2).contains(&a.len()){return None}
 a.sort();Some(a)
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Source{
 source_id:String,source_kind:String,artifact_sha256:String,license_sha256:String,
 row_sha256:String,group_sha256:String,sentence_sha256:String,scene_sha256:String,
 candidate_id:String,construction_id:String,scope:String,membership_contract:String,
 complete_scene_attested:bool,whole_scene_scope_attested:bool,literal_membership_attested:bool,
 attestation_sha256:String,
}
impl Source{
 fn declared_valid(&self)->bool{
  if !id_ok(&self.source_id)||[&self.artifact_sha256,&self.license_sha256,&self.row_sha256,&self.group_sha256,&self.sentence_sha256,&self.scene_sha256,&self.attestation_sha256].into_iter().any(|s|!hash_ok(s)){return false}
  match self.source_kind.as_str(){
   "authored_development_control"=>self.source_id!=NLVR_SOURCE&&self.artifact_sha256!=NLVR_ARTIFACT&&self.license_sha256!=NLVR_LICENSE,
   "caller_attested_grounded_count_observation"=>self.source_id==NLVR_SOURCE&&self.artifact_sha256==NLVR_ARTIFACT&&self.license_sha256==NLVR_LICENSE,
   _=>false
  }
 }
 fn exact(&self,sentence:&str,scene_hash:&str,candidate:&str,construction:&str)->bool{
  self.declared_valid()&&self.sentence_sha256==raw_sha(sentence)&&self.scene_sha256==scene_hash&&self.candidate_id==candidate&&self.construction_id==construction&&self.scope=="whole_scene"&&self.membership_contract==CONTRACT
 }
 fn all_attested(&self)->bool{self.complete_scene_attested&&self.whole_scene_scope_attested&&self.literal_membership_attested}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Request{sentence:String,candidate_id:String,structured_rep:Vec<Vec<Object>>,source:Source}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct World{scope:String,complete_ids:Vec<String>,members:Vec<String>,complete_membership:bool}
#[derive(Clone,Debug,PartialEq,Eq)]
struct Projected{world:World,box_total_counts:Vec<usize>,box_member_counts:Vec<usize>}
fn world_ids(u:BTreeSet<String>,m:BTreeSet<String>)->World{World{scope:"whole_scene".into(),complete_ids:u.into_iter().collect(),members:m.into_iter().collect(),complete_membership:true}}
fn object_id(b:usize,i:usize)->String{format!("box-{b}-object-{i}")}
fn check_scene(s:&[Vec<Object>])->Option<&'static str>{
 if s.len()!=3{return Some("abstain_incomplete_three_box_scene")}
 let Some(total)=s.iter().map(Vec::len).try_fold(0usize,usize::checked_add)else{return Some("abstain_outside_complete_domain")};
 if total>MAX_SCENE{return Some("abstain_outside_complete_domain")}
 if s.iter().any(|b|b.len()>MAX_BOX){return Some("abstain_outside_declared_box_bound")}
 if s.iter().flatten().any(|o|!o.valid()){return Some("abstain_unsupported_scene_attribute_or_coordinate")}
 // Original audited TRAIN has no duplicate (x,y) in one box. Enforce this
 // conservative supplied representation contract independently of object
 // positional IDs; a duplicated position cannot establish a second object.
 if s.iter().any(|b|{let mut seen=BTreeSet::new();b.iter().any(|o|!seen.insert((o.x_loc,o.y_loc)))}){return Some("abstain_duplicate_source_position")}
 None
}
// Producer: exact direct attribute predicate over each complete box and object.
fn direct(s:&[Vec<Object>],a:&[Attribute])->Res<Projected>{
 let mut u=BTreeSet::new();let mut m=BTreeSet::new();let mut counts=vec![];
 for (b,objects) in s.iter().enumerate(){let mut n=0usize;for(i,o)in objects.iter().enumerate(){let id=object_id(b,i);if !u.insert(id.clone()){return Err("duplicate object identity".into())}if a.iter().all(|at|at.matches(o)){m.insert(id);n+=1}}counts.push(n)}
 Ok(Projected{world:world_ids(u,m),box_total_counts:s.iter().map(Vec::len).collect(),box_member_counts:counts})
}
// Independent checker: build complete (box,index) sets and separate inverted
// exact field indexes, then intersect permitted sets. No producer match calls,
// no count-only comparison. Check full member and nonmember ID partition.
fn indexed(s:&[Vec<Object>],a:&[Attribute])->Res<Projected>{
 let mut all=BTreeSet::<(usize,usize)>::new();let mut shapes=BTreeMap::<String,BTreeSet<(usize,usize)>>::new();let mut colors=BTreeMap::<String,BTreeSet<(usize,usize)>>::new();
 for (b,objects) in s.iter().enumerate(){for(i,o)in objects.iter().enumerate(){let k=(b,i);if !all.insert(k){return Err("duplicate source position".into())}shapes.entry(o.kind.clone()).or_default().insert(k);colors.entry(o.color.clone()).or_default().insert(k);}}
 let mut members=all.clone();for attr in a{let target=match attr{Attribute::Shape{value}=>shapes.get(value),Attribute::Color{value}=>colors.get(value)};members=target.map(|t|members.intersection(t).copied().collect()).unwrap_or_default();}
 let to_ids=|set:&BTreeSet<(usize,usize)>|set.iter().map(|(b,i)|object_id(*b,*i)).collect::<BTreeSet<_>>();
 let totals=(0..s.len()).map(|b|all.iter().filter(|(i,_)|*i==b).count()).collect();let counts=(0..s.len()).map(|b|members.iter().filter(|(i,_)|*i==b).count()).collect();
 Ok(Projected{world:world_ids(to_ids(&all),to_ids(&members)),box_total_counts:totals,box_member_counts:counts})
}
#[derive(Clone,Debug)]
struct Prepared{projection_sha256:String,construct:String,opaque_symbol_sha256:String,attrs:Vec<Attribute>}
fn prepare(req:&Request,p:&Value,scene_hash:&str)->Res<Result<Prepared,&'static str>>{
 if p["schema"]!="idea-a9n-count-syntax-proposals-v1"||p["source_sha256"]!=raw_sha(&req.sentence){return Err("syntax proposal envelope/source replay mismatch".into())}
 if p["status"]!="syntax_candidates_require_attestation"{return Ok(Err("abstain_unresolved_or_unsupported_whole_scene_syntax"))}
 let Some(candidates)=p["candidates"].as_array()else{return Err("malformed syntax proposal envelope".into())};
 if candidates.len()!=1||candidates[0]["candidate_id"]!=req.candidate_id{return Ok(Err("abstain_unresolved_construction"))}
 let c=&candidates[0];let pr=&c["projection"];let con=&c["construction"];
 let Some(construct)=c["construction_id"].as_str()else{return Err("syntax construction ID missing".into())};
 let Some(opaque)=c["opaque_symbol_sha256"].as_str()else{return Err("opaque symbol digest missing".into())};
 if c["scope"]!="whole_scene"||pr["scope"]!="whole_scene"||con["scope"]!="whole_scene"||pr["scope_requires_attestation"]!=true||pr["membership_contract"]!=CONTRACT{return Ok(Err("abstain_box_relative_or_unresolved_scope"))}
 if con["schema"]!="idea-a9n-opaque-cardinality-construction-v1"||!hash_ok(opaque)||con["opaque_symbol_sha256"]!=opaque||con["outer_numeric_semantics_supplied"]!=false||pr["numeric_value_assigned"]!=false||c["source_backed_syntax_only"]!=true||c["world_commitment"]!=false||!c["semantic_family"].is_null()||pr["source_sha256"]!=raw_sha(&req.sentence)||pr["construction_id"]!=construct||construct!=format!("natc-scope-{}",sha(con)?)||req.candidate_id!=format!("natc-{}",sha(pr)?){return Err("exact syntax construction/projection receipt mismatch".into())}
 let op=&pr["role_spans"]["operator_span"];
 let Some(surface)=op["surface"].as_str()else{return Err("operator source span missing".into())};
 let Some(start)=op["start_byte"].as_u64().and_then(|n|usize::try_from(n).ok())else{return Err("operator start offset missing".into())};
 let Some(end)=op["end_byte"].as_u64().and_then(|n|usize::try_from(n).ok())else{return Err("operator end offset missing".into())};
 if start>=end||req.sentence.get(start..end)!=Some(surface)||raw_sha(surface)!=opaque{return Err("opaque symbol exact source bytes mismatch".into())}
 let a:Vec<Attribute>=serde_json::from_value(pr["restrictor_attributes"].clone())?;
 let Some(attrs)=checked_attrs(a)else{return Ok(Err("abstain_unsupported_local_membership"))};
 if !req.source.exact(&req.sentence,scene_hash,&req.candidate_id,construct){return Ok(Err("abstain_source_lineage_mismatch"))}
 if !req.source.all_attested(){return Ok(Err("abstain_missing_complete_source_scope_membership_attestation"))}
 if let Some(reason)=check_scene(&req.structured_rep){return Ok(Err(reason))}
 // The supplied Nat domain is broader than observed historical TRAIN. A
 // claimed exact historical source row cannot have an impossible observed
 // shape. Passing this necessary guard is NOT source authentication.
 if req.source.source_kind=="caller_attested_grounded_count_observation"&&(req.structured_rep.iter().any(Vec::is_empty)||req.structured_rep.iter().map(Vec::len).sum::<usize>()>21){return Ok(Err("abstain_outside_observed_historical_source_bounds"))}
 Ok(Ok(Prepared{projection_sha256:sha(pr)?,construct:construct.into(),opaque_symbol_sha256:opaque.into(),attrs}))
}
fn domain_receipt()->Res<Value>{let core=json!({"schema":"idea-a9n-supplied-whole-scene-domain-v1","scope":"whole_scene","boxes":3,"max_objects_per_box":MAX_BOX,"max_complete_objects":MAX_SCENE,"minimum_total_objects":0,"duplicate_same_box_coordinates_allowed":false,"all_or_future_source_maximum_established":false,"historical_train_label_blind_metadata":{"scene_count":12410,"object_count":124005,"observed_objects_per_box":[1,8],"observed_total_objects":[3,21],"observed_same_box_duplicate_coordinates":0,"source_artifact_sha256":NLVR_ARTIFACT,"metadata_summary_sha256":"5ef1ef9c29fa1e92ca796f4bfe418d98d7b69b7debb237992ff5768b4da7e7df","independent_audit_sha256":"06fcc932faa46b859cf55d1ae273b6fbf162cd17f0ce6f3d2478fac2a0e5cc1d","external_audit_digest_pinned_not_loaded":true},"membership_contract":CONTRACT});Ok(json!({"domain":core,"domain_sha256":sha(&core)?}))}
fn receipt(req:&Request,p:&Value,scene_hash:&str,request_hash:&str,checker_only:bool)->Res<Value>{
 let mut v=json!({"schema":SCHEMA,"request_sha256":request_hash,"source_sha256":raw_sha(&req.sentence),"scene_sha256":scene_hash,"candidate_id":req.candidate_id,"syntax_envelope_sha256":sha(p)?,"source_lineage_sha256":sha(&serde_json::to_value(&req.source)?)?,"domain_receipt":domain_receipt()?,"status":"abstain_unresolved_construction","world":null,"count":null,"box_total_counts":null,"box_member_counts":null,"label_seen":false,"target_program_selected":false,"numeral_interpreted":false,"source_identity_independently_verified":false,"source_completeness_independently_verified":false,"human_scope_verified":false,"human_membership_semantics_verified":false,"human_semantics_acquired":false,"world_commitment":false,"measurement_written":false,"independent_membership_replay":false});
 match prepare(req,p,scene_hash)?{
  Err(reason)=>v["status"]=json!(reason),
  Ok(prepared)=>{
   let replay=indexed(&req.structured_rep,&prepared.attrs)?;
   if !checker_only&&direct(&req.structured_rep,&prepared.attrs)?!=replay{return Err("independent full membership/box counts mismatch".into())}
   v["status"]=json!("conditional_complete_count_world_verified");v["construction_symbol_sha256"]=json!(raw_sha(&prepared.construct));v["construction_id"]=json!(prepared.construct);v["opaque_symbol_sha256"]=json!(prepared.opaque_symbol_sha256);v["syntax_projection_sha256"]=json!(prepared.projection_sha256);
   v["count"]=json!(replay.world.members.len());v["world"]=json!(replay.world);v["box_total_counts"]=json!(replay.box_total_counts);v["box_member_counts"]=json!(replay.box_member_counts);v["independent_membership_replay"]=json!(true);
  }
 }
 v["receipt_id"]=json!(format!("natcs-{}",sha(&v)?));Ok(v)
}
fn parse(request:&Value)->Res<(Request,String,String)>{
 let req:Request=serde_json::from_value(request.clone())?;
 if req.sentence.len()>1024||serde_json::to_vec(request)?.len()>128*1024{return Err("cardinality scene request resource limit".into())}
 // Canonical Value, not caller JSON key ordering nor struct member order.
 let scene_hash=sha(&serde_json::to_value(&req.structured_rep)?)?;let request_hash=sha(request)?;
 Ok((req,scene_hash,request_hash))
}
impl Store{
 /// Read-only, strict projection. No label/judgment keys accepted anywhere.
 pub fn nat_count_scene_project(&self,request:Value)->Res<Value>{let(req,scene_hash,request_hash)=parse(&request)?;let p=self.nat_count_syntax_propose(&req.sentence)?;receipt(&req,&p,&scene_hash,&request_hash,false)}
 /// Re-read source-backed lexical/dependency proposal independently and rebuild
 /// expected receipt from full indexed identities, including exact refusals.
 pub fn nat_count_scene_verify(&self,request:Value,claim:Value)->Res<Value>{let(req,scene_hash,request_hash)=parse(&request)?;let p=self.nat_count_syntax_propose(&req.sentence)?;let expected=receipt(&req,&p,&scene_hash,&request_hash,true)?;if expected!=claim{return Err("exact full count scene receipt mismatch".into())}let applied=expected["status"]=="conditional_complete_count_world_verified";Ok(json!({"status":if applied{"verified_exact_conditional_count_projection"}else{"verified_exact_count_scene_refusal"},"receipt_id":expected["receipt_id"],"request_sha256":request_hash,"independent_membership_replay":applied,"refusal_is_not_false":!applied,"source_identity_independently_verified":false,"source_completeness_independently_verified":false,"human_semantics_acquired":false,"world_commitment":false,"measurement_written":false}))}
}

#[cfg(test)]
mod tests{
 use super::*;
 fn o(matches:bool,idx:usize)->Object{Object{kind:if matches{"circle"}else{"triangle"}.into(),color:"Yellow".into(),size:10,x_loc:(idx%8*10)as i64,y_loc:0}}
 fn scene(counts:[usize;3],totals:[usize;3])->Vec<Vec<Object>>{(0..3).map(|b|(0..totals[b]).map(|i|o(i<counts[b],i)).collect()).collect()}
 fn attrs()->Vec<Attribute>{vec![Attribute::Shape{value:"circle".into()},Attribute::Color{value:"Yellow".into()}]}
 fn mock_scope(s:&str,scope:&str)->Value{
  // Synthetic internal envelope for projection mechanics only. Production
  // Store always calls actual source-backed syntax proposal; no mock injection.
  let construction=json!({"schema":"idea-a9n-opaque-cardinality-construction-v1","scope":scope,"opaque_symbol_sha256":raw_sha(s),"outer_numeric_semantics_supplied":false,"fixture":"a9n-scene-authored-mock"});let id=format!("natc-scope-{}",sha(&construction).unwrap());
  let projection=json!({"source_sha256":raw_sha(s),"construction_id":id,"scope":scope,"scope_requires_attestation":true,"membership_contract":CONTRACT,"numeric_value_assigned":false,"role_spans":{"operator_span":{"surface":s,"start_byte":0,"end_byte":s.len()}},"restrictor_attributes":attrs()});
  json!({"schema":"idea-a9n-count-syntax-proposals-v1","source_sha256":raw_sha(s),"status":"syntax_candidates_require_attestation","candidates":[{"candidate_id":format!("natc-{}",sha(&projection).unwrap()),"construction_id":id,"construction":construction,"opaque_symbol_sha256":raw_sha(s),"scope":scope,"source_backed_syntax_only":true,"world_commitment":false,"semantic_family":null,"projection":projection}]})
 }
 fn request(s:&str,p:&Value,sc:Vec<Vec<Object>>)->Value{let c=&p["candidates"][0];let scene_hash=sha(&serde_json::to_value(&sc).unwrap()).unwrap();json!({"sentence":s,"candidate_id":c["candidate_id"],"structured_rep":sc,"source":{"source_id":"a9n-scene-authored-source","source_kind":"authored_development_control","artifact_sha256":raw_sha("a9n-scene-authored-artifact"),"license_sha256":raw_sha("a9n-scene-authored-license"),"row_sha256":raw_sha("a9n-scene-authored-row"),"group_sha256":raw_sha("a9n-scene-authored-group"),"sentence_sha256":raw_sha(s),"scene_sha256":scene_hash,"candidate_id":c["candidate_id"],"construction_id":c["construction_id"],"scope":"whole_scene","membership_contract":CONTRACT,"complete_scene_attested":true,"whole_scene_scope_attested":true,"literal_membership_attested":true,"attestation_sha256":raw_sha("a9n-scene-authored-attestation")}})}
 fn apply(req:&Value,p:&Value,checker:bool)->Res<Value>{let(r,h,q)=parse(req)?;receipt(&r,p,&h,&q,checker)}
 #[test] fn exact_complete_scene_24_and_membership(){
  let sc=scene([8,3,7],[8,8,8]);assert!(check_scene(&sc).is_none());let a=direct(&sc,&attrs()).unwrap();assert_eq!(a,indexed(&sc,&attrs()).unwrap());assert_eq!(a.world.complete_ids.len(),24);assert_eq!(a.world.members.len(),18);assert_eq!(a.box_member_counts,vec![8,3,7]);
  let mut alt=sc.clone();alt[1].swap(0,7);let b=direct(&alt,&attrs()).unwrap();assert_eq!(a.world.members.len(),b.world.members.len());assert_ne!(a.world.members,b.world.members);
  let zero=scene([0,0,0],[8,8,8]);assert_eq!(direct(&zero,&attrs()).unwrap().world.members.len(),0);
  let empty=scene([0,0,0],[0,0,0]);assert!(check_scene(&empty).is_none());assert_eq!(direct(&empty,&attrs()).unwrap(),indexed(&empty,&attrs()).unwrap());
  assert_eq!(check_scene(&scene([8,3,7],[9,8,8])),Some("abstain_outside_complete_domain"));assert_eq!(check_scene(&scene([8,3,7],[9,8,7])),Some("abstain_outside_declared_box_bound"));assert_eq!(check_scene(&sc[..2]),Some("abstain_incomplete_three_box_scene"));let mut dup=sc.clone();dup[0][1].x_loc=dup[0][0].x_loc;dup[0][1].y_loc=dup[0][0].y_loc;assert_eq!(check_scene(&dup),Some("abstain_duplicate_source_position"));
 }
 #[test] fn authored_scope_guard_same_total_different_member_set(){
  // Exactly the six authored scope-guard cases passed by root; labels not used.
  let vs=[[1,1,0],[2,0,0],[1,1,1],[2,1,0],[3,0,0],[3,2,0]];
  let ps=vs.iter().map(|n|{let s=scene(*n,[4,4,4]);let d=direct(&s,&attrs()).unwrap();assert_eq!(d,indexed(&s,&attrs()).unwrap());assert_eq!(d.world.complete_ids.len(),12);assert_eq!(&d.box_member_counts[..],n);d}).collect::<Vec<_>>();
  assert_eq!(ps.iter().map(|x|x.world.members.len()).collect::<Vec<_>>(),vec![2,2,3,3,3,5]);assert_ne!(ps[0].world.members,ps[1].world.members);
  let s="a9n-opaque-authored-frame";let p=mock_scope(s,"box_relative");let r=request(s,&p,scene(vs[0],[4,4,4]));let refusal=apply(&r,&p,false).unwrap();assert_eq!(refusal["status"],"abstain_box_relative_or_unresolved_scope");assert_eq!(refusal["count"],Value::Null);assert_eq!(refusal,apply(&r,&p,true).unwrap());
 }
 #[test] fn exact_lineage_attestation_and_request_refusals(){
  let s="a9n-opaque-authored-frame";let p=mock_scope(s,"whole_scene");let r=request(s,&p,scene([1,1,0],[4,4,4]));let out=apply(&r,&p,false).unwrap();assert_eq!(out["status"],"conditional_complete_count_world_verified");assert_eq!(out["count"],2);assert_eq!(out,apply(&r,&p,true).unwrap());assert_eq!(out["world_commitment"],false);assert_eq!(out["measurement_written"],false);
  let mut a=r.clone();a["source"]["whole_scene_scope_attested"]=false.into();assert_eq!(apply(&a,&p,false).unwrap()["status"],"abstain_missing_complete_source_scope_membership_attestation");
  let mut a=r.clone();a["source"]["scene_sha256"]=json!(raw_sha("wrong-scene"));assert_eq!(apply(&a,&p,false).unwrap()["status"],"abstain_source_lineage_mismatch");
  let mut a=r.clone();a["source"]["artifact_sha256"]=json!(NLVR_ARTIFACT);assert_eq!(apply(&a,&p,false).unwrap()["status"],"abstain_source_lineage_mismatch");
  let mut a=r.clone();a["source"]["row_sha256"]=json!(raw_sha("other-authored-row"));assert_ne!(apply(&a,&p,true).unwrap(),out);
  let mut a=r.clone();a["label"]=true.into();assert!(apply(&a,&p,false).is_err());let mut a=r.clone();a["source"]["truth"]=true.into();assert!(apply(&a,&p,false).is_err());let mut a=r.clone();a["structured_rep"][0][0]["hidden_attribute"]=json!("bad");assert!(apply(&a,&p,false).is_err());
  let mut a=r.clone();a["structured_rep"][0][0]["x_loc"]=100.into();a["source"]["scene_sha256"]=json!(sha(&a["structured_rep"]).unwrap());assert_eq!(apply(&a,&p,false).unwrap()["status"],"abstain_unsupported_scene_attribute_or_coordinate");
  // Adversarial authored invalid historical-source declarations only.
  // No real rows or source content: pinned source digests alone must not
  // admit a scene impossible under its independently observed bounds.
  for synthetic in [scene([1,0,1],[1,0,1]),scene([8,3,7],[8,7,7])]{
   let mut impossible=request(s,&p,synthetic);impossible["source"]["source_kind"]=json!("caller_attested_grounded_count_observation");impossible["source"]["source_id"]=json!(NLVR_SOURCE);impossible["source"]["artifact_sha256"]=json!(NLVR_ARTIFACT);impossible["source"]["license_sha256"]=json!(NLVR_LICENSE);let withheld=apply(&impossible,&p,false).unwrap();assert_eq!(withheld["status"],"abstain_outside_observed_historical_source_bounds");assert_eq!(withheld["count"],Value::Null);assert_eq!(withheld,apply(&impossible,&p,true).unwrap());
  }
  let mut p2=p.clone();p2["candidates"].as_array_mut().unwrap().push(p["candidates"][0].clone());assert_eq!(apply(&r,&p2,false).unwrap()["status"],"abstain_unresolved_construction");
  let mut p2=p.clone();p2["candidates"][0]["opaque_symbol_sha256"]=json!(raw_sha("numeric-hint"));assert!(apply(&r,&p2,true).is_err());
 }
}
