//! Typed event-role and Boolean clause interpreter, no pretrained parser or
//! learned weights. Ambiguity is explicit; structural coverage is bounded.
use grafeo::GrafeoDB;use serde::{Serialize,Deserialize};use serde_json::{json,Value};use sha2::{Sha256,Digest};
use std::{collections::{BTreeMap,BTreeSet,HashMap},fs,path::Path};
type Res<T>=Result<T,Box<dyn std::error::Error>>;
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
#[derive(Serialize,Deserialize,Default)]struct Syn{lemmas:Vec<String>,parents:Vec<String>}
#[derive(Serialize,Deserialize,Default)]struct LexData{syn:BTreeMap<String,Syn>,exc:BTreeMap<String,Vec<String>>}
struct Lex{words:HashMap<String,BTreeSet<char>>,exc:BTreeMap<String,Vec<String>>,digest:String}
fn load(dir:&Path)->Res<Lex>{
 let db=GrafeoDB::open(dir.join("natural-logic.grafeo"))?;let s=db.session();let mut d=LexData::default();
 for r in s.execute("MATCH (n:LexSynset) RETURN n.sid,n.lemmas")?.into_rows(){d.syn.insert(r[0].as_str().ok_or("sid")?.into(),Syn{lemmas:serde_json::from_str(r[1].as_str().ok_or("lemmas")?)?,parents:vec![]});}
 for r in s.execute("MATCH (a:LexSynset)-[:IS_A]->(b:LexSynset) RETURN a.sid,b.sid")?.into_rows(){d.syn.get_mut(r[0].as_str().ok_or("sid")?).ok_or("unknown parent")?.parents.push(r[1].as_str().ok_or("target")?.into())}
 for r in s.execute("MATCH (m:MorphException) RETURN m.key,m.lemmas")?.into_rows(){d.exc.insert(r[0].as_str().ok_or("key")?.into(),serde_json::from_str(r[1].as_str().ok_or("value")?)?);}
 for v in d.syn.values_mut(){v.lemmas.sort();v.lemmas.dedup();v.parents.sort();v.parents.dedup()}for v in d.exc.values_mut(){v.sort();v.dedup()}
 let digest=sha(&serde_json::to_vec(&d)?);
 if digest!=fs::read_to_string(dir.join("prior-sha256.txt"))?.trim(){return Err("WordNet graph hash mismatch".into())}
 let mut words:HashMap<String,BTreeSet<char>>=HashMap::new();for(id,n)in d.syn{let p=id.chars().next().unwrap();for w in n.lemmas{words.entry(w).or_default().insert(p);}}
 drop(s);db.close()?;Ok(Lex{words,exc:d.exc,digest})
}
impl Lex{
 fn direct(&self,w:&str,c:char)->bool{self.words.get(w).is_some_and(|s|s.contains(&c))}
 fn lemmas(&self,w:&str,c:char)->Vec<String>{
  let mut v=vec![];if let Some(x)=self.exc.get(&format!("{c}:{w}")){v.extend(x.clone())}
  if w.is_ascii(){for(old,new)in match c{'n'=>vec![("ies","y"),("ses","s"),("es",""),("s","")],'v'=>vec![("ies","y"),("s",""),("es",""),("es","e"),("ed",""),("ed","e"),("ing",""),("ing","e")],_=>vec![]}{if w.len()>old.len()+1&&w.ends_with(old){v.push(format!("{}{new}",&w[..w.len()-old.len()]));}}}
  if self.direct(w,c){v.push(w.into())}v.retain(|w|self.direct(w,c));v.dedup();v
 }
 fn has(&self,w:&str,c:char)->bool{!self.lemmas(w,c).is_empty()}
 fn verb(&self,w:&str)->Option<String>{self.lemmas(w,'v').first().cloned()}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord,Hash)]struct Atom{v:String,s:String,o:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord,Hash)]enum E{Atom(Atom),And(Vec<E>),Or(Vec<E>),Not(Box<E>),If(Box<E>,Box<E>)}
fn atom(v:&str,s:&str,o:Option<&str>)->E{E::Atom(Atom{v:v.into(),s:s.into(),o:o.map(str::to_owned)})}
fn group(mut es:Vec<E>,or:bool)->E{
 let mut v=vec![];for e in es.drain(..){match e{E::And(x)if !or=>v.extend(x),E::Or(x)if or=>v.extend(x),e=>v.push(e)}}v.sort();v.dedup();if v.len()==1{v.pop().unwrap()}else if or{E::Or(v)}else{E::And(v)}
}
fn and(v:Vec<E>)->E{group(v,false)}fn or(v:Vec<E>)->E{group(v,true)}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]struct Np{heads:Vec<String>,disj:bool,facts:Vec<E>}
fn token(s:&str)->Vec<String>{
 let mut out=vec![];let mut w=String::new();for c in s.chars().flat_map(|x|x.to_lowercase()){if c.is_alphanumeric()||matches!(c,'\''|'’'|'-'){w.push(if c=='’'{'\''}else{c})}else{if !w.is_empty(){out.push(std::mem::take(&mut w))}if matches!(c,','|';'){out.push(c.to_string())}}}
 if !w.is_empty(){out.push(w)}let mut v=vec![];for w in out{if let Some(x)=w.strip_suffix("n't"){v.push(x.into());v.push("not".into())}else{v.push(w)}}v
}
fn det(w:&str)->bool{matches!(w,"the"|"a"|"an"|"this"|"that"|"these"|"those")}
fn preposition(w:&str)->bool{matches!(w,"near"|"by"|"in"|"on"|"at"|"from"|"with"|"of"|"for"|"behind"|"beside"|"around"|"under"|"above"|"over"|"next"|"to"|"between"|"outside"|"inside")}
fn aux(w:&str)->bool{matches!(w,"is"|"are"|"was"|"were"|"be"|"been"|"being"|"am")}
fn opaque(w:&str)->bool{matches!(w,"maybe"|"perhaps"|"possibly"|"probably"|"allegedly"|"reportedly"|"supposedly")}
fn transparent(w:&str)->bool{matches!(w,"certainly"|"definitely"|"undoubtedly"|"clearly"|"actually"|"fortunately"|"unfortunately")}
fn factive(w:&str)->bool{matches!(w,"know"|"realize"|"discover"|"notice"|"remember"|"learn"|"recognize"|"acknowledge"|"understand"|"forget"|"regret")}
fn sub(w:&str)->bool{matches!(w,"if"|"unless"|"although"|"though"|"because"|"after"|"before"|"while"|"since"|"when"|"whether")}
fn subordinate(kind:&str,a:E,b:E)->E{
 match kind{"if"=>E::If(Box::new(a),Box::new(b)),"unless"=>E::If(Box::new(E::Not(Box::new(a))),Box::new(b)),"before"|"whether"=>and(vec![atom(&format!("opaque:{kind}"),&serde_json::to_string(&a).unwrap(),None),b]),_=>and(vec![a,b])}
}
fn events(v:&str,s:&Np,o:Option<&Np>)->E{
 let mut ss=vec![];for x in &s.heads{
  let e=if let Some(o)=o{let os=o.heads.iter().map(|y|atom(v,x,Some(y))).collect();if o.disj{or(os)}else{and(os)}}else{atom(v,x,None)};ss.push(e)
 }
 let core=if s.disj{or(ss)}else{and(ss)};let mut facts=vec![core];facts.extend(s.facts.clone());if let Some(o)=o{facts.extend(o.facts.clone())}and(facts)
}
fn limit<T:Ord>(mut x:Vec<T>)->Vec<T>{x.sort();x.dedup();x.truncate(20);x}
struct Parser<'a>{lex:&'a Lex}
impl Parser<'_>{
 fn np(&self,t:&[String],d:u8)->Vec<Np>{
  if t.is_empty()||t.len()>25||d>8{return vec![]}let mut out=vec![];
  for i in 1..t.len().saturating_sub(1){
   if t[i]=="and"||t[i]=="or"{for a in self.np(&t[..i],d+1){for b in self.np(&t[i+1..],d+1){if a.heads.len()+b.heads.len()>4||a.disj||b.disj||(t[i]=="or"&&(!a.facts.is_empty()||!b.facts.is_empty())){continue}let mut x=a.clone();x.heads.extend(b.heads);x.disj=t[i]=="or";x.facts.extend(b.facts);out.push(x)}}}
   if matches!(t[i].as_str(),"who"|"whom"|"that"|"which"){
    for n in self.np(&t[..i],d+1){
     if n.disj{continue}
     let tail=&t[i+1..];
     for e in self.vp(tail,&n,d+1){let mut x=n.clone();x.facts.push(e);out.push(x)}
     if tail.len()>=2{if let Some(v)=self.lex.verb(tail.last().unwrap()){for s in self.np(&tail[..tail.len()-1],d+1){let mut x=n.clone();x.facts.push(events(&v,&s,Some(&n)));out.push(x)}}}
    }
   }
   if preposition(&t[i]){for n in self.np(&t[..i],d+1){if n.disj{continue}for o in self.np(&t[i+1..],d+1){let mut x=n.clone();x.facts.push(events(&format!("prep:{}",t[i]),&n,Some(&o)));out.push(x)}}}
  }
  let mut i=0;if det(&t[0]){i=1}
  if i<t.len()&&t.len()-i<=4&&self.lex.has(t.last().unwrap(),'n')&&t[i..t.len()-1].iter().all(|w|self.lex.has(w,'a')&&!det(w)&&!preposition(w)&&!sub(w)){
   let head=t.last().unwrap().clone();let facts=t[i..t.len()-1].iter().map(|w|atom(&format!("attr:{w}"),&head,None)).collect();out.push(Np{heads:vec![head],disj:false,facts});
  }
  if t.len()==1&&matches!(t[0].as_str(),"he"|"she"|"they"|"it"|"i"|"you"|"we"){out.push(Np{heads:vec![t[0].clone()],disj:false,facts:vec![]})}
  limit(out)
 }
 fn vp(&self,t:&[String],s:&Np,d:u8)->Vec<E>{
  if t.is_empty()||d>8{return vec![]}let mut out=vec![];
  // Explicit VP coordination, preserving subject and logical connective.
  for i in 1..t.len().saturating_sub(1){if t[i]=="and"||t[i]=="or"{for a in self.vp(&t[..i],s,d+1){for b in self.vp(&t[i+1..],s,d+1){out.push(if t[i]=="and"{and(vec![a.clone(),b])}else{or(vec![a.clone(),b])})}}}}
  if t[0]=="not"||t[0]=="never"{for e in self.vp(&t[1..],s,d+1){out.push(E::Not(Box::new(e)))}return limit(out)}
  if t[0]=="did"||t[0]=="does"||t[0]=="do"{out.extend(self.vp(&t[1..],s,d+1));return limit(out)}
  if aux(&t[0])&&t.len()>2{
   if t[1]=="not"{let mut z=t.to_vec();z.remove(1);out.extend(self.vp(&z,s,d+1).into_iter().map(|e|E::Not(Box::new(e))));return limit(out)}
   if t.len()>=4&&t[2]=="by"{if let Some(v)=self.lex.verb(&t[1]){for agent in self.np(&t[3..],d+1){out.push(events(&v,&agent,Some(s)))}}}
  }
  let Some(v)=self.lex.verb(&t[0])else{return limit(out)};
  if t.len()==1{out.push(events(&v,s,None));return limit(out)}
  if t.len()==2&&self.lex.has(&t[1],'r'){out.push(events(&v,s,None));}
  for o in self.np(&t[1..],d+1){out.push(events(&v,s,Some(&o)))}
  // Clausal complements are not direct objects. Only explicitly supplied
  // factive predicates license the embedded proposition.
  let start=if t.get(1).is_some_and(|w|w=="that"){2}else{1};
  if start<t.len()&&t.len()-start>=2&&(start==2||factive(&v)||matches!(v.as_str(),"believe"|"think"|"say"|"hear"|"see"|"suppose"|"claim"|"hope"|"suspect"|"expect"|"imagine"|"feel"|"assume"|"report"|"doubt"|"understand"|"tell")){
   for e in self.clause(&t[start..],d+1){
    let frame=events(&v,s,None);
    if factive(&v){out.push(and(vec![frame,e]))}else{out.push(and(vec![frame,atom(&format!("content:{v}"),&serde_json::to_string(&e).unwrap(),None)]))}
   }
  }
  // Trailing PP modifies an intransitive or transitive event. Preserve core
  // action and argument identity; the PP relation is separately recorded.
  for i in 1..t.len().saturating_sub(1){if preposition(&t[i])&&t[i]!="by"{for e in self.vp(&t[..i],s,d+1){for o in self.np(&t[i+1..],d+1){out.push(and(vec![e.clone(),events(&format!("event-prep:{}",t[i]),s,Some(&o))]))}}}}
  limit(out)
 }
 fn clause(&self,t:&[String],d:u8)->Vec<E>{
  if t.len()<2||t.len()>35||d>8{return vec![]}let mut out=vec![];
  if opaque(&t[0]){for e in self.clause(&t[1..],d+1){out.push(atom(&format!("opaque:{}",t[0]),&serde_json::to_string(&e).unwrap(),None))}return limit(out)}
  if transparent(&t[0]){return self.clause(&t[1..],d+1)}
  if sub(&t[0]){
   for i in 2..t.len()-1{
    let (a,b)=if t[i]==","{(&t[1..i],&t[i+1..])}else{(&t[1..i],&t[i..])};
    for x in self.clause(a,d+1){for y in self.clause(b,d+1){out.push(subordinate(&t[0],x.clone(),y))}}
   }return limit(out)
  }
  for i in 1..t.len()-1{
   if matches!(t[i].as_str(),"and"|"or"|"but"){let left=if t[i-1]==","{&t[..i-1]}else{&t[..i]};for a in self.clause(left,d+1){for b in self.clause(&t[i+1..],d+1){out.push(if t[i]=="or"{or(vec![a.clone(),b])}else{and(vec![a.clone(),b])})}}}
   if sub(&t[i]){for a in self.clause(&t[..i],d+1){for b in self.clause(&t[i+1..],d+1){out.push(subordinate(&t[i],b,a.clone()))}}}
  }
  for i in 1..t.len(){for s in self.np(&t[..i],d+1){out.extend(self.vp(&t[i..],&s,d+1));if out.len()>80{return limit(out)}}}
  limit(out)
 }
}
fn atoms(e:&E,out:&mut BTreeSet<Atom>){match e{E::Atom(a)=>{out.insert(a.clone());},E::And(v)|E::Or(v)=>for e in v{atoms(e,out)},E::Not(x)=>atoms(x,out),E::If(a,b)=>{atoms(a,out);atoms(b,out)}}}
fn truth(e:&E,index:&BTreeMap<Atom,usize>,world:u64)->bool{match e{E::Atom(a)=>world&(1<<index[a])!=0,E::And(v)=>v.iter().all(|e|truth(e,index,world)),E::Or(v)=>v.iter().any(|e|truth(e,index,world)),E::Not(x)=>!truth(x,index,world),E::If(a,b)=>!truth(a,index,world)||truth(b,index,world)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Answer{Ent,Non,Abstain}
impl Answer{fn name(self)->&'static str{match self{Self::Ent=>"ENTAILMENT",Self::Non=>"NON-ENTAILMENT",Self::Abstain=>"ABSTAIN"}}}
fn entails(a:&E,b:&E,projection:bool)->Answer{
 let mut set=BTreeSet::new();atoms(a,&mut set);atoms(b,&mut set);
 let mut axioms=vec![];if projection{for x in set.clone(){if x.o.is_some()&&!x.v.contains(':'){let y=Atom{v:x.v.clone(),s:x.s.clone(),o:None};if set.contains(&y){axioms.push((x,y));}}}}
 if set.len()>14{return Answer::Abstain}let idx:BTreeMap<_,_>=set.into_iter().enumerate().map(|(i,a)|(a,i)).collect();
 let mut feasible=false;for w in 0..(1u64<<idx.len()){
  if axioms.iter().any(|(x,y)|w&(1<<idx[x])!=0&&w&(1<<idx[y])==0){continue}
  if truth(a,&idx,w){feasible=true;if !truth(b,&idx,w){return Answer::Non}}
 }if feasible{Answer::Ent}else{Answer::Abstain}
}
fn inference(a:&[E],b:&[E],projection:bool)->Answer{
 if a.is_empty()||b.is_empty()||a.len()>=20||b.len()>=20{return Answer::Abstain}
 let mut v=None;for x in a{for y in b{let q=entails(x,y,projection);if v.is_some_and(|r|r!=q){return Answer::Abstain}v=Some(q)}}v.unwrap_or(Answer::Abstain)
}
#[derive(Deserialize)]struct Row{id:String,a:String,b:String,label:String,#[serde(default)]genre:String}
#[derive(Default,Serialize)]struct Stats{n:usize,answered:usize,correct:usize,ent_tp:usize,ent_fp:usize,ent_fn:usize,non_tp:usize,non_fp:usize,non_fn:usize,shared_baseline_correct:usize,shared_own_correct:usize}
impl Stats{fn add(&mut self,a:Answer,g:Answer,base:Answer){self.n+=1;match a{Answer::Abstain=>{},_=>{self.answered+=1;self.correct+=usize::from(a==g);self.shared_baseline_correct+=usize::from(base==g);self.shared_own_correct+=usize::from(a==g);match(a,g){(Answer::Ent,Answer::Ent)=>self.ent_tp+=1,(Answer::Ent,_)=>self.ent_fp+=1,(Answer::Non,Answer::Non)=>self.non_tp+=1,(Answer::Non,_)=>self.non_fp+=1,_=>{}}}}if g==Answer::Ent&&a!=g{self.ent_fn+=1}if g==Answer::Non&&a!=g{self.non_fn+=1}}}
fn subseq(a:&[String],b:&[String])->bool{let mut i=0;for x in a{if i<b.len()&&x==&b[i]{i+=1}}i==b.len()}
fn eval(lex:&Lex,rows:&[Row])->Value{
 let p=Parser{lex};let mut metrics:BTreeMap<String,Stats>=BTreeMap::new();let mut cats:BTreeMap<String,BTreeMap<String,Stats>>=BTreeMap::new();let mut details=vec![];
 for r in rows{let a=token(&r.a);let b=token(&r.b);let aa=p.clause(&a,0);let bb=p.clause(&b,0);let gold=if r.label.eq_ignore_ascii_case("entailment"){Answer::Ent}else{Answer::Non};let overlap=if b.iter().all(|x|a.contains(x)){Answer::Ent}else{Answer::Non};let sub=if subseq(&a,&b){Answer::Ent}else{Answer::Non};
  let strict=inference(&aa,&bb,false);let proj=inference(&aa,&bb,true);let best=if aa.is_empty()||bb.is_empty(){Answer::Abstain}else{entails(&aa[0],&bb[0],true)};
  let answers=[("overlap",overlap),("subsequence",sub),("strict",strict),("projection",proj),("first-reading",best)];
  for(k,v)in answers{metrics.entry(k.into()).or_default().add(v,gold,overlap);for t in r.genre.split(':').filter(|x|!x.is_empty()){cats.entry(t.into()).or_default().entry(k.into()).or_default().add(v,gold,overlap);}}
  details.push(json!({"id":r.id,"gold":gold.name(),"premise_readings":aa.len(),"hypothesis_readings":bb.len(),"strict":strict.name(),"projection":proj.name(),"first":best.name(),"premise_ast":aa.first(),"hypothesis_ast":bb.first()}));
 }json!({"metrics":metrics,"categories":cats,"details":details,"prior_sha":lex.digest,"pairs":rows.len()})
}
fn arg(a:&[String],k:&str,d:&str)->String{a.windows(2).find(|p|p[0]==k).map(|p|p[1].clone()).unwrap_or(d.into())}
fn main()->Res<()>{let a:Vec<String>=std::env::args().skip(1).collect();let lex=load(Path::new(&arg(&a,"--prior","")))?;let raw=fs::read(arg(&a,"--data",""))?;let rows:Vec<Row>=serde_json::from_slice(&raw)?;let mut r=eval(&lex,&rows);r["source_sha"]=json!(sha(&raw));fs::write(arg(&a,"--out","report.json"),serde_json::to_vec_pretty(&r)?)?;println!("evaluated {} pairs with cold lexical graph",rows.len());Ok(())}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn truth_table_direction(){let x=atom("walk","cat",None);let y=atom("sleep","dog",None);assert_eq!(entails(&and(vec![x.clone(),y.clone()]),&x,false),Answer::Ent);assert_eq!(entails(&or(vec![x.clone(),y.clone()]),&x,false),Answer::Non);assert_eq!(entails(&E::If(Box::new(x.clone()),Box::new(y)),&x,false),Answer::Non);}
 #[test]fn roles_and_projection(){let x=atom("help","cat",Some("dog"));assert_eq!(entails(&x,&atom("help","dog",Some("cat")),true),Answer::Non);assert_eq!(entails(&x,&atom("help","cat",None),true),Answer::Ent);assert_eq!(entails(&x,&atom("help","cat",None),false),Answer::Non);}
}
