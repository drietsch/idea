//! A9p query-style complete-world projection. Counts objects only under a
//! separately attested literal restrictor contract; never interprets answer
//! tokens, opens corpus labels, or writes a measurement. Human-source intake
//! stays blocked until an independently reviewed source-specific adapter exists.
use super::{Res,Store,sha};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};
const SCHEMA:&str="idea-a9p-count-question-scene-projection-v1";
const DOMAIN:usize=24;
pub(super) const QUESTION_CONTRACT:&str="clevr_literal_shape_color_v1";
fn raw(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn hash(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn ident(s:&str)->bool{!s.is_empty()&&s.len()<=90&&s.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'-'|b'_'|b'.'))}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Object{shape:String,color:String,size:String,material:String}
impl Object{fn well_formed(&self)->bool{matches!(self.shape.as_str(),"cube"|"sphere"|"cylinder")&&matches!(self.color.as_str(),"gray"|"red"|"blue"|"green"|"brown"|"purple"|"cyan"|"yellow")&&matches!(self.size.as_str(),"small"|"large")&&matches!(self.material.as_str(),"rubber"|"metal")}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum Attribute{Shape{value:String},Color{value:String}}
fn attrs_ok(a:&[Attribute])->bool{let kinds=a.iter().filter(|x|matches!(x,Attribute::Shape{..})).count();kinds<=1&&a.len()<=2&&a.iter().filter(|x|matches!(x,Attribute::Color{..})).count()<=1&&a.iter().all(|x|match x{Attribute::Shape{value}=>matches!(value.as_str(),"cube"|"sphere"|"cylinder"),Attribute::Color{value}=>matches!(value.as_str(),"gray"|"red"|"blue"|"green"|"brown"|"purple"|"cyan"|"yellow")})}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Source{source_id:String,source_kind:String,artifact_sha256:String,license_sha256:String,row_sha256:String,group_sha256:String,question_sha256:String,objects_sha256:String,source_scene_sha256:String,candidate_id:String,construction_id:String,scope:String,membership_contract:String,complete_scene_attested:bool,whole_scene_scope_attested:bool,literal_membership_attested:bool,attestation_sha256:String}
impl Source{fn valid(&self)->bool{ident(&self.source_id)&&self.source_id.starts_with("authored-a9p-")&&self.source_kind=="authored_development_control"&&self.artifact_sha256!=super::a9n_count_grounded::NLVR_ARTIFACT&&self.license_sha256!=super::a9n_count_grounded::NLVR_LICENSE&&[&self.artifact_sha256,&self.license_sha256,&self.row_sha256,&self.group_sha256,&self.question_sha256,&self.objects_sha256,&self.source_scene_sha256,&self.attestation_sha256].into_iter().all(|s|hash(s))}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Request{question:String,candidate_id:String,objects:Vec<Object>,source:Source}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct World{scope:String,complete_ids:Vec<String>,members:Vec<String>,nonmembers:Vec<String>,complete_membership:bool}
fn ids(x:&BTreeSet<usize>)->Vec<String>{x.iter().map(|i|format!("object-{i:02}")).collect()}
fn world(all:&BTreeSet<usize>,members:&BTreeSet<usize>)->World{World{scope:"whole_scene".into(),complete_ids:ids(all),members:ids(members),nonmembers:ids(&all.difference(members).copied().collect()),complete_membership:true}}
fn direct(o:&[Object],attrs:&[Attribute])->World{let all=(0..o.len()).collect::<BTreeSet<_>>();let members=o.iter().enumerate().filter(|(_,v)|attrs.iter().all(|a|match a{Attribute::Shape{value}=>v.shape==*value,Attribute::Color{value}=>v.color==*value})).map(|(i,_)|i).collect::<BTreeSet<_>>();world(&all,&members)}
fn indexed(o:&[Object],attrs:&[Attribute])->World{let mut all=BTreeSet::new();let mut shapes:BTreeMap<&str,BTreeSet<usize>>=BTreeMap::new();let mut colors:BTreeMap<&str,BTreeSet<usize>>=BTreeMap::new();for(i,v)in o.iter().enumerate(){all.insert(i);shapes.entry(&v.shape).or_default().insert(i);colors.entry(&v.color).or_default().insert(i);}let mut members=all.clone();for a in attrs{let selected=match a{Attribute::Shape{value}=>shapes.get(value.as_str()),Attribute::Color{value}=>colors.get(value.as_str())};members=selected.map(|s|members.intersection(s).copied().collect()).unwrap_or_default();}world(&all,&members)}
fn parse(v:&Value)->Res<Request>{let r:Request=serde_json::from_value(v.clone())?;if r.question.is_empty()||r.question.len()>1024||!ident(&r.candidate_id)||r.objects.len()>DOMAIN+1{return Err("question scene request resource or identity limit".into())}Ok(r)}
fn project(r:&Request,p:&Value,independent:bool)->Res<Value>{
 let question_hash=raw(&r.question);let scene_hash=sha(&serde_json::to_value(&r.objects)?)?;let request_hash=sha(&serde_json::to_value(r)?)?;let mut result=json!({"schema":SCHEMA,"request_sha256":request_hash,"question_sha256":question_hash,"objects_sha256":scene_hash,"candidate_id":r.candidate_id,"syntax_envelope_sha256":sha(p)?,"source_attestation_sha256":sha(&serde_json::to_value(&r.source)?)?,"status":"abstain_unresolved_or_unsupported_question_syntax","world":null,"count":null,"membership_contract":QUESTION_CONTRACT,"source_identity_independently_verified":false,"source_completeness_independently_verified":false,"human_scope_verified":false,"human_semantics_acquired":false,"answer_token_interpreted":false,"label_seen":false,"world_commitment":false,"measurement_written":false,"independent_membership_replay":false});
 let admitted=(||->Res<Result<(),&'static str>>{
  if !r.source.valid(){return Ok(Err("abstain_unqualified_source_kind"))}
  if p["schema"]!="idea-a9p-count-question-syntax-proposals-v1"||p["source_sha256"]!=question_hash{return Err("question syntax source/receipt mismatch".into())}
  if p["status"]!="syntax_candidates_require_attestation"{return Ok(Err("abstain_unresolved_or_unsupported_question_syntax"))}
  let Some(cs)=p["candidates"].as_array()else{return Err("malformed question syntax envelope".into())};if cs.len()!=1||cs[0]["candidate_id"]!=r.candidate_id{return Ok(Err("abstain_unresolved_question_construction"))}
  let c=&cs[0];let pr=&c["projection"];let Some(cid)=c["construction_id"].as_str()else{return Err("question construction ID missing".into())};
  if cid!=format!("natq-scope-{}",sha(&c["construction"])?)||r.candidate_id!=format!("natq-{}",sha(pr)?)||pr["source_sha256"]!=question_hash||pr["construction_id"]!=cid||c["source_backed_syntax_only"]!=true||c["candidate_selected"]!=false||c["world_commitment"]!=false||!c["answer"].is_null(){return Err("exact question candidate/projection digest mismatch".into())}
  if c["scope"]!="whole_scene"||pr["scope"]!="whole_scene"||pr["scope_requires_attestation"]!=true||pr["membership_contract"]!=QUESTION_CONTRACT{return Ok(Err("abstain_unsupported_scope_or_membership_contract"))}
  if r.source.question_sha256!=question_hash||r.source.objects_sha256!=scene_hash||r.source.candidate_id!=r.candidate_id||r.source.construction_id!=cid||r.source.scope!="whole_scene"||r.source.membership_contract!=QUESTION_CONTRACT{return Ok(Err("abstain_source_lineage_mismatch"))}
  if !r.source.complete_scene_attested||!r.source.whole_scene_scope_attested||!r.source.literal_membership_attested{return Ok(Err("abstain_missing_source_or_scope_attestation"))}
  let attrs=serde_json::from_value::<Vec<Attribute>>(pr["restrictor_attributes"].clone());let Ok(attrs)=attrs else{return Ok(Err("abstain_unsupported_literal_membership"))};if !attrs_ok(&attrs){return Ok(Err("abstain_unsupported_literal_membership"))}let generic=!attrs.iter().any(|a|matches!(a,Attribute::Shape{..}));if pr["generic_all_present_objects_contract"]!=generic{return Ok(Err("abstain_unsupported_literal_membership"))}
  if r.objects.len()>DOMAIN||r.objects.iter().any(|o|!o.well_formed()){return Ok(Err("abstain_outside_supplied_question_scene_domain"))}
  let w1=direct(&r.objects,&attrs);let w2=indexed(&r.objects,&attrs);if w1!=w2{return Err("independent question membership divergence".into())}let w=if independent{w2}else{w1};
  result["status"]=json!("conditional_complete_question_count_world_verified");result["world"]=json!(w);result["count"]=json!(w.members.len());result["construction_id"]=json!(cid);result["syntax_projection_sha256"]=json!(sha(pr)?);result["independent_membership_replay"]=json!(true);Ok(Ok(()))
 })()?;if let Err(reason)=admitted{result["status"]=json!(reason)}let id=format!("a9p-qscene-{}",sha(&result)?);result["receipt_id"]=json!(id);Ok(result)
}
impl Store{
 pub fn nat_count_question_scene_project(&self,request:Value)->Res<Value>{let r=parse(&request)?;let p=self.nat_count_question_syntax_propose(&r.question)?;project(&r,&p,false)}
 pub fn nat_count_question_scene_verify(&self,request:Value,receipt:Value)->Res<Value>{let r=parse(&request)?;let p=self.nat_count_question_syntax_propose(&r.question)?;let exact=project(&r,&p,true)?;if exact!=receipt{return Err("exact question scene receipt mismatch".into())}let did=exact["status"]=="conditional_complete_question_count_world_verified";Ok(json!({"status":if did{"verified_exact_conditional_question_count_projection"}else{"verified_exact_question_count_refusal"},"receipt_id":exact["receipt_id"],"request_sha256":exact["request_sha256"],"independent_membership_replay":did,"label_seen":false,"human_semantics_acquired":false,"world_commitment":false,"measurement_written":false}))}
}
#[cfg(test)]mod tests{use super::*;
 fn o(shape:&str,color:&str)->Object{Object{shape:shape.into(),color:color.into(),size:"small".into(),material:"rubber".into()}}
 #[test]fn complete_positional_membership_and_independent_indexes(){let os=vec![o("cube","red"),o("cube","red"),o("sphere","red"),o("cube","blue")];let a=vec![Attribute::Shape{value:"cube".into()},Attribute::Color{value:"red".into()}];assert!(attrs_ok(&a));let p=direct(&os,&a);assert_eq!(p,indexed(&os,&a));assert_eq!(p.members,vec!["object-00","object-01"]);assert_eq!(p.nonmembers,vec!["object-02","object-03"]);assert_eq!(direct(&os,&[]).members.len(),4);assert_eq!(direct(&[],&[]),indexed(&[],&[]));assert!(attrs_ok(&[Attribute::Color{value:"red".into()}]));assert!(attrs_ok(&[]));assert!(!attrs_ok(&[Attribute::Shape{value:"cube".into()},Attribute::Shape{value:"sphere".into()}]));}
 #[test]fn attested_scene_replay_blocks_human_kind_scope_and_label_fields(){let q="How many objects are there?";let con=json!({"schema":"authored_question_projection_fixture","scope":"whole_scene"});let cid=format!("natq-scope-{}",sha(&con).unwrap());let pr=json!({"scope":"whole_scene","scope_requires_attestation":true,"membership_contract":QUESTION_CONTRACT,"source_sha256":raw(q),"construction_id":cid,"generic_all_present_objects_contract":true,"restrictor_attributes":[]});let cand=format!("natq-{}",sha(&pr).unwrap());let p=json!({"schema":"idea-a9p-count-question-syntax-proposals-v1","source_sha256":raw(q),"status":"syntax_candidates_require_attestation","candidates":[{"candidate_id":cand,"construction_id":cid,"scope":"whole_scene","construction":con,"projection":pr,"source_backed_syntax_only":true,"candidate_selected":false,"world_commitment":false,"answer":null}]});let objects=vec![o("cube","red"),o("sphere","blue")];let source=Source{source_id:"authored-a9p-fixture".into(),source_kind:"authored_development_control".into(),artifact_sha256:raw("fixture"),license_sha256:raw("fixture-license"),row_sha256:raw("row"),group_sha256:raw("group"),question_sha256:raw(q),objects_sha256:sha(&serde_json::to_value(&objects).unwrap()).unwrap(),source_scene_sha256:raw("scene"),candidate_id:cand.clone(),construction_id:cid.clone(),scope:"whole_scene".into(),membership_contract:QUESTION_CONTRACT.into(),complete_scene_attested:true,whole_scene_scope_attested:true,literal_membership_attested:true,attestation_sha256:raw("attestation")};let r=Request{question:q.into(),candidate_id:cand,objects,source};let a=project(&r,&p,false).unwrap();assert_eq!(a,project(&r,&p,true).unwrap());assert_eq!(a["count"],2);assert_eq!(a["human_semantics_acquired"],false);let mut h=r.clone();h.source.source_kind="caller_attested_grounded_count_answer".into();assert_eq!(project(&h,&p,false).unwrap()["status"],"abstain_unqualified_source_kind");h=r.clone();h.source.whole_scene_scope_attested=false;assert_eq!(project(&h,&p,false).unwrap()["status"],"abstain_missing_source_or_scope_attestation");let mut v=serde_json::to_value(&r).unwrap();v["label"]=json!(true);assert!(parse(&v).is_err());}

}
