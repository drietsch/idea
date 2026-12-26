//! Independent direct original typed AST evaluation, not ground engine reuse.
use super::a12_finite_ir as ir;
use ir::{Atom,Checked,Formula,Term,R};
use serde_json::{json,Value};
use std::collections::BTreeSet;
type Env=Vec<(u32,String)>;
fn key(rel:&str,args:&[Term],e:&Env)->R<Atom>{
 let mut out=Vec::new();for t in args{match t{
 Term::Var{binder}=>out.push(e.iter().rev().find(|(b,_)|b==binder).map(|(_,x)|x.clone()).ok_or("reference binder absent")?),
 Term::Const{id,..}=>out.push(id.clone())}}
 Ok(Atom{relation:rel.into(),args:out})
}
struct Scan{nodes:usize,atoms:BTreeSet<Atom>}
impl Scan{
 fn visit(&mut self,f:&Formula,c:&Checked,e:&mut Env)->R<()>{
  self.nodes+=1;ir::need(self.nodes<=ir::MAX_WORK,"reference work cap")?;
  match f{
   Formula::Atom{relation,args}=>{self.atoms.insert(key(relation,args,e)?);}
   Formula::Not{body}=>self.visit(body,c,e)?,
   Formula::All{binder,sort,body}|Formula::Exists{binder,sort,body}=>{for member in c.domain(sort)?{e.push((*binder,member.clone()));self.visit(body,c,e)?;e.pop();}}
   Formula::And{items}|Formula::Or{items}=>for item in items{self.visit(item,c,e)?;},
   Formula::Implies{left,right}|Formula::Iff{left,right}|Formula::Xor{left,right}=>{self.visit(left,c,e)?;self.visit(right,c,e)?;}
  }Ok(())
 }
}
fn direct(f:&Formula,c:&Checked,u:&[Atom],mask:usize,e:&mut Env)->R<bool>{
 match f{
  Formula::Atom{relation,args}=>{let k=key(relation,args,e)?;if let Some(v)=c.facts.get(&k){return Ok(*v)}
   let i=u.binary_search(&k).map_err(|_|"reference unknown atom absent")?;Ok(mask&(1usize<<i)!=0)}
  Formula::Not{body}=>Ok(!direct(body,c,u,mask,e)?),
  Formula::And{items}|Formula::Or{items}=>{let mut a=Vec::new();for x in items{a.push(direct(x,c,u,mask,e)?);}
   Ok(if matches!(f,Formula::And{..}){a.iter().all(|v|*v)}else{a.iter().any(|v|*v)})}
  Formula::Implies{left,right}|Formula::Iff{left,right}|Formula::Xor{left,right}=>{
   let a=direct(left,c,u,mask,e)?;let b=direct(right,c,u,mask,e)?;
   Ok(match f{Formula::Implies{..}=>!a||b,Formula::Iff{..}=>a==b,_=>a!=b})}
  Formula::All{binder,sort,body}|Formula::Exists{binder,sort,body}=>{
   let mut a=Vec::new();for x in c.domain(sort)?{e.push((*binder,x.clone()));a.push(direct(body,c,u,mask,e)?);e.pop();}
   Ok(if matches!(f,Formula::All{..}){a.iter().all(|v|*v)}else{a.iter().any(|v|*v)})}
 }
}
fn expected(v:&Value,generation:&str)->R<Value>{
 let c=ir::parse(v)?;if let Some(r)=ir::initial(&c){return ir::receipt(v,generation,r,None,None)}
 let refusal=||ir::receipt(v,generation,"abstain_resource_limit",None,None);let mut s=Scan{nodes:0,atoms:BTreeSet::new()};
 match s.visit(&c.formula,&c,&mut Vec::new()){Ok(())=>{},Err(e)if e=="reference work cap"=>return refusal(),Err(e)=>return Err(e)}
 let u=s.atoms.iter().filter(|x|!c.facts.contains_key(*x)).cloned().collect::<Vec<_>>();
 if u.len()>ir::MAX_UNKNOWN{return refusal()}
 let count=1usize<<u.len();if count>ir::MAX_COMPLETIONS||s.nodes.checked_mul(count).is_none_or(|n|n>ir::MAX_WORK){return refusal()}
 let mut values=Vec::with_capacity(count);for mask in 0..count{values.push(direct(&c.formula,&c,&u,mask,&mut Vec::new())?);}
 let(status,answer,proof)=ir::proof(&u,s.atoms.len()-u.len(),s.nodes,&values)?;ir::receipt(v,generation,status,answer,Some(proof))
}
pub(super) fn verify(v:&Value,generation:&str,provided:&Value)->R<Value>{
 ir::need(serde_json::to_vec(provided).map_err(|_|"invalid receipt JSON")?.len()<=ir::MAX_RECEIPT,"verification byte cap")?;
 let r=expected(v,generation)?;ir::need(&r==provided,"independent original AST receipt mismatch")?;
 Ok(json!({"schema":"idea-a12-finite-verified-v1","status":"verified_exact_current_conditional_receipt","proposal_status":r["status"],"answer":r["answer"],"generation_sha256":generation,"receipt_sha256":r["receipt_sha256"],"world_commitment":false,"writes":0,"verification":"independent_original_typed_ast_completion_replay"}))
}
