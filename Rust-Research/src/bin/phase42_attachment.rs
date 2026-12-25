//! Counterexample-guided grammar induction: acquire a relative-clause binding
//! policy from unparsed utterances + grounded feedback. No learned semantic
//! weights; finite typed lexical/semantic hypothesis language is supplied.
use grafeo::{GrafeoDB,Value as V};
use serde::{Deserialize,Serialize};use serde_json::{json,Value};use sha2::{Sha256,Digest};
use std::{collections::{BTreeMap,BTreeSet},fs,path::Path,io::{BufRead,BufReader,Write},process::{Child,ChildStdin,ChildStdout,Command,Stdio}};
type Res<T>=Result<T,Box<dyn std::error::Error>>;type Book=BTreeMap<String,Value>;
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Object{id:usize,shape:String,color:Option<String>,point:Option<[i64;3]>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Obs{id:String,sentence:String,objects:Vec<Object>}
#[derive(Copy,Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]enum Truth{False,True,Unknown}
impl Truth{fn code(self)->u8{match self{Self::False=>0,Self::True=>1,Self::Unknown=>2}}fn from(x:u8)->Self{match x{0=>Self::False,1=>Self::True,2=>Self::Unknown,_=>panic!("truth")}}fn not(self)->Self{match self{Self::True=>Self::False,Self::False=>Self::True,Self::Unknown=>Self::Unknown}}fn and(self,b:Self)->Self{if self==Self::False||b==Self::False{Self::False}else if self==Self::True&&b==Self::True{Self::True}else{Self::Unknown}}fn or(self,b:Self)->Self{self.not().and(b.not()).not()}}
fn any(it:impl Iterator<Item=Truth>)->Truth{it.fold(Truth::False,Truth::or)}
fn all(it:impl Iterator<Item=Truth>)->Truth{it.fold(Truth::True,Truth::and)}
#[derive(Copy,Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]enum Quant{Every,Some,No}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Lex{quant:Quant,nouns:[String;2],noun_pos:[usize;2],color:String,color_pos:usize,relation:String,rel_pos:usize,marker_pos:usize}
// Lexical grounding supplied from earlier phases. Identify typed slots and
// positions, without a relative-clause production or binding annotation.
fn lex(s:&str)->Option<Lex>{
 let words:Vec<String>=s.to_lowercase().split(|c:char|!c.is_alphabetic()).filter(|w|!w.is_empty()).map(str::to_owned).collect();
 let mut quant=None;let mut nouns=vec![];let mut color=None;let mut relation=None;let mut marker=None;let mut i=0;
 while i<words.len(){let w=words[i].as_str();match w{
 "every"|"some"|"no" if quant.is_none()=>quant=Some(match w{"every"=>Quant::Every,"some"=>Quant::Some,_=>Quant::No}),
 "square"|"circle"|"triangle"|"hexagon"|"diamond"=>nouns.push((w.to_owned(),i)),
 "red"|"blue"|"yellow"|"green"|"purple"=>{if color.is_some(){return None}color=Some((w.to_owned(),i))},
 "that"|"which"=>{if marker.is_some(){return None}marker=Some(i)},
 "touches"|"touching"=>{if relation.is_some(){return None}relation=Some(("next to".into(),i))},
 "next" if words.get(i+1).is_some_and(|x|x=="to")=>{if relation.is_some(){return None}relation=Some(("next to".into(),i));i+=1},
 "above"=>{if relation.is_some(){return None}relation=Some(("above".into(),i))},
 "left" if words.get(i+1).is_some_and(|x|x=="of")=>{if relation.is_some(){return None}relation=Some(("left of".into(),i));i+=1},
 "larger" if words.get(i+1).is_some_and(|x|x=="than")=>{if relation.is_some(){return None}relation=Some(("larger than".into(),i));i+=1},
 "a"|"an"|"is"|"are"|"the"|"lies"|"to"=>{},
 _=>return None,
 }i+=1}
 if nouns.len()!=2{return None}let(c,cp)=color?;let(r,rp)=relation?;
 Some(Lex{quant:quant?,nouns:[nouns[0].0.clone(),nouns[1].0.clone()],noun_pos:[nouns[0].1,nouns[1].1],color:c,color_pos:cp,relation:r,rel_pos:rp,marker_pos:marker?})
}
#[derive(Copy,Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]enum Head{Previous,Next,First,Last,OtherPrevious}
#[derive(Copy,Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]enum Relative{FollowingPredicate,AlwaysRelation,AlwaysColor,OtherFollowing}
#[derive(Copy,Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]enum Direction{MentionOrder,Reverse,GapAware,OtherGapAware}
#[derive(Copy,Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]enum Scope{Restrict,Assert}
#[derive(Copy,Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]struct Rule{head:Head,relative:Relative,direction:Direction,scope:Scope}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Compiled{head:usize,relative_relation:bool,reverse:bool,restrict:bool,quant:Quant,nouns:[String;2],color:String,relation:String}
impl Rule{fn compile(self,l:&Lex)->Option<Compiled>{
 let prev=l.noun_pos.iter().enumerate().filter(|(_,p)|**p<l.marker_pos).max_by_key(|(_,p)|*p).map(|(i,_)|i);
 let next=l.noun_pos.iter().enumerate().filter(|(_,p)|**p>l.marker_pos).min_by_key(|(_,p)|*p).map(|(i,_)|i);
 let head=match self.head{Head::Previous=>prev?,Head::Next=>next?,Head::First=>0,Head::Last=>1,Head::OtherPrevious=>1-prev?};
 let follows_relation=if l.rel_pos>l.marker_pos&&l.color_pos>l.marker_pos{l.rel_pos<l.color_pos}else if l.rel_pos>l.marker_pos{true}else if l.color_pos>l.marker_pos{false}else{return None};
 let relative_relation=match self.relative{Relative::FollowingPredicate=>follows_relation,Relative::AlwaysRelation=>true,Relative::AlwaysColor=>false,Relative::OtherFollowing=>!follows_relation};
 let gap=relative_relation&&head==0&&l.noun_pos[1]<l.rel_pos;
 let reverse=match self.direction{Direction::MentionOrder=>false,Direction::Reverse=>true,Direction::GapAware=>gap,Direction::OtherGapAware=>!gap};
 Some(Compiled{head,relative_relation,reverse,restrict:self.scope==Scope::Restrict,quant:l.quant,nouns:l.nouns.clone(),color:l.color.clone(),relation:l.relation.clone()})
}}
fn hypotheses()->Vec<Rule>{let mut r=vec![];for head in [Head::Previous,Head::Next,Head::First,Head::Last,Head::OtherPrevious]{for relative in [Relative::FollowingPredicate,Relative::AlwaysRelation,Relative::AlwaysColor,Relative::OtherFollowing]{for direction in [Direction::MentionOrder,Direction::Reverse,Direction::GapAware,Direction::OtherGapAware]{for scope in [Scope::Restrict,Scope::Assert]{r.push(Rule{head,relative,direction,scope})}}}}r}
fn eval_num(v:&Value,args:&[[i64;3]],book:&Book)->i64{let(k,x)=v.as_object().unwrap().iter().next().unwrap();match k.as_str(){
 "Read"=>args[x[0].as_u64().unwrap()as usize][x[1].as_u64().unwrap()as usize],"Const"=>x.as_i64().unwrap(),"Abs"=>eval_num(x,args,book).abs(),
 "Sub"=>eval_num(&x[0],args,book)-eval_num(&x[1],args,book),"Add"=>eval_num(&x[0],args,book)+eval_num(&x[1],args,book),"Min"=>eval_num(&x[0],args,book).min(eval_num(&x[1],args,book)),"Max"=>eval_num(&x[0],args,book).max(eval_num(&x[1],args,book)),
 "Call"=>{let a:Vec<_>=x[1].as_array().unwrap().iter().map(|i|args[i.as_u64().unwrap()as usize]).collect();eval_ast(&book[x[0].as_str().unwrap()],&a,book)},_=>panic!("numeric AST {k}")}}
fn eval_pred(v:&Value,args:&[[i64;3]],book:&Book)->bool{let(k,x)=v.as_object().unwrap().iter().next().unwrap();match k.as_str(){
 "Lt"=>eval_num(&x[0],args,book)<eval_num(&x[1],args,book),"Eq"=>eval_num(&x[0],args,book)==eval_num(&x[1],args,book),"And"=>eval_pred(&x[0],args,book)&&eval_pred(&x[1],args,book),"Or"=>eval_pred(&x[0],args,book)||eval_pred(&x[1],args,book),
 "Call"=>{let a:Vec<_>=x[1].as_array().unwrap().iter().map(|i|args[i.as_u64().unwrap()as usize]).collect();eval_ast(&book[x[0].as_str().unwrap()],&a,book)!=0},_=>panic!("predicate {k}")}}
fn eval_ast(p:&Value,args:&[[i64;3]],book:&Book)->i64{if let Some(v)=p.get("Numeric"){eval_num(v,args,book)}else{i64::from(eval_pred(&p["Boolean"],args,book))}}
fn relation(a:&Object,b:&Object,r:&str,reverse:bool,book:&Book)->Truth{
 if a.id==b.id{return Truth::False}
 let(Some(a),Some(b))=(a.point,b.point)else{return Truth::Unknown};
 let args=if reverse{[b,a]}else{[a,b]};Truth::from(eval_ast(&book[r],&args,book)as u8)
}
fn color(o:&Object,c:&str)->Truth{o.color.as_ref().map_or(Truth::Unknown,|x|if x==c{Truth::True}else{Truth::False})}
impl Compiled{
 fn parts(&self,x:&Object,objects:&[Object],book:&Book)->(Truth,Truth){
  let others=||objects.iter().filter(|y|y.shape==self.nouns[1]&&x.id!=y.id);
  let rel=||any(others().map(|y|relation(x,y,&self.relation,self.reverse,book)));
  let rel_col=||any(others().map(|y|relation(x,y,&self.relation,self.reverse,book).and(color(y,&self.color))));
  if self.head==0{
   let(sub,main)=if self.relative_relation{(rel(),color(x,&self.color))}else{(color(x,&self.color),rel())};
   if self.restrict{(sub,main)}else{(Truth::True,sub.and(main))}
  }else if self.restrict{(Truth::True,rel_col())}
  else{(Truth::True,rel().and(color(x,&self.color)))}
 }
 fn eval(&self,o:&Obs,b:&Book)->Truth{
  let parts=||o.objects.iter().filter(|x|x.shape==self.nouns[0]).map(|x|self.parts(x,&o.objects,b));
  match self.quant{Quant::Every=>all(parts().map(|(guard,main)|guard.not().or(main))),Quant::Some=>any(parts().map(|(guard,main)|guard.and(main))),Quant::No=>any(parts().map(|(guard,main)|guard.and(main))).not()}
 }
}
fn load_prior(p:&Path)->Res<(Book,String)>{
 let db=GrafeoDB::open(p.join("spatial.grafeo"))?;let s=db.session();let root=s.execute("MATCH (n:SpatialMemory) RETURN n.digest")?.into_rows();let d=root[0][0].as_str().ok_or("digest")?.to_owned();assert_eq!(d,fs::read_to_string(p.join("digest.txt"))?);let mut book=Book::new();for r in s.execute("MATCH (w:WordMeaning)-[:DEFINED_BY]->(p:Program) RETURN w.word,p.record")?.into_rows(){book.insert(r[0].as_str().unwrap().into(),serde_json::from_str(r[1].as_str().unwrap())?);}drop(s);db.close()?;Ok((book,d))
}
struct Teacher{child:Child,stdin:ChildStdin,stdout:BufReader<ChildStdout>}
impl Teacher{fn new(script:&str,seed:&str,n:usize)->Res<Self>{let mut child=Command::new("python").args([script,"serve","--seed",seed,"--n",&n.to_string()]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;let stdin=child.stdin.take().ok_or("stdin")?;let stdout=BufReader::new(child.stdout.take().ok_or("stdout")?);Ok(Self{child,stdin,stdout})}fn ask(&mut self,q:Value)->Res<Value>{writeln!(self.stdin,"{}",q)?;self.stdin.flush()?;let mut s=String::new();self.stdout.read_line(&mut s)?;Ok(serde_json::from_str(&s)?)}fn stop(mut self)->Res<()>{writeln!(self.stdin,"{{\"op\":\"stop\"}}")?;self.stdin.flush()?;assert!(self.child.wait()?.success());Ok(())}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Evidence{index:Option<usize>,kind:String,value:Option<u8>,predicted:Option<u8>,survivors:usize,checks:usize}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Memory{prior:String,book:Book,rules:Vec<Rule>,observations:Vec<Obs>,evidence:Vec<Evidence>,training_sha:String}
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}fn digest(m:&Memory)->String{sha(&serde_json::to_vec(m).unwrap())}
fn learn(rows:Vec<Obs>,book:Book,prior:String,teacher:&mut Teacher,training_sha:String)->Res<Memory>{
 let lexed:Vec<_>=rows.iter().map(|o|lex(&o.sentence).expect("training lexical form")).collect();
 // Keep all exact candidates. A rule not defined on every training sentence
 // is not a general grammar hypothesis for this bounded task.
 let mut candidates:Vec<_>=hypotheses().into_iter().filter_map(|r|{
  let predictions=lexed.iter().zip(&rows).map(|(l,o)|r.compile(l).map(|p|p.eval(o,&book).code())).collect::<Option<Vec<_>>>()?;
  Some((r,predictions))
 }).collect();
 let mut known=BTreeSet::new();let mut evidence=vec![];let mut active=0;
 loop{
  assert!(!candidates.is_empty());let n=candidates.len();
  if n>1&&active<24{
   let next=(0..rows.len()).filter(|i|!known.contains(i)).map(|i|{
     let mut hist=[0usize;3];for(_,p)in &candidates{hist[p[i]as usize]+=1}(n-*hist.iter().max().unwrap(),std::cmp::Reverse(i))
   }).max();
   if let Some((split,std::cmp::Reverse(i)))=next{if split>0{
     let r=teacher.ask(json!({"op":"query","index":i}))?;let y=r["value"].as_u64().ok_or("label")?as u8;known.insert(i);candidates.retain(|(_,p)|p[i]==y);evidence.push(Evidence{index:Some(i),kind:"distinguishing".into(),value:Some(y),predicted:None,survivors:candidates.len(),checks:1});active+=1;continue
   }}
  }
  let r=teacher.ask(json!({"op":"counterexample","predictions":candidates[0].1}))?;let checks=r["checked"].as_u64().ok_or("checks")?as usize;
  if let Some(i)=r["index"].as_u64(){let i=i as usize;let y=r["value"].as_u64().ok_or("label")?as u8;let old=candidates[0].1[i];assert_ne!(old,y);assert!(known.insert(i));candidates.retain(|(_,p)|p[i]==y);evidence.push(Evidence{index:Some(i),kind:"counterexample".into(),value:Some(y),predicted:Some(old),survivors:candidates.len(),checks});}
  else{assert_eq!(checks,rows.len());assert!(candidates.iter().all(|(_,p)|*p==candidates[0].1),"unresolved candidates must not be certified by the first prediction alone");evidence.push(Evidence{index:None,kind:"all_training_verified".into(),value:None,predicted:None,survivors:candidates.len(),checks});break}
 }
 Ok(Memory{prior,book,rules:candidates.into_iter().map(|(r,_)|r).collect(),observations:rows,evidence,training_sha})
}
fn persist(m:&Memory,p:&Path)->Res<()>{
 fs::create_dir_all(p)?;let db=GrafeoDB::open(p.join("attachment.grafeo"))?;
 let root=db.create_node_with_props(&["GrammarMemory"],[("digest",V::from(digest(m).as_str())),("meta",V::from(serde_json::to_string(&(&m.prior,&m.training_sha))?.as_str()))])?;
 let mut priorids=BTreeMap::new();for(k,v)in &m.book{let n=db.create_node_with_props(&["PriorRelation"],[("name",V::from(k.as_str())),("program",V::from(serde_json::to_string(v)?.as_str()))])?;db.create_edge(root,n,"USES_PRIOR_PROGRAM")?;priorids.insert(k,n);}
 let mut ruleids=vec![];for(i,r)in m.rules.iter().enumerate(){let n=db.create_node_with_props(&["LearnedGrammarRule"],[("idx",V::from(i as i64)),("program",V::from(serde_json::to_string(r)?.as_str()))])?;db.create_edge(root,n,"LEARNED_RULE")?;for name in ["next to","left of","above","larger than"]{db.create_edge(n,priorids[&name.to_owned()],"MAY_CALL")?;}ruleids.push(n);}
 let mut obsids=vec![];for(i,o)in m.observations.iter().enumerate(){let n=db.create_node_with_props(&["Observation"],[("idx",V::from(i as i64)),("record",V::from(serde_json::to_string(o)?.as_str()))])?;db.create_edge(root,n,"OBSERVED")?;obsids.push(n);}
 for(i,e)in m.evidence.iter().enumerate(){let n=db.create_node_with_props(&["Evidence"],[("idx",V::from(i as i64)),("record",V::from(serde_json::to_string(e)?.as_str()))])?;db.create_edge(root,n,"TESTED_BY")?;if let Some(j)=e.index{db.create_edge(n,obsids[j],"ABOUT")?;}for &r in &ruleids{db.create_edge(r,n,"JUSTIFIED_BY")?;}}
 db.close()?;fs::write(p.join("digest.txt"),digest(m))?;Ok(())
}
fn cold(p:&Path)->Res<Memory>{let db=GrafeoDB::open(p.join("attachment.grafeo"))?;let s=db.session();let root=s.execute("MATCH (n:GrammarMemory) RETURN n.digest,n.meta")?.into_rows();let d=root[0][0].as_str().unwrap().to_owned();let (prior,training_sha)=serde_json::from_str(root[0][1].as_str().unwrap())?;let mut book=Book::new();
 for r in s.execute("MATCH (n:PriorRelation) RETURN n.name,n.program")?.into_rows(){book.insert(r[0].as_str().unwrap().into(),serde_json::from_str(r[1].as_str().unwrap())?);}
 macro_rules! read{($l:literal,$k:literal)=>{{let mut x=BTreeMap::new();for r in s.execute(concat!("MATCH (n:",$l,") RETURN n.idx,n.",$k))?.into_rows(){x.insert(r[0].as_int64().unwrap(),serde_json::from_str(r[1].as_str().unwrap())?);}x.into_values().collect()}}}
 let rules=read!("LearnedGrammarRule","program");let observations=read!("Observation","record");let evidence=read!("Evidence","record");let m=Memory{prior,book,rules,observations,evidence,training_sha};drop(s);db.close()?;assert_eq!(d,digest(&m));assert_eq!(d,fs::read_to_string(p.join("digest.txt"))?);Ok(m)}
fn predict(o:&Obs,rules:&[Rule],book:&Book)->Truth{
 let Some(l)=lex(&o.sentence)else{return Truth::Unknown};let mut z=BTreeSet::new();for &r in rules{if let Some(p)=r.compile(&l){z.insert(p.eval(o,book));}}
 if z.len()==1{*z.first().unwrap()}else{Truth::Unknown}
}
#[derive(Deserialize)]struct Row{observation:Obs,gold:u8}
fn eval(m:&Memory,rows:&[Row])->Value{
 let supplied=Rule{head:Head::Previous,relative:Relative::FollowingPredicate,direction:Direction::GapAware,scope:Scope::Restrict};
 let naive=Rule{head:Head::First,relative:Relative::AlwaysRelation,direction:Direction::MentionOrder,scope:Scope::Assert};
 let hypotheses=hypotheses();let allrules:Vec<_>=hypotheses.into_iter().filter(|r|m.observations.iter().all(|x|r.compile(&lex(&x.sentence).unwrap()).is_some())).collect();
 let mut metrics=BTreeMap::new();let mut details=vec![];
 for(name,rules)in [("learned",m.rules.clone()),("supplied",vec![supplied]),("no_learning",allrules),("naive",vec![naive])]{let(mut correct,mut answered,mut answered_correct,mut unknown_expected,mut unknown_correct)=(0,0,0,0,0);for row in rows{let y=predict(&row.observation,&rules,&m.book).code();correct+=usize::from(y==row.gold);answered+=usize::from(y!=2);answered_correct+=usize::from(y!=2&&y==row.gold);unknown_expected+=usize::from(row.gold==2);unknown_correct+=usize::from(y==2&&row.gold==2);if name=="learned"{details.push(json!({"id":row.observation.id,"sentence":row.observation.sentence,"gold":row.gold,"prediction":y,"programs":rules.iter().filter_map(|r|r.compile(&lex(&row.observation.sentence).unwrap())).collect::<Vec<_>>()}));}}metrics.insert(name,json!({"correct":correct,"total":rows.len(),"answered":answered,"answered_correct":answered_correct,"unknown_expected":unknown_expected,"unknown_correct":unknown_correct}));}
 json!({"metrics":metrics,"rules":m.rules,"details":details,"digest":digest(m),"prior":m.prior})
}
fn arg(a:&[String],k:&str,d:&str)->String{a.windows(2).find(|x|x[0]==k).map(|x|x[1].clone()).unwrap_or(d.into())}
fn main()->Res<()>{let a:Vec<_>=std::env::args().skip(1).collect();let mode=arg(&a,"--mode","eval");let memory=arg(&a,"--memory","");let p=Path::new(&memory);let out=arg(&a,"--out","report.json");
 if mode=="learn"{let raw=fs::read(arg(&a,"--data",""))?;let rows:Vec<Obs>=serde_json::from_slice(&raw)?;let(book,prior)=load_prior(Path::new(&arg(&a,"--prior","")))?;let mut t=Teacher::new(&arg(&a,"--oracle",""),&arg(&a,"--seed","42001"),rows.len())?;let m=learn(rows,book,prior,&mut t,sha(&raw))?;t.stop()?;persist(&m,p)?;assert_eq!(m,cold(p)?);let counts=m.evidence.iter().fold(BTreeMap::<String,usize>::new(),|mut a,e|{*a.entry(e.kind.clone()).or_default()+=1;a});fs::write(out,serde_json::to_vec_pretty(&json!({"digest":digest(&m),"rules":m.rules,"evidence_counts":counts,"oracle_checks":m.evidence.iter().map(|e|e.checks).sum::<usize>(),"training_examples":m.observations.len(),"prior":m.prior}))?)?;
 }else if mode=="audit"{fs::write(out,serde_json::to_vec_pretty(&cold(p)?)?)?;}else{let m=cold(p)?;let rows:Vec<Row>=serde_json::from_slice(&fs::read(arg(&a,"--data",""))?)?;fs::write(out,serde_json::to_vec_pretty(&eval(&m,&rows))?)?;}Ok(())}
#[cfg(test)]mod tests{use super::*;#[test]fn tri(){assert_eq!(Truth::Unknown.and(Truth::False),Truth::False);assert_eq!(Truth::Unknown.or(Truth::True),Truth::True);assert_eq!(Truth::Unknown.not(),Truth::Unknown)}#[test]fn raw_marker_positions(){let x=lex("Every square that a circle is above is blue.").unwrap();assert!(x.noun_pos[1]<x.rel_pos);let y=lex("Every square is above a circle that is blue.").unwrap();assert!(y.marker_pos>y.rel_pos);}}
