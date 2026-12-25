use super::{Lex,noun};
use super::logic::*;
use std::collections::BTreeSet;
pub fn tokens(s:&str)->Vec<String>{
 let mut out=vec![];let mut w=String::new();
 for ch in s.chars().flat_map(char::to_lowercase){if ch.is_alphanumeric()||matches!(ch,'-'|'\''|'’'){w.push(if ch=='’'{'\''}else{ch})}else{if !w.is_empty(){out.push(std::mem::take(&mut w))}if ch==','{out.push(",".into())}}}
 if !w.is_empty(){out.push(w)}let mut z=vec![];for w in out{if let Some(x)=w.strip_suffix("n't"){z.push(match x{"ca"=>"can","wo"=>"will",_=>x}.into());z.push("not".into())}else{z.push(w)}}z
}
fn has(t:&[String],w:&str)->bool{t.iter().any(|x|x==w)}
fn is(t:&[String],i:usize,w:&str)->bool{t.get(i).is_some_and(|x|x==w)}
fn trim(t:&[String])->&[String]{let mut a=0;let mut b=t.len();while a<b&&t[a]==","{a+=1}while b>a&&t[b-1]==","{b-=1}&t[a..b]}
fn det(w:&str)->bool{matches!(w,"a"|"an"|"the")}
fn cop(w:&str)->bool{matches!(w,"is"|"are"|"was"|"were"|"be"|"been"|"being"|"am")}
fn aux(w:&str)->bool{matches!(w,"do"|"does"|"did"|"has"|"have"|"had"|"will"|"would"|"can"|"could"|"must"|"may"|"might"|"should")}
fn generic(w:&str)->bool{matches!(w,"one"|"person"|"people"|"individual"|"individuals"|"someone"|"somebody"|"anyone"|"anybody"|"everyone"|"everybody"|"nobody"|"noone")}
fn pron(w:&str)->bool{matches!(w,"he"|"she"|"they"|"it"|"him"|"her"|"them"|"his"|"their"|"its"|"you"|"we"|"i")}
fn blocked(w:&str)->bool{matches!(w,"most"|"many"|"few"|"least"|"exactly"|"more"|"less"|"than"|"three"|"four"|"five"|"two"|"nearly"|"probably"|"maybe"|"might"|"could"|"unless"|"although"|"because"|"before"|"after"|"while"|"when"|"would"|"should"|"can"|"must"|"may"|"believe"|"think"|"said"|"says")}
fn fword(w:&str)->bool{matches!(w,"all"|"every"|"each"|"some"|"any"|"no"|"either"|"neither"|"both"|"not"|"and"|"or"|"nor"|"if"|"then"|"who"|"which"|"that")}
fn truef()->F{and(vec![])}
fn text(t:&[String])->String{t.join("_")}
fn subject_id(t:&[String])->String{text(t)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum OrMode{Inclusive,Exclusive}
pub struct Parser<'a>{pub lex:&'a Lex,pub names:BTreeSet<String>,pub or_mode:OrMode}
impl Parser<'_>{
 fn verb(&self,w:&str)->String{match w{"has"|"had"=>"have".into(),"does"|"did"=>"do".into(),_=>self.lex.verb(w).unwrap_or(w.into())}}
 fn finite(&self,t:&[String],i:usize)->bool{
  let w=&t[i];if matches!(w.as_str(),"is"|"are"|"was"|"were"|"am")||aux(w){return true}
  if w.ends_with("ing"){return false}
  if matches!(w.as_str(),"and"|"or"|"nor"|"not"|"either"|"neither"|"both"|"who"|"that"|"which"|"of"|"in"|"on"|"for"|"with"|"to"|"from"|"by"|"at"|"as"){return false}
  if i>0&&matches!(t[i-1].as_str(),"a"|"an"|"the"|"of"|"in"|"on"|"for"|"with"|"to"|"from"|"by"|"at"|"as"){return false}
  self.lex.has(w,'v')&&(w.ends_with('s')||w.ends_with("ed")||!self.lex.has(w,'n')||i+1==t.len()||(i>0&&(self.lex.has(&t[i-1],'r')||t[i-1].ends_with('s')&&self.lex.has(&t[i-1],'n'))))
 }
 fn boundary(&self,t:&[String],start:usize)->Option<usize>{
  let mut found=vec![];for i in start+1..t.len(){if self.finite(t,i){found.push(i)}}
  // Relative restrictors need a distinct finite main clause. Prioritize a
  // second copula, not a trailing noun that happens to have a verb sense.
  if let Some(rel)=(start..t.len()).find(|&i|matches!(t[i].as_str(),"who"|"that"|"which")){
   let first=found.iter().copied().find(|&i|i>rel)?;
   return found.iter().copied().find(|&i|i>first&&matches!(t[i].as_str(),"is"|"are"|"was"|"were"|"am")).or_else(||found.iter().copied().find(|&i|i>first));
  }
  let first=found.first().copied()?;
  if let Some(q)=found.iter().copied().find(|&i|matches!(t[i].as_str(),"is"|"are"|"was"|"were"|"am")){
   if q>first&&self.lex.has(&t[first],'n'){return Some(q)}
  }
  Some(first)
 }
 fn name(&self,t:&[String],ctx:Option<&Term>)->Option<Term>{
  if t.len()==1&&pron(&t[0]){return ctx.cloned()}
  if t.is_empty()||t.len()>5||t.iter().any(|w|fword(w)||blocked(w)||w==","){return None}
  if t.len()==1&&generic(&t[0]){return None}
  Some(c(&subject_id(t)))
 }
 fn prop(&self,mut t:Vec<String>,x:&Term)->Option<F>{
  while t.first().is_some_and(|w|det(w)){t.remove(0);}
  if t.is_empty()||t.len()>20||t.iter().any(|w|matches!(w.as_str(),"if"|"then"|"or"|"and"|"nor"|"not"|"no"|"all"|"every"|"some"|"both"|"either"|"neither"|",")){return None}
  if t.len()==1&&generic(&t[0]){return Some(truef())}
  if t.len()>1&&generic(&t[0]){if matches!(t[1].as_str(),"who"|"that"|"which"){return self.vp(&t[2..],x,1)}else{t.remove(0);}}
  t.retain(|w|!det(w));
  if t.is_empty(){return None}
  let pp=t.iter().position(|w|matches!(w.as_str(),"in"|"on"|"at"|"of"|"with"|"for"|"from"|"to"|"by"|"about"|"as"));
  let head=pp.map(|i|i.saturating_sub(1)).unwrap_or(t.len()-1);
  if self.lex.has(&t[head],'n'){t[head]=noun(self.lex,&t[head]);}
  if let Some(last)=t.last_mut(){*last=noun(self.lex,last);}
  let full=atom(&format!("p:{}",text(&t)),vec![x.clone()]);
  // Intersective/ordinary subsective adjective-noun modifiers entail
  // their noun class, but not a context-free adjective. Exclude privative,
  // intensional and temporal modifiers rather than assert false concepts.
  if pp.is_none()&&t.len()>1&&self.lex.has(t.last().unwrap(),'n')&&t[..t.len()-1].iter().all(|w|self.lex.has(w,'a')&&!matches!(w.as_str(),"fake"|"former"|"alleged"|"potential"|"possible"|"imaginary"|"pretend"|"counterfeit"|"future"|"would-be"|"so-called"|"virtual"|"artificial")){
   return Some(and(vec![full,atom(&format!("p:{}",t.last().unwrap()),vec![x.clone()])]))
  }
  Some(full)
 }
 fn restrict(&self,t:&[String],x:&Term,d:usize)->Option<F>{
  if d>9{return None}let t=trim(t);let t=if t.first().is_some_and(|w|det(w)){&t[1..]}else{t};
  if t.is_empty(){return Some(truef())}
  if let Some(i)=t.iter().position(|w|matches!(w.as_str(),"who"|"that"|"which")){
   let r=self.restrict(&t[..i],x,d+1)?;let q=self.vp(&t[i+1..],x,d+1)?;return Some(and(vec![r,q]))
  }
  if let Some(i)=(1..t.len().saturating_sub(1)).find(|&i|matches!(t[i].as_str(),"and"|"or")){
   let a=self.restrict(&t[..i],x,d+1)?;let b=self.restrict(&t[i+1..],x,d+1)?;return Some(if is(t,i,"and"){and(vec![a,b])}else{or(vec![a,b])})
  }
  for i in 1..t.len().saturating_sub(1){
   if (t[i].ends_with("ing")||t[i].ends_with("ed"))&&self.lex.has(&t[i],'v')&&self.lex.has(&t[i-1],'n'){
    let r=self.prop(t[..i].to_vec(),x)?;
    let q=if is(t,i+1,"by"){self.cop_pred(&t[i..],x,d+1)?}else{self.vp(&t[i..],x,d+1)?};return Some(and(vec![r,q]))
   }
   if self.lex.has(&t[i],'a')&&self.lex.has(&t[i-1],'n')&&matches!(t[i+1].as_str(),"at"|"in"|"on"|"with"|"of"|"for"|"to"){
    let r=self.prop(t[..i].to_vec(),x)?;let q=self.prop(t[i..].to_vec(),x)?;return Some(and(vec![r,q]))
   }
  }
  self.prop(t.to_vec(),x)
 }
 fn coord(&self,t:&[String],x:&Term,d:usize,copular:bool)->Option<F>{
  if d>9{return None}let t=trim(t);if t.is_empty(){return None}
  let mode=if is(t,0,"either"){Some("either")}else if is(t,0,"neither"){Some("neither")}else if is(t,0,"both"){Some("both")}else{None};
  let t=if mode.is_some(){trim(&t[1..])}else{t};
  let explicit_xor=t.len()>3&&t[t.len()-3..]==["but","not","both"];
  let t=if explicit_xor{trim(&t[..t.len()-3])}else{t};
  let separate=if mode==Some("neither"){"nor"}else if mode==Some("both"){"and"}else{"or"};
  let pick=|q:&[String]|if copular{self.cop_pred(q,x,d+1)}else{self.vp(q,x,d+1)};
  if mode.is_some()||explicit_xor{
   if let Some(i)=(1..t.len().saturating_sub(1)).find(|&i|t[i]==separate){let a=pick(trim(&t[..i]))?;let b=pick(trim(&t[i+1..]))?;return Some(match mode{Some("neither")=>and(vec![not(a),not(b)]),Some("both")=>and(vec![a,b]),_ if explicit_xor||self.or_mode==OrMode::Exclusive=>F::Xor(Box::new(a),Box::new(b)),_=>or(vec![a,b])})}
   return None
  }
  // Prefer splitting OR first (AND binds more tightly). Refuse embedded
  // comma variants that cannot be structurally understood.
  for sep in ["or","and","nor"]{if let Some(i)=(1..t.len().saturating_sub(1)).find(|&i|t[i]==sep){let a=pick(trim(&t[..i]))?;let b=pick(trim(&t[i+1..]))?;return Some(match sep{"or"=>or(vec![a,b]),"and"=>and(vec![a,b]),_=>and(vec![not(a),not(b)])})}}
  None
 }
 fn cop_pred(&self,t:&[String],x:&Term,d:usize)->Option<F>{
  if d>9||t.is_empty(){return None}let t=trim(t);
  if cop(&t[0]){return self.cop_pred(&t[1..],x,d+1)}
  if is(t,0,"not")&&self.or_mode==OrMode::Exclusive{return Some(not(self.cop_pred(&t[1..],x,d+1)?))}
  if let Some(a)=self.coord(t,x,d,true){return Some(a)}
  if is(t,0,"not"){return Some(not(self.cop_pred(&t[1..],x,d+1)?))}
  if self.names.contains(&text(t)){return None}
  if t.len()>2&&is(t,1,"by")&&self.lex.has(&t[0],'v'){
   let obj=self.name(&t[2..],None)?;return Some(atom(&format!("r:{}",self.verb(&t[0])),vec![obj,x.clone()]))
  }
  if let Some(i)=t.iter().position(|w|matches!(w.as_str(),"who"|"which"|"that")){
   if i>0&&t[..i].iter().all(|w|det(w)||generic(w)){return self.vp(&t[i+1..],x,d+1)}
  }
  // Explicit relational copulas with a named object; do not identify
  // generic descriptions or definite descriptions across discourse.
  if matches!(t[0].as_str(),"in"|"from"|"near"|"with"|"on"|"at"|"under"|"above"|"inside"|"outside")&&t.len()>1{
   if self.names.contains(&text(&t[1..]))||t.len()==2&&self.names.contains(&t[1]){return Some(atom(&format!("r:{}",t[0]),vec![x.clone(),self.name(&t[1..],None)?]))}
  }
  if (t[0].ends_with('s')&&self.lex.has(&t[0],'v')&&!self.lex.has(&t[0],'n'))||(t.len()>1&&self.lex.has(&t[0],'r')&&self.lex.has(&t[1],'v')){return self.vp(t,x,d+1)}
  self.prop(t.to_vec(),x)
 }
 fn vp(&self,t:&[String],x:&Term,d:usize)->Option<F>{
  if d>9{return None}let t=trim(t);if t.is_empty()||t.len()>35{return None}
  if cop(&t[0]){return self.cop_pred(&t[1..],x,d+1)}
  if is(t,0,"not")&&self.or_mode==OrMode::Exclusive{return Some(not(self.vp(&t[1..],x,d+1)?))}
  if let Some(a)=self.coord(t,x,d,false){return Some(a)}
  if is(t,0,"not")||is(t,0,"never"){return Some(not(self.vp(&t[1..],x,d+1)?))}
  if matches!(t[0].as_str(),"do"|"does"|"did"){return self.vp(&t[1..],x,d+1)}
  if t.iter().any(|w|matches!(w.as_str(),"if"|"then"|"or"|"and"|"nor"|"not"|"either"|"neither"|",")){return None}
  let mut z=t.to_vec();let k=if self.lex.has(&z[0],'v')||matches!(z[0].as_str(),"has"|"had"|"have"){0}else if z.len()>1&&self.lex.has(&z[0],'r')&&self.lex.has(&z[1],'v'){1}else{return None};
  z[k]=self.verb(&z[k]);let rel=format!("r:{}",text(&z[..k+1]));
  let obj=&z[k+1..];
  // Use typed relations for proper-name objects or explicit quantified
  // objects. Other complex lexicalized VPs remain unary predicates.
  if obj.len()==1&&self.names.contains(&obj[0]){return Some(atom(&rel,vec![x.clone(),c(&obj[0])]))}
  if obj.len()>1&&self.names.contains(&text(obj)){return Some(atom(&rel,vec![x.clone(),c(&text(obj))]))}
  if obj.len()==1&&matches!(obj[0].as_str(),"someone"|"somebody"|"something"|"everyone"|"everybody"|"everything"|"anyone"|"anybody"|"anything"){
   let y=format!("ob{d}");let a=atom(&rel,vec![x.clone(),v(&y)]);return Some(if matches!(obj[0].as_str(),"someone"|"somebody"|"something"){ex(&y,a)}else{all(&y,a)})
  }
  if obj.len()>1&&matches!(obj[0].as_str(),"a"|"an"|"some"|"all"|"every"|"each"|"no")&&(obj.len()<=3||!obj.iter().any(|w|matches!(w.as_str(),"of"|"in"|"at"|"on"|"for"))){
   let y=format!("ob{d}");let r=self.restrict(&obj[1..],&v(&y),d+1)?;let a=atom(&rel,vec![x.clone(),v(&y)]);return Some(match obj[0].as_str(){"all"|"every"|"each"=>all(&y,imp(r,a)),"no"=>all(&y,imp(r,not(a))),_=>ex(&y,and(vec![r,a]))})
  }
  if z.len()>k+1{let m=z.len()-1;z[m]=noun(self.lex,&z[m]);}
  z.retain(|w|!det(w));
  Some(atom(&format!("p:{}",text(&z)),vec![x.clone()]))
 }
 fn clause(&self,t:&[String],ctx:Option<&Term>,d:usize)->Option<F>{
  if d>8{return None}let t=trim(t);if t.len()<2||t.len()>55{return None}
  if t.iter().any(|w|blocked(w)){return None}
  if is(t,0,"there")&&t.get(1).is_some_and(|w|cop(w)){
   let n=format!("q{d}");let x=v(&n);let rest=&t[2..];if rest.is_empty(){return None}
   if is(rest,0,"no"){return Some(not(ex(&n,self.restrict(&rest[1..],&x,d+1)?)))}
   return Some(ex(&n,self.restrict(rest,&x,d+1)?))
  }
  if is(t,0,"either")||is(t,0,"neither"){
   let sep=if is(t,0,"either"){"or"}else{"nor"};
   for i in 3..t.len().saturating_sub(2){if t[i]==sep{if let(Some(a),Some(b))=(self.clause(&t[1..i],ctx,d+1),self.clause(&t[i+1..],ctx,d+1)){
    return Some(if sep=="nor"{and(vec![not(a),not(b)])}else if self.or_mode==OrMode::Exclusive{F::Xor(Box::new(a),Box::new(b))}else{or(vec![a,b])})
   }}}
  }
  if is(t,0,"if"){
   let i=t.iter().position(|w|w=="then").or_else(||t.iter().position(|w|w==","))?;
   let a=trim(&t[1..i]);let b=trim(&t[i+1..]);if a.is_empty()||b.is_empty(){return None}
   if matches!(a[0].as_str(),"someone"|"somebody"|"anyone"|"anybody"|"one"|"a"|"an"|"everyone"|"people"){
    let n=format!("q{d}");let x=v(&n);let a1=if matches!(a[0].as_str(),"a"|"an"){let j=self.boundary(a,0)?;let r=self.restrict(&a[1..j],&x,d+1)?;and(vec![r,self.vp(&a[j..],&x,d+1)?])}else{self.vp(&a[1..],&x,d+1)?};
    let b1=self.clause(b,Some(&x),d+1)?;return Some(all(&n,imp(a1,b1)))
   }
   let a=self.clause(a,ctx,d+1)?;let b=self.clause(b,ctx,d+1)?;return Some(imp(a,b))
  }
  // Explicit conjunction/disjunction of independently named clauses.
  for sep in ["or","and"]{for i in 2..t.len().saturating_sub(2){if t[i]==sep&&(self.names.contains(&t[i+1])||matches!(t[i+1].as_str(),"he"|"she"|"they")){if let(Some(a),Some(b))=(self.clause(&t[..i],ctx,d+1),self.clause(&t[i+1..],ctx,d+1)){return Some(if sep=="and"{and(vec![a,b])}else{or(vec![a,b])})}}}}
  let (kind,start,skip)=match t[0].as_str(){
   "all"|"every"|"each"=>("all",1,false),"some"|"a"|"an"=>("some",1,false),"no"=>("no",1,false),"only"=>("only",1,false),
   "not" if is(t,1,"all")||is(t,1,"every")=>("notall",2,false),
   "everyone"|"everybody"|"anyone"|"anybody"=>("all",1,true),"someone"|"somebody"=>("some",1,true),"nobody"|"noone"=>("no",1,true),
   "people"=>("all",1,true),
   _=>("ground",0,false)};
  if kind!="ground"{
   let n=format!("q{d}");let x=v(&n);
   let (r,p)=if skip&&!(is(t,1,"who")||is(t,1,"that")){(truef(),self.vp(&t[start..],&x,d+1)?)}else{let j=self.boundary(t,start)?;let r=self.restrict(&t[start..j],&x,d+1)?;(r,self.vp(&t[j..],&x,d+1)?)};
   return Some(match kind{"all"=>all(&n,imp(r,p)),"only"=>all(&n,imp(p,r)),"no"=>all(&n,imp(r,not(p))),"notall"=>ex(&n,and(vec![r,not(p)])),_=>ex(&n,and(vec![r,p]))})
  }
  // Subject coordination; then common predicate.
  if let Some(j)=self.boundary(t,0){
   let head=&t[..j];let body=&t[j..];
   if let Some(i)=head.iter().position(|w|w=="and"||w=="or"){
    let a=self.name(&head[..i],ctx)?;let b=self.name(&head[i+1..],ctx)?;let a=self.vp(body,&a,d+1)?;let b=self.vp(body,&b,d+1)?;return Some(if head[i]=="and"{and(vec![a,b])}else{or(vec![a,b])})
   }
   if !head.is_empty()&&!self.names.contains(&text(head))&&!pron(&head[0])&&!det(&head[0])&&head.last().unwrap().ends_with('s')&&self.lex.has(head.last().unwrap(),'n'){
    let n=format!("q{d}");let x=v(&n);return Some(all(&n,imp(self.restrict(head,&x,d+1)?,self.vp(body,&x,d+1)?)))
   }
   return self.vp(body,&self.name(head,ctx)?,d+1)
  }
  None
 }
 pub fn parse(&self,s:&str)->Option<F>{let t=tokens(s);self.clause(&t,None,0)}
}
pub fn names(lex:&Lex,ss:&[String])->BTreeSet<String>{
 let mut out=BTreeSet::new();
 for s in ss{let mut start=true;let mut w=String::new();let add=|w:&str,start:bool,out:&mut BTreeSet<String>|{
  if w.is_empty(){return}let n=w.to_lowercase();let caps=w.chars().next().is_some_and(char::is_uppercase);
  if caps&&!fword(&n)&&!generic(&n)&&!pron(&n)&&!cop(&n)&&!aux(&n)&&!blocked(&n)&&!det(&n)&&(!start||!lex.has(&n,'n')||!n.ends_with('s')){out.insert(n);}
 };
 for c in s.chars(){if c.is_alphanumeric()||c=='-'||c=='\''{w.push(c)}else if !w.is_empty(){add(&w,start,&mut out);w.clear();start=false}}
 add(&w,start,&mut out);}
 out
}
