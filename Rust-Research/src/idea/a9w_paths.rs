//! A9w exact independently replayed physical paths. This adapter establishes
//! only a finite path inventory, not any syntax or semantic admission.
use super::{Res, a9u_compose::{ComposeLimits,PathAlternative,a9w_producer_paths},a9u_verify::a9w_independent_paths,a9s_lattice::A9sLattice,a9t_wrapper::WrapperCatalog};
use serde_json::Value;

#[derive(Debug)]
pub(super) struct PathInventory {
 pub(super) producer:Value,
 pub(super) independent:Value,
 pub(super) paths:Vec<PathAlternative>,
 /// Both enumerators completed and agree; false on either budget refusal.
 pub(super) complete:bool,
 /// No complete physical path or at least one path has unknown component
 /// evidence. Weak/virtual classes with known keys stay in the inventory.
 pub(super) unresolved:bool,
}

fn combine(mut producer:Value, mut independent:Value)->Res<PathInventory>{
 for key in ["source_sha256","lattice_receipt_id","source_lattice_receipt_id","wrapper_catalog_sha256","limits"]{
  if producer[key]!=independent[key]{return Err(format!("A9w incompatible path receipt binding: {key}").into())}
 }
 let complete=producer["complete"]==true&&independent["complete"]==true;
 let paths:Vec<PathAlternative>=if !complete{
  // Atomic refusal: even the other enumerator's completed path list is not
  // exposed as an authority. Preserve the refusal counters and denominator.
  for r in [&mut producer,&mut independent]{
   r["paths"]=serde_json::json!([]);
   r["paths_withheld_because_other_inventory_or_self_incomplete"]=serde_json::json!(true);
  }
  vec![]
 }else{
  if producer["paths"]!=independent["paths"]||producer["path_count"]!=independent["path_count"]{return Err("A9w producer/independent path inventories disagree".into())}
  serde_json::from_value(producer["paths"].clone())?
 };
 let unresolved=paths.is_empty()||paths.iter().any(|p|p.unresolved||p.components.is_empty()||p.components.iter().any(Vec::is_empty)||p.choices.iter().any(|c|c.unresolved_reason.is_some()));
 Ok(PathInventory{producer,independent,paths,complete,unresolved})
}

pub(super) fn enumerate_verified(text:&str,lattice:&A9sLattice,wrapper:&WrapperCatalog)->Res<PathInventory>{
 enumerate_with_limits(text,lattice,wrapper,&ComposeLimits::default())
}
pub(super) fn enumerate_with_limits(text:&str,lattice:&A9sLattice,wrapper:&WrapperCatalog,limits:&ComposeLimits)->Res<PathInventory>{
 let producer=a9w_producer_paths(text,lattice,wrapper,limits)?;
 let independent=a9w_independent_paths(text,lattice,wrapper,limits)?;
 combine(producer,independent)
}

#[cfg(test)]
mod tests{
 use super::*;
 use serde_json::json;
 fn receipt(paths:Value,complete:bool)->Value{
  json!({"source_sha256":"a","lattice_receipt_id":"b","source_lattice_receipt_id":"c","wrapper_catalog_sha256":"d","limits":{},"paths":paths,"path_count":paths.as_array().unwrap().len(),"complete":complete})
 }
 #[test]fn no_partial_inventory_on_either_resource_refusal(){
  let r=combine(receipt(json!([{"path_id":"would-have-been-exposed"}]),true),receipt(json!([]),false)).unwrap();
  assert!(!r.complete&&r.unresolved&&r.paths.is_empty());assert_eq!(r.producer["paths"],json!([]));assert_eq!(r.producer["path_count"],1);
 }
 #[test]fn independent_disagreement_and_binding_tamper_are_errors(){
  let p=receipt(json!([{"path_id":"x"}]),true);let mut i=p.clone();i["paths"][0]["path_id"]=json!("y");
  assert!(combine(p.clone(),i).is_err());
  let mut i=p.clone();i["source_sha256"]=json!("changed");assert!(combine(p,i).is_err());
 }
}
