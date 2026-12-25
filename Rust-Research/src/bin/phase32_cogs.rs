//! Evidence-induced lexical and construction compiler for COGS.
//! No POS labels, syntax tree, gold predicates or neural weights at inference.
use grafeo::{GrafeoDB,Value as V};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Sha256,Digest};
use std::{collections::{BTreeMap,BTreeSet},fs,path::Path};
type Res<T>=Result<T,Box<dyn std::error::Error>>;
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord,Hash,Serialize,Deserialize)]enum Arg{Var(usize),Name(String)}
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord,Hash,Serialize,Deserialize)]struct Atom{def:bool,p:String,suffix:String,args:Vec<Arg>}
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord,Hash,Serialize,Deserialize)]enum A{Var(usize),Name(usize),Child}
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord,Hash,Serialize,Deserialize)]struct TA{def:bool,head:usize,suffix:String,args:Vec<A>}
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]struct Rule{key:String,atoms:Vec<TA>,count:usize}
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]struct Lexeme{cat:String,lemma:String,count:usize}
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]struct Pp{preposition:String,determiner:String,suffix:String,def:bool,count:usize}
#[derive(Debug,Clone,Default,Serialize,Deserialize)]struct Memory{lex:BTreeMap<String,Vec<Lexeme>>,functions:BTreeSet<String>,frames:BTreeMap<String,BTreeMap<String,usize>>,rules:Vec<Rule>,wrap:Vec<Rule>,pp:Vec<Pp>,train_rows:usize,learned_rows:usize,primitive_rows:usize}
#[derive(Clone,Deserialize,Serialize)]struct Row{id:String,s:String,g:String,tag:String}
fn words(s:&str)->Vec<String>{s.split_whitespace().map(str::to_owned).collect()}
fn atom_parse(s:&str)->Option<Atom>{
 let mut t=words(s);let def=t.first().is_some_and(|x|x=="*");if def{t.remove(0);}
 let k=t.iter().position(|x|x=="(")?;if k==0||t.last()? !=")"{return None}let p=t[0].clone();let suffix=t[1..k].join(" ");
 let mut args=vec![];for a in t[k+1..t.len()-1].split(|x|x==","){if a.len()==3&&a[0]=="x"&&a[1]=="_"{args.push(Arg::Var(a[2].parse().ok()?))}else if a.len()==1{args.push(Arg::Name(a[0].clone()))}else{return None}}
 Some(Atom{def,p,suffix,args})
}
fn gold(s:&str)->Option<Vec<Atom>>{let mut a=s.split(" ; ").flat_map(|x|x.split(" AND ")).map(atom_parse).collect::<Option<Vec<_>>>()?;a.sort();a.dedup();Some(a)}
fn norm(s:&str)->String{s.to_lowercase()}
fn head(a:&Atom)->Option<usize>{match a.args.first()?{Arg::Var(i)=>Some(*i),_=>None}}
fn cat(a:&Atom)->&'static str{if a.suffix.is_empty()||a.suffix.contains("nmod"){"N"}else{"V"}}
fn namepos(w:&[String],n:&str)->Option<usize>{w.iter().position(|x|x==n)}
fn template(a:&Atom,w:&[String])->Option<TA>{
 let h=head(a)?;if h>=w.len(){return None}
 let args=a.args.iter().map(|a|match a{Arg::Var(i)if *i<w.len()=>Some(A::Var(*i)),Arg::Name(n)=>Some(A::Name(namepos(w,n)?)),_=>None}).collect::<Option<Vec<_>>>()?;
 Some(TA{def:a.def,head:h,suffix:a.suffix.clone(),args})
}
fn role_signature(roles:&BTreeSet<String>)->String{roles.iter().cloned().collect::<Vec<_>>().join("|")}
fn add_lex(m:&mut BTreeMap<String,BTreeMap<(String,String),usize>>,word:&str,cat:&str,lemma:&str){
 *m.entry(norm(word)).or_default().entry((cat.into(),lemma.into())).or_default()+=1;
}
fn learn(rows:&[Row])->Memory{
 let mut m=Memory{train_rows:rows.len(),..Default::default()};let mut lex=BTreeMap::<String,BTreeMap<(String,String),usize>>::new();
 let mut rules=BTreeMap::<(String,Vec<TA>),usize>::new();let mut wraps=BTreeMap::<(String,Vec<TA>),usize>::new();let mut pp=BTreeMap::<(String,String,String,bool),usize>::new();
 for r in rows{
  let w=words(&r.s);
  if w.len()==1&&r.tag=="primitive"{
   let z=words(&r.g);let roles:BTreeSet<_>=z.windows(3).filter(|x|x[1]=="."&&matches!(x[2].as_str(),"agent"|"theme"|"recipient"|"ccomp"|"xcomp")).map(|x|format!(". {}",x[2])).collect();
   if !roles.is_empty(){let lemma=z.windows(3).find(|x|x[1]=="."&&matches!(x[2].as_str(),"agent"|"theme"|"recipient"|"ccomp"|"xcomp")).map(|x|x[0].clone()).unwrap_or(w[0].clone());add_lex(&mut lex,&w[0],"V",&lemma);*m.frames.entry(lemma).or_default().entry(role_signature(&roles)).or_default()+=1;}
   else if r.g.starts_with("LAMBDA "){let lemma=z.windows(2).find(|x|x[1]=="(").map(|x|x[0].clone()).unwrap_or(w[0].clone());add_lex(&mut lex,&w[0],"N",&lemma);}
   else{add_lex(&mut lex,&w[0],"P",&r.g);}
   m.primitive_rows+=1;continue
  }
  let Some(g)=gold(&r.g)else{continue};let Some(t)=g.iter().map(|a|template(a,&w)).collect::<Option<Vec<_>>>()else{continue};
  let mut slots:Vec<_>=w.iter().map(|x|format!("F:{}",norm(x))).collect();let mut role=BTreeMap::<(usize,String),BTreeSet<String>>::new();let mut typed=BTreeMap::<usize,(String,String)>::new();let mut ok=true;
  for a in &g{let i=head(a).unwrap();let ty=cat(a).to_owned();if let Some(p)=typed.insert(i,(ty.clone(),a.p.clone())){if p!=(ty.clone(),a.p.clone()){ok=false;break}}
   if ty=="V"{role.entry((i,a.p.clone())).or_default().insert(a.suffix.clone());}
   for x in &a.args{if let Arg::Name(n)=x{let i=namepos(&w,n).unwrap();typed.insert(i,("P".into(),n.clone()));}}
  }
  if !ok{continue}
  for (i,(c,l))in typed{slots[i]=c.clone();add_lex(&mut lex,&w[i],&c,&l);}
  for x in &slots{if let Some(f)=x.strip_prefix("F:"){m.functions.insert(f.to_owned());}}
  for ((_,l),rs) in role{*m.frames.entry(l).or_default().entry(role_signature(&rs)).or_default()+=1;}
  let key=slots.join("|");*rules.entry((key,t.clone())).or_default()+=1;m.learned_rows+=1;
  // Induce PP noun modifier rewrite from a directly contiguous annotated arc.
  for a in &g{if !a.suffix.contains("nmod"){continue}let(Some(Arg::Var(i)),Some(Arg::Var(j)))=(a.args.first(),a.args.get(1))else{continue};
   if *j==*i+3&&slots[*i]=="N"&&slots[*j]=="N"&&slots[*i+1].starts_with("F:")&&slots[*i+2].starts_with("F:"){
    if let Some(dep)=g.iter().find(|q|q.suffix.is_empty()&&head(q)==Some(*j)){*pp.entry((slots[*i+1].clone(),slots[*i+2].clone(),a.suffix.clone(),dep.def)).or_default()+=1;}
   }}
  // Induce complement wrapping rule by finding annotated cross-span ccomp
  // with no other cross-boundary dependency. No hand-coded complementizer.
  for a in &t{if a.suffix!=". ccomp"{continue}let Some(A::Var(child))=a.args.get(1)else{continue};if *child<=a.head+1{continue}
   for split in a.head+2..=*child{if !slots[split-1].starts_with("F:"){continue}
    let mut p=vec![];let mut valid=true;let mut bridged=0;
    for x in &t{if x.head>=split{if x.args.iter().any(|a|match a{A::Var(i)|A::Name(i)=>*i<split,A::Child=>false}){valid=false;break}continue}
     let mut q=x.clone();for y in &mut q.args{match y{A::Var(i)if *i>=split=>{if x==a&&*i==*child{*y=A::Child;bridged+=1}else{valid=false}},A::Name(i)if *i>=split=>valid=false,_=>{}}}p.push(q)
    }
    if valid&&bridged==1&&p.iter().any(|x|x.head==a.head){p.sort();*wraps.entry((slots[..split].join("|"),p)).or_default()+=1;}
   }
  }
 }
 m.lex=lex.into_iter().map(|(w,x)|(w,x.into_iter().map(|((cat,lemma),count)|Lexeme{cat,lemma,count}).collect())).collect();
 m.rules=rules.into_iter().map(|((key,atoms),count)|Rule{key,atoms,count}).collect();m.wrap=wraps.into_iter().map(|((key,atoms),count)|Rule{key,atoms,count}).collect();m.pp=pp.into_iter().map(|((preposition,determiner,suffix,def),count)|Pp{preposition,determiner,suffix,def,count}).collect();m
}
fn digest(m:&Memory)->String{sha(&serde_json::to_vec(m).unwrap())}
fn persist(m:&Memory,p:&Path)->Res<()>{
 fs::create_dir_all(p)?;let file=p.join("cogs-grammar.grafeo");if file.exists(){return Err("existing graph".into())}
 let db=GrafeoDB::open(file)?;let dg=digest(m);let root=db.create_node_with_props(&["Grammar"],[("digest",V::from(dg.as_str())),("meta",V::from(serde_json::to_string(&(m.train_rows,m.learned_rows,m.primitive_rows))?.as_str()))])?;
 let mut categories=BTreeMap::new();for c in ["N","V","P"]{let n=db.create_node_with_props(&["LexicalClass"],[("name",V::from(c))])?;categories.insert(c,n);db.create_edge(root,n,"HAS_CLASS")?;}
 for (w,ls)in &m.lex{let n=db.create_node_with_props(&["WordForm"],[("surface",V::from(w.as_str())),("entries",V::from(serde_json::to_string(ls)?.as_str()))])?;db.create_edge(root,n,"HAS_FORM")?;let mut seen=BTreeSet::new();for l in ls{if seen.insert(l.cat.clone()){db.create_edge(n,categories[l.cat.as_str()],"EVIDENCED_CLASS")?;}}}
 for f in &m.functions{let n=db.create_node_with_props(&["FunctionWord"],[("surface",V::from(f.as_str()))])?;db.create_edge(root,n,"HAS_FUNCTION")?;}
 for (l,x)in &m.frames{let n=db.create_node_with_props(&["PredicateFrame"],[("lemma",V::from(l.as_str())),("evidence",V::from(serde_json::to_string(x)?.as_str()))])?;db.create_edge(root,n,"HAS_FRAME")?;}
 for (label,rr)in [("ClauseConstruction",&m.rules),("ComplementConstruction",&m.wrap)]{for r in rr{let n=db.create_node_with_props(&[label],[("key",V::from(r.key.as_str())),("evidence",V::from(serde_json::to_string(r)?.as_str()))])?;db.create_edge(root,n,"HAS_CONSTRUCTION")?;}}
 for r in &m.pp{let n=db.create_node_with_props(&["ModifierConstruction"],[("evidence",V::from(serde_json::to_string(r)?.as_str()))])?;db.create_edge(root,n,"HAS_MODIFIER")?;}
 db.close()?;fs::write(p.join("digest.txt"),dg)?;Ok(())
}
fn cold(p:&Path)->Res<Memory>{
 let db=GrafeoDB::open(p.join("cogs-grammar.grafeo"))?;let s=db.session();let mut m=Memory::default();let z=s.execute("MATCH (n:Grammar) RETURN n.digest,n.meta")?.into_rows();let d=z[0][0].as_str().ok_or("digest")?.to_owned();(m.train_rows,m.learned_rows,m.primitive_rows)=serde_json::from_str(z[0][1].as_str().ok_or("meta")?)?;
 for r in s.execute("MATCH (n:WordForm) RETURN n.surface,n.entries")?.into_rows(){m.lex.insert(r[0].as_str().ok_or("surface")?.into(),serde_json::from_str(r[1].as_str().ok_or("entries")?)?);}
 for r in s.execute("MATCH (n:FunctionWord) RETURN n.surface")?.into_rows(){m.functions.insert(r[0].as_str().ok_or("function")?.into());}
 for r in s.execute("MATCH (n:PredicateFrame) RETURN n.lemma,n.evidence")?.into_rows(){m.frames.insert(r[0].as_str().ok_or("lemma")?.into(),serde_json::from_str(r[1].as_str().ok_or("frame")?)?);}
 for (label,out)in [("ClauseConstruction",&mut m.rules),("ComplementConstruction",&mut m.wrap)]{for r in s.execute(&format!("MATCH (n:{label}) RETURN n.evidence"))?.into_rows(){out.push(serde_json::from_str(r[0].as_str().ok_or("rule")?)?);}out.sort();}
 for r in s.execute("MATCH (n:ModifierConstruction) RETURN n.evidence")?.into_rows(){m.pp.push(serde_json::from_str(r[0].as_str().ok_or("pp")?)?);}m.pp.sort();
 if digest(&m)!=d||fs::read_to_string(p.join("digest.txt"))?!=d{return Err("cold graph mismatch".into())}drop(s);db.close()?;Ok(m)
}
#[derive(Clone,Debug)]struct Candidate{atoms:Vec<Atom>,evidence:i64,rewrites:usize}
struct Engine<'a>{m:&'a Memory,rules:BTreeMap<String,Vec<&'a Rule>>,wraps:BTreeMap<String,Vec<&'a Rule>>,lemma:BTreeMap<String,Vec<Lexeme>>}
impl<'a> Engine<'a>{
 fn new(m:&'a Memory)->Self{let mut rules=BTreeMap::<String,Vec<&Rule>>::new();let mut wraps=BTreeMap::<String,Vec<&Rule>>::new();let mut lemma=BTreeMap::<String,Vec<Lexeme>>::new();
 for r in &m.rules{rules.entry(r.key.clone()).or_default().push(r);}for r in &m.wrap{wraps.entry(r.key.clone()).or_default().push(r);}
 for l in m.lex.values().flatten(){let x=lemma.entry(norm(&l.lemma)).or_default();if !x.iter().any(|q|q.cat==l.cat&&q.lemma==l.lemma){x.push(l.clone());}}
 Self{m,rules,wraps,lemma}}
 fn lex(&self,w:&str)->Vec<Lexeme>{let n=norm(w);let mut out=self.m.lex.get(&n).cloned().unwrap_or_default();
 if out.is_empty(){let mut base=vec![n.clone()];for (s,r)in [("s",""),("es",""),("ies","y"),("ed",""),("ed","e"),("ing",""),("ing","e")]{if n.len()>s.len()+1&&n.ends_with(s){base.push(format!("{}{r}",&n[..n.len()-s.len()]));}}
  for l in base{if let Some(x)=self.lemma.get(&l){out.extend(x.clone())}}}
 out.sort();out.dedup_by(|a,b|a.cat==b.cat&&a.lemma==b.lemma);out}
 fn keys(&self,w:&[String])->Vec<Vec<String>>{let mut k=vec![vec![]];for x in w{let mut c:BTreeSet<String>=self.lex(x).into_iter().map(|x|x.cat).collect();if self.m.functions.contains(&norm(x)){c.insert(format!("F:{}",norm(x)));}if c.is_empty(){return vec![]}let mut next=vec![];for a in &k{for x in &c{let mut z=a.clone();z.push(x.clone());next.push(z);if next.len()>48{return vec![]}}}k=next;}k}
 fn instantiate(&self,r:&Rule,w:&[String],slots:&[String],indices:&[usize],child:Option<usize>,typed:bool)->Option<Candidate>{
  let mut defs=BTreeMap::<usize,BTreeSet<String>>::new();for a in &r.atoms{if slots.get(a.head)?=="V"{defs.entry(a.head).or_default().insert(a.suffix.clone());}}
  let mut lemmas=BTreeMap::new();let mut evidence=(r.count.min(500)as i64);
  for (i,c) in slots.iter().enumerate(){if !matches!(c.as_str(),"N"|"V"|"P"){continue}
   let mut choices=vec![];for l in self.lex(&w[i]){if &l.cat!=c{continue}let mut score=0i64;
    if c=="V"&&typed{let mut roles=BTreeSet::new();let fs=self.m.frames.get(&l.lemma)?;for k in fs.keys(){roles.extend(k.split('|').map(str::to_owned));}
     let req=defs.get(&i).cloned().unwrap_or_default();if !req.is_subset(&roles){continue}score+=if fs.contains_key(&role_signature(&req)){10000}else{1000};score+=fs.get(&role_signature(&req)).copied().unwrap_or(0).min(100) as i64;
    }
    choices.push((score,l.lemma));
   }choices.sort();let (sc,lem)=choices.pop()?;if choices.last().is_some_and(|x|x.0==sc&&x.1!=lem){return None}lemmas.insert(i,lem);evidence+=sc;
  }
  let mut atoms=vec![];for a in &r.atoms{let p=lemmas.get(&a.head)?.clone();let args=a.args.iter().map(|a|match a{A::Var(i)=>Some(Arg::Var(*indices.get(*i)?)),A::Name(i)=>Some(Arg::Name(w.get(*i)?.clone())),A::Child=>Some(Arg::Var(child?))}).collect::<Option<Vec<_>>>()?;atoms.push(Atom{def:a.def,p,suffix:a.suffix.clone(),args});}
  atoms.sort();atoms.dedup();Some(Candidate{atoms,evidence,rewrites:0})
 }
 fn choose(mut c:Vec<Candidate>,strict:bool)->Option<Candidate>{
  if c.is_empty(){return None}c.sort_by_key(|x|(std::cmp::Reverse(x.rewrites),x.evidence));let top=c.pop()?;
  if strict&&c.iter().any(|x|x.rewrites==top.rewrites&&x.evidence==top.evidence&&x.atoms!=top.atoms){return None}Some(top)
 }
 fn parse(&self,w:&[String],ix:&[usize],typed:bool,recursive:bool,d:usize,budget:&mut usize)->Option<Candidate>{
  if d>14||w.len()>100||*budget==0{return None}*budget-=1;let ks=self.keys(w);let mut c=vec![];
  for k in &ks{if let Some(rr)=self.rules.get(&k.join("|")){for r in rr{if let Some(x)=self.instantiate(r,w,k,ix,None,typed){c.push(x)}}}}
  if !c.is_empty(){return Self::choose(c,true)}if !recursive{return None}
  // Learned contiguous nominal modifier: remove a child and reattach its
  // learned semantic fragment to the previous noun; position map is explicit.
  for k in &ks{for i in 0..k.len().saturating_sub(3){if k[i]!="N"||k[i+3]!="N"{continue}
   for r in &self.m.pp{if r.count<2||k[i+1]!=r.preposition||k[i+2]!=r.determiner{continue}
    let mut reduced=w.to_vec();let mut jj=ix.to_vec();reduced.drain(i+1..i+4);jj.drain(i+1..i+4);
    let Some(mut z)=self.parse(&reduced,&jj,typed,recursive,d+1,budget)else{continue};let left=self.lex(&w[i]).into_iter().filter(|l|l.cat=="N").map(|l|l.lemma).collect::<BTreeSet<_>>();let right=self.lex(&w[i+3]).into_iter().filter(|l|l.cat=="N").map(|l|l.lemma).collect::<BTreeSet<_>>();if left.len()!=1||right.len()!=1{continue}
    z.atoms.push(Atom{def:false,p:left.first().unwrap().clone(),suffix:r.suffix.clone(),args:vec![Arg::Var(ix[i]),Arg::Var(ix[i+3])]});
    z.atoms.push(Atom{def:r.def,p:right.first().unwrap().clone(),suffix:String::new(),args:vec![Arg::Var(ix[i+3])]});z.atoms.sort();z.atoms.dedup();z.rewrites+=1;z.evidence+=r.count.min(500)as i64;c.push(z)
   }
  }}
  // Learned clausal wrapper: parse suffix as its own clause, then attach
  // its root event to a prefix graph whose ccomp slot was learned.
  for k in &ks{for split in 2..w.len().saturating_sub(2){if let Some(rr)=self.wraps.get(&k[..split].join("|")){
   let Some(z)=self.parse(&w[split..],&ix[split..],typed,recursive,d+1,budget)else{continue};
   let child=z.atoms.iter().filter(|a|cat(a)=="V").filter_map(head).min();
   let Some(child)=child else{continue};
   for r in rr{if r.count<2{continue}if let Some(mut p)=self.instantiate(r,&w[..split],&k[..split],&ix[..split],Some(child),typed){p.atoms.extend(z.atoms.clone());p.atoms.sort();p.atoms.dedup();p.rewrites=z.rewrites+1;p.evidence+=z.evidence;c.push(p)}}
  }}}
  Self::choose(c,true)
 }
 fn run(&self,s:&str,typed:bool,recursive:bool)->Option<Candidate>{let w=words(s);self.parse(&w,&(0..w.len()).collect::<Vec<_>>(),typed,recursive,0,&mut 350)}
}
#[derive(Default,Serialize)]struct Stats{n:usize,answered:usize,correct:usize,atom_tp:usize,atom_pred:usize,atom_gold:usize,used_recursion:usize}
impl Stats{fn add(&mut self,c:Option<&Candidate>,g:&[Atom]){self.n+=1;self.atom_gold+=g.len();if let Some(c)=c{self.answered+=1;self.correct+=usize::from(c.atoms==g);self.atom_pred+=c.atoms.len();self.atom_tp+=c.atoms.iter().filter(|a|g.contains(a)).count();self.used_recursion+=usize::from(c.rewrites>0);}}}
fn eval(m:&Memory,r:&[Row])->Value{let e=Engine::new(m);let mut stats=BTreeMap::<String,Stats>::new();let mut cats=BTreeMap::<String,BTreeMap<String,Stats>>::new();let mut detail=vec![];let mut invalid=0;
 for x in r{let Some(g)=gold(&x.g)else{invalid+=1;continue};let mut out=json!({});for (k,t,rec) in [("untyped",false,false),("typed",true,false),("recursive",true,true)]{let c=e.run(&x.s,t,rec);stats.entry(k.into()).or_default().add(c.as_ref(),&g);cats.entry(x.tag.clone()).or_default().entry(k.into()).or_default().add(c.as_ref(),&g);out[k]=json!({"answered":c.is_some(),"correct":c.as_ref().is_some_and(|c|c.atoms==g),"rewrites":c.as_ref().map(|x|x.rewrites).unwrap_or(0)});}
 detail.push(json!({"id":x.id,"tag":x.tag,"predictions":out}));
 }json!({"metrics":stats,"categories":cats,"details":detail,"unsupported_gold":invalid,"memory_digest":digest(m)})}
fn arg(a:&[String],k:&str,d:&str)->String{a.windows(2).find(|p|p[0]==k).map(|x|x[1].clone()).unwrap_or(d.into())}
fn main()->Res<()>{let a:Vec<_>=std::env::args().skip(1).collect();let raw=fs::read(arg(&a,"--data",""))?;let rows:Vec<Row>=serde_json::from_slice(&raw)?;let p=arg(&a,"--memory","");let p=Path::new(&p);let mut r=if arg(&a,"--mode","eval")=="learn"{let m=learn(&rows);persist(&m,p)?;let c=cold(p)?;assert_eq!(digest(&m),digest(&c));json!({"digest":digest(&m),"train_rows":m.train_rows,"learned_rows":m.learned_rows,"primitive_rows":m.primitive_rows,"word_forms":m.lex.len(),"frames":m.frames.len(),"function_words":m.functions.len(),"clause_rules":m.rules.len(),"complement_rules":m.wrap.len(),"modifier_rules":m.pp.len()})}else{eval(&cold(p)?,&rows)};
 r["source_sha"]=json!(sha(&raw));fs::write(arg(&a,"--out","report.json"),serde_json::to_vec_pretty(&r)?)?;Ok(())}
#[cfg(test)]mod tests{use super::*;#[test]fn atom_anchor(){let g=gold("* dog ( x _ 1 ) ; pet . agent ( x _ 2 , x _ 1 ) AND pet . theme ( x _ 2 , Emma )").unwrap();assert_eq!(g.len(),3);assert!(g.iter().any(|a|a.def&&head(a)==Some(1)));}
#[test]fn learns_lexical_and_modifier_composition(){
 let row=|s:&str,g:&str,id:&str|Row{id:id.into(),s:s.into(),g:g.into(),tag:"toy".into()};
 let rows=[
  row("A fox chased a mouse .","fox ( x _ 1 ) AND chase . agent ( x _ 2 , x _ 1 ) AND chase . theme ( x _ 2 , x _ 4 ) AND mouse ( x _ 4 )","1"),
  row("A fox chased a mouse on a rug .","fox ( x _ 1 ) AND chase . agent ( x _ 2 , x _ 1 ) AND chase . theme ( x _ 2 , x _ 4 ) AND mouse ( x _ 4 ) AND mouse . nmod . on ( x _ 4 , x _ 7 ) AND rug ( x _ 7 )","2"),
  row("A dog chased a rabbit on a mat .","dog ( x _ 1 ) AND chase . agent ( x _ 2 , x _ 1 ) AND chase . theme ( x _ 2 , x _ 4 ) AND rabbit ( x _ 4 ) AND rabbit . nmod . on ( x _ 4 , x _ 7 ) AND mat ( x _ 7 )","3")];
 let m=learn(&rows);let e=Engine::new(&m);
 let a=e.run("A rabbit chased a fox .",true,false).unwrap();
 assert_eq!(a.atoms,gold("rabbit ( x _ 1 ) AND chase . agent ( x _ 2 , x _ 1 ) AND chase . theme ( x _ 2 , x _ 4 ) AND fox ( x _ 4 )").unwrap());
 let q="A fox on a rug chased a mouse .";assert!(e.run(q,true,false).is_none());
 let a=e.run(q,true,true).unwrap();assert_eq!(a.rewrites,1);
 assert_eq!(a.atoms,gold("fox ( x _ 1 ) AND fox . nmod . on ( x _ 1 , x _ 4 ) AND rug ( x _ 4 ) AND chase . agent ( x _ 5 , x _ 1 ) AND chase . theme ( x _ 5 , x _ 7 ) AND mouse ( x _ 7 )").unwrap())
}
}
