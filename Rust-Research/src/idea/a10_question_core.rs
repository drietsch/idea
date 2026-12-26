//! A10 staged strict scoped question and authority reducer. No graph access,
//! language routing, or executable proof claims here. The canonical Store
//! adapter must produce the complete authenticated census and typed probes
//! under one current immutable generation. This module checks wire shape,
//! inventory closure, resource totals and conservative cross-policy consensus.
use serde::{Deserialize,Serialize,de::{self,Visitor,MapAccess,SeqAccess}};
use serde_json::{Value,json};
use sha2::{Sha256,Digest};
use std::collections::{BTreeMap,BTreeSet};
use std::fmt;
pub type CoreResult<T>=Result<T,String>;

pub const MAX_INPUT_BYTES:usize=4*1024*1024;
pub const MAX_RAW_BYTES:usize=1024;
pub const MAX_TOKENS:usize=16;
pub const MAX_ROOTS:usize=32;
pub const MAX_BOOK_RECORDS:usize=50_000;
pub const MAX_ROWS:usize=4096;
pub const MAX_AUTHORITY_RECORD_BYTES:usize=128*1024*1024;
pub const MAX_RETAINED_PIN_BYTES:usize=32*1024*1024;
pub const MAX_HISTORICAL_RECORDS:usize=8192;
pub const MAX_TRUTH_EVALUATIONS:usize=250_000;
pub const MAX_MANIFEST_PROJECTIONS:usize=64;
pub const MAX_RECEIPT_BYTES:usize=2*1024*1024;
const MAX_REASON_BYTES:usize=16384;
pub const RECEIPT_SCHEMA:&str="idea-a10-unified-question-receipt-v1";

fn valid_id(id:&str)->bool{
 !id.is_empty()&&id.len()<=160&&!id.contains(':')&&!id.chars().any(char::is_control)
}
fn valid_digest(s:&str)->bool{
 s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))
}
fn sha(x:&impl Serialize)->CoreResult<String>{
 Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(x).map_err(|e|e.to_string())?)))
}

/// JSON duplicate fields cannot be recovered after parsing to Value. This
/// visitor rejects duplicates recursively while preserving the original types.
struct StrictValue(Value);
impl<'de> Deserialize<'de> for StrictValue{
 fn deserialize<D:de::Deserializer<'de>>(d:D)->Result<Self,D::Error>{
  struct V;
  impl<'de> Visitor<'de> for V{
   type Value=StrictValue;
   fn expecting(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.write_str("JSON value with no duplicate object keys")}
   fn visit_bool<E:de::Error>(self,v:bool)->Result<Self::Value,E>{Ok(StrictValue(Value::Bool(v)))}
   fn visit_i64<E:de::Error>(self,v:i64)->Result<Self::Value,E>{Ok(StrictValue(v.into()))}
   fn visit_u64<E:de::Error>(self,v:u64)->Result<Self::Value,E>{Ok(StrictValue(v.into()))}
   fn visit_f64<E:de::Error>(self,v:f64)->Result<Self::Value,E>{
    serde_json::Number::from_f64(v).map(|n|StrictValue(Value::Number(n))).ok_or_else(||E::custom("nonfinite JSON number"))
   }
   fn visit_str<E:de::Error>(self,v:&str)->Result<Self::Value,E>{Ok(StrictValue(v.into()))}
   fn visit_string<E:de::Error>(self,v:String)->Result<Self::Value,E>{Ok(StrictValue(v.into()))}
   fn visit_unit<E:de::Error>(self)->Result<Self::Value,E>{Ok(StrictValue(Value::Null))}
   fn visit_none<E:de::Error>(self)->Result<Self::Value,E>{Ok(StrictValue(Value::Null))}
   fn visit_seq<A:SeqAccess<'de>>(self,mut a:A)->Result<Self::Value,A::Error>{
    let mut v=vec![];while let Some(x)=a.next_element::<StrictValue>()?{v.push(x.0)}
    Ok(StrictValue(Value::Array(v)))
   }
   fn visit_map<A:MapAccess<'de>>(self,mut a:A)->Result<Self::Value,A::Error>{
    let mut m=serde_json::Map::new();
    while let Some(k)=a.next_key::<String>()?{
     if m.contains_key(&k){return Err(de::Error::custom("duplicate JSON object key"))}
     m.insert(k,a.next_value::<StrictValue>()?.0);
    }
    Ok(StrictValue(Value::Object(m)))
   }
  }
  d.deserialize_any(V)
 }
}
pub fn parse_strict_json(bytes:&[u8])->CoreResult<Value>{
 if bytes.len()>MAX_INPUT_BYTES{return Err("A10 strict JSON byte bound".into())}
 let mut d=serde_json::Deserializer::from_slice(bytes);
 let v=StrictValue::deserialize(&mut d).map_err(|e|e.to_string())?;
 d.end().map_err(|e|e.to_string())?;Ok(v.0)
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum Extent{
 PointTicks{ticks:[String;3]},
 Interval{interval_id:String,start:u8,end:u8},
}
impl Extent{
 pub fn validate(&self)->CoreResult<()>{
  match self{
   Self::PointTicks{ticks}=>{
    if ticks.iter().any(|s|!valid_id(s))||ticks.iter().collect::<BTreeSet<_>>().len()!=3{return Err("A10 invalid exact ordered point tick IDs".into())}
   }
   Self::Interval{interval_id,start,end}=>{
    if !valid_id(interval_id)||start>=end||*end>20{return Err("A10 invalid interval identity/endpoints".into())}
   }
  }Ok(())
 }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct RequestScope{pub ledger:String,pub world:String,#[serde(default)] pub extent:Option<Extent>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct QuestionRequest{pub question:String,pub scope:RequestScope}
/// Match A9x token boundaries, no casefolding, stemming or normalization.
pub fn raw_token_count(raw:&str)->usize{
 let mut in_word=false;let mut n=0;
 for c in raw.chars(){
  if c.is_alphanumeric()||c=='_'{if !in_word{n+=1;in_word=true}}
  else{in_word=false;if !c.is_whitespace(){n+=1}}
 }n
}
impl QuestionRequest{
 pub fn validate(&self)->CoreResult<()>{
  if self.question.is_empty()||self.question.len()>MAX_RAW_BYTES||self.question.chars().any(|c|c.is_control()&&!c.is_whitespace())||
    !(1..=MAX_TOKENS).contains(&raw_token_count(&self.question)){
   return Err("A10 raw question byte/token bound or invalid control".into())
  }
  if !valid_id(&self.scope.ledger)||!valid_id(&self.scope.world){return Err("A10 explicit valid ledger/world required".into())}
  if let Some(e)=&self.scope.extent{e.validate()?}
  Ok(())
 }
}
pub fn question_request(v:Value)->CoreResult<QuestionRequest>{
 let r:QuestionRequest=serde_json::from_value(v).map_err(|e|e.to_string())?;r.validate()?;Ok(r)
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum PhysicalScope{
 PointTicks{ledger:String,world:String,ticks:[String;3],class_id:String,place_id:String},
 Interval{ledger:String,world:String,interval_id:String,start:u8,end:u8,class_id:String,place_id:String},
}
impl PhysicalScope{
 pub fn extent(&self)->Extent{match self{
  Self::PointTicks{ticks,..}=>Extent::PointTicks{ticks:ticks.clone()},
  Self::Interval{interval_id,start,end,..}=>Extent::Interval{interval_id:interval_id.clone(),start:*start,end:*end},
 }}
 pub fn locator(&self)->(&str,&str){match self{
  Self::PointTicks{ledger,world,..}|Self::Interval{ledger,world,..}=>(ledger,world),
 }}
 pub fn validate(&self)->CoreResult<()>{
  let(a,b)=self.locator();
  let(c,p)=match self{
   Self::PointTicks{class_id,place_id,..}|Self::Interval{class_id,place_id,..}=>(class_id,place_id),
  };
  if !valid_id(a)||!valid_id(b)||!valid_id(c)||!valid_id(p)||c==p{
   return Err("A10 invalid grounded physical scope identity".into())
  }
  if let Self::Interval{interval_id,..}=self{if interval_id==c||interval_id==p{return Err("A10 ambiguous typed interval identity".into())}}
  self.extent().validate()
 }
 pub fn matches_locator(&self,r:&QuestionRequest)->bool{
  let(a,b)=self.locator();a==r.scope.ledger&&b==r.scope.world
 }
 pub fn matches_request(&self,r:&QuestionRequest)->bool{
  self.matches_locator(r)&&r.scope.extent.as_ref().is_none_or(|x|*x==self.extent())
 }
}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
pub enum Disposition{Excluded,Unresolved,Stale,Candidate}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct CandidateRow{pub identity:Value,pub answer:Option<bool>,pub scope:PhysicalScope}
#[derive(Clone,Copy,Debug,Default,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct ProbeWork{pub historical_records:usize,pub truth_evaluations:usize,pub manifest_projections:usize}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Probe{
 pub disposition:Disposition,pub reason:String,pub scope:Option<PhysicalScope>,pub rows:Vec<CandidateRow>,
 pub authority:Value,pub work:ProbeWork,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct RootProbe{pub root_key:String,pub probe:Value}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct WorkTotals{
 pub book_records:usize,pub authority_record_bytes:usize,pub retained_pin_bytes:usize,
 pub historical_records:usize,pub truth_evaluations:usize,pub manifest_projections:usize,
 pub inventory_complete:bool,pub cap_complete:bool,pub scope_resolved:bool,
}
impl Default for WorkTotals{
 fn default()->Self{Self{book_records:0,authority_record_bytes:0,retained_pin_bytes:0,historical_records:0,
 truth_evaluations:0,manifest_projections:0,inventory_complete:true,cap_complete:true,scope_resolved:true}}
}
impl WorkTotals{
 fn add_probe(&mut self,w:ProbeWork){
  // Saturation is used only to preserve a fail-closed count on overflow.
  for(dst,src)in [(&mut self.historical_records,w.historical_records),(&mut self.truth_evaluations,w.truth_evaluations),(&mut self.manifest_projections,w.manifest_projections)]{
   match dst.checked_add(src){Some(n)=>*dst=n,None=>{*dst=usize::MAX;self.cap_complete=false}}
  }
 }
 fn exceeded(&self)->bool{
  !self.cap_complete||self.book_records>MAX_BOOK_RECORDS||self.authority_record_bytes>MAX_AUTHORITY_RECORD_BYTES||
   self.retained_pin_bytes>MAX_RETAINED_PIN_BYTES||self.historical_records>MAX_HISTORICAL_RECORDS||
   self.truth_evaluations>MAX_TRUTH_EVALUATIONS||self.manifest_projections>MAX_MANIFEST_PROJECTIONS
 }
}
/// Exact typed validation. The adapter supplies the authority object's
/// cryptographic/graph semantics; this shape checker does not authenticate it.
/// Require all nullable fields to exist: serde Option by itself accepts
/// absent fields, which would otherwise let a missing result mimic unknown.
pub fn validate_probe(v:&Value,r:&QuestionRequest)->CoreResult<Probe>{
 let fields=["disposition","reason","scope","rows","authority","work"];
 let obj=v.as_object().ok_or("A10 probe not object")?;
 if obj.len()!=fields.len()||fields.iter().any(|k|!obj.contains_key(*k)){return Err("A10 exact probe fields required".into())}
 let rows=obj["rows"].as_array().ok_or("A10 probe rows not array")?;
 if rows.len()>MAX_ROWS{return Err("A10 individual probe row bound".into())}
 for row in rows{
  let o=row.as_object().ok_or("A10 candidate row not object")?;
  if o.len()!=3||["identity","answer","scope"].iter().any(|k|!o.contains_key(*k)){return Err("A10 candidate row exact fields required".into())}
 }
 let p:Probe=serde_json::from_value(v.clone()).map_err(|e|e.to_string())?;
 if p.reason.is_empty()||p.reason.len()>MAX_REASON_BYTES||p.reason.contains('\0')||
    p.authority.as_object().is_none_or(|o|o.is_empty()){
  return Err("A10 probe reason and nonempty typed authority required".into())
 }
 if let Some(s)=&p.scope{
  s.validate()?;
  if !s.matches_locator(r){return Err("A10 probe scope locator mismatch".into())}
 }
 if p.disposition==Disposition::Excluded&&!p.rows.is_empty(){return Err("A10 verified exclusion cannot emit candidate rows".into())}
 if p.disposition==Disposition::Candidate&&p.rows.is_empty(){return Err("A10 current candidate probe has no rows".into())}
 let mut identities=BTreeSet::new();
 for row in &p.rows{
  row.scope.validate()?;
  if row.identity.is_null()||!identities.insert(serde_json::to_vec(&row.identity).map_err(|e|e.to_string())?){
   return Err("A10 null or duplicate raw candidate identity within root".into())
  }
  if !row.scope.matches_locator(r){return Err("A10 candidate row locator mismatch".into())}
  if p.disposition==Disposition::Candidate&&!row.scope.matches_request(r){return Err("A10 live candidate contradicts explicit request extent".into())}
 }
 if p.disposition==Disposition::Candidate{
  if let Some(s)=&p.scope{
   if !s.matches_request(r)||!p.rows.iter().any(|x|x.scope==*s){return Err("A10 aggregate candidate scope not supported by rows".into())}
  }
 }
 Ok(p)
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct CensusChild{key:String,kind:String,sha256:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct CensusEntry{
 root_key:String,family:String,id:String,kind:String,record_sha256:String,children:Vec<CensusChild>,
}
fn family(f:&str)->Option<(&'static str,&'static str,&'static str,&'static str,usize)>{
 match f{
  "a9x"=>Some(("a9x-event","IdeaA9xEventFrameInquiry","IdeaA9xEventFrameMeasurement","IdeaA9xEventFrameActivation",256)),
  "a9y"=>Some(("a9y-factor","IdeaA9yFactorInquiry","IdeaA9yFactorMeasurement","IdeaA9yFactorActivation",64)),
  "a9z"=>Some(("a9z-interval","IdeaA9zIntervalInquiry","IdeaA9zIntervalMeasurement","IdeaA9zIntervalActivation",64)),
  _=>None,
 }
}
fn validate_census_entry(e:&CensusEntry)->CoreResult<()>{
 let(prefix,kind,measurement,activation,max)=family(&e.family).ok_or("A10 unsupported census family")?;
 if !valid_id(&e.id)||!valid_digest(&e.record_sha256)||e.kind!=kind||e.root_key!=format!("{prefix}:{}",e.id){
  return Err("A10 census root key/kind/id/digest mismatch".into())
 }
 if e.children.len()>max.saturating_mul(2){return Err("A10 census child bound".into())}
 let mut n_obs=0;let mut n_act=0;
 let mut previous:Option<&str>=None;
 let root_prefix=format!("{}:",e.root_key);
 for child in &e.children{
  if previous.is_some_and(|p|p>=child.key.as_str())||!valid_digest(&child.sha256){
   return Err("A10 unsorted/duplicate/malformed census child".into())
  }
  previous=Some(&child.key);
  let tail=child.key.strip_prefix(&root_prefix).ok_or("A10 orphan/malformed census child")?;
  let (role,num)=tail.split_once(':').ok_or("A10 malformed numbered child")?;
  if num.len()!=8||!num.bytes().all(|b|b.is_ascii_digit()){return Err("A10 malformed child ordinal".into())}
  let idx:usize=num.parse().map_err(|_|"A10 malformed child ordinal")?;
  match role{
   "obs" if child.kind==measurement&&idx==n_obs=>n_obs+=1,
   "activation" if child.kind==activation&&idx==n_act=>n_act+=1,
   _=>return Err("A10 census child kind/ordinal mismatch".into())
  }
 }
 if n_obs>max||n_act>max||n_act>n_obs{return Err("A10 census history count bound".into())}
 Ok(())
}
/// Validates the exact census shape and its equality to the root vector. Root
/// Store still independently proves completeness vs real committed Book and
/// typed records/links. The reducer never invents or infers omitted roots.
fn validate_census(inventory:&Value,root_keys:&[String],generation:&str,book_records:usize)->CoreResult<()>{
 let o=inventory.as_object().ok_or("A10 census not object")?;
 let fields=["roots","record_count","logical_sha256","manifest_catalogue","operator_inventory"];
 if o.len()!=fields.len()||fields.iter().any(|k|!o.contains_key(*k)){return Err("A10 census exact fields required".into())}
 if !valid_digest(generation)||o["logical_sha256"].as_str()!=Some(generation)||
    o["record_count"].as_u64().and_then(|n|usize::try_from(n).ok())!=Some(book_records)||
    o["manifest_catalogue"].is_null()||o["operator_inventory"].is_null(){
  return Err("A10 census does not bind generation/count/catalogues".into())
 }
 let raw=o["roots"].as_array().ok_or("A10 census roots not array")?;
 if raw.len()>MAX_ROOTS||root_keys.len()>MAX_ROOTS||raw.len()!=root_keys.len()||
    root_keys.windows(2).any(|p|p[0]>=p[1]){
  return Err("A10 incomplete, unsorted, duplicate or bounded root vector".into())
 }
 let entries:Vec<CensusEntry>=serde_json::from_value(o["roots"].clone()).map_err(|e|e.to_string())?;
 let mut total=0usize;
 for(e,k)in entries.iter().zip(root_keys){
  if &e.root_key!=k{return Err("A10 census root vector equality mismatch".into())}
  validate_census_entry(e)?;
  total=total.checked_add(1+e.children.len()).ok_or("A10 census child count overflow")?;
 }
 if total>book_records{return Err("A10 census record count exceeds committed Book".into())}
 Ok(())
}
fn seal(mut v:Value)->CoreResult<Value>{
 let digest=sha(&v)?;
 v["receipt_sha256"]=json!(digest);Ok(v)
}
fn wire_len(v:&Value)->CoreResult<usize>{serde_json::to_vec(v).map(|x|x.len()).map_err(|e|e.to_string())}

/// Cross-policy unanimity reducer over the full typed input. This is not a
/// route selector: no word-to-family mapping and no first successful result.
/// Baseline work is common/census/metred work, excluding each unmetered
/// per-probe counter. Sum conservatively. Any malformed/omitted/over-budget
/// inventory is a typed refusal and cannot be masked by a successful policy.
pub fn reduce(request:&QuestionRequest,generation:&str,inventory:Value,root_keys:&[String],probes:Vec<RootProbe>,base:WorkTotals,diagnostic:Value)->CoreResult<Value>{
 let mut errors=vec![];
 let request_error=request.validate().err();
 if let Err(e)=validate_census(&inventory,root_keys,generation,base.book_records){errors.push(e)}
 if probes.len()!=root_keys.len()||probes.iter().map(|p|&p.root_key).ne(root_keys.iter()){
  errors.push("A10 complete ordered root/probe bijection mismatch".into())
 }
 let activated: BTreeMap<String,bool>=inventory["roots"].as_array().into_iter().flatten().filter_map(|e|{
  Some((e["root_key"].as_str()?.to_owned(),e["children"].as_array()?.iter().any(|c|c["key"].as_str().is_some_and(|k|k.contains(":activation:")))))
 }).collect();
 let mut totals=base;
 let mut rows_count=0usize;
 let mut scopes=BTreeSet::<PhysicalScope>::new();
 let mut known=BTreeSet::<bool>::new();
 let mut stale=false;let mut contradiction=false;let mut unresolved=!base.scope_resolved;
 let mut live_rows=0usize;
 for p in &probes{
  // Count every raw row even when malformed. Never resume from a prefix.
  let n=p.probe["rows"].as_array().map(Vec::len).unwrap_or(0);
  match rows_count.checked_add(n){Some(n)=>rows_count=n,None=>{rows_count=usize::MAX;totals.cap_complete=false}}
  match validate_probe(&p.probe,request){
   Ok(v)=>{
    totals.add_probe(v.work);
    if matches!(v.disposition,Disposition::Candidate|Disposition::Stale)&&activated.get(&p.root_key)!=Some(&true){
     errors.push(format!("{}: A10 current/stale authority lacks any census activation child",p.root_key));
    }
    if v.disposition==Disposition::Excluded{continue}
    if let Some(s)=v.scope{scopes.insert(s);}
    if matches!(v.disposition,Disposition::Stale|Disposition::Unresolved){
     if v.authority["contradictory_active_evidence"]==true{contradiction=true;}
     if let Some(raw)=v.authority.get("candidate_scopes"){
      match serde_json::from_value::<Vec<PhysicalScope>>(raw.clone()){
       Ok(ss) if ss.len()<=MAX_ROWS && ss.iter().all(|s|s.validate().is_ok()&&s.matches_locator(request))=>{scopes.extend(ss);},
       _=>errors.push(format!("{}: malformed complete possible-scope inventory",p.root_key)),
      }
     }
    }

    match v.disposition{
     Disposition::Excluded=>unreachable!(),
     Disposition::Stale=>stale=true,
     Disposition::Unresolved=>{
      // Typed, exact adapter classification: never inspect arbitrary error text.
      if v.reason=="contradictory_active_evidence"{contradiction=true}else{unresolved=true}
     }
     Disposition::Candidate=>{}
    }
    for row in v.rows{
     scopes.insert(row.scope);
     if v.disposition==Disposition::Candidate{
      live_rows=live_rows.saturating_add(1);
      match row.answer{Some(x)=>{known.insert(x);},None=>unresolved=true}
     }
    }
   }
   Err(e)=>errors.push(format!("{}: {}",p.root_key,e)),
  }
 }
 if root_keys.len()>MAX_ROOTS||probes.len()>MAX_ROOTS||rows_count>MAX_ROWS{totals.cap_complete=false}
 // Serialized complete census is at minimum retained evidence input; actual
 // graph/authority and cache byte meters are independently supplied by root.
 if wire_len(&inventory)?>MAX_AUTHORITY_RECORD_BYTES{totals.cap_complete=false}
 if totals.exceeded(){totals.cap_complete=false}
 if !errors.is_empty(){totals.inventory_complete=false}
 let incomplete=!totals.inventory_complete||!totals.cap_complete;
 let mut causes=vec![];
 if request_error.is_some(){causes.push("invalid_request")}
 if incomplete{causes.push("abstain_incomplete_inventory")}
 if stale{causes.push("abstain_stale_relevant")}
 if scopes.len()>1{causes.push("abstain_ambiguous_scope")}
 if contradiction{causes.push("abstain_contradictory_evidence")}
 if known.len()>1{causes.push("abstain_conflicting_programs")}
 if unresolved{causes.push("abstain_unresolved_evidence")}
 let(status,answer)=if let Some(s)=causes.first(){(*s,None)}
  else if live_rows==0{("unsupported",None)}
  else if known.len()==1{("conditional_executable_consensus",known.iter().next().copied())}
  else {("abstain_unresolved_evidence",None)};
 let root_count=root_keys.len();
 let v=seal(json!({
  "schema":RECEIPT_SCHEMA,"generation_sha256":generation,"request":request,"inventory":inventory,
  "root_keys":root_keys,"probes":probes,"base_work":base,"work":totals,"diagnostic":diagnostic,
  "root_count":root_count,"candidate_count":rows_count,"live_candidate_count":live_rows,"scope_count":scopes.len(),
  "scope_inventory":scopes,"integrity_errors":errors,"request_error":request_error,"causes":causes,
  "status":status,"answer":answer,"compact_refusal":false,
  "human_semantics_acquired":false,"gold_syntax_supplied":false,"world_commitment":false
 }))?;
 let bytes=wire_len(&v)?;
 if bytes<=MAX_RECEIPT_BYTES{return Ok(v)}
 // Complete positive receipt cannot be played back within the existing
 // transport bound. Return only an exact digest/size of the withheld complete
 // result, never a partial authority inventory or conditional yes/no.
 seal(json!({
  "schema":RECEIPT_SCHEMA,"generation_sha256":generation,"request_sha256":sha(request)?,
  "root_count":root_count,"candidate_count":rows_count,"work":totals,
  "status":"abstain_incomplete_inventory","answer":null,"compact_refusal":true,
  "reason":"complete_exact_receipt_exceeds_2_mib",
  "complete_receipt_bytes":bytes,"complete_receipt_sha256":v["receipt_sha256"],
  "human_semantics_acquired":false,"gold_syntax_supplied":false,"world_commitment":false
 }))
}
/// The Store must first reconstruct expected via reduce on its CURRENT exact
/// authenticated generation. This compares the complete envelope and digest;
/// a caller-supplied receipt alone can never become evidence.
pub fn verify_receipt(expected:&Value,provided:&Value)->CoreResult<Value>{
 if wire_len(provided)?>MAX_RECEIPT_BYTES||expected!=provided{return Err("A10 exact current unified question receipt mismatch".into())}
 let mut unsigned=provided.clone();
 let digest=unsigned.as_object_mut().ok_or("A10 invalid receipt")?.remove("receipt_sha256").ok_or("A10 missing receipt digest")?;
 if unsigned["schema"]!=RECEIPT_SCHEMA||digest!=json!(sha(&unsigned)?){return Err("A10 exact receipt digest/schema mismatch".into())}
 Ok(json!({"status":"verified_exact_current_unified_question_receipt","proposal_status":provided["status"],
  "receipt_sha256":digest,"answer":provided["answer"],"generation_sha256":provided["generation_sha256"],
  "human_semantics_acquired":false,"world_commitment":false}))
}

#[cfg(test)]
mod tests{
 use super::*;
 fn digest(label:&str)->String{sha(&label).unwrap()}
 fn request()->QuestionRequest{question_request(json!({"question":"Did each silver tile enter the north bay?","scope":{"ledger":"L","world":"W","extent":null}})).unwrap()}
 fn point()->PhysicalScope{PhysicalScope::PointTicks{ledger:"L".into(),world:"W".into(),ticks:["t0".into(),"t10".into(),"t20".into()],class_id:"C".into(),place_id:"P".into()}}
 fn fixture_data()->Vec<Value>{
  // Works in the staged crate and after canonical copy into Rust-Research.
  let dir=std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
  for p in [dir.join("../../a10-unified-question-preflight/CASES.json"),dir.join("../Idea-app/a10-unified-question-preflight/CASES.json")]{
   if let Ok(b)=std::fs::read(p){return serde_json::from_slice(&b).unwrap()}
  }
  panic!("A10 exact authored fixture not available")
 }
 fn scope_wire(v:&Value)->Value{
  let a=v.as_array().unwrap();
  if a[2]=="point"{
   let ticks=a[5].as_array().unwrap().iter().map(|t|format!("t{}",t.as_u64().unwrap())).collect::<Vec<_>>();
   json!({"ledger":a[0],"world":a[1],"kind":"point_ticks","class_id":a[3],"place_id":a[4],"ticks":ticks})
  }else{
   json!({"ledger":a[0],"world":a[1],"kind":"interval","class_id":a[3],"place_id":a[4],"interval_id":a[5],"start":a[6],"end":a[7]})
  }
 }
 fn root_entry(f:&str,id:&str,activated:bool)->Value{
  let(prefix,kind,m,a,_)=family(f).unwrap();let key=format!("{prefix}:{id}");
  let children=if activated{vec![
   json!({"key":format!("{key}:activation:00000000"),"kind":a,"sha256":digest("act")}),
   json!({"key":format!("{key}:obs:00000000"),"kind":m,"sha256":digest("obs")}),
  ]}else{vec![]};
  json!({"root_key":key,"family":f,"id":id,"kind":kind,"record_sha256":digest(&key),"children":children})
 }
 fn inventory(generation:&str,roots:Vec<Value>,n:usize)->Value{
  json!({"roots":roots,"record_count":n,"logical_sha256":generation,"manifest_catalogue":{"fixture":true},"operator_inventory":{"fixture":true}})
 }
 fn candidate_probe(root:&str,scope:PhysicalScope,values:&[Option<bool>])->RootProbe{
  RootProbe{root_key:root.into(),probe:json!({"disposition":"candidate","reason":"fixture_current","scope":scope,
    "rows":values.iter().enumerate().map(|(i,a)|json!({"identity":{"index":i},"answer":a,"scope":scope})).collect::<Vec<_>>(),
    "authority":{"fixture":true},"work":{"historical_records":0,"truth_evaluations":0,"manifest_projections":0}})}
 }
 fn example()->(QuestionRequest,String,Value,Vec<String>,Vec<RootProbe>,WorkTotals){
  let r=request();let g=digest("generation");let roots=vec![root_entry("a9x","x",true),root_entry("a9y","y",true)];
  let keys:Vec<String>=vec!["a9x-event:x".into(),"a9y-factor:y".into()];
  let probes=vec![candidate_probe(&keys[0],point(),&[Some(true)]),candidate_probe(&keys[1],point(),&[Some(true),Some(true)])];
  let base=WorkTotals{book_records:10,..Default::default()};let inv=inventory(&g,roots,base.book_records);
  (r,g,inv,keys,probes,base)
 }
 #[test]fn frozen_21_authored_cases_reproduced(){
  let cases=fixture_data();assert_eq!(cases.len(),21);
  for c in cases{
   let mut r:QuestionRequest=serde_json::from_value(c["request"].clone()).unwrap();
   if c["valid"]==false{r.scope.ledger.clear();}
   let g=c["generation"].as_str().unwrap();
   let mut pairs=vec![];
   for e in c["roots"].as_array().unwrap(){
    let(f,id)=e["id"].as_str().unwrap().split_once(':').unwrap();
    let f=match f{"x"=>"a9x","y"=>"a9y","z"=>"a9z",_=>panic!()};
    let disp=e["disposition"].as_str().unwrap();
    let entry=root_entry(f,id,!matches!(disp,"inquiry_only"|"malformed"));
    let key=entry["root_key"].as_str().unwrap().to_string();
    let fields=match disp{
     "current"=>("candidate","fixture_current"),
     "excluded"=>("excluded","fixture_exclusion"),
     "inquiry_only"=>("excluded","never_activated_verified_inquiry"),
     "stale"=>("stale","fixture_stale"),
     "contradiction"=>("unresolved","contradictory_active_evidence"),
     "unresolved"=>("unresolved","fixture_unresolved"),
     "malformed"=>("not_a_valid_disposition","fixture_malformed"),
     _=>panic!(),
    };
    let rows=e["candidates"].as_array().unwrap().iter().map(|x|json!({"identity":x["id"],"answer":x["answer"],"scope":scope_wire(&x["scope"])})).collect::<Vec<_>>();
    let scope=rows.first().map(|x|x["scope"].clone()).unwrap_or(Value::Null);
    let probe=RootProbe{root_key:key,probe:json!({"disposition":fields.0,"reason":fields.1,"scope":scope,"rows":rows,
      "authority":{"fixture_pin":e["pin"],"fixture_exclusion_proof":e["exclusion_proof"]},
      "work":{"historical_records":0,"truth_evaluations":0,"manifest_projections":0}})};
    pairs.push((entry,probe));
   }
   pairs.sort_by(|a,b|a.1.root_key.cmp(&b.1.root_key));
   let keys=pairs.iter().map(|p|p.1.root_key.clone()).collect::<Vec<_>>();
   let roots=pairs.iter().map(|p|p.0.clone()).collect();let probes=pairs.into_iter().map(|p|p.1).collect();
   let base=WorkTotals{book_records:100,inventory_complete:c["complete"].as_bool().unwrap(),cap_complete:c["cap"].as_bool().unwrap(),..Default::default()};
   let receipt=reduce(&r,g,inventory(g,roots,100),&keys,probes,base,c["nonauthority"].clone()).unwrap();
   assert_eq!(json!([receipt["status"],receipt["answer"]]),c["expected"],"{}",c["id"]);
   assert!(verify_receipt(&receipt,&receipt).is_ok());
  }
 }
 #[test]fn strict_json_request_and_scope_bounds(){
  for b in [
   br#"{"question":"x","question":"y","scope":{"ledger":"L","world":"W"}}"#.as_slice(),
   br#"{"question":"x","scope":{"ledger":"L","world":"W","world":"X"}}"#,
   br#"{"a":[{"x":1,"x":2}]}"#,
   br#"{"a":1} {"x":2}"#,
   br#"{"scope":{"ledger":"L","world":"W","extent":{"kind":"interval","start":0,"start":1,"end":2,"interval_id":"I"}},"question":"x"}"#,
  ]{assert!(parse_strict_json(b).is_err());}
  assert!(question_request(parse_strict_json(br#"{"question":"x","scope":{"ledger":"L","world":"W","extent":{"kind":"point_ticks","ticks":["t0","t10","t2"]}}}"#).unwrap()).is_ok());
  for x in [
   json!({"question":"x","scope":{"ledger":"L","world":"W"},"policy_id":"bad"}),
   json!({"question":"x","scope":{"ledger":"L","world":"W","extent":{"kind":"point_ticks","ticks":[0,10,20]}}}),
   json!({"question":"x","scope":{"ledger":"L","world":"W","extent":{"kind":"point_ticks","ticks":["t0","t0","t2"]}}}),
   json!({"question":"x","scope":{"ledger":"L","world":"W","extent":{"kind":"interval","interval_id":"I","start":20,"end":21}}}),
   json!({"question":"x","scope":{"ledger":"L","world":"W","extent":{"kind":"interval","interval_id":"I","start":10,"end":10}}}),
   json!({"question":"x","scope":{"ledger":"L","extent":null}}),
   json!({"question":"x","scope":{"ledger":"L:other","world":"W"}}),
   json!({"question":"x ".repeat(17),"scope":{"ledger":"L","world":"W"}}),
  ]{assert!(question_request(x).is_err());}
  assert_eq!(raw_token_count("Did Élan_3 go?"),4);
  assert_eq!(raw_token_count("x . x"),3);
 }
 #[test]fn consensus_preserves_raw_rows_and_refuses_scope_conflict(){
  let(r,g,inv,keys,p,base)=example();
  let v=reduce(&r,&g,inv.clone(),&keys,p.clone(),base,Value::Null).unwrap();
  assert_eq!(v["status"],"conditional_executable_consensus");assert_eq!(v["answer"],true);assert_eq!(v["live_candidate_count"],3);assert_eq!(v["root_count"],2);assert_eq!(v["scope_count"],1);assert_eq!(v["probes"],json!(p));
  let mut q=p.clone();q[1].probe["rows"][0]["answer"]=json!(false);
  let v=reduce(&r,&g,inv.clone(),&keys,q,base,Value::Null).unwrap();assert_eq!(v["status"],"abstain_conflicting_programs");assert!(v["answer"].is_null());
  let mut q=p.clone();q[1].probe["rows"][0]["scope"]["class_id"]=json!("Other");
  let v=reduce(&r,&g,inv.clone(),&keys,q,base,Value::Null).unwrap();assert_eq!(v["status"],"abstain_ambiguous_scope");assert!(v["answer"].is_null());
  let mut q=p.clone();q[1].probe["rows"][0]["answer"]=Value::Null;
  let v=reduce(&r,&g,inv.clone(),&keys,q,base,Value::Null).unwrap();assert_eq!(v["status"],"abstain_unresolved_evidence");
  let mut q=p.clone();q[1].probe["disposition"]=json!("stale");
  let v=reduce(&r,&g,inv.clone(),&keys,q,base,Value::Null).unwrap();assert_eq!(v["status"],"abstain_stale_relevant");
  let mut q=p.clone();q[1].probe["rows"][0]["identity"]=q[1].probe["rows"][1]["identity"].clone();
  let v=reduce(&r,&g,inv.clone(),&keys,q,base,Value::Null).unwrap();assert_eq!(v["status"],"abstain_incomplete_inventory");
  let mut q=p.clone();q[1].probe["rows"][0].as_object_mut().unwrap().remove("answer");
  let v=reduce(&r,&g,inv.clone(),&keys,q,base,Value::Null).unwrap();assert_eq!(v["status"],"abstain_incomplete_inventory");
  let mut q=p.clone();q[1].probe["authority"]=Value::Null;
  let v=reduce(&r,&g,inv,&keys,q,base,Value::Null).unwrap();assert_eq!(v["status"],"abstain_incomplete_inventory");
 }
 #[test]fn inventory_and_budget_fail_closed_and_compact_refusal_exact(){
  let(r,g,inv,keys,p,base)=example();
  let mut q=p.clone();q.pop();
  let v=reduce(&r,&g,inv.clone(),&keys,q,base,Value::Null).unwrap();assert_eq!(v["status"],"abstain_incomplete_inventory");assert!(!v["work"]["inventory_complete"].as_bool().unwrap());
  let mut q=p.clone();q.reverse();
  let v=reduce(&r,&g,inv.clone(),&keys,q,base,Value::Null).unwrap();assert_eq!(v["status"],"abstain_incomplete_inventory");
  let mut i=inv.clone();i["roots"][0]["children"][0]["key"]=json!("a9x-event:x:activation:00000001");
  let v=reduce(&r,&g,i,&keys,p.clone(),base,Value::Null).unwrap();assert_eq!(v["status"],"abstain_incomplete_inventory");
  let mut i=inv.clone();i["roots"][0]["children"]=json!([]);
  let v=reduce(&r,&g,i,&keys,p.clone(),base,Value::Null).unwrap();assert_eq!(v["status"],"abstain_incomplete_inventory");
  let mut b=base;b.truth_evaluations=MAX_TRUTH_EVALUATIONS-1;
  let mut q=p.clone();q[0].probe["work"]["truth_evaluations"]=json!(2);
  let v=reduce(&r,&g,inv.clone(),&keys,q,b,Value::Null).unwrap();assert_eq!(v["status"],"abstain_incomplete_inventory");assert_eq!(v["work"]["truth_evaluations"],MAX_TRUTH_EVALUATIONS+1);assert_eq!(v["work"]["cap_complete"],false);
  let mut q=p.clone();q[0].probe["authority"]=json!({"fixture":"x".repeat(MAX_RECEIPT_BYTES)});
  let v=reduce(&r,&g,inv.clone(),&keys,q.clone(),base,Value::Null).unwrap();assert_eq!(v["status"],"abstain_incomplete_inventory");assert_eq!(v["compact_refusal"],true);assert!(v["answer"].is_null());assert!(v.get("probes").is_none());assert!(v["complete_receipt_bytes"].as_u64().unwrap()>MAX_RECEIPT_BYTES as u64);
  assert!(verify_receipt(&v,&v).is_ok());
  assert_eq!(v,reduce(&r,&g,inv,&keys,q,base,Value::Null).unwrap());
 }
 #[test]fn same_answer_changed_generation_and_tamper_not_verifiable(){
  let(r,g,inv,keys,p,base)=example();
  let v=reduce(&r,&g,inv.clone(),&keys,p.clone(),base,Value::Null).unwrap();
  assert!(verify_receipt(&v,&v).is_ok());
  for field in ["answer","generation_sha256","world_commitment","receipt_sha256"]{
   let mut bad=v.clone();bad[field]=json!("changed");
   assert!(verify_receipt(&v,&bad).is_err());
  }
  let mut bad=v.clone();bad["probes"].as_array_mut().unwrap().pop();bad.as_object_mut().unwrap().remove("receipt_sha256");
  let bad=seal(bad).unwrap();assert!(verify_receipt(&v,&bad).is_err());
  let newg=digest("same-answer-new-generation");let mut ni=inv;ni["logical_sha256"]=json!(newg);
  let current=reduce(&r,&newg,ni,&keys,p,base,Value::Null).unwrap();
  assert_eq!(current["answer"],v["answer"]);assert!(verify_receipt(&current,&v).is_err());
 }
 #[test]fn scope_constraint_and_no_policy_prior_never_promoted(){
  let(mut r,g,inv,keys,p,mut base)=example();
  r.scope.extent=Some(Extent::PointTicks{ticks:["other".into(),"t10".into(),"t20".into()]});
  let v=reduce(&r,&g,inv.clone(),&keys,p,base,Value::Null).unwrap();assert_eq!(v["status"],"abstain_incomplete_inventory");
  base.scope_resolved=false;
  let q=keys.iter().map(|k|RootProbe{root_key:k.clone(),probe:json!({"disposition":"unresolved","reason":"scope_unresolved","scope":null,"rows":[],"authority":{"not_dispatched":true},"work":{"historical_records":0,"truth_evaluations":0,"manifest_projections":0}})}).collect();
  let v=reduce(&r,&g,inv,&keys,q,base,json!({"legacy_answer":true})).unwrap();assert_eq!(v["status"],"abstain_unresolved_evidence");assert!(v["answer"].is_null());
  base.scope_resolved=true;
  let v=reduce(&request(),&g,inventory(&g,vec![],base.book_records),&[],vec![],base,json!({"lexical_answer":true})).unwrap();assert_eq!(v["status"],"unsupported");assert!(v["answer"].is_null());
 }
}
