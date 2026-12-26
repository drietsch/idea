//! Independent finite owner-bijection oracle fixture. Authored only, no corpus.
#![cfg(test)]
use super::a9v_owner_partition::{OwnerRole,OwnerObservation,OwnerPartition,canonical_partition,validate_partition,matches_partition};
use serde::Deserialize;
use std::{collections::BTreeMap,path::PathBuf};
#[derive(Deserialize)] struct Case{id:String,expected_roles:Vec<OwnerRole>,observations:Vec<OwnerObservation>,valid:bool,expected_partition:Option<OwnerPartition>}
#[derive(Deserialize)] struct Pair{left:String,right:String,equal:bool}
#[derive(Deserialize)] struct Fixtures{schema:String,cases:Vec<Case>,pairs:Vec<Pair>}
fn fixtures()->Fixtures {
 let root=std::env::var_os("IDEA_RESEARCH_ROOT").map(PathBuf::from).unwrap_or_else(||PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf());
 let p=root.join("Idea-app/a9v-oracle/AUTHORED-STRICT-OWNER-COMPACT.json");
 let bytes=std::fs::read(p).expect("exact compact authored A9v owner fixture");
 use sha2::{Sha256,Digest};
 use serde_json::{Value,json};
 assert_eq!(format!("{:x}",Sha256::digest(&bytes)),"91b42ca3ea37ae3775065298ba162dcc82cd54026448802fa27ec7bdc1ced11e");
 let packed:Value=serde_json::from_slice(&bytes).unwrap();
 assert_eq!(packed["schema"],"a9v-authored-strict-owner-compact-v1");
 let full_digest="3addfd096d364c4df6b55e2313633f4aa95258303066c640a3902b8985a2648e";
 assert_eq!(packed["full_sha256"],full_digest);
 let roles=packed["roles"].as_array().unwrap();let partitions=packed["partitions"].as_array().unwrap();
 let ix=|v:&Value| usize::try_from(v.as_u64().unwrap()).unwrap();
 let mut cases=Vec::new();let mut valid_ids=Vec::new();
 for c in packed["cases"].as_array().unwrap(){
   let a=c.as_array().unwrap();assert_eq!(a.len(),5);
   let rs=a[1].as_array().unwrap().iter().map(|r|roles[ix(r)].clone()).collect::<Vec<_>>();
   let obs=a[2].as_array().unwrap().iter().map(|o|{
     let x=o.as_array().unwrap();assert_eq!(x.len(),3);
     json!({"role":roles[ix(&x[0])],"owner_id":x[1],"component_id":x[2]})
   }).collect::<Vec<_>>();
   if a[3].as_bool().unwrap(){valid_ids.push(a[0].clone())}
   let part=if a[4].is_null(){Value::Null}else{partitions[ix(&a[4])].clone()};
   cases.push(json!({"id":a[0],"expected_roles":rs,"observations":obs,"valid":a[3],"expected_partition":part}));
 }
 let bits=packed["pair_bits"].as_str().unwrap().as_bytes();
 assert_eq!(bits.len(),valid_ids.len()*valid_ids.len());
 let mut pairs=Vec::new();
 for (i,l) in valid_ids.iter().enumerate(){for (j,r) in valid_ids.iter().enumerate(){
    let bit=bits[i*valid_ids.len()+j];assert!(matches!(bit,b'0'|b'1'));
    pairs.push(json!({"left":l,"right":r,"equal":bit==b'1'}))
 }}
 let expanded=json!({"schema":packed["full_schema"],"summary":packed["summary"],"cases":cases,"pairs":pairs});
 let mut full_bytes=serde_json::to_vec(&expanded).unwrap();full_bytes.push(b'\n');
 assert_eq!(format!("{:x}",Sha256::digest(&full_bytes)),full_digest,"compact expansion lost original frozen fixture bytes");
 serde_json::from_slice(&full_bytes).unwrap()
}

#[test]
fn independent_owner_bijection_full_finite_denominator() {
 let f=fixtures();assert_eq!(f.schema,"a9v-authored-source-realizable-owner-oracle-v2");assert_eq!((f.cases.len(),f.pairs.len()),(121,7921));
 let mut valid=BTreeMap::new();let mut invalid=0usize;
 for case in &f.cases{
  let actual=canonical_partition(&case.expected_roles,&case.observations);
  if case.valid{
   let part=actual.unwrap_or_else(|e|panic!("valid case {} refused: {e}",case.id));
   assert_eq!(Some(&part),case.expected_partition.as_ref(),"{}",case.id);
   assert!(validate_partition(&case.expected_roles,&part).is_ok(),"{}",case.id);
   assert_eq!(matches_partition(&case.expected_roles,&part,&case.observations),Ok(true),"{}",case.id);
   assert!(valid.insert(case.id.as_str(),(case,part)).is_none());
  } else {
   assert!(actual.is_err(),"invalid case {} admitted",case.id);invalid+=1;
  }
 }
 assert_eq!((valid.len(),invalid),(89,32));
 let mut yes=0;
 for pair in &f.pairs{
   let (lc,lp)=&valid[pair.left.as_str()];let (rc,rp)=&valid[pair.right.as_str()];
   assert_eq!(lp==rp,pair.equal,"pair {} {}",lc.id,rc.id);
   // Distinct inventories are refused, not equal; exact same normalized partition must replay.
   let replay=matches_partition(&lc.expected_roles,lp,&rc.observations);
   assert_eq!(replay==Ok(true),pair.equal,"pair replay {} {}",lc.id,rc.id);
   yes+=usize::from(pair.equal);
 }
 assert_eq!(yes,581);
}
#[test]
fn independent_owner_tamper_and_missing_role_replay_refusal(){
 let f=fixtures();
 let case=f.cases.iter().find(|c|c.valid&&c.expected_partition.as_ref().is_some_and(|p|p.len()>1)).unwrap();
 let p=case.expected_partition.as_ref().unwrap();
 let mut omitted=p.clone();omitted.pop();
 assert!(validate_partition(&case.expected_roles,&omitted).is_err());
 let mut duplicate=p.clone();duplicate.push(p[0].clone());
 assert!(validate_partition(&case.expected_roles,&duplicate).is_err());
 let mut changed=p.clone();changed[0].alignment="virtual_replace_whole".into();
 if changed!=*p {assert!(validate_partition(&case.expected_roles,&changed).is_err());}
}
