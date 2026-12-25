//! Grounded human question compiler. No neural parameters, gold syntax, or
//! test-derived selection. Supplied finite grammar and typed lexical candidates;
//! lexical bindings acquired from discriminating scene/answer observations.
use grafeo::{GrafeoDB,Value as V};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},fs,path::Path};
type Res<T>=Result<T,Box<dyn std::error::Error>>;
type Book=BTreeMap<String,Value>;
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Object{id:usize,shape:String,color:String,material:String,size:String,point:[i64;3]}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Scene{objects:Vec<Object>,relations:BTreeMap<String,Vec<Vec<usize>>>}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Row{id:String,scene:u32,question:String,gold:String}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Dataset{rows:Vec<Row>,scenes:BTreeMap<u32,Scene>}
#[derive(Copy,Clone,Debug,Serialize,Deserialize,Ord,PartialOrd,Eq,PartialEq)]enum Attr{Color,Shape,Size,Material}
impl Attr{fn get(self,o:&Object)->&str{match self{Self::Color=>&o.color,Self::Shape=>&o.shape,Self::Size=>&o.size,Self::Material=>&o.material}}}
#[derive(Clone,Debug,Serialize,Deserialize,Ord,PartialOrd,Eq,PartialEq)]struct Atom{attr:Attr,value:String}
type Lexicon=BTreeMap<String,Atom>;
fn atom(a:Attr,s:&str)->Atom{Atom{attr:a,value:s.into()}}
fn labels(a:Attr)->Vec<&'static str>{match a{Attr::Color=>vec!["gray","red","blue","green","brown","purple","cyan","yellow"],Attr::Shape=>vec!["cube","sphere","cylinder"],Attr::Size=>vec!["small","large"],Attr::Material=>vec!["metal","rubber"]}}
fn base()->Lexicon{let mut b=Lexicon::new();for a in [Attr::Color,Attr::Shape,Attr::Size,Attr::Material]{for x in labels(a){b.insert(x.into(),atom(a,x));}}b}
fn aliases()->BTreeMap<String,Attr>{use Attr::*;BTreeMap::from([("ball",Shape),("block",Shape),("box",Shape),("square",Shape),("round",Shape),("circular",Shape),("cylindrical",Shape),("metallic",Material),("shiny",Material),("matte",Material),("dull",Material),("rubbery",Material),("plastic",Material),("reflective",Material),("big",Size),("tiny",Size),("little",Size),("grey",Color),("gold",Color),("golden",Color),("silver",Color),("teal",Color),("aqua",Color),("pink",Color),("orange",Color)]) .into_iter().map(|(k,v)|(k.into(),v)).collect()}
fn words(s:&str)->Vec<String>{
 let low=s.to_lowercase().replace("that's","that is").replace("what's","what is").replace("isn't","is not").replace("don't","do not").replace("aren't","are not").replace("doesn't","does not").replace("greyish","grey");
 low.split(|c:char|!c.is_alphanumeric()).filter(|x|!x.is_empty()).map(|x|match x{"cubes"=>"cube","spheres"=>"sphere","cylinders"=>"cylinder","balls"=>"ball","blocks"=>"block","boxes"=>"box","squares"=>"square","objects"=>"object","items"=>"item","things"=>"thing","shapes"=>"shape","ones"=>"one","colors"|"colours"|"colour"=>"color","materials"=>"material","sizes"=>"size","furthest"=>"farthest","smallestt"=>"smallest","larger"=>"larger","biggest"=>"largest",x=>x}.to_owned()).collect()
}
fn sw(w:&[String],p:&[&str])->bool{w.len()>=p.len()&&w.iter().zip(p).all(|(a,b)|a==b)}
fn ew(w:&[String],p:&[&str])->bool{w.len()>=p.len()&&sw(&w[w.len()-p.len()..],p)}
fn attr(s:&str)->Option<Attr>{Some(match s{"color"=>Attr::Color,"shape"=>Attr::Shape,"size"=>Attr::Size,"material"=>Attr::Material,_=>return None})}
fn generic(s:&str)->bool{matches!(s,"object"|"item"|"thing"|"shape"|"one")}
fn trim_tail(mut w:&[String])->&[String]{loop{let mut n=0;for p in [&["are","there"][..],&["is","there"],&["are","in","the","picture"],&["are","in","this","picture"],&["are","in","the","image"],&["are","in","this","image"],&["in","the","picture"],&["in","this","picture"],&["in","the","image"],&["in","this","image"],&["in","the","scene"],&["in","this","scene"],&["in","the","photo"],&["in","this","photo"],&["on","the","screen"],&["can","you","see"],&["do","you","see"],&["appear","in","this","image"],&["are","shown"],&["are","present"],&["shown"],&["present"],&["visible"]]{if ew(w,p){n=p.len();break}}if n==0{break}w=&w[..w.len()-n]}w}
#[derive(Copy,Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]enum RefMode{One,Any,All}
#[derive(Copy,Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]enum Axis{Left,Right,Front,Behind,Small,Large}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Set{filters:Vec<Filter>,extreme:Option<Axis>,head:bool,learned_attachment:bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]enum Filter{Attr(Atom,bool),Rel(String,Box<Set>,RefMode,bool),Same(Attr,Box<Set>,RefMode,bool)}
#[derive(Copy,Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]enum Cmp{Gt,Lt,Eq,Ge,Le}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]enum Query{Count(Set),Distinct(Attr,Set),Exists(Set),Number(Set,Cmp,usize),Property(Attr,Set,bool),Compare(Set,Set,Cmp),Diff(Set,Set),Choice(Set,Set,String,String),Check(Set,Set,RefMode),Equal(Attr,Set,Set,bool)}
fn rel(w:&[String])->Option<(&'static str,usize)>{
 for(p,r)in [(&["to","the","left","of"][..],"left"),(&["to","the","right","of"],"right"),(&["on","the","left","of"],"left"),(&["on","the","right","of"],"right"),(&["left","of"],"left"),(&["right","of"],"right"),(&["in","front","of"],"front"),(&["in","back","of"],"behind"),(&["behind"],"behind"),(&["larger","than"],"larger"),(&["bigger","than"],"larger"),(&["smaller","than"],"smaller")]{if sw(w,p){return Some((r,p.len()))}}None
}
fn extreme(w:&[String])->Option<(Axis,usize)>{
 for (p,r)in [(&["farthest","to","the","left"][..],Axis::Left),(&["farthest","to","the","right"],Axis::Right),(&["farthest","left"],Axis::Left),(&["farthest","right"],Axis::Right),(&["left","most"],Axis::Left),(&["right","most"],Axis::Right),(&["leftmost"],Axis::Left),(&["rightmost"],Axis::Right),(&["front","most"],Axis::Front),(&["frontmost"],Axis::Front),(&["backmost"],Axis::Behind),(&["farthest","back"],Axis::Behind),(&["farthest","behind"],Axis::Behind),(&["closest","to","the","front"],Axis::Front),(&["farthest","front"],Axis::Front),(&["farthest","to","the","back"],Axis::Behind),(&["smallest"],Axis::Small),(&["largest"],Axis::Large)]{if sw(w,p){return Some((r,p.len()))}}None
}
fn refmode(w:&[String])->RefMode{if sw(w,&["all"]){RefMode::All}else if sw(w,&["any"]){RefMode::Any}else{RefMode::One}}
fn parse_set(w:&[String],lex:&Lexicon,rule:&Value,depth:usize)->Option<Set>{
 if depth>7{return None}let w=trim_tail(w);if w.is_empty(){return None}
 let mut s=Set{filters:vec![],extreme:None,head:false,learned_attachment:false};let mut i=0;let mut neg=false;let mut marked=false;let mut other=false;let mut generic_count=0;
 while i<w.len(){let rest=&w[i..];let t=w[i].as_str();
  if matches!(t,"that"|"which"){if !s.head||rule["head"]!="Previous"||rule["scope"]!="Restrict"||rule["relative"]!="FollowingPredicate"{return None}marked=true;s.learned_attachment=true;i+=1;continue}
  // Object-relative gap: 'the object that the cube is left of'.
  if marked&&rule["direction"]=="GapAware"{
   for j in i+1..w.len(){if let Some((r,n))=rel(&w[j..]){if j+n==w.len(){let mut end=j;while end>i&&matches!(w[end-1].as_str(),"is"|"are"){end-=1}if let Some(reference)=parse_set(&w[i..end],lex,rule,depth+1){if reference.head{s.filters.push(Filter::Rel(r.into(),Box::new(reference),refmode(&w[i..end]),true));return Some(s)}}}}}
  }
  if let Some((r,n))=rel(rest){
   if neg{return None}let tail=&w[i+n..];let mut end=w.len();
   // Conjoined relational suffix applies to the same head only when
   // it explicitly begins another relation, not another noun phrase.
   for j in i+n+1..w.len(){if w[j]=="and"&&rel(&w[j+1..]).is_some(){end=j;break}}
   let reference=parse_set(&w[i+n..end],lex,rule,depth+1)?;
   if !reference.head{return None}
   s.filters.push(Filter::Rel(r.into(),Box::new(reference),refmode(tail),false));i=end;marked=false;continue
  }
  if let Some((rank,n))=extreme(rest){if neg||s.extreme.is_some()||(s.head&&w.get(i+n).is_some_and(|x|matches!(x.as_str(),"the"|"a"|"an"))){return None}s.extreme=Some(rank);i+=n;continue}
  if matches!(t,"same"|"different"){
   let different=t=="different";let mut attrs=vec![];let mut j=i+1;
   while j<w.len(){if let Some(a)=attr(&w[j]){attrs.push(a);j+=1;if w.get(j).is_some_and(|x|x=="and"){j+=1;continue}else{break}}else{return None}}
   if attrs.is_empty()||!w.get(j).is_some_and(|x|matches!(x.as_str(),"as"|"than"|"from")){return None}
   let reference=parse_set(&w[j+1..],lex,rule,depth+1)?;if !reference.head{return None}let q=refmode(&w[j+1..]);
   for a in attrs{s.filters.push(Filter::Same(a,Box::new(reference.clone()),q,different^neg));}return Some(s)
  }
  if t=="not"{if neg{return None}neg=true;i+=1;continue}
  if t=="non"{neg=true;i+=1;continue}
  if let Some(a)=lex.get(t){
   if a.attr==Attr::Shape&&!neg{s.head=true}
   if !neg&&s.filters.iter().any(|f|matches!(f,Filter::Attr(b,false) if b.attr==a.attr&&b.value!=a.value)){return None}
   s.filters.push(Filter::Attr(a.clone(),neg));neg=false;i+=1;continue
  }
  if generic(t){if neg{return None}generic_count+=1;if generic_count>1{return None}s.head=true;i+=1;continue}
  if t=="other"{other=true;i+=1;continue}
  if matches!(t,"the"|"a"|"an"|"any"|"all"|"of"|"and"|"is"|"are"|"do"|"does"|"have"|"has"|"made"|"out"|"like"|"shaped"|"being"|"with"){i+=1;continue}
  // A relative directional word at the end must have been bound by
  // the learned object-gap production above. No generic fallback.
  return None
 }
 if neg||(other&&!s.filters.iter().any(|f|matches!(f,Filter::Rel(..)|Filter::Same(..))))||(!s.head&&s.filters.is_empty()&&s.extreme.is_none()){None}else{Some(s)}
}
fn number(s:&str)->Option<usize>{s.parse().ok().or(match s{"zero"=>Some(0),"one"=>Some(1),"two"=>Some(2),"three"=>Some(3),"four"=>Some(4),"five"=>Some(5),"six"=>Some(6),"seven"=>Some(7),"eight"=>Some(8),"nine"=>Some(9),"ten"=>Some(10),_=>None})}
fn choices(a:&Set,b:&Set)->Option<(String,String)>{
 let aa:Vec<_>=a.filters.iter().filter_map(|x|if let Filter::Attr(a,false)=x{Some(a)}else{None}).collect();let bb:Vec<_>=b.filters.iter().filter_map(|x|if let Filter::Attr(a,false)=x{Some(a)}else{None}).collect();
 let mut pairs=vec![];for x in &aa{for y in &bb{if x.attr==y.attr&&x.value!=y.value{pairs.push((x.value.clone(),y.value.clone()))}}}if pairs.len()==1{Some(pairs.remove(0))}else{None}
}
fn strip_number_of(w:&[String])->&[String]{for p in [&["the","number","of"][..],&["number","of"],&["that","of"]]{if sw(w,p){return &w[p.len()..]}}w}
fn compare(w:&[String],lex:&Lexicon,rule:&Value)->Option<Query>{
 for j in 1..w.len(){let q=&w[j..];let (cmp,n,choice)=if sw(q,&["than"]){(Cmp::Gt,1,false)}else if sw(q,&["or"]){(Cmp::Gt,1,true)}else if sw(q,&["greater","than"]){(Cmp::Gt,2,false)}else if sw(q,&["more","than"]){(Cmp::Gt,2,false)}else if sw(q,&["less","than"])||sw(q,&["fewer","than"]){(Cmp::Lt,2,false)}else if sw(q,&["equal","to"]){(Cmp::Eq,2,false)}else if sw(q,&["as","many","as"]){(Cmp::Eq,3,false)}else{continue};
  let a=parse_set(trim_tail(strip_number_of(&w[..j])),lex,rule,0)?;let mut b=parse_set(strip_number_of(&w[j+n..]),lex,rule,0)?;
  let mut a=a;
  // Parallel adjective ellipsis: 'more purple or green cubes'. Only
  // transfer the unambiguous other typed head/attributes.
  if !a.head&&b.head{for f in &b.filters{if let Filter::Attr(at,false)=f{if !a.filters.iter().any(|g|matches!(g,Filter::Attr(x,_) if x.attr==at.attr)){a.filters.push(f.clone())}}}a.head=true}
  else if a.head&&!b.head{for f in &a.filters{if let Filter::Attr(at,false)=f{if !b.filters.iter().any(|g|matches!(g,Filter::Attr(x,_) if x.attr==at.attr)){b.filters.push(f.clone())}}}b.head=true}
  return if choice{let(x,y)=choices(&a,&b)?;Some(Query::Choice(a,b,x,y))}else{Some(Query::Compare(a,b,cmp))}
 }None
}
fn compile(question:&str,lex:&Lexicon,rule:&Value)->Vec<Query>{
 let v=words(question);let w=trim_tail(&v);if w.is_empty(){return vec![]}let mut out=vec![];
 let set=|x:&[String]|parse_set(x,lex,rule,0);
 let count_prefix=[&["how","many"][..],&["what","number","of"],&["what","number"],&["what","is","the","number","of"]];
 for p in count_prefix{if sw(w,p){
  let x=&w[p.len()..];if sw(x,&["more"]){if let Some(Query::Compare(a,b,_))=compare(&x[1..],lex,rule){out.push(Query::Diff(a,b));}return out}
  if sw(x,&["different"]){if let Some(a)=x.get(1).and_then(|x|attr(x)){let rest=&x[2..];let s=if rest.is_empty(){Some(Set{filters:vec![],extreme:None,head:true,learned_attachment:false})}else{set(rest)};if let Some(s)=s{out.push(Query::Distinct(a,s))}return out}}
  if let Some(s)=set(x){out.push(Query::Count(s))}return out
 }}
 // Wh-property, including "what is the color of ..." and "what shape object is ...".
 if matches!(w[0].as_str(),"what"|"which"){
  let mut a=None;let mut start=1;let mut unique=true;
  if let Some(x)=w.get(1).and_then(|x|attr(x)){a=Some(x);start=2;
   if w.get(start).is_some_and(|x|generic(x)){start+=1}
   if w.get(start).is_some_and(|x|matches!(x.as_str(),"is"|"are")){unique=w[start]=="is";start+=1}
  }else if sw(w,&["what","is","the"]){if let Some(x)=w.get(3).and_then(|x|attr(x)){if w.get(4).is_some_and(|x|x=="of"){a=Some(x);start=5}}}
  else if matches!(w.get(1).map(String::as_str),Some("object"|"item"|"thing")){a=Some(Attr::Shape);start=2;if w.get(2).is_some_and(|x|x=="is"){start=3}}
  if let Some(a)=a{if let Some(s)=set(&w[start..]){out.push(Query::Property(a,s,unique))}return out}
  for p in [&["made","of"][..],&["made","out","of"]]{if ew(w,p)&&sw(w,&["what","is"]){if let Some(s)=set(&w[2..w.len()-p.len()]){out.push(Query::Property(Attr::Material,s,true))}return out}}
 }
 if sw(w,&["is","there"])||sw(w,&["are","there"]){
  let mut x=&w[2..];if sw(x,&["more","than"])||sw(x,&["fewer","than"])||sw(x,&["less","than"])||sw(x,&["at","least"])||sw(x,&["at","most"]){
   let c=match x[0].as_str(){"more"=>Cmp::Gt,"less"|"fewer"=>Cmp::Lt,_=>if x[1]=="least"{Cmp::Ge}else{Cmp::Le}};
   if let Some(n)=x.get(2).and_then(|s|number(s)){if let Some(s)=set(&x[3..]){out.push(Query::Number(s,c,n))}return out}
  }
  if sw(x,&["more"])||sw(x,&["fewer"])||sw(x,&["less"]){if let Some(mut q)=compare(&x[1..],lex,rule){if x[0]!="more"{if let Query::Compare(_,_,c)=&mut q{*c=Cmp::Lt}}out.push(q)}return out}
  if sw(x,&["exactly"]){x=&x[1..]}
  if let Some(n)=x.first().and_then(|s|number(s)){if let Some(s)=set(&x[1..]){out.push(Query::Number(s,Cmp::Eq,n))}return out}
  if let Some(s)=set(x){out.push(Query::Exists(s))}return out
 }
 if sw(w,&["is","the","number","of"])||sw(w,&["are","the","number","of"])||sw(w,&["do","the","number","of"]){if let Some(q)=compare(&w[1..],lex,rule){out.push(q)}return out}
 if sw(w,&["are","any"]){if let Some(s)=set(&w[2..]){out.push(Query::Exists(s))}return out}
 if matches!(w[0].as_str(),"is"|"are"|"does"|"do"){
  let mut x=&w[1..];let all=sw(x,&["all"]);if all{x=&x[1..]}let mode=if all{RefMode::All}else if w[0]=="is"||w[0]=="does"{RefMode::One}else{RefMode::All};
  // Locate the predicate boundary. A candidate head must be nominal;
  // no arbitrary token deletion. Multiple legal readings use consensus.
  for j in 1..x.len(){
   let Some(a)=set(&x[..j])else{continue};if !a.head{continue}
   let b=&x[j..];let mut off=0;while off<b.len()&&matches!(b[off].as_str(),"the"|"have"|"has"|"is"|"are"|"of"){off+=1}
   if off>=b.len(){continue}
   if matches!(b[off].as_str(),"same"|"different")&&off+3<b.len(){if let Some(at)=attr(&b[off+1]){if matches!(b[off+2].as_str(),"as"|"than"|"from"){if let Some(b)=set(&b[off+3..]){out.push(Query::Equal(at,a,b,x[j+off]=="different"));continue}}}}
   if let Some(p)=set(b){if !p.head||p.filters.iter().any(|z|matches!(z,Filter::Same(..)|Filter::Rel(..))) {out.push(Query::Check(a,p,mode))}}
  }
 }
 out.sort_by_key(|x|serde_json::to_string(x).unwrap());out.dedup();out
}
#[derive(Default,Clone,Debug,Serialize,Deserialize)]struct Calls{learned_relation:usize,relation_disagreement:usize,learned_relative_sets:usize}
fn ast_num(v:&Value,args:&[[i64;3]],book:&Book)->i64{let(k,x)=v.as_object().unwrap().iter().next().unwrap();match k.as_str(){
 "Read"=>args[x[0].as_u64().unwrap()as usize][x[1].as_u64().unwrap()as usize],"Const"=>x.as_i64().unwrap(),"Abs"=>ast_num(x,args,book).abs(),
 "Add"=>ast_num(&x[0],args,book)+ast_num(&x[1],args,book),"Sub"=>ast_num(&x[0],args,book)-ast_num(&x[1],args,book),"Min"=>ast_num(&x[0],args,book).min(ast_num(&x[1],args,book)),"Max"=>ast_num(&x[0],args,book).max(ast_num(&x[1],args,book)),
 "Call"=>{let a:Vec<_>=x[1].as_array().unwrap().iter().map(|i|args[i.as_u64().unwrap()as usize]).collect();ast(&book[x[0].as_str().unwrap()],&a,book)},_=>panic!("numeric AST {k}")}}
fn ast_bool(v:&Value,args:&[[i64;3]],book:&Book)->bool{let(k,x)=v.as_object().unwrap().iter().next().unwrap();match k.as_str(){
 "Lt"=>ast_num(&x[0],args,book)<ast_num(&x[1],args,book),"Eq"=>ast_num(&x[0],args,book)==ast_num(&x[1],args,book),"And"=>ast_bool(&x[0],args,book)&&ast_bool(&x[1],args,book),"Or"=>ast_bool(&x[0],args,book)||ast_bool(&x[1],args,book),
 "Call"=>{let a:Vec<_>=x[1].as_array().unwrap().iter().map(|i|args[i.as_u64().unwrap()as usize]).collect();ast(&book[x[0].as_str().unwrap()],&a,book)!=0},_=>panic!("bool AST {k}")}}
fn ast(v:&Value,args:&[[i64;3]],b:&Book)->i64{if let Some(x)=v.get("Numeric"){ast_num(x,args,b)}else{i64::from(ast_bool(&v["Boolean"],args,b))}}
fn relation(a:usize,z:usize,r:&str,scene:&Scene,book:&Book,c:&mut Calls)->Option<bool>{
 if a==z{return Some(false)}let mut p=scene.objects[a].point;let mut q=scene.objects[z].point;
 let (name,observed)=match r{
  "left"=>{p[0]+=200000;("left of",Some(scene.relations["left"][z].contains(&a)))},
  "right"=>{std::mem::swap(&mut p,&mut q);p[0]+=200000;("left of",Some(scene.relations["right"][z].contains(&a)))},
  "front"=>{p[1]+=200000;("above",Some(scene.relations["front"][z].contains(&a)))},
  "behind"=>{std::mem::swap(&mut p,&mut q);p[1]+=200000;("above",Some(scene.relations["behind"][z].contains(&a)))},
  "larger"=>("larger than",None),"smaller"=>{std::mem::swap(&mut p,&mut q);("larger than",None)},_=>return None};
 c.learned_relation+=1;let b=ast(book.get(name)?,&[p,q],book)!=0;
 if observed.is_some_and(|v|v!=b){c.relation_disagreement+=1;None}else{Some(b)}
}
fn resolve(s:&Set,scene:&Scene,book:&Book,c:&mut Calls)->Option<Vec<usize>>{
 if s.learned_attachment{c.learned_relative_sets+=1;}
 let mut ids:Vec<usize>=(0..scene.objects.len()).collect();
 for f in &s.filters{
  match f{
   Filter::Attr(a,neg)=>ids.retain(|i|(a.attr.get(&scene.objects[*i])==a.value)^neg),
   Filter::Rel(r,ref_s,q,reverse)=>{
    let rr=resolve(ref_s,scene,book,c)?;if rr.is_empty()||(*q==RefMode::One&&rr.len()!=1){return None}
    let mut next=vec![];for i in ids{let mut values=vec![];for &j in &rr{values.push(if *reverse{relation(j,i,r,scene,book,c)?}else{relation(i,j,r,scene,book,c)?})}if if *q==RefMode::All{values.iter().all(|v|*v)}else{values.iter().any(|v|*v)}{next.push(i)}}ids=next;
   }
   Filter::Same(a,s,q,neg)=>{
    let rr=resolve(s,scene,book,c)?;if rr.is_empty()||(*q==RefMode::One&&rr.len()!=1){return None}
    ids.retain(|&i|{let v=rr.iter().filter(|&&j|i!=j).map(|&j|(a.get(&scene.objects[i])==a.get(&scene.objects[j]))^neg);if rr.contains(&i){return false}if *q==RefMode::All{v.clone().all(|x|x)}else{v.clone().any(|x|x)}})
   }
  }
 }
 if let Some(rank)=s.extreme{
  let key=|i:usize|{let p=scene.objects[i].point;match rank{Axis::Left=>p[0],Axis::Right=>-p[0],Axis::Front=>p[1],Axis::Behind=>-p[1],Axis::Small=>p[2],Axis::Large=>-p[2]}};
  let min=ids.iter().map(|&i|key(i)).min()?;ids.retain(|&i|key(i)==min);
 }Some(ids)
}
fn yes(x:bool)->Option<String>{Some(if x{"yes"}else{"no"}.into())}
fn cmp(a:usize,b:usize,c:Cmp)->bool{match c{Cmp::Gt=>a>b,Cmp::Lt=>a<b,Cmp::Eq=>a==b,Cmp::Ge=>a>=b,Cmp::Le=>a<=b}}
fn query(q:&Query,s:&Scene,b:&Book,c:&mut Calls)->Option<String>{
 match q{
  Query::Count(x)=>Some(resolve(x,s,b,c)?.len().to_string()),
  Query::Distinct(a,x)=>Some(resolve(x,s,b,c)?.iter().map(|i|a.get(&s.objects[*i])).collect::<BTreeSet<_>>().len().to_string()),
  Query::Exists(x)=>yes(!resolve(x,s,b,c)?.is_empty()),
  Query::Number(x,op,n)=>yes(cmp(resolve(x,s,b,c)?.len(),*n,*op)),
  Query::Property(a,x,unique)=>{let r=resolve(x,s,b,c)?;if r.is_empty()||(*unique&&r.len()!=1){return None}let set:BTreeSet<_>=r.iter().map(|i|a.get(&s.objects[*i])).collect();if set.len()==1{Some(set.first().unwrap().to_string())}else{None}},
  Query::Compare(x,y,op)=>yes(cmp(resolve(x,s,b,c)?.len(),resolve(y,s,b,c)?.len(),*op)),
  Query::Diff(x,y)=>{let a=resolve(x,s,b,c)?.len();let b=resolve(y,s,b,c)?.len();Some(a.saturating_sub(b).to_string())},
  Query::Choice(x,y,a,z)=>{let i=resolve(x,s,b,c)?.len();let j=resolve(y,s,b,c)?.len();if i==j{None}else{Some(if i>j{a.clone()}else{z.clone()})}},
  Query::Check(x,y,mode)=>{let r=resolve(x,s,b,c)?;if r.is_empty()||(*mode==RefMode::One&&r.len()!=1){return None}let pred=resolve(y,s,b,c)?;yes(if *mode==RefMode::Any{r.iter().any(|i|pred.contains(i))}else{r.iter().all(|i|pred.contains(i))})},
  Query::Equal(a,x,y,neg)=>{let x=resolve(x,s,b,c)?;let y=resolve(y,s,b,c)?;if x.len()!=1||y.len()!=1{return None}yes((a.get(&s.objects[x[0]])==a.get(&s.objects[y[0]]))^neg)}
 }
}
fn predict(row:&Row,scene:&Scene,lex:&Lexicon,rule:&Value,book:&Book,c:&mut Calls)->(Option<String>,Vec<Query>){
 let q=compile(&row.question,lex,rule);if q.is_empty(){return(None,q)}
 let a:Vec<_>=q.iter().map(|p|query(p,scene,book,c)).collect();let result=if a.iter().all(|x|x==&a[0]){a[0].clone()}else{None};(result,q)
}
fn sha(x:&[u8])->String{format!("{:x}",Sha256::digest(x))}
fn load_prior(p:&Path)->Res<(String,Book,Value)>{
 let db=GrafeoDB::open(p.join("attachment.grafeo"))?;let s=db.session();let d=s.execute("MATCH (n:GrammarMemory) RETURN n.digest")?.into_rows()[0][0].as_str().unwrap().to_owned();assert_eq!(d,fs::read_to_string(p.join("digest.txt"))?);
 let mut b=Book::new();for r in s.execute("MATCH (n:PriorRelation) RETURN n.name,n.program")?.into_rows(){b.insert(r[0].as_str().unwrap().into(),serde_json::from_str(r[1].as_str().unwrap())?);}
 let rr=s.execute("MATCH (n:LearnedGrammarRule) RETURN n.program")?.into_rows();assert_eq!(rr.len(),1);let rule=serde_json::from_str(rr[0][0].as_str().unwrap())?;
 drop(s);db.close()?;Ok((d,b,rule))
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Observation{word:String,round:usize,id:String,scene:u32,question:String,gold:String,context:Lexicon,predictions:BTreeMap<String,Option<String>>,programs:BTreeMap<String,Vec<Query>>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Binding{atom:Atom,round:usize,support:usize,contradiction:usize,runner_up:usize}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Memory{prior:String,rule:Value,book:Book,bindings:BTreeMap<String,Binding>,evidence:Vec<Observation>,training_sha:String}
fn learn(rows:&Dataset,prior:String,rule:Value,book:Book,training_sha:String)->Memory{
 let mut known=base();let groups=aliases();let mut evidence=vec![];let mut bindings:BTreeMap<String,Binding>=BTreeMap::new();
 // Two discrete acquisition passes. The second can use earlier accepted
 // meanings as context, but no binding is inferred from frequency alone.
 for round in 1..=2{
  let mut seen=BTreeSet::new();let begin=evidence.len();
  for row in &rows.rows{
   let v=words(&row.question);let unknown:BTreeSet<_>=v.iter().filter(|x|groups.contains_key(*x)&&!known.contains_key(*x)).cloned().collect();if unknown.len()!=1{continue}let word=unknown.into_iter().next().unwrap();
   let context:Lexicon=v.iter().filter(|x|groups.contains_key(*x)&&known.contains_key(*x)).map(|k|(k.clone(),known[k].clone())).collect();
   // Second pass records only newly interpretable contexts, not duplicate
   // evidence from the first pass under a different round number.
   if round==2&&context.is_empty(){continue}
   let a=groups[&word];let mut predictions=BTreeMap::new();let mut programs=BTreeMap::new();
   for v in labels(a){let mut l=known.clone();l.insert(word.clone(),atom(a,v));let (r,p)=predict(row,&rows.scenes[&row.scene],&l,&rule,&book,&mut Calls::default());predictions.insert(v.into(),r);programs.insert(v.into(),p);}
   let outcomes:BTreeSet<_>=predictions.values().filter_map(Clone::clone).collect();if outcomes.len()<2||!outcomes.contains(&row.gold){continue}
   if !seen.insert((word.clone(),row.scene)){continue}
   evidence.push(Observation{word,round,id:row.id.clone(),scene:row.scene,question:row.question.clone(),gold:row.gold.clone(),context,predictions,programs});
  }
  for (word,a)in &groups{
   if known.contains_key(word){continue}
   let ev:Vec<_>=evidence.iter().filter(|x|x.word==*word).collect();let mut scores=vec![];
   for v in labels(*a){let (mut support,mut contradiction)=(0,0);let mut unique=BTreeSet::new();for e in &ev{if !unique.insert(e.scene){continue}if let Some(answer)=&e.predictions[v]{if answer==&e.gold{support+=1}else{contradiction+=1}}}scores.push((support,contradiction,v));}
   scores.sort_by(|x,y|y.0.cmp(&x.0).then(x.1.cmp(&y.1)));
   let (s,c,v)=scores[0];let runner=scores[1].0;
   if s>=5&&s*5>=(s+c)*4&&s>=runner+3{bindings.insert(word.clone(),Binding{atom:atom(*a,v),round,support:s,contradiction:c,runner_up:runner});}
  }
  for (word,b)in &bindings{known.insert(word.clone(),b.atom.clone());}
  if evidence.len()==begin{break}
 }
 Memory{prior,rule,book,bindings,evidence,training_sha}
}
fn digest(m:&Memory)->String{sha(&serde_json::to_vec(m).unwrap())}
fn persist(m:&Memory,p:&Path)->Res<()>{
 fs::create_dir_all(p)?;let db=GrafeoDB::open(p.join("human.grafeo"))?;
 let root=db.create_node_with_props(&["HumanGrammarMemory"],[("digest",V::from(digest(m).as_str())),("meta",V::from(serde_json::to_string(&(&m.prior,&m.rule,&m.training_sha))?.as_str()))])?;
 for(k,v)in &m.book{let n=db.create_node_with_props(&["PriorRelation"],[("name",V::from(k.as_str())),("program",V::from(serde_json::to_string(v)?.as_str()))])?;db.create_edge(root,n,"USES_PRIOR_PROGRAM")?;}
 let mut bind=BTreeMap::new();for(k,v)in &m.bindings{let n=db.create_node_with_props(&["LexicalBinding"],[("word",V::from(k.as_str())),("record",V::from(serde_json::to_string(v)?.as_str()))])?;db.create_edge(root,n,"LEARNED_BINDING")?;bind.insert(k,n);}
 for(i,e)in m.evidence.iter().enumerate(){let n=db.create_node_with_props(&["SceneEvidence"],[("idx",V::from(i as i64)),("record",V::from(serde_json::to_string(e)?.as_str()))])?;db.create_edge(root,n,"MEASURED_EVIDENCE")?;if let Some(&v)=bind.get(&e.word){db.create_edge(v,n,"TESTED_BY")?;}}
 db.close()?;fs::write(p.join("digest.txt"),digest(m))?;Ok(())
}
fn cold(p:&Path)->Res<Memory>{
 let db=GrafeoDB::open(p.join("human.grafeo"))?;let s=db.session();
 let rr=s.execute("MATCH (n:HumanGrammarMemory) RETURN n.digest,n.meta")?.into_rows();let d=rr[0][0].as_str().unwrap().to_owned();let (prior,rule,training_sha)=serde_json::from_str(rr[0][1].as_str().unwrap())?;
 let mut book=Book::new();let mut bindings=BTreeMap::new();let mut ev=BTreeMap::new();
 for r in s.execute("MATCH (n:PriorRelation) RETURN n.name,n.program")?.into_rows(){book.insert(r[0].as_str().unwrap().into(),serde_json::from_str(r[1].as_str().unwrap())?);}
 for r in s.execute("MATCH (n:LexicalBinding) RETURN n.word,n.record")?.into_rows(){bindings.insert(r[0].as_str().unwrap().into(),serde_json::from_str(r[1].as_str().unwrap())?);}
 for r in s.execute("MATCH (n:SceneEvidence) RETURN n.idx,n.record")?.into_rows(){ev.insert(r[0].as_int64().unwrap(),serde_json::from_str(r[1].as_str().unwrap())?);}
 let m=Memory{prior,rule,book,bindings,evidence:ev.into_values().collect(),training_sha};drop(s);db.close()?;assert_eq!(d,digest(&m));assert_eq!(d,fs::read_to_string(p.join("digest.txt"))?);Ok(m)
}
fn evaluate(m:&Memory,ds:&Dataset)->Value{
 let mut result=BTreeMap::new();let mut details=vec![];
 for (name,use_learned)in [("learned",true),("no_alias_learning",false)]{
  let mut l=base();if use_learned{for(k,v)in &m.bindings{l.insert(k.clone(),v.atom.clone());}}
  let mut c=Calls::default();let (mut correct,mut answered,mut parsed)=(0,0,0);
  for r in &ds.rows{let (a,p)=predict(r,&ds.scenes[&r.scene],&l,&m.rule,&m.book,&mut c);if a.is_some(){answered+=1}if a.as_deref()==Some(&r.gold){correct+=1}if !p.is_empty(){parsed+=1}if use_learned{details.push(json!({"id":r.id,"scene":r.scene,"question":r.question,"gold":r.gold,"prediction":a,"programs":p}));}}
  result.insert(name,json!({"total":ds.rows.len(),"correct":correct,"answered":answered,"parsed":parsed,"calls":c}));
 }json!({"metrics":result,"details":details,"digest":digest(m),"prior":m.prior,"bindings":m.bindings})
}
fn arg(a:&[String],k:&str,d:&str)->String{a.windows(2).find(|x|x[0]==k).map(|x|x[1].clone()).unwrap_or(d.into())}
fn main()->Res<()>{let a:Vec<String>=std::env::args().skip(1).collect();let mode=arg(&a,"--mode","eval");let memory=arg(&a,"--memory","");let p=Path::new(&memory);let out=arg(&a,"--out","report.json");
 if mode=="learn"{let raw=fs::read(arg(&a,"--data",""))?;let ds:Dataset=serde_json::from_slice(&raw)?;let (prior,book,rule)=load_prior(Path::new(&arg(&a,"--prior","")))?;let m=learn(&ds,prior,rule,book,sha(&raw));persist(&m,p)?;assert_eq!(m,cold(p)?);fs::write(out,serde_json::to_vec_pretty(&json!({"digest":digest(&m),"bindings":m.bindings,"evidence":m.evidence.len(),"prior":m.prior,"training_rows":ds.rows.len()}))?)?}
 else if mode=="audit"{fs::write(out,serde_json::to_vec_pretty(&cold(p)?)?)?}
 else{let m=cold(p)?;let ds:Dataset=serde_json::from_slice(&fs::read(arg(&a,"--data",""))?)?;fs::write(out,serde_json::to_vec_pretty(&evaluate(&m,&ds))?)?}Ok(())
}
#[cfg(test)]mod tests{use super::*;#[test]fn basic_queries(){let l=base();let r=json!({"head":"Previous","scope":"Restrict","relative":"FollowingPredicate","direction":"GapAware"});assert!(matches!(compile("How many red cubes are there?",&l,&r)[0],Query::Count(_)));assert!(matches!(compile("What color is the sphere behind the cube?",&l,&r)[0],Query::Property(..)));assert!(compile("What shape is being reflected in the cube?",&l,&r).is_empty());assert!(compile("How many balls?",&l,&r).is_empty());}}
