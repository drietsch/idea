//! Additive read-only authored typed finite Store route. No evidence writes,
//! world truth, raw English, private R3 import or legacy dispatch.
use super::{Store,Res,a12_finite_ir as ir,a12_finite_core as core,a12_finite_verify as verify};
use serde_json::{json,Value};
impl Store{
 pub fn a12_finite_open_read_only_locked(path:&std::path::Path)->Res<Self>{Self::open_read_only_locked(path)}
 pub fn a12_finite_parse_wire(bytes:&[u8],limit:usize)->Res<Value>{Ok(super::a11_table_core::parse_wire(bytes,limit)?)}
 fn a12_generation(&self)->Res<String>{self.question_require_readonly()?;Ok(self.question_book_digest()?.0)}
 pub fn a12_finite_eval(&self,request:Value)->Res<Value>{let generation=self.a12_generation()?;Ok(core::evaluate(&request,&generation)?)}
 pub fn a12_finite_verify(&self,request:Value,receipt:Value)->Res<Value>{let generation=self.a12_generation()?;Ok(verify::verify(&request,&generation,&receipt)?)}
 pub fn a12_finite_batch(&self,requests:Value)->Res<Value>{
  let generation=self.a12_generation()?;let rows=requests.as_array().ok_or("A12 exact batch array required")?;
  if rows.is_empty()||rows.len()>128||serde_json::to_vec(&requests)?.len()>4*ir::MAX_BYTES{return Err("A12 batch input cap".into())}
  let mut out=Vec::with_capacity(rows.len());for r in rows{out.push(core::evaluate(r,&generation)?);}
  let wrapped=json!({"schema":"idea-a12-finite-batch-v1","generation_sha256":generation,"count":out.len(),"receipts":out,"world_commitment":false,"writes":0});
  if serde_json::to_vec(&wrapped)?.len()>4*ir::MAX_BYTES{return Err("A12 batch receipt cap".into())}Ok(wrapped)
 }
 pub fn a12_finite_verify_batch(&self,requests:Value,receipts:Value)->Res<Value>{
  let generation=self.a12_generation()?;let qs=requests.as_array().ok_or("A12 exact batch array required")?;let rs=receipts.as_array().ok_or("A12 exact receipt array required")?;
  if qs.is_empty()||qs.len()>128||qs.len()!=rs.len()||serde_json::to_vec(&requests)?.len().saturating_add(serde_json::to_vec(&receipts)?.len())>4*ir::MAX_BYTES{return Err("A12 batch verify cap".into())}
  let mut out=Vec::with_capacity(qs.len());for(q,r)in qs.iter().zip(rs){out.push(verify::verify(q,&generation,r)?);}
  Ok(json!({"schema":"idea-a12-finite-batch-verified-v1","generation_sha256":generation,"count":out.len(),"verified":out,"world_commitment":false,"writes":0}))
 }
}
