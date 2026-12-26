//! Corpus-free independently frozen Python exhaustive finite-tree oracle.
//! This module is test-only; no caller can inject these catalogues at runtime.
#![cfg(test)]
use super::{a9r_catalog::FragmentCatalog,a9r_lattice::A9rLattice,a9s_lattice::{a9s_partition,A9sLattice},a9t_star::StarCatalog,a9t_wrapper::WrapperCatalog};
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const FIXTURE:&str=include_str!("../../../Idea-app/a9u-constraint-audit/AUTHORED-FIXTURES.json");
const SHA:&str="93e1ff469dbfd7473bc124cf538f4595923783917e55b6288398c670536b49eb";
fn fixtures()->Vec<Value>{
 assert_eq!(format!("{:x}",Sha256::digest(FIXTURE.as_bytes())),SHA,"frozen authored oracle fixture changed");
 let v:Value=serde_json::from_str(FIXTURE).unwrap();
 assert_eq!(v["schema"],"idea-a9u-constraint-oracle-v1");
 v["cases"].as_array().unwrap().clone()
}
fn sorted(mut xs:Vec<Value>)->Vec<Value>{xs.sort_by_key(|x|serde_json::to_string(x).unwrap());xs}
fn setup(v:&Value)->(FragmentCatalog,WrapperCatalog,StarCatalog,A9sLattice,&str){
 let src:A9rLattice=serde_json::from_value(v["source"].clone()).unwrap();
 let text=v["text"].as_str().unwrap();
 let replay=json!({"status":"verified_exact_lexical_lattice_receipt","receipt_id":src.receipt_id,"text_sha256":src.text_sha256,"source_artifact_sha256":src.source_artifact_sha256,"exact_source_replay_verified":true,"complete_lattice":true,"world_commitment":false,"human_semantics_acquired":false});
 let l=a9s_partition(text,src,replay).unwrap();
 (serde_json::from_value(v["base_catalog"].clone()).unwrap(),serde_json::from_value(v["wrapper"].clone()).unwrap(),serde_json::from_value(v["star_catalog"].clone()).unwrap(),l,text)
}
fn normalize(claim:&impl Serialize)->Value{
 let v=serde_json::to_value(claim).unwrap();
 let mut paths=BTreeMap::new();let mut path_inventory=vec![];
 for p in v["path_inventory"].as_array().unwrap(){
  let options=p["choices"].as_array().unwrap();
  let ids=options.iter().map(|x|x["variant_id"].clone()).collect::<Vec<_>>();
  let own=options.iter().map(|x|x["ownership"].clone()).collect::<Vec<_>>();
  let classes=p["components"].as_array().unwrap().iter().map(|c|sorted(c.as_array().unwrap().iter().map(|r|r["class_id"].clone()).collect())).collect::<Vec<_>>();
  assert!(paths.insert(p["path_id"].as_str().unwrap().to_owned(),ids.clone()).is_none());
  path_inventory.push(json!({"variant_ids":ids,"ownership":own,"component_classes":classes}));
 }
 let mut candidates=vec![];
 for c in v["candidates"].as_array().unwrap(){
  let t=&c["tree"];let ids=paths.get(t["path_id"].as_str().unwrap()).expect("candidate path absent from inventory");
  candidates.push(json!({"variant_ids":ids,"span_indices":t["span_indices"],"class_ids":t["class_ids"],"root":t["root"],"edges":t["edges"],"instances":sorted(c["instances"].as_array().unwrap().clone()),"proof_instances":sorted(c["proof_instances"].as_array().unwrap().clone()),"reusable_cover":c["reusable_cover"],"lexical_admitted":c["lexical_admitted"],"protected":c["protected"],"class_evidence":c["class_evidence"]}));
 }
 json!({"status":v["status"],"path_inventory":sorted(path_inventory),"candidates":sorted(candidates),"complete_search":v["complete_search"]})
}
fn expected(v:&Value)->Value{
 let e=&v["expected"];json!({"status":e["status"],"path_inventory":e["path_inventory"],"candidates":e["candidates"],"complete_search":true})
}
#[test]
fn authored_all_class_parent_assignments_match_both_composers_and_checkers(){
 let all=fixtures();assert_eq!(all.len(),19);
 let mut assignments=0;let mut trees=0;let mut candidates=0;let mut audited_events=0;let inv=prune_inventory();
 for v in all{
  let name=v["name"].as_str().unwrap();
  let (base,w,stars,l,text)=setup(&v);let e=expected(&v);
  let t=super::a9t_compose::compose_finite(&base,&l,text,&w,&stars,&super::a9t_compose::ComposeLimits::default()).unwrap_or_else(|x|panic!("{name} unchanged A9t: {x}"));
  let u=super::a9u_compose::compose_finite(&base,&l,text,&w,&stars,&super::a9u_compose::ComposeLimits::default()).unwrap_or_else(|x|panic!("{name} A9u: {x}"));
  assert_eq!(normalize(&t),e,"{name}: exact unchanged A9t candidate/proof/path differs from Python oracle");
  assert_eq!(normalize(&u),e,"{name}: exact A9u candidate/proof/path differs from Python oracle");
  audited_events+=audit_pruning(&u,&v,inv.get(name).expect("pre-frozen inventory missing"));
  let ct=super::a9t_verify::verify_finite(&base,&l.source_lattice,&l,text,&w,&stars,&t).unwrap_or_else(|x|panic!("{name} A9t checker: {x}"));
  let cu=super::a9u_verify::verify_finite(&base,&l.source_lattice,&l,text,&w,&stars,&u).unwrap_or_else(|x|panic!("{name} A9u checker: {x}"));
  for (label,c) in [("A9t",ct),("A9u",cu)]{
   assert_eq!(c["complete_independent_enumeration"],true,"{name} {label}: independent search incomplete");
   assert_eq!(c["candidate_soundness_and_completeness_verified"],true,"{name} {label}: independent tree proof incomplete");
   assert_eq!(c["verified_candidate_count"],e["candidates"].as_array().unwrap().len(),"{name} {label}: candidate count");
   assert_eq!(c["human_semantics_acquired"],false);
  }
  assignments+=v["expected"]["checked_assignments"].as_u64().unwrap();
  trees+=v["expected"]["wellformed_trees"].as_u64().unwrap();
  candidates+=e["candidates"].as_array().unwrap().len();
 }
 assert_eq!((assignments,trees,candidates),(1072,299,14));
 assert!(audited_events>0,"authored propagation audit did not exercise a proof event");
 println!("A9U_AUTHORED_ORACLE cases=19 assignments={assignments} wellformed_trees={trees} complete_candidates={candidates} independently_audited_prune_events={audited_events}");
}
#[test]
fn authored_fixed_proof_ref_limit_refuses_without_partial_candidate(){
 let v=fixtures().into_iter().find(|x|x["name"]=="duplicate_open_ports_three_children").unwrap();
 let (base,w,stars,l,text)=setup(&v);
 let t=super::a9t_compose::compose_finite(&base,&l,text,&w,&stars,&super::a9t_compose::ComposeLimits{max_proof_edges:1,..Default::default()}).unwrap();
 let u=super::a9u_compose::compose_finite(&base,&l,text,&w,&stars,&super::a9u_compose::ComposeLimits{max_proof_edges:1,..Default::default()}).unwrap();
 for result in [serde_json::to_value(t).unwrap(),serde_json::to_value(u).unwrap()]{
  assert_eq!(result["status"],"abstain_resource_limit");assert_eq!(result["complete_search"],false);
  assert_eq!(result["candidates"],json!([]));assert_eq!(result["path_inventory"],json!([]));
 }
}

const PRUNE:&str=include_str!("../../../Idea-app/a9u-constraint-audit/AUTHORED-PRUNE-INVENTORY.json");
fn prune_inventory()->BTreeMap<String,Value>{
 assert_eq!(format!("{:x}",Sha256::digest(PRUNE.as_bytes())),"2ce47366098d867a91e6dd185f6e5b0aa7a0605f1e9b48eb86cde3a0a97fb837");
 let doc:Value=serde_json::from_str(PRUNE).unwrap();assert_eq!(doc["source_fixture_sha256"],SHA);
 assert_eq!(doc["cases"].as_array().unwrap().iter().map(|x|x["paths"].as_array().unwrap().len()).sum::<usize>(),21);
 doc["cases"].as_array().unwrap().iter().map(|c|(c["name"].as_str().unwrap().to_owned(),c.clone())).collect()
}
// Independent representations of the documented serialization, not imported
// from the composer or verifier. The expected candidate set and placement
// inventory come from the frozen exhaustive Python oracle.
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum AParent{Root,Edge{head:usize,relation:String}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct AValue{class_id:String,parent:AParent}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct AInstance{fragment_id:String,mapping:Vec<usize>,class_ids:Vec<String>}
#[derive(Clone,Debug,PartialEq,Eq)]
struct AState{domains:Vec<BTreeSet<AValue>>,active:BTreeSet<usize>}
fn ser_sha<T:Serialize>(v:&T)->String{format!("{:x}",Sha256::digest(serde_json::to_vec(v).unwrap()))}
fn state_id(path:&str,s:&AState)->String{ser_sha(&(path,&s.domains,&s.active))}
fn register(states:&mut BTreeMap<String,AState>,id:String,s:AState){
 if let Some(old)=states.insert(id,s.clone()){assert_eq!(old,s,"state hash collision or inconsistent replay");}
}
#[derive(Clone)]
struct OracleSolution{values:Vec<AValue>,instances:BTreeSet<usize>}
fn as_solution(c:&Value,inventory:&[AInstance])->OracleSolution{
 let n=c["class_ids"].as_array().unwrap().len();let mut parents=vec![None;n];
 parents[c["root"].as_u64().unwrap() as usize]=Some(AParent::Root);
 for e in c["edges"].as_array().unwrap(){parents[e["child"].as_u64().unwrap()as usize]=Some(AParent::Edge{head:e["head"].as_u64().unwrap()as usize,relation:e["relation"].as_str().unwrap().into()});}
 let values=parents.into_iter().zip(c["class_ids"].as_array().unwrap()).map(|(p,cl)|AValue{class_id:cl.as_str().unwrap().into(),parent:p.expect("oracle tree incomplete")}).collect();
 let instances=c["instances"].as_array().unwrap().iter().map(|i|{
  let x:AInstance=serde_json::from_value(i.clone()).unwrap();
  inventory.iter().position(|y|y==&x).expect("oracle complete placement missing from original exact placement inventory")
 }).collect();
 OracleSolution{values,instances}
}
fn extends<'a>(s:&AState,sols:&'a[OracleSolution])->Vec<&'a OracleSolution>{
 let mut out=vec![];
 for c in sols{
  if s.domains.iter().zip(&c.values).all(|(d,x)|d.contains(x)){
   assert!(c.instances.is_subset(&s.active),"prior pruning deleted a full compatible oracle placement of a surviving tree");
   out.push(c);
  }
 }
 out
}
fn audit_pruning(result:&impl Serialize,case:&Value,inv_case:&Value)->usize{
 let v=serde_json::to_value(result).unwrap();assert_eq!(v["complete_search"],true);
 let name=case["name"].as_str().unwrap();
 let mut path_ids=BTreeMap::new();let mut solutions=BTreeMap::new();let mut inventories=BTreeMap::new();
 for p in v["path_inventory"].as_array().unwrap(){
  let path=p["path_id"].as_str().unwrap().to_owned();
  let ids=json!(p["choices"].as_array().unwrap().iter().map(|x|x["variant_id"].clone()).collect::<Vec<_>>());
  let x=inv_case["paths"].as_array().unwrap().iter().find(|x|x["variant_ids"]==ids).expect("independent path inventory missing");
  let ints:Vec<AInstance>=serde_json::from_value(x["inventory"].clone()).unwrap();
  assert!(ints.windows(2).all(|p|p[0]<p[1]),"independent exact placement inventory order");
  let sols=case["expected"]["candidates"].as_array().unwrap().iter().filter(|c|c["variant_ids"]==ids).map(|c|as_solution(c,&ints)).collect::<Vec<_>>();
  solutions.insert(path.clone(),sols);inventories.insert(path.clone(),ints);
  assert!(path_ids.insert(path,x.clone()).is_none());
 }
 let mut states=BTreeMap::new();let mut problems=BTreeSet::new();
 for p in v["path_problems"].as_array().unwrap(){
  let path=p["path_id"].as_str().unwrap();
  assert!(problems.insert(path.to_owned()),"{name}: duplicate path problem");
  let inv=&path_ids[path];let ints=&inventories[path];
  assert_eq!(p["original_placement_inventory_sha256"],ser_sha(ints),"{name}: producer initial placement inventory differs from exhaustive independent inventory");
  let s=AState{domains:serde_json::from_value(inv["initial_domains"].clone()).unwrap(),active:(0..ints.len()).collect()};
  let id=state_id(path,&s);assert_eq!(p["initial_state_id"],id,"{name}: exact initial joint parent/class domains differ from exhaustive inventory");
  extends(&s,&solutions[path]);register(&mut states,id,s);
 }
 assert_eq!(problems,path_ids.keys().cloned().collect(),"{name}: missing authored component-path problem");
 let events=v["propagation_proofs"].as_array().unwrap();let mut removed_placements=0;let mut removed_values=0;let mut rejected=0;let mut branches=0;
 for p in events{
  let path=p["path_id"].as_str().unwrap();
  assert!(problems.contains(path),"{name}: proof path absent");
  let before=p["before_state_id"].as_str().unwrap();let mut s=states.get(before).expect("prune proof before-state not independently reconstructed").clone();
  assert_eq!(state_id(path,&s),before,"{name}: proof prior state has wrong path binding");
  let valid=extends(&s,&solutions[path]);let a=&p["action"];
  match a["kind"].as_str().unwrap(){
   "branch"=>{
    let i=a["position"].as_u64().unwrap()as usize;let x:AValue=serde_json::from_value(a["value"].clone()).unwrap();
    assert!(s.domains[i].contains(&x)&&s.domains[i].len()>1,"{name}: invalid branch from exact current domain");
    s.domains[i]=BTreeSet::from([x]);branches+=1;
   },
   "remove_placements"=>{
    for item in a["items"].as_array().unwrap(){
     let i=item["placement"].as_u64().unwrap()as usize;assert!(s.active.remove(&i),"{name}: removal of nonactive placement");
     for c in &valid{assert!(!c.instances.contains(&i),"{name}: prune removed compatible placement {i} from oracle tree");}
     removed_placements+=1;
    }
   },
   "remove_values"=>{
    for item in a["items"].as_array().unwrap(){
     let i=item["position"].as_u64().unwrap()as usize;let x:AValue=serde_json::from_value(item["value"].clone()).unwrap();
     assert!(s.domains[i].remove(&x),"{name}: removal of absent domain value");
     for c in &valid{assert_ne!(c.values[i],x,"{name}: prune removed value from oracle tree");}
     removed_values+=1;
    }
   },
   "reject"=>{assert!(valid.is_empty(),"{name}: prune rejected viable oracle branch");rejected+=1;},
   other=>panic!("{name}: unsupported proof action {other}"),
  }
  extends(&s,&solutions[path]);let after=state_id(path,&s);
  assert_eq!(p["after_state_id"],after,"{name}: proof after-state digest differs from independent replay");
  register(&mut states,after,s);
 }
 let counts=&v["propagation_counts"];
 assert_eq!(counts["proof_events"],events.len());
 assert_eq!(counts["placement_removals"],removed_placements);
 assert_eq!(counts["value_removals"],removed_values);
 assert_eq!(counts["branches"],branches);
 assert_eq!(counts["rejected_branches"],rejected);
 events.len()
}
