//! Reconstructed source-only A12 R1: conditional finite typed authored
//! snapshots, not external A8 evidence or a general FOL proof.
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};
pub(super) type R<T>=Result<T,String>;
pub(super) const MAX_BYTES:usize=1024*1024;
pub(super) const MAX_RECEIPT:usize=2*1024*1024;
pub(super) const MAX_UNKNOWN:usize=12;
pub(super) const MAX_COMPLETIONS:usize=4096;
pub(super) const MAX_WORK:usize=250_000;
pub(super) fn need(x:bool,e:&str)->R<()>{if x{Ok(())}else{Err(e.into())}}
pub(super) fn digest(v:&impl Serialize)->R<String>{Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(v).map_err(|e|e.to_string())?)))}
fn id(s:&str)->bool{!s.is_empty()&&s.len()<=64&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'||b==b'-'||b==b'.')}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Domain{pub(super) members:Vec<String>,pub(super) complete:bool}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Argument{position:usize,sort:String,role:String}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Signature{id:String,arguments:Vec<Argument>}
#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(super) struct Atom{pub(super) relation:String,pub(super) args:Vec<String>}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Observation{atom:Atom,truth:bool,extent:String}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Snapshot{schema:String,scope_contract:String,world_id:String,extent_id:String,revision:u64,domains:BTreeMap<String,Domain>,signatures:Vec<Signature>,observations:Vec<Observation>}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub(super) enum Term{Var{binder:u32},Const{sort:String,id:String}}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(tag="op",rename_all="snake_case",deny_unknown_fields)]
pub(super) enum Formula{
 Atom{relation:String,args:Vec<Term>},Not{body:Box<Formula>},And{items:Vec<Formula>},Or{items:Vec<Formula>},
 Implies{left:Box<Formula>,right:Box<Formula>},Iff{left:Box<Formula>,right:Box<Formula>},Xor{left:Box<Formula>,right:Box<Formula>},
 All{binder:u32,sort:String,body:Box<Formula>},Exists{binder:u32,sort:String,body:Box<Formula>},
}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Request{schema:String,snapshot:Snapshot,formula:Formula}
pub(super) struct Checked{pub(super) formula:Formula,pub(super) facts:BTreeMap<Atom,bool>,domains:BTreeMap<String,Domain>,pub(super) conflict:bool,pub(super) incomplete:bool}
impl Checked{
 pub(super) fn domain(&self,sort:&str)->R<&[String]>{self.domains.get(sort).map(|d|d.members.as_slice()).ok_or_else(||"unknown sort".into())}
}
fn valid(f:&Formula,sigs:&BTreeMap<&str,&Signature>,s:&Snapshot,active:&mut BTreeMap<u32,String>,ever:&mut BTreeSet<u32>,nodes:&mut usize,depth:usize)->R<()>{
 *nodes+=1;need(*nodes<=512&&depth<=32,"formula size/depth cap")?;
 match f{
  Formula::Atom{relation,args}=>{
   let sig=sigs.get(relation.as_str()).ok_or("unknown signature")?;need(args.len()==sig.arguments.len(),"arity mismatch")?;
   for (arg,sp) in args.iter().zip(&sig.arguments){match arg{
    Term::Var{binder}=>need(active.get(binder)==Some(&sp.sort),"unbound or wrong-sort binder")?,
    Term::Const{sort,id:x}=>need(sort==&sp.sort&&s.domains[sort].members.contains(x),"undeclared or wrong-sort constant")?
   }}
  }
  Formula::Not{body}=>valid(body,sigs,s,active,ever,nodes,depth+1)?,
  Formula::And{items}|Formula::Or{items}=>{need(!items.is_empty()&&items.len()<=16,"connective item cap")?;for x in items{valid(x,sigs,s,active,ever,nodes,depth+1)?;}}
  Formula::Implies{left,right}|Formula::Iff{left,right}|Formula::Xor{left,right}=>{valid(left,sigs,s,active,ever,nodes,depth+1)?;valid(right,sigs,s,active,ever,nodes,depth+1)?;}
  Formula::All{binder,sort,body}|Formula::Exists{binder,sort,body}=>{
   need(s.domains.contains_key(sort)&&ever.insert(*binder),"unknown sort or duplicate binder")?;
   active.insert(*binder,sort.clone());valid(body,sigs,s,active,ever,nodes,depth+1)?;active.remove(binder);
  }
 }Ok(())
}
pub(super) fn parse(v:&Value)->R<Checked>{
 need(serde_json::to_vec(v).map_err(|_|"invalid request serialization")?.len()<=MAX_BYTES,"typed request byte cap")?;
 let mut r:Request=serde_json::from_value(v.clone()).map_err(|_|"invalid typed request schema")?;
 need(r.schema=="idea-a12-finite-request-v1","wrong request schema")?;
 let s=&mut r.snapshot;
 need(s.schema=="idea-a12-authored-typed-snapshot-v1"&&s.scope_contract=="caller_attested_authored_fixture_only","wrong snapshot contract")?;
 need(id(&s.world_id)&&id(&s.extent_id)&&!s.domains.is_empty()&&s.domains.len()<=4,"scope/domain census")?;
 let mut incomplete=false;
 for(sort,d)in &mut s.domains{
  need(id(sort)&&d.members.len()<=4&&d.members.iter().all(|x|id(x)),"domain member/cap")?;
  d.members.sort();need(d.members.windows(2).all(|p|p[0]!=p[1]),"duplicate domain identity")?;incomplete|=!d.complete;
 }
 need(!s.signatures.is_empty()&&s.signatures.len()<=16,"signature census")?;
 let mut sigs=BTreeMap::new();let mut possible=0usize;
 for sig in &s.signatures{
  need(id(&sig.id)&&!sig.arguments.is_empty()&&sig.arguments.len()<=4&&sigs.insert(sig.id.as_str(),sig).is_none(),"signature identity/arity")?;
  let mut roles=BTreeSet::new();let mut cells=1usize;
  for(i,a)in sig.arguments.iter().enumerate(){
   need(a.position==i&&id(&a.role)&&roles.insert(a.role.as_str())&&s.domains.contains_key(&a.sort),"ordered role/sort mismatch")?;
   cells=cells.checked_mul(s.domains[&a.sort].members.len()).ok_or("ground atom overflow")?;
  }possible=possible.checked_add(cells).ok_or("ground atom overflow")?;
 }
 need(possible<=4096&&s.observations.len()<=8192,"observation/atom census cap")?;
 let mut facts=BTreeMap::new();let mut seen=BTreeSet::new();let mut conflict=false;
 for o in &s.observations{
  let sig=sigs.get(o.atom.relation.as_str()).ok_or("observation signature unknown")?;
  need(o.atom.args.len()==sig.arguments.len(),"observation arity mismatch")?;
  for(a,sp)in o.atom.args.iter().zip(&sig.arguments){need(s.domains[&sp.sort].members.contains(a),"observation wrong sort/member")?;}
  need((o.truth&&o.extent=="witnessed_positive")||(!o.truth&&o.extent=="declared_complete_negative"),"observation polarity/extent mismatch")?;
  need(seen.insert((o.atom.clone(),o.truth)),"duplicate observation polarity")?;
  if facts.insert(o.atom.clone(),o.truth).is_some_and(|x|x!=o.truth){conflict=true;}
 }
 valid(&r.formula,&sigs,s,&mut BTreeMap::new(),&mut BTreeSet::new(),&mut 0,1)?;
 Ok(Checked{formula:r.formula,facts,domains:r.snapshot.domains,conflict,incomplete})
}
pub(super) fn atom(relation:&str,args:&[Term],env:&BTreeMap<u32,String>)->R<Atom>{
 let args=args.iter().map(|t|match t{Term::Var{binder}=>env.get(binder).cloned().ok_or_else(||"binder environment missing".into()),Term::Const{id,..}=>Ok(id.clone())}).collect::<R<Vec<_>>>()?;
 Ok(Atom{relation:relation.into(),args})
}
pub(super) fn initial(c:&Checked)->Option<&'static str>{if c.conflict{Some("abstain_conflicting_evidence")}else if c.incomplete{Some("abstain_incomplete_domain")}else{None}}
pub(super) fn receipt(request:&Value,generation:&str,status:&str,answer:Option<bool>,proof:Option<Value>)->R<Value>{
 let complete=proof.is_some();let mut r=json!({"schema":"idea-a12-authored-finite-receipt-v1","request_sha256":digest(request)?,"generation_sha256":generation,"scope_contract":"caller_attested_authored_fixture_only","status":status,"answer":answer,"complete":complete,"proof":proof,"world_commitment":false,"observations_persisted":false,"human_semantics_acquired":false,"formal_general_fol_proof":false,"writes":0});
 let h=digest(&r)?;r["receipt_sha256"]=json!(h);need(serde_json::to_vec(&r).map_err(|_|"receipt serialization")?.len()<=MAX_RECEIPT,"receipt byte cap")?;Ok(r)
}
pub(super) fn proof(unknown:&[Atom],known:usize,steps:usize,results:&[bool])->R<(&'static str,Option<bool>,Value)>{
 let yes=results.iter().filter(|v|**v).count();let no=results.len()-yes;
 let status=if no==0{"conditional_true"}else if yes==0{"conditional_false"}else{"abstain_unresolved_evidence"};
 let answer=if no==0{Some(true)}else if yes==0{Some(false)}else{None};
 let work=steps.checked_mul(results.len()).ok_or("work overflow")?;
 let p=json!({"ordered_unknown_atoms":unknown,"known_relevant_atoms":known,"ground_formula_nodes":steps,"completion_count":results.len(),"evaluation_work":work,"true_count":yes,"false_count":no,"results_sha256":digest(&results)?,"first_true_mask":results.iter().position(|v|*v),"first_false_mask":results.iter().position(|v|!*v),"unknown_mask_contract":"bit i is truth of ordered_unknown_atoms[i], enumerate numeric masks ascending"});
 Ok((status,answer,p))
}
