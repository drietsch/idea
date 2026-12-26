//! Native status-only authored guard reducer. NO public loader/API, NO
//! private R3 imported. Full Unicode matcher/source pin equivalence remains
//! separate mandatory gate before actual private projection import.
#![allow(dead_code)]
use super::a12_finite_ir::{digest,need,R};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::BTreeSet;
#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
enum R3Status{ConfirmedReusable,BlockedApplicableCounterevidence,Conflict,InsufficientSupport}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct RawRow{rule_id:String,binding_id:String,alternative_id:String,status:R3Status,document_local_formula:Value}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Projection{scope:String,source_inventory_sha256:String,complete:bool,rows:Vec<RawRow>}
fn reduce(p:&Projection,expected_projection:&str,expected_inventory:&str)->R<Value>{
 need(p.scope=="authored_fixture_guard_contract_only","guard fixture scope required")?;
 need(p.source_inventory_sha256==expected_inventory&&digest(p)?==expected_projection,"guard inventory commitment mismatch")?;
 if !p.complete||p.rows.len()>4096{return Ok(json!({"status":"refused_incomplete","formula":null,"world_commitment":false,"writes":0}))}
 let mut keys=BTreeSet::new();let mut outputs=BTreeSet::new();let mut veto=false;
 for r in &p.rows{
  need(keys.insert((&r.rule_id,&r.binding_id,&r.alternative_id)),"duplicate raw guard identity")?;
  if r.status!=R3Status::ConfirmedReusable{veto=true;}else{outputs.insert(serde_json::to_string(&r.document_local_formula).map_err(|_|"invalid guard AST")?);}
 }
 let status=if veto{"unresolved_relevant_rule"}else if outputs.is_empty(){"unsupported"}else if outputs.len()>1{"ambiguous"}else{"conditional_literal_formula"};
 let value=if status=="conditional_literal_formula"{p.rows.first().map(|r|r.document_local_formula.clone())}else{None};
 Ok(json!({"status":status,"formula":value,"complete":true,"raw_row_count":p.rows.len(),"world_commitment":false,"writes":0,"private_r3_imported":false,"semantic_grounding_established":false}))
}
#[cfg(test)]mod tests{
 use super::*;
 fn row(n:&str,status:R3Status,f:&str)->RawRow{RawRow{rule_id:n.into(),binding_id:"authored".into(),alternative_id:"a".into(),status,document_local_formula:json!(f)}}
 fn p(rows:Vec<RawRow>)->Projection{Projection{scope:"authored_fixture_guard_contract_only".into(),source_inventory_sha256:"fixture".into(),complete:true,rows}}
 fn run(p:&Projection)->Value{reduce(p,&digest(p).unwrap(),"fixture").unwrap()}
 #[test]fn final_blocker_prevents_proposal(){
  let x=p(vec![row("a",R3Status::ConfirmedReusable,"one"),row("b",R3Status::BlockedApplicableCounterevidence,"one")]);assert_eq!(run(&x)["status"],"unresolved_relevant_rule");assert!(run(&x)["formula"].is_null());
 }
 #[test]fn conflicting_alternative_and_incomplete(){
  let x=p(vec![row("a",R3Status::ConfirmedReusable,"one"),row("b",R3Status::ConfirmedReusable,"two")]);assert_eq!(run(&x)["status"],"ambiguous");let mut z=x;z.complete=false;assert_eq!(run(&z)["status"],"refused_incomplete");
 }
 #[test]fn only_exact_confirmed_consensus(){
  let x=p(vec![row("a",R3Status::ConfirmedReusable,"one"),row("b",R3Status::ConfirmedReusable,"one")]);assert_eq!(run(&x)["status"],"conditional_literal_formula");assert_eq!(run(&x)["formula"],"one");assert_eq!(run(&x)["world_commitment"],false);assert!(reduce(&x,"wrong","fixture").is_err());
 }
}
