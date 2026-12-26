//! cfg(test) native harness. Copy into Rust-Research/src/idea and declare it
//! ONLY as #[cfg(test)] mod a9r_authored_oracle_test. Not a Store or CLI API.
use super::a9r_catalog::{CatalogEntry,FragmentCatalog};
use super::a9r_compose::{compose_finite,ComposeLimits,ComposeResult};
use super::a9r_lattice::{a9r_token_kind,A9rLattice,A9rReading,A9rToken};
use serde::Serialize;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::BTreeMap;

fn raw(x:&str)->String{format!("{:x}",Sha256::digest(x.as_bytes()))}
fn canonical_hash(x:&impl Serialize)->String{let v=serde_json::to_value(x).unwrap();format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))}
fn sealed_id(x:&impl Serialize,field:&str,prefix:&str)->String{let mut v=serde_json::to_value(x).unwrap();v.as_object_mut().unwrap().remove(field);format!("{}{}",prefix,canonical_hash(&v))}
fn s<'a>(v:&'a Value,k:&str)->&'a str{v[k].as_str().unwrap()}
fn n(v:&Value,k:&str)->usize{v[k].as_u64().unwrap() as usize}
fn fixtures()->Value{let bytes=include_str!("../../../Idea-app/a9r-composition-audit/FIXTURES.json");assert_eq!(raw(bytes),"0ab9932fbc8666fca41e1464efd22ae9c27a7355fddea15deab0841085920087");serde_json::from_str(bytes).unwrap()}

fn input(c:&Value)->(FragmentCatalog,A9rLattice,BTreeMap<String,String>){
 let mut entries=BTreeMap::new();
 for fragment in c["catalogue"].as_array().unwrap(){let f:CatalogEntry=serde_json::from_value(fragment.clone()).unwrap();assert!(entries.insert(canonical_hash(&f.body),f).is_none());}
 // Distinct artificial-only hashes, not the identifiers of any actual source registry.
 let catalog=FragmentCatalog{catalog_sha256:canonical_hash(&entries),aggregate_sha256:raw("invented fixture aggregate only"),receipt_sha256:raw("invented fixture receipt only"),entries};
 let mut mapping=BTreeMap::new();let mut tokens=Vec::new();
 for t in c["tokens"].as_array().unwrap(){
  let txt=s(t,"surface");let start=n(t,"start_byte");let end=n(t,"end_byte");let mut readings=Vec::new();
  for src in t["readings"].as_array().unwrap(){let shape=&src["shape"];let lemma=s(src,"lemma").to_owned();
   let mut r=A9rReading{id:String::new(),start,end,surface:txt.into(),lemma_sha256:raw(&lemma),lemma,upos:s(shape,"upos").into(),xpos:s(shape,"xpos").into(),feats:serde_json::from_value(shape["feats"].clone()).unwrap(),provenance:"authored_fixture_only_not_human_source".into(),admitted:src["admitted"].as_bool().unwrap(),source_attested_exact_form:false,evidence:json!({"synthetic_test_only":true,"human_source":false})};
   r.id=sealed_id(&r,"id","a9r-read-");assert!(mapping.insert(s(src,"id").into(),r.id.clone()).is_none());readings.push(r);
  }
  tokens.push(A9rToken{start,end,text:txt.into(),kind:a9r_token_kind(txt),orthographic:true,readings,wrappers:vec![],morphology:Value::Null});
 }
 let mut lattice=A9rLattice{schema:"idea-a9r-raw-lexical-lattice-v1".into(),status:"lexical_lattice_candidates".into(),text_sha256:raw(s(c,"raw")),source_artifact_sha256:Some(raw("artificial fixture only, no EWT")),tokens,diagnostics:vec![],receipt_id:String::new(),classic_weights:false,human_semantics_acquired:false,world_commitment:false};
 lattice.receipt_id=sealed_id(&lattice,"receipt_id","a9r-lattice-");(catalog,lattice,mapping)
}
fn expected(c:&Value,mapping:&BTreeMap<String,String>)->Vec<Value>{
 let mut v=c["expected"].as_array().unwrap().iter().map(|x|{let mut t=x.clone();t["readings"]=json!(x["readings"].as_array().unwrap().iter().map(|a|mapping[a.as_str().unwrap()].clone()).collect::<Vec<_>>());t}).collect::<Vec<_>>();v.sort_by_key(|x|serde_json::to_string(x).unwrap());v
}
fn actual(claim:&ComposeResult)->Vec<Value>{let mut a=claim.candidates.iter().map(|x|json!({"span_indices":x.tree.span_indices,"readings":x.tree.readings,"root":x.tree.root,"edges":x.tree.edges.iter().map(|e|json!([e.child,e.head,e.relation])).collect::<Vec<_>>(),"admitted":x.reusable_cover&&x.lexical_admitted})).collect::<Vec<_>>();a.sort_by_key(|x|serde_json::to_string(x).unwrap());a}

#[test]
fn actual_compose_matches_independent_authored_tree_oracle(){
 let doc=fixtures();let rows=doc["cases"].as_array().unwrap();assert_eq!(rows.len(),22);let mut tested=0;
 for c in rows{
  let id=s(c,"id");if c["special"]=="mutate_body_after_digest"{continue}
  let (cat,lat,map)=input(c);let mut limits=ComposeLimits::default();
  match c["special"].as_str(){Some("candidate_budget_below_required_exhaustion")=>limits.max_states=1,Some("candidate_cap_one_for_two_distinct_complete_trees")=>limits.max_candidates=1,None=>{},Some(other)=>panic!("unknown fixture control {other}")}
  let r=compose_finite(&cat,&lat,s(c,"raw"),&limits).unwrap_or_else(|e|panic!("{id} unexpected compose error: {e}"));
  if c["special"].is_string(){assert_eq!(r.status,"abstain_resource_limit","{id}");assert!(!r.complete_search,"{id}");assert!(r.candidates.is_empty(),"{id} partial candidate leak");}
  else{
   let e=expected(c,&map);assert_eq!(actual(&r),e,"{id} exact tree set");assert!(r.complete_search,"{id} incomplete");
   let status=if id=="R4-15-uncovered-raw-span"{"abstain_unresolved_lexical_path"}else if e.is_empty(){"abstain_no_complete_syntax"}else if e.len()>1{"abstain_ambiguous_syntax"}else if !e[0]["admitted"].as_bool().unwrap(){"abstain_unadmitted_syntax"}else{"syntax_candidate_requires_independent_verification"};assert_eq!(r.status,status,"{id}");
   if id=="R4-18-multiple-proofs-one-tree"{assert!(r.candidates[0].proof_instances.len()>3,"multiple independent proof leaves collapsed");}
  }
  tested+=1;
 }
 assert_eq!(tested,21);
}

#[test]
fn actual_checker_matches_authored_completeness_and_rejects_tampering(){
 use super::a9r_verify::verify_finite;
 let doc=fixtures();let rows=doc["cases"].as_array().unwrap();let mut checked=0;
 for c in rows {
  let id=s(c,"id");let (mut cat,lat,_)=input(c);let text=s(c,"raw");let mut limits=ComposeLimits::default();
  match c["special"].as_str(){Some("candidate_budget_below_required_exhaustion")=>limits.max_states=1,Some("candidate_cap_one_for_two_distinct_complete_trees")=>limits.max_candidates=1,_=>{}}
  let claim=compose_finite(&cat,&lat,text,&limits).unwrap_or_else(|e|panic!("{id} {e}"));
  if c["special"]=="mutate_body_after_digest" {
   cat.entries.values_mut().next().unwrap().body.order_pairs[0].adjacent^=true;
   assert!(verify_finite(&cat,&lat,text,&claim).is_err(),"{id} changed body accepted under stale sealed ID");
  } else if id=="R4-15-uncovered-raw-span" {
   assert!(verify_finite(&cat,&lat,text,&claim).is_err(),"{id} invalid base partition accepted");
  } else {
   let v=verify_finite(&cat,&lat,text,&claim).unwrap_or_else(|e|panic!("{id} independent checker refused authored exact claim: {e}"));
   if c["special"].is_string(){assert_eq!(v["status"],"verified_parser_refusal_no_uniqueness","{id}");assert_eq!(v["uniqueness_verified_within_bounded_catalogue"],false,"{id}");}
   else{assert_eq!(v["status"],"verified_complete_candidate_set","{id}");assert_eq!(v["verified_candidate_count"],claim.candidates.len(),"{id}");assert_eq!(v["uniqueness_verified_within_bounded_catalogue"],claim.status=="syntax_candidate_requires_independent_verification","{id}");}
   assert_eq!(v["human_parse_attested"],false,"{id}");assert_eq!(v["human_semantics_acquired"],false,"{id}");assert_eq!(v["world_commitment"],false,"{id}");
   if id=="R4-04-two-complete-trees"{
    let mut omitted=claim.clone();omitted.candidates.pop();omitted.status="syntax_candidate_requires_independent_verification".into();assert!(verify_finite(&cat,&lat,text,&omitted).is_err(),"{id} omitted rival falsely verified unique");
   }
   if id=="R4-01-overlap-complete"{
    let mut missing=claim.clone();missing.candidates[0].proof_instances.pop();assert!(verify_finite(&cat,&lat,text,&missing).is_err(),"{id} missing proof leaf accepted");
    let mut incomplete=claim.clone();incomplete.complete_search=false;assert!(verify_finite(&cat,&lat,text,&incomplete).is_err(),"{id} incomplete positive accepted");
   }
  }
  checked+=1;
 }
 assert_eq!(checked,22);
}
