//! Private exact native V2 gate. No fetch. Requires external approved freeze and outer wrapper.
use super::{wikidata_lexeme_index as index,need,digest,json_write,create,R};
use serde_json::{json,Value};use sha2::{Sha256,Digest};
use std::{fs::{self,File},io::Read,os::unix::fs::{MetadataExt,PermissionsExt},path::{Path,PathBuf},process::{Command,Stdio},thread,env};
fn contract()->Value{serde_json::from_str(include_str!("../CONTRACT.json")).expect("embedded constant")}
fn string<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().ok_or("missing string")}
fn uint(v:&Value,k:&str)->R<u64>{v[k].as_u64().ok_or("missing uint")}
fn hash(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
fn canon(b:&[u8])->R<Value>{let v:Value=serde_json::from_slice(b).map_err(|_|"JSON")?;need(serde_json::to_vec(&v).map_err(|_|"JSON")?==b,"noncanonical/duplicate JSON")?;Ok(v)}
fn exact_fields(v:&Value,names:&[&str])->bool{v.as_object().is_some_and(|o|o.len()==names.len()&&names.iter().all(|n|o.contains_key(*n)))}
fn gate(b:&[u8],approved:&str)->R<Value>{
 let c=contract();need(hash(approved)&&digest(b)==approved,"freeze SHA mismatch")?;let v=canon(b)?;
 let hs=c["hash_fields"].as_array().ok_or("contract")?;
 let mut fields=hs.iter().map(|x|x.as_str().unwrap()).collect::<Vec<_>>();
 fields.extend(["schema","asset","caps","authorization","custody_directory_only","predownload_free_bytes","python_version","rustc_version"]);
 need(exact_fields(&v,&fields),"freeze field census")?;
 need(v["schema"]=="idea-wikidata-v2-native-custody-freeze-v1"&&v["authorization"]=="separate_parent_authorized_exact_private_acquisition_v2"&&v["custody_directory_only"]==true,"separate actual authorization missing")?;
 for k in ["source_sha256","notice_sha256","asset_pin_sha256"]{need(v[k]==c[k],"official source mismatch")?;}
 need(v["asset"]==c["asset"]&&v["caps"]==c["native_caps"],"asset/caps mismatch")?;
 need(uint(&v,"predownload_free_bytes")?>=5_200_000_000&&!string(&v,"python_version")?.is_empty()&&v["rustc_version"]=="rustc 1.101.0 (4fe83d837 2026-12-22)","runtime/disk mismatch")?;
 for k in hs{need(hash(string(&v,k.as_str().unwrap())?),"hash pin malformed")?;}Ok(v)
}
fn pre_scope(b:&[u8],f:&Value)->R<()>{
 let c=contract();let p=canon(b)?;let keys=c["preacquisition_fields"].as_array().unwrap().iter().map(|x|x.as_str().unwrap()).collect::<Vec<_>>();
 need(exact_fields(&p,&keys),"preacquisition scope fields")?;
 need(p["schema"]=="idea-wikidata-v2-preacquisition-scope-v1"&&p["authorization"]=="separate_parent_authorized_v2_exact_private_scope"&&p["custody_directory_only"]==true&&p["source_asset"]==c["asset"]&&p["caps"]==c["shared_caps"]&&p["recovery_policy"]==c["recovery_policy"]&&p["memory_bytes"]==536870912u64,"preacquisition scope mismatch")?;
 for k in ["source_sha256","notice_sha256","asset_pin_sha256","exposure_sha256","native_binary_sha256","native_source_sha256","oracle_sha256","controller_sha256","launcher_sha256","hold_diagnostic_sha256","python_sha256","python_version","predownload_free_bytes"]{need(p[k]==f[k],"shared preacquisition pin mismatch")?;}
 need(!string(&p,"sqlite_version")?.is_empty()&&uint(&p,"campaign_started_utc_epoch")?>0,"preacquisition runtime")?;Ok(())
}
fn canonical_path(p:&Path)->R<PathBuf>{let c=p.canonicalize().map_err(|_|"path")?;need(p==c&&p.is_absolute(),"noncanonical path/symlink")?;Ok(c)}
fn regular(p:&Path,private:bool)->R<u64>{let m=fs::symlink_metadata(p).map_err(|_|"file metadata")?;need(m.is_file()&&m.nlink()==1,"nonregular/hard-linked path")?;canonical_path(p)?;if private{need(m.permissions().mode()&0o777==0o600,"private mode")?;}Ok(m.len())}
fn filehash(p:&Path,private:bool)->R<String>{let n=regular(p,private)?;let mut f=File::open(p).map_err(|_|"open")?;let mut h=Sha256::new();let mut b=vec![0;1024*1024];let mut k=0u64;loop{let m=f.read(&mut b).map_err(|_|"read")?;if m==0{break}k=k.checked_add(m as u64).ok_or("count")?;h.update(&b[..m]);}need(k==n&&regular(p,private)?==n,"file size changed")?;Ok(format!("{:x}",h.finalize()))}
fn small(p:&Path)->R<Vec<u8>>{let n=regular(p,true)?;need(n<=65536,"metadata cap")?;let b=fs::read(p).map_err(|_|"read metadata")?;need(b.len() as u64==n&&regular(p,true)?==n,"metadata changed")?;Ok(b)}
fn metadata(c:&Path,f:&Value)->R<()>{let k=contract();for (n,key) in k["metadata_files"].as_object().unwrap(){let b=small(&c.join(n))?;need(digest(&b)==string(f,key.as_str().unwrap())?,"metadata pin mismatch")?;if n=="SCOPE.json"{need(canon(&b)?==k["native_scope"],"native scope mismatch")?;}if n=="PREACQUISITION-SCOPE.json"{pre_scope(&b,f)?;}}Ok(())}
fn tree(p:&Path)->R<u64>{let m=fs::symlink_metadata(p).map_err(|_|"custody stat")?;if m.is_file(){return regular(p,true)}need(m.is_dir()&&!m.file_type().is_symlink()&&m.permissions().mode()&0o777==0o700,"private custody dir")?;let mut n=0u64;for x in fs::read_dir(p).map_err(|_|"custody read")?{n=n.checked_add(tree(&x.map_err(|_|"entry")?.path())?).ok_or("custody overflow")?;}Ok(n)}
fn bzip<T>(asset:&Path,tool:&Path,f:impl FnOnce(std::process::ChildStdout)->R<T>)->R<T>{
 let mut child=Command::new(tool).arg("-dc").arg("--").arg(asset).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_|"decompressor spawn")?;
 let Some(err)=child.stderr.take()else{let _=child.kill();let _=child.wait();return Err("stderr unavailable")};let Some(out)=child.stdout.take()else{let _=child.kill();let _=child.wait();return Err("stdout unavailable")};
 let drain=match thread::Builder::new().stack_size(128*1024).spawn(move||->R<u64>{let mut r=err;let mut b=[0;4096];let mut n=0u64;loop{let k=r.read(&mut b).map_err(|_|"decompressor stderr")?;if k==0{return Ok(n)}n=n.checked_add(k as u64).ok_or("stderr count")?;}}){Ok(t)=>t,Err(_)=>{let _=child.kill();let _=child.wait();return Err("stderr drain")}};
 let result=f(out);if result.is_err(){let _=child.kill();}let status=child.wait().map_err(|_|"decompressor wait")?;let n=drain.join().map_err(|_|"stderr drain")??;let v=result?;need(status.success()&&n==0,"decompression exit or diagnostic failure")?;Ok(v)
}
pub(super) fn run(c:&Path,approved:&str,tool:&Path)->R<Value>{
 canonical_path(c)?;let k=contract();let fpath=c.join("FREEZE.json");let f=gate(&small(&fpath)?,approved)?;
 need(env::var("IDEA_V2_WRAPPER_APPROVED").ok().as_deref()==Some(approved),"outer wrapper required")?;
 let limits=fs::read_to_string("/proc/self/limits").map_err(|_|"limits")?;let line=limits.lines().find(|x|x.starts_with("Max address space")).ok_or("AS missing")?;let fields=line.split_whitespace().collect::<Vec<_>>();need(fields.get(3)==Some(&"234881024")&&fields.get(4)==Some(&"234881024"),"fixed AS required")?;
 metadata(c,&f)?;let source=string(&k,"source_sha256")?;let name=string(&k["asset"],"filename")?;
 let mut names=fs::read_dir(c).map_err(|_|"custody listing")?.map(|x|x.map_err(|_|"entry").and_then(|x|x.file_name().into_string().map_err(|_|"filename"))).collect::<R<Vec<_>>>()?;names.sort();
 let mut expected=vec!["FREEZE.json","NATIVE.lock",name];expected.extend(k["metadata_files"].as_object().unwrap().keys().map(String::as_str));expected.sort();
 need(names==expected&&tree(c)?<=510_000_000,"exact custody input census")?;
 let a=c.join(name);let bin=env::current_exe().map_err(|_|"binary")?;let check=||->R<()>{need(regular(&a,true)?==uint(&k["asset"],"bytes")?&&filehash(&a,true)?==source&&filehash(tool,false)?==string(&f,"bzip2_sha256")?&&filehash(&bin,false)?==string(&f,"native_binary_sha256")?,"runtime/source hash mismatch")};check()?;
 let out=c.join("native-v2");fs::create_dir(&out).map_err(|_|"fresh out")?;
 let m=bzip(&a,tool,|r|index::build_index(r,&out.join("index")))?;need(tree(c)?<=1_210_000_000,"index size")?;check()?;
 let s=bzip(&a,tool,|r|index::project_pass(r,&m,create(&out.join("receipts.ndjson"))?,source))?;
 need(tree(c)?<=3_310_000_000,"native size")?;check()?;metadata(c,&f)?;need(digest(&small(&fpath)?)==approved,"freeze changed")?;
 let summary=json!({"schema":"idea-wikidata-native-provisional-harness-v2","freeze_sha256":approved,"compressed_asset_sha256":source,"compressed_sha256_verified_by_harness":true,"decompressor_exit_verified_by_harness":true,"compressed_md5_sha1_verified_by_harness":false,"independent_oracle_required":true,"projection":s,"provisional":true,"world_commitment":false,"human_semantics_acquired":false});json_write(&out.join("SUMMARY.json"),&summary)?;
 let p=&summary["projection"];let census=out.join("index/source-order-census.bin");let receipt=out.join("receipts.ndjson");let cn=regular(&census,true)?;let rn=regular(&receipt,true)?;let ch=filehash(&census,true)?;let rh=filehash(&receipt,true)?;
 need(cn==uint(p,"all_source_records")?.checked_mul(81).ok_or("census overflow")?&&rn==uint(p,"projection_bytes")?.checked_add(uint(p,"receipt_bytes")?).ok_or("receipt overflow")?&&p["source_order_census_sha256"]==ch&&p["source_order_ndjson_sha256"]==rh,"final output mismatch")?;
 let regen=json!({"schema":"idea-wikidata-v2-native-regeneration-receipt-v1","native_binary_sha256":f["native_binary_sha256"],"native_source_sha256":f["native_source_sha256"],"native_freeze_sha256":approved,"native_summary_sha256":filehash(&out.join("SUMMARY.json"),true)?,"source_sha256":source,"source_bytes":k["asset"]["bytes"],"census_sha256":ch,"census_bytes":cn,"receipt_sha256":rh,"receipt_bytes":rn,"stream_sha256":p["stream_sha256"],"stream_bytes":p["stream_bytes"],"records":p["all_source_records"],"valid_ids":p["valid_ids"],"duplicate_distinct_ids":p["duplicate_distinct_ids"],"duplicate_source_occurrences":p["duplicate_source_occurrences"],"duplicate_index_sha256":p["duplicate_index_sha256"],"projection_bytes":p["projection_bytes"],"nonprojection_bytes":p["receipt_bytes"],"provisional":true,"native_exit_and_eof_verified":false});
 json_write(&out.join("NATIVE-RECEIPT-PREEXIT.json"),&regen)?;need(tree(c)?<=3_700_000_000,"combined custody")?;Ok(regen)
}
#[cfg(test)]mod tests{use super::*;fn valid()->Value{let k=contract();let mut f=json!({"schema":"idea-wikidata-v2-native-custody-freeze-v1","asset":k["asset"],"caps":k["native_caps"],"authorization":"separate_parent_authorized_exact_private_acquisition_v2","custody_directory_only":true,"predownload_free_bytes":5200000000u64,"python_version":"authored","rustc_version":"rustc 1.101.0 (4fe83d837 2026-12-22)"});for x in k["hash_fields"].as_array().unwrap(){f[x.as_str().unwrap()]=json!("1".repeat(64));}for x in ["source_sha256","notice_sha256","asset_pin_sha256"]{f[x]=k[x].clone();}f}
fn okay(v:&Value)->bool{let bytes=serde_json::to_vec(v).unwrap();gate(&bytes,&digest(&bytes)).is_ok()}
#[test]fn authored_freeze_and_shared_scope_refuse_fail_closed(){let v=valid();assert!(okay(&v));let b=include_bytes!("../FREEZE-TEMPLATE.json");assert!(gate(b,&digest(b)).is_err());for(k,x)in [("authorization",json!("NOT_AUTHORIZED_TEMPLATE")),("source_sha256",json!("0".repeat(64))),("notice_sha256",json!("0".repeat(64))),("oracle_sha256",json!("UNSET")),("predownload_free_bytes",json!(0)),("scope_sha256",json!(true)),("custody_directory_only",json!(false))]{let mut f=v.clone();f[k]=x;assert!(!okay(&f));}let mut f=v.clone();f["caps"]["native_nonprojection_bytes"]=json!(1500000001u64);assert!(!okay(&f));let b=serde_json::to_vec(&v).unwrap();assert!(gate(&b,&"0".repeat(64)).is_err());let k=contract();let mut p=json!({"schema":"idea-wikidata-v2-preacquisition-scope-v1","authorization":"separate_parent_authorized_v2_exact_private_scope","source_asset":k["asset"],"caps":k["shared_caps"],"recovery_policy":k["recovery_policy"],"memory_bytes":536870912u64,"campaign_started_utc_epoch":1,"custody_directory_only":true,"sqlite_version":"authored"});for x in ["source_sha256","notice_sha256","asset_pin_sha256","exposure_sha256","native_binary_sha256","native_source_sha256","oracle_sha256","controller_sha256","launcher_sha256","hold_diagnostic_sha256","python_sha256","python_version","predownload_free_bytes"]{p[x]=v[x].clone();}assert!(pre_scope(&serde_json::to_vec(&p).unwrap(),&v).is_ok());p["oracle_sha256"]=json!("0".repeat(64));assert!(pre_scope(&serde_json::to_vec(&p).unwrap(),&v).is_err());}}
