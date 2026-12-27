//! V2 gated native runner; no network; actual access requires explicit exact authorization.
mod actual_v2;
mod wikidata_lexeme_stream;
mod wikidata_lexeme_index;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{env,fs::{self,OpenOptions,File},io::{Cursor,Write},path::Path};
type R<T>=Result<T,&'static str>;
const AUTHORED:&[u8]=include_bytes!("../fixtures/COMPLETE-AUTHORED.json");
const AUTHORED_SHA:&str="89084c6a606b4e1fea89c8e6bb37544a7dab56e8a0509486c3486bb66afd1768";
const V2_AUTHORED:&[u8]=include_bytes!("../fixtures/AUTHORED-RECORDS.json");
const V2_AUTHORED_SHA:&str="b7d7525a0d8d64dd43ec915a4a67bbcb8e8af55efb5909d57a0c9834f2ae4719";
fn need(x:bool,m:&'static str)->R<()>{if x{Ok(())}else{Err(m)}}
fn digest(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn create(p:&Path)->R<File>{OpenOptions::new().create_new(true).write(true).open(p).map_err(|_|"fresh output file refused")}
fn json_write(p:&Path,v:&Value)->R<()>{let b=serde_json::to_vec(v).map_err(|_|"summary serialization")?;create(p)?.write_all(&b).map_err(|_|"summary write")}
fn authored(out:&Path,bytes:&[u8],sha:&str)->R<Value>{
 need(digest(bytes)==sha,"authored fixture digest")?;
 fs::create_dir(out).map_err(|_|"fresh output directory refused")?;
 let index=wikidata_lexeme_index::build_index(Cursor::new(bytes),&out.join("index"))?;
 let s=wikidata_lexeme_index::project_pass(Cursor::new(bytes),&index,create(&out.join("receipts.ndjson"))?,sha)?;
 let v=json!({"schema":"idea-wikidata-native-authored-harness-v2","authored_only":true,"actual_dump_fetched":false,"actual_source_interpreted":false,"projection":s});
 json_write(&out.join("SUMMARY.json"),&v)?;Ok(v)
}
fn run()->R<Value>{
 let a=env::args_os().skip(1).collect::<Vec<_>>();
 if a.len()==5&&a[0].to_str()==Some("actual-v2-exact-private")&&a[4].to_str()==Some("--execute-frozen"){
  return actual_v2::run(Path::new(&a[1]),a[2].to_str().ok_or("freeze hash")?,Path::new(&a[3]));
 }
 if a.len()!=2{return Err("exact CLI refused")}
 match a[0].to_str(){
  Some("authored-v2")=>authored(Path::new(&a[1]),V2_AUTHORED,V2_AUTHORED_SHA),
  Some("authored-v1-baseline")=>authored(Path::new(&a[1]),AUTHORED,AUTHORED_SHA),
  _=>Err("authored-only CLI refused")
 }
}
fn main(){match run(){Ok(v)=>println!("{v}"),Err(e)=>{eprintln!("REFUSED: {e}");std::process::exit(1)}}}

#[cfg(test)]
mod tests {
 use super::*;
 use std::sync::atomic::{AtomicU64,Ordering};
 static SEQ:AtomicU64=AtomicU64::new(0);
 fn tmp()->std::path::PathBuf{
  env::temp_dir().join(format!("idea-wikidata-v2-native-{}-{}",std::process::id(),SEQ.fetch_add(1,Ordering::Relaxed)))
 }
 fn lines(bytes:&[u8])->Vec<Value>{
  std::str::from_utf8(bytes).unwrap().lines().map(|x|serde_json::from_str(x).unwrap()).collect()
 }
 #[test]
 fn v1_exact_archived_baseline_after_only_schema_marker(){
  let d=tmp();authored(&d,AUTHORED,AUTHORED_SHA).unwrap();
  let v1=lines(include_bytes!("../fixtures/COMPLETE-AUTHORED-EXPECTED.ndjson"));
  let v2=lines(&fs::read(d.join("receipts.ndjson")).unwrap());
  assert_eq!(v1.len(),v2.len());for (old,mut new) in v1.into_iter().zip(v2){
   assert_eq!(new.as_object_mut().unwrap().remove("schema").unwrap(),"idea-wikidata-lexical-receipt-v2");
   assert_eq!(old,new);
   assert_eq!(serde_json::to_vec(&old).unwrap(),serde_json::to_vec(&new).unwrap());
  }
  assert_eq!(fs::read(d.join("index/source-order-census.bin")).unwrap(),include_bytes!("../fixtures/COMPLETE-AUTHORED-EXPECTED-CENSUS.bin"));
  fs::remove_dir_all(d).unwrap();
 }
 #[test]
 fn all_30_frozen_v2_authored_cases(){
  let d=tmp();authored(&d,V2_AUTHORED,V2_AUTHORED_SHA).unwrap();
  let cases:Vec<Value>=serde_json::from_str(include_str!("../fixtures/AUTHORED-CASES.json")).unwrap();
  let got=lines(&fs::read(d.join("receipts.ndjson")).unwrap());
  assert_eq!(got.len(),cases.len());assert_eq!(got.len(),30);
  for (r,c) in got.iter().zip(&cases){
   assert_eq!(r["disposition"],c["expected_v2_disposition"],"{}",c["case"]);
   let tags=r["projection"]["lemmas"].as_array().map(|a|a.iter().map(|x|x["tag"].clone()).collect::<Vec<_>>()).unwrap_or_default();
   assert_eq!(json!(tags),c["expected_v2_lemma_tags"],"{}",c["case"]);
   assert_eq!(r["schema"],"idea-wikidata-lexical-receipt-v2");
   for k in ["pageid","ns","title","claims","glosses"]{assert!(r["projection"].get(k).is_none());}
  }
  assert_eq!(fs::metadata(d.join("index/source-order-census.bin")).unwrap().len(),81*30);
  fs::remove_dir_all(d).unwrap();
 }
 #[test]
 fn actual_50000_run_boundary_cross_language_duplicate_veto(){
  let mut records:Vec<Value>=(1..50_000).map(|i|json!({"id":format!("L{i}"),"type":"lexeme","language":"Q9999"})).collect();
  let x=json!({"id":"L999999999","type":"lexeme","language":"Q1860","lexicalCategory":"Q9001","lemmas":{"en":{"language":"en","value":"zelvix"}},"forms":[],"senses":[]});
  records.push(x.clone());let mut foreign=x;foreign["language"]=json!("Q9999");records.push(foreign);
  let input=serde_json::to_vec(&records).unwrap();let d=tmp();fs::create_dir(&d).unwrap();
  let index=wikidata_lexeme_index::build_index(Cursor::new(&input),&d.join("index")).unwrap();
  assert!(d.join("index/run-000.bin").exists()&&d.join("index/run-001.bin").exists());
  let s=wikidata_lexeme_index::project_pass(Cursor::new(&input),&index,std::io::sink(),&digest(&input)).unwrap();
  assert_eq!(s["all_source_records"],50001);assert_eq!(s["dispositions"],json!({"duplicate_identity":2,"non_english":49999}));
  assert_eq!(s["duplicate_distinct_ids"],1);assert_eq!(s["duplicate_source_occurrences"],2);
  assert_eq!(fs::metadata(d.join("index/source-order-census.bin")).unwrap().len(),81*50001);
  fs::remove_dir_all(d).unwrap();
 }
}
