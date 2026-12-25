//! Monadic multi-premise consequence via exact type satisfiability.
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
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]struct Lit{p:String,pos:bool}
impl Lit{fn not(&self)->Self{Self{p:self.p.clone(),pos:!self.pos}}}
type Conj=Vec<Lit>;
#[derive(Clone,Debug,Serialize,Deserialize)]enum F{Forbid(Conj),Exists(Vec<Conj>),Ground(String,Vec<Conj>),And(Vec<F>)}
fn not(f:&F)->Vec<F>{match f{
 F::Forbid(c)=>vec![F::Exists(vec![c.clone()])],
 F::Exists(d)=>vec![F::And(d.iter().map(|c|F::Forbid(c.clone())).collect())],
 F::Ground(n,d)=>{let mut clauses:Vec<Conj>=vec![vec![]];for c in d{let mut next=vec![];for x in &clauses{for l in c{let mut z=x.clone();z.push(l.not());next.push(z)}}clauses=next;if clauses.len()>64{return vec![]}}vec![F::Ground(n.clone(),clauses)]},
 F::And(fs)=>fs.iter().flat_map(not).collect()
}}
fn lits(f:&F,set:&mut BTreeSet<String>){match f{F::Forbid(c)=>for l in c{set.insert(l.p.clone());},F::Exists(d)|F::Ground(_,d)=>for c in d{for l in c{set.insert(l.p.clone());}},F::And(fs)=>for f in fs{lits(f,set)}}}
fn collect(f:&F,forbid:&mut Vec<Conj>,exists:&mut Vec<Vec<Conj>>,ground:&mut BTreeMap<String,Vec<Vec<Conj>>>){match f{F::Forbid(c)=>forbid.push(c.clone()),F::Exists(d)=>exists.push(d.clone()),F::Ground(n,d)=>ground.entry(n.clone()).or_default().push(d.clone()),F::And(v)=>for f in v{collect(f,forbid,exists,ground)}}}
fn conj(c:&Conj,m:u64,idx:&BTreeMap<String,usize>)->bool{c.iter().all(|l|((m&(1<<idx[&l.p]))!=0)==l.pos)}
fn sat(fs:&[F])->Option<bool>{
 let mut set=BTreeSet::new();for f in fs{lits(f,&mut set)}if set.len()>19{return None}let idx:BTreeMap<_,_>=set.into_iter().enumerate().map(|(i,s)|(s,i)).collect();
 let mut forbid=vec![];let mut exists=vec![];let mut ground=BTreeMap::new();for f in fs{collect(f,&mut forbid,&mut exists,&mut ground)}
 let mut possible=false;let mut ew=vec![false;exists.len()];let mut gw:BTreeMap<_,bool>=ground.keys().map(|n|(n.clone(),false)).collect();
 for m in 0..(1u64<<idx.len()){
  if forbid.iter().any(|c|conj(c,m,&idx)){continue}possible=true;
  for(i,d)in exists.iter().enumerate(){if !ew[i]&&d.iter().any(|c|conj(c,m,&idx)){ew[i]=true}}
  for(n,g)in &ground{if !gw[n]&&g.iter().all(|d|d.iter().any(|c|conj(c,m,&idx))){gw.insert(n.clone(),true);}}
  if ew.iter().all(|x|*x)&&gw.values().all(|x|*x){return Some(true)}
 }Some(possible&&ew.iter().all(|x|*x)&&gw.values().all(|x|*x))
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Answer{Yes,No,Unknown,Abstain}
impl Answer{fn name(self)->&'static str{match self{Self::Yes=>"yes",Self::No=>"no",Self::Unknown=>"unknown",Self::Abstain=>"abstain"}}}
fn infer(ps:&[F],h:&F)->Answer{
 if sat(ps)!=Some(true){return Answer::Abstain}
 let mut yes=ps.to_vec();yes.push(h.clone());let y=sat(&yes);
 let ns=not(h);if ns.is_empty(){return Answer::Abstain}
 let mut n=false;for x in ns{let mut p=ps.to_vec();p.push(x);match sat(&p){Some(true)=>n=true,Some(false)=>{},None=>return Answer::Abstain}}
 match (y,n){(Some(true),false)=>Answer::Yes,(Some(false),true)=>Answer::No,(Some(true),true)=>Answer::Unknown,_=>Answer::Abstain}
}
fn tok(s:&str)->Vec<String>{let mut out=vec![];let mut w=String::new();for c in s.chars().flat_map(|x|x.to_lowercase()){if c.is_alphanumeric()||matches!(c,'-'|'\''|'’'){w.push(if c=='’'{'\''}else{c})}else if !w.is_empty(){out.push(std::mem::take(&mut w))}}
 if !w.is_empty(){out.push(w)}let mut v=vec![];for w in out{if let Some(x)=w.strip_suffix("n't"){v.push(x.into());v.push("not".into())}else{v.push(w)}}v}
fn det(w:&str)->bool{matches!(w,"a"|"an"|"the")}
fn cop(w:&str)->bool{matches!(w,"is"|"are"|"was"|"were"|"be")}
fn stop(w:&str)->bool{matches!(w,"or"|"if"|"unless"|"because"|"although"|"while"|"than"|"as"|"either"|"neither"|"only"|"most"|"many"|"few"|"at"|"least"|"exactly"|"every"|"each"|"all"|"some"|"no"|"both"|"any"|"who"|"which"|"that")}
fn noun(lex:&Lex,w:&str)->String{let l=lex.lemmas(w,'n');l.first().cloned().unwrap_or(w.into())}
fn lit(p:String,pos:bool)->Lit{Lit{p,pos}}
fn np(lex:&Lex,t:&[String],normalize:bool)->Option<Conj>{
 let t=if t.first().is_some_and(|x|det(x)){&t[1..]}else{t};
 if t.is_empty()||t.len()>8||t.iter().any(|x|stop(x)||x=="not"||x=="and"){return None}
 let colors=["red","blue","green","yellow","black","white","brown","purple","orange","pink","gray","grey","wooden","metallic","round","rectangular","square","striped","spotted"];
 let mut start=0;let mut c=vec![];while t.len()-start>1&&colors.contains(&t[start].as_str()){c.push(lit(format!("attr:{}",t[start]),true));start+=1}
 let mut words=t[start..].to_vec();
 if normalize{if let Some(w)=words.last_mut(){*w=noun(lex,w)}}
 if words.len()==1&&lex.has(&words[0],'a')&&!lex.has(&words[0],'n'){c.push(lit(format!("attr:{}",words[0]),true))}
 else{c.push(lit(format!("noun:{}",words.join("_")),true))}Some(c)
}
fn vp(lex:&Lex,t:&[String],normalize:bool)->Option<Conj>{
 if t.is_empty()||t.len()>13{return None}if t.iter().any(|s|stop(s)&&s!="at"){return None}
 let mut i=0;let mut neg=false;
 if cop(&t[0]){i+=1;if t.get(i).is_some_and(|x|x=="not"){neg=true;i+=1}let mut c=np(lex,&t[i..],normalize)?;if neg{if c.len()!=1{return None}c[0].pos=false}return Some(c)}
 let mut words=t.to_vec();if words.first().is_some_and(|x|matches!(x.as_str(),"do"|"does"|"did")){words.remove(0);}
 if words.first().is_some_and(|x|x=="not"||x=="never"){neg=true;words.remove(0);}
 if words.is_empty()||words.iter().any(|x|x=="not"||x=="and"){return None}
 if normalize{if words[0]=="has"||words[0]=="had"{words[0]="have".into()}else if let Some(v)=lex.verb(&words[0]){words[0]=v}words.retain(|w|!det(w));if words.len()>1{if let Some(w)=words.last_mut(){*w=noun(lex,w)}}}
 Some(vec![lit(format!("vp:{}",words.join("_")),!neg)])
}
fn boundary(lex:&Lex,t:&[String],start:usize)->Option<usize>{
 for i in start+1..t.len(){let w=&t[i];if cop(w)||matches!(w.as_str(),"have"|"has"|"had"|"do"|"does"|"did"|"will"|"would"|"can"|"could"|"must"|"may"|"might"|"should"){return Some(i)}
  let prev=t[i-1].as_str();if lex.has(w,'v')&&!matches!(prev,"of"|"in"|"on"|"with"|"for"|"the"|"a"|"an")&&(i+1==t.len()||w.ends_with("s")||w.ends_with("ed")||!lex.has(w,'n')){return Some(i)}
 }None
}
fn parse(lex:&Lex,s:&str,normalize:bool)->Option<F>{
 let t=tok(s);if t.len()<3||t.len()>27{return None}
 let (kind,start)=match t[0].as_str(){"all"|"every"|"each"=>("all",1),"some"|"a"|"an"=>("some",1),"no"=>("no",1),"not" if t.get(1).is_some_and(|x|x=="all"||x=="every")=>("notall",2),_=>("ground",0)};
 let i=boundary(lex,&t,start)?;
 let p=vp(lex,&t[i..],normalize)?;
 if kind=="ground"{
  let head=&t[..i];if head.is_empty()||head.len()>6||head.iter().any(|x|stop(x)||x=="and"||x=="not"){return None}
  // Proper names or definite descriptions only; generic bare plurals and
  // indefinite nonliteral reference are outside this model.
  if !s.chars().next()?.is_uppercase()&&!head.first().is_some_and(|w|w=="the"){return None}
  if !head[0].eq("the")&&head.len()>3{return None}
  let name=head.join("_");return Some(F::Ground(name,vec![p]))
 }
 let r=np(lex,&t[start..i],normalize)?;
 Some(match kind{"all"=>F::And(p.into_iter().map(|l|{let mut c=r.clone();c.push(l.not());F::Forbid(c)}).collect()),"some"=>{let mut c=r;c.extend(p);F::Exists(vec![c])},"no"=>{let mut c=r;c.extend(p);F::Forbid(c)},"notall"=>F::Exists(p.into_iter().map(|l|{let mut c=r.clone();c.push(l.not());c}).collect()),_=>return None})
}
#[derive(Deserialize)]struct Row{id:String,p:Vec<String>,h:String,label:String,#[serde(default)]genre:String}
#[derive(Default,Serialize)]struct Stats{n:usize,answered:usize,correct:usize,confusion:[[usize;4];3],same_baseline_correct:usize}
impl Stats{fn add(&mut self,a:Answer,g:Answer,base:Answer){let ix=|x|match x{Answer::Yes=>0,Answer::No=>1,Answer::Unknown=>2,Answer::Abstain=>3};self.n+=1;self.confusion[ix(g)][ix(a)]+=1;if a!=Answer::Abstain{self.answered+=1;self.correct+=usize::from(a==g);self.same_baseline_correct+=usize::from(base==g)}}}
fn eval(lex:&Lex,rows:&[Row])->Value{
 let mut m:BTreeMap<String,Stats>=BTreeMap::new();let mut cats:BTreeMap<String,BTreeMap<String,Stats>>=BTreeMap::new();let mut details=vec![];
 for r in rows{
  let g=match r.label.to_lowercase().as_str(){"yes"=>Answer::Yes,"no"=>Answer::No,"unknown"=>Answer::Unknown,_=>continue};
  let mut out:BTreeMap<String,Answer>=BTreeMap::new();let baseline=if r.p.iter().any(|x|tok(x)==tok(&r.h)){Answer::Yes}else{Answer::Unknown};out.insert("surface".into(),baseline);
  let mut info=json!({});
  for normalize in [false,true]{
   let name=if normalize{"normalized"}else{"literal"};let ps:Option<Vec<_>>=r.p.iter().map(|p|parse(lex,p,normalize)).collect();let h=parse(lex,&r.h,normalize);
   let a=match(&ps,&h){(Some(ps),Some(h))=>infer(ps,h),_=>Answer::Abstain};out.insert(name.into(),a);
   if normalize{let single=match(&ps,&h){(Some(ps),Some(h))=>{let mut yes=false;let mut no=false;for p in ps{let x=infer(&[p.clone()],h);yes|=x==Answer::Yes;no|=x==Answer::No}match(yes,no){(true,false)=>Answer::Yes,(false,true)=>Answer::No,_=>Answer::Unknown}},_=>Answer::Abstain};out.insert("single-premise".into(),single);info=json!({"premises":ps,"hypothesis":h});}
  }
  for(k,v)in &out{m.entry(k.clone()).or_default().add(*v,g,baseline);cats.entry(r.genre.clone()).or_default().entry(k.clone()).or_default().add(*v,g,baseline)}
  details.push(json!({"id":r.id,"gold":g.name(),"predictions":out.iter().map(|(k,v)|(k.clone(),v.name())).collect::<BTreeMap<_,_>>(),"typed":info}))
 }json!({"metrics":m,"categories":cats,"details":details,"prior_sha":lex.digest,"pairs":rows.len()})
}
fn arg(a:&[String],k:&str,d:&str)->String{a.windows(2).find(|p|p[0]==k).map(|p|p[1].clone()).unwrap_or(d.into())}
fn main()->Res<()>{let a:Vec<String>=std::env::args().skip(1).collect();let lex=load(Path::new(&arg(&a,"--prior","")))?;let raw=fs::read(arg(&a,"--data",""))?;let rows:Vec<Row>=serde_json::from_slice(&raw)?;let mut r=eval(&lex,&rows);r["source_sha"]=json!(sha(&raw));fs::write(arg(&a,"--out","report.json"),serde_json::to_vec_pretty(&r)?)?;println!("evaluated {} pairs with cold lexical graph",rows.len());Ok(())}
#[cfg(test)]mod tests{use super::*;
 fn all(a:&str,b:&str)->F{F::Forbid(vec![lit(a.into(),true),lit(b.into(),false)])}
 fn g(n:&str,p:&str)->F{F::Ground(n.into(),vec![vec![lit(p.into(),true)]])}
 #[test]fn multiple_premises(){let p=vec![all("dog","animal"),all("animal","living"),g("fido","dog")];assert_eq!(infer(&p,&g("fido","living")),Answer::Yes);assert_eq!(infer(&p,&g("fido","blue")),Answer::Unknown);}
 #[test]fn universal_not_existential(){let p=vec![all("dog","animal")];assert_eq!(infer(&p,&F::Exists(vec![vec![lit("dog".into(),true)]])),Answer::Unknown);}
 #[test]fn contradiction(){let p=vec![F::Forbid(vec![lit("dog".into(),true),lit("cat".into(),true)]),g("fido","dog")];assert_eq!(infer(&p,&g("fido","cat")),Answer::No);}
}
