//! Trusted process-local clarification registry and actual Store boundary.
//! No user-supplied receipt is accepted as authority. A service session owns
//! the only random handle registry; each request separately acquires a
//! physically read-only Store generation and drops it before the response.
use super::{Store,Res,sha};
use super::a10b_clarification_core::{IssuanceRegistry,PreparedSelection,PrepareHandle,VerifiedReceipt};
use serde_json::{Value,json};

#[derive(Default)]
pub struct A10bSession {registry:IssuanceRegistry}
fn no_choice(authority:Value,reason:&str,detail:&str)->Res<Value>{
 let public=json!({"issuance_id":null,"presentation":null,"option_handles":[]});
 let mut private=json!({"schema":"idea-a10b-clarification-refusal-v1","mode":"withhold","reason":reason,"refusal_detail":detail,
  "authority_receipt_sha256":authority["receipt_sha256"],"authority_receipt":authority,"human_semantics_acquired":false,"world_commitment":false,"writes":0});
 private["receipt_sha256"]=json!(sha(&private)?);
 if serde_json::to_vec(&private)?.len()>super::a10_question_core::MAX_RECEIPT_BYTES{
  // Refusal only: exact complete typed authority could not fit transport.
  // Never emit a partial choice/authority list or infer a Boolean.
  let bytes=serde_json::to_vec(&private)?.len();let complete=private["receipt_sha256"].clone();
  private=json!({"schema":"idea-a10b-clarification-refusal-v1","mode":"withhold","reason":"complete_clarification_receipt_byte_cap",
   "complete_refusal_sha256":complete,"complete_refusal_bytes":bytes,"compact_refusal":true,"human_semantics_acquired":false,"world_commitment":false,"writes":0});
  private["receipt_sha256"]=json!(sha(&private)?);
 }
 Ok(json!({"public":public,"private_receipt":private}))
}
fn ensure_read_only(store:&Store)->Res<()> {
 if !store.read_only{return Err("A10b requires physically read-only committed Store".into())}Ok(())
}
impl A10bSession {
 /// Actual authoritative input always comes from Store::question here; no
 /// caller-supplied proof, historical receipt or caller nonce is accepted.
 pub fn clarify_question(&mut self,store:&Store,request:Value)->Res<Value>{
  ensure_read_only(store)?;
  let receipt=store.question(request)?;
  let verified=match VerifiedReceipt::from_actual_store(&receipt){Ok(v)=>v,Err(e)=>return no_choice(receipt,"incomplete_current_authority",&e)};
  match self.registry.issue(&verified){
   Ok((public,private_receipt))=>Ok(json!({"public":public,"private_receipt":private_receipt})),
   Err(e)=>no_choice(receipt,"issuance_registry_or_receipt_cap",&e),
  }
 }
 /// Takes only exact random issuance/option handles. A recognized selection
 /// produces a fresh unscoped authority revalidation inside the selected
 /// evaluator's single read-only generation and aggregate work meter.
 pub fn select_question(&mut self,store:&Store,selection:Value)->Res<Value>{
  ensure_read_only(store)?;
  match self.registry.prepare_handle(selection)? {
   PrepareHandle::Immediate(mut out)=>{out["fresh_result"]=Value::Null;Ok(out)},
   PrepareHandle::Selected(prepared)=>self.select_prepared(store,prepared),
  }
 }
 fn select_prepared(&mut self,store:&Store,prepared:PreparedSelection)->Res<Value>{
  let original=prepared.original_request();
  store.a10b_select_current(original,|replay|Ok(self.registry.revalidate_prepared(prepared,replay)?))
 }
}
