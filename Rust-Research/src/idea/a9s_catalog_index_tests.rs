//! Synthetic-only source fixtures. No Store, actual source or corpus input.
use super::*;
use super::super::a9r_catalog::{Vertex,Support,SlotSupport,Lexical,Incoming,Shape};
fn h(s:&str)->String{raw(s.as_bytes())}
fn body(lemma:&str)->FragmentBody{
 FragmentBody{kind:"root_singleton".into(),vertices:vec![Vertex{
    vertex:0,shape:Shape{upos:"NOUN".into(),xpos:"NN".into(),feats:BTreeMap::new()},
    lexical:Lexical::Literal{lemma_sha256:h(lemma)},protected:false,
    incoming:Incoming::Root{relation:"root".into()},outbound_open:vec![],outbound_state:"closed_complete_basic_star".into()}],
    edges:vec![],order_pairs:vec![],abstraction:"literal".into(),scope:"unresolved".into(),semantic_claim:false,complete_basic_stars_only:true}
}
fn entry(lemma:&str,yes:bool)->(String,CatalogEntry){
 let b=body(lemma);let id=fragment_body_sha(&b).unwrap();
 let mut witnesses=vec![h(&format!("invented-witness-{lemma}-a"))];
 if yes{witnesses.push(h(&format!("invented-witness-{lemma}-b")))}witnesses.sort();
 (id,CatalogEntry{body:b,support:Support{document_count:witnesses.len(),witness_count:witnesses.len(),
    slots:BTreeMap::new(),reusable:yes},witness_sha256:witnesses})
}
fn fixture()->(Index,RegistryPin,Context){
 let entries=BTreeMap::from([entry("vurn",true),entry("sfoz",false)]);
 let(hh,counts)=index_integrity(&entries).unwrap();
 let current=Context{graph_identity_sha256:h("invented-graph-a"),source_record_key:"invented-source-key".into(),source_record_sha256:h("invented-registry"),
    validator_version:VALIDATOR_VERSION.into(),validator_build_sha256:h("invented-validator-build"),source_files:BTreeMap::new()};
 let digest=audit_receipt_digest(&current,&hh,&counts).unwrap();
 let r=FullReplayReceipt{context:current.clone(),full_reaggregation_receipt_sha256:digest,
    entry_set_sha256:hh,counts};
 let index=Index{schema:SCHEMA.into(),full_replay:r.clone(),entries};
 let bytes=serde_json::to_vec(&index).unwrap();
 let pin=RegistryPin{schema:SCHEMA.into(),full_replay:r,index_sha256:raw(&bytes),index_bytes:bytes.len() as u64};
 (index,pin,current)
}
#[test]
fn authored_full_index_integrity_and_competitor_retention(){
 let(index,pin,current)=fixture();
 check_receipt_and_index(&index,&pin,&current).unwrap();
 assert_eq!(pin.full_replay.counts.bodies,2);assert_eq!(pin.full_replay.counts.witnesses,3);assert_eq!(pin.full_replay.counts.reusable,1);assert_eq!(pin.full_replay.counts.nonadmitting,1);
 let mut missing=index.clone();missing.entries.retain(|_,e|e.support.reusable);
 assert!(check_receipt_and_index(&missing,&pin,&current).is_err());
 let mut reuse=index.clone();let bad=reuse.entries.values_mut().find(|e|!e.support.reusable).unwrap();bad.support.reusable=true;
 assert!(check_receipt_and_index(&reuse,&pin,&current).is_err());
 let mut malformed=index.clone();malformed.entries.values_mut().next().unwrap().body.vertices[0].outbound_state="open".into();
 assert!(check_receipt_and_index(&malformed,&pin,&current).is_err());
 let mut duplicate=index.clone();let first=duplicate.entries.values().next().unwrap().witness_sha256[0].clone();
 duplicate.entries.values_mut().nth(1).unwrap().witness_sha256[0]=first;
 assert!(check_receipt_and_index(&duplicate,&pin,&current).is_err());
 assert_eq!(index_integrity(&index.entries).unwrap().0,pin.full_replay.entry_set_sha256);
}
#[test]
fn authored_index_slot_support_and_structural_controls(){
 let mut b=body("drax");b.vertices[0].lexical=Lexical::Slot{slot:0};b.abstraction="abstract".into();
 let id=fragment_body_sha(&b).unwrap();
 let mut ws=vec![h("authored-slot-a"),h("authored-slot-b")];ws.sort();
 let e=CatalogEntry{body:b,support:Support{document_count:2,witness_count:2,slots:BTreeMap::from([("0".into(),
    SlotSupport{doc_count:2,lemma_count:2,cross_doc_distinct:true})]),reusable:true},witness_sha256:ws};
 let mut entries=BTreeMap::from([(id.clone(),e)]);
 assert!(index_integrity(&entries).is_ok());
 entries.get_mut(&id).unwrap().support.slots.get_mut("0").unwrap().lemma_count=1;
 assert!(index_integrity(&entries).is_err());
}
#[test]
fn authored_wrong_graph_source_version_receipt_and_synthetic_mint_refused(){
 let(index,pin,current)=fixture();
 for change in 0..4{
  let mut c=current.clone();match change{
   0=>c.graph_identity_sha256=h("invented-unrelated-graph"),
   1=>c.source_record_sha256=h("invented-different-registry"),
   2=>c.validator_version="invented-old-validator".into(),
   _=>c.validator_build_sha256=h("invented-other-build"),
  }
  assert!(check_receipt_and_index(&index,&pin,&c).is_err());
 }
 let mut tampered=pin.clone();tampered.full_replay.full_reaggregation_receipt_sha256=h("invented-tampered-audit");
 assert!(check_receipt_and_index(&index,&tampered,&current).is_err());
 let mut wrong_schema=index.clone();wrong_schema.schema="invented-old-schema".into();
 assert!(check_receipt_and_index(&wrong_schema,&pin,&current).is_err());
 // Test-only fabricated token cannot create a production source index.
 let fake=FullReplayValidated{receipt:index.full_replay,catalog:FragmentCatalog{catalog_sha256:h("fake-catalog"),
    aggregate_sha256:h("fake-aggregate"),receipt_sha256:h("fake-receipt"),entries:index.entries}};
 assert!(create_from_full(fake).is_err());
}
struct Temp(std::path::PathBuf);
impl Drop for Temp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn temp()->Temp{
 use std::sync::atomic::{AtomicU64,Ordering};
 static N:AtomicU64=AtomicU64::new(0);
 let p=std::env::temp_dir().join(format!("a9s-authored-index-{}-{}",std::process::id(),N.fetch_add(1,Ordering::Relaxed)));
 let mut b=fs::DirBuilder::new();#[cfg(unix)]{b.mode(0o700);}b.create(&p).unwrap();Temp(p)
}
fn write_private(p:&Path,b:&[u8]){
 let mut o=OpenOptions::new();o.create_new(true).write(true);#[cfg(unix)]{o.mode(0o600);}
 let mut f=o.open(p).unwrap();f.write_all(b).unwrap();f.sync_all().unwrap();
}
#[test]
fn authored_index_and_source_byte_mode_tamper_refused(){
 let(index,pin,_current)=fixture();let t=temp();
 let path=t.0.join(INDEX_FILENAME);
 let bytes=serde_json::to_vec(&index).unwrap();write_private(&path,&bytes);
 let ap=ArtifactPin{sha256:pin.index_sha256.clone(),bytes:pin.index_bytes};
 assert_eq!(read_index(&path,&ap).unwrap(),index);
 let mut changed=bytes.clone();changed[0]^=1;fs::write(&path,&changed).unwrap();assert!(read_index(&path,&ap).is_err());
 fs::write(&path,&bytes).unwrap();
 #[cfg(unix)]{fs::set_permissions(&path,fs::Permissions::from_mode(0o644)).unwrap();assert!(read_index(&path,&ap).is_err());fs::set_permissions(&path,fs::Permissions::from_mode(0o600)).unwrap();}
 let t2=temp();let mut pins=BTreeMap::new();
 for(name,_,_)in FILES{
  let b=if name=="AGGREGATE.json"{b"{}".as_slice()}else{b"synthetic-only".as_slice()};
  write_private(&t2.0.join(name),b);pins.insert(name.into(),ArtifactPin{sha256:raw(b),bytes:b.len() as u64});
 }
 assert_eq!(check_source_bytes(&t2.0,&pins).unwrap().0,json!({}));
 fs::write(t2.0.join("AGGREGATE.json"),b"[]").unwrap();assert!(check_source_bytes(&t2.0,&pins).is_err());
 fs::write(t2.0.join("AGGREGATE.json"),b"{}").unwrap();
 write_private(&t2.0.join("unexpected"),b"x");assert!(check_source_bytes(&t2.0,&pins).is_err());
}
#[test]
fn authored_immutable_registry_links_and_build_identity(){
 let(_,p,current)=fixture();
 let source_record=index_record(&p).unwrap();
 assert_eq!(source_record.kind,"IdeaA9sPrivateCatalogueIndex");
 assert_eq!(source_record.links.get("DERIVED_FROM").map(String::as_str),Some(SOURCE_KEY));
 assert_eq!(source_record.links.get("BOUND_TO_GRAPH_IDENTITY").map(String::as_str),Some(GRAPH_ID_KEY));
 let g=identity_record(&current.graph_identity_sha256);
 assert_eq!(g.kind,"IdeaA9sGraphIdentity");assert!(g.links.is_empty());
 assert_ne!(g,identity_record(&h("authored-different-identity")));
 let mut changed=p;changed.index_sha256=h("authored-different-index-bytes");
 assert_ne!(source_record,index_record(&changed).unwrap());
 assert!(hash(&validator_build_sha()));assert_eq!(validator_build_sha(),validator_build_sha());
}
