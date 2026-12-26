//! Complete committed-Book census and read-only unified scoped question entry.
//! No legacy `ask`, lexical prior, route hints, policy IDs, or answer voting.
use super::{Store,Res,Record,sha,valid_id,a10_work,a10_question_core as core};
use serde::Serialize;
use serde_json::{Value,json};
use std::{collections::BTreeMap,io::{self,Write},path::Path};
use sha2::{Sha256,Digest};

// Hash the exact typed sorted Book while certifying the full byte ceiling
// without allocating an unbounded serialization. This matches sha(&book).
struct BookDigest{bytes:usize,hash:Sha256}
impl Write for BookDigest{fn write(&mut self,b:&[u8])->io::Result<usize>{
 let n=self.bytes.checked_add(b.len()).ok_or_else(||io::Error::other("A10 Book size overflow"))?;
 if n>core::MAX_AUTHORITY_RECORD_BYTES{return Err(io::Error::other("A10 Book byte cap"))}self.bytes=n;self.hash.update(b);Ok(b.len())
}fn flush(&mut self)->io::Result<()>{Ok(())}}
#[derive(Clone,Debug,Serialize)]
struct Child {key:String,kind:String,sha256:String}
#[derive(Clone,Debug,Serialize)]
struct Root {root_key:String,family:String,id:String,kind:String,record_sha256:String,children:Vec<Child>}
const FAMILY:[(&str,&str,&str);3]=[("a9x","a9x-event","IdeaA9xEventFrame"),("a9y","a9y-factor","IdeaA9yFactor"),("a9z","a9z-interval","IdeaA9zInterval")];
fn family_key(k:&str)->Option<(&'static str,&'static str,&'static str)>{FAMILY.iter().copied().find(|(_,ns,_)|k.starts_with(&format!("{ns}:")))}
fn family_kind(k:&str)->Option<(&'static str,&'static str,&'static str)>{FAMILY.iter().copied().find(|(_,_,kind)|k.starts_with(kind))}
fn kind_for(base:&str,tail:&[&str])->Res<String>{match tail{
 []=>Ok(format!("{base}Inquiry")),["obs",n] if n.len()==8&&n.bytes().all(|b|b.is_ascii_digit())=>Ok(format!("{base}Measurement")),["activation",n] if n.len()==8&&n.bytes().all(|b|b.is_ascii_digit())=>Ok(format!("{base}Activation")),_=>Err("A10 malformed semantic root/child key".into())}}
fn full_census(book:&BTreeMap<String,Record>)->Res<Vec<Root>>{
 if book.len()>core::MAX_BOOK_RECORDS{return Err("A10 full committed Book record bound".into())}
 let mut roots=BTreeMap::<String,Root>::new();let mut children=BTreeMap::<String,Vec<Child>>::new();
 for(k,r)in book{
  let f=family_key(k);let fk=family_kind(&r.kind);
  if f!=fk{return Err("A10 semantic record namespace/kind mismatch".into())}
  let Some((family,ns,kind))=f else{continue};
  let parts=k.split(':').collect::<Vec<_>>();if parts.len()<2||parts[0]!=ns{return Err("A10 malformed semantic root key".into())}valid_id(parts[1])?;
  if r.kind!=kind_for(kind,&parts[2..])?{return Err("A10 semantic child kind mismatch".into())}
  let root_key=format!("{ns}:{}",parts[1]);
  if parts.len()==2{
   if roots.len()>=core::MAX_ROOTS{return Err("A10 full semantic root inventory exceeds cap".into())}
   roots.insert(k.clone(),Root{root_key:k.clone(),family:family.into(),id:parts[1].into(),kind:r.kind.clone(),record_sha256:sha(r)?,children:vec![]});
  }else{children.entry(root_key).or_default().push(Child{key:k.clone(),kind:r.kind.clone(),sha256:sha(r)?});}
 }
 for(k,v)in children{
  let root=roots.get_mut(&k).ok_or("A10 orphan semantic child")?;
  let mut obs=0;let mut act=0;
  for c in &v{let p=c.key.split(':').collect::<Vec<_>>();let want=if p[2]=="obs"{let v=obs;obs+=1;v}else{let v=act;act+=1;v};
   if p[3]!=format!("{want:08}"){return Err("A10 missing semantic child index".into())}
   let r=&book[&c.key];if !r.links.values().any(|target|target==&k){return Err("A10 semantic child lacks exact root edge".into())}
  }
  root.children=v;
 }
 Ok(roots.into_values().collect())
}
fn placeholder(reason:&str)->Value{json!({"disposition":"unresolved","reason":reason,"scope":null,"rows":[],"authority":{"not_dispatched":true,"blocking_reason":reason},"work":{"historical_records":0,"truth_evaluations":0,"manifest_projections":0}})}
// A8 emits exact typed Record values. A certified absent manifest is not a
// semantic exclusion; only a verified requested extent can disjointly constrain.
fn catalogue_status(scene:Res<Value>,present:Option<bool>)->Value{match scene{
 Ok(v)=>json!({"status":"verified","scene":v}),Err(_)=>json!({"status":if present==Some(false){"verified_absent_manifest"}else{"unresolved_projection"},"scene":null})}}
fn has_manifest(view:&Value,world:&str,predicate:&str)->Option<bool>{
 let records=view["records"].as_array()?;let mut inactive=std::collections::BTreeSet::new();
 for r in records{if let Some(s)=r.get("Supersession"){inactive.insert(s["old"].as_u64()? as usize);}}
 Some(records.iter().enumerate().any(|(i,r)|!inactive.contains(&i)&&r.get("Observed").is_some_and(|o|o["event"]["world"]==world&&o["event"]["predicate"]==predicate)))
}
impl Store{
 pub fn question_open_read_only_locked(path:&Path)->Res<Self>{Self::open_read_only_locked(path)}
 pub fn question_parse_strict(bytes:&[u8])->Res<Value>{Ok(core::parse_strict_json(bytes)?)}
 pub(super) fn question_require_readonly(&self)->Res<()>{if !self.read_only{return Err("A10 requires a physically read-only committed generation".into())}Ok(())}
 pub(super) fn question_book_digest(&self)->Res<(String,usize)>{
  let mut sink=BookDigest{bytes:0,hash:Sha256::new()};serde_json::to_writer(&mut sink,&self.book)?;Ok((format!("{:x}",sink.hash.finalize()),sink.bytes))
 }
 // Dedicated local export for independent audit only. Not allowlisted on
 // the service or web UI; this includes private committed records.
 pub fn question_book(&self)->Res<Value>{self.question_require_readonly()?;if self.book.len()>core::MAX_BOOK_RECORDS{return Err("A10 Book count cap".into())}let(d,n)=self.question_book_digest()?;
  let records=self.book.iter().map(|(key,record)|json!({"key":key,"record":record})).collect::<Vec<_>>();
  Ok(json!({"schema":"idea-a10-private-book-export-v1","logical_sha256":d,"record_count":self.book.len(),"book_bytes":n,"records":records}))
 }
 pub fn question_inventory(&self)->Res<Value>{self.question_require_readonly()?;let(d,n)=self.question_book_digest()?;let records=full_census(&self.book)?;
  Ok(json!({"schema":"idea-a10-root-census-v1","logical_sha256":d,"record_count":self.book.len(),"book_bytes":n,"roots":records}))
 }
 pub fn question(&self,request:Value)->Res<Value>{
  self.question_impl(request,None)
 }
 // Only A10b's fresh read-only selection owns a meter over both the complete
 // unscoped reconstruction and its explicit user-selected partition. The
 // ordinary question entry continues to start its own meter and exact wire.
 pub(super) fn a10b_question_under_current_meter(&self,request:Value,generation:String,book_bytes:usize)->Res<Value>{
  self.question_impl(request,Some((generation,book_bytes)))
 }
 fn question_impl(&self,request:Value,borrowed:Option<(String,usize)>)->Res<Value>{
  self.question_require_readonly()?;
  let r=core::question_request(request)?;
  let uses_borrowed=borrowed.is_some();
  let (generation, book_bytes)=match borrowed{Some((g,n))=>{a10_work::require_generation(&g,&r.scope.ledger,&r.scope.world)?;(g,n)},None=>self.question_book_digest()?};
  let mut work=core::WorkTotals{book_records:self.book.len(),authority_record_bytes:book_bytes,..Default::default()};
  let (roots,census_error)=match full_census(&self.book){Ok(v)=>(v,None),Err(e)=>{work.inventory_complete=false;(vec![],Some(e.to_string()))}};
  if census_error.is_some(){let inventory=json!({"roots":roots,"record_count":self.book.len(),"logical_sha256":generation,"manifest_catalogue":{"status":"not_dispatched"},"operator_inventory":{"status":"not_dispatched"}});
   return Ok(core::reduce(&r,&generation,inventory,&[],vec![],work,json!({"census_error":census_error}))?)
  }
  // Existing immutable, independently checked A9j grammar catalog is a
  // source-level initialization independent of request and Book. Its fixed
  // original work report is included separately, cold runtime still measured.
  let static_catalogue=self.procedural_catalog_summary()?;
  let _guard=if uses_borrowed{None}else{Some(a10_work::begin(&generation,&r.scope.ledger,&r.scope.world)?)};
  let eview=self.evidence_view(&r.scope.ledger).ok();
  let point_present=eview.as_ref().and_then(|v|has_manifest(v,&r.scope.world,"a9x-manifest"));
  let interval_present=eview.as_ref().and_then(|v|has_manifest(v,&r.scope.world,"a9z-interval-manifest"));
  let point=catalogue_status(self.a9x_scene_view(&r.scope.ledger,&r.scope.world),point_present);
  let interval=catalogue_status(self.a9z_scene_view(&r.scope.ledger,&r.scope.world),interval_present);
  let extent=serde_json::to_value(&r.scope.extent)?;
  let extent_verified=match &r.scope.extent{
   None=>true,
   Some(core::Extent::PointTicks{ticks})=>point["status"]=="verified"&&point["scene"]["manifest"]["times"]==json!(ticks),
   Some(core::Extent::Interval{interval_id,start,end})=>interval["status"]=="verified"&&interval["scene"]["manifest"]["intervals"].as_array().is_some_and(|a|a.iter().any(|i|i["id"]==*interval_id&&i["start"]==*start&&i["end"]==*end)),
  };
  work.scope_resolved=extent_verified;
  // The full current proof-linked operator inventory is independently replayed
  // once per question; existing global cache is bypassed while A10 work active.
  let operator_inventory=match self.a9x_procedure_inventory_report(){Ok(v)=>v,Err(_)=>{work.inventory_complete=false;json!({"status":"unresolved_operator_inventory"})}};
  let mut probes=Vec::new();let mut total_rows=0usize;
  for root in &roots{
   let mut probe=if !extent_verified{placeholder("explicit_extent_unresolved")}
    else if a10_work::snapshot().blocked||!work.inventory_complete||!work.cap_complete{placeholder("work_or_inventory_preflight_refusal")}
    else {let arg=(!extent.is_null()).then_some(&extent);let call=match root.family.as_str(){
      "a9x"=>self.a10_probe_x(&root.id,&r.question,&r.scope.ledger,&r.scope.world,arg),
      "a9y"=>self.a10_probe_y(&root.id,&r.question,&r.scope.ledger,&r.scope.world,arg),
      "a9z"=>self.a10_probe_z(&root.id,&r.question,&r.scope.ledger,&r.scope.world,arg),_=>unreachable!()};
     match call{Ok(v)=>v,Err(_)=>{work.inventory_complete=false;placeholder("adapter_internal_refusal")}}
    };
   if a10_work::snapshot().blocked{work.cap_complete=false;probe=placeholder("work_cap_preflight_refusal");}
   if let Some(n)=probe["rows"].as_array().map(|a|a.len()){total_rows=total_rows.saturating_add(n);if total_rows>core::MAX_ROWS{work.cap_complete=false}}
   if matches!(probe["reason"].as_str(),Some("work_cap_preflight_refusal"|"candidate_product_cap_or_empty"|"candidate_product_cap")){work.cap_complete=false;}
   probes.push(core::RootProbe{root_key:root.root_key.clone(),probe});
  }
  let meter=a10_work::snapshot();work.historical_records=meter.historical;work.truth_evaluations=meter.truth;work.manifest_projections=meter.projections;work.retained_pin_bytes=meter.pin_bytes;work.cap_complete&=!meter.blocked;
  let root_keys=roots.iter().map(|r|r.root_key.clone()).collect::<Vec<_>>();
  let inventory=json!({"roots":roots,"record_count":self.book.len(),"logical_sha256":generation,"manifest_catalogue":{"point":point,"interval":interval,"ledger_evidence":eview,"explicit_extent_verified":extent_verified},"operator_inventory":operator_inventory});
  Ok(core::reduce(&r,&generation,inventory,&root_keys,probes,work,json!({"legacy_ask_invoked":false,"lexical_syntax_reading_authority":false,"static_immutable_source_catalogue":{"sha256":static_catalogue["catalog_sha256"],"work":static_catalogue["work"],"limits":static_catalogue["limits"],"independent_finite_behavior_checker_passed":static_catalogue["independent_finite_behavior_checker_passed"]},"request_local_exact_memo_hits":meter.hits,"request_local_exact_memo_misses":meter.misses,"no_cross_generation_reuse":true,"no_final_answer_cache":true}))?)
 }
 pub fn verify_question(&self,request:Value,receipt:Value)->Res<Value>{let expected=self.question(request)?;Ok(core::verify_receipt(&expected,&receipt)?)}
}
