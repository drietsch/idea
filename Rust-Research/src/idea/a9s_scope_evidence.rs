//! A9s scope-neutral raw scene evidence adapter. Reads current real A8
//! Store witness records/artifacts, never accepts target syntax/semantic scope
//! or labels. A8 authenticates replay/packet bytes, not external sensor truth.
//! No graph writes; no source authentication or human semantic admission.
use super::{Res,Store,sha,valid_id};
use super::evidence::{Assessment,Entity,Event,Extent,Record as ERecord,RecordId,Status,Time,Truth,World};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const SCHEMA:&str="idea-a9s-scope-neutral-evidence-v1";
const PACKET:&str="idea-a9s-scope-neutral-observation-packet-v1";
const EVENT:&str="a9s-scope-neutral-scene-observation";
const MAX_OBJECTS:usize=24;
const MAX_GROUPS:usize=16;
const MAX_PACKETS:usize=32;
const MAX_LEDGER_ROWS:usize=512;
const MAX_PACKET_BYTES:usize=128*1024;
type Ids=BTreeSet<String>;
fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn hash_ok(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn id(s:&str)->Res<()>{valid_id(s)?;if s.len()>96||!s.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'-'|b'_'|b'.')){return Err("scope evidence identifier invalid".into())}Ok(())}
fn ids(xs:&[String],max:usize)->Res<Ids>{
 if xs.len()>max{return Err("scope identity list bound".into())}
 let mut s=Ids::new();for x in xs{id(x)?;if !s.insert(x.clone()){return Err("duplicate scope identity".into())}}Ok(s)
}
fn sorted(s:&Ids)->Vec<String>{s.iter().cloned().collect()}
fn string_value(s:&str)->bool{!s.is_empty()&&s.len()<=64&&s.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'-'|b'_'|b'.'|b'#'))}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Literal{shape:Option<String>,color:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Request{
 ledger:String,world:String,scene_id:String,observer_id:String,time_id:String,
 context_sha256:String,raw_scene_sha256:String,literal:Literal,
}
impl Request{
 fn validate(&self)->Res<()>{
  for v in [&self.ledger,&self.world,&self.scene_id,&self.observer_id,&self.time_id]{id(v)?;}
  if !self.ledger.starts_with("a9s-scope-"){return Err("dedicated scope-neutral evidence ledger required".into())}
  if !hash_ok(&self.context_sha256)||!hash_ok(&self.raw_scene_sha256)||[&self.literal.shape,&self.literal.color].into_iter().flatten().any(|x|!string_value(x)){return Err("scope source context/literal invalid".into())}Ok(())
 }
 fn event(&self)->Event{Event{world:World(self.world.clone()),predicate:EVENT.into(),agent:Entity(self.scene_id.clone()),theme:Entity(format!("context-{}",self.context_sha256)),time:Time(self.time_id.clone()),recipient:Some(Entity(self.observer_id.clone()))}}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct NlvrObject{#[serde(rename="type")]kind:String,color:String,size:i64,x_loc:i64,y_loc:i64}
impl NlvrObject{fn valid(&self)->bool{matches!(self.kind.as_str(),"circle"|"triangle"|"square")&&matches!(self.color.as_str(),"Black"|"Yellow"|"#0099ff")&&matches!(self.size,10|20|30)&&self.x_loc>=0&&self.y_loc>=0&&self.x_loc<=100-self.size&&self.y_loc<=100-self.size}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct ClevrObject{shape:String,color:String,size:String,material:String}
impl ClevrObject{fn valid(&self)->bool{matches!(self.shape.as_str(),"cube"|"sphere"|"cylinder")&&matches!(self.color.as_str(),"gray"|"red"|"blue"|"green"|"brown"|"purple"|"cyan"|"yellow")&&matches!(self.size.as_str(),"small"|"large")&&matches!(self.material.as_str(),"rubber"|"metal")}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum Layout{
 NlvrBoxPosition{structured_rep:Vec<Vec<NlvrObject>>},
 ClevrFlatPosition{objects:Vec<ClevrObject>},
 ExplicitIdentities{object_ids:Vec<String>,box_ids:Vec<String>},
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum BoxAssignment{Box{id:String},OutsideKnownBoxes}
#[derive(Clone,Debug,PartialEq,Eq)]
struct LayoutField{shape:Option<String>,color:Option<String>,box_assignment:Option<BoxAssignment>}
#[derive(Clone,Debug,PartialEq,Eq)]
struct LayoutInfo{objects:BTreeMap<String,LayoutField>,boxes:Ids,boxes_complete:bool}
impl Layout{
 fn hash(&self)->Res<String>{
  // Exact canonical raw source layout hash for the old A9n/A9p array
  // contracts. No target sentence/whole_scene attestation enters this digest.
  let v=match self{Self::NlvrBoxPosition{structured_rep}=>serde_json::to_value(structured_rep)?,
   Self::ClevrFlatPosition{objects}=>serde_json::to_value(objects)?,
   Self::ExplicitIdentities{object_ids,box_ids}=>json!({"object_ids":object_ids,"box_ids":box_ids})};sha(&v)
 }
 fn decode(&self)->Res<LayoutInfo>{
  let mut out=LayoutInfo{objects:BTreeMap::new(),boxes:Ids::new(),boxes_complete:false};
  match self{
   Self::NlvrBoxPosition{structured_rep}=>{
    if structured_rep.len()!=3||structured_rep.iter().map(Vec::len).sum::<usize>()>MAX_OBJECTS||structured_rep.iter().any(|v|v.len()>8){return Err("NLVR layout bound".into())}
    out.boxes_complete=true;
    for (b,objects) in structured_rep.iter().enumerate(){
     let box_id=format!("box-{b}");out.boxes.insert(box_id.clone());
     let mut pos=BTreeSet::new();
     for (i,o) in objects.iter().enumerate(){
      if !o.valid()||!pos.insert((o.x_loc,o.y_loc)){return Err("NLVR literal layout invalid or duplicate position".into())}
      out.objects.insert(format!("box-{b}-object-{i}"),LayoutField{shape:Some(o.kind.clone()),color:Some(o.color.clone()),box_assignment:Some(BoxAssignment::Box{id:box_id.clone()})});
     }
    }
   }
   Self::ClevrFlatPosition{objects}=>{
    if objects.len()>MAX_OBJECTS||objects.iter().any(|o|!o.valid()){return Err("CLEVR literal layout invalid/bound".into())}
    for(i,o)in objects.iter().enumerate(){out.objects.insert(format!("object-{i:02}"),LayoutField{shape:Some(o.shape.clone()),color:Some(o.color.clone()),box_assignment:None});}
   }
   Self::ExplicitIdentities{object_ids,box_ids}=>{
    out.boxes=ids(box_ids,MAX_OBJECTS)?; // declared IDs, not completeness.
    for x in ids(object_ids,MAX_OBJECTS)?{out.objects.insert(x,LayoutField{shape:None,color:None,box_assignment:None});}
   }
  }Ok(out)
 }
 fn literal_valid(&self,l:&Literal)->bool{
  let sh=l.shape.as_deref();let co=l.color.as_deref();
  match self{
   Self::NlvrBoxPosition{..}=>sh.is_none_or(|x|matches!(x,"circle"|"triangle"|"square"))&&co.is_none_or(|x|matches!(x,"Black"|"Yellow"|"#0099ff")),
   Self::ClevrFlatPosition{..}=>sh.is_none_or(|x|matches!(x,"cube"|"sphere"|"cylinder"))&&co.is_none_or(|x|matches!(x,"gray"|"red"|"blue"|"green"|"brown"|"purple"|"cyan"|"yellow")),
   Self::ExplicitIdentities{..}=>sh.is_none_or(string_value)&&co.is_none_or(string_value),
  }
 }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Lineage{source_id:String,source_kind:String,artifact_sha256:String,license_sha256:String,row_sha256:String,group_sha256:String,authority_receipt_sha256:String}
impl Lineage{
 fn validate(&self)->Res<()>{
  id(&self.source_id)?;
  if !matches!(self.source_kind.as_str(),"authored_development_control"|"caller_attested_operational_observation")||
    [&self.artifact_sha256,&self.license_sha256,&self.row_sha256,&self.group_sha256,&self.authority_receipt_sha256].into_iter().any(|x|!hash_ok(x)){
   return Err("unqualified scope observation source lineage".into())
  }Ok(())
 }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Inventory{complete:bool,present_ids:Vec<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct ObjectClaim{object_id:String,exists:Option<bool>,shape:Option<String>,color:Option<String>,visible:Option<bool>,box_assignment:Option<BoxAssignment>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct MemberClaim{object_id:String,member:bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct GroupClaim{group_id:String,complete_member_ids:Option<Vec<String>>,memberships:Vec<MemberClaim>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct ReferenceClaim{complete:bool,candidates:Vec<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Packet{
 schema:String,world:String,scene_id:String,observer_id:String,time_id:String,
 context_sha256:String,raw_scene_sha256:String,lineage:Lineage,layout:Layout,
 inventory:Option<Inventory>,objects:Vec<ObjectClaim>,groups:Vec<GroupClaim>,
 complete_box_catalog:Option<Vec<String>>,box_reference:Option<ReferenceClaim>,group_reference:Option<ReferenceClaim>,
}
impl Packet{
 fn validate(&self,r:&Request,layout:&LayoutInfo)->Res<()>{
  self.lineage.validate()?;
  if self.schema!=PACKET||self.world!=r.world||self.scene_id!=r.scene_id||self.observer_id!=r.observer_id||self.time_id!=r.time_id||
   self.context_sha256!=r.context_sha256||self.raw_scene_sha256!=r.raw_scene_sha256||self.layout.hash()?!=r.raw_scene_sha256||!self.layout.literal_valid(&r.literal){
   return Err("exact neutral scene/source identity, context or literal contract mismatch".into())
  }
  let all=layout.objects.keys().cloned().collect::<Ids>();
  let in_all=|v:&[String]|->Res<Ids>{let s=ids(v,MAX_OBJECTS)?;if !s.is_subset(&all){return Err("foreign object in scope observation".into())}Ok(s)};
  if let Some(i)=&self.inventory{in_all(&i.present_ids)?;}
  in_all(&self.objects.iter().map(|o|o.object_id.clone()).collect::<Vec<_>>())?;
  for o in &self.objects{
   if [&o.shape,&o.color].into_iter().flatten().any(|s|!string_value(s)){return Err("invalid literal attribute".into())}
   if let Some(BoxAssignment::Box{id:b})=&o.box_assignment{id(b)?;}
  }
  ids(&self.groups.iter().map(|g|g.group_id.clone()).collect::<Vec<_>>(),MAX_GROUPS)?;
  for g in &self.groups{
   if let Some(m)=&g.complete_member_ids{in_all(m)?;}
   in_all(&g.memberships.iter().map(|m|m.object_id.clone()).collect::<Vec<_>>())?;
  }
  if let Some(b)=&self.complete_box_catalog{ids(b,MAX_OBJECTS)?;}
  if let Some(b)=&self.box_reference{ids(&b.candidates,MAX_OBJECTS)?;}
  if let Some(g)=&self.group_reference{ids(&g.candidates,MAX_GROUPS)?;}
  Ok(())
 }
}

// Each support preserves exact current A8 observation ordinal. Values with
// multiple different witnesses do not become counts, votes, or weights.
type Facts<T>=BTreeMap<T,BTreeSet<usize>>;
fn add<T:Ord>(f:&mut Facts<T>,v:T,i:usize){f.entry(v).or_default().insert(i);}
fn one<T:Ord>(f:&Facts<T>)->Option<&T>{if f.len()==1{f.keys().next()}else{None}}
fn conflict<T:Ord>(f:&Facts<T>)->bool{f.len()>1}
fn fact_json<T:Ord+Serialize>(f:&Facts<T>)->Value{
 json!({"status":if f.is_empty(){"unknown"}else if f.len()==1{"known"}else{"conflict"},
 "alternatives":f.iter().map(|(value,support)|json!({"value":value,"observation_indices":support})).collect::<Vec<_>>()})
}
#[derive(Default)]
struct ObjFacts{exists:Facts<bool>,shape:Facts<String>,color:Facts<String>,visible:Facts<bool>,location:Facts<BoxAssignment>}
#[derive(Default)]
struct GroupFacts{complete:Facts<Vec<String>>,members:BTreeMap<String,Facts<bool>>}
#[derive(Default)]
struct Refs{complete:Facts<Vec<String>>,partial:Facts<String>}
impl Refs{
 fn add(&mut self,c:&ReferenceClaim,i:usize){
  if c.complete{let mut v=c.candidates.clone();v.sort();add(&mut self.complete,v,i)}
  else{for x in &c.candidates{add(&mut self.partial,x.clone(),i)}}
 }
 fn resolved(&self)->Option<&String>{
  let v=one(&self.complete)?;
  if v.len()!=1||self.partial.keys().any(|x|!v.contains(x)){return None}v.first()
 }
 fn contradicted(&self)->bool{conflict(&self.complete)||one(&self.complete).is_some_and(|v|self.partial.keys().any(|x|!v.contains(x)))}
 fn json(&self)->Value{
  let complete=one(&self.complete);
  json!({"status":if self.contradicted(){"conflict"}else if self.resolved().is_some(){"unique_attested_candidate"}else if complete.is_some_and(|x|x.len()>1){"ambiguous"}else{"unresolved"},
  "complete_candidate_sets":fact_json(&self.complete),"partial_candidates":self.partial.iter().map(|(value,support)|json!({"candidate_id":value,"observation_indices":support})).collect::<Vec<_>>(),"unique_attested_candidate_id":self.resolved()})
 }
}

#[derive(Clone)]
struct Witness{index:usize,packet:Packet,source_index:usize,source_record_sha256:String,observation_sha256:String,packet_sha256:String}
impl Witness{fn report(&self)->Value{json!({"observation_index":self.index,"source_index":self.source_index,"source_record_sha256":self.source_record_sha256,"observation_sha256":self.observation_sha256,"packet_sha256":self.packet_sha256,"lineage":self.packet.lineage})}}
fn project(r:&Request,w:&[Witness])->Res<Value>{
 let first=w.first().ok_or("no current positive scope packet")?;
 let layout=first.packet.layout.decode()?;
 let mut objs:BTreeMap<String,ObjFacts>=layout.objects.keys().map(|x|(x.clone(),ObjFacts::default())).collect();
 let mut groups=BTreeMap::<String,GroupFacts>::new();
 let mut inventory=Facts::<Vec<String>>::new();
 let mut box_catalog=Facts::<Vec<String>>::new();
 let mut boxes=layout.boxes.clone();
 let mut box_ref=Refs::default();let mut group_ref=Refs::default();
 let mut conflicts=vec![];
 let all=layout.objects.keys().cloned().collect::<Ids>();
 for v in w{
  let p=&v.packet;let i=v.index;
  if p.layout!=first.packet.layout{return Err("same scene hash but different canonical layout".into())}
  p.validate(r,&layout)?;
  if layout.boxes_complete{add(&mut box_catalog,sorted(&layout.boxes),i);}
  if let Some(c)=&p.complete_box_catalog{let mut c=c.clone();c.sort();boxes.extend(c.iter().cloned());add(&mut box_catalog,c,i);}
  for (k,o) in &layout.objects{
   let f=objs.get_mut(k).unwrap();
   if let Some(s)=&o.shape{add(&mut f.shape,s.clone(),i)}
   if let Some(s)=&o.color{add(&mut f.color,s.clone(),i)}
   if let Some(b)=&o.box_assignment{add(&mut f.location,b.clone(),i)}
  }
  if let Some(inv)=&p.inventory{
   let s=inv.present_ids.iter().cloned().collect::<Ids>();
   if inv.complete{add(&mut inventory,sorted(&s),i);}
   for k in &all{if s.contains(k)||inv.complete{add(&mut objs.get_mut(k).unwrap().exists,s.contains(k),i);}}
  }
  for o in &p.objects{
   let f=objs.get_mut(&o.object_id).unwrap();
   if let Some(x)=o.exists{add(&mut f.exists,x,i)}
   if let Some(x)=&o.shape{add(&mut f.shape,x.clone(),i)}
   if let Some(x)=&o.color{add(&mut f.color,x.clone(),i)}
   if let Some(x)=o.visible{add(&mut f.visible,x,i)}
   if let Some(x)=&o.box_assignment{if let BoxAssignment::Box{id:b}=x{boxes.insert(b.clone());}add(&mut f.location,x.clone(),i)}
  }
  for g in &p.groups{
   let f=groups.entry(g.group_id.clone()).or_default();
   if let Some(m)=&g.complete_member_ids{
    let s=m.iter().cloned().collect::<Ids>();add(&mut f.complete,sorted(&s),i);
    for k in &all{add(f.members.entry(k.clone()).or_default(),s.contains(k),i);}
   }
   for m in &g.memberships{add(f.members.entry(m.object_id.clone()).or_default(),m.member,i);}
  }
  if let Some(x)=&p.box_reference{box_ref.add(x,i)}
  if let Some(x)=&p.group_reference{group_ref.add(x,i)}
 }
 if groups.len()>MAX_GROUPS||boxes.len()>MAX_OBJECTS{return Err("aggregate group/box resource limit".into())}
 if conflict(&inventory){conflicts.push("inventory_complete_sets_disagree".into());}
 if conflict(&box_catalog){conflicts.push("box_catalog_complete_sets_disagree".into());}
 if let Some(c)=one(&box_catalog){if boxes.iter().any(|b|!c.contains(b)){conflicts.push("box_not_in_attested_complete_catalog".into());}}
 if box_ref.contradicted(){conflicts.push("box_reference_evidence_conflict".into())}
 if group_ref.contradicted(){conflicts.push("group_reference_evidence_conflict".into())}
 let mut present=Ids::new();let mut absent=Ids::new();let mut unknown=Ids::new();
 for (k,f) in &objs{
  for (name,bad) in [("existence",conflict(&f.exists)),("shape",conflict(&f.shape)),("color",conflict(&f.color)),("visibility",conflict(&f.visible)),("box_assignment",conflict(&f.location))]{
   if bad{conflicts.push(format!("object:{k}:{name}:conflict"));}
  }
  match one(&f.exists){
   Some(true)=>{present.insert(k.clone());}
   Some(false)=>{
    absent.insert(k.clone());
    // Raw position layout rows denote observed object records. A complete
    // absence inventory cannot contradict that same source's object rows.
    let raw_present=matches!(&first.packet.layout,Layout::NlvrBoxPosition{..}|Layout::ClevrFlatPosition{..});
    if raw_present||one(&f.visible)==Some(&true)||matches!(one(&f.location),Some(BoxAssignment::Box{..})){conflicts.push(format!("object:{k}:absent_with_current_present_scene_evidence"));}
   }
   None=>{unknown.insert(k.clone());}
  }
 }
 let complete_inventory=one(&inventory).is_some_and(|v|v.iter().cloned().collect::<Ids>()==present)&&unknown.is_empty();
 // A literal conjunction is decided by explicit field claims only; one
 // witnessed false operand suffices even if another operand is unknown.
 let cmp=|w:&Option<String>,f:&Facts<String>|->Option<bool>{
  match w{None=>Some(true),Some(x)=>one(f).map(|v|v==x)}
 };
 let mut matching=Ids::new();let mut nonmatching=Ids::new();let mut literal_unknown=Ids::new();
 let mut visible=Ids::new();let mut hidden=Ids::new();let mut visibility_unknown=Ids::new();
 let mut box_members=BTreeMap::<String,Ids>::new();for b in &boxes{box_members.insert(b.clone(),Ids::new());}
 let mut outside=Ids::new();let mut box_unknown=Ids::new();
 for k in &present{
  let f=&objs[k];
  match(cmp(&r.literal.shape,&f.shape),cmp(&r.literal.color,&f.color)){
   (Some(false),_)|(_,Some(false))=>{nonmatching.insert(k.clone());}
   (Some(true),Some(true))=>{matching.insert(k.clone());}
   _=>{literal_unknown.insert(k.clone());}
  }
  match one(&f.visible){Some(true)=>{visible.insert(k.clone());},Some(false)=>{hidden.insert(k.clone());},None=>{visibility_unknown.insert(k.clone());}}
  match one(&f.location){Some(BoxAssignment::Box{id:b})=>{box_members.entry(b.clone()).or_default().insert(k.clone());},Some(BoxAssignment::OutsideKnownBoxes)=>{outside.insert(k.clone());},None=>{box_unknown.insert(k.clone());}}
 }
 // Independent set intersection/difference literal replay, never assumes
 // absence from an observed set or silently normalizes source field values.
 let mut possible=present.clone();let mut definite=present.clone();
 for (want,field) in [(&r.literal.shape,0u8),(&r.literal.color,1u8)]{
  if let Some(x)=want{
   let good=present.iter().filter(|k|{let f=&objs[*k];one(if field==0{&f.shape}else{&f.color})==Some(x)}).cloned().collect::<Ids>();
   let bad=present.iter().filter(|k|{let f=&objs[*k];one(if field==0{&f.shape}else{&f.color}).is_some_and(|v|v!=x)}).cloned().collect::<Ids>();
   definite=definite.intersection(&good).cloned().collect();possible=possible.difference(&bad).cloned().collect();
  }
 }
 if matching!=definite||nonmatching!=present.difference(&possible).cloned().collect()||literal_unknown!=possible.difference(&definite).cloned().collect(){return Err("independent literal partition mismatch".into())}
 let mut group_report=BTreeMap::<String,Value>::new();let mut complete_groups=Ids::new();
 for (g,f) in &groups{
  if conflict(&f.complete){conflicts.push(format!("group:{g}:complete_members_conflict"));}
  let mut known_members=Ids::new();let mut known_nonmembers=Ids::new();let mut member_unknown=Ids::new();
  for k in &all{
   let empty=Facts::new();let a=f.members.get(k).unwrap_or(&empty);
   if conflict(a){conflicts.push(format!("group:{g}:object:{k}:membership_conflict"));}
   match one(a){
    Some(true)=>{if absent.contains(k){conflicts.push(format!("group:{g}:absent_object_member:{k}"));}if present.contains(k){known_members.insert(k.clone());}else if unknown.contains(k){member_unknown.insert(k.clone());}}
    Some(false)=>{if present.contains(k){known_nonmembers.insert(k.clone());}}
    None=>{if present.contains(k){member_unknown.insert(k.clone());}}
   }
  }
  let complete=complete_inventory&&one(&f.complete).is_some_and(|v|v.iter().cloned().collect::<Ids>()==known_members)&&member_unknown.is_empty();
  if complete{complete_groups.insert(g.clone());}
  group_report.insert(g.clone(),json!({"complete_member_sets":fact_json(&f.complete),"member_evidence":f.members.iter().map(|(k,f)|(k.clone(),fact_json(f))).collect::<BTreeMap<_,_>>(),
   "known_member_ids":known_members,"known_nonmember_ids":known_nonmembers,"unknown_member_ids":member_unknown,"complete_membership":complete}));
 }
 conflicts.sort();conflicts.dedup();
 let whole_ready=conflicts.is_empty()&&complete_inventory&&literal_unknown.is_empty();
 let visibility_ready=whole_ready&&visibility_unknown.is_empty();
 let box_ready=whole_ready&&box_unknown.is_empty()&&one(&box_catalog).is_some()&&box_ref.resolved().is_some_and(|b|box_members.contains_key(b));
 let group_ready=whole_ready&&group_ref.resolved().is_some_and(|g|complete_groups.contains(g));
 // Readiness describes only whether a candidate could be evaluated on this
 // evidence. It is never a chosen semantic scope or an answer.
 Ok(json!({
  "status":if !conflicts.is_empty(){"abstain_conflicting_scope_neutral_evidence"}else if whole_ready{"conditional_scope_neutral_literal_evidence_ready"}else{"abstain_incomplete_scope_neutral_literal_evidence"},
  "conflicts":conflicts,"literal_partition_independent_replay":true,"partial_projection_is_diagnostic_only":!whole_ready,
  "object_ids":all,"present_ids":present,"absent_ids":absent,"unknown_existence_ids":unknown,
  "inventory_complete_sets":fact_json(&inventory),"complete_existence_inventory":complete_inventory,
  "literal_member_ids":matching,"literal_nonmember_ids":nonmatching,"literal_unknown_ids":literal_unknown,
  "visible_present_ids":visible,"hidden_present_ids":hidden,"visibility_unknown_ids":visibility_unknown,
  "box_catalog":fact_json(&box_catalog),"box_members":box_members,"outside_known_boxes_ids":outside,"unknown_box_ids":box_unknown,
  "box_reference":box_ref.json(),"group_reference":group_ref.json(),"groups":group_report,
  "object_evidence":objs.iter().map(|(k,f)|(k.clone(),json!({"exists":fact_json(&f.exists),"shape":fact_json(&f.shape),"color":fact_json(&f.color),"visible":fact_json(&f.visible),"box_assignment":fact_json(&f.location)}))).collect::<BTreeMap<_,_>>(),
  "conditional_candidate_evidence_ready":{"whole_existing":whole_ready,"whole_visible":visibility_ready,"referenced_box_existing":box_ready,"referenced_box_visible":box_ready&&visibility_ready,"referenced_group_existing":group_ready,"referenced_group_visible":group_ready&&visibility_ready}
 }))
}
fn independent_active(records:&[ERecord],event:&Event)->(Vec<RecordId>,Vec<RecordId>){
 let old=records.iter().filter_map(|r|if let ERecord::Supersession{old,..}=r{Some(*old)}else{None}).collect::<BTreeSet<_>>();
 let mut pos=vec![];let mut neg=vec![];
 for(i,r)in records.iter().enumerate(){if let ERecord::Observed(o)=r{
  if &o.event==event&&!old.contains(&RecordId(i)){match o.truth{Truth::Positive=>pos.push(RecordId(i)),Truth::Negative=>neg.push(RecordId(i))}}
 }}(pos,neg)
}
impl Store{
 /// Read current A8 evidence; the request cannot include raw observations,
 /// source attestations, scope, target, answer or semantic labels.
 pub fn scope_neutral_scene_project(&self,request:Value)->Res<Value>{
  if serde_json::to_vec(&request)?.len()>16*1024{return Err("scope neutral request resource bound".into())}
  let r:Request=serde_json::from_value(request.clone())?;r.validate()?;
  let prefix=format!("evidence:{}:r:",r.ledger);
  let rows=self.book.range(prefix.clone()..).take_while(|(k,_)|k.starts_with(&prefix)).take(MAX_LEDGER_ROWS+1).collect::<Vec<_>>();
  if rows.len()>MAX_LEDGER_ROWS||rows.iter().any(|(_,v)|!matches!(v.kind.as_str(),"IdeaEvidenceSource"|"IdeaEvidenceObservation"|"IdeaEvidenceSupersession")){
   return Err("scope evidence ledger resource bound or non-observation record".into())
  }
  let hypotheses=format!("evidence:{}:hypotheses:",r.ledger);
  if self.book.range(hypotheses.clone()..).next().is_some_and(|(k,_)|k.starts_with(&hypotheses)){return Err("dedicated scope ledger cannot contain hypothesis sets".into())}
  let artifacts=format!("evidence:{}:artifact:",r.ledger);
  let mut total=0usize;let mut n=0usize;
  for (_,v) in self.book.range(artifacts.clone()..).take_while(|(k,_)|k.starts_with(&artifacts)){
   n+=1;let len=v.value["payload"].as_str().ok_or("scope ledger artifact payload missing")?.len();
   total=total.checked_add(len).ok_or("scope artifact bytes overflow")?;
   if n>MAX_LEDGER_ROWS||len>MAX_PACKET_BYTES||total>4*1024*1024{return Err("scope ledger artifact resource bound".into())}
  }
  let view=self.evidence_view(&r.ledger)?;
  let assess=self.evidence_assess(&r.ledger,serde_json::to_value(r.event())?)?;
  if view["schema"]!="a8-v1"||view["source_attestation"]!="caller_supplied_not_independently_authenticated"||view["revision_digest"]!=assess["revision_digest"]||assess["world_truth_scope"]!="independent_observation_evidence_only"{return Err("scope ledger snapshot or source contract mismatch".into())}
  let records:Vec<ERecord>=serde_json::from_value(view["records"].clone())?;
  let a:Assessment=serde_json::from_value(assess["assessment"].clone())?;
  let(pos,neg)=independent_active(&records,&r.event());
  let expected_status=match(pos.is_empty(),neg.is_empty()){(true,true)=>Status::Unknown,(false,true)=>Status::Supported,(true,false)=>Status::Refuted,(false,false)=>Status::Conflict};
  if pos!=a.positive||neg!=a.negative||a.revision!=records.len()||view["revision"].as_u64()!=Some(records.len()as u64)||a.status!=expected_status{return Err("independent active scope witness replay mismatch".into())}
  if pos.len()+neg.len()>MAX_PACKETS{return Err("scope packet count limit".into())}
  let status=match a.status{Status::Unknown=>"abstain_no_current_scope_observation",Status::Refuted=>"abstain_scope_observation_refuted",Status::Conflict=>"abstain_scope_observation_conflict",Status::Supported=>"scope_observation_witnesses_present"};
  let mut out=json!({"schema":SCHEMA,"status":status,"request_sha256":sha(&request)?,
   "ledger_revision":a.revision,"ledger_revision_sha256":view["revision_digest"],"event":r.event(),
   "active_positive_observation_indices":pos,"active_negative_observation_indices":neg,
   "a8_ledger_replayed":true,"a8_scope_witness_replayed":a.status==Status::Supported,"witnesses":[],"projection":null,"source_groups":[],"source_kinds":[],
   "source_authentication_independently_verified":false,"source_completeness_independently_verified":false,
   "raw_field_evidence_caller_attested":true,"literal_filter_caller_supplied_not_semantically_grounded":true,"semantic_scope_resolved":false,"target_binding":null,"answer":null,
   "human_semantics_acquired":false,"world_commitment":false,"graph_written":false});
  if a.status==Status::Supported{
   let mut seen=BTreeSet::new();let mut groups=BTreeSet::new();let mut kinds=BTreeSet::new();let mut w=vec![];let mut bytes=0usize;
   for RecordId(i) in pos{
    let ERecord::Observed(o)=&records[i]else{return Err("scope expected observation record".into())};
    if o.extent!=Extent::WitnessedOccurrence||o.artifact!=PACKET{return Err("not a scope-neutral witnessed observation artifact".into())}
    let k=format!("evidence:{}:artifact:{}",r.ledger,o.artifact_digest);
    let value=self.book.get(&k).ok_or("missing scope witness artifact")?;
    let payload=value.value["payload"].as_str().ok_or("missing scope packet payload")?;
    bytes=bytes.checked_add(payload.len()).ok_or("scope packet bytes overflow")?;
    if payload.len()>MAX_PACKET_BYTES||bytes>2*1024*1024||raw_sha(payload)!=o.artifact_digest||value.kind!="IdeaEvidenceArtifact"{return Err("scope packet artifact bound or digest failure".into())}
    let p:Packet=serde_json::from_str(payload)?;
    let layout=p.layout.decode()?;p.validate(&r,&layout)?;
    if p.lineage.source_id!=o.source||o.evidence_locator!=format!("a9s-scope-row-{}",p.lineage.row_sha256){return Err("scope packet/observation source or row identity mismatch".into())}
    let (source_index,source)=records.iter().enumerate().find(|(_,x)|matches!(x,ERecord::Source(s)if s.id==o.source&&s.world==o.event.world)).ok_or("missing scope packet registered witness source")?;
    if !seen.insert((p.lineage.artifact_sha256.clone(),p.lineage.row_sha256.clone())){return Err("duplicate active upstream scope source row".into())}
    groups.insert((p.lineage.artifact_sha256.clone(),p.lineage.group_sha256.clone()));
    kinds.insert(p.lineage.source_kind.clone());
    w.push(Witness{index:i,packet:p,source_index,source_record_sha256:sha(source)?,observation_sha256:sha(&records[i])?,packet_sha256:o.artifact_digest.clone()});
   }
   out["witnesses"]=json!(w.iter().map(Witness::report).collect::<Vec<_>>());out["source_groups"]=json!(groups);out["source_kinds"]=json!(kinds);
   // Never silently let authored evidence fill gaps in an operational source.
   if kinds.len()!=1{out["status"]=json!("abstain_mixed_authored_and_operational_scope_sources");}
   else{let p=project(&r,&w)?;out["status"]=p["status"].clone();out["projection"]=p;}
  }
  out["receipt_id"]=json!(format!("a9s-scope-evidence-{}",sha(&out)?));if serde_json::to_vec(&out)?.len()>2*1024*1024{return Err("scope neutral receipt resource bound".into())}Ok(out)
 }
 pub fn scope_neutral_scene_verify(&self,request:Value,receipt:Value)->Res<Value>{
  if serde_json::to_vec(&receipt)?.len()>2*1024*1024{return Err("scope neutral receipt resource bound".into())}
  let exact=self.scope_neutral_scene_project(request)?;
  if exact!=receipt{return Err("current exact scope-neutral evidence receipt mismatch".into())}
  Ok(json!({"status":"verified_exact_current_scope_neutral_evidence_receipt","receipt_id":exact["receipt_id"],"evidence_status":exact["status"],
   "ledger_revision_sha256":exact["ledger_revision_sha256"],"source_authentication_independently_verified":false,
   "semantic_scope_resolved":false,"refusal_is_not_false":true,"human_semantics_acquired":false,"world_commitment":false,"graph_written":false}))
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 use super::super::evidence::Observation;
 use std::{path::PathBuf,time::{SystemTime,UNIX_EPOCH}};
 struct Temp(PathBuf);
 impl Temp{fn new()->Self{let p=std::env::temp_dir().join(format!("idea-a9s-scope-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));std::fs::create_dir(&p).unwrap();Self(p)}}
 impl Drop for Temp{fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
 fn h(x:&str)->String{raw_sha(x)}
 fn list(x:&[&str])->Vec<String>{x.iter().map(|s|s.to_string()).collect()}
 fn explicit()->Layout{Layout::ExplicitIdentities{object_ids:list(&["a","b","c"]),box_ids:list(&["left","right"])}}
 fn request(layout:&Layout,scene:&str)->Request{Request{ledger:"a9s-scope-authored-fixture".into(),world:"authored-world".into(),scene_id:scene.into(),observer_id:"authored-observer".into(),time_id:"authored-time".into(),context_sha256:h("authored-context"),raw_scene_sha256:layout.hash().unwrap(),literal:Literal{shape:Some("circle".into()),color:Some("Black".into())}}}
 fn packet(r:&Request,layout:Layout,source:&str,row:&str)->Packet{
  Packet{schema:PACKET.into(),world:r.world.clone(),scene_id:r.scene_id.clone(),observer_id:r.observer_id.clone(),time_id:r.time_id.clone(),
   context_sha256:r.context_sha256.clone(),raw_scene_sha256:r.raw_scene_sha256.clone(),lineage:Lineage{source_id:source.into(),source_kind:"authored_development_control".into(),artifact_sha256:h("authored-artifact"),license_sha256:h("authored-only-license"),row_sha256:h(row),group_sha256:h("authored-scene-group"),authority_receipt_sha256:h("authored-conditional-custodian-receipt")},
   layout,inventory:None,objects:vec![],groups:vec![],complete_box_catalog:None,box_reference:None,group_reference:None}
 }
 fn obj(id:&str,exists:Option<bool>,visible:Option<bool>,box_id:Option<&str>)->ObjectClaim{ObjectClaim{
  object_id:id.into(),exists,shape:Some("circle".into()),color:Some("Black".into()),visible,box_assignment:box_id.map(|x|BoxAssignment::Box{id:x.into()})
 }}
 fn full_packet(r:&Request,source:&str,row:&str)->Packet{
  let mut p=packet(r,explicit(),source,row);
  p.inventory=Some(Inventory{complete:true,present_ids:list(&["a","b"])});
  p.objects=vec![obj("a",Some(true),Some(true),Some("left")),obj("b",Some(true),Some(false),Some("right")),obj("c",Some(false),Some(false),None)];
  p.complete_box_catalog=Some(list(&["left","right"]));p.box_reference=Some(ReferenceClaim{complete:true,candidates:list(&["left"])});
  p.groups=vec![GroupClaim{group_id:"g".into(),complete_member_ids:Some(list(&["b"])),memberships:vec![]}];
  p.group_reference=Some(ReferenceClaim{complete:true,candidates:list(&["g"])});p
 }
 fn init(s:&mut Store,r:&Request,source_ids:&[&str]){
  s.evidence_init(&r.ledger).unwrap();
  for src in source_ids{s.evidence_apply(&r.ledger,json!({"op":"source","source":{"id":src,"world":r.world,"attestation":"explicit authored synthetic source, authenticity not authenticated"}})).unwrap();}
 }
 fn mutation(r:&Request,p:&Packet,old:Option<usize>)->Value{
  let payload=serde_json::to_string(p).unwrap();let digest=raw_sha(&payload);
  let o=Observation{source:p.lineage.source_id.clone(),artifact:PACKET.into(),artifact_digest:digest.clone(),evidence_locator:format!("a9s-scope-row-{}",p.lineage.row_sha256),event:r.event(),truth:Truth::Positive,extent:Extent::WitnessedOccurrence};
  let artifact=json!({"payload":payload,"digest":digest});
  match old{None=>json!({"op":"observe","observation":o,"artifact":artifact}),Some(i)=>json!({"op":"correct","old":i,"replacement":o,"artifact":artifact,"reason":"explicit authored source correction"})}
 }
 fn put(s:&mut Store,r:&Request,p:&Packet)->usize{let v=s.evidence_apply(&r.ledger,mutation(r,p,None)).unwrap();v["revision"].as_u64().unwrap()as usize-1}
 fn call(s:&Store,r:&Request)->Value{s.scope_neutral_scene_project(serde_json::to_value(r).unwrap()).unwrap()}
 fn verify(s:&Store,r:&Request,p:&Value)->Value{s.scope_neutral_scene_verify(serde_json::to_value(r).unwrap(),p.clone()).unwrap()}
 #[test]
 fn actual_store_scope_neutral_provenance_cold_exact_no_write(){
  let tmp=Temp::new();let db=tmp.0.join("idea.grafeo");let mut s=Store::open(&db).unwrap();
  let r=request(&explicit(),"authored-scene");init(&mut s,&r,&["authored-src"]);
  assert_eq!(call(&s,&r)["status"],"abstain_no_current_scope_observation");
  let p=full_packet(&r,"authored-src","authored-row");let i=put(&mut s,&r,&p);
  let before=s.evidence_view(&r.ledger).unwrap();let out=call(&s,&r);let q=&out["projection"];
  assert_eq!(out["status"],"conditional_scope_neutral_literal_evidence_ready");
  assert_eq!(out["active_positive_observation_indices"],json!([i]));
  assert_eq!(out["witnesses"][0]["source_index"],0);
  assert_eq!(out["source_authentication_independently_verified"],false);
  assert_eq!(out["semantic_scope_resolved"],false);assert!(out["answer"].is_null());
  assert_eq!(q["present_ids"],json!(["a","b"]));assert_eq!(q["absent_ids"],json!(["c"]));
  assert_eq!(q["literal_member_ids"],json!(["a","b"]));assert_eq!(q["visible_present_ids"],json!(["a"]));assert_eq!(q["hidden_present_ids"],json!(["b"]));
  assert_eq!(q["box_members"]["left"],json!(["a"]));assert_eq!(q["groups"]["g"]["known_member_ids"],json!(["b"]));
  assert_eq!(q["group_reference"]["unique_attested_candidate_id"],"g");
  assert!(q["conditional_candidate_evidence_ready"].as_object().unwrap().values().all(|v|v==true));
  assert_eq!(verify(&s,&r,&out)["status"],"verified_exact_current_scope_neutral_evidence_receipt");
  assert_eq!(s.evidence_view(&r.ledger).unwrap(),before);
  let mut tampered=out.clone();tampered["projection"]["literal_member_ids"]=json!(["a","c"]);
  assert!(s.scope_neutral_scene_verify(serde_json::to_value(&r).unwrap(),tampered).is_err());
  for key in ["scope","target","answer","raw_source","source_attestation"]{
   let mut bad=serde_json::to_value(&r).unwrap();bad[key]=json!(true);assert!(s.scope_neutral_scene_project(bad).is_err());
  }
  s.close().unwrap();let s=Store::open(&db).unwrap();assert_eq!(call(&s,&r),out);verify(&s,&r,&out);assert_eq!(s.evidence_view(&r.ledger).unwrap(),before);s.close().unwrap();
 }
 #[test]
 fn actual_store_scope_conflict_correction_and_stale_receipt(){
  let tmp=Temp::new();let mut s=Store::open(&tmp.0.join("idea.grafeo")).unwrap();
  let r=request(&explicit(),"authored-conflict-scene");init(&mut s,&r,&["authored-a","authored-b"]);
  put(&mut s,&r,&full_packet(&r,"authored-a","authored-row-a"));let old=call(&s,&r);
  let mut p=packet(&r,explicit(),"authored-b","authored-row-b");p.objects=vec![obj("b",None,Some(true),None)];
  let i=put(&mut s,&r,&p);let c=call(&s,&r);
  assert_eq!(c["status"],"abstain_conflicting_scope_neutral_evidence");
  assert_eq!(c["projection"]["object_evidence"]["b"]["visible"]["status"],"conflict");
  assert!(c["projection"]["conditional_candidate_evidence_ready"].as_object().unwrap().values().all(|v|v==false));
  assert!(s.scope_neutral_scene_verify(serde_json::to_value(&r).unwrap(),old.clone()).is_err());
  p.objects[0].visible=Some(false);
  s.evidence_apply(&r.ledger,mutation(&r,&p,Some(i))).unwrap();
  let fixed=call(&s,&r);assert_eq!(fixed["status"],"conditional_scope_neutral_literal_evidence_ready");
  assert_eq!(fixed["projection"]["hidden_present_ids"],json!(["b"]));
  assert!(!fixed["active_positive_observation_indices"].as_array().unwrap().contains(&json!(i)));
  assert!(s.scope_neutral_scene_verify(serde_json::to_value(&r).unwrap(),c).is_err());verify(&s,&r,&fixed);s.close().unwrap();
 }
 #[test]
 fn actual_store_missing_visibility_ambiguous_group_and_incomplete_inventory(){
  let tmp=Temp::new();let mut s=Store::open(&tmp.0.join("idea.grafeo")).unwrap();
  let r=request(&explicit(),"authored-partial-scene");init(&mut s,&r,&["authored-src"]);
  let mut p=full_packet(&r,"authored-src","authored-row");p.objects[1].visible=None;
  p.groups.push(GroupClaim{group_id:"h".into(),complete_member_ids:Some(list(&["b"])),memberships:vec![]});
  p.group_reference=Some(ReferenceClaim{complete:true,candidates:list(&["g","h"])});
  let i=put(&mut s,&r,&p);let out=call(&s,&r);let q=&out["projection"];let e=&q["conditional_candidate_evidence_ready"];
  assert_eq!(q["visible_present_ids"],json!(["a"]));assert_eq!(q["visibility_unknown_ids"],json!(["b"]));assert_eq!(q["hidden_present_ids"],json!([]));
  assert_eq!(q["group_reference"]["status"],"ambiguous");assert!(q["group_reference"]["unique_attested_candidate_id"].is_null());
  assert_eq!(e["whole_existing"],true);assert_eq!(e["whole_visible"],false);assert_eq!(e["referenced_group_existing"],false);
  p.inventory=None;p.objects[2].exists=None;
  s.evidence_apply(&r.ledger,mutation(&r,&p,Some(i))).unwrap();
  let missing=call(&s,&r);assert_eq!(missing["status"],"abstain_incomplete_scope_neutral_literal_evidence");
  assert_eq!(missing["projection"]["unknown_existence_ids"],json!(["c"]));
  assert_eq!(missing["projection"]["conditional_candidate_evidence_ready"]["whole_existing"],false);
  verify(&s,&r,&missing);s.close().unwrap();
 }
 #[test]
 fn actual_store_a9n_a9p_layout_identity_without_target_scope(){
  let tmp=Temp::new();let mut s=Store::open(&tmp.0.join("idea.grafeo")).unwrap();
  let nlvr=Layout::NlvrBoxPosition{structured_rep:vec![vec![NlvrObject{kind:"circle".into(),color:"Black".into(),size:10,x_loc:0,y_loc:0}],vec![NlvrObject{kind:"circle".into(),color:"Black".into(),size:10,x_loc:0,y_loc:0}],vec![]]};
  let r=request(&nlvr,"authored-box-layout");init(&mut s,&r,&["authored-src"]);
  let mut p=packet(&r,nlvr.clone(),"authored-src","authored-box-row");p.inventory=Some(Inventory{complete:true,present_ids:list(&["box-0-object-0","box-1-object-0"])});
  p.box_reference=Some(ReferenceClaim{complete:true,candidates:list(&["box-0"])});
  put(&mut s,&r,&p);let q=call(&s,&r)["projection"].clone();assert_eq!(q["literal_member_ids"],json!(["box-0-object-0","box-1-object-0"]));assert_eq!(q["box_members"]["box-0"],json!(["box-0-object-0"]));
  assert_eq!(q["conditional_candidate_evidence_ready"]["referenced_box_existing"],true);assert_eq!(q["conditional_candidate_evidence_ready"]["referenced_box_visible"],false);
  let clevr=Layout::ClevrFlatPosition{objects:vec![ClevrObject{shape:"cube".into(),color:"blue".into(),size:"small".into(),material:"rubber".into()}]};
  let mut z=request(&clevr,"authored-flat-layout");z.literal=Literal{shape:Some("cube".into()),color:Some("blue".into())};
  let mut p=packet(&z,clevr,"authored-src","authored-flat-row");p.inventory=Some(Inventory{complete:true,present_ids:list(&["object-00"])});
  put(&mut s,&z,&p);let out=call(&s,&z);let q=&out["projection"];
  assert_eq!(q["literal_member_ids"],json!(["object-00"]));assert_eq!(q["unknown_box_ids"],json!(["object-00"]));assert_eq!(q["visibility_unknown_ids"],json!(["object-00"]));
  assert_eq!(q["conditional_candidate_evidence_ready"]["referenced_box_existing"],false);assert_eq!(out["semantic_scope_resolved"],false);verify(&s,&z,&out);s.close().unwrap();
 }
 #[test]
 fn actual_store_scope_packet_negative_no_truth_and_wrong_lineage_refusal(){
  let tmp=Temp::new();let mut s=Store::open(&tmp.0.join("idea.grafeo")).unwrap();
  let r=request(&explicit(),"authored-negative-scene");init(&mut s,&r,&["authored-src"]);
  let payload="authored independent negative packet-occurrence witness";let digest=raw_sha(payload);
  let o=Observation{source:"authored-src".into(),artifact:"authored-negative-occurrence".into(),artifact_digest:digest.clone(),evidence_locator:"authored-negative-locator".into(),event:r.event(),truth:Truth::Negative,extent:Extent::FullNegativeCoverage};
  s.evidence_apply(&r.ledger,json!({"op":"observe","observation":o,"artifact":{"payload":payload,"digest":digest}})).unwrap();
  let n=call(&s,&r);assert_eq!(n["status"],"abstain_scope_observation_refuted");assert!(n["projection"].is_null());assert!(n["answer"].is_null());
  let mut x=r.clone();x.scene_id="authored-wrong-source".into();let mut p=full_packet(&x,"authored-src","authored-wrong-row");p.lineage.source_id="wrong-source".into();
  let mut bad=mutation(&x,&p,None);bad["observation"]["source"]=json!("authored-src");
  s.evidence_apply(&x.ledger,bad).unwrap();assert!(s.scope_neutral_scene_project(serde_json::to_value(&x).unwrap()).is_err());
  s.close().unwrap();
 }
}
