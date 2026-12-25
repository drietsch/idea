//! Shared equality-free relational first-order IR. Sound exact EPR checking
//! plus bounded finite countermodels outside EPR. Never infer unsatisfiability
//! from exhausting a bounded n when the small-model guarantee does not apply.
use std::collections::{BTreeMap,BTreeSet,HashMap};
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,Hash)]
pub enum Term{Var(String),Const(String)}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,Hash)]
pub enum F{A(String,Vec<Term>),Not(Box<F>),And(Vec<F>),Or(Vec<F>),Imp(Box<F>,Box<F>),Iff(Box<F>,Box<F>),Xor(Box<F>,Box<F>),All(String,Box<F>),Ex(String,Box<F>)}
pub fn not(x:F)->F{F::Not(Box::new(x))}
pub fn and(x:Vec<F>)->F{let mut v=vec![];for f in x{match f{F::And(a)=>v.extend(a),_=>v.push(f)}}v.sort();v.dedup();if v.len()==1{v.pop().unwrap()}else{F::And(v)}}
pub fn or(x:Vec<F>)->F{let mut v=vec![];for f in x{match f{F::Or(a)=>v.extend(a),_=>v.push(f)}}v.sort();v.dedup();if v.len()==1{v.pop().unwrap()}else{F::Or(v)}}
pub fn imp(a:F,b:F)->F{F::Imp(Box::new(a),Box::new(b))}
pub fn all(v:&str,a:F)->F{F::All(v.into(),Box::new(a))}
pub fn ex(v:&str,a:F)->F{F::Ex(v.into(),Box::new(a))}
pub fn atom(p:&str,args:Vec<Term>)->F{F::A(p.into(),args)}
pub fn c(x:&str)->Term{Term::Const(x.into())}pub fn v(x:&str)->Term{Term::Var(x.into())}
pub fn nnf(f:&F,neg:bool)->F{
 match f{
 F::A(..)=>if neg{not(f.clone())}else{f.clone()},
 F::Not(a)=>nnf(a,!neg),
 F::And(a)=>if neg{or(a.iter().map(|x|nnf(x,true)).collect())}else{and(a.iter().map(|x|nnf(x,false)).collect())},
 F::Or(a)=>if neg{and(a.iter().map(|x|nnf(x,true)).collect())}else{or(a.iter().map(|x|nnf(x,false)).collect())},
 F::Imp(a,b)=>nnf(&or(vec![not(*a.clone()),*b.clone()]),neg),
 F::Iff(a,b)=>nnf(&and(vec![imp(*a.clone(),*b.clone()),imp(*b.clone(),*a.clone())]),neg),
 F::Xor(a,b)=>nnf(&and(vec![or(vec![*a.clone(),*b.clone()]),not(and(vec![*a.clone(),*b.clone()]))]),neg),
 F::All(x,a)=>if neg{ex(x,nnf(a,true))}else{all(x,nnf(a,false))},
 F::Ex(x,a)=>if neg{all(x,nnf(a,true))}else{ex(x,nnf(a,false))}
 }
}
fn names(f:&F,out:&mut BTreeSet<String>,bound:&mut Vec<String>)->bool{
 match f{
 F::A(_,t)=>{for a in t{match a{Term::Const(s)=>{out.insert(s.clone());},Term::Var(s)=>if !bound.contains(s){return false}}}true},
 F::Not(a)=>names(a,out,bound),F::And(a)|F::Or(a)=>a.iter().all(|x|names(x,out,bound)),
 F::Imp(a,b)|F::Iff(a,b)|F::Xor(a,b)=>names(a,out,bound)&&names(b,out,bound),
 F::All(x,a)|F::Ex(x,a)=>{bound.push(x.clone());let r=names(a,out,bound);bound.pop();r}
 }
}
fn skolem(f:&F,univ:usize,env:&mut BTreeMap<String,String>,count:&mut usize)->Option<F>{
 Some(match f{
 F::A(p,a)=>F::A(p.clone(),a.iter().map(|x|match x{Term::Var(s) if env.contains_key(s)=>Term::Const(env[s].clone()),_=>x.clone()}).collect()),
 F::Not(a)=>not(skolem(a,univ,env,count)?),
 F::And(a)=>and(a.iter().map(|x|skolem(x,univ,env,count)).collect::<Option<Vec<_>>>()?),
 F::Or(a)=>or(a.iter().map(|x|skolem(x,univ,env,count)).collect::<Option<Vec<_>>>()?),
 F::All(x,a)=>{let old=env.remove(x);let r=skolem(a,univ+1,env,count)?;if let Some(z)=old{env.insert(x.clone(),z);}all(x,r)},
 F::Ex(x,a)=>{if univ>0{return None}let name=format!("\0witness{}",*count);*count+=1;let old=env.insert(x.clone(),name);let r=skolem(a,univ,env,count)?;env.remove(x);if let Some(z)=old{env.insert(x.clone(),z);}r},
 _=>return None})
}
// Tseitin encoding: every Boolean connective has an equivalent propositional
// variable; grounded predicate applications share a canonical atom variable.
struct Cnf{atoms:HashMap<(String,Vec<usize>),i32>,clauses:Vec<Vec<i32>>,vars:usize,steps:usize}
impl Cnf{
 fn new()->Self{Self{atoms:HashMap::new(),clauses:vec![],vars:0,steps:0}}
 fn fresh(&mut self)->Option<i32>{self.vars+=1;if self.vars>24000{None}else{Some(self.vars as i32)}}
 fn join(&mut self,x:Vec<i32>,conj:bool)->Option<i32>{
  if x.len()==1{return Some(x[0])}let y=self.fresh()?;
  if conj{for a in &x{self.clauses.push(vec![-y,*a]);}let mut cl=vec![y];cl.extend(x.iter().map(|a|-a));self.clauses.push(cl);}
  else{for a in &x{self.clauses.push(vec![y,-*a]);}let mut cl=vec![-y];cl.extend(x);self.clauses.push(cl)}
  Some(y)
 }
 fn formula(&mut self,f:&F,ns:&BTreeMap<String,usize>,env:&mut BTreeMap<String,usize>,n:usize)->Option<i32>{
  self.steps+=1;if self.steps>45000{return None}
  match f{
   F::A(p,args)=>{let values=args.iter().map(|x|match x{Term::Var(v)=>env.get(v).copied(),Term::Const(v)=>ns.get(v).copied()}).collect::<Option<Vec<_>>>()?;let k=(p.clone(),values);if let Some(x)=self.atoms.get(&k){Some(*x)}else{let x=self.fresh()?;self.atoms.insert(k,x);Some(x)}},
   F::Not(a)=>Some(-self.formula(a,ns,env,n)?),
   F::And(a)|F::Or(a)=>{let z=a.iter().map(|x|self.formula(x,ns,env,n)).collect::<Option<Vec<_>>>()?;self.join(z,matches!(f,F::And(_)))},
   F::All(x,a)|F::Ex(x,a)=>{let old=env.get(x).copied();let mut z=vec![];for i in 0..n{env.insert(x.clone(),i);z.push(self.formula(a,ns,env,n)?)}env.remove(x);if let Some(o)=old{env.insert(x.clone(),o);}self.join(z,matches!(f,F::All(..)))},
   _=>None
  }
 }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Check{Sat,Unsat,Limit}
fn propagate(cs:&[Vec<i32>],a:&mut[i8],budget:&mut usize)->Check{
 loop{let mut change=false;let mut all_sat=true;
  for cl in cs{if *budget==0{return Check::Limit}*budget-=1;let mut unit=0;let mut cnt=0;let mut sat=false;
   for &l in cl{let q=a[l.unsigned_abs()as usize];if q==0{cnt+=1;unit=l}else if (q>0)==(l>0){sat=true;break}}
   if sat{continue}all_sat=false;if cnt==0{return Check::Unsat}
   if cnt==1{let k=unit.unsigned_abs()as usize;a[k]=if unit>0{1}else{-1};change=true}
  }
  if all_sat{return Check::Sat}if !change{return Check::Limit}
 }
}
fn dpll(cs:&[Vec<i32>],mut a:Vec<i8>,budget:&mut usize,depth:usize)->Check{
 match propagate(cs,&mut a,budget){Check::Sat=>return Check::Sat,Check::Unsat=>return Check::Unsat,_=>{}}
 if *budget==0||depth>400{return Check::Limit}
 // Select one literal from the shortest currently unresolved clause.
 let mut best:Option<(usize,i32)>=None;
 for cl in cs{if *budget==0{return Check::Limit}*budget-=1;
  if cl.iter().any(|&l|a[l.unsigned_abs()as usize]!=0&&(a[l.unsigned_abs()as usize]>0)==(l>0)){continue}
  let mut un=0;let mut first=0;for &l in cl{if a[l.unsigned_abs()as usize]==0{un+=1;first=l}}
  if un==0{return Check::Unsat}if best.is_none_or(|b|un<b.0){best=Some((un,first))}
 }
 let Some((_,l))=best else{return Check::Sat};let k=l.unsigned_abs()as usize;let mut limited=false;
 for sign in [if l>0{1}else{-1},if l>0{-1}else{1}]{let mut b=a.clone();b[k]=sign;match dpll(cs,b,budget,depth+1){Check::Sat=>return Check::Sat,Check::Limit=>limited=true,Check::Unsat=>{}}}
 if limited{Check::Limit}else{Check::Unsat}
}
fn ground(fs:&[F],ns:&BTreeMap<String,usize>,n:usize)->Check{
 let mut cnf=Cnf::new();for f in fs{let Some(x)=cnf.formula(f,ns,&mut BTreeMap::new(),n)else{return Check::Limit};cnf.clauses.push(vec![x]);}
 let mut budget=3_000_000;dpll(&cnf.clauses,vec![0;cnf.vars+1],&mut budget,0)
}
pub fn check(fs:&[F])->Check{
 let nn:Vec<_>=fs.iter().map(|f|nnf(f,false)).collect();let mut original=BTreeSet::new();
 if !nn.iter().all(|f|names(f,&mut original,&mut vec![])){return Check::Limit}
 // Equality-free relational FOL permits distinct named elements w.l.o.g.
 // In EPR, existential Skolem constants + one nonempty domain element give
 // a complete finite universal grounding; no function symbols are admitted.
 let mut count=0;let sk:Option<Vec<_>>=nn.iter().map(|f|skolem(f,0,&mut BTreeMap::new(),&mut count)).collect();
 if let Some(sk)=sk{
  let mut ns=BTreeSet::new();if !sk.iter().all(|f|names(f,&mut ns,&mut vec![])){return Check::Limit}
  if ns.len()>16{return if super::resolution::refute(fs){Check::Unsat}else{Check::Limit}}
  let ns:BTreeMap<_,_>=ns.into_iter().enumerate().map(|(i,x)|(x,i)).collect();let r=ground(&sk,&ns,ns.len().max(1));return if r==Check::Limit&&super::resolution::refute(fs){Check::Unsat}else{r}
 }
 let ns:BTreeMap<_,_>=original.into_iter().enumerate().map(|(i,x)|(x,i)).collect();
 if ns.len()>8{return if super::resolution::refute(fs){Check::Unsat}else{Check::Limit}}
 for n in ns.len().max(1)..=(ns.len()+3).max(3).min(8){if ground(&nn,&ns,n)==Check::Sat{return Check::Sat}}
 if super::resolution::refute(fs){Check::Unsat}else{Check::Limit}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Answer{Yes,No,Unknown,Abstain}
impl Answer{pub fn name(self)->&'static str{match self{Self::Yes=>"yes",Self::No=>"no",Self::Unknown=>"unknown",Self::Abstain=>"abstain"}}}
pub fn infer(p:&[F],h:&F)->Answer{
 let mut a=p.to_vec();a.push(h.clone());let mut b=p.to_vec();b.push(not(h.clone()));
 match(check(&a),check(&b)){(Check::Sat,Check::Unsat)=>Answer::Yes,(Check::Unsat,Check::Sat)=>Answer::No,(Check::Sat,Check::Sat)=>Answer::Unknown,_=>Answer::Abstain}
}
// FOLIO's original logical annotation notation. It is an independent
// diagnostics-only input, never used by the raw-English compiler.
fn flex(s:&str)->Option<Vec<String>>{
 let mut out=vec![];let mut w=String::new();
 for ch in s.chars(){if ch.is_alphanumeric()||ch=='_'||ch=='\''||ch=='-'{w.push(ch)}else{if !w.is_empty(){out.push(std::mem::take(&mut w))}if ch.is_whitespace(){continue}if "() ,∀∃¬∧∨→↔⊕".contains(ch){out.push(ch.to_string())}else{return None}}}
 if !w.is_empty(){out.push(w)}Some(out)
}
struct Reader{t:Vec<String>,i:usize,vars:Vec<String>}
impl Reader{
 fn peek(&self)->&str{self.t.get(self.i).map(String::as_str).unwrap_or("")}
 fn pop(&mut self)->Option<String>{let s=self.t.get(self.i)?.clone();self.i+=1;Some(s)}
 fn take(&mut self,w:&str)->bool{if self.peek()==w{self.i+=1;true}else{false}}
 fn primary(&mut self)->Option<F>{
  if self.take("¬"){return Some(not(self.primary()?))}
  if self.peek()=="∀"||self.peek()=="∃"{let q=self.pop()?;let x=self.pop()?;if x.is_empty()||!x.chars().all(|c|c.is_alphanumeric()||c=='_'){return None}self.vars.push(x.clone());let body=if self.peek()=="("||matches!(self.peek(),"∀"|"∃"){self.primary()?}else{self.expr(0)?};self.vars.pop();return Some(if q=="∀"{all(&x,body)}else{ex(&x,body)})}
  if self.take("("){let r=self.expr(0)?;if !self.take(")"){return None}return Some(r)}
  let p=self.pop()?;if p.is_empty()||!p.chars().any(|c|c.is_alphanumeric()){return None}
  if !self.take("("){return Some(atom(&p,vec![]))}
  let mut args=vec![];if !self.take(")"){loop{let x=self.pop()?;if !x.chars().any(char::is_alphanumeric){return None}args.push(if self.vars.contains(&x){v(&x)}else if matches!(x.as_str(),"x"|"y"|"z"|"u"|"v"|"w"){return None}else{c(&x)});if self.take(")"){break}if !self.take(","){return None}}}
  Some(atom(&p,args))
 }
 fn expr(&mut self,min:u8)->Option<F>{let mut a=self.primary()?;loop{let prec=match self.peek(){"↔"=>1,"→"=>2,"⊕"=>3,"∨"=>4,"∧"=>5,_=>break};if prec<min{break}let o=self.pop()?;let b=self.expr(if o=="→"{prec}else{prec+1})?;a=match o.as_str(){"↔"=>F::Iff(Box::new(a),Box::new(b)),"→"=>imp(a,b),"⊕"=>F::Xor(Box::new(a),Box::new(b)),"∨"=>or(vec![a,b]),"∧"=>and(vec![a,b]),_=>return None}}Some(a)}
}
pub fn parse_gold(s:&str)->Option<F>{let mut r=Reader{t:flex(s)?,i:0,vars:vec![]};let a=r.expr(0)?;if r.i==r.t.len(){Some(a)}else{None}}
#[cfg(test)]mod tests{
 use super::*;
 fn g(s:&str)->F{parse_gold(s).unwrap()}
 #[test]fn relational_transitivity(){let p=[g("∀x ∀y ∀z ((R(x,y) ∧ R(y,z)) → R(x,z))"),g("R(a,b)"),g("R(b,c)")];assert_eq!(infer(&p,&g("R(a,c)")),Answer::Yes);assert_eq!(infer(&p,&g("R(c,a)")),Answer::Unknown);}
 #[test]fn independent_existentials(){let p=[g("∃x P(x)"),g("∃x Q(x)"),g("∀x (P(x) → ¬Q(x))")];assert_eq!(infer(&p,&g("∃x (P(x) ∧ Q(x))")),Answer::No);assert_eq!(infer(&p,&g("R(a)")),Answer::Unknown);}
 #[test]fn anti_vacuity(){assert_eq!(infer(&[g("P(a)"),g("¬P(a)")],&g("Q(a)")),Answer::Abstain);}
 #[test]fn xor(){assert_eq!(infer(&[g("P(a) ⊕ Q(a)"),g("P(a)")],&g("Q(a)")),Answer::No);}
 #[test]fn quantifier_consistency(){assert_eq!(infer(&[g("∀x (P(x) → Q(x))")],&g("∃x P(x)")),Answer::Unknown);}
 #[test]fn no_bounded_unsat_claim(){let f=g("∀x ∃y R(x,y)");assert_eq!(check(&[f]),Check::Sat);let p=[g("∀x ∃y R(x,y)"),g("∀x ¬R(x,x)"),g("∀x ∀y ∀z ((R(x,y) ∧ R(y,z)) → R(x,z))")];assert_eq!(check(&p),Check::Limit);}
 #[test]fn quantifier_scope(){let a=g("∀x (P(x) → ∃y R(x,y))");assert_eq!(check(&[a]),Check::Sat);}
 #[test]fn exhaustive_small_propositional_sat(){
  let mut clauses:Vec<Vec<i32>>=Vec::new();for mask in 1..27{let mut a=mask;let mut c=vec![];for k in 1..=3{match a%3{1=>c.push(k),2=>c.push(-k),_=>{}}a/=3;}clauses.push(c)}
  let mut seed=0x9e3779b9u32;for _ in 0..2048{let mut cs=vec![];for _ in 0..5{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;cs.push(clauses[(seed as usize)%clauses.len()].clone())}
   let truth=(0..8).any(|w|cs.iter().all(|c|c.iter().any(|&l|((w&(1<<(l.unsigned_abs()-1)))!=0)==(l>0))));
   assert_eq!(dpll(&cs,vec![0;4],&mut 10000,0),if truth{Check::Sat}else{Check::Unsat});
  }
 }
 #[test]fn finite_models_never_refuted(){
  for i in 0..16{let a=if i&1!=0{"P(a)"}else{"¬P(a)"};let b=if i&2!=0{"Q(a)"}else{"¬Q(a)"};let c=if i&4!=0{"P(b)"}else{"¬P(b)"};let d=if i&8!=0{"Q(b)"}else{"¬Q(b)"};let fs=[g(a),g(b),g(c),g(d)];assert_eq!(check(&fs),Check::Sat);assert!(!super::super::resolution::refute(&fs));}
 }

 #[test]fn relational_exhaustive_countermodel_oracle(){
  // Independent direct semantic evaluator: two named individuals, one unary
  // and one binary predicate, all 64 interpretations. No CNF encoding used.
  fn lit(t:&Term,e:&BTreeMap<String,usize>)->usize{match t{Term::Const(a)=>if a=="a"{0}else{1},Term::Var(x)=>e[x]}}
  fn ev(f:&F,w:u8,e:&mut BTreeMap<String,usize>)->bool{match f{
   F::A(p,t)=>if p=="P"{w&(1<<lit(&t[0],e))!=0}else{w&(1<<(2+2*lit(&t[0],e)+lit(&t[1],e)))!=0},
   F::Not(a)=>!ev(a,w,e),F::And(a)=>a.iter().all(|a|ev(a,w,e)),F::Or(a)=>a.iter().any(|a|ev(a,w,e)),F::Imp(a,b)=>!ev(a,w,e)||ev(b,w,e),F::Iff(a,b)=>ev(a,w,e)==ev(b,w,e),F::Xor(a,b)=>ev(a,w,e)!=ev(b,w,e),
   F::All(x,a)|F::Ex(x,a)=>{let mut b=vec![];let old=e.get(x).copied();for i in 0..2{e.insert(x.clone(),i);b.push(ev(a,w,e));}e.remove(x);if let Some(o)=old{e.insert(x.clone(),o);}if matches!(f,F::All(_, _)){b.iter().all(|v|*v)}else{b.iter().any(|v|*v)}}
  }}
  let rules=["∀x ∀y (R(x,y) → R(y,x))","∀x ∀y ∀z ((R(x,y) ∧ R(y,z)) → R(x,z))","∀x R(x,x)","∀x ¬R(x,x)","∀x ∀y (R(x,y) → P(x))","∀x ∀y (R(x,y) → P(y))","∀x (P(x) → R(x,x))","∀x (P(x) → ¬R(x,x))","R(a,b)","R(b,a)","¬R(a,b)","P(a)","P(b)","¬P(a)","P(a) ⊕ P(b)","P(a) ∨ R(a,b)"].map(g);
  let queries=["R(a,b)","R(b,a)","P(a)","P(b)","R(a,a)","R(b,b)","P(a) ∧ P(b)","P(a) ⊕ R(b,a)"].map(g);
  let names=[g("P(a) ∨ ¬P(a)"),g("P(b) ∨ ¬P(b)")];
  for a in &rules{for b in &rules{for h in &queries{let fs=vec![names[0].clone(),names[1].clone(),a.clone(),b.clone()];let mut y=false;let mut n=false;for w in 0..64{let mut e=BTreeMap::new();if fs.iter().all(|f|ev(f,w,&mut e)){if ev(h,w,&mut e){y=true}else{n=true}}}
   let expected=match(y,n){(true,false)=>Answer::Yes,(false,true)=>Answer::No,(true,true)=>Answer::Unknown,_=>Answer::Abstain};
   assert_eq!(infer(&fs,h),expected,"{a:?} {b:?} {h:?}");
  }}}
 }

}
