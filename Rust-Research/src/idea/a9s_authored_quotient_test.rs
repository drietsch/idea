//! cfg(test) native fixture adapter. No production Store or CLI source injection.
use super::a9r_catalog::{CatalogEntry,FragmentCatalog};
use super::a9r_lattice::A9rLattice;
use super::a9s_lattice::{a9s_partition,a9s_verify_partition,A9sLattice};
use super::a9s_compose::{compose_finite,ComposeLimits,ComposeResult};
use super::a9s_verify::verify_finite;
use serde::Serialize;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::BTreeMap;

fn raw(x:&str)->String{format!("{:x}",Sha256::digest(x.as_bytes()))}
fn canonical_hash(x:&impl Serialize)->String{let v=serde_json::to_value(x).unwrap();format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))}
fn sealed_id(x:&impl Serialize,field:&str,prefix:&str)->String{let mut v=serde_json::to_value(x).unwrap();v.as_object_mut().unwrap().remove(field);format!("{}{}",prefix,canonical_hash(&v))}
fn reseal(q:&mut A9sLattice){q.receipt_id=sealed_id(q,"receipt_id","a9s-lattice-");}
fn s<'a>(v:&'a Value,k:&str)->&'a str{v[k].as_str().unwrap()}
fn fixture()->Value{let bytes=include_str!("../../../Idea-app/a9s-composition-audit/FIXTURES.json");assert_eq!(raw(bytes),"d2154b8dd14a3f0d8cf58c5f9a72afeaae2f4aebd82ff9995075c9b91ce1fd67");serde_json::from_str(bytes).unwrap()}
fn replay(l:&A9rLattice)->Value{json!({"status":"verified_exact_lexical_lattice_receipt","receipt_id":l.receipt_id,"text_sha256":l.text_sha256,"source_artifact_sha256":l.source_artifact_sha256,"exact_source_replay_verified":true,"complete_lattice":true,"world_commitment":false,"human_semantics_acquired":false})}
fn input(c:&Value)->(FragmentCatalog,A9rLattice,A9sLattice){
 let mut entries=BTreeMap::new();for fragment in c["catalogue"].as_array().unwrap(){let f:CatalogEntry=serde_json::from_value(fragment.clone()).unwrap();assert!(entries.insert(canonical_hash(&f.body),f).is_none());}
 let cat=FragmentCatalog{catalog_sha256:canonical_hash(&entries),aggregate_sha256:raw("invented A9s fixture aggregate not source"),receipt_sha256:raw("invented A9s fixture receipt not source"),entries};
 let src:A9rLattice=serde_json::from_value(c["source_lattice"].clone()).unwrap();let q=a9s_partition(s(c,"raw"),src.clone(),replay(&src)).unwrap_or_else(|e|panic!("{} partition error {e}",s(c,"id")));(cat,src,q)
}
fn actual_trees(claim:&ComposeResult)->Vec<Value>{let mut a=claim.candidates.iter().map(|x|json!({"span_indices":x.tree.span_indices,"class_ids":x.tree.class_ids,"root":x.tree.root,"edges":x.tree.edges.iter().map(|e|json!([e.child,e.head,e.relation])).collect::<Vec<_>>(),"admitted":x.reusable_cover&&x.lexical_admitted})).collect::<Vec<_>>();a.sort_by_key(|x|serde_json::to_string(x).unwrap());a}

#[test]
fn actual_a9s_quotient_and_composition_match_independent_authored_oracles(){
 let doc=fixture();let cases=doc["cases"].as_array().unwrap();assert_eq!(cases.len(),20);let mut tested=0;
 for c in cases {
  let id=s(c,"id");let (cat,src,q)=input(c);let text=s(c,"raw");
  let expected=&c["expected_classes"];
  let actual=json!(q.tokens.iter().map(|t|&t.classes).collect::<Vec<_>>());assert_eq!(actual,*expected,"{id} exact class partition and provenance subset");
  assert_eq!(serde_json::to_value(&q.source_lattice).unwrap(),c["source_lattice"],"{id} full unmodified source lattice");
  let receipt=a9s_verify_partition(text,&q).unwrap_or_else(|e|panic!("{id} {e}"));assert_eq!(receipt["status"],"verified_exact_syntax_partition");assert_eq!(receipt["all_original_members_preserved"],true);assert_eq!(receipt["semantic_equivalence_claimed"],false);
  for (source_t,target_t) in src.tokens.iter().zip(&q.tokens){assert_eq!(target_t.wrappers.len(),source_t.wrappers.len(),"{id} lost wrapper");assert_eq!(target_t.morphology_receipt_sha256,canonical_hash(&source_t.morphology),"{id} lost morphology digest");}
  if c["expected_status"]=="tamper_rejected"{continue}
  let mut limits=ComposeLimits::default();match c["control"].as_str(){Some("max_candidates=1")=>limits.max_candidates=1,Some("max_states=1")=>limits.max_states=1,Some("max_proof_edges=10")=>limits.max_proof_edges=10,_=>{}}
  let r=compose_finite(&cat,&q,text,&limits).unwrap_or_else(|e|panic!("{id} compose failure {e}"));
  let expected_status=match s(c,"expected_status"){
   "unique_admitted"=>"syntax_candidate_requires_independent_verification","unique_unadmitted"=>"abstain_unadmitted_syntax","ambiguous"=>"abstain_ambiguous_syntax","no_tree"=>"abstain_no_complete_syntax",
   "weak_wrapper_block"=>"abstain_unresolved_weak_wrapper","reusable_wrapper_block"=>"abstain_unsupported_wrapper","resource_class_cap"|"resource_candidate_cap"|"resource_state_cap"|"resource_proof_cap"=>"abstain_resource_limit",other=>panic!("unknown authored expectation {other}")};
  assert_eq!(r.status,expected_status,"{id}");
  if expected_status=="abstain_resource_limit"{assert!(!r.complete_search,"{id}");assert!(r.candidates.is_empty(),"{id} truncated candidate leak");}
  else{
   assert!(r.complete_search,"{id}");let mut trees=c["expected_all_mathematical_trees"].as_array().unwrap().clone();trees.sort_by_key(|x|serde_json::to_string(x).unwrap());assert_eq!(actual_trees(&r),trees,"{id} exact complete tree set");
   for cand in &r.candidates{assert_eq!(cand.class_evidence.len(),cand.tree.span_indices.len(),"{id} evidence span coverage");for (j,e) in cand.class_evidence.iter().enumerate(){assert_eq!(e.span_index,cand.tree.span_indices[j]);assert_eq!(e.class_id,cand.tree.class_ids[j]);let class=q.tokens[e.span_index].classes.iter().find(|x|x.class_id==e.class_id).unwrap();assert_eq!(e.member_ids,class.member_ids,"{id} source provenance lost in complete tree");assert_eq!(e.admitted_member_ids,class.admitted_member_ids,"{id} admission distinctions lost");}}
  }
  let receipt=verify_finite(&cat,&src,&q,text,&r).unwrap_or_else(|e|panic!("{id} independent checker {e}"));assert_eq!(receipt["human_semantics_acquired"],false);assert_eq!(receipt["world_commitment"],false);
  if r.complete_search{assert_eq!(receipt["status"],"verified_complete_candidate_set","{id}");assert_eq!(receipt["verified_candidate_count"],r.candidates.len());assert_eq!(receipt["uniqueness_verified_within_bounded_catalogue"],expected_status=="syntax_candidate_requires_independent_verification");}
  else{assert_eq!(receipt["status"],"verified_parser_refusal_no_uniqueness","{id}");assert_eq!(receipt["uniqueness_verified_within_bounded_catalogue"],false);}
  tested+=1;
 }
 assert_eq!(tested,15);
}

#[test]
fn actual_a9s_tamper_even_with_resealed_outer_receipt_fails_closed(){
 let doc=fixture();let mut tested=0;
 for c in doc["cases"].as_array().unwrap().iter().filter(|x|x["expected_status"]=="tamper_rejected"){
  let id=s(c,"id");let (cat,src,mut q)=input(c);let text=s(c,"raw");let mut claim=compose_finite(&cat,&q,text,&ComposeLimits::default()).unwrap();
  match s(c,"control"){
   "drop_one_weak_member_and_reseal_class_lattice"=>{let cl=&mut q.tokens[1].classes[0];let i=cl.member_ids.iter().position(|m|!cl.admitted_member_ids.contains(m)).unwrap();cl.member_ids.remove(i);q.provenance_member_count-=1;}
   "promote_weak_member_to_admitted_and_reseal_class_lattice"=>{let cl=&mut q.tokens[1].classes[0];let m=cl.member_ids.iter().find(|m|!cl.admitted_member_ids.contains(m)).unwrap().clone();cl.admitted_member_ids.push(m);cl.admitted_member_ids.sort();q.admitted_member_count+=1;}
   "merge_two_distinct_feature_classes_and_reseal_class_lattice"=>{let t=&mut q.tokens[2];let removed=t.classes.pop().unwrap();let c=&mut t.classes[0];c.member_ids.extend(removed.member_ids);c.member_ids.sort();c.admitted_member_ids.extend(removed.admitted_member_ids);c.admitted_member_ids.sort();c.admitted=!c.admitted_member_ids.is_empty();q.syntax_class_count-=1;}
   "change_source_member_evidence_without_resealing_member_then_reseal_outer"=>{q.source_lattice.tokens[1].readings[0].evidence["invented_tamper"]=true.into();q.source_lattice.receipt_id=sealed_id(&q.source_lattice,"receipt_id","a9r-lattice-");q.source_lattice_receipt_id=q.source_lattice.receipt_id.clone();q.source_lattice_sha256=canonical_hash(&q.source_lattice);q.source_replay=replay(&q.source_lattice);}
   "remove_competing_complete_tree_and_claim_unique"=>{claim.candidates.pop();claim.status="syntax_candidate_requires_independent_verification".into();assert!(verify_finite(&cat,&src,&q,text,&claim).is_err(),"{id} false uniqueness accepted");tested+=1;continue}
   other=>panic!("unrecognized {other}")
  }
  reseal(&mut q);claim.lattice_receipt_id=q.receipt_id.clone();
  assert!(a9s_verify_partition(text,&q).is_err(),"{id} tampered partition accepted");assert!(compose_finite(&cat,&q,text,&ComposeLimits::default()).is_err(),"{id} tampered partition composed");assert!(verify_finite(&cat,&src,&q,text,&claim).is_err(),"{id} tampered partition independently verified");tested+=1;
 }
 assert_eq!(tested,5);
}
