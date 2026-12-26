//! Independent Python/SQLite authored fixture digest cross-check. The Rust
//! runtime does not call Python or execute SQL; this verifier reads only the
//! deterministic toy fixture generated from the prior reference oracle.
use idea_a11_table_core::{attempt,digest,execute,parse_strict,verify,MAX_INPUT_BYTES};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{fs::File,io::{BufRead,BufReader,Read},path::Path};
fn main()->Result<(),Box<dyn std::error::Error>>{
 let args=std::env::args().skip(1).collect::<Vec<_>>();if args.len()!=2{return Err("usage: authored_fixture_check GENERATED_TOY_JSONL AUTHORED-RESULTS.json".into())}
 let p=Path::new(&args[0]);let oracle:Value=serde_json::from_slice(&std::fs::read(&args[1])?)?;
 let mut reader=BufReader::new(File::open(p)?);let mut h=Sha256::new();let mut seq=0usize;let(mut direct,mut finite,mut invalid,mut tamper)=(0usize,0usize,0usize,0usize);let mut vectors=vec![Vec::<String>::new();10];
 loop{
  let mut raw=vec![];let n=reader.by_ref().take(MAX_INPUT_BYTES as u64+1).read_until(b'\n',&mut raw)?;if n==0{break}if n>MAX_INPUT_BYTES||raw.last()!=Some(&b'\n'){return Err("oversized or incomplete fixture line".into())}h.update(&raw);
  let v=parse_strict(&raw)?;if v["sequence"].as_u64()!=Some(seq as u64){return Err(format!("fixture sequence mismatch at {seq}").into())}seq+=1;
  match v["kind"].as_str(){
   Some("valid")=>{
    let r=execute(&v["table"],&v["query"]).map_err(|e|format!("native valid fixture {} refused: {e}",seq-1))?;
    if r["result"]!=v["result"]||r["receipt_sha256"]!=v["receipt_sha256"]{return Err(format!("native full receipt/result divergence at fixture {} native={} expected={}",seq-1,r["receipt_sha256"],v["receipt_sha256"]).into())}
    if verify(&v["table"],&v["query"],&r)?["receipt_sha256"]!=r["receipt_sha256"]{return Err("native current proof replay failed".into())}
    match v["phase"].as_str(){Some("direct")=>direct+=1,Some("finite")=>{let i=finite%10;let world=finite/10;if v["query_index"]!=i||v["world_index"]!=world{return Err("finite denominator order mismatch".into())}vectors[i].push(digest(&r["result"])?);finite+=1},_=>return Err("unknown valid fixture phase".into())}
   }
   Some("invalid")=>{let r=attempt(&v["table"],&v["query"]);if r["status"]!=v["status"]||!r["result"].is_null(){return Err(format!("invalid fixture {} accepted",seq-1).into())}invalid+=1;}
   Some("tamper")=>{if verify(&v["table"],&v["query"],&v["provided"]).is_ok(){return Err(format!("tampered/stale fixture {} accepted",seq-1).into())}tamper+=1;}
   _=>return Err("unknown fixture record kind".into())
  }
 }
 let vector_sha=vectors.iter().map(digest).collect::<Result<Vec<_>,_>>()?;
 if (direct,finite,invalid,tamper)!=(28,8200,9,3)||json!(vector_sha)!=oracle["behavior_vector_sha256"]{return Err("complete authored denominator or behavior vector digest mismatch".into())}
 println!("{}",serde_json::to_string_pretty(&json!({"schema":"idea-a11-native-authored-table-crosscheck-v1","actual_dataset_accessed":false,"actual_store_invocations":0,"human_questions":0,"direct_expected_cases":direct,"finite_worlds":finite/10,"queries_per_world":10,"finite_exact_python_sql_native_results":finite,"exact_full_native_reference_receipt_sha256_matches":direct+finite,"native_exact_current_receipt_rechecks":direct+finite,"invalid_refusal_controls":invalid,"tampered_or_stale_receipt_refusals":tamper,"behavior_vector_sha256":vector_sha,"fixture_sha256":format!("{:x}",h.finalize()),"total_complete_fixture_rows":seq,"general_equivalence_claim":false,"writes":0}))?);
 Ok(())
}
