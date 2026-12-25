//! A9p deterministic authored counterfactual scenes for a caller-supplied
//! count witness. No missing-witness selection, numeral interpretation,
//! semantic-family inference, teacher label, human-source claim or write.
//! Reuses exact production A9n syntax, projection and verifier.
use super::{Res,Store,sha};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::BTreeSet;

const SCHEMA:&str="idea-a9p-count-intervention-v1";
const CONTRACT:&str="nlvr_literal_shape_color_v1";
const SOURCE:&str="a9p-procedural-authored-scene";
const BOXES:usize=3;
const MAX_BOX:usize=8;
const MAX_COUNT:usize=BOXES*MAX_BOX;
const VARIANTS:usize=3;
const SHAPES:[&str;3]=["circle","square","triangle"];
const COLORS:[&str;3]=["Black","Yellow","#0099ff"];
const SIZES:[i64;3]=[10,20,30];
fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn hash_ok(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn prefixed_hash(s:&str,p:&str)->bool{s.strip_prefix(p).is_some_and(hash_ok)}
fn id(b:usize,i:usize)->String{format!("box-{b}-object-{i}")}

#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Request{
 sentence:String,candidate_id:String,construction_id:String,scope:String,
 requested_count:usize,seed_sha256:String,count_witness_sha256:String,
}
impl Request{
 fn refusal(&self)->Option<&'static str>{
  if self.scope!="whole_scene"{return Some("abstain_unsupported_or_unresolved_scope")}
  if self.requested_count>MAX_COUNT{return Some("abstain_outside_declared_count_domain")}
  if !hash_ok(&self.seed_sha256)||!hash_ok(&self.count_witness_sha256)||!prefixed_hash(&self.candidate_id,"natc-")||!prefixed_hash(&self.construction_id,"natc-scope-"){return Some("abstain_invalid_count_witness_seed_or_construction")}
  if self.sentence.is_empty()||self.sentence.len()>1024{return Some("abstain_unsupported_input_size")}
  None
 }
}
#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum Attribute{Shape{value:String},Color{value:String}}
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
struct Filter{shape:String,color:Option<String>}
impl Filter{
 fn checked(attrs:Vec<Attribute>)->Option<Self>{
  let mut shape=None;let mut color=None;
  for a in attrs{match a{Attribute::Shape{value}=>{if shape.is_some()||!SHAPES.contains(&value.as_str()){return None}shape=Some(value)},Attribute::Color{value}=>{if color.is_some()||!COLORS.contains(&value.as_str()){return None}color=Some(value)}}}
  Some(Self{shape:shape?,color})
 }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Object{#[serde(rename="type")]kind:String,color:String,size:i64,x_loc:i64,y_loc:i64}
type Scene=Vec<Vec<Object>>;
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
struct World{scope:&'static str,complete_ids:Vec<String>,members:Vec<String>,complete_membership:bool}
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
struct MathCheck{world:World,box_total_counts:Vec<usize>,box_member_counts:Vec<usize>,nonmember_count:usize,coordinates_in_bounds:bool,nonoverlapping_bounding_boxes:bool}
#[derive(Clone,Debug,PartialEq,Eq)]
struct Planned{scene:Scene,member_ids:BTreeSet<String>,total:usize}

// Deterministic cryptographic-hash counter stream. Purely a generation seed,
// never a learned score/weight or a function of operator spelling/teacher truth.
struct Stream{seed:String,next:u64}
impl Stream{
 fn new(seed:String)->Self{Self{seed,next:0}}
 fn draw(&mut self,n:usize)->usize{debug_assert!(n>0);let block=Sha256::digest(format!("a9p-scene-stream-v1:{}:{}",self.seed,self.next).as_bytes());self.next=self.next.checked_add(1).expect("fixed finite generator draws");let mut x=[0u8;8];x.copy_from_slice(&block[..8]);(u64::from_be_bytes(x)%n as u64)as usize}
 fn shuffle<T>(&mut self,v:&mut[T]){for i in (1..v.len()).rev(){let j=self.draw(i+1);v.swap(i,j)}}
}
fn generator_domain()->Value{json!({"schema":"a9p-procedural-authored-scene-domain-v1","scope":"whole_scene","boxes":BOXES,"max_per_box":MAX_BOX,"max_total":MAX_COUNT,"generated_min_total":BOXES,"min_per_box":1,"variants":VARIANTS,"shape_color_contract":CONTRACT,"position_grid":"three_by_three_spacing34_offset0_to2_bounding_boxes_nonoverlap","seed_stream":"sha256_counter_big_endian_u64_mod_n_fisher_yates_v1","generation_depends_on_operator_surface":false,"historical_human_source":false})}
fn artifact_sha()->Res<String>{sha(&generator_domain())}
fn authored_declaration_sha()->String{raw_sha("a9p-procedural-authored-scenes-v1:no-external-corpus-no-human-source-no-teacher-judgment")}
fn group_id(req:&Request)->Res<String>{
 // All seeds, witness receipts and variants for the same construction/count
 // share one group. Repeated synthetic worlds cannot manufacture independent
 // source groups for the same numeric witness.
 Ok(format!("a9p-group-{}",sha(&(SCHEMA,&req.construction_id,&req.scope,req.requested_count))?))
}
fn generation_seed(req:&Request,index:usize)->Res<String>{
 // Only explicit count and supplied seed/index enter random scene decisions;
 // restrictor is separately applied as supplied local literal fields. Neither
 // syntax wording, witness digest nor construction ID determines total/count.
 sha(&(SCHEMA,&req.seed_sha256,req.requested_count,index))
}
fn planned(req:&Request,filter:&Filter,index:usize)->Res<Planned>{
 if req.requested_count>MAX_COUNT||index>=VARIANTS{return Err("intervention count/index outside generation domain".into())}
 let mut common=Stream::new(sha(&(SCHEMA,&req.seed_sha256,"shared-total-cycle",req.requested_count))?);
 let minimum=req.requested_count.max(BOXES);let total=minimum+(common.draw(MAX_COUNT-minimum+1)+index)%(MAX_COUNT-minimum+1);
 let mut rng=Stream::new(generation_seed(req,index)?);
 let mut distribution=vec![1usize;BOXES];let mut extras=(0..BOXES).flat_map(|b|std::iter::repeat_n(b,MAX_BOX-1)).collect::<Vec<_>>();rng.shuffle(&mut extras);for b in extras.into_iter().take(total-BOXES){distribution[b]+=1;}
 let mut positions=distribution.iter().enumerate().flat_map(|(b,n)|(0..*n).map(move|i|(b,i))).collect::<Vec<_>>();rng.shuffle(&mut positions);let members=positions.into_iter().take(req.requested_count).collect::<BTreeSet<_>>();
 let mut scene=Vec::new();let mut member_ids=BTreeSet::new();
 // Each variant has a distinct x residue modulo 34, including at count24,
 // guaranteeing genuinely different position nuisance values for all three.
 let x_offset=((common.draw(3)+index)%3)as i64;
 for (b,n) in distribution.into_iter().enumerate(){
  let mut grid=(0..9).collect::<Vec<_>>();rng.shuffle(&mut grid);let y_offset=rng.draw(3)as i64;let mut objects=Vec::new();
  for (i,g) in grid.into_iter().take(n).enumerate(){
   let selected=members.contains(&(b,i));let mut shape=filter.shape.clone();let mut color=filter.color.clone().unwrap_or_else(||COLORS[rng.draw(COLORS.len())].into());
   if selected{member_ids.insert(id(b,i));}
   else if let Some(wanted)=filter.color.as_deref(){
    // Include two different false conjunct routes: wrong shape, or correct
    // shape/wrong color. No target count reading or truth label involved.
    if rng.draw(2)==0{let others=SHAPES.iter().filter(|x|**x!=filter.shape.as_str()).copied().collect::<Vec<_>>();shape=others[rng.draw(others.len())].into();color=COLORS[rng.draw(COLORS.len())].into();}
    else{let others=COLORS.iter().filter(|x|**x!=wanted).copied().collect::<Vec<_>>();color=others[rng.draw(others.len())].into();}
   }else{let others=SHAPES.iter().filter(|x|**x!=filter.shape.as_str()).copied().collect::<Vec<_>>();shape=others[rng.draw(others.len())].into();}
   objects.push(Object{kind:shape,color,size:SIZES[rng.draw(SIZES.len())],x_loc:34*(g%3)as i64+x_offset,y_loc:34*(g/3)as i64+y_offset});
  }scene.push(objects);
 }
 Ok(Planned{scene,member_ids,total})
}

// Independent mathematical checker. Does not read planned member positions,
// seed, RNG, operator spelling, expected count or label. Reconstructs every
// source position's identity, full allowed literal tuple and physical bounds.
// This compares the original generated scene, not producer count alone.
fn independent(scene:&Scene,filter:&Filter)->Res<MathCheck>{
 if scene.len()!=BOXES{return Err("intervention must have complete three-box scene".into())}
 let mut u=BTreeSet::new();let mut m=BTreeSet::new();let mut totals=vec![];let mut counts=vec![];
 if scene.iter().any(|b|b.is_empty()||b.len()>MAX_BOX){return Err("intervention box capacity/identity invalid".into())}
 for (b,objects) in scene.iter().enumerate(){
  // Independently check original allowed geometry and literal attribute domain.
  let mut n=0usize;let mut coordinates=BTreeSet::new();
  for (i,o) in objects.iter().enumerate(){
   if !SHAPES.contains(&o.kind.as_str())||!COLORS.contains(&o.color.as_str())||!SIZES.contains(&o.size)||o.x_loc<0||o.y_loc<0||o.x_loc>100-o.size||o.y_loc>100-o.size||!coordinates.insert((o.x_loc,o.y_loc)){return Err("intervention object bounds/identity invalid".into())}
   for prior in &objects[..i]{let separate=o.x_loc>=prior.x_loc+prior.size||prior.x_loc>=o.x_loc+o.size||o.y_loc>=prior.y_loc+prior.size||prior.y_loc>=o.y_loc+o.size;if !separate{return Err("intervention bounding boxes overlap".into())}}
   let object=id(b,i);if !u.insert(object.clone()){return Err("intervention duplicate identity".into())}
   // Explicit finite literal tuple membership; no use of generator's choice.
   let member=match filter.color.as_deref(){Some(c)=>(o.kind.as_str(),o.color.as_str())==(filter.shape.as_str(),c),None=>o.kind.as_str()==filter.shape.as_str()};
   if member{m.insert(object);n+=1;}
  }totals.push(objects.len());counts.push(n);
 }
 if u.len()>MAX_COUNT||m.len()>u.len(){return Err("intervention cardinality outside declared mathematical domain".into())}
 let non=u.len()-m.len();Ok(MathCheck{world:World{scope:"whole_scene",complete_ids:u.into_iter().collect(),members:m.into_iter().collect(),complete_membership:true},box_total_counts:totals,box_member_counts:counts,nonmember_count:non,coordinates_in_bounds:true,nonoverlapping_bounding_boxes:true})
}
fn checked_plan(req:&Request,f:&Filter,index:usize)->Res<(Planned,MathCheck)>{
 let p=planned(req,f,index)?;let w=independent(&p.scene,f)?;
 if w.world.complete_ids.len()!=p.total||w.world.members.len()!=req.requested_count||w.world.members.iter().cloned().collect::<BTreeSet<_>>()!=p.member_ids{return Err("independent generated full identity/count mismatch".into())}
 Ok((p,w))
}

fn choose_filter(req:&Request,proposal:&Value)->Res<Result<Filter,&'static str>>{
 if proposal["schema"]!="idea-a9n-count-syntax-proposals-v1"||proposal["source_sha256"]!=raw_sha(&req.sentence){return Err("intervention syntax source mismatch".into())}
 if proposal["status"]!="syntax_candidates_require_attestation"{return Ok(Err("abstain_unresolved_or_unsupported_whole_scene_syntax"))}
 let Some(candidates)=proposal["candidates"].as_array()else{return Err("invalid syntax envelope".into())};
 if candidates.len()!=1||candidates[0]["candidate_id"]!=req.candidate_id||candidates[0]["construction_id"]!=req.construction_id{return Ok(Err("abstain_requested_construction_not_unique_or_current"))}
 let c=&candidates[0];let pr=&c["projection"];let con=&c["construction"];
 if c["scope"]!="whole_scene"||pr["scope"]!="whole_scene"||con["scope"]!="whole_scene"||pr["membership_contract"]!=CONTRACT||pr["scope_requires_attestation"]!=true{return Ok(Err("abstain_unsupported_or_unresolved_scope"))}
 if c["world_commitment"]!=false||c["source_backed_syntax_only"]!=true||!c["semantic_family"].is_null()||pr["numeric_value_assigned"]!=false||con["outer_numeric_semantics_supplied"]!=false||pr["source_sha256"]!=raw_sha(&req.sentence)||pr["construction_id"]!=req.construction_id||req.candidate_id!=format!("natc-{}",sha(pr)?)||req.construction_id!=format!("natc-scope-{}",sha(con)?){return Err("intervention syntax candidate receipt inconsistent or semantic target supplied".into())}
 let a:Vec<Attribute>=serde_json::from_value(pr["restrictor_attributes"].clone())?;
 Ok(Filter::checked(a).ok_or("abstain_unsupported_literal_membership"))
}
fn build_variant(store:&Store,req:&Request,f:&Filter,index:usize,group:&str,artifact:&str)->Res<Value>{
 let (plan,check)=checked_plan(req,f,index)?;let scene=serde_json::to_value(&plan.scene)?;let scene_sha=sha(&scene)?;let math=serde_json::to_value(&check)?;
 let seed=generation_seed(req,index)?;let row=format!("a9p-row-{}",sha(&(SCHEMA,group,&seed,index,&scene_sha))?);
 let math_sha=sha(&math)?;let plan_sha=sha(&(SCHEMA,index,&seed,&plan.member_ids,plan.total,&scene_sha,&math_sha))?;
 let witness_pin=sha(&(SCHEMA,&req.count_witness_sha256,&req.construction_id,&req.scope,req.requested_count,group))?;
 let attestation_sha=sha(&(SCHEMA,"authored_constructed_complete_scene_stipulated_scope",artifact,group,&row,&plan_sha,&witness_pin,&req.candidate_id,raw_sha(&req.sentence)))?;
 let source=json!({"source_id":SOURCE,"source_kind":"authored_development_control","artifact_sha256":artifact,"license_sha256":authored_declaration_sha(),"row_sha256":raw_sha(&row),"group_sha256":raw_sha(group),"sentence_sha256":raw_sha(&req.sentence),"scene_sha256":scene_sha,"candidate_id":req.candidate_id,"construction_id":req.construction_id,"scope":"whole_scene","membership_contract":CONTRACT,"complete_scene_attested":true,"whole_scene_scope_attested":true,"literal_membership_attested":true,"attestation_sha256":attestation_sha});
 let projection_request=json!({"sentence":req.sentence,"candidate_id":req.candidate_id,"structured_rep":scene,"source":source});
 let projection=store.nat_count_scene_project(projection_request.clone())?;
 if projection["status"]!="conditional_complete_count_world_verified"||projection["count"]!=req.requested_count||projection["world"]!=math["world"]||projection["box_total_counts"]!=math["box_total_counts"]||projection["box_member_counts"]!=math["box_member_counts"]||projection["scene_sha256"]!=scene_sha||projection["construction_id"]!=req.construction_id||projection["measurement_written"]!=false||projection["label_seen"]!=false||projection["numeral_interpreted"]!=false||projection["world_commitment"]!=false{return Err("A9n independent count-scene projection did not match generated exact membership".into())}
 let replay=store.nat_count_scene_verify(projection_request.clone(),projection.clone())?;
 if replay["status"]!="verified_exact_conditional_count_projection"||replay["receipt_id"]!=projection["receipt_id"]||replay["independent_membership_replay"]!=true||replay["measurement_written"]!=false{return Err("A9n projection receipt verification failed".into())}
 let mut variant=json!({"variant_index":index,"generation_seed_sha256":seed,"row_id":row,"presentation_group_id":group,"scene_sha256":scene_sha,"generator_plan_sha256":plan_sha,"count_witness_lineage_sha256":witness_pin,"requested_count":req.requested_count,"independent_mathematical_membership":math,"independent_mathematical_membership_sha256":math_sha,"projection_request":projection_request,"projection_receipt":projection,"projection_verification":replay,"teacher_judgment_required":true,"teacher_judgment_present":false,"human_source_claim":false,"measurement_written":false});
 variant["variant_id"]=json!(format!("a9p-variant-{}",sha(&variant)?));Ok(variant)
}
fn base(req:&Request,request_sha:&str)->Res<Value>{
 let domain=generator_domain();Ok(json!({"schema":SCHEMA,"request_sha256":request_sha,"source_sha256":raw_sha(&req.sentence),"candidate_id":req.candidate_id,"construction_id":req.construction_id,"scope":req.scope,"requested_count":req.requested_count,"count_witness_sha256":req.count_witness_sha256,"count_witness_independently_verified":false,"count_witness_selected_here":false,"seed_sha256":req.seed_sha256,"generator_domain":domain,"generator_domain_sha256":sha(&domain)?,"source_kind":"authored_procedural_intervention","synthetic_source_artifact_sha256":artifact_sha()?,"status":"abstain_unresolved_intervention","variants":[],"independent_mathematical_membership_checked":false,"distinct_scene_variants":0,"synthetic_presentation_groups":0,"independent_human_groups":0,"teacher_judgment_required":false,"teacher_judgment_acquired":false,"teacher_label_inferred":false,"target_program_selected":false,"numeral_interpreted":false,"human_semantics_acquired":false,"human_source_authenticated":false,"world_commitment":false,"measurement_written":false,"graph_written":false}))
}
fn complete_id(mut v:Value)->Res<Value>{let h=sha(&v)?;v["intervention_id"]=json!(format!("a9p-intervention-{h}"));Ok(v)}
impl Store{
 pub fn nat_count_intervention_generate(&self,request:Value)->Res<Value>{
  if serde_json::to_vec(&request)?.len()>128*1024{return Err("intervention request resource limit".into())}
  let req:Request=serde_json::from_value(request.clone())?;let mut out=base(&req,&sha(&request)?)?;
  if let Some(reason)=req.refusal(){out["status"]=json!(reason);return complete_id(out)}
  let p=self.nat_count_syntax_propose(&req.sentence)?;out["syntax_envelope_sha256"]=json!(sha(&p)?);
  let filter=match choose_filter(&req,&p)?{Ok(f)=>f,Err(reason)=>{out["status"]=json!(reason);return complete_id(out)}};
  let group=group_id(&req)?;let artifact=artifact_sha()?;let mut variants=Vec::new();let mut unique=BTreeSet::new();
  for index in 0..VARIANTS{let v=build_variant(self,&req,&filter,index,&group,&artifact)?;let d=v["scene_sha256"].as_str().ok_or("generated scene digest absent")?;if !unique.insert(d.to_owned()){return Err("duplicate counterfactual scene variant".into())}variants.push(v);}
  out["status"]=json!("authored_count_intervention_ready_for_separate_teacher");out["teacher_judgment_required"]=json!(true);out["variants"]=json!(variants);out["independent_mathematical_membership_checked"]=json!(true);out["distinct_scene_variants"]=json!(VARIANTS);out["synthetic_presentation_groups"]=json!(1);out["presentation_group_id"]=json!(group);out["variants_are_correlated_one_group"]=json!(true);out["filter"]=json!(filter);
  complete_id(out)
 }
 pub fn nat_count_intervention_verify(&self,request:Value,claim:Value)->Res<Value>{
  if serde_json::to_vec(&claim)?.len()>512*1024{return Err("intervention receipt resource limit".into())}
  // Exact deterministic recipe replay includes independent mathematical
  // checks and production A9n verified source/receipt replay for every scene.
  let expected=self.nat_count_intervention_generate(request)?;
  if claim!=expected{return Err("exact count intervention replay mismatch".into())}
  let ready=expected["status"]=="authored_count_intervention_ready_for_separate_teacher";
  Ok(json!({"status":if ready{"verified_exact_authored_count_intervention"}else{"verified_exact_count_intervention_refusal"},"intervention_id":expected["intervention_id"],"request_sha256":expected["request_sha256"],"independent_mathematical_membership_replay":ready,"scene_projection_replayed":ready,"refusal_is_not_false":!ready,"teacher_judgment_acquired":false,"teacher_label_inferred":false,"human_semantics_acquired":false,"world_commitment":false,"measurement_written":false,"graph_written":false}))
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 fn req(n:usize,seed:&str)->Request{Request{sentence:"a9p-authored-opaque-frame".into(),candidate_id:format!("natc-{}",raw_sha("a9p-authored-candidate")),construction_id:format!("natc-scope-{}",raw_sha("a9p-authored-construction")),scope:"whole_scene".into(),requested_count:n,seed_sha256:raw_sha(seed),count_witness_sha256:raw_sha("a9p-authored-count-witness")}}
 #[test] fn exact_all_25_counts_all_literal_filters_and_variant_geometry(){
  let mut checked=0;for shape in SHAPES{for color in [None,Some(COLORS[0]),Some(COLORS[1]),Some(COLORS[2])]{let filter=Filter{shape:shape.into(),color:color.map(str::to_owned)};
   for seed in ["a9p-authored-seed-alpha","a9p-authored-seed-beta","a9p-authored-seed-gamma"]{for count in 0..=MAX_COUNT{
    let r=req(count,seed);let mut distinct=BTreeSet::new();let mut offsets=BTreeSet::new();
    for i in 0..VARIANTS{let(p,w)=checked_plan(&r,&filter,i).unwrap();assert_eq!(p,planned(&r,&filter,i).unwrap());assert_eq!(w.world.members.len(),count);assert_eq!(w.world.complete_ids.len(),p.total);assert!(p.total>=count.max(3)&&p.total<=24);assert_eq!(w.box_total_counts.iter().sum::<usize>(),p.total);assert_eq!(w.box_member_counts.iter().sum::<usize>(),count);assert_eq!(w.nonmember_count+count,p.total);assert!(w.coordinates_in_bounds&&w.nonoverlapping_bounding_boxes);assert!(distinct.insert(sha(&serde_json::to_value(&p.scene).unwrap()).unwrap()));assert!(offsets.insert(p.scene[0][0].x_loc%34));checked+=1;}
    assert_eq!(distinct.len(),3);assert_eq!(offsets.len(),3);
   }}
  }}assert_eq!(checked,2700);
 }
 #[test] fn explicit_count_not_operator_spelling_and_no_group_laundering(){
  let f=Filter{shape:"circle".into(),color:Some("Yellow".into())};let a=req(7,"a9p-authored-seed-invariance");let mut changed=a.clone();changed.sentence="a9p-different-authored-opaque-frame".into();changed.candidate_id=format!("natc-{}",raw_sha("a9p-authored-different-candidate"));changed.construction_id=format!("natc-scope-{}",raw_sha("a9p-authored-different-construction"));changed.count_witness_sha256=raw_sha("a9p-authored-other-witness");
  for i in 0..VARIANTS{assert_eq!(planned(&a,&f,i).unwrap(),planned(&changed,&f,i).unwrap());}
  assert_ne!(group_id(&a).unwrap(),group_id(&changed).unwrap());
  let mut same=a.clone();same.seed_sha256=raw_sha("a9p-authored-seed-other");same.count_witness_sha256=raw_sha("a9p-authored-other-witness");assert_eq!(group_id(&a).unwrap(),group_id(&same).unwrap());
  same.requested_count=8;assert_ne!(group_id(&a).unwrap(),group_id(&same).unwrap());
 }
 #[test] fn independent_membership_identity_and_geometry_tamper_controls(){
  let f=Filter{shape:"triangle".into(),color:None};let r=req(3,"a9p-authored-seed-tamper");let(p,w)=(0..VARIANTS).map(|i|checked_plan(&r,&f,i).unwrap()).find(|(p,_)|p.total>3).unwrap();let mut altered=p.scene.clone();let mut selected=None;let mut excluded=None;
  for (b,objects) in altered.iter().enumerate(){for(i,o)in objects.iter().enumerate(){if o.kind==f.shape{selected=Some((b,i))}else{excluded=Some((b,i))}}}
  let (b,i)=selected.unwrap();let(c,j)=excluded.unwrap();let non=altered[c][j].kind.clone();altered[b][i].kind=non;altered[c][j].kind=f.shape.clone();let a=independent(&altered,&f).unwrap();assert_eq!(a.world.members.len(),w.world.members.len());assert_ne!(a.world.members,w.world.members);
  let mut broken=p.scene.clone();let box_index=broken.iter().position(|b|b.len()>1).unwrap();let x=broken[box_index][0].x_loc;let y=broken[box_index][0].y_loc;broken[box_index][1].x_loc=x;broken[box_index][1].y_loc=y;assert!(independent(&broken,&f).is_err());
  let mut broken=p.scene.clone();broken.pop();assert!(independent(&broken,&f).is_err());let mut broken=p.scene.clone();broken[0][0].size=99;assert!(independent(&broken,&f).is_err());
 }
 #[test] fn strict_count_witness_scope_and_no_label_fields(){
  let r=req(0,"a9p-authored-seed-strict");assert!(r.refusal().is_none());let mut wrong=r.clone();wrong.scope="box_relative".into();assert_eq!(wrong.refusal(),Some("abstain_unsupported_or_unresolved_scope"));wrong=r.clone();wrong.requested_count=25;assert_eq!(wrong.refusal(),Some("abstain_outside_declared_count_domain"));wrong=r.clone();wrong.count_witness_sha256="unknown".into();assert_eq!(wrong.refusal(),Some("abstain_invalid_count_witness_seed_or_construction"));
  let v=serde_json::to_value(&r).unwrap();for key in ["truth","teacher_judgment","target_formula","numeral_value","label","hidden_scene"]{let mut a=v.clone();a[key]=json!(true);assert!(serde_json::from_value::<Request>(a).is_err());}
  assert!(Filter::checked(vec![Attribute::Shape{value:"tower".into()}]).is_none());assert!(Filter::checked(vec![Attribute::Color{value:"Yellow".into()}]).is_none());assert!(Filter::checked(vec![Attribute::Shape{value:"circle".into()},Attribute::Shape{value:"triangle".into()}]).is_none());
 }
}
