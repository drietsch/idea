//! Sound (incomplete under resource bounds) equality-free first-order
//! resolution with Skolem functions, standardization apart and occurs-check.
use super::logic::{F,Term,nnf};
use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,Hash)]enum T{V(u32),C(String),S(u32,Vec<T>)}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,Hash)]struct L{p:String,a:Vec<T>,pos:bool}
type Clause=Vec<L>;type Sub=BTreeMap<u32,T>;
struct Build{next:u32,sk:u32}
fn term(x:&Term,env:&BTreeMap<String,T>)->Option<T>{Some(match x{Term::Var(x)=>env.get(x)?.clone(),Term::Const(x)=>T::C(x.clone())})}
impl Build{
 fn cnf(&mut self,f:&F,env:&mut BTreeMap<String,T>,us:&mut Vec<T>)->Option<Vec<Clause>>{
  Some(match f{
   F::A(p,a)=>vec![vec![L{p:p.clone(),a:a.iter().map(|x|term(x,env)).collect::<Option<Vec<_>>>()?,pos:true}]],
   F::Not(a)=>if let F::A(p,a)=a.as_ref(){vec![vec![L{p:p.clone(),a:a.iter().map(|x|term(x,env)).collect::<Option<Vec<_>>>()?,pos:false}]]}else{return None},
   F::And(a)=>{let mut cs=vec![];for x in a{cs.extend(self.cnf(x,env,us)?);if cs.len()>384{return None}}cs},
   F::Or(a)=>{let mut cs=vec![vec![]];for x in a{let d=self.cnf(x,env,us)?;let mut next=vec![];for c in &cs{for e in &d{let mut c=c.clone();c.extend(e.clone());if c.len()>18{return None}next.push(c);if next.len()>384{return None}}}cs=next;}cs},
   F::All(x,a)=>{self.next+=1;let t=T::V(self.next);let old=env.insert(x.clone(),t.clone());us.push(t);let r=self.cnf(a,env,us)?;us.pop();env.remove(x);if let Some(o)=old{env.insert(x.clone(),o);}r},
   F::Ex(x,a)=>{self.sk+=1;let t=T::S(self.sk,us.clone());let old=env.insert(x.clone(),t);let r=self.cnf(a,env,us)?;env.remove(x);if let Some(o)=old{env.insert(x.clone(),o);}r},
   _=>return None})
 }
}
fn apply(t:&T,s:&Sub)->T{match t{T::V(v)=>s.get(v).map(|t|apply(t,s)).unwrap_or(t.clone()),T::S(f,a)=>T::S(*f,a.iter().map(|t|apply(t,s)).collect()),_=>t.clone()}}
fn occurs(v:u32,t:&T)->bool{match t{T::V(x)=>*x==v,T::S(_,a)=>a.iter().any(|t|occurs(v,t)),_=>false}}
fn unify(a:&T,b:&T,s:&mut Sub)->bool{
 let a=apply(a,s);let b=apply(b,s);if a==b{return true}
 match(a,b){
  (T::V(v),t)|(t,T::V(v))=>if occurs(v,&t){false}else{s.insert(v,t);true},
  (T::S(a,at),T::S(b,bt)) if a==b&&at.len()==bt.len()=>at.iter().zip(&bt).all(|(a,b)|unify(a,b,s)),
  _=>false
 }
}
fn u_lit(a:&L,b:&L)->Option<Sub>{if a.p!=b.p||a.a.len()!=b.a.len(){return None}let mut s=Sub::new();if a.a.iter().zip(&b.a).all(|(a,b)|unify(a,b,&mut s)){Some(s)}else{None}}
fn mapped(c:&Clause,s:&Sub)->Clause{c.iter().map(|l|L{p:l.p.clone(),a:l.a.iter().map(|t|apply(t,s)).collect(),pos:l.pos}).collect()}
fn rename(t:&T,m:&mut BTreeMap<u32,u32>,next:&mut u32)->T{match t{T::V(v)=>T::V(*m.entry(*v).or_insert_with(||{*next+=1;*next})),T::S(f,a)=>T::S(*f,a.iter().map(|t|rename(t,m,next)).collect()),_=>t.clone()}}
fn fresh_clause(c:&Clause,start:u32)->Clause{let mut m=BTreeMap::new();let mut n=start;c.iter().map(|l|L{p:l.p.clone(),pos:l.pos,a:l.a.iter().map(|t|rename(t,&mut m,&mut n)).collect()}).collect()}
fn depth(t:&T)->usize{match t{T::S(_,a)=>1+a.iter().map(depth).max().unwrap_or(0),_=>0}}
fn canonical(mut c:Clause)->Option<Clause>{
 c.sort();c.dedup();if c.len()>14||c.iter().any(|l|l.a.iter().any(|t|depth(t)>4)){return None}
 if c.iter().any(|a|c.iter().any(|b|a.p==b.p&&a.a==b.a&&a.pos!=b.pos)){return None}
 let mut c=fresh_clause(&c,0);c.sort();c.dedup();Some(c)
}
fn factor(a:&Clause)->Vec<Clause>{
 let mut out=vec![];for i in 0..a.len(){for j in i+1..a.len(){if a[i].pos!=a[j].pos{continue}if let Some(s)=u_lit(&a[i],&a[j]){let mut c=a.clone();c.remove(j);if let Some(c)=canonical(mapped(&c,&s)){out.push(c)}}}}
 out
}
fn resolve(a:&Clause,b:&Clause,budget:&mut usize)->Vec<Clause>{
 let b=fresh_clause(b,1024);let mut out=vec![];for i in 0..a.len(){for j in 0..b.len(){
 if *budget==0{return out}*budget-=1;
 if a[i].pos==b[j].pos{continue}if let Some(s)=u_lit(&a[i],&b[j]){let c=a.iter().enumerate().filter(|(k,_)|*k!=i).map(|(_,x)|x.clone()).chain(b.iter().enumerate().filter(|(k,_)|*k!=j).map(|(_,x)|x.clone())).collect();if let Some(c)=canonical(mapped(&c,&s)){out.push(c)}}
 }}
 out
}
/// Returns a positive proof only on an empty clause. Resource exhaustion is
/// never converted to an unsatisfiability decision.
pub fn refute(fs:&[F])->bool{
 let mut build=Build{next:0,sk:0};let mut agenda=BTreeSet::<(usize,Clause)>::new();let mut seen=BTreeSet::new();
 for f in fs{let f=nnf(f,false);let Some(cs)=build.cnf(&f,&mut BTreeMap::new(),&mut vec![])else{return false};for c in cs{if let Some(c)=canonical(c){if c.is_empty(){return true}if seen.insert(c.clone()){agenda.insert((c.len(),c));}}}}
 let mut done:Vec<Clause>=vec![];let mut budget=60_000;
 while let Some((_,a))=agenda.pop_first(){
  if done.len()>650||seen.len()>2500||budget==0{return false}
  let mut new=factor(&a);new.extend(resolve(&a,&a,&mut budget));
  for b in &done{new.extend(resolve(&a,b,&mut budget));if budget==0{break}}
  for c in new{if c.is_empty(){return true}if seen.len()>2500{return false}if seen.insert(c.clone()){agenda.insert((c.len(),c));}}
  done.push(a)
 }
 false
}
#[cfg(test)]mod tests{
 use super::*;use super::super::logic::parse_gold;
 fn p(s:&str)->F{parse_gold(s).unwrap()}
 #[test]fn refute_nested(){let x=p("∀x ∃y R(x,y)");assert!(refute(&[x.clone(),F::Not(Box::new(x))]));assert!(!refute(&[p("∀x ∃y R(x,y)"),p("∀x ¬R(x,x)")]))}
 #[test]fn occurs_check(){let mut s=Sub::new();assert!(!unify(&T::V(1),&T::S(2,vec![T::V(1)]),&mut s));}
 #[test]fn standardization(){assert!(refute(&[p("∀x (P(x) → ∃y R(x,y))"),p("P(a)"),p("∀x ∀y ¬R(x,y)")]))}
}
