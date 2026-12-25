//! Weight-free executable natural logic. WordNet is a separately sourced
//! directional lexical prior, not empirical proof. Scope and lexical sense
//! assumptions are reported, and unsupported cases abstain.
use grafeo::{GrafeoDB,Value as V,NodeId};
use grafeo::database::BatchEdge;
use serde::{Serialize,Deserialize};
use serde_json::{json,Value};
use sha2::{Sha256,Digest};
use std::{collections::{BTreeMap,BTreeSet,HashMap,HashSet,VecDeque},fs,path::Path};
type Res<T>=Result<T,Box<dyn std::error::Error>>;
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
#[derive(Serialize,Deserialize,Default,Clone,Debug)]struct Syn{lemmas:Vec<String>,parents:Vec<String>}
#[derive(Serialize,Deserialize,Default,Clone)]struct LexData{syn:BTreeMap<String,Syn>,exc:BTreeMap<String,Vec<String>>}
fn canonical(d:&mut LexData){for s in d.syn.values_mut(){s.lemmas.sort();s.lemmas.dedup();s.parents.sort();s.parents.dedup()}for v in d.exc.values_mut(){v.sort();v.dedup()}}
fn import(path:&Path)->Res<LexData>{
 let mut d=LexData::default();
 for(pos,file)in [('n',"noun"),('v',"verb"),('a',"adj"),('r',"adv")]{
  for line in fs::read_to_string(path.join(format!("data.{file}")))?.lines(){
   if !line.as_bytes().first().is_some_and(|x|x.is_ascii_digit()){continue}
   let fields:Vec<_>=line.split('|').next().unwrap().split_whitespace().collect();if fields.len()<5{continue}
   let id=format!("{pos}:{}",fields[0]);let n=usize::from_str_radix(fields[3],16)?;let mut s=Syn::default();
   for i in 0..n{s.lemmas.push(fields[4+2*i].to_lowercase());}
   let start=4+2*n;let p:usize=fields[start].parse()?;for i in 0..p{
    let j=start+1+4*i;if matches!(fields[j],"@"|"@i")&&matches!(fields[j+2],"n"|"v"){
     s.parents.push(format!("{}:{}",fields[j+2],fields[j+1]));
    }
   }d.syn.insert(id,s);
  }
  for line in fs::read_to_string(path.join(format!("{file}.exc")))?.lines(){let v:Vec<_>=line.split_whitespace().collect();if v.len()>1{d.exc.entry(format!("{pos}:{}",v[0])).or_default().extend(v[1..].iter().map(|x|x.to_string()));}}
 }
 let ids:BTreeSet<_>=d.syn.keys().cloned().collect();for v in d.syn.values_mut(){v.parents.retain(|p|ids.contains(p));}canonical(&mut d);Ok(d)
}
struct Lex{d:LexData,words:HashMap<String,Vec<String>>}
impl Lex{
 fn new(d:LexData)->Self{let mut words:HashMap<String,Vec<String>>=HashMap::new();for(id,s)in &d.syn{let p=&id[..1];for l in &s.lemmas{words.entry(format!("{p}:{l}")).or_default().push(id.clone())}}Self{d,words}}
 fn lemmas(&self,w:&str,p:char)->Vec<String>{
  let mut c=vec![w.to_string()];if let Some(e)=self.d.exc.get(&format!("{p}:{w}")){c.extend(e.clone())}
  if !w.contains('_')&&w.is_ascii(){
   for (old,new) in match p{'n'=>vec![("s",""),("ses","s"),("xes","x"),("zes","z"),("ches","ch"),("shes","sh"),("men","man"),("ies","y")],'v'=>vec![("s",""),("ies","y"),("es","e"),("es",""),("ed","e"),("ed",""),("ing","e"),("ing","")],'a'=>vec![("er",""),("er","e"),("est",""),("est","e")],_=>vec![]}{
    if w.len()>old.len()+1&&w.ends_with(old){c.push(format!("{}{new}",&w[..w.len()-old.len()]));}
   }
   if p=='v'{for end in ["ing","ed"]{if let Some(stem)=w.strip_suffix(end){let b=stem.as_bytes();if b.len()>3&&b[b.len()-1]==b[b.len()-2]{c.push(stem[..stem.len()-1].to_string());}}}}
  }c.retain(|x|self.words.contains_key(&format!("{p}:{x}")));c.sort();c.dedup();c
 }
 fn has(&self,w:&str,p:char)->bool{!self.lemmas(w,p).is_empty()}
 fn senses(&self,words:&[String],p:char)->Vec<String>{let phrase=words.join("_");let mut out=vec![];for l in self.lemmas(&phrase,p){if let Some(v)=self.words.get(&format!("{p}:{l}")){out.extend(v.clone())}}out.sort();out.dedup();out}
 fn distance(&self,a:&str,b:&str)->Option<usize>{if a==b{return Some(0)}let mut q=VecDeque::from([(a.to_string(),0)]);let mut visited=HashSet::new();while let Some((id,n))=q.pop_front(){if n>=8||!visited.insert(id.clone()){continue}if let Some(s)=self.d.syn.get(&id){for p in &s.parents{if p==b{return Some(n+1)}q.push_back((p.clone(),n+1))}}}None}
 fn relation(&self,a:&[String],b:&[String],hint:Option<char>)->Option<Rel>{
  if a==b{return Some(Rel{direction:Dir::Eq,strong:true,kind:"identity",witness:"same tokens".into()})}
  let mut forward=vec![];let mut reverse=vec![];let mut same=vec![];
  let mut total_a=0;let mut total_b=0;let mut covered_a=0;let mut covered_b=0;
  let ps:Vec<char>=hint.map(|p|vec![p]).unwrap_or_else(||vec!['n','v','a','r']);
  for p in ps{
   let aa=self.senses(a,p);let bb=self.senses(b,p);if aa.is_empty()||bb.is_empty(){continue}
   total_a+=aa.len();total_b+=bb.len();
   for x in &aa{let mut cov=false;for y in &bb{if let Some(d)=self.distance(x,y){cov=true;if d==0{same.push((d,x.clone(),y.clone()))}else{forward.push((d,x.clone(),y.clone()))}}}covered_a+=usize::from(cov)}
   for y in &bb{let mut cov=false;for x in &aa{if let Some(d)=self.distance(y,x){cov=true;if d>0{reverse.push((d,y.clone(),x.clone()))}}}covered_b+=usize::from(cov)}
  }
  forward.sort();reverse.sort();same.sort();
  let (direction,quality,w)=if !same.is_empty()&&forward.is_empty()&&reverse.is_empty(){(Dir::Eq,total_a==1&&total_b==1,&same[0])}
   else if !forward.is_empty()&&reverse.is_empty(){(Dir::Forward,covered_a==total_a&&total_b==1,&forward[0])}
   else if !reverse.is_empty()&&forward.is_empty(){(Dir::Reverse,covered_b==total_b&&total_a==1,&reverse[0])}
   else{return None};
  Some(Rel{direction,strong:quality,kind:"wordnet",witness:format!("{} -> {} ({} edges)",w.1,w.2,w.0)})
 }
}
fn props(p:&[(&str,String)])->HashMap<grafeo::store::PropertyKey,V>{p.iter().map(|(k,v)|((*k).into(),V::from(v.as_str()))).collect()}
fn persist(d:&LexData,dir:&Path)->Res<()>{
 fs::create_dir_all(dir)?;let db=GrafeoDB::open(dir.join("natural-logic.grafeo"))?;
 let digest=sha(&serde_json::to_vec(d)?);
 let mut ids:BTreeMap<String,NodeId>=BTreeMap::new();let rows:Vec<_>=d.syn.iter().collect();
 for chunk in rows.chunks(5000){let maps=chunk.iter().map(|(id,s)|props(&[("sid",(*id).clone()),("lemmas",serde_json::to_string(&s.lemmas).unwrap())])).collect();let returned=db.batch_create_nodes_with_props("LexSynset",maps)?;for ((id,_),node)in chunk.iter().zip(returned){ids.insert((*id).clone(),node);}}
 let mut edges=Vec::new();for(id,s)in &d.syn{for p in &s.parents{edges.push(BatchEdge::new(ids[id],ids[p],"IS_A"));if edges.len()==5000{db.batch_create_edges(std::mem::take(&mut edges))?;}}}if !edges.is_empty(){db.batch_create_edges(edges)?;}
 let exc:Vec<_>=d.exc.iter().collect();for chunk in exc.chunks(5000){db.batch_create_nodes_with_props("MorphException",chunk.iter().map(|(key,v)|props(&[("key",(*key).clone()),("lemmas",serde_json::to_string(v).unwrap())])).collect())?;}
 db.create_node_with_props(&["LexicalPrior"],[("key",V::from("wordnet3.0")),("sha",V::from(digest.as_str())),("status",V::from("candidate-prior-not-proof"))])?;
 // Real typed relation edges for the executable scope operator bank.
 let root=db.create_node_with_props(&["Logic"],[("name",V::from("phase28-natural-logic"))])?;
 for (name,q) in typed_quantifiers(){let(r,p)=polarity(q);let node=db.create_node_with_props(&["QuantifierRule"],[("name",V::from(name.as_str())),("restriction",V::from(r.name())),("nuclear",V::from(p.name()))])?;db.create_edge(root,node,"HAS_RULE")?;}
 db.close()?;fs::write(dir.join("prior-sha256.txt"),format!("{digest}\n"))?;Ok(())
}
fn load(dir:&Path)->Res<LexData>{
 let db=GrafeoDB::open(dir.join("natural-logic.grafeo"))?;let s=db.session();let mut d=LexData::default();
 for row in s.execute("MATCH (n:LexSynset) RETURN n.sid,n.lemmas")?.into_rows(){let id=row[0].as_str().ok_or("sid")?.to_owned();let lemmas=serde_json::from_str(row[1].as_str().ok_or("lemmas")?)?;if d.syn.insert(id,Syn{lemmas,parents:vec![]}).is_some(){return Err("duplicate synset".into())}}
 for row in s.execute("MATCH (a:LexSynset)-[:IS_A]->(b:LexSynset) RETURN a.sid,b.sid")?.into_rows(){let a=row[0].as_str().ok_or("source")?;let b=row[1].as_str().ok_or("target")?.to_owned();d.syn.get_mut(a).ok_or("unknown source")?.parents.push(b)}
 for row in s.execute("MATCH (m:MorphException) RETURN m.key,m.lemmas")?.into_rows(){let k=row[0].as_str().ok_or("key")?.to_owned();let v=serde_json::from_str(row[1].as_str().ok_or("value")?)?;d.exc.insert(k,v);}
 canonical(&mut d);let h=sha(&serde_json::to_vec(&d)?);
 let meta=s.execute("MATCH (n:LexicalPrior {key:'wordnet3.0'}) RETURN n.sha")?.into_rows();if meta.len()!=1||meta[0][0].as_str()!=Some(h.as_str())||fs::read_to_string(dir.join("prior-sha256.txt"))?.trim()!=h{return Err("cold graph lexical digest mismatch".into())}
 let rules=s.execute("MATCH (l:Logic)-[:HAS_RULE]->(r:QuantifierRule) RETURN r.name,r.restriction,r.nuclear")?.into_rows();
 let expected:BTreeSet<_>=typed_quantifiers().into_iter().map(|(n,q)|{let(r,p)=polarity(q);(n,r.name().to_owned(),p.name().to_owned())}).collect();let got:BTreeSet<_>=rules.into_iter().map(|v|(v[0].as_str().unwrap_or("").into(),v[1].as_str().unwrap_or("").into(),v[2].as_str().unwrap_or("").into())).collect();if got!=expected{return Err("cold graph rule mismatch".into())}drop(s);db.close()?;Ok(d)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Pol{Up,Down,Non}
impl Pol{fn name(self)->&'static str{match self{Self::Up=>"up",Self::Down=>"down",Self::Non=>"non"}}fn flip(self)->Self{match self{Self::Up=>Self::Down,Self::Down=>Self::Up,Self::Non=>Self::Non}}fn mul(self,b:Self)->Self{match b{Self::Up=>self,Self::Down=>self.flip(),Self::Non=>Self::Non}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Quant{All,Some,No,AtLeast(u8),AtMost(u8),Exactly(u8),Most,Few,Many,NotAll,Definite}
fn polarity(q:Quant)->(Pol,Pol){use Pol::*;match q{Quant::All=>(Down,Up),Quant::Some|Quant::AtLeast(_)=>(Up,Up),Quant::No|Quant::AtMost(_)=>(Down,Down),Quant::Exactly(_)|Quant::Definite=>(Non,Non),Quant::Most|Quant::Many=>(Non,Up),Quant::Few=>(Non,Down),Quant::NotAll=>(Up,Down)}}
fn typed_quantifiers()->Vec<(String,Quant)>{vec![("all".into(),Quant::All),("some".into(),Quant::Some),("no".into(),Quant::No),("at-least".into(),Quant::AtLeast(2)),("at-most".into(),Quant::AtMost(2)),("exactly".into(),Quant::Exactly(2)),("most".into(),Quant::Most),("not-all".into(),Quant::NotAll),("few".into(),Quant::Few),("many".into(),Quant::Many),("definite".into(),Quant::Definite)]}
fn truth(q:Quant,r:usize,i:usize)->Option<bool>{Some(match q{Quant::All=>i==r,Quant::Some=>i>0,Quant::No=>i==0,Quant::AtLeast(n)=>i>=n as usize,Quant::AtMost(n)=>i<=n as usize,Quant::Exactly(n)=>i==n as usize,Quant::Most=>2*i>r,Quant::NotAll=>i<r,_=>return None})}
fn finite_checks()->(usize,usize){
 let mut checks=0;let mut violations=0;let q=typed_quantifiers();for (_,q)in q{if truth(q,0,0).is_none(){continue}let(rp,np)=polarity(q);for a in 0u8..16{for b in 0u8..16{for c in 0u8..16{
  if a&b!=a{continue}let r=a.count_ones()as usize;let r2=b.count_ones()as usize;let cnum=c.count_ones()as usize;let l=(a&c).count_ones()as usize;let m=(b&c).count_ones()as usize;
  let x=truth(q,r,l).unwrap();let y=truth(q,r2,m).unwrap();let p=truth(q,cnum,l).unwrap();let t=truth(q,cnum,m).unwrap();
  for (p,a,b) in [(rp,x,y),(np,p,t)]{if p==Pol::Non{continue}checks+=1;if (p==Pol::Up&&a&&!b)||(p==Pol::Down&&b&&!a){violations+=1}}
 }}}} (checks,violations)
}
fn tokenize(s:&str)->Vec<String>{let mut out=vec![];let mut w=String::new();for c in s.chars().flat_map(|x|x.to_lowercase()){
 if c.is_alphanumeric()||matches!(c,'\''|'’'|'-'){w.push(if c=='’'{'\''}else{c})}else{if !w.is_empty(){out.push(std::mem::take(&mut w))}if matches!(c,','|';'|':'){out.push(c.to_string())}}}
 if !w.is_empty(){out.push(w)}let mut r=vec![];for w in out{if let Some(p)=w.strip_suffix("n't"){r.push(match p{"ca"=>"can".into(),"wo"=>"will".into(),_=>p.into()});r.push("not".into())}else if w=="cannot"{r.extend(["can".into(),"not".into()])}else if w=="an"{r.push("a".into())}else{r.push(w)}}r}
fn number(w:&str)->Option<u8>{match w{"zero"=>Some(0),"one"=>Some(1),"two"=>Some(2),"three"=>Some(3),"four"=>Some(4),"five"=>Some(5),"six"=>Some(6),"seven"=>Some(7),"eight"=>Some(8),"nine"=>Some(9),"ten"=>Some(10),_=>w.parse().ok()}}
fn q_at(t:&[String],i:usize)->Option<(Quant,usize)>{
 let w=t.get(i)?.as_str();let b=t.get(i+1).map(|s|s.as_str()).unwrap_or("");let c=t.get(i+2).map(|s|s.as_str()).unwrap_or("");let n=number(c);Some(match(w,b,c){
  ("not","all"|"every"|"each",_)=>(Quant::NotAll,2),("not","any",_)=>(Quant::No,2),
  ("at","least",_) if n.is_some()=>(Quant::AtLeast(n.unwrap()),3),("at","most",_)if n.is_some()=>(Quant::AtMost(n.unwrap()),3),
  ("more","than",_)if n.is_some()=>(Quant::AtLeast(n.unwrap().saturating_add(1)),3),("less"|"fewer","than",_)if n.is_some()=>(Quant::AtMost(n.unwrap().saturating_sub(1)),3),
  ("exactly",_,_)if number(b).is_some()=>(Quant::Exactly(number(b).unwrap()),2),
  ("a","lot","of")=>(Quant::Many,3),("lots","of",_)=>(Quant::Many,2),("a","few",_)=>(Quant::Some,2),("very","few",_)=>(Quant::Few,2),
  ("all"|"every"|"each",_,_)=>(Quant::All,1),("some"|"a"|"several",_,_)=>(Quant::Some,1),("no"|"neither",_,_)=>(Quant::No,1),
  ("most",_,_)=>(Quant::Most,1),("few",_,_)=>(Quant::Few,1),("many",_,_)=>(Quant::Many,1),("the"|"this"|"that"|"these"|"those",_,_)=>(Quant::Definite,1),
  (w,_,_)if number(w).is_some()=>(Quant::Exactly(number(w).unwrap()),1),_=>return None})
}
fn aux(w:&str)->bool{matches!(w,"is"|"are"|"was"|"were"|"am"|"be"|"been"|"being"|"has"|"have"|"had"|"do"|"does"|"did"|"will"|"would"|"can"|"could"|"may"|"might"|"must"|"should")}
fn prep(w:&str)->bool{matches!(w,"of"|"in"|"on"|"at"|"from"|"to"|"with"|"by"|"for"|"about"|"over"|"under"|"through"|"around"|"after"|"before"|"during"|"into"|"between"|"without")}
fn barrier(w:&str)->bool{matches!(w,","|";"|":"|"and"|"or"|"but"|"then"|"if"|"which"|"who"|"that")}
fn finite_boundary(t:&[String],lex:&Lex,start:usize)->usize{
 let mut noun_seen=false;for i in start..t.len(){let w=t[i].as_str();if w==","||w==";"{return i}
  if aux(w){return i}
  let prev=i.checked_sub(1).map(|x|t[x].as_str()).unwrap_or("");
  let n=lex.has(w,'n');let v=lex.has(w,'v');
  if noun_seen&&v&&!prep(prev)&&q_at(t,i.saturating_sub(1)).is_none()&&(w.ends_with("ed")||w.ends_with("s")||!n){return i}
  if noun_seen&&v&&!n&&!prep(prev){return i}
  noun_seen|=n;
 }
 t.len()
}
#[derive(Clone,Copy)]struct Scope{pol:Pol,strong:bool,hint:Option<char>}
fn scope(t:&[String],at:usize,lex:&Lex)->Scope{
 use Pol::*;let mut pol=Up;let mut strong=true;let mut hint=None;let mut i=0;
 let first=(0..t.len()).find_map(|i|q_at(t,i).map(|(q,n)|(i,q,n)));
 let boundary=first.map(|(i,_,n)|finite_boundary(t,lex,i+n)).unwrap_or_else(||finite_boundary(t,lex,0));
 while i<t.len()&&i<=at{
  if let Some((q,n))=q_at(t,i){
   if i+n<=at{
    // Subject quantifier scopes its restriction and matrix predicate. Other
    // determiners only scope the local NP, not arbitrary future clauses.
    let outer=i<boundary&&first.is_some_and(|(j,_,_)|i==j)&&i<=2;
    let (r,s)=polarity(q);
    if outer{
     if at<boundary{pol=pol.mul(r);hint=Some('n');if boundary==t.len(){strong=false}}
     else{pol=pol.mul(s)}
    }else if !t[i+n..at.min(t.len())].iter().any(|w|barrier(w)||aux(w)){
     // Definite noun descriptions are not guaranteed monotonic. For
     // ordinary object modifiers allow a candidate but not strict proof.
     pol=pol.mul(r);hint=Some('n');
    }else{strong=false}
    if matches!(q,Quant::Few|Quant::Many|Quant::Definite){strong=false}
   }
   i+=n;continue
  }
  match t[i].as_str(){
   "not"|"never"|"without"|"hardly"|"rarely"=>{if i<at{pol=pol.flip();if matches!(t[i].as_str(),"hardly"|"rarely"){strong=false}}},
   "only"|"unless"|"except"|"neither"|"nor"|"exactly"|"almost"|"barely"=>{if i<at{pol=Non;strong=false}},
   "if"=>{if i<at{if !t[i+1..at.min(t.len())].iter().any(|w|w==","||w=="then"){pol=pol.flip()}strong=false}},
   "believe"|"believes"|"thought"|"think"|"thinks"|"want"|"wants"|"hope"|"hopes"|"pretend"|"pretends"|"seem"|"seems"|"imagine"|"imagin"|"possibly"|"probably"=>{if i<at{strong=false}},
   _=>{}
  }i+=1
 }
 if hint.is_none()&&at<boundary{hint=Some('n')}
 if hint.is_none()&&at<t.len()&&lex.has(&t[at],'v')&&!lex.has(&t[at],'n'){hint=Some('v')}
 Scope{pol,strong,hint}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Dir{Forward,Reverse,Eq}
impl Dir{fn reverse(self)->Self{match self{Self::Forward=>Self::Reverse,Self::Reverse=>Self::Forward,x=>x}}}
struct Rel{direction:Dir,strong:bool,kind:&'static str,witness:String}
fn edit(a:&[String],b:&[String])->(usize,usize,usize){let mut lo=0;while lo<a.len()&&lo<b.len()&&a[lo]==b[lo]{lo+=1}let mut x=a.len();let mut y=b.len();while x>lo&&y>lo&&a[x-1]==b[y-1]{x-=1;y-=1}(lo,x,y)}
fn deletion(span:&[String],before:&[String],after:&[String],lex:&Lex)->Option<Rel>{
 if span.is_empty()||span.len()>12{return None}let words:Vec<_>=span.iter().map(|s|s.as_str()).collect();
 if words.contains(&"not")||words.contains(&"never")||words.contains(&"only")||words.contains(&"almost")||words.contains(&"former")||words.contains(&"alleged")||words.contains(&"fake")||words.contains(&"possible")||words.contains(&"probably"){return None}
 let first=words[0];let last=*words.last().unwrap();
 if (first=="and"||last=="and"||first=="or"||last=="or")&&!before.is_empty()||((last=="and"||last=="or")&&!after.is_empty()){
  if words.contains(&"and")!=words.contains(&"or"){return Some(Rel{direction:if words.contains(&"and"){Dir::Forward}else{Dir::Reverse},strong:false,kind:"coordination",witness:"conjunction narrowing / disjunction widening".into()})}
 }
 let colors=["red","blue","green","yellow","black","white","brown","purple","orange","pink","gray","grey","wooden","metallic","round","rectangular","square","striped","spotted"];
 if after.first().is_some_and(|x|lex.has(x,'n'))&&words.iter().all(|w|colors.contains(w)||lex.has(w,'a')){
  let strong=words.iter().all(|w|colors.contains(w));return Some(Rel{direction:Dir::Forward,strong,kind:"modifier",witness:"candidate intersective description removal".into()})
 }
 if prep(first)&&span.len()>=2&&!before.is_empty()&&!words.contains(&"without"){return Some(Rel{direction:Dir::Forward,strong:false,kind:"pp",witness:"candidate restrictive adjunct".into()})}
 if matches!(first,"who"|"which"|"that")&&span.len()>1&&!before.is_empty(){return Some(Rel{direction:Dir::Forward,strong:false,kind:"relative",witness:"candidate restrictive relative clause".into()})}
 if words.iter().all(|w|lex.has(w,'r')&&w.ends_with("ly")){return Some(Rel{direction:Dir::Forward,strong:false,kind:"adverb",witness:"candidate manner adjunct".into()})}None
}
fn q_relation(a:&[String],b:&[String])->Option<Rel>{
 let (qa,n)=q_at(a,0)?;let(qb,m)=q_at(b,0)?;if n!=a.len()||m!=b.len(){return None}
 if qa==qb{return Some(Rel{direction:Dir::Eq,strong:true,kind:"quantifier",witness:"identical typed quantifier".into()})}
 if truth(qa,0,0).is_none()||truth(qb,0,0).is_none(){return None}
 let maxq=|q|match q{Quant::AtLeast(n)|Quant::AtMost(n)|Quant::Exactly(n)=>n as usize,_=>0};let cap=2*(maxq(qa).max(maxq(qb))+4).max(16);
 let(mut ab,mut ba)=(true,true);for r in 0..=cap{for i in 0..=r{let a=truth(qa,r,i).unwrap();let b=truth(qb,r,i).unwrap();ab&=!a||b;ba&=!b||a;}}
 let direction=match(ab,ba){(true,true)=>Dir::Eq,(true,false)=>Dir::Forward,(false,true)=>Dir::Reverse,_=>return None};
 Some(Rel{direction,strong:true,kind:"quantifier",witness:format!("typed cardinal truth inclusion, checked restriction sizes 0..{cap}")})
}
#[derive(Deserialize)]struct Row{id:String,a:String,b:String,label:String,#[serde(default)]genre:String}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Answer{Ent,Neutral,Abstain}
impl Answer{fn name(self)->&'static str{match self{Self::Ent=>"ENTAILMENT",Self::Neutral=>"NEUTRAL",Self::Abstain=>"ABSTAIN"}}}
fn infer(dir:Dir,p:Pol,non_neutral:bool)->Answer{use Answer::*;match(dir,p){(Dir::Eq,_)=>Ent,(Dir::Forward,Pol::Up)|(Dir::Reverse,Pol::Down)=>Ent,(_,Pol::Non)=>if non_neutral{Neutral}else{Abstain},_=>Neutral}}
fn contiguous_subsequence(a:&[String],b:&[String])->bool{let mut i=0;for x in a{if i<b.len()&&x==&b[i]{i+=1}}i==b.len()}
fn answers(lex:&Lex,r:&Row)->(BTreeMap<String,Answer>,Value){
 let a=tokenize(&r.a);let b=tokenize(&r.b);let(lo,x,y)=edit(&a,&b);let mut out=BTreeMap::new();out.insert("surface".into(),if contiguous_subsequence(&a,&b){Answer::Ent}else{Answer::Neutral});
 for k in ["strict","candidate","candidate-non","no-scope"]{out.insert(k.into(),Answer::Abstain);}
 if a==b{for k in ["strict","candidate","candidate-non","no-scope"]{out.insert(k.into(),Answer::Ent);}return(out,json!({"kind":"identity","polarity":"up","strong":true}))}
 if a.is_empty()||b.is_empty(){return(out,json!({"kind":"empty"}))}
 let sa=scope(&a,lo,lex);let sb=scope(&b,lo,lex);let p=if sa.pol==sb.pol{sa.pol}else{Pol::Non};
 let aa=&a[lo..x];let bb=&b[lo..y];
 let mut rel=q_relation(aa,bb);
 let quan=rel.is_some();
 if rel.is_none(){
  if bb.is_empty(){rel=deletion(aa,&a[..lo],&a[x..],lex)}
  else if aa.is_empty(){rel=deletion(bb,&b[..lo],&b[y..],lex).map(|mut z|{z.direction=z.direction.reverse();z})}
  else if aa.len()<=4&&bb.len()<=4{
   let hint=if sa.hint==sb.hint{sa.hint}else{None};
   rel=lex.relation(aa,bb,hint).or_else(||lex.relation(aa,bb,None).map(|mut r|{r.strong=false;r}))
  }
 }
 if let Some(rel)=rel{
  let p=if quan{Pol::Up}else{p};let strong=rel.strong&&(quan||(sa.strong&&sb.strong));
  let cand=infer(rel.direction,p,false);out.insert("candidate".into(),cand);out.insert("candidate-non".into(),infer(rel.direction,p,true));out.insert("no-scope".into(),infer(rel.direction,Pol::Up,false));
  if strong{out.insert("strict".into(),cand);}
  let info=json!({"kind":rel.kind,"polarity":p.name(),"direction":format!("{:?}",rel.direction),"strong":strong,"witness":rel.witness,"position":lo,"premise_span":aa,"hypothesis_span":bb});
  return(out,info)
 }(out,json!({"kind":"unsupported","polarity":p.name(),"position":lo}))
}
#[derive(Default,Serialize)]struct Stats{n:usize,answered:usize,correct:usize,ent_tp:usize,ent_fp:usize,ent_fn:usize,neutral_tp:usize,neutral_fp:usize,neutral_fn:usize,shared_no_scope_n:usize,shared_no_scope_correct:usize,shared_own_correct:usize}
impl Stats{fn add(&mut self,answer:Answer,gold:Answer,base:Answer){self.n+=1;match answer{Answer::Abstain=>{},_=>{self.answered+=1;self.correct+=usize::from(answer==gold);match(answer,gold){(Answer::Ent,Answer::Ent)=>self.ent_tp+=1,(Answer::Ent,_)=>self.ent_fp+=1,(Answer::Neutral,Answer::Neutral)=>self.neutral_tp+=1,(Answer::Neutral,_)=>self.neutral_fp+=1,_=>{}}}}
 if gold==Answer::Ent&&answer!=Answer::Ent{self.ent_fn+=1}if gold==Answer::Neutral&&answer!=Answer::Neutral{self.neutral_fn+=1}
 if answer!=Answer::Abstain&&base!=Answer::Abstain{self.shared_no_scope_n+=1;self.shared_no_scope_correct+=usize::from(base==gold);self.shared_own_correct+=usize::from(answer==gold)}
}}
fn eval(lex:&Lex,rows:&[Row])->Value{
 let mut metrics:BTreeMap<String,Stats>=BTreeMap::new();let mut categories:BTreeMap<String,BTreeMap<String,Stats>>=BTreeMap::new();let mut evidence=vec![];
 for r in rows{let gold=if r.label.eq_ignore_ascii_case("entailment"){Answer::Ent}else{Answer::Neutral};let (a,info)=answers(lex,r);let base=a["no-scope"];
  for(k,v)in &a{metrics.entry(k.clone()).or_default().add(*v,gold,base);for tag in r.genre.split(':').filter(|x|!x.is_empty()){categories.entry(tag.into()).or_default().entry(k.clone()).or_default().add(*v,gold,base);}}
  evidence.push(json!({"id":r.id,"gold":gold.name(),"predictions":a.iter().map(|(k,v)|(k.clone(),v.name())).collect::<BTreeMap<_,_>>(),"evidence":info}));
 }json!({"metrics":metrics,"categories":categories,"predictions":evidence,"pairs":rows.len(),"finite_scope_checks":finite_checks()})
}
fn arg(a:&[String],k:&str,d:&str)->String{a.windows(2).find(|p|p[0]==k).map(|p|p[1].clone()).unwrap_or(d.into())}
fn main()->Res<()>{
 let a:Vec<String>=std::env::args().skip(1).collect();let dir=arg(&a,"--state","phase28-state");let d=Path::new(&dir);
 match a.first().map(String::as_str){
 Some("import")=>{let lex=import(Path::new(&arg(&a,"--wordnet","")))?;let h=sha(&serde_json::to_vec(&lex)?);eprintln!("parsed synsets={} directed edges={} morphological exceptions={}",lex.syn.len(),lex.syn.values().map(|s|s.parents.len()).sum::<usize>(),lex.exc.len());persist(&lex,d)?;println!("{}",json!({"prior_sha":h,"synsets":lex.syn.len(),"edges":lex.syn.values().map(|s|s.parents.len()).sum::<usize>(),"exceptions":lex.exc.len()}));}
 Some("replay")=>{let lex=load(d)?;println!("{}",json!({"prior_sha":sha(&serde_json::to_vec(&lex)?),"synsets":lex.syn.len(),"edges":lex.syn.values().map(|s|s.parents.len()).sum::<usize>(),"rules":typed_quantifiers().len(),"finite_scope_checks":finite_checks()}));}
 Some("eval")=>{let lex=load(d)?;let prior=sha(&serde_json::to_vec(&lex)?);let lex=Lex::new(lex);let raw=fs::read(arg(&a,"--data",""))?;let rows:Vec<Row>=serde_json::from_slice(&raw)?;let mut r=eval(&lex,&rows);r["prior_sha"]=json!(prior);r["source_sha"]=json!(sha(&raw));fs::write(arg(&a,"--out","report.json"),serde_json::to_vec_pretty(&r)?)?;println!("evaluated {} pairs",rows.len());}
 _=>return Err("import/replay/eval".into())}
 Ok(())
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn exhaustive_set_semantics(){let(n,b)=finite_checks();assert!(n>7000);assert_eq!(b,0)}
 #[test]fn compositional_quantifiers(){assert_eq!(polarity(Quant::All),(Pol::Down,Pol::Up));assert_eq!(Pol::Down.mul(Pol::Down),Pol::Up);assert_eq!(infer(Dir::Forward,Pol::Down,false),Answer::Neutral);assert_eq!(infer(Dir::Reverse,Pol::Down,false),Answer::Ent);}
 #[test]fn cardinal_logic(){let a=tokenize("at least three");let b=tokenize("at least two");assert_eq!(q_relation(&a,&b).unwrap().direction,Dir::Forward);assert!(q_relation(&tokenize("some"),&tokenize("all")).is_none());}
 #[test]fn edited_span(){let a=tokenize("No green cubes move");let b=tokenize("No cubes move.");assert_eq!(edit(&a,&b),(1,2,1));}
}

// Application adapter: reuse the existing canonical cold graph verifier
// and actual sense retrieval. Lexical evidence is never a proof of
// an empirically acquired IDEA concept.
#[allow(dead_code)]
pub(crate) fn app_wordnet(dir:&Path,query:Option<(&str,&str)>)->Res<Value>{
 let d=load(dir)?;
 let meta=json!({"prior_sha":sha(&serde_json::to_vec(&d)?),"synsets":d.syn.len(),"edges":d.syn.values().map(|s|s.parents.len()).sum::<usize>(),"exceptions":d.exc.len(),"source":"Princeton WordNet 3.0","status":"candidate_prior_not_grounded_entailment"});
 let Some((a,b))=query else{return Ok(meta)};
 let l=Lex::new(d);
 let aa=tokenize(a);let bb=tokenize(b);
 let senses=|words:&[String]|['n','v','a','r'].into_iter().flat_map(|p|l.senses(words,p)).map(|sid|json!({"synset":sid,"lemmas":l.d.syn[&sid].lemmas})).collect::<Vec<_>>();
 let r=l.relation(&aa,&bb,None).map(|r|json!({"direction":format!("{:?}",r.direction),"all_senses_covered":r.strong,"witness":r.witness,"kind":r.kind}));
 Ok(json!({"prior":meta,"left":a,"right":b,"left_senses":senses(&aa),"right_senses":senses(&bb),"candidate_relation":r,"answer":null,"status":"lexical_prior_only"}))
}
