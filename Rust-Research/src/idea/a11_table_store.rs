//! A11-T additive typed authored table execution API. No language compiler,
//! SQuALL admission, supplied gold SQL, external rights authentication, or
//! graph mutations. The conditional snapshot is raw input, NOT persisted A8
//! evidence or a claim that the external source is true.
use super::{Store,Res,a11_table_core as core};
use serde_json::{json,Value};
impl Store {
 pub fn a11_table_open_read_only_locked(path:&std::path::Path)->Res<Self>{Self::open_read_only_locked(path)}
 /// Strict bounded transport. Complete request envelope up to existing 4MiB
 /// ceiling, table/query individually <=1MiB and receipt <=2MiB. Rejects
 /// nested duplicate keys and floating-point input before semantic parsing.
 pub fn a11_table_parse_wire(bytes:&[u8],limit:usize)->Res<Value>{Ok(core::parse_wire(bytes,limit)?)}
 fn a11_table_require_readonly(&self)->Res<()>{if !self.read_only{return Err("A11-T requires physically read-only committed Store".into())}Ok(())}
 fn a11_table_bound_inputs(table:&Value,query:&Value)->Res<bool>{Ok(core::canonical(table)?.len()<=core::MAX_INPUT_BYTES&&core::canonical(query)?.len()<=core::MAX_INPUT_BYTES)}
 pub fn a11_table_eval(&self,table:Value,query:Value)->Res<Value>{
  self.a11_table_require_readonly()?;
  if !Self::a11_table_bound_inputs(&table,&query)?{return Ok(json!({"schema":"idea-a11-authored-table-proof-v1","status":"abstain_unsupported_or_incomplete","reason":"typed table/query input byte cap","result":null,"world_truth_attested":false,"human_semantics_acquired":false,"writes":0}))}
  // Pure checked execution. No access to self.db/self.book, no graph commit,
  // policy activation, evidence writes, final answer cache or Gold hints.
  Ok(core::attempt(&table,&query))
 }
 pub fn a11_table_verify(&self,table:Value,query:Value,receipt:Value)->Res<Value>{
  self.a11_table_require_readonly()?;
  if !Self::a11_table_bound_inputs(&table,&query)?||core::canonical(&receipt)?.len()>core::MAX_RECEIPT_BYTES{return Err("A11-T exact verification input byte cap".into())}
  // Verify exact conditional snapshot receipt; never use receipt as AST or
  // as proof of externally authenticated table data.
  Ok(core::verify(&table,&query,&receipt)?)
 }
}
