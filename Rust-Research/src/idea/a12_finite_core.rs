//! Ground typed finite formulas, preserve identical unknown atom variables.
use super::a12_finite_ir as ir;
use ir::{Atom,Formula,R,Checked};
use serde_json::Value;
use std::collections::{BTreeMap,BTreeSet};
enum G{Atom(Atom),Not(Box<G>),And(Vec<G>),Or(Vec<G>),Implies(Box<G>,Box<G>),Iff(Box<G>,Box<G>),Xor(Box<G>,Box<G>)}
struct Ground{nodes:usize,atoms:BTreeSet<Atom>}
impl Ground{
 fn build(&mut self,c:&Checked,f:&Formula,e:&mut BTreeMap<u32,String>)->R<G>{
  self.nodes+=1;ir::need(self.nodes<=ir::MAX_WORK,"ground work cap")?;
  Ok(match f{
   Formula::Atom{relation,args}=>{let a=ir::atom(relation,args,e)?;self.atoms.insert(a.clone());G::Atom(a)},
   Formula::Not{body}=>G::Not(Box::new(self.build(c,body,e)?)),
   Formula::And{items}=>G::And(items.iter().map(|x|self.build(c,x,e)).collect::<R<Vec<_>>>()?),
   Formula::Or{items}=>G::Or(items.iter().map(|x|self.build(c,x,e)).collect::<R<Vec<_>>>()?),
   Formula::Implies{left,right}=>G::Implies(Box::new(self.build(c,left,e)?),Box::new(self.build(c,right,e)?)),
   Formula::Iff{left,right}=>G::Iff(Box::new(self.build(c,left,e)?),Box::new(self.build(c,right,e)?)),
   Formula::Xor{left,right}=>G::Xor(Box::new(self.build(c,left,e)?),Box::new(self.build(c,right,e)?)),
   Formula::All{binder,sort,body}|Formula::Exists{binder,sort,body}=>{
    let mut items=Vec::new();for x in c.domain(sort)?{e.insert(*binder,x.clone());items.push(self.build(c,body,e)?);e.remove(binder);}
    if matches!(f,Formula::All{..}){G::And(items)}else{G::Or(items)}
   }
  })
 }
}
fn eval(g:&G,c:&Checked,u:&BTreeMap<Atom,usize>,mask:usize)->R<bool>{
 Ok(match g{
  G::Atom(a)=>match c.facts.get(a){Some(v)=>*v,None=>((mask>>*u.get(a).ok_or("unknown atom inventory")?)&1)!=0},
  G::Not(x)=>!eval(x,c,u,mask)?,
  G::And(xs)=>{let mut b=true;for x in xs{b&=eval(x,c,u,mask)?;}b},
  G::Or(xs)=>{let mut b=false;for x in xs{b|=eval(x,c,u,mask)?;}b},
  G::Implies(a,b)=>{let av=eval(a,c,u,mask)?;let bv=eval(b,c,u,mask)?;!av||bv},
  G::Iff(a,b)=>eval(a,c,u,mask)?==eval(b,c,u,mask)?,
  G::Xor(a,b)=>eval(a,c,u,mask)?!=eval(b,c,u,mask)?,
 })
}
pub(super) fn evaluate(v:&Value,generation:&str)->R<Value>{
 let c=ir::parse(v)?;if let Some(r)=ir::initial(&c){return ir::receipt(v,generation,r,None,None)}
 let refusal=||ir::receipt(v,generation,"abstain_resource_limit",None,None);
 let mut ground=Ground{nodes:0,atoms:BTreeSet::new()};
 let formula=match ground.build(&c,&c.formula,&mut BTreeMap::new()){
  Ok(g)=>g,Err(e)if e=="ground work cap"=>return refusal(),Err(e)=>return Err(e)
 };
 let unknown:Vec<_>=ground.atoms.iter().filter(|a|!c.facts.contains_key(*a)).cloned().collect();
 if unknown.len()>ir::MAX_UNKNOWN{return refusal()}
 let n=1usize<<unknown.len();
 if n>ir::MAX_COMPLETIONS||ground.nodes.checked_mul(n).is_none_or(|x|x>ir::MAX_WORK){return refusal()}
 let index=unknown.iter().cloned().enumerate().map(|(i,a)|(a,i)).collect::<BTreeMap<_,_>>();
 let mut results=Vec::with_capacity(n);for mask in 0..n{results.push(eval(&formula,&c,&index,mask)?);}
 let(s,a,p)=ir::proof(&unknown,ground.atoms.len()-unknown.len(),ground.nodes,&results)?;ir::receipt(v,generation,s,a,Some(p))
}
