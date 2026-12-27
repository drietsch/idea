//! Prospective bounded external exact-ID indexing / second source pass.
//! No graph access, network or compression. Output remains private provisional
//! until independent compressed-integrity, decompressor exit and exact cold
//! source-order comparison. Fixed-size exact IDs, no hash-key deduplication.
use super::wikidata_lexeme_stream as stream;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cmp::Reverse,collections::{BTreeMap,BinaryHeap},fs::{self,File,OpenOptions},io::{BufReader,BufWriter,Read,Write,Seek,SeekFrom},path::{Path,PathBuf}};
type R<T>=Result<T,&'static str>;
const MAX_ROWS_PER_RUN:usize=50_000;
const MAX_RUNS:usize=128;
const MAX_INDEX_BYTES:u64=700_000_000;
const MAX_PROJECTION_BYTES:u64=1_000_000_000;
const MAX_RECEIPT_BYTES:u64=1_500_000_000;
const MAX_NDJSON_BYTES:u64=2_100_000_000;
const ID_BYTES:usize=32;
const ROW_BYTES:usize=40;
const CENSUS_BYTES:usize=81;
type Id=[u8;ID_BYTES];
type Row=[u8;ROW_BYTES];
fn need(x:bool,m:&'static str)->R<()>{if x{Ok(())}else{Err(m)}}
fn charge(a:&mut u64,n:u64,cap:u64)->R<()>{*a=a.checked_add(n).ok_or("quota overflow")?;need(*a<=cap,"quota exhausted")}
fn receipt_charge(projection:&mut u64,receipt:&mut u64,line:u64,projection_size:u64)->R<()>{
 charge(projection,projection_size,MAX_PROJECTION_BYTES)?;
 charge(receipt,line.checked_sub(projection_size).ok_or("receipt byte accounting")?,MAX_RECEIPT_BYTES)?;
 need(projection.checked_add(*receipt).ok_or("full NDJSON quota overflow")?<=MAX_NDJSON_BYTES,"full NDJSON quota exhausted")
}
fn valid_id(x:&str)->bool{let b=x.as_bytes();(2..=ID_BYTES).contains(&b.len())&&b[0]==b'L'&&matches!(b[1],b'1'..=b'9')&&b[1..].iter().all(|c|c.is_ascii_digit())}
fn idbytes(x:&str)->R<Id>{need(valid_id(x),"invalid exact L-ID")?;let mut r=[0;ID_BYTES];r[..x.len()].copy_from_slice(x.as_bytes());Ok(r)}
fn check_id(b:&Id)->R<()>{let n=b.iter().position(|x|*x==0).unwrap_or(ID_BYTES);need(b[n..].iter().all(|x|*x==0),"ID padding")?;let s=std::str::from_utf8(&b[..n]).map_err(|_|"invalid index ID utf8")?;need(valid_id(s),"invalid index ID")}
fn row(x:&str,n:u64)->R<Row>{let mut r=[0;ROW_BYTES];r[..ID_BYTES].copy_from_slice(&idbytes(x)?);r[ID_BYTES..].copy_from_slice(&n.to_be_bytes());Ok(r)}
fn census_row(f:&stream::Framed,l:Option<&str>,parsed:u8)->R<[u8;CENSUS_BYTES]>{
 let mut b=[0;CENSUS_BYTES];b[..8].copy_from_slice(&f.ordinal.to_be_bytes());b[8..16].copy_from_slice(&f.raw_bytes.to_be_bytes());
 need(f.raw_sha256.len()==64&&f.raw_sha256.is_ascii(),"invalid framed raw hash")?;
 for i in 0..32{b[16+i]=u8::from_str_radix(&f.raw_sha256[2*i..2*i+2],16).map_err(|_|"invalid framed raw hash")?}
 if let Some(l)=l{b[48..80].copy_from_slice(&idbytes(l)?)}b[80]=parsed;Ok(b)
}
fn create(path:&Path)->R<File>{OpenOptions::new().create_new(true).write(true).open(path).map_err(|_|"scratch create failed")}
fn read_fixed<const N:usize>(r:&mut impl Read)->R<Option<[u8;N]>>{
 let mut b=[0;N];let n=r.read(&mut b[..1]).map_err(|_|"scratch read failed")?;
 if n==0{return Ok(None)}r.read_exact(&mut b[1..]).map_err(|_|"short scratch row")?;Ok(Some(b))
}
#[derive(Clone,Debug)]
struct PassMeta{all_records:u64,stream_bytes:u64,stream_sha256:String,valid_ids:u64,identity_census_complete:bool}
pub(super) struct IndexMeta{pass:PassMeta,duplicate_distinct_ids:u64,duplicate_source_occurrences:u64,index_total_bytes:u64,duplicate_index_sha256:String,census_sha256:String,path:PathBuf,census_path:PathBuf}
/// Caller provides a new private scratch directory path; this routine creates
/// it exactly once (no pre-existing files), never writes outside. Any failure
/// preserves partial scratch for explicit quarantine, not a valid IndexMeta.
pub(super) fn build_index<Rd:Read>(reader:Rd,scratch:&Path)->R<IndexMeta>{
 fs::create_dir(scratch).map_err(|_|"scratch directory must be fresh")?;
 let mut framing=stream::Framer::new(reader);let mut rows=Vec::<Row>::with_capacity(MAX_ROWS_PER_RUN);let mut runs=Vec::<PathBuf>::new();
 let mut bytes=0u64;let mut ids=0u64;let mut complete=true;
 let census_path=scratch.join("source-order-census.bin");let mut census=BufWriter::new(create(&census_path)?);let mut census_digest=Sha256::new();
 fn flush(rows:&mut Vec<Row>,runs:&mut Vec<PathBuf>,scratch:&Path,bytes:&mut u64)->R<()>{
  if rows.is_empty(){return Ok(())}need(runs.len()<MAX_RUNS,"index run cap")?;
  rows.sort_unstable();need(rows.windows(2).all(|p|p[0]<p[1]),"duplicate exact index row")?;
  charge(bytes,(rows.len()*ROW_BYTES) as u64,MAX_INDEX_BYTES)?;
  let p=scratch.join(format!("run-{:03}.bin",runs.len()));let mut out=BufWriter::new(create(&p)?);
  for x in rows.iter(){out.write_all(x).map_err(|_|"scratch write failed")?}out.flush().map_err(|_|"scratch flush failed")?;
  runs.push(p);rows.clear();Ok(())
 }
 while let Some(f)=framing.next()?{
  let result=stream::identity(&f);
  let (l,parsed,state)=match &result{Ok((id,parsed))=>(id.as_deref(),*parsed,u8::from(*parsed)),Err(_)=>(None,false,2)};
  need(f.ordinal<10_000_000,"source position cap")?;let c=census_row(&f,l,state)?;charge(&mut bytes,CENSUS_BYTES as u64,MAX_INDEX_BYTES)?;census.write_all(&c).map_err(|_|"census write failed")?;census_digest.update(c);
  if let Err(e)=&result{census.flush().map_err(|_|"census flush failed")?;return Err(*e)}
  complete&=parsed;
  if let Some(l)=l{ids=ids.checked_add(1).ok_or("ID count overflow")?;rows.push(row(l,f.ordinal)?);if rows.len()==MAX_ROWS_PER_RUN{flush(&mut rows,&mut runs,scratch,&mut bytes)?}}
 }
 flush(&mut rows,&mut runs,scratch,&mut bytes)?;
 let (n,len,hash)=framing.finish()?;census.flush().map_err(|_|"census flush failed")?;let census_sha256=format!("{:x}",census_digest.finalize());
 // Complete source order and framing verified, but a resource-unvalidated
 // record could conceal a duplicate identity. Never promote partial census.
 let state=json!({"all_source_records":n,"stream_bytes":len,"stream_sha256":hash,"valid_ids":ids,"identity_census_complete":complete,"census_sha256":census_sha256,"provisional":true});
 let state_bytes=serde_json::to_vec(&state).map_err(|_|"pass state serialization")?;charge(&mut bytes,state_bytes.len() as u64,MAX_INDEX_BYTES)?;create(&scratch.join("pass1-state.json"))?.write_all(&state_bytes).map_err(|_|"pass state write failed")?;
 need(complete,"unsealed global identity census")?;
 let mut readers=runs.iter().map(|p|File::open(p).map(BufReader::new).map_err(|_|"scratch open failed")).collect::<R<Vec<_>>>()?;
 let mut heap=BinaryHeap::<Reverse<(Row,usize)>>::new();
 for(i,r)in readers.iter_mut().enumerate(){if let Some(x)=read_fixed::<ROW_BYTES>(r)?{heap.push(Reverse((x,i)))}}
 let p=scratch.join("duplicate-ids.bin");let mut out=BufWriter::new(create(&p)?);let mut digest=Sha256::new();
 let(mut last_id,mut last_row):(Option<Id>,Option<Row>)=(None,None);let(mut count,mut dup_ids,mut dup_rows,mut seen)=(0u64,0u64,0u64,0u64);
 fn flush_dup(id:Option<Id>,count:u64,out:&mut impl Write,digest:&mut Sha256,bytes:&mut u64,dups:&mut u64,occ:&mut u64)->R<()>{
  if count>1{let id=id.ok_or("missing duplicate identity")?;charge(bytes,ID_BYTES as u64,MAX_INDEX_BYTES)?;out.write_all(&id).map_err(|_|"duplicate index write failed")?;digest.update(id);*dups=dups.checked_add(1).ok_or("duplicate count overflow")?;*occ=occ.checked_add(count).ok_or("duplicate occurrence overflow")?;}Ok(())
 }
 while let Some(Reverse((x,i)))=heap.pop(){
  need(last_row.is_none_or(|old|old<x),"index merge order/duplicate ordinal")?;last_row=Some(x);
  let id:Id=x[..ID_BYTES].try_into().map_err(|_|"index ID width")?;check_id(&id)?;
  let ordinal=u64::from_be_bytes(x[ID_BYTES..].try_into().map_err(|_|"index ordinal width")?);need(ordinal<n,"index ordinal outside census")?;
  if last_id!=Some(id){flush_dup(last_id,count,&mut out,&mut digest,&mut bytes,&mut dup_ids,&mut dup_rows)?;last_id=Some(id);count=0}
  count+=1;seen+=1;
  if let Some(y)=read_fixed::<ROW_BYTES>(&mut readers[i])?{need(y>x,"scratch run order")?;heap.push(Reverse((y,i)))}
 }
 flush_dup(last_id,count,&mut out,&mut digest,&mut bytes,&mut dup_ids,&mut dup_rows)?;out.flush().map_err(|_|"duplicate index flush failed")?;
 need(seen==ids,"index total row census")?;
 Ok(IndexMeta{pass:PassMeta{all_records:n,stream_bytes:len,stream_sha256:hash,valid_ids:ids,identity_census_complete:complete},duplicate_distinct_ids:dup_ids,duplicate_source_occurrences:dup_rows,index_total_bytes:bytes,duplicate_index_sha256:format!("{:x}",digest.finalize()),census_sha256,path:p,census_path})
}
struct Lookup{file:File,n:u64}
fn verify_index(meta:&IndexMeta)->R<Lookup>{
 let file=File::open(&meta.path).map_err(|_|"duplicate index open failed")?;
 need(file.metadata().map_err(|_|"duplicate index stat failed")?.len()==meta.duplicate_distinct_ids.checked_mul(ID_BYTES as u64).ok_or("duplicate index size overflow")?,"duplicate index byte census")?;
 let mut reader=BufReader::new(file);let mut previous=None;let mut d=Sha256::new();let mut n=0u64;
 while let Some(x)=read_fixed::<ID_BYTES>(&mut reader)?{
  check_id(&x)?;need(previous.is_none_or(|y|y<x),"duplicate index order")?;previous=Some(x);d.update(x);n+=1
 }
 need(n==meta.duplicate_distinct_ids&&format!("{:x}",d.finalize())==meta.duplicate_index_sha256,"duplicate index digest")?;
 Ok(Lookup{file:reader.into_inner(),n})
}
impl Lookup{
 fn contains(&mut self,id:&str)->R<bool>{
  let key=idbytes(id)?;let(mut lo,mut hi)=(0,self.n);
  while lo<hi{let mid=lo+(hi-lo)/2;let off=mid.checked_mul(ID_BYTES as u64).ok_or("index seek overflow")?;
   self.file.seek(SeekFrom::Start(off)).map_err(|_|"index seek failed")?;let x=read_fixed::<ID_BYTES>(&mut self.file)?.ok_or("index short lookup")?;check_id(&x)?;
   match x.cmp(&key){std::cmp::Ordering::Less=>lo=mid+1,std::cmp::Ordering::Greater=>hi=mid,std::cmp::Ordering::Equal=>return Ok(true)}
  }Ok(false)
 }
}
/// Complete second streaming pass after exact index sealed. Caller owns
/// fresh private output file and verifies compressed asset before/after;
/// decompressor exit and independent exact projection comparison are required
/// outside this library before publication/Store registration.
pub(super) fn project_pass<Rd:Read,W:Write>(reader:Rd,meta:&IndexMeta,output:W,asset_sha256:&str)->R<Value>{
 need(meta.pass.identity_census_complete,"global identity census not sealed")?;
 need(asset_sha256.len()==64&&asset_sha256.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f')),"invalid compressed asset identity")?;
 let mut lookup=verify_index(meta)?;let mut framing=stream::Framer::new(reader);let mut out=BufWriter::new(output);let mut hash=Sha256::new();
 let census_file=File::open(&meta.census_path).map_err(|_|"census open failed")?;
 need(census_file.metadata().map_err(|_|"census stat failed")?.len()==meta.pass.all_records.checked_mul(CENSUS_BYTES as u64).ok_or("census size overflow")?,"census byte count")?;
 let mut census=BufReader::new(census_file);let mut census_digest=Sha256::new();
 let(mut proj_bytes,mut receipt_bytes,mut ids,mut dup_rows)=(0u64,0u64,0u64,0u64);let mut disposition=BTreeMap::<String,u64>::new();let mut holds=0u64;
 while let Some(f)=framing.next()?{
  let (l,parsed)=stream::identity(&f)?;need(parsed,"second-pass identity incomplete")?;
  let c=census_row(&f,l.as_deref(),1)?;need(read_fixed::<CENSUS_BYTES>(&mut census)?==Some(c),"second-pass exact raw census mismatch")?;census_digest.update(c);
  let duplicate=if let Some(l)=l{ids+=1;lookup.contains(&l)?}else{false};
  let r=stream::project(&f,duplicate)?;let d=r["disposition"].as_str().ok_or("receipt disposition")?;
  *disposition.entry(d.into()).or_default()+=1;if duplicate{dup_rows+=1}holds+=r["holds"].as_array().ok_or("receipt hold census")?.len() as u64;
  let p=serde_json::to_vec(&r["projection"]).map_err(|_|"projection serialization")?;
  let mut line=serde_json::to_vec(&r).map_err(|_|"receipt serialization")?;line.push(b'\n');
  receipt_charge(&mut proj_bytes,&mut receipt_bytes,line.len() as u64,p.len() as u64)?;
  out.write_all(&line).map_err(|_|"private output write failed")?;hash.update(&line);
 }
 let(n,bytes,d)=framing.finish()?;out.flush().map_err(|_|"private output flush failed")?;
 need(n==meta.pass.all_records&&bytes==meta.pass.stream_bytes&&d==meta.pass.stream_sha256&&ids==meta.pass.valid_ids&&dup_rows==meta.duplicate_source_occurrences,"second-pass source/index mismatch")?;
 need(read_fixed::<CENSUS_BYTES>(&mut census)?.is_none()&&format!("{:x}",census_digest.finalize())==meta.census_sha256,"second-pass census digest mismatch")?;
 need(disposition.values().sum::<u64>()==n,"all-record denominator mismatch")?;
 // Recheck exact index after use. Custody must also deny concurrent writes
 // to private scratch paths while both passes run.
 verify_index(meta)?;
 Ok(json!({"schema":"idea-wikidata-lexeme-provisional-two-pass-v2","asset_sha256":asset_sha256,"stream_sha256":d,"stream_bytes":bytes,"all_source_records":n,"valid_ids":ids,"duplicate_distinct_ids":meta.duplicate_distinct_ids,"duplicate_source_occurrences":dup_rows,"dispositions":disposition,"hold_rows":holds,"index_total_bytes":meta.index_total_bytes,"duplicate_index_sha256":meta.duplicate_index_sha256,"source_order_census_sha256":meta.census_sha256,"projection_bytes":proj_bytes,"receipt_bytes":receipt_bytes,"source_order_ndjson_sha256":format!("{:x}",hash.finalize()),"provisional":true,"independent_comparison_required":true,"compressed_checksums_verified_by_this_module":false,"decompressor_exit_verified_by_this_module":false,"world_commitment":false,"sense_resolved":false,"template_authority":false,"human_semantics_acquired":false}))
}

#[cfg(test)]mod tests{
 use super::*;use std::io::Cursor;
 #[test]fn resource_v2_all_three_receipt_caps(){
  let(mut p,mut r)=(1_000_000_000,1_100_000_000);assert!(receipt_charge(&mut p,&mut r,0,0).is_ok());assert!(receipt_charge(&mut p,&mut r,1,0).is_err());
  let(mut p,mut r)=(600_000_000,1_500_000_000);assert!(receipt_charge(&mut p,&mut r,0,0).is_ok());assert!(receipt_charge(&mut p,&mut r,1,0).is_err());
  let(mut p,mut r)=(0,1_500_000_000);assert!(receipt_charge(&mut p,&mut r,1,0).is_err());
  let(mut p,mut r)=(1_000_000_000,0);assert!(receipt_charge(&mut p,&mut r,1,1).is_err());
  let(mut p,mut r)=(0,0);assert!(receipt_charge(&mut p,&mut r,0,1).is_err());
 }

 #[test]fn complete_two_pass_duplicate_across_languages(){
  // Authored IDs/token invented, not source dump examples. The foreign
  // occurrence must also quarantine the earlier English ID.
  let record=|id:&str,lang:&str,s:&str|json!({"type":"lexeme","id":id,"language":lang,"lexicalCategory":"Q9001","lemmas":{"en":{"language":"en","value":s}},"forms":[],"senses":[]});
  let input=serde_json::to_vec(&json!([record("L991","Q1860","vexx"),record("L992","Q1860","taww"),record("L991","Q9999","zurb")])).unwrap();
  let dir=std::env::temp_dir().join(format!("idea-wikidata-index-authored-{}",std::process::id()));assert!(!dir.exists());
  let a=build_index(Cursor::new(&input),&dir).unwrap();assert_eq!(a.pass.all_records,3);assert_eq!(a.duplicate_distinct_ids,1);assert_eq!(a.duplicate_source_occurrences,2);
  let mut out=vec![];let m=project_pass(Cursor::new(&input),&a,&mut out,&"a".repeat(64)).unwrap();assert_eq!(m["dispositions"],json!({"candidate":1,"duplicate_identity":2}));
  let r=std::str::from_utf8(&out).unwrap().lines().map(|l|serde_json::from_str::<Value>(l).unwrap()).collect::<Vec<_>>();assert_eq!(r.len(),3);
  assert!(r[0]["projection"].is_null());assert_eq!(r[1]["projection"]["id"],"L992");assert!(r[2]["projection"].is_null());
  assert!(project_pass(Cursor::new(&b"[{}]"[..]),&a,Vec::<u8>::new(),&"a".repeat(64)).is_err());
  fs::remove_dir_all(dir).unwrap();
 }
}
