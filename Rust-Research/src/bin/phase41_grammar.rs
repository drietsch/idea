//! Recursive typed English-to-program compiler. Explicit linguistic rules,
//! no sentence template lookup or semantic ranking. Reuse actual learned
//! Phase39 spatial ASTs from Grafeo rather than assigning new weights.
use grafeo::{GrafeoDB,Value as V};
use serde::{Deserialize,Serialize};use serde_json::{json,Value};use sha2::{Sha256,Digest};
use std::{collections::{BTreeMap,BTreeSet},fs,path::Path};
type Res<T>=Result<T,Box<dyn std::error::Error>>;
#[derive(Clone,Debug,Serialize,Deserialize)]struct Obj{#[serde(rename="type")]kind:String,color:String,size:i64,x_loc:i64,y_loc:i64}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Row{sentence:String,label:String,identifier:String,structured_rep:Vec<Vec<Obj>>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]enum Q{Eq(i64),AtLeast(i64),AtMost(i64),All}
impl Q{fn check(&self,n:usize,denom:usize)->bool{let n=n as i64;match self{Self::Eq(x)=>n==*x,Self::AtLeast(x)=>n>=*x,Self::AtMost(x)=>n<=*x,Self::All=>n==denom as i64}}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,Default)]struct Filter{color:Option<String>,shape:Option<String>,size:Option<i64>}
impl Filter{fn accepts(&self,o:&Obj)->bool{self.color.as_ref().is_none_or(|x|*x==o.color)&&self.shape.as_ref().is_none_or(|x|*x==o.kind)&&self.size.is_none_or(|x|x==o.size)}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]enum Region{TopWall,BottomWall,LeftWall,RightWall,Wall,Corner,Topmost,Bottommost,Center}
impl Region{fn eval(&self,o:&Obj,b:&[Obj])->bool{let(x,y,z)=(o.x_loc,o.y_loc,o.size);match self{Self::TopWall=>y==0,Self::BottomWall=>y+z==100,Self::LeftWall=>x==0,Self::RightWall=>x+z==100,Self::Wall=>x==0||y==0||x+z==100||y+z==100,Self::Corner=>(x==0||x+z==100)&&(y==0||y+z==100),Self::Topmost=>b.iter().all(|other|y<=other.y_loc),Self::Bottommost=>b.iter().all(|other|y+z>=other.y_loc+other.size),Self::Center=>(2*x+z-100).abs()<=z&&(2*y+z-100).abs()<=z}}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]enum Modifier{Region(Region),Rel(String,Filter),Not(Box<Modifier>),And(Box<Modifier>,Box<Modifier>)}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]enum Ast{Count(Q,Filter,Option<Modifier>),Boxes(Q,bool,Box<Ast>),And(Box<Ast>,Box<Ast>),Or(Box<Ast>,Box<Ast>),Not(Box<Ast>),DistinctColors(Q)}
type Book=BTreeMap<String,Value>;
fn eval_num(v:&Value,args:&[[i64;3]],book:&Book)->i64{
 let (k,x)=v.as_object().unwrap().iter().next().unwrap();
 match k.as_str(){
 "Read"=>args[x[0].as_u64().unwrap()as usize][x[1].as_u64().unwrap()as usize],
 "Const"=>x.as_i64().unwrap(),
 "Abs"=>eval_num(x,args,book).abs(),
 "Sub"=>eval_num(&x[0],args,book)-eval_num(&x[1],args,book),
 "Add"=>eval_num(&x[0],args,book)+eval_num(&x[1],args,book),
 "Min"=>eval_num(&x[0],args,book).min(eval_num(&x[1],args,book)),
 "Max"=>eval_num(&x[0],args,book).max(eval_num(&x[1],args,book)),
 "Call"=>{let a:Vec<_>=x[1].as_array().unwrap().iter().map(|i|args[i.as_u64().unwrap()as usize]).collect();eval_program(&book[x[0].as_str().unwrap()],&a,book)},
 _=>panic!("unsupported numeric AST {k}")
 }}
fn eval_pred(v:&Value,args:&[[i64;3]],book:&Book)->bool{
 let(k,x)=v.as_object().unwrap().iter().next().unwrap();match k.as_str(){
 "Lt"=>eval_num(&x[0],args,book)<eval_num(&x[1],args,book),
 "Eq"=>eval_num(&x[0],args,book)==eval_num(&x[1],args,book),
 "And"=>eval_pred(&x[0],args,book)&&eval_pred(&x[1],args,book),
 "Or"=>eval_pred(&x[0],args,book)||eval_pred(&x[1],args,book),
 "Call"=>{let a:Vec<_>=x[1].as_array().unwrap().iter().map(|i|args[i.as_u64().unwrap()as usize]).collect();eval_program(&book[x[0].as_str().unwrap()],&a,book)!=0},
 _=>panic!("unsupported predicate {k}")
 }}
fn eval_program(p:&Value,args:&[[i64;3]],book:&Book)->i64{if let Some(v)=p.get("Numeric"){eval_num(v,args,book)}else{i64::from(eval_pred(&p["Boolean"],args,book))}}
fn measurement(o:&Obj)->[i64;3]{[2*o.x_loc+o.size,2*o.y_loc+o.size,o.size*o.size]}
fn relation(name:&str,a:&Obj,b:&Obj,book:&Book)->bool{
 let x=measurement(a);let y=measurement(b);
 match name{"left of"|"above"|"upper left of"|"larger than"=>eval_program(&book[name],&[x,y],book)!=0,
 "right of"=>eval_program(&book["left of"],&[y,x],book)!=0,
 "below"=>eval_program(&book["above"],&[y,x],book)!=0,
 "touching"|"near"=>{let gx=(a.x_loc-b.x_loc-b.size).max(b.x_loc-a.x_loc-a.size).max(0);let gy=(a.y_loc-b.y_loc-b.size).max(b.y_loc-a.y_loc-a.size).max(0);if name=="touching"{gx+gy<=1}else{gx+gy<=10}},
 _=>false}
}
impl Modifier{fn eval(&self,o:&Obj,idx:usize,b:&[Obj],book:&Book)->bool{match self{Self::Region(r)=>r.eval(o,b),Self::Rel(name,f)=>b.iter().enumerate().any(|(i,a)|i!=idx&&f.accepts(a)&&relation(name,o,a,book)),Self::Not(m)=>!m.eval(o,idx,b,book),Self::And(a,c)=>a.eval(o,idx,b,book)&&c.eval(o,idx,b,book)}}}
fn tower(b:&[Obj])->bool{if b.is_empty()||b.iter().any(|o|o.kind!="square"||o.x_loc!=b[0].x_loc||o.size!=b[0].size){return false}let mut b:Vec<_>=b.iter().collect();b.sort_by_key(|o|o.y_loc);b.last().unwrap().y_loc+b.last().unwrap().size==100&&b.windows(2).all(|p|{let gap=p[1].y_loc-p[0].y_loc-p[0].size;(0..=1).contains(&gap)})}
impl Ast{fn eval(&self,s:&[Vec<Obj>],book:&Book)->bool{match self{
 Self::Count(q,f,m)=>{let mut n=0;let mut total=0;for b in s{for(i,o)in b.iter().enumerate(){if f.accepts(o){total+=1;if m.as_ref().is_none_or(|m|m.eval(o,i,b,book)){n+=1}}}}q.check(n,total)},
 Self::Boxes(q,t,c)=>{let mut n=0;let mut total=0;for b in s{if !*t||tower(b){total+=1;if c.eval(std::slice::from_ref(b),book){n+=1}}}q.check(n,total)},
 Self::And(a,b)=>a.eval(s,book)&&b.eval(s,book),Self::Or(a,b)=>a.eval(s,book)||b.eval(s,book),Self::Not(a)=>!a.eval(s,book),
 Self::DistinctColors(q)=>{let colors:BTreeSet<_>=s.iter().flatten().map(|o|&o.color).collect();q.check(colors.len(),3)}
}}}
fn num(w:&str)->Option<i64>{Some(match w{"zero"=>0,"one"=>1,"two"=>2,"three"=>3,"four"=>4,"five"=>5,"six"=>6,"seven"=>7,"eight"=>8,"nine"=>9,"ten"=>10,_=>w.parse().ok()?})}
fn tokenize(s:&str)->Vec<String>{let s=s.to_lowercase().replace("atleast","at least").replace("atmost","at most").replace("grey square","box").replace("gray square","box").replace("grey box","box").replace("gray box","box");s.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(|w|match w{"are"|"is"=>"be","contains"|"contain"|"containing"|"has"|"have"|"having"=>"with","boxes"=>"box","towers"=>"tower","circles"=>"circle","squares"=>"square","triangles"=>"triangle","blocks"|"block"|"items"|"item"|"objects"|"shapes"|"shape"=>"object","colors"=>"color","base"=>"bottom","edges"=>"edge","walls"=>"wall","corners"=>"corner","topmost"=>"top","closely"=>"",_=>w}.to_owned()).filter(|w|!w.is_empty()).collect()}
#[derive(Clone)]struct Parser{w:Vec<String>,i:usize,plain_ge:bool}
impl Parser{
 fn peek(&self)->&str{self.w.get(self.i).map(String::as_str).unwrap_or("")}
 fn eat(&mut self,w:&str)->bool{if self.peek()==w{self.i+=1;true}else{false}}
 fn skip(&mut self,ws:&[&str]){while ws.contains(&self.peek()){self.i+=1}}
 fn quant(&mut self,default:bool)->Option<Q>{
  if self.eat("all")||self.eat("every")||self.eat("each"){self.eat("of");self.eat("the");return Some(Q::All)}
  if self.eat("none")||self.eat("no"){self.eat("of");self.eat("the");return Some(Q::Eq(0))}
  self.eat("the");let mode=if self.eat("exactly")||self.eat("only"){1}else if self.eat("at"){if self.eat("least"){2}else if self.eat("most"){3}else{return None}}else{0};
  if self.eat("a")||self.eat("an"){return Some(match mode{1=>Q::Eq(1),3=>Q::AtMost(1),_=>Q::AtLeast(1)})}
  if let Some(n)=num(self.peek()){self.i+=1;self.eat("of");self.eat("the");return Some(match mode{2=>Q::AtLeast(n),3=>Q::AtMost(n),1=>Q::Eq(n),_ if self.plain_ge=>Q::AtLeast(n),_=>Q::Eq(n)})}
  if mode!=0{return None}
  default.then_some(Q::AtLeast(1))
 }
 fn attrs(&mut self)->Option<Filter>{
  let mut f=Filter::default();loop{match self.peek(){
   "yellow"|"black"|"blue"=>{if f.color.is_some(){return None}f.color=Some(match self.peek(){"yellow"=>"Yellow","black"=>"Black",_=>"#0099ff"}.into());self.i+=1;}
   "small"|"medium"|"large"|"big"=>{if f.size.is_some(){return None}f.size=Some(match self.peek(){"small"=>10,"medium"=>20,_=>30});self.i+=1;}
   _=>break}}
  match self.peek(){"square"|"triangle"|"circle"=>{f.shape=Some(self.peek().into());self.i+=1;Some(f)},"object"=>{self.i+=1;Some(f)},"one" if f.color.is_some()||f.size.is_some()=>{self.i+=1;Some(f)},_=>None}
 }
 fn landmark(&mut self)->Option<bool>{
  let i=self.i;self.eat("of");self.skip(&["a","an","the","one"]);
  if self.eat("tower"){Some(true)}else if self.eat("box"){Some(false)}else{self.i=i;None}
 }
 fn modifier(&mut self,scope_tower:bool)->Option<(Modifier,Option<bool>)>{
  let start=self.i;self.skip(&["that","which","be"]);let neg=self.eat("not");
  let mut landmark=None;let mut m=None;
  // Region or relational predicate. No unidentified word is discarded.
  if self.eat("touching")||self.eat("touch")||self.eat("touches"){
   self.skip(&["the","a","an","any"]);
   let region=match self.peek(){"wall"|"side"|"edge"=>Some(Region::Wall),"corner"=>Some(Region::Corner),"top"=>Some(Region::TopWall),"bottom"=>Some(Region::BottomWall),"left"=>Some(Region::LeftWall),"right"=>Some(Region::RightWall),_=>None};
   if let Some(r)=region{self.i+=1;self.eat("side");landmark=self.landmark();m=Some(Modifier::Region(r));}
   else{let f=self.attrs()?;m=Some(Modifier::Rel("touching".into(),f));}
  }else if matches!(self.peek(),"at"|"as"|"on"|"in"){
   self.i+=1;self.eat("the");
   match self.peek(){
    "top"|"bottom"|"center"|"middle"=>{let w=self.peek().to_owned();self.i+=1;landmark=self.landmark();if w=="top"&&self.peek()=="of"{self.i+=1;self.skip(&["a","an","the","another","other"]);let f=self.attrs()?;m=Some(Modifier::Rel("above".into(),f));}
    else{let is_tower=scope_tower||landmark==Some(true);let r=match w.as_str(){"top" if is_tower=>Region::Topmost,"bottom" if is_tower=>Region::Bottommost,"top"=>Region::TopWall,"bottom"=>Region::BottomWall,_=>Region::Center};m=Some(Modifier::Region(r));}}
    _=>{self.i=start;return None}
   }
  }else{
   let rel=match self.peek(){"above"|"over"=>{self.i+=1;"above"},"below"|"under"=>{self.i+=1;"below"},"left"=>{self.i+=1;self.eat("of");"left of"},"right"=>{self.i+=1;self.eat("of");"right of"},"next"=>{self.i+=1;if !self.eat("to"){return None}"near"},"beside"|"near"=>{self.i+=1;"near"},_=>{self.i=start;return None}};
   self.skip(&["a","an","the","another","other","one"]);let f=self.attrs()?;m=Some(Modifier::Rel(rel.into(),f));
  }
  let m=m?;Some((if neg{Modifier::Not(Box::new(m))}else{m},landmark))
 }
 fn atom(&mut self,scope_tower:bool)->Option<Ast>{
  self.eat("there");self.eat("be");let q=self.quant(true)?;
  if self.eat("box")||self.peek()=="tower"{
   let t=self.peek()=="tower";if t{self.i+=1}self.skip(&["which","that","be"]);
   if !self.eat("with"){return None}
   let inside=self.expr(t)?;return Some(Ast::Boxes(q,t,Box::new(inside)))
  }
  if self.eat("different"){if self.eat("color"){return Some(Ast::DistinctColors(q))}return None}
  let f=self.attrs()?;let mut m=None;let mut yard=None;
  let before=self.i;if let Some((x,l))=self.modifier(scope_tower){m=Some(x);yard=l;}else{self.i=before;}
  let x=Ast::Count(q,f,m);
  if let Some(t)=yard{if self.eat("with"){let child=self.expr(t)?;return Some(Ast::Boxes(Q::AtLeast(1),t,Box::new(Ast::And(Box::new(x),Box::new(child)))))}}
  Some(x)
 }
 fn expr(&mut self,scope_tower:bool)->Option<Ast>{
  let mut a=self.atom(scope_tower)?;
  loop{if self.eat("and"){let b=self.atom(scope_tower)?;a=Ast::And(Box::new(a),Box::new(b));}
   else if self.eat("or"){let b=self.atom(scope_tower)?;a=Ast::Or(Box::new(a),Box::new(b));}
   else{break}}
  Some(a)
 }
}
fn compile(s:&str,plain_ge:bool)->Option<Ast>{let mut p=Parser{w:tokenize(s),i:0,plain_ge};let a=p.expr(false)?;if p.i==p.w.len(){Some(a)}else{None}}
fn readrows(path:&str)->Res<Vec<Row>>{Ok(fs::read_to_string(path)?.lines().filter(|l|!l.trim().is_empty()).map(serde_json::from_str).collect::<Result<_,_>>()?)}
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn load_prior(p:&Path)->Res<(Book,String)>{
 let db=GrafeoDB::open(p.join("spatial.grafeo"))?;let s=db.session();let root=s.execute("MATCH (n:SpatialMemory) RETURN n.digest")?.into_rows();let d=root[0][0].as_str().ok_or("digest")?.to_owned();assert_eq!(d,fs::read_to_string(p.join("digest.txt"))?);let mut book=Book::new();for r in s.execute("MATCH (w:WordMeaning)-[:DEFINED_BY]->(p:Program) RETURN w.word,p.record")?.into_rows(){book.insert(r[0].as_str().unwrap().into(),serde_json::from_str(r[1].as_str().unwrap())?);}drop(s);db.close()?;Ok((book,d))
}
#[derive(Serialize,Deserialize,Clone,Debug,PartialEq,Eq)]struct Memory{prior:String,book:Book,mode:String}
fn persist(m:&Memory,p:&Path)->Res<()>{fs::create_dir_all(p)?;let db=GrafeoDB::open(p.join("grammar.grafeo"))?;let root=db.create_node_with_props(&["GrammarMemory"],[("digest",V::from(sha(&serde_json::to_vec(m)?).as_str())),("prior",V::from(m.prior.as_str())),("mode",V::from(m.mode.as_str()))])?;for(k,v)in &m.book{let n=db.create_node_with_props(&["LearnedRelation"],[("name",V::from(k.as_str())),("program",V::from(serde_json::to_string(v)?.as_str()))])?;db.create_edge(root,n,"USES_LEARNED_PROGRAM")?;}db.close()?;Ok(())}
fn cold(p:&Path)->Res<Memory>{let db=GrafeoDB::open(p.join("grammar.grafeo"))?;let s=db.session();let r=s.execute("MATCH (n:GrammarMemory) RETURN n.digest,n.prior,n.mode")?.into_rows();let (d,prior,mode)=(r[0][0].as_str().unwrap().to_owned(),r[0][1].as_str().unwrap().to_owned(),r[0][2].as_str().unwrap().to_owned());let mut book=Book::new();for r in s.execute("MATCH (n:LearnedRelation) RETURN n.name,n.program")?.into_rows(){book.insert(r[0].as_str().unwrap().into(),serde_json::from_str(r[1].as_str().unwrap())?);}let m=Memory{prior,book,mode};assert_eq!(d,sha(&serde_json::to_vec(&m)?));drop(s);db.close()?;Ok(m)}
fn predict(m:&Memory,r:&Row)->(Option<bool>,Vec<Ast>){let mut programs=vec![];for ge in match m.mode.as_str(){"strict"=>vec![false],"lower"=>vec![true],_=>vec![false,true]}{if let Some(a)=compile(&r.sentence,ge){if !programs.contains(&a){programs.push(a)}}}let vals:BTreeSet<_>=programs.iter().map(|p|p.eval(&r.structured_rep,&m.book)).collect();(if vals.len()==1{vals.first().copied()}else{None},programs)}
fn eval(m:&Memory,rows:&[Row])->Value{let(mut correct,mut answered,mut parsed)=(0,0,0);let mut details=vec![];for r in rows{let(y,p)=predict(m,r);parsed+=usize::from(!p.is_empty());if let Some(y)=y{answered+=1;correct+=usize::from(y==(r.label=="true"));}details.push(json!({"id":r.identifier,"answer":y,"gold":r.label=="true","programs":p}));}json!({"n":rows.len(),"parsed":parsed,"answered":answered,"correct":correct,"coverage":answered as f64/rows.len()as f64,"accuracy":if answered>0{correct as f64/answered as f64}else{0.0},"overall":correct as f64/rows.len()as f64,"mode":m.mode,"details":details})}
fn arg(a:&[String],k:&str,d:&str)->String{a.windows(2).find(|x|x[0]==k).map(|x|x[1].clone()).unwrap_or(d.into())}
fn main()->Res<()>{let a:Vec<_>=std::env::args().skip(1).collect();let mode=arg(&a,"--mode","eval");let memory=arg(&a,"--memory","");let p=Path::new(&memory);let out=arg(&a,"--out","report.json");
 if mode=="graph"{let (book,prior)=load_prior(Path::new(&arg(&a,"--prior","")))?;let m=Memory{prior,book,mode:arg(&a,"--quantifiers","consensus")};persist(&m,p)?;assert_eq!(m,cold(p)?);fs::write(out,serde_json::to_vec_pretty(&m)?)?;}else{let m=cold(p)?;let rows=readrows(&arg(&a,"--data",""))?;fs::write(out,serde_json::to_vec_pretty(&eval(&m,&rows))?)?;}Ok(())}
#[cfg(test)]mod tests{use super::*;#[test]fn compose(){assert!(matches!(compile("There is a tower with exactly three blocks and a yellow block at the top.",false),Some(Ast::Boxes(..))));assert!(compile("There are two blue triangles above a black circle.",false).is_some());assert!(compile("The unknowable means a yellow block.",false).is_none());}}
