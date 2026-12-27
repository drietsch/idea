//! Standalone prospective custody harness. No network, no Store, no world
//! authority. Actual mode requires independently authenticated prospective
//! freeze and private wrapper checks; all output provisional.
mod wikidata_lexeme_stream;
mod wikidata_lexeme_index;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{env,fs::{self,File,OpenOptions},io::{Cursor,Read,Write},path::{Path,PathBuf},process::{Command,Stdio},thread};
type R<T>=Result<T,&'static str>;
const AUTHORED:&[u8]=include_bytes!("../fixtures/COMPLETE-AUTHORED.json");
const AUTHORED_SHA:&str="89084c6a606b4e1fea89c8e6bb37544a7dab56e8a0509486c3486bb66afd1768";
const SPEC:&str=include_str!("../../CUSTODY-GATE-SPEC.json");
const ASSET_BYTES:u64=501_519_765;
fn need(x:bool,m:&'static str)->R<()>{if x{Ok(())}else{Err(m)}}
fn digest(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn ishash(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
fn regular(p:&Path)->R<u64>{let m=fs::symlink_metadata(p).map_err(|_|"file metadata refused")?;need(m.file_type().is_file(),"nonregular or symlink input")?;Ok(m.len())}
fn filehash(p:&Path)->R<String>{
 let size=regular(p)?;let mut f=File::open(p).map_err(|_|"file open refused")?;let mut buf=vec![0;1024*1024];let(mut h,mut n)=(Sha256::new(),0u64);
 loop{let k=f.read(&mut buf).map_err(|_|"file read refused")?;if k==0{break}n=n.checked_add(k as u64).ok_or("file count overflow")?;h.update(&buf[..k]);}
 need(n==size&&regular(p)?==size,"file size changed")?;Ok(format!("{:x}",h.finalize()))
}
fn create(p:&Path)->R<File>{OpenOptions::new().create_new(true).write(true).open(p).map_err(|_|"fresh output file refused")}
fn json_write(p:&Path,v:&Value)->R<()>{let b=serde_json::to_vec(v).map_err(|_|"summary serialization")?;create(p)?.write_all(&b).map_err(|_|"summary write")}
fn new_dir(p:&Path)->R<()>{fs::create_dir(p).map_err(|_|"fresh output directory refused")}
fn authored(out:&Path)->R<Value>{
 need(digest(AUTHORED)==AUTHORED_SHA,"authored fixture digest")?;new_dir(out)?;
 let index=wikidata_lexeme_index::build_index(Cursor::new(AUTHORED),&out.join("index"))?;
 let s=wikidata_lexeme_index::project_pass(Cursor::new(AUTHORED),&index,create(&out.join("receipts.ndjson"))?,AUTHORED_SHA)?;
 let v=json!({"schema":"idea-wikidata-native-authored-harness-v1","authored_only":true,"actual_dump_fetched":false,"actual_source_interpreted":false,"projection":s});
 json_write(&out.join("SUMMARY.json"),&v)?;Ok(v)
}
fn read_canonical_freeze(p:&Path,approved:&str)->R<Value>{
 need(ishash(approved),"invalid approved freeze digest")?;need(regular(p)?<=64*1024,"freeze byte cap")?;
 let b=fs::read(p).map_err(|_|"freeze read refused")?;need(digest(&b)==approved,"freeze SHA mismatch")?;
 let v:Value=serde_json::from_slice(&b).map_err(|_|"freeze JSON")?;
 // Canonical roundtrip equality excludes duplicate keys, alternate encodings
 // and whitespace. Python wrapper independently uses duplicate-aware parser.
 need(serde_json::to_vec(&v).map_err(|_|"freeze serialization")?==b,"freeze must be exact canonical sorted-key JSON")?;
 let spec:Value=serde_json::from_str(SPEC).map_err(|_|"gate spec JSON")?;
 let o=v.as_object().ok_or("freeze object")?;
 let required=["schema","asset","notice_sha256","asset_pin_sha256","oracle_sha256","candidate_sha256","graph_sha256","exposure_sha256","scope_sha256","caps","authorization","custody_directory_only","predownload_free_bytes","asset_sha256","bzip2_sha256","harness_source_sha256","harness_lock_sha256","memory_bytes","wall_seconds","python_sha256","python_version","sqlite_version"];
 need(o.len()==required.len()&&required.iter().all(|k|o.contains_key(*k)),"freeze exact field census")?;
 need(v["schema"]=="idea-wikidata-lexical-custody-freeze-v1"&&v["asset"]==spec["asset"]&&v["caps"]==spec["caps"]&&v["notice_sha256"]==spec["source_metadata_notice_sha256"]&&v["asset_pin_sha256"]==spec["asset_pin_sha256"]&&v["oracle_sha256"]==spec["oracle_sha256"],"freeze source/cap mismatch")?;
 need(v["authorization"]=="separate_parent_authorized_exact_private_acquisition"&&v["custody_directory_only"]==true&&v["predownload_free_bytes"].as_u64().is_some_and(|x|x>=5_200_000_000),"private custody authorization/free-space receipt")?;
 need(v["memory_bytes"].as_u64()==Some(536870912)&&v["wall_seconds"].as_u64().is_some_and(|x|(1..=21600).contains(&x))&&v["python_version"].as_str().is_some_and(|x|!x.is_empty())&&v["sqlite_version"].as_str().is_some_and(|x|!x.is_empty()),"runtime freeze bounds")?;
 for k in ["notice_sha256","asset_pin_sha256","oracle_sha256","candidate_sha256","graph_sha256","exposure_sha256","scope_sha256","asset_sha256","bzip2_sha256","harness_source_sha256","harness_lock_sha256","python_sha256"]{need(v[k].as_str().is_some_and(ishash),"freeze pin missing/malformed")?}
 Ok(v)
}
fn parent(p:&Path)->R<PathBuf>{p.parent().ok_or("missing custody parent")?.canonicalize().map_err(|_|"custody parent refused")}
/// Bzip2 child never fetches data. Stderr is counted/drained without storing
/// content; any stderr bytes or nonzero exit refuses a successful pass.
/// On parser failure stdout is dropped and process killed/reaped.
fn with_bzip<T>(asset:&Path,tool:&Path,f:impl FnOnce(std::process::ChildStdout)->R<T>)->R<T>{
 let mut child=Command::new(tool).arg("-dc").arg("--").arg(asset).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_|"decompressor spawn refused")?;
 let Some(stderr)=child.stderr.take()else{let _=child.kill();let _=child.wait();return Err("decompressor stderr unavailable")};
 let Some(stdout)=child.stdout.take()else{let _=child.kill();let _=child.wait();return Err("decompressor stdout unavailable")};
 let drain=match thread::Builder::new().stack_size(128*1024).spawn(move||->R<u64>{
  let mut stderr=stderr;let mut b=[0;4096];let mut n=0u64;loop{let k=stderr.read(&mut b).map_err(|_|"decompressor stderr read")?;if k==0{return Ok(n)}n=n.checked_add(k as u64).ok_or("stderr count overflow")?;}
 }){Ok(t)=>t,Err(_)=>{let _=child.kill();let _=child.wait();return Err("decompressor stderr guard unavailable")}};
 let result=f(stdout);if result.is_err(){let _=child.kill();}
 let exit=child.wait().map_err(|_|"decompressor wait failed")?;let stderr_n=drain.join().map_err(|_|"decompressor stderr guard")??;
 let value=result?;need(exit.success()&&stderr_n==0,"decompression exit or diagnostic failure")?;Ok(value)
}
fn actual(freeze:&Path,approved:&str,asset:&Path,tool:&Path,out:&Path)->R<Value>{
 let f=read_canonical_freeze(freeze,approved)?;
 let custody=parent(freeze)?;need(parent(asset)?==custody&&parent(out)?==custody,"asset/output not in dedicated custody")?;
 need(asset.file_name().and_then(|x|x.to_str())==Some("wikidata-20261223-lexemes.json.bz2")&&regular(asset)?==ASSET_BYTES,"exact dated compressed asset basename/size")?;
 let source=f["asset_sha256"].as_str().ok_or("asset pin")?;let bzip=f["bzip2_sha256"].as_str().ok_or("decompressor pin")?;let binary=env::current_exe().map_err(|_|"candidate path refused")?;
 // MD5/SHA1 checks belong to private Python custody wrapper and independent
 // verifier. Native harness independently verifies frozen SHA/bytes before and
 // after both exact passes, plus candidate and decompressor executable hashes.
 need(filehash(asset)?==source&&filehash(tool)?==bzip&&filehash(&binary)?==f["candidate_sha256"].as_str().ok_or("candidate pin")?,"actual compressed or executable SHA mismatch")?;
 new_dir(out)?;
 let index=with_bzip(asset,tool,|r|wikidata_lexeme_index::build_index(r,&out.join("index")))?;
 need(filehash(asset)?==source&&filehash(tool)?==bzip,"asset/tool changed between passes")?;
 let s=with_bzip(asset,tool,|r|wikidata_lexeme_index::project_pass(r,&index,create(&out.join("receipts.ndjson"))?,source))?;
 need(filehash(asset)?==source&&filehash(tool)?==bzip&&filehash(&binary)?==f["candidate_sha256"].as_str().ok_or("candidate pin")?&&filehash(freeze)?==approved,"asset/tool/binary/freeze changed")?;
 let v=json!({"schema":"idea-wikidata-native-provisional-harness-v1","freeze_sha256":approved,"compressed_asset_sha256":source,"compressed_sha256_verified_by_harness":true,"decompressor_exit_verified_by_harness":true,"compressed_md5_sha1_verified_by_harness":false,"independent_oracle_required":true,"projection":s,"provisional":true,"world_commitment":false,"human_semantics_acquired":false});
 json_write(&out.join("SUMMARY.json"),&v)?;Ok(v)
}
fn run()->R<Value>{
 let a=env::args_os().skip(1).collect::<Vec<_>>();let op=a.first().and_then(|x|x.to_str()).ok_or("missing harness operation")?;
 match op{
  "authored" if a.len()==2=>authored(Path::new(&a[1])),
  "actual-verified" if a.len()==7&&a[6].to_str()==Some("--execute-frozen")=>actual(Path::new(&a[1]),a[2].to_str().ok_or("invalid freeze hash")?,Path::new(&a[3]),Path::new(&a[4]),Path::new(&a[5])),
  _=>Err("exact harness CLI refused")
 }
}
fn main(){match run(){Ok(v)=>println!("{v}"),Err(e)=>{eprintln!("REFUSED: {e}");std::process::exit(1)}}}
 
#[cfg(test)]mod tests{
 use super::*;
 use std::sync::atomic::{AtomicU64,Ordering};
 static SEQ:AtomicU64=AtomicU64::new(0);
 fn tmp()->PathBuf{env::temp_dir().join(format!("idea-wikidata-harness-authored-{}-{}",std::process::id(),SEQ.fetch_add(1,Ordering::Relaxed)))}
 fn fixture_record(s:&str)->wikidata_lexeme_stream::Framed{
  let mut fr=wikidata_lexeme_stream::Framer::new(s.as_bytes());let r=fr.next().unwrap().unwrap();assert!(fr.next().unwrap().is_none());assert_eq!(fr.finish().unwrap().0,1);r
 }
 #[test]fn exact_independent_core_expected_receipts(){
  let source=include_str!("wikidata_lexeme_stream.rs");
  let example=source.split_once("const EXAMPLE:&str=r#\"").unwrap().1.split_once("\"#;").unwrap().0;
  let cases=[(example.to_string(),false),(example.replace("Q1860","Q9999"),false),(example.replace("L987654321-F2","L987654321-F1"),false),(example.replace("Q9003","Q9002"),false),(example.to_string(),true)];
  let expected:Value=serde_json::from_str(include_str!("../fixtures/CORE-AUTHORED-EXPECTED-RECEIPTS.json")).unwrap();let e=expected.as_array().unwrap();assert_eq!(e.len(),cases.len());
  for((s,dup),r)in cases.into_iter().zip(e){assert_eq!(s.len() as u64,r["input_bytes"].as_u64().unwrap());assert_eq!(digest(s.as_bytes()),r["input_sha256"]);let actual=wikidata_lexeme_stream::project(&fixture_record(&s),dup).unwrap();assert_eq!(actual,r["expected_receipt"]);assert_eq!(serde_json::to_vec(&actual).unwrap(),serde_json::to_vec(&r["expected_receipt"]).unwrap());}
 }
 #[test]fn complete_stream_and_independent_exact_artifacts(){
  let dir=tmp();let s=authored(&dir).unwrap();
  assert_eq!(s["projection"]["all_source_records"],8);assert_eq!(s["projection"]["valid_ids"],7);assert_eq!(s["projection"]["duplicate_distinct_ids"],1);assert_eq!(s["projection"]["duplicate_source_occurrences"],2);
  assert_eq!(s["projection"]["dispositions"],json!({"candidate":3,"duplicate_identity":2,"held":2,"non_english":1}));
  assert_eq!(fs::read(dir.join("receipts.ndjson")).unwrap(),include_bytes!("../fixtures/COMPLETE-AUTHORED-EXPECTED.ndjson"));
  assert_eq!(fs::read(dir.join("index/source-order-census.bin")).unwrap(),include_bytes!("../fixtures/COMPLETE-AUTHORED-EXPECTED-CENSUS.bin"));
  let expected:Value=serde_json::from_str(include_str!("../fixtures/COMPLETE-AUTHORED-EXPECTED-SUMMARY.json")).unwrap();let p=&s["projection"];
  for (k,x) in [("all_source_records","denominator"),("valid_ids","valid_ids"),("duplicate_distinct_ids","duplicate_distinct_ids"),("duplicate_source_occurrences","duplicate_source_occurrences"),("dispositions","statuses"),("hold_rows","hold_rows"),("source_order_ndjson_sha256","receipt_sha256"),("source_order_census_sha256","census_sha256"),("duplicate_index_sha256","duplicate_index_sha256"),("projection_bytes","projection_bytes"),("receipt_bytes","receipt_bytes"),("stream_sha256","decompressed_sha256"),("stream_bytes","decompressed_bytes")]{assert_eq!(p[k],expected[x],"{k}");}
  fs::remove_dir_all(dir).unwrap();
 }
 #[test]fn resource_unvalidated_and_syntax_cannot_seal(){
  let payload="x".repeat(65_536);let data=format!("[{{\"id\":\"L1\",\"value\":\"{payload}\"}}]");
  let dir=tmp();assert!(wikidata_lexeme_index::build_index(Cursor::new(data.as_bytes()),&dir).is_err());
  let c=fs::read(dir.join("source-order-census.bin")).unwrap();assert_eq!(c.len(),81);assert_eq!(c[80],0);assert!(!dir.join("duplicate-ids.bin").exists());fs::remove_dir_all(dir).unwrap();
  let dir=tmp();assert!(wikidata_lexeme_index::build_index(Cursor::new(&br#"[{"id":"L1","\u0069d":"L2"}]"#[..]),&dir).is_err());
  let c=fs::read(dir.join("source-order-census.bin")).unwrap();assert_eq!(c.len(),81);assert_eq!(c[80],2);assert!(!dir.join("duplicate-ids.bin").exists());fs::remove_dir_all(dir).unwrap();
  let dir=tmp();assert!(wikidata_lexeme_index::build_index(Cursor::new(&b"[{},"[..]),&dir).is_err());assert!(!dir.join("duplicate-ids.bin").exists());fs::remove_dir_all(dir).unwrap();
 }
}
