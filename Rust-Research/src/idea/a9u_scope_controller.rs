//! A9u finite behavior quotient for attention over replayed A8 scene/teacher observations.
//! A9t exact source remains a comparator; acquisition/activation still use every original program.
//! The policy is conditional on caller-attested field observations and labels.
//! No target scope is accepted as input; no semantic binding or graph write.
use super::{Res,Store,sha,valid_id};
use super::evidence::{Assessment,Entity,Event,Extent,Record,RecordId,Status,Time,Truth,World};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const SCOPES:[&str;6]=["whole_existing","whole_visible","referenced_box_existing",
 "referenced_box_visible","referenced_group_existing","referenced_group_visible"];
const LABEL:&str="a9t-scope-teacher-observation-v1";
const PRED:&str="a9t-scope-teacher-response";
const MAX_CASES:usize=64;
const CAP:usize=4;
type Ids=BTreeSet<String>;

#[derive(Debug,Clone,Copy,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
enum Mode{Count,JointBool}
#[derive(Debug,Clone,Copy,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(untagged)]
enum Answer{Count(u8),Bool(bool)}
#[derive(Debug,Deserialize)]
#[serde(deny_unknown_fields)]
struct Request{construction_id:String,mode:Mode,teacher_ledger:String,
 training:Vec<Value>,pool:Vec<Value>,application:Option<Value>}
#[derive(Debug,Deserialize)]
#[serde(deny_unknown_fields)]
struct Label{schema:String,source_id:String,source_kind:String,construction_id:String,
 mode:Mode,scene_request_sha256:String,scene_receipt_id:String,answer:Answer,
 artifact_sha256:String,row_sha256:String,group_sha256:String,license_sha256:String,
 authority_receipt_sha256:String}
fn hash_ok(x:&str)->bool{x.len()==64&&x.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn str_at<'a>(v:&'a Value,k:&str)->Res<&'a str>{v[k].as_str().ok_or_else(||format!("missing scope field {k}").into())}
fn ids(v:&Value)->Res<Ids>{
 let xs:Vec<String>=serde_json::from_value(v.clone())?;
 let n=xs.len();let set=xs.into_iter().collect::<Ids>();
 if set.len()!=n{return Err("repeated object identity".into())}Ok(set)
}
#[derive(Debug,Clone,Copy,Serialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="snake_case",tag="op",content="arg")]
enum Nat{Count,Const(bool),Eq(u8),Lt(u8),Le(u8),Gt(u8),Ge(u8)}
impl Nat{
 fn run(self,n:u8)->Answer{
  match self{Self::Count=>Answer::Count(n),Self::Const(x)=>Answer::Bool(x),
    Self::Eq(k)=>Answer::Bool(n==k),Self::Lt(k)=>Answer::Bool(n<k),Self::Le(k)=>Answer::Bool(n<=k),
    Self::Gt(k)=>Answer::Bool(n>k),Self::Ge(k)=>Answer::Bool(n>=k)}
 }
}
#[derive(Clone,Copy,Debug,Serialize,PartialEq,Eq)]
struct Program{scope:usize,numeric:Nat}
fn catalogue(mode:Mode)->Vec<Program>{
 let ops=if mode==Mode::Count{vec![Nat::Count]}else{
  let mut raw=vec![Nat::Const(false),Nat::Const(true)];
  for k in 0..=4{raw.extend([Nat::Eq(k),Nat::Lt(k),Nat::Le(k),Nat::Gt(k),Nat::Ge(k)]);}
  let mut classes=BTreeMap::new();
  for a in raw{let table:[Answer;5]=std::array::from_fn(|i|a.run(i as u8));classes.entry(table).or_insert(a);}
  classes.into_values().collect()
 };
 (0..6).flat_map(|scope|ops.iter().map(move|&numeric|Program{scope,numeric})).collect()
}
fn program_json(p:Program)->Value{json!({"scope_candidate":SCOPES[p.scope],"numeric":p.numeric})}
const DOMAIN_VERSION:&str="r5-eight-cell-four-present-v1";
type Cells=[u8;8];
fn domain()->Vec<Cells>{
 fn rec(i:usize,left:u8,cur:&mut Cells,out:&mut Vec<Cells>){
  if i==8{out.push(*cur);return}
  for n in 0..=left{cur[i]=n;rec(i+1,left-n,cur,out)}
 }
 let mut out=vec![];rec(0,CAP as u8,&mut [0;8],&mut out);out
}
fn domain_independent()->Vec<Cells>{
 // Enumerate sorted multisets of cell indices, then histogram them.
 fn walk(n:usize,min:usize,items:&mut Vec<usize>,out:&mut BTreeSet<Cells>){
  if items.len()==n{let mut c=[0;8];for &i in items.iter(){c[i]+=1}out.insert(c);return}
  for i in min..8{items.push(i);walk(n,i,items,out);items.pop();}
 }
 let mut out=BTreeSet::new();for n in 0..=CAP{walk(n,0,&mut vec![],&mut out)}out.into_iter().collect()
}
fn count_cells(c:&Cells,scope:usize)->u8{
 c.iter().enumerate().filter(|(i,_)|(scope/2==0||if scope/2==1{i&4!=0}else{i&2!=0})&&(scope%2==0||i&1!=0)).map(|(_,n)|*n).sum()
}
fn count_cells_independent(c:&Cells,scope:usize)->u8{
 let mut members=vec![];for (i,&n) in c.iter().enumerate(){
  for _ in 0..n{members.push((i>=4,(i%4)>=2,i%2==1));}
 }
 members.into_iter().filter(|(b,g,v)|match scope{
  0=>true,1=>*v,2=>*b,3=>*b&&*v,4=>*g,5=>*g&&*v,_=>false
 }).count() as u8
}
fn numeric_independent(op:Nat,n:u8)->Answer{
 let set:BTreeSet<u8>=match op{
  Nat::Count=>return Answer::Count(n),
  Nat::Const(false)=>BTreeSet::new(),Nat::Const(true)=>(0..=4).collect(),
  Nat::Eq(k)=>[k].into_iter().collect(),Nat::Lt(k)=>(0..k).collect(),
  Nat::Le(k)=>(0..=k).collect(),Nat::Gt(k)=>(k+1..=4).collect(),Nat::Ge(k)=>(k..=4).collect()
 };Answer::Bool(set.contains(&n))
}
fn catalogue_independent(mode:Mode)->Vec<Program>{
 let ops=if mode==Mode::Count{vec![Nat::Count]}else{
  let mut raw=vec![Nat::Const(false),Nat::Const(true)];
  for k in 0..=4{raw.extend([Nat::Eq(k),Nat::Lt(k),Nat::Le(k),Nat::Gt(k),Nat::Ge(k)]);}
  // Independently enumerate finite truth sets, retain first canonical AST
  // in the original enumeration, then use sorted truth-vector order.
  let mut unique:BTreeMap<Vec<Answer>,Nat>=BTreeMap::new();
  for a in raw{
   let truth=(0..=4).map(|n|numeric_independent(a,n)).collect::<Vec<_>>();
   unique.entry(truth).or_insert(a);
  }unique.into_values().collect()
 };
 let mut out=vec![];for scope in 0..6{for &numeric in &ops{out.push(Program{scope,numeric})}}out
}
fn program_id(p:Program)->Res<String>{
 Ok(format!("a9u-program-{}",sha(&json!({"domain_version":DOMAIN_VERSION,"program":program_json(p)}))?))
}
fn signatures(ds:&[Cells],ps:&[Program],independent:bool)->Vec<Vec<Answer>>{
 ps.iter().map(|p|ds.iter().map(|c|if independent{numeric_independent(p.numeric,count_cells_independent(c,p.scope))}
   else{p.numeric.run(count_cells(c,p.scope))}).collect()).collect()
}
fn producer_partition(s:&[Vec<Answer>])->Vec<Vec<usize>>{
 let mut map:BTreeMap<&Vec<Answer>,Vec<usize>>=BTreeMap::new();
 for(i,sign)in s.iter().enumerate(){map.entry(sign).or_default().push(i)}
 map.into_values().collect()
}
fn independent_partition(s:&[Vec<Answer>])->Vec<Vec<usize>>{
 let mut remaining:BTreeSet<usize>=(0..s.len()).collect();let mut out=vec![];
 while let Some(&first)=remaining.first(){
  let m=remaining.iter().copied().filter(|&j|s[first]==s[j]).collect::<Vec<_>>();
  for i in &m{remaining.remove(i);}out.push(m);
 }out
}
fn render_catalogue(mode:Mode,ds:&[Cells],ps:&[Program],sig:&[Vec<Answer>],groups:&[Vec<usize>])->Res<Value>{
 if ds.len()!=495||ps.len()!=(if mode==Mode::Count{6}else{78})||groups.len()!=(if mode==Mode::Count{6}else{68})
  ||sig.len()!=ps.len()||sig.iter().any(|v|v.len()!=ds.len()){return Err("behavior catalogue denominator mismatch".into())}
 let domain_sha=sha(&ds.to_vec())?;let mut rows=vec![];let mut classes=vec![];
 let ids=ps.iter().copied().map(program_id).collect::<Res<Vec<_>>>()?;
 if ids.iter().collect::<BTreeSet<_>>().len()!=ids.len(){return Err("program identity collision".into())}
 let mut memberships:BTreeMap<usize,String>=BTreeMap::new();
 let mut class_ids=BTreeSet::new();
 for g in groups{
  let first=*g.first().ok_or("empty behavior class")?;let sign=sig.get(first).ok_or("class member beyond catalogue")?;
  let signature_sha=sha(sign)?;
  let class_id=format!("a9u-class-{}",sha(&json!({"domain_sha256":domain_sha,"signature":sign}))?);
  if !class_ids.insert(class_id.clone()){return Err("behavior identity collision or split exact class".into())}
  let mut members=vec![];
  for &i in g{
   if sig.get(i)!=Some(sign)||memberships.insert(i,class_id.clone()).is_some(){return Err("invalid or duplicate exact behavior member".into())}
   members.push(ids[i].clone());
  }
  members.sort();
  classes.push(json!({"class_id":class_id,"signature_sha256":signature_sha,"signature":sign,"program_ids":members}));
 }
 if memberships.len()!=ps.len(){return Err("missing original behavior member".into())}
 // Pairwise iff check is intentionally explicit, separate from grouping.
 for i in 0..ps.len(){for j in 0..ps.len(){
  if (sig[i]==sig[j])!=(memberships[&i]==memberships[&j]){return Err("behavior partition iff check failed".into())}
 }}
 let sizes=classes.iter().map(|c|c["program_ids"].as_array().unwrap().len()).collect::<Vec<_>>();
 if (mode==Mode::Count&&sizes.iter().any(|&n|n!=1))||
    (mode==Mode::JointBool&&(sizes.iter().filter(|&&n|n==6).count()!=2||sizes.iter().filter(|&&n|n==1).count()!=66)){
  return Err("behavior class size invariant mismatch".into())
 }
 for(i,&p)in ps.iter().enumerate(){
  rows.push(json!({"program_id":ids[i],"program":program_json(p),"signature_sha256":sha(&sig[i])?,"class_id":memberships[&i]}));
 }
 classes.sort_by(|a,b|a["class_id"].as_str().cmp(&b["class_id"].as_str()));
 let mut out=json!({"schema":"idea-a9u-scope-behavior-catalog-v1","mode":mode,"domain_version":DOMAIN_VERSION,
  "domain_count":ds.len(),"domain":ds,"domain_sha256":domain_sha,
  "catalogue_program_count":ps.len(),"behavior_class_count":classes.len(),
  "catalogue_sha256":sha(&ps.to_vec())?,"programs":rows,"classes":classes,
  "source_authentication_independently_verified":false,"human_semantics_acquired":false,"semantic_scope_resolved":false,"graph_written":false});
 out["receipt_id"]=json!(format!("a9u-behavior-catalog-{}",sha(&out)?));Ok(out)
}
fn make_catalogue(mode:Mode)->Res<Value>{
 let ds=domain();let ps=catalogue(mode);let sig=signatures(&ds,&ps,false);
 render_catalogue(mode,&ds,&ps,&sig,&producer_partition(&sig))
}
fn independently_replay_catalogue(mode:Mode,receipt:&Value)->Res<()>{
 let ds=domain_independent();let ps=catalogue_independent(mode);let sig=signatures(&ds,&ps,true);
 let groups=independent_partition(&sig);
 let expected=render_catalogue(mode,&ds,&ps,&sig,&groups)?;
 if expected!=*receipt{return Err("independent complete behavior catalogue receipt mismatch".into())}Ok(())
}
fn exact_catalogue(mode:Mode)->Res<Value>{let p=make_catalogue(mode)?;independently_replay_catalogue(mode,&p)?;Ok(p)}
fn mode_from_str(mode:&str)->Res<Mode>{match mode{"count"=>Ok(Mode::Count),"joint_bool"=>Ok(Mode::JointBool),_=>Err("unknown scope behavior mode".into())}}
fn class_lookup(proof:&Value)->Res<BTreeMap<String,String>>{
 let mut out=BTreeMap::new();
 for v in proof["programs"].as_array().ok_or("missing verified programs")?{
  if out.insert(str_at(v,"program_id")?.into(),str_at(v,"class_id")?.into()).is_some(){return Err("duplicate verified program".into())}
 }Ok(out)
}
fn members(proj:&Value,scope:usize)->Res<Option<Ids>>{
 if proj["conditional_candidate_evidence_ready"][SCOPES[scope]]!=true{return Ok(None)}
 let literal=ids(&proj["literal_member_ids"])?;
 let extent=match scope/2{
  0=>ids(&proj["present_ids"])?,
  1=>{let b=str_at(&proj["box_reference"],"unique_attested_candidate_id")?;ids(&proj["box_members"][b])?},
  _=>{let g=str_at(&proj["group_reference"],"unique_attested_candidate_id")?;ids(&proj["groups"][g]["known_member_ids"])?},
 };
 let visible=ids(&proj["visible_present_ids"])?;
 let mut out:Ids=literal.intersection(&extent).cloned().collect();
 if scope%2==1{out=out.intersection(&visible).cloned().collect();}
 let independent:Ids=ids(&proj["present_ids"])?.into_iter().filter(|id|literal.contains(id)&&extent.contains(id)&&(scope%2==0||visible.contains(id))).collect();
 if independent!=out{return Err("independent scope set replay mismatch".into())}
 Ok(Some(out))
}
fn exact_cells(proj:&Value,counts:&[Option<u8>;6])->Res<Option<(Cells,[Ids;8])>>{
 if counts.iter().any(Option::is_none){return Ok(None)}
 let present=ids(&proj["present_ids"])?;let matching=ids(&proj["literal_member_ids"])?;
 let not_matching=ids(&proj["literal_nonmember_ids"])?;
 let visible=ids(&proj["visible_present_ids"])?;let hidden=ids(&proj["hidden_present_ids"])?;
 if present.len()>CAP||!matching.is_disjoint(&not_matching)||
   matching.union(&not_matching).cloned().collect::<Ids>()!=present||
   !visible.is_disjoint(&hidden)||visible.union(&hidden).cloned().collect::<Ids>()!=present||
   !ids(&proj["literal_unknown_ids"])?.is_empty()||!ids(&proj["unknown_existence_ids"])?.is_empty()||
   !ids(&proj["visibility_unknown_ids"])?.is_empty()||!ids(&proj["unknown_box_ids"])?.is_empty(){
  return Err("independent exact cell partition incomplete".into())
 }
 let box_id=str_at(&proj["box_reference"],"unique_attested_candidate_id")?;
 let group_id=str_at(&proj["group_reference"],"unique_attested_candidate_id")?;
 let box_ids=ids(&proj["box_members"][box_id])?;
 let group_ids=ids(&proj["groups"][group_id]["known_member_ids"])?;
 if !box_ids.is_subset(&present)||!group_ids.is_subset(&present){return Err("cell selector includes foreign object".into())}
 let mut producer:[Ids;8]=std::array::from_fn(|_|Ids::new());
 for id in &matching{let slot=4*usize::from(box_ids.contains(id))+2*usize::from(group_ids.contains(id))+usize::from(visible.contains(id));producer[slot].insert(id.clone());}
 let mut independent:[Ids;8]=std::array::from_fn(|_|Ids::new());
 for(i,set)in independent.iter_mut().enumerate(){
  let mb=if i>=4{matching.intersection(&box_ids).cloned().collect::<Ids>()}else{matching.difference(&box_ids).cloned().collect::<Ids>()};
  let mg=if i%4>=2{mb.intersection(&group_ids).cloned().collect::<Ids>()}else{mb.difference(&group_ids).cloned().collect::<Ids>()};
  *set=if i%2==1{mg.intersection(&visible).cloned().collect()}else{mg.difference(&visible).cloned().collect()};
 }
 if producer!=independent{return Err("independent cell identity partition mismatch".into())}
 let mut all=Ids::new();for set in &producer{if !all.is_disjoint(set){return Err("overlapping cell identity sets".into())}all.extend(set.iter().cloned());}
 if all!=matching{return Err("missing matching cell identity".into())}
 let c:Cells=std::array::from_fn(|i|producer[i].len()as u8);
 for i in 0..6{if Some(count_cells_independent(&c,i))!=counts[i]{return Err("cell marginal differs from exact candidate projection".into())}}
 Ok(Some((c,producer)))
}
struct Scene{request:Value,receipt:Value,groups:BTreeSet<String>,kind:String,counts:[Option<u8>;6],cells:Option<Cells>,cell_members:Option<[Ids;8]>}
impl Scene{
 fn load(store:&Store,request:Value)->Res<Self>{
  let receipt=store.scope_neutral_scene_project(request.clone())?;
  if receipt["status"]!="conditional_scope_neutral_literal_evidence_ready"||
     receipt["source_authentication_independently_verified"]!=false||
     receipt["human_semantics_acquired"]!=false||receipt["semantic_scope_resolved"]!=false||
     receipt["a8_scope_witness_replayed"]!=true{return Err("scene evidence incomplete or contradictory".into())}
  let proj=&receipt["projection"];
  if ids(&proj["present_ids"])?.len()>CAP{return Err("scene outside R5 count bound".into())}
  let mut counts=[None;6];
  for (i,c) in counts.iter_mut().enumerate(){*c=members(proj,i)?.map(|s|s.len()as u8);}
  let pairs:Vec<[String;2]>=serde_json::from_value(receipt["source_groups"].clone())?;
  let groups:BTreeSet<String>=pairs.into_iter().map(|p|p[1].clone()).collect();
  let kinds:Vec<String>=serde_json::from_value(receipt["source_kinds"].clone())?;
  if groups.is_empty()||kinds.len()!=1{return Err("scene missing exact source group/kind".into())}
  let (cells,cell_members)=match exact_cells(proj,&counts)?{Some((c,m))=>(Some(c),Some(m)),None=>(None,None)};
  Ok(Self{request,receipt,groups,kind:kinds[0].clone(),counts,cells,cell_members})
 }
 fn summary(&self)->Value{
  json!({"request_sha256":self.receipt["request_sha256"],"scene_receipt_id":self.receipt["receipt_id"],
  "scene_revision_sha256":self.receipt["ledger_revision_sha256"],"scene_source_groups":self.receipt["source_groups"],
  "counts":self.counts,"cells":self.cells,"cell_members":self.cell_members,"source_kind":self.kind})
 }
 fn event(&self,construction:&str)->Res<Event>{
  Ok(Event{world:World(str_at(&self.request,"world")?.into()),predicate:PRED.into(),
   agent:Entity(construction.into()),theme:Entity(format!("scene-{}",str_at(&self.receipt,"request_sha256")?)),
   time:Time(str_at(&self.request,"time_id")?.into()),recipient:Some(Entity(str_at(&self.request,"observer_id")?.into()))})
 }
}
fn valid_answer(mode:Mode,a:Answer)->bool{
 matches!((mode,a),(Mode::Count,Answer::Count(0..=4))|(Mode::JointBool,Answer::Bool(_)))
}
fn independently_active(records:&[Record],e:&Event)->(Vec<RecordId>,Vec<RecordId>){
 let old: BTreeSet<_>=records.iter().filter_map(|r|if let Record::Supersession{old,..}=r{Some(*old)}else{None}).collect();
 let mut pos=vec![];let mut neg=vec![];
 for(i,r)in records.iter().enumerate(){
  if let Record::Observed(o)=r{if &o.event==e&&!old.contains(&RecordId(i)){
   match o.truth{Truth::Positive=>pos.push(RecordId(i)),Truth::Negative=>neg.push(RecordId(i))}
  }}
 }(pos,neg)
}
fn label(store:&Store,r:&Request,scene:&Scene,view:&Value,records:&[Record])->Res<(Option<Answer>,Value)>{
 let event=scene.event(&r.construction_id)?;
 let assessed=store.evidence_assess(&r.teacher_ledger,serde_json::to_value(&event)?)?;
 let a:Assessment=serde_json::from_value(assessed["assessment"].clone())?;
 let(pos,neg)=independently_active(records,&event);
 let status=match (pos.is_empty(),neg.is_empty()){(true,true)=>Status::Unknown,(false,true)=>Status::Supported,(true,false)=>Status::Refuted,(false,false)=>Status::Conflict};
 if view["revision_digest"]!=assessed["revision_digest"]||a.revision!=records.len()||
 a.positive!=pos||a.negative!=neg||a.status!=status{return Err("teacher ledger independent replay mismatch".into())}
 let mut witnesses=vec![];let mut answers=BTreeSet::new();let mut seen=BTreeSet::new();
 for index in pos{
  let Record::Observed(o)=&records[index.0]else{return Err("teacher observation absent".into())};
  if o.extent!=Extent::WitnessedOccurrence||o.artifact!=LABEL{return Err("wrong teacher observation type".into())}
  let key=format!("evidence:{}:artifact:{}",r.teacher_ledger,o.artifact_digest);
  let a=store.book.get(&key).ok_or("teacher artifact absent")?;
  let payload=a.value["payload"].as_str().ok_or("teacher artifact payload absent")?;
  if payload.len()>16*1024||a.kind!="IdeaEvidenceArtifact"||raw_sha(payload)!=o.artifact_digest{return Err("teacher artifact integrity/bound".into())}
  let p:Label=serde_json::from_str(payload)?;
  if p.schema!=LABEL||p.source_id!=o.source||p.source_kind!=scene.kind||
   p.construction_id!=r.construction_id||p.mode!=r.mode||
   p.scene_request_sha256!=scene.receipt["request_sha256"]||p.scene_receipt_id!=scene.receipt["receipt_id"]||
   !scene.groups.contains(&p.group_sha256)||o.evidence_locator!=format!("a9t-teacher-row-{}",p.row_sha256)||
   !valid_answer(r.mode,p.answer)||
   [&p.artifact_sha256,&p.row_sha256,&p.group_sha256,&p.license_sha256,&p.authority_receipt_sha256].into_iter().any(|s|!hash_ok(s))||
   !seen.insert((p.artifact_sha256.clone(),p.row_sha256.clone()))
   {return Err("teacher label scene, group, revision or provenance mismatch".into())}
  let (si,s)=records.iter().enumerate().find(|(_,s)|matches!(s,Record::Source(q) if q.id==o.source&&q.world==event.world)).ok_or("teacher registered source absent")?;
  if scene.receipt["witnesses"].as_array().ok_or("scene witnesses absent")?.iter().any(|w|w["lineage"]["source_id"]==o.source){
   return Err("teacher and scene source must be distinct declared identities".into())
  }
  answers.insert(p.answer);
  witnesses.push(json!({"index":index.0,"source_index":si,"source_sha256":sha(s)?,
  "observation_sha256":sha(&records[index.0])?,"artifact_digest":o.artifact_digest,
  "group_sha256":p.group_sha256,"artifact_sha256":p.artifact_sha256,"row_sha256":p.row_sha256,
  "license_sha256":p.license_sha256,"authority_receipt_sha256":p.authority_receipt_sha256,"answer":p.answer}));
 }
 let exactly=if status==Status::Supported&&answers.len()==1{answers.first().copied()}else{None};
 Ok((exactly,json!({"event":event,"assessment":a,"witnesses":witnesses,"answer":exactly,
 "teacher_status":if answers.len()>1{"contradictory_labels"}else{match status{Status::Unknown=>"unknown",Status::Supported=>"supported",Status::Refuted=>"refuted",Status::Conflict=>"conflict"}}})))
}
impl Store{
 pub fn scope_behavior_catalog(&self,mode:&str)->Res<Value>{exact_catalogue(mode_from_str(mode)?)}
 pub fn scope_behavior_catalog_verify(&self,receipt:Value)->Res<Value>{
  if serde_json::to_vec(&receipt)?.len()>2*1024*1024{return Err("behavior catalogue receipt bound".into())}
  let mode=mode_from_str(str_at(&receipt,"mode")?)?;
  independently_replay_catalogue(mode,&receipt)?;
  Ok(json!({"status":"verified_exact_complete_scope_behavior_catalog","receipt_id":receipt["receipt_id"],
  "domain_count":receipt["domain_count"],"catalogue_program_count":receipt["catalogue_program_count"],
  "behavior_class_count":receipt["behavior_class_count"],"human_semantics_acquired":false,"graph_written":false}))
 }
 pub fn scope_behavior_controller_run(&self,request:Value)->Res<Value>{
  if serde_json::to_vec(&request)?.len()>128*1024{return Err("scope controller input bound".into())}
  let r:Request=serde_json::from_value(request.clone())?;
  valid_id(&r.construction_id)?;valid_id(&r.teacher_ledger)?;
  if !r.teacher_ledger.starts_with("a9t-scope-teacher-")||r.training.len()+r.pool.len()>MAX_CASES||
    r.training.is_empty()&&r.pool.is_empty(){return Err("scope controller ledger/case bound".into())}
  let prefix=format!("evidence:{}:r:",r.teacher_ledger);
  if self.book.range(prefix.clone()..).take_while(|(k,_)|k.starts_with(&prefix)).take(513).count()>512{
   return Err("teacher ledger bound".into())
  }
  let hp=format!("evidence:{}:hypotheses:",r.teacher_ledger);
  if self.book.range(hp.clone()..).next().is_some_and(|(k,_)|k.starts_with(&hp)){return Err("dedicated teacher ledger cannot contain hypothesis sets".into())}
  let ap=format!("evidence:{}:artifact:",r.teacher_ledger);
  let mut total=0usize;let mut n=0usize;
  for (_,v) in self.book.range(ap.clone()..).take_while(|(k,_)|k.starts_with(&ap)){
   n+=1;let len=v.value["payload"].as_str().ok_or("teacher artifact payload absent")?.len();
   total=total.checked_add(len).ok_or("teacher artifact aggregate overflow")?;
   if n>512||len>16*1024||total>4*1024*1024{return Err("teacher artifact aggregate bound".into())}
  }
  let view=self.evidence_view(&r.teacher_ledger)?;
  if view["schema"]!="a8-v1"||view["source_attestation"]!="caller_supplied_not_independently_authenticated"{return Err("teacher ledger origin contract".into())}
  let records:Vec<Record>=serde_json::from_value(view["records"].clone())?;
  if records.iter().any(|v|!matches!(v,Record::Source(_)|Record::Observed(_)|Record::Supersession{..})){return Err("non-observation teacher records prohibited".into())}
  let mut training=vec![];let mut pool=vec![];let mut seen=BTreeSet::new();let mut groups=BTreeSet::new();let mut upstream_scene_rows=BTreeSet::new();
  let mut kind:Option<String>=None;let mut literal:Option<Value>=None;
  for (inputs,output) in [(&r.training,&mut training),(&r.pool,&mut pool)]{
   for req in inputs{
    if req["ledger"]==r.teacher_ledger{return Err("scene and teacher ledgers must be separate".into())}
    let s=Scene::load(self,req.clone())?;
    if s.cells.is_none()||s.counts.iter().any(Option::is_none){return Err("all six acquisition scopes require complete evidence".into())}
    for w in s.receipt["witnesses"].as_array().ok_or("scene witnesses absent")?{
     let l=&w["lineage"];
     if !upstream_scene_rows.insert((str_at(l,"artifact_sha256")?.to_owned(),str_at(l,"row_sha256")?.to_owned())){
      return Err("duplicate upstream scene artifact/row across cases".into())
     }
    }
    if !seen.insert(str_at(&s.receipt,"request_sha256")?.to_owned())||!groups.is_disjoint(&s.groups){
     return Err("repeat case or overlapping declared source groups".into())
    }
    groups.extend(s.groups.iter().cloned());
    if kind.as_ref().is_some_and(|k|k!=&s.kind)||literal.as_ref().is_some_and(|x|x!=&req["literal"]){return Err("mixed declared source kind or literal acquisition contract".into())}
    kind=Some(s.kind.clone());literal=Some(req["literal"].clone());
    output.push(s);
   }
  }
  let cat=catalogue(r.mode);let behavior=exact_catalogue(r.mode)?;
  let raw_class=class_lookup(&behavior)?;
  let domain:Vec<Cells>=serde_json::from_value(behavior["domain"].clone())?;
  let mut class_signatures=BTreeMap::<String,Vec<Answer>>::new();
  for c in behavior["classes"].as_array().ok_or("verified classes missing")?{
   if class_signatures.insert(str_at(c,"class_id")?.into(),serde_json::from_value(c["signature"].clone())?).is_some(){
    return Err("duplicate verified class".into())
   }
  }
  let mut remaining=cat.clone();let mut labeled=vec![];let mut blockage=false;let mut answer_set=BTreeSet::new();
  let mut distinct_designs=BTreeSet::new();let mut labeled_counts=vec![];
  let mut cells_answers=BTreeMap::<Cells,BTreeSet<Answer>>::new();
  let mut upstream_teacher_rows=BTreeSet::new();let mut same_vector_conflict=false;
  for s in &training{
   let(a,e)=label(self,&r,s,&view,&records)?;
   for w in e["witnesses"].as_array().ok_or("teacher witnesses absent")?{
    if !upstream_teacher_rows.insert((str_at(w,"artifact_sha256")?.to_owned(),str_at(w,"row_sha256")?.to_owned())){
     return Err("duplicate upstream teacher artifact/row across cases".into())
    }
   }
   let mut eliminated=vec![];
   if let Some(a)=a{
    let cells=s.cells.ok_or("incomplete acquisition cells")?;
    let values=cells_answers.entry(cells).or_default();values.insert(a);
    if values.len()>1{same_vector_conflict=true}
    let index=domain.binary_search(&cells).map_err(|_|"training scene outside verified domain")?;
    let mut new=vec![];
    for p in remaining{
     let n=s.counts[p.scope].ok_or("incomplete acquisition count")?;
     let id=program_id(p)?;
     let class_id=raw_class.get(&id).ok_or("training candidate has no verified class")?;
     let signed=class_signatures.get(class_id).and_then(|v|v.get(index)).ok_or("training candidate signature absent")?;
     if p.numeric.run(n)!=numeric_independent(p.numeric,n)||p.numeric.run(n)!=*signed||n!=count_cells_independent(&cells,p.scope){return Err("independent training response mismatch".into())}
     if p.numeric.run(n)==a{new.push(p)}else{eliminated.push(id)}
    }remaining=new;
    distinct_designs.insert(s.counts);answer_set.insert(a);labeled_counts.push(s.counts);
   }else{blockage=true;}
   labeled.push(json!({"scene":s.summary(),"label":e,"eliminated_program_ids":eliminated}));
  }
  let mut survivors=BTreeMap::<String,Vec<String>>::new();
  for &p in &remaining{
   let id=program_id(p)?;
   let class_id=raw_class.get(&id).ok_or("verified behavior member absent")?;
   survivors.entry(class_id.clone()).or_default().push(id);
  }
  for ids in survivors.values_mut(){ids.sort();}
  // Complete exact behavior classes either survive together or are all
  // eliminated by the same typed response on a finite-domain scene.
  for c in behavior["classes"].as_array().ok_or("verified classes missing")?{
   if let Some(subset)=survivors.get(str_at(c,"class_id")?){
    let complete:Vec<String>=serde_json::from_value(c["program_ids"].clone())?;
    if *subset!=complete{return Err("training eliminated only part of an exact behavior class".into())}
   }
  }
  let ready=!blockage&&!same_vector_conflict&&remaining.len()==1&&distinct_designs.len()>=3&&answer_set.len()>=2&&
    labeled_counts.iter().any(|c|c[remaining[0].scope]==Some(0));
  let status=if same_vector_conflict{"abstain_conflicting_same_cell_vector_teacher_response"}
   else if blockage{"abstain_unresolved_or_conflicting_teacher_response"}
   else if remaining.is_empty(){"abstain_no_compatible_program"}
   else if ready{"conditional_finite_policy_ready"}
   else if survivors.len()==1&&remaining.len()>1{"abstain_behavior_identified_but_raw_scope_underdetermined"}
   else{"abstain_underdetermined_or_insufficient_distinct_designs"};
  // Only actual stored scene observations constitute the pool. Read no pool
  // response payload: any current label occurrence excludes it before selection.
  let mut choices=vec![];let mut candidates=vec![];
  for (i,s) in pool.iter().enumerate(){
   let e=s.event(&r.construction_id)?;let(pos,neg)=independently_active(&records,&e);
   let eligible=pos.is_empty()&&neg.is_empty();
   let cells=s.cells.ok_or("incomplete prospective cells")?;
   let cell_index=domain.binary_search(&cells).map_err(|_|"prospective scene outside verified domain")?;
   let mut partition=BTreeMap::<Answer,(Vec<String>,BTreeSet<String>)>::new();
   for &p in &remaining{
    let id=program_id(p)?;
    let class_id=raw_class.get(&id).ok_or("missing verified class for pool candidate")?;
    let response=p.numeric.run(count_cells(&cells,p.scope));
    let independent=numeric_independent(p.numeric,count_cells_independent(&cells,p.scope));
    let signed=class_signatures.get(class_id).and_then(|v|v.get(cell_index)).ok_or("missing verified class response")?;
    if response!=independent||response!=*signed||s.counts[p.scope]!=Some(count_cells_independent(&cells,p.scope)){return Err("pool response differs from exact class signature or source counts".into())}
    let entry=partition.entry(response).or_default();
    entry.0.push(id);entry.1.insert(class_id.clone());
   }
   // Explicit independently replayed signature makes each retained class
   // appear in exactly one response bucket, irrespective of raw multiplicity.
   let bucket_classes=partition.values().flat_map(|(_,c)|c.iter()).collect::<Vec<_>>();
   if bucket_classes.len()!=survivors.len()||bucket_classes.iter().copied().collect::<BTreeSet<_>>().len()!=survivors.len(){
    return Err("class duplicated or missing from response buckets".into())
   }
   let elim=survivors.len().saturating_sub(partition.values().map(|(_,c)|c.len()).max().unwrap_or(0));
   let raw_elim=remaining.len().saturating_sub(partition.values().map(|(p,_)|p.len()).max().unwrap_or(0));
   let support=if remaining.len()==1&&!distinct_designs.contains(&s.counts){
    let p=remaining[0];let n=s.counts[p.scope].unwrap();
    if n==0&&!labeled_counts.iter().any(|c|c[p.scope]==Some(0)){3}
    else if !answer_set.contains(&p.numeric.run(n)){2}else if distinct_designs.len()<3{1}else{0}
   }else{0};
   candidates.push(json!({"scene":s.summary(),"eligible_unobserved":eligible,
     "distinct_unmeasured_cell_vector":!cells_answers.contains_key(&cells),
     "partitions":partition.iter().map(|(a,(p,c))|json!({"answer":a,"programs":p.len(),"program_ids":p,"behavior_classes":c.len(),"class_ids":c})).collect::<Vec<_>>(),
     "worst_case_elimination":elim,"raw_program_worst_case_elimination":raw_elim,"corroboration_priority":support}));
   if eligible&&!cells_answers.contains_key(&cells)&&(elim>0||support>0){
    choices.push((std::cmp::Reverse(elim),std::cmp::Reverse(support),str_at(&s.receipt,"request_sha256")?.to_owned(),i))
   }
  }
  choices.sort();let next=if !ready&&!blockage&&!same_vector_conflict&&!remaining.is_empty(){
   choices.first().map(|(_,_,_,i)|json!({"pool_index":i,"scene":pool[*i].summary()}))
  }else{None};
  let application=if let Some(req)=&r.application{
   if !ready{json!({"status":"abstain_no_current_policy"})}
   else{
    if req["ledger"]==r.teacher_ledger||literal.as_ref()!=Some(&req["literal"]){return Err("application literal or ledger contract mismatch".into())}
    match Scene::load(self,req.clone()){
     Ok(s) if kind.as_ref()==Some(&s.kind)=>{
      let p=remaining[0];match members(&s.receipt["projection"],p.scope)?{
       Some(m)=>json!({"status":"conditional_finite_policy_application","scene":s.summary(),"members":m,"conditional_answer":p.numeric.run(m.len() as u8)}),
       None=>json!({"status":"abstain_application_scope_evidence_incomplete","scene":s.summary()})
      }
     },
     _=>json!({"status":"abstain_application_scene_evidence_incomplete_or_conflicting"})
    }
   }
  }else{Value::Null};
  let mut out=json!({"schema":"idea-a9u-scope-behavior-controller-v1","status":status,"request_sha256":sha(&request)?,
   "teacher_revision":view["revision"],"teacher_revision_sha256":view["revision_digest"],"mode":r.mode,
   "catalogue_program_count":cat.len(),"catalogue_sha256":sha(&cat)?,"behavior_catalogue":behavior,"independent_behavior_catalogue_replay_verified":true,
   "remaining_programs":remaining.iter().copied().map(program_json).collect::<Vec<_>>(),
   "remaining_program_ids":remaining.iter().copied().map(program_id).collect::<Res<Vec<_>>>()?,
   "remaining_behavior_classes":survivors,"remaining_behavior_class_count":survivors.len(),
   "same_cell_vector_conflict":same_vector_conflict,"allocation_unit":"exact_finite_behavior_class","activation_unit":"original_raw_program",
   "training":labeled,"distinct_design_count":distinct_designs.len(),"distinct_response_count":answer_set.len(),
   "policy_ready":ready,"pool":candidates,"next":next,"application":application,
   "source_authentication_independently_verified":false,"source_completeness_independently_verified":false,
   "source_group_independence_authenticated":false,"teacher_response_authenticity_authenticated":false,
   "semantic_scope_resolved":false,"human_semantics_acquired":false,"world_commitment":false,"graph_written":false});
  out["receipt_id"]=json!(format!("a9u-scope-{}",sha(&out)?));
  if serde_json::to_vec(&out)?.len()>2*1024*1024{return Err("scope controller receipt bound".into())}
  Ok(out)
 }
 pub fn scope_behavior_controller_verify(&self,request:Value,receipt:Value)->Res<Value>{
  if serde_json::to_vec(&receipt)?.len()>2*1024*1024||self.scope_behavior_controller_run(request)?!=receipt{return Err("current exact scope controller receipt mismatch".into())}
  Ok(json!({"status":"verified_exact_current_scope_behavior_controller_receipt","receipt_id":receipt["receipt_id"],
   "human_semantics_acquired":false,"semantic_scope_resolved":false,"graph_written":false}))
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 use std::{path::PathBuf,time::{SystemTime,UNIX_EPOCH}};
 const T:&str="a9t-scope-teacher-authored";
 const C:&str="opaque-authored-control";
 struct Tmp(PathBuf);
 impl Tmp{fn new()->Self{let p=std::env::temp_dir().join(format!("idea-a9u-scope-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));std::fs::create_dir(&p).unwrap();Self(p)}}
 impl Drop for Tmp{fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
 fn observe(s:&mut Store,ledger:&str,event:Value,src:&str,artifact:&str,locator:String,p:Value,old:Option<usize>)->usize{
  let payload=serde_json::to_string(&p).unwrap();let digest=raw_sha(&payload);
  let o=json!({"source":src,"artifact":artifact,"artifact_digest":digest,"evidence_locator":locator,
   "event":event,"truth":"Positive","extent":"WitnessedOccurrence"});
  let a=json!({"payload":payload,"digest":digest});
  let m=if let Some(i)=old{json!({"op":"correct","old":i,"replacement":o,"artifact":a,"reason":"authored corrected observation"})}
   else{json!({"op":"observe","observation":o,"artifact":a})};
  s.evidence_apply(ledger,m).unwrap()["revision"].as_u64().unwrap() as usize-1
 }
 fn source(s:&mut Store,ledger:&str,id:&str){
  s.evidence_apply(ledger,json!({"op":"source","source":{"id":id,"world":"w","attestation":"author fixture only"}})).unwrap();
 }
 fn make_scene(s:&mut Store,name:&str,cells:&[(bool,bool,bool)],group:&str,ambiguity:bool)->Value{
  make_scene_options(s,name,cells,group,ambiguity,name,false)
 }
 fn make_scene_options(s:&mut Store,name:&str,cells:&[(bool,bool,bool)],group:&str,ambiguity:bool,row:&str,last_nonmatching:bool)->Value{
  let ledger=format!("a9s-scope-{name}");
  s.evidence_init(&ledger).unwrap();source(s,&ledger,"scene-source");
  let items=(0..cells.len()).map(|i|format!("obj-{i}")).collect::<Vec<_>>();
  let layout=json!({"object_ids":items,"box_ids":["left","right"]});
  let scene_hash=sha(&layout).unwrap();let group_hash=raw_sha(group);
  let r=json!({"ledger":ledger,"world":"w","scene_id":name,"observer_id":"observer","time_id":"time",
   "context_sha256":raw_sha("context"),"raw_scene_sha256":scene_hash,"literal":{"shape":"circle","color":"Black"}});
  let objects=cells.iter().enumerate().map(|(i,(b,_,v))|json!({"object_id":items[i],"exists":true,"shape":if last_nonmatching&&i+1==cells.len(){"square"}else{"circle"},"color":"Black","visible":v,
   "box_assignment":{"kind":"box","id":if *b{"left"}else{"right"}}})).collect::<Vec<_>>();
  let members=cells.iter().enumerate().filter(|(_,(_,g,_))|*g).map(|(i,_)|items[i].clone()).collect::<Vec<_>>();
  let mut l=layout;l["kind"]=json!("explicit_identities");
  let p=json!({"schema":"idea-a9s-scope-neutral-observation-packet-v1","world":"w","scene_id":name,"observer_id":"observer","time_id":"time",
   "context_sha256":r["context_sha256"],"raw_scene_sha256":scene_hash,"lineage":{"source_id":"scene-source","source_kind":"authored_development_control",
    "artifact_sha256":raw_sha("scene-artifact"),"license_sha256":raw_sha("authored"),"row_sha256":raw_sha(row),"group_sha256":group_hash,"authority_receipt_sha256":raw_sha("authored authority")},
   "layout":l,"inventory":{"complete":true,"present_ids":items},"objects":objects,
   "groups":[{"group_id":"g","complete_member_ids":members,"memberships":[]}],"complete_box_catalog":["left","right"],
   "box_reference":{"complete":true,"candidates":if ambiguity{json!(["left","right"])}else{json!(["left"])}},
   "group_reference":{"complete":true,"candidates":["g"]}});
  let e=json!({"world":"w","predicate":"a9s-scope-neutral-scene-observation","agent":name,
   "theme":format!("context-{}",r["context_sha256"].as_str().unwrap()),"time":"time","recipient":"observer"});
  observe(s,&ledger,e,"scene-source","idea-a9s-scope-neutral-observation-packet-v1",format!("a9s-scope-row-{}",raw_sha(row)),p,None);
  r
 }
 fn put_label(s:&mut Store,req:&Value,answer:Value,row:&str,old:Option<usize>)->usize{
  put_mode_label(s,req,answer,row,old,"count")
 }
 fn put_mode_label(s:&mut Store,req:&Value,answer:Value,row:&str,old:Option<usize>,mode:&str)->usize{
  let scene=Scene::load(s,req.clone()).unwrap();
  let hash=raw_sha(row);
  let p=json!({"schema":LABEL,"source_id":"teacher","source_kind":"authored_development_control",
   "construction_id":C,"mode":mode,"scene_request_sha256":scene.receipt["request_sha256"],
   "scene_receipt_id":scene.receipt["receipt_id"],"answer":answer,"artifact_sha256":raw_sha("teacher-artifact"),
   "license_sha256":raw_sha("authored"),"row_sha256":hash,"group_sha256":scene.groups.first().unwrap(),"authority_receipt_sha256":raw_sha("teacher authored")});
  observe(s,T,serde_json::to_value(scene.event(C).unwrap()).unwrap(),"teacher",LABEL,format!("a9t-teacher-row-{hash}"),p,old)
 }
 fn request(training:Vec<Value>,pool:Vec<Value>,application:Option<Value>)->Value{
  json!({"construction_id":C,"mode":"count","teacher_ledger":T,"training":training,"pool":pool,"application":application})
 }
 #[test]
 fn real_store_current_revision_acquisition_selection_and_application(){
  let tmp=Tmp::new();let db=tmp.0.join("idea.grafeo");let mut s=Store::open(&db).unwrap();
  s.evidence_init(T).unwrap();source(&mut s,T,"teacher");
  let a=make_scene(&mut s,"zero",&[],"a",false);
  let b=make_scene(&mut s,"two",&[(true,false,false),(false,true,true)],"b",false);
  let c=make_scene(&mut s,"one",&[(false,false,false)],"c",false);
  let d=make_scene(&mut s,"apply",&[(true,true,true),(false,false,false),(false,false,true)],"d",true);
  let q=request(vec![],vec![a.clone(),b.clone(),c.clone()],None);
  let out=s.scope_behavior_controller_run(q.clone()).unwrap();
  assert_eq!(out["catalogue_program_count"],6);assert!(out["next"].is_object());assert_eq!(out["policy_ready"],false);
  put_label(&mut s,&a,json!(0),"zero",None);put_label(&mut s,&b,json!(2),"two",None);
  let q=request(vec![a.clone(),b.clone()],vec![c.clone()],None);
  let out=s.scope_behavior_controller_run(q).unwrap();assert_eq!(out["remaining_programs"].as_array().unwrap().len(),1);assert_eq!(out["policy_ready"],false);assert!(out["next"].is_object());
  let old=put_label(&mut s,&c,json!(1),"one",None);
  let q=request(vec![a.clone(),b.clone(),c.clone()],vec![],Some(d));
  let before=s.evidence_view(T).unwrap();let out=s.scope_behavior_controller_run(q.clone()).unwrap();
  assert_eq!(out["policy_ready"],true);assert_eq!(out["application"]["conditional_answer"],3);
  assert_eq!(out["remaining_programs"][0]["scope_candidate"],"whole_existing");assert_eq!(out["human_semantics_acquired"],false);assert_eq!(out["semantic_scope_resolved"],false);
  assert_eq!(s.evidence_view(T).unwrap(),before);
  s.close().unwrap();let mut s=Store::open(&db).unwrap();
  assert_eq!(s.scope_behavior_controller_run(q.clone()).unwrap(),out);
  assert!(s.scope_behavior_controller_verify(q.clone(),out.clone()).is_ok());
  let mut tampered=out.clone();tampered["application"]["conditional_answer"]=json!(2);assert!(s.scope_behavior_controller_verify(q.clone(),tampered).is_err());
  put_label(&mut s,&c,json!(0),"one-fixed",Some(old));
  let changed=s.scope_behavior_controller_run(q.clone()).unwrap();assert_eq!(changed["policy_ready"],false);
  assert!(s.scope_behavior_controller_verify(q,out).is_err());s.close().unwrap();
 }
 #[test]
 fn actual_store_distinct_group_conflict_and_ambiguity_refusals(){
  let tmp=Tmp::new();let db=tmp.0.join("idea.grafeo");let mut s=Store::open(&db).unwrap();
  s.evidence_init(T).unwrap();source(&mut s,T,"teacher");
  let a=make_scene(&mut s,"a",&[(true,false,false)],"shared",false);
  let b=make_scene(&mut s,"b",&[(false,true,true)],"shared",false);
  assert!(s.scope_behavior_controller_run(request(vec![],vec![a.clone(),b],None)).is_err());
  let amb=make_scene(&mut s,"amb",&[(true,true,true)],"amb",true);
  assert!(s.scope_behavior_controller_run(request(vec![],vec![amb],None)).is_err());
  put_label(&mut s,&a,json!(1),"a1",None);put_label(&mut s,&a,json!(0),"a2",None);
  let out=s.scope_behavior_controller_run(request(vec![a],vec![],None)).unwrap();
  assert_eq!(out["status"],"abstain_unresolved_or_conflicting_teacher_response");assert_eq!(out["policy_ready"],false);assert!(out["next"].is_null());
  s.close().unwrap();
 }
 #[test]
 fn actual_store_joint_bool_acquires_scope_and_numeric_truth_table(){
  let tmp=Tmp::new();let db=tmp.0.join("idea.grafeo");let mut s=Store::open(&db).unwrap();
  s.evidence_init(T).unwrap();source(&mut s,T,"teacher");
  let mut scenes=vec![];
  for n in 0..=4{
   let name=format!("joint-{n}");let cells=vec![(false,false,false);n];
   let scene=make_scene(&mut s,&name,&cells,&name,false);
   put_mode_label(&mut s,&scene,json!(n==2),&name,None,"joint_bool");scenes.push(scene);
  }
  let app=make_scene(&mut s,"joint-apply",&[(true,true,true),(false,false,false)],"joint-app",false);
  let mut q=request(scenes,vec![],Some(app));q["mode"]=json!("joint_bool");
  let out=s.scope_behavior_controller_run(q.clone()).unwrap();
  assert_eq!(out["catalogue_program_count"],78);
  assert_eq!(out["policy_ready"],true);assert_eq!(out["remaining_programs"][0]["scope_candidate"],"whole_existing");
  assert_eq!(out["remaining_programs"][0]["numeric"],json!({"op":"eq","arg":2}));
  assert_eq!(out["application"]["conditional_answer"],true);
  s.close().unwrap();let s=Store::open(&db).unwrap();assert_eq!(s.scope_behavior_controller_run(q).unwrap(),out);s.close().unwrap();
 }
 #[test]
 fn complete_independent_behavior_catalogue_and_tamper_refusals(){
  assert_eq!(domain(),domain_independent());assert_eq!(domain().len(),495);
  for (mode,n,k) in [(Mode::Count,6,6),(Mode::JointBool,78,68)]{
   let p=exact_catalogue(mode).unwrap();assert_eq!(p["catalogue_program_count"],n);assert_eq!(p["behavior_class_count"],k);
   independently_replay_catalogue(mode,&p).unwrap();
   let mut b=p.clone();b["domain"][0][0]=json!(1);assert!(independently_replay_catalogue(mode,&b).is_err());
   let mut b=p.clone();b["programs"].as_array_mut().unwrap().pop();assert!(independently_replay_catalogue(mode,&b).is_err());
   let mut b=p.clone();b["classes"][0]["signature"][0]=Value::Null;assert!(independently_replay_catalogue(mode,&b).is_err());
   let mut b=p.clone();b["classes"][0]["program_ids"].as_array_mut().unwrap().pop();assert!(independently_replay_catalogue(mode,&b).is_err());
   let mut b=p.clone();b["programs"][0]["program"]["numeric"]=json!({"op":"eq","arg":99});assert!(independently_replay_catalogue(mode,&b).is_err());
  }
 }
 #[test]
 fn actual_store_behavior_class_counterexample_exact_attention_and_cold(){
  let tmp=Tmp::new();let db=tmp.0.join("idea.grafeo");let mut s=Store::open(&db).unwrap();
  s.evidence_init(T).unwrap();source(&mut s,T,"teacher");
  let z=make_scene(&mut s,"counter-zero",&[],"zero-group",false);
  let p=make_scene(&mut s,"counter-p",&[(true,true,true),(true,true,true)],"p-group",false);
  let q=make_scene(&mut s,"counter-q",&[(true,true,true),(true,true,true),(true,true,false)],"q-group",false);
  put_mode_label(&mut s,&z,json!(true),"counter-zero",None,"joint_bool");
  let mut spec=request(vec![z.clone()],vec![p.clone(),q.clone()],None);spec["mode"]=json!("joint_bool");
  let out=s.scope_behavior_controller_run(spec.clone()).unwrap();
  assert_eq!(out["remaining_programs"].as_array().unwrap().len(),30);assert_eq!(out["remaining_behavior_class_count"],25);
  assert_eq!(out["pool"][0]["scene"]["counts"],json!([2,2,2,2,2,2]));
  assert_eq!(out["pool"][1]["scene"]["counts"],json!([3,2,3,2,3,2]));
  assert_eq!(out["pool"][0]["scene"]["cells"],json!([0,0,0,0,0,0,0,2]));
  assert_eq!(out["pool"][1]["scene"]["cells"],json!([0,0,0,0,0,0,1,2]));
  assert_eq!(out["pool"][0]["raw_program_worst_case_elimination"],12);
  assert_eq!(out["pool"][1]["raw_program_worst_case_elimination"],15);
  assert_eq!(out["pool"][0]["worst_case_elimination"],12);
  assert_eq!(out["pool"][1]["worst_case_elimination"],10);
  let b=|i:usize,ans:bool,k:&str|out["pool"][i]["partitions"].as_array().unwrap().iter().find(|r|r["answer"]==ans).unwrap()[k].as_u64().unwrap();
  assert_eq!((b(0,true,"programs"),b(0,false,"programs"),b(0,true,"behavior_classes"),b(0,false,"behavior_classes")),(18,12,13,12));
  assert_eq!((b(1,true,"programs"),b(1,false,"programs"),b(1,true,"behavior_classes"),b(1,false,"behavior_classes")),(15,15,10,15));
  assert_eq!(out["next"]["pool_index"],0);assert_eq!(out["policy_ready"],false);
  let mut reversed=request(vec![z],vec![q,p],None);reversed["mode"]=json!("joint_bool");
  let rev=s.scope_behavior_controller_run(reversed).unwrap();assert_eq!(rev["next"]["pool_index"],1);
  assert_eq!(rev["next"]["scene"],out["next"]["scene"]);
  s.close().unwrap();let s=Store::open(&db).unwrap();
  assert_eq!(s.scope_behavior_controller_run(spec.clone()).unwrap(),out);
  assert!(s.scope_behavior_controller_verify(spec,out).is_ok());s.close().unwrap();
 }
 #[test]
 fn actual_store_extensional_single_class_never_activates_raw_scope(){
  let tmp=Tmp::new();let db=tmp.0.join("idea.grafeo");let mut s=Store::open(&db).unwrap();
  s.evidence_init(T).unwrap();source(&mut s,T,"teacher");let mut scenes=vec![];
  for n in 0..=4{
   let name=format!("constant-{n}");let scene=make_scene(&mut s,&name,&vec![(true,true,true);n],&name,false);
   put_mode_label(&mut s,&scene,json!(true),&name,None,"joint_bool");scenes.push(scene);
  }
  let mut spec=request(scenes,vec![],None);spec["mode"]=json!("joint_bool");
  let out=s.scope_behavior_controller_run(spec).unwrap();
  assert_eq!(out["remaining_behavior_class_count"],1);assert_eq!(out["remaining_program_ids"].as_array().unwrap().len(),6);
  assert_eq!(out["status"],"abstain_behavior_identified_but_raw_scope_underdetermined");
  assert_eq!(out["policy_ready"],false);assert_eq!(out["human_semantics_acquired"],false);s.close().unwrap();
 }
 #[test]
 fn actual_store_all_eight_cells_nonmatching_and_duplicate_row_conflict(){
  let tmp=Tmp::new();let db=tmp.0.join("idea.grafeo");let mut s=Store::open(&db).unwrap();
  s.evidence_init(T).unwrap();source(&mut s,T,"teacher");
  for i in 0..8{
   let name=format!("cell-{i}");let scene=make_scene_options(&mut s,&name,&[(i>=4,i%4>=2,i%2==1),(true,true,true)],&name,false,&name,true);
   let a=Scene::load(&s,scene).unwrap();let mut expected=[0;8];expected[i]=1;
   assert_eq!(a.cells,Some(expected));assert_eq!(a.cell_members.unwrap()[i],BTreeSet::from(["obj-0".into()]));
  }
  let a=make_scene_options(&mut s,"same-a",&[(true,false,false)],"aa",false,"shared-row",false);
  let b=make_scene_options(&mut s,"same-b",&[(true,false,false)],"bb",false,"shared-row",false);
  assert!(s.scope_behavior_controller_run(request(vec![],vec![a,b],None)).is_err());
  let a=make_scene(&mut s,"conflict-a",&[(true,false,false)],"aa1",false);
  let b=make_scene(&mut s,"conflict-b",&[(true,false,false)],"bb1",false);
  put_label(&mut s,&a,json!(1),"same-teacher-row",None);put_label(&mut s,&b,json!(0),"same-teacher-row",None);
  assert!(s.scope_behavior_controller_run(request(vec![a,b],vec![],None)).is_err());
  let a=make_scene(&mut s,"conflict-c",&[(true,false,false)],"cc1",false);
  let b=make_scene(&mut s,"conflict-d",&[(true,false,false)],"dd1",false);
  put_label(&mut s,&a,json!(1),"conflict-c",None);put_label(&mut s,&b,json!(0),"conflict-d",None);
  let out=s.scope_behavior_controller_run(request(vec![a,b],vec![],None)).unwrap();
  assert_eq!(out["status"],"abstain_conflicting_same_cell_vector_teacher_response");assert_eq!(out["policy_ready"],false);
  let unknown=make_scene(&mut s,"unknown",&[(true,true,true)],"unknown1",false);
  let out=s.scope_behavior_controller_run(request(vec![unknown],vec![],None)).unwrap();
  assert_eq!(out["status"],"abstain_unresolved_or_conflicting_teacher_response");assert_eq!(out["remaining_program_ids"].as_array().unwrap().len(),6);
  s.close().unwrap();
 }
 #[test]
 fn finite_numeric_classes_and_scope_counts(){
  assert_eq!(catalogue(Mode::Count).len(),6);assert_eq!(catalogue(Mode::JointBool).len(),78);
 }
}
