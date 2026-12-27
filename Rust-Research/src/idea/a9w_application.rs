//! Read-only A9w diagnostic: exact source-expanded anchor relevance, not
//! source registration, placement closure, or a new syntax authority.
use super::{Res,Store,sha,a9w_relevance::{ContextDirectory,AnchorIndex,build_index,diagnose,MAX_INDEX_BYTES},
 a9w_relevance_verify::{verify_index,verify_relevance},a9w_paths::enumerate_verified,
 a9t_warm_catalog::{capture,require,Pins},a9r_catalog::FragmentCatalog,a9t_wrapper::WrapperCatalog};
use serde::Serialize;
use serde_json::{json,Value};
use sha2::{Sha256,Digest};
use std::{fs::{self,File},io::Read,path::{Path,PathBuf}};
#[cfg(unix)]use std::os::unix::fs::MetadataExt;
// Filled with the exact independently audited A9w compact directory pin before
// any actual query. This immutable private data is never checked into GitHub.
const DIRECTORY_SHA:&str="5b3cb78e7affcb9eeeedeba5981b55eccb28888299bdfae1930d74c22521722a";
const DIRECTORY_LEN:u64=63_202_431;
const DIRECTORY_SCHEMA:&str="idea-a9w-context-directory-v1";
const SOURCE_SHA:&str="d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143";
const LICENSE_SHA:&str="b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7";
const PRODUCER_SHA:&str="5627bf325128192751099c5ca2fa51f55b97d6f6dc4711161296a1b007f884e0";
const INDEPENDENT_SHA:&str="d8525856e3d3ab53b5b101de58f9c68ae85db93c844c7afd7f4e543734b4349c";
const DENOMINATOR_SHA:&str="8e04670da41140939ac38f53335fe9a8177377792d05f863d364ed3fff1be26d";
const CONTRACT_SHA:&str="4ac8480920d0c3bc1a814461dc6bd5574bd3107a1fb148e437b81d85431d428a";
const MAX_DIR_BYTES:u64=512*1024*1024;
const MAX_COMBINED_BYTES:u64=1024*1024*1024;
const MAX_RECEIPT_BYTES:usize=3*1024*1024;
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
struct DirectoryStamp{dev:u64,ino:u64,mode:u32,uid:u32,gid:u32,len:u64,mtime:i64,mtime_ns:i64,ctime:i64,ctime_ns:i64}
#[cfg(unix)]fn stamp(m:&fs::Metadata)->DirectoryStamp{DirectoryStamp{dev:m.dev(),ino:m.ino(),mode:m.mode(),uid:m.uid(),gid:m.gid(),len:m.len(),mtime:m.mtime(),mtime_ns:m.mtime_nsec(),ctime:m.ctime(),ctime_ns:m.ctime_nsec()}}
#[cfg(not(unix))]fn stamp(_:&fs::Metadata)->DirectoryStamp{unreachable!("A9w strict current requires Unix")}
fn hash_bytes(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn seal(mut v:Value)->Res<Value>{v["receipt_sha256"]=json!(sha(&v)?);Ok(v)}
fn directory_read(path:&Path,keep:bool)->Res<(DirectoryStamp,Option<Vec<u8>>)>{
 require(cfg!(unix),"A9w Unix descriptor authentication required")?;
 let m=fs::symlink_metadata(path)?;let id=stamp(&m);
 require(m.file_type().is_file()&&id.mode&0o777==0o600&&id.len==DIRECTORY_LEN&&id.len<=MAX_DIR_BYTES,"A9w directory file type/mode/length mismatch")?;
 let mut f=File::open(path)?;
 require(stamp(&f.metadata()?)==id,"A9w directory opened identity changed")?;
 let mut h=Sha256::new();let mut buf=vec![0u8;1024*1024];let mut bytes=if keep{Some(Vec::with_capacity(id.len as usize))}else{None};
 let mut n=0u64;loop{let k=f.read(&mut buf)?;if k==0{break}n+=k as u64;require(n<=id.len,"A9w directory grew during read")?;h.update(&buf[..k]);if let Some(b)=bytes.as_mut(){b.extend_from_slice(&buf[..k]);}}
 require(n==id.len&&format!("{:x}",h.finalize())==DIRECTORY_SHA&&stamp(&f.metadata()?)==id&&stamp(&fs::symlink_metadata(path)?)==id,"A9w current private directory bytes/identity changed")?;
 Ok((id,bytes))
}
fn lock_path(path:&Path)->PathBuf{let mut p=path.as_os_str().to_os_string();p.push(".idea.lock");p.into()}
fn matching_lock(store:&Store,pins:&Pins,path:&Path)->Res<bool>{
 #[cfg(unix)]{let m=store._write_lock.metadata()?;Ok(pins.get(&lock_path(path)).is_some_and(|p|p.identity.dev==m.dev()&&p.identity.ino==m.ino()))}
 #[cfg(not(unix))]{let _=(store,pins,path);Ok(false)}
}
fn base(src:Option<&str>,status:&str)->Value{json!({"schema":"idea-a9w-actual-anchor-diagnostic-v1","status":status,
 "source_sha256":src.map(|s|hash_bytes(s.as_bytes())),"syntax_candidate_admitted":false,"new_catalog_admitted":false,
 "placement_closure_verified":false,"human_parse_attested":false,"human_semantics_acquired":false,"scope_verified":false,
 "world_commitment":false,"measurement_written":false,"classic_weights":false,"old_global_admission_cap":50000,
 "local_all_path_union_cap":50000})}
fn bounded(v:Value,src:Option<&str>)->Res<Value>{
 if serde_json::to_vec(&v)?.len()>MAX_RECEIPT_BYTES-100{let mut b=base(src,"abstain_application_receipt_limit");b["receipt_byte_limit"]=json!(MAX_RECEIPT_BYTES);return seal(b)}
 seal(v)
}
pub struct A9wDiagnostic{
 store:Store,path:PathBuf,dir_path:PathBuf,pins:Pins,dir_pin:DirectoryStamp,
 catalog:FragmentCatalog,index_integrity:Value,wrapper:WrapperCatalog,context:ContextDirectory,index:AnchorIndex,
 index_verification:Value,index_sha:String,invalidated:bool,
}
impl A9wDiagnostic{
 pub fn open(db:&Path,directory:&Path)->Res<Self>{
  require(fs::symlink_metadata(db)?.file_type().is_file(),"A9w requires existing physical Store")?;
  require(fs::symlink_metadata(directory)?.file_type().is_file(),"A9w requires physical private directory file")?;
  let path=fs::canonicalize(db)?;let dir_path=fs::canonicalize(directory)?;
  let lock=lock_path(&path);let mut before=capture(&path)?;
  let (dir_pin,bytes)=directory_read(&dir_path,true)?;
  require(before.values().filter(|p|p.kind=="file").map(|p|p.identity.len).sum::<u64>().checked_add(dir_pin.len).is_some_and(|n|n<=MAX_COMBINED_BYTES),"A9w combined dependency bytes cap")?;
  let store=Store::open_read_only_locked(&path)?;
  let mut after=capture(&path)?;require(matching_lock(&store,&after,&path)?,"A9w lock descriptor mismatch")?;
  if !before.contains_key(&lock){after.remove(&lock);}
  require(before==after,"A9w Store open changed dependency inventory")?;
  before=capture(&path)?;
  let (catalog,index_integrity)=store.a9s_catalog_load_with_evidence()?.ok_or("A9w requires validated base index")?;
  let wrapper=store.a9t_wrapper_load()?.ok_or("A9w requires validated wrapper catalogue")?;
  require(store.ewt_lexicon_summary()?["status"]=="registered_lexical_prior"&&store.lexical_db()?.is_some(),"A9w missing lexical sources")?;
  let context:ContextDirectory=serde_json::from_slice(&bytes.ok_or("A9w missing directory bytes")?)?;
  require(context.schema==DIRECTORY_SCHEMA&&context.source_sha256==SOURCE_SHA&&context.license_sha256==LICENSE_SHA&&context.producer_inventory_sha256==PRODUCER_SHA&&context.independent_inventory_sha256==INDEPENDENT_SHA&&context.denominator_sha256==DENOMINATOR_SHA&&context.resource_contract_sha256==CONTRACT_SHA,"A9w source commitment mismatch")?;
  require(catalog.catalog_sha256=="005630f2cfdff85870973236e3accc928cb046b4a90edb14813f5f58f8aebab9"&&index_integrity["index_sha256"]=="3c9615e4db4768b8f8b3e63cc54bc3896c859d4fc7233ea8a7929d2aeeeaa9b9"&&index_integrity["entry_set_sha256"]=="89f9642859a83cc14794a71f6356c5fb5f2db330392b95a82d4d07be88536e20"&&catalog.entries.len()==43352&&context.entries.len()==19900,"A9w full source directory denominator mismatch")?;
  let index=build_index(&catalog,&context)?;
  require(serde_json::to_vec(&index)?.len()<=MAX_INDEX_BYTES,"A9w posting index byte cap")?;
  let index_verification=verify_index(&catalog,&context,&index)?;
  require(index_verification["body_count"]==63252&&index_verification["witness_count"]==67130,"A9w independent combined full source denominator mismatch")?;
  let index_sha=sha(&index)?;let current=capture(&path)?;
  require(current==before&&matching_lock(&store,&current,&path)?&&directory_read(&dir_path,false)?.0==dir_pin,"A9w generation changed while validating")?;
  Ok(Self{store,path,dir_path,pins:before,dir_pin,catalog,index_integrity,wrapper,context,index,index_verification,index_sha,invalidated:false})
 }
 fn check(&mut self)->Res<()>{
  if self.invalidated{return Err("A9w diagnostic generation invalidated".into())}
  let valid=(||->Res<bool>{let p=capture(&self.path)?;Ok(p==self.pins&&matching_lock(&self.store,&p,&self.path)?&&directory_read(&self.dir_path,false)?.0==self.dir_pin)})();
  if matches!(valid,Ok(true)){return Ok(())}
  self.invalidated=true;Err("A9w current evidence bytes, identity or inventory changed".into())
 }
 fn evidence(&self)->Value{json!({"base_index_integrity":self.index_integrity,"context_directory_sha256":DIRECTORY_SHA,
 "context_directory_bytes":DIRECTORY_LEN,"complete_directory_source_audit_pinned":true,"original_corpus_replayed_this_request":false,
 "context_source_is_diagnostic_not_registered":true,"independent_index_verification":self.index_verification,
 "index_sha256":self.index_sha,"current_source_byte_hashes_verified_before_and_after":true,"continuous_disk_authentication_claimed":false,
 "semantic_claim":false})}
 pub fn status(&mut self)->Res<Value>{self.check()?;self.check()?;let mut v=base(None,"full_directory_index_verified_diagnostic_only");v["directory_evidence"]=self.evidence();bounded(v,None)}
 fn evaluate(&self,text:&str)->Res<Value>{
  let mut v=base(Some(text),"abstain_no_complete_path_inventory");v["directory_evidence"]=self.evidence();
  let lattice=self.store.a9s_lexical_lattice(text)?;
  let partition=super::a9s_lattice::a9s_verify_partition(text,&lattice)?;
  let path_inventory=enumerate_verified(text,&lattice,&self.wrapper)?;
  v["class_partition_verification"]=partition;v["lexical_lattice_sha256"]=json!(sha(&lattice)?);
  v["producer_path_inventory"]=path_inventory.producer;v["independent_path_inventory"]=path_inventory.independent;
  v["complete_independent_path_inventory"]=json!(path_inventory.complete);v["path_inventory_unresolved"]=json!(path_inventory.unresolved);
  if !path_inventory.complete||path_inventory.paths.is_empty(){return bounded(v,Some(text))}
  let relevance=match diagnose(&self.catalog,&self.context,&self.index,&path_inventory.paths){
   Ok(r)=>r,Err(e)=>{v["status"]=json!("abstain_relevance_producer_refused");v["refusal_reason"]=json!(e.to_string());return bounded(v,Some(text))}
  };
  let independent=match verify_relevance(&self.catalog,&self.context,&self.index,&path_inventory.paths,&relevance){
   Ok(r)=>r,Err(e)=>{v["status"]=json!("abstain_independent_relevance_refused");v["refusal_reason"]=json!(e.to_string());return bounded(v,Some(text))}
  };
  let complete=independent["complete_omission_necessity_verified"]==true&&!path_inventory.unresolved;
  v["status"]=json!(if complete{"exact_anchor_relevance_verified_diagnostic_only"}else{"abstain_unresolved_paths_known_class_complement_only"});
  v["complete_omission_necessity_verified"]=json!(complete);
  v["relevance"]=serde_json::to_value(relevance)?;v["independent_relevance"]=independent;
  bounded(v,Some(text))
 }
 pub fn propose(&mut self,text:&str)->Res<Value>{self.check()?;let result=self.evaluate(text);self.check()?;result}
 pub fn replay(&mut self,text:&str,receipt:Value)->Res<Value>{self.check()?;let result=(||->Res<Value>{
  let actual=self.evaluate(text)?;require(actual==receipt,"A9w exact current diagnostic receipt mismatch")?;
  Ok(json!({"schema":"idea-a9w-diagnostic-replay-v1","status":"verified_exact_current_diagnostic_receipt","proposal_status":actual["status"],"receipt_sha256":actual["receipt_sha256"],"syntax_candidate_admitted":false,"new_catalog_admitted":false,"placement_closure_verified":false,"human_semantics_acquired":false,"world_commitment":false}))
 })();self.check()?;result}
 /// New source-expanded closure diagnostic under the original A9w
 /// directory authentication and unchanged A9u per-request bounds. The
 /// registered A9u admission catalogue and old A9w UI remain unchanged.
 fn owner_base(text:&str,status:&str)->Value{
  json!({"schema":"idea-a13b-actual-owner-closure-v1","status":status,"source_sha256":hash_bytes(text.as_bytes()),
   "old_global_admission_cap":50000,"local_all_path_union_cap":50000,"syntax_candidate_admitted":false,
   "new_catalog_admitted":false,"placement_closure_verified":false,"complete_candidate_set_verified":false,
   "human_parse_attested":false,"human_semantics_acquired":false,"scope_verified":false,"world_commitment":false,
   "measurement_written":false,"classic_weights":false,"candidate_count":Value::Null})
 }
 fn owner_bound(text:&str,v:Value)->Res<Value>{
  if serde_json::to_vec(&v)?.len()>MAX_RECEIPT_BYTES-100{let mut b=Self::owner_base(text,"abstain_application_receipt_limit");b["receipt_byte_limit"]=json!(MAX_RECEIPT_BYTES);return seal(b)}
  seal(v)
 }
 fn owner_bound_mode(text:&str,mut v:Value,measured:bool,indexed:bool)->Res<Value>{
  if !measured{return Self::owner_bound(text,v)}
  v["schema"]=json!(if indexed{"idea-a13c-actual-owner-closure-indexed-v1"}else{"idea-a13c-actual-owner-closure-measure-v1"});v["search_algorithm_changed"]=json!(indexed);
  if indexed{v["exact_necessary_filter_only"]=json!(true);v["complete_complement_verified"]=json!(v["closure"]["complete_complement_verified"]==true);}
  if serde_json::to_vec(&v)?.len()>MAX_RECEIPT_BYTES-100{
   let mut b=Self::owner_base(text,"abstain_application_receipt_limit");b["schema"]=json!(if indexed{"idea-a13c-actual-owner-closure-indexed-v1"}else{"idea-a13c-actual-owner-closure-measure-v1"});
   b["search_algorithm_changed"]=json!(indexed);if indexed{b["exact_necessary_filter_only"]=json!(true);b["complete_complement_verified"]=json!(false);}b["receipt_byte_limit"]=json!(MAX_RECEIPT_BYTES);return seal(b)
  }
  seal(v)
 }
 fn evaluate_owner_closure(&self,text:&str)->Res<Value>{self.evaluate_owner_closure_mode(text,false,false)}
 fn evaluate_owner_closure_mode(&self,text:&str,measured:bool,indexed:bool)->Res<Value>{
  use super::{a9w_relevance::diagnose_selected,a9w_relevance_verify::verify_relevance_selected,a13b_owner_join::{close_selected,close_selected_measured,close_selected_indexed}};
  let mut v=Self::owner_base(text,"abstain_no_complete_path_inventory");v["directory_evidence"]=self.evidence();
  let lattice=self.store.a9s_lexical_lattice(text)?;
  let partition=super::a9s_lattice::a9s_verify_partition(text,&lattice)?;
  let paths=enumerate_verified(text,&lattice,&self.wrapper)?;
  v["class_partition_verification"]=partition;v["lexical_lattice_sha256"]=json!(sha(&lattice)?);
  v["producer_path_receipt_sha256"]=json!(sha(&paths.producer)?);v["independent_path_receipt_sha256"]=json!(sha(&paths.independent)?);
  v["path_count"]=json!(paths.paths.len());v["complete_independent_path_inventory"]=json!(paths.complete);v["path_inventory_unresolved"]=json!(paths.unresolved);
  if !paths.complete||paths.unresolved{return Self::owner_bound_mode(text,v,measured,indexed)}
  let (selection,producer_ids)=match diagnose_selected(&self.catalog,&self.context,&self.index,&paths.paths){
   Ok(x)=>x,Err(_)=>{v["status"]=json!("abstain_relevance_producer_refused");return Self::owner_bound_mode(text,v,measured,indexed)}
  };
  let (verified,independent_ids)=match verify_relevance_selected(&self.catalog,&self.context,&self.index,&paths.paths,&selection){
   Ok(x)=>x,Err(_)=>{v["status"]=json!("abstain_independent_relevance_refused");return Self::owner_bound_mode(text,v,measured,indexed)}
  };
  v["relevance"]=serde_json::to_value(&selection)?;v["independent_relevance"]=verified.clone();
  if verified["complete_omission_necessity_verified"]!=true{v["status"]=json!("abstain_incomplete_omission_proof");return Self::owner_bound_mode(text,v,measured,indexed)}
  let closure=if indexed{close_selected_indexed(&self.catalog,&self.context,&paths.paths,&selection,&producer_ids,&independent_ids,&paths.producer,&paths.independent)?}
   else if measured{close_selected_measured(&self.catalog,&self.context,&paths.paths,&selection,&producer_ids,&independent_ids,&paths.producer,&paths.independent)?}
   else{close_selected(&self.catalog,&self.context,&paths.paths,&selection,&producer_ids,&independent_ids,&paths.producer,&paths.independent)?};
  v["status"]=closure["status"].clone();v["placement_closure_verified"]=closure["placement_closure_verified"].clone();
  v["complete_candidate_set_verified"]=closure["complete_candidate_set_verified"].clone();
  v["candidate_count"]=closure["candidate_count"].clone();
  v["closure"]=closure;
  Self::owner_bound_mode(text,v,measured,indexed)
 }
 pub fn owner_closure_propose(&mut self,text:&str)->Res<Value>{
  self.check()?;let result=self.evaluate_owner_closure(text);self.check()?;result
 }
 pub fn owner_closure_replay(&mut self,text:&str,receipt:Value)->Res<Value>{
  require(serde_json::to_vec(&receipt)?.len()<=MAX_RECEIPT_BYTES,"A13b closure replay receipt byte cap")?;
  self.check()?;let result=(||->Res<Value>{
   let current=self.evaluate_owner_closure(text)?;require(current==receipt,"A13b exact current owner closure receipt mismatch")?;
   Ok(json!({"schema":"idea-a13b-owner-closure-replay-v1","status":"verified_exact_current_owner_closure","receipt_sha256":current["receipt_sha256"],
     "proposal_status":current["status"],"placement_closure_verified":current["placement_closure_verified"],
     "syntax_candidate_admitted":false,"new_catalog_admitted":false,"human_semantics_acquired":false,"world_commitment":false}))
  })();self.check()?;result
 }
 /// Stage attribution only. Separate schema/replay; the exact historical
 /// A13b diagnostic continues to return its original receipts.
 pub fn owner_closure_measure(&mut self,text:&str)->Res<Value>{
  self.check()?;let result=self.evaluate_owner_closure_mode(text,true,false);self.check()?;result
 }
 pub fn owner_closure_measure_replay(&mut self,text:&str,receipt:Value)->Res<Value>{
  require(serde_json::to_vec(&receipt)?.len()<=MAX_RECEIPT_BYTES,"A13c measured replay byte cap")?;
  self.check()?;let result=(||->Res<Value>{
   let current=self.evaluate_owner_closure_mode(text,true,false)?;require(current==receipt,"A13c exact measured closure receipt mismatch")?;
   Ok(json!({"schema":"idea-a13c-owner-closure-measure-replay-v1","status":"verified_exact_current_measured_owner_closure","receipt_sha256":current["receipt_sha256"],"proposal_status":current["status"],"placement_closure_verified":current["placement_closure_verified"],"search_algorithm_changed":false,"syntax_candidate_admitted":false,"new_catalog_admitted":false,"human_semantics_acquired":false,"world_commitment":false}))
  })();self.check()?;result
 }
 /// Independently checked exact necessary complement before the full
 /// producer matcher; original measured and legacy endpoints remain exact.
 pub fn owner_closure_indexed(&mut self,text:&str)->Res<Value>{
  self.check()?;let result=self.evaluate_owner_closure_mode(text,true,true);self.check()?;result
 }
 pub fn owner_closure_indexed_replay(&mut self,text:&str,receipt:Value)->Res<Value>{
  require(serde_json::to_vec(&receipt)?.len()<=MAX_RECEIPT_BYTES,"A13c indexed replay byte cap")?;
  self.check()?;let result=(||->Res<Value>{let current=self.evaluate_owner_closure_mode(text,true,true)?;require(current==receipt,"A13c exact indexed closure receipt mismatch")?;
   Ok(json!({"schema":"idea-a13c-owner-closure-indexed-replay-v1","status":"verified_exact_current_indexed_owner_closure","receipt_sha256":current["receipt_sha256"],"proposal_status":current["status"],"placement_closure_verified":current["placement_closure_verified"],"search_algorithm_changed":true,"complete_complement_verified":current["complete_complement_verified"],"syntax_candidate_admitted":false,"new_catalog_admitted":false,"human_semantics_acquired":false,"world_commitment":false}))
  })();self.check()?;result
 }
 pub fn close(self)->Res<()>{self.store.close()}
}
