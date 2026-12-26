//! Additive A10b selected-interval execution. Ordinary A10 never narrows an
//! ambiguous raw alias cover. This module requires a trusted selection
//! callback and reconstructs the complete current unscoped authority under
//! one read-only immutable generation and one shared bounded work meter.
//! Source proof, raw model identity and physical observation are not learned
//! from the choice. Cold verification checks semantic receipts only, not a
//! historical process-local handle issuance.
use super::{Store,Res,sha,a10_work,a10_question_core as core,a10b_clarification_core as clarify};
use serde_json::{Value,json};
use std::collections::BTreeSet;

const SCHEMA:&str="idea-a10b-scoped-selection-receipt-v1";
fn arr<'a>(v:&'a Value,what:&str)->Res<&'a Vec<Value>>{v.as_array().ok_or_else(||format!("A10b missing {what}").into())}
fn seal(mut v:Value)->Res<Value>{
 v["receipt_sha256"]=json!(sha(&v)?);
 if serde_json::to_vec(&v)?.len()<=core::MAX_RECEIPT_BYTES{return Ok(v)}
 let bytes=serde_json::to_vec(&v)?.len();
 let mut compact=json!({"schema":SCHEMA,"status":"abstain_incomplete_inventory","answer":null,
  "reason":"complete_exact_selected_receipt_exceeds_2_mib","compact_refusal":true,
  "generation_sha256":v["generation_sha256"],"request_sha256":sha(&v["request"])?,
  "selected_request_sha256":sha(&v["selected_request"])?,"complete_receipt_bytes":bytes,
  "complete_receipt_sha256":v["receipt_sha256"],"work":v["work"],
  "human_semantics_acquired":false,"gold_syntax_supplied":false,"world_commitment":false,"writes":0,"learning":false});
 compact["receipt_sha256"]=json!(sha(&compact)?);Ok(compact)
}
fn wrap(selection:Value,result:Option<Value>)->Res<Value>{
 let mut selection=selection;
 selection.as_object_mut().ok_or("A10b malformed trusted selection callback")?.insert("fresh_result".into(),result.unwrap_or(Value::Null));
 Ok(selection)
}
fn fresh_question_value(original:&Value,extent:&Value)->Res<Value>{
 let mut v=original.clone();
 if !v["scope"]["extent"].is_null(){return Err("A10b original question already explicit".into())}
 v["scope"]["extent"]=extent.clone();let r=core::question_request(v.clone())?;
 if !matches!(r.scope.extent,Some(core::Extent::Interval{..})){return Err("A10b selected scope must be an interval".into())}
 Ok(serde_json::to_value(r)?)
}
/// Exact fresh exclusion proof delta. All immutable root/history/source
/// material is already retained in current_authority; copying it a second
/// time would inflate the receipt. Every fresh authority field is either
/// included verbatim or has an explicit equal-key reference to that same
/// retained full authority. Digest is of the complete reconstructed object,
/// not an unsupported hash-only exclusion.
fn compact_exclusion(original:&Value,fresh:Value,probe_index:usize)->Res<Value>{
 if fresh["disposition"]!="excluded"||!fresh["scope"].is_null()||!arr(&fresh["rows"],"fresh exclusion rows")?.is_empty(){
  return Err("A10b fresh policy exclusion not exact".into())
 }
 let old=original["authority"].as_object().ok_or("A10b missing original full authority")?;
 let new=fresh["authority"].as_object().ok_or("A10b missing fresh exclusion authority")?;
 let mut same=vec![];let mut changed=serde_json::Map::new();
 for(k,v)in new{
  if old.get(k)==Some(v){same.push(k.clone())}else{changed.insert(k.clone(),v.clone());}
 }
 same.sort();
 let mut rebuilt=serde_json::Map::new();
 for k in &same{rebuilt.insert(k.clone(),old[k].clone());}
 for(k,v)in &changed{rebuilt.insert(k.clone(),v.clone());}
 if &rebuilt!=new{return Err("A10b fresh exclusion delta replay mismatch".into())}
 let authority=json!({"kind":"a10b_fresh_verified_exclusion","original_probe_index":probe_index,
  "original_authority_sha256":sha(&original["authority"])?,"unchanged_authority_keys":same,
  "changed_authority_fields":changed,"fresh_authority_sha256":sha(&fresh["authority"])?});
 let mut out=fresh;out["authority"]=authority;Ok(out)
}
fn final_work(current:&Value)->Res<core::WorkTotals>{
 let mut w:core::WorkTotals=serde_json::from_value(current["base_work"].clone())?;
 let s=a10_work::snapshot();w.historical_records=s.historical;w.truth_evaluations=s.truth;
 w.manifest_projections=s.projections;w.retained_pin_bytes=s.pin_bytes;w.cap_complete&=!s.blocked;
 Ok(w)
}
fn failed(current:Value,selected_request:Value,reason:String)->Res<Value>{
 let work=final_work(&current).ok();
 seal(json!({"schema":SCHEMA,"status":"abstain_incomplete_inventory","answer":null,"reason":reason,
  "generation_sha256":current["generation_sha256"],"request":current["request"],
  "selected_request":selected_request,"current_authority":current,
  "descriptor_validation":null,"partition":[],"scoped_probes":[],"scoped_reduction":null,
  "work":work,"observation_request":null,"presentation":null,"compact_refusal":false,
  "human_semantics_acquired":false,"gold_syntax_supplied":false,"world_commitment":false,"writes":0,"learning":false}))
}
impl Store {
 // The only actual application call is supplied by the trusted local
 // A10b session. No CLI route accepts a caller's arbitrary prepared receipt
 // or callback. Revalidation may consume the opaque issuance handle, but
 // never writes to the graph or supplies a truth label.
 pub(super) fn a10b_select_current<F>(&self,original_request:Value,revalidate:F)->Res<Value>
 where F:FnOnce(&Value)->Res<Value>{
  self.question_require_readonly()?;
  let r=core::question_request(original_request.clone())?;
  if r.scope.extent.is_some(){return Err("A10b selection requires original unscoped question".into())}
  let (generation,book_bytes)=self.question_book_digest()?;
  // Preserve ordinary A10's fixed immutable source catalogue initialization
  // outside the measured query; all dependent *current* work is inside guard.
  self.procedural_catalog_summary()?;
  let _guard=a10_work::begin(&generation,&r.scope.ledger,&r.scope.world)?;
  let current=self.a10b_question_under_current_meter(original_request,generation.clone(),book_bytes)?;
  let selection=revalidate(&current)?;
  if selection["status"]!="fresh_question"{
   if !selection["fresh_request"].is_null(){return Err("A10b nonfresh selection supplied a scoped request".into())}
   return wrap(selection,None)
  }
  let fresh=selection["fresh_request"].clone();
  let scoped_result=match self.a10b_selected_inner(&current,&fresh){
   Ok(v)=>v,Err(e)=>failed(current.clone(),fresh.clone(),e.to_string())?,
  };
  wrap(selection,Some(scoped_result))
 }

 fn a10b_selected_inner(&self,current:&Value,fresh:&Value)->Res<Value>{
  let original=&current["request"];let selected=core::question_request(fresh.clone())?;
  let extent=serde_json::to_value(&selected.scope.extent)?;
  if fresh_question_value(original,&extent)?!=*fresh{return Err("A10b selection changed raw request or locator".into())}
  let generation=current["generation_sha256"].as_str().ok_or("A10b generation missing")?;
  a10_work::require_generation(generation,&selected.scope.ledger,&selected.scope.world)?;
  let descriptor_validation=clarify::validate_current_selected_extent(current,fresh)?;
  let selected_scope=&descriptor_validation["selected_descriptor"]["scope"];
  if selected_scope["ledger"]!=selected.scope.ledger||selected_scope["world"]!=selected.scope.world{
   return Err("A10b validated selected physical locator mismatch".into())
  }
  let cond=arr(&descriptor_validation["conditional_point_roots"],"conditional point root list")?.iter()
    .map(|x|x.as_str().ok_or("A10b invalid conditional root").map(str::to_string)).collect::<Result<BTreeSet<_>,_>>()?;
  let roots=arr(&current["inventory"]["roots"],"complete root census")?;
  let full=arr(&current["probes"],"complete current authority root probes")?;
  let root_keys=arr(&current["root_keys"],"complete root keys")?.iter()
    .map(|x|x.as_str().ok_or("A10b root key malformed").map(str::to_string)).collect::<Result<Vec<_>,_>>()?;
  if roots.len()!=full.len()||full.len()!=root_keys.len(){return Err("A10b complete root/probe bijection lost".into())}
  let mut scoped_probes=vec![];let mut partition=vec![];let mut replayed_conditional=BTreeSet::new();
  let mut full_rows=0usize;let mut selected_rows=0usize;let mut disjoint_rows=0usize;
  for(i,((root,outer),key))in roots.iter().zip(full).zip(&root_keys).enumerate(){
   if root["root_key"]!=*key||outer["root_key"]!=*key{return Err("A10b exact root identity mismatch".into())}
   let p=&outer["probe"];
   let id=root["id"].as_str().ok_or("A10b root id missing")?;
   let family=root["family"].as_str().ok_or("A10b root family missing")?;
   let n=arr(&p["rows"],"original raw rows")?.len();
   full_rows=full_rows.checked_add(n).ok_or("A10b raw row overflow")?;
   let probe=match family{
    "a9x"|"a9y"=>{
     if n!=0{return Err("A10b cannot conceal possible point interpretation rows".into())}
     if p["disposition"]!="excluded"&&!cond.contains(key){return Err("A10b unverified point-family blocker".into())}
     let q=if family=="a9x"{self.a10_probe_x(id,&selected.question,&selected.scope.ledger,&selected.scope.world,Some(&extent))?}
       else{self.a10_probe_y(id,&selected.question,&selected.scope.ledger,&selected.scope.world,Some(&extent))?};
     if cond.contains(key){
      if q["reason"]!="incompatible_extent_family"||q["authority"]["authenticated_extent"]!=extent||
         q["authority"]["historical_descriptor"]!=p["authority"]["historical_descriptor"]||
         q["authority"]["root_and_child_records"]!=p["authority"]["root_and_child_records"]{
       return Err("A10b conditional point root not freshly authenticated disjoint by exact extent".into())
      }
      replayed_conditional.insert(key.clone());
     }
     compact_exclusion(p,q,i)?
    }
    "a9z"=>{
     if p["disposition"]=="excluded"{
      // Replay every previously excluded root too. Explicit selection cannot
      // revive an unresolved alternate interval policy or erase its evidence.
      let q=self.a10_probe_z(id,&selected.question,&selected.scope.ledger,&selected.scope.world,Some(&extent))?;
      compact_exclusion(p,q,i)?
     }else{
      let q=self.a10b_confirm_interval_probe(id,&selected.question,&selected.scope.ledger,&selected.scope.world,
          &extent,selected_scope,p,i)?;
      let part=&q["partition"];
      if part["root_key"]!=*key||part["raw_row_count"]!=n{return Err("A10b partition root/raw count mismatch".into())}
      selected_rows=selected_rows.checked_add(arr(&part["selected_row_indices"],"selected row indices")?.len()).ok_or("A10b selected row overflow")?;
      disjoint_rows=disjoint_rows.checked_add(arr(&part["disjoint_row_indices"],"disjoint row indices")?.len()).ok_or("A10b disjoint row overflow")?;
      partition.push(part.clone());q["probe"].clone()
     }
    }
    _=>return Err("A10b unsupported authority family".into()),
   };
   scoped_probes.push(core::RootProbe{root_key:key.clone(),probe});
  }
  if replayed_conditional!=cond||partition.is_empty()||selected_rows==0||
     selected_rows.checked_add(disjoint_rows)!=Some(full_rows)||full_rows>core::MAX_ROWS||
     full_rows!=current["candidate_count"].as_u64().unwrap_or(u64::MAX)as usize{
   return Err("A10b incomplete aggregate selected/disjoint scope partition".into())
  }
  let w=final_work(current)?;
  if !w.cap_complete{return Err("A10b aggregate same-meter work cap".into())}
  let mut inventory=current["inventory"].clone();
  inventory["manifest_catalogue"]["explicit_extent_verified"]=json!(true);
  let diagnostic=json!({"trusted_scope_partition":true,
   "current_authority_receipt_sha256":current["receipt_sha256"],
   "descriptor_validation_sha256":sha(&descriptor_validation)?,"partition_sha256":sha(&partition)?,
   "legacy_ask_invoked":false,"one_shared_generation_meter":true,"no_final_answer_cache":true});
  let reduced=core::reduce(&selected,generation,inventory,&root_keys,scoped_probes.clone(),w,diagnostic)?;
  let mut summary=reduced.clone();
  // These exact four full fields are retained once elsewhere in the parent
  // receipt. An independent verifier can reconstruct the complete reducer
  // object and its digest; no authority inventory is digest-only.
  if let Some(obj)=summary.as_object_mut(){for k in ["inventory","root_keys","probes","request"]{obj.remove(k);}}
  let mut presentation=Value::Null;let mut observation=Value::Null;
  if reduced["status"]=="abstain_unresolved_evidence"&&reduced["causes"]==json!(["abstain_unresolved_evidence"]){
   if let Some((p,gap))=clarify::selected_observation_request(current,fresh,&partition){presentation=p;observation=gap;}
  }
  seal(json!({"schema":SCHEMA,"status":reduced["status"],"answer":reduced["answer"],
   "generation_sha256":generation,"request":original,"selected_request":fresh,"current_authority":current,
   "descriptor_validation":descriptor_validation,"partition":partition,"scoped_probes":scoped_probes,
   "scoped_reduction":summary,"work":reduced["work"],
   "raw_row_count":full_rows,"selected_row_count":selected_rows,"disjoint_row_count":disjoint_rows,
   "observation_request":observation,"presentation":presentation,"compact_refusal":false,
   "human_semantics_acquired":false,"gold_syntax_supplied":false,"world_commitment":false,"writes":0,"learning":false}))
 }

 /// Dedicated private semantic verification. Caller knows complete previously
 /// selected receipt and original request/extent. Rebuild under exact current
 /// generation; deliberately does not claim old session token verification
 /// or expose a new selected answer as a substitute for trusted user flow.
 pub fn a10b_verify_selected(&self,original:Value,selected_extent:Value,provided:Value)->Res<Value>{
  if serde_json::to_vec(&provided)?.len()>core::MAX_RECEIPT_BYTES||provided["schema"]!=SCHEMA||
     provided["compact_refusal"]!=false{return Err("A10b invalid/compact selected receipt".into())}
  let original=serde_json::to_value(core::question_request(original)?)?;
  let fresh=fresh_question_value(&original,&selected_extent)?;
  let wrapper=self.a10b_select_current(original,|_|Ok(json!({"schema":"idea-a10b-selection-v1",
   "status":"fresh_question","fresh_request":fresh,"writes":0,"learning":false,"world_commitment":false})))?;
  let expected=&wrapper["fresh_result"];
  if expected!=&provided{return Err("A10b exact current selected semantic receipt mismatch".into())}
  let mut unsigned=provided.clone();let digest=unsigned.as_object_mut().ok_or("A10b selected receipt not object")?
   .remove("receipt_sha256").ok_or("A10b selected receipt digest missing")?;
  if digest!=json!(sha(&unsigned)?){return Err("A10b selected receipt digest mismatch".into())}
  Ok(json!({"status":"verified_exact_current_selected_question_receipt","proposal_status":provided["status"],
   "receipt_sha256":digest,"generation_sha256":provided["generation_sha256"],
   "semantic_receipt_only":true,"historical_handle_authenticated":false,
   "human_semantics_acquired":false,"world_commitment":false}))
 }
}
