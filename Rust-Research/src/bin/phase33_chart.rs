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
 let db=GrafeoDB::open_read_only(p.join("cogs-grammar.grafeo"))?;let s=db.session();let mut m=Memory::default();let z=s.execute("MATCH (n:Grammar) RETURN n.digest,n.meta")?.into_rows();let d=z[0][0].as_str().ok_or("digest")?.to_owned();(m.train_rows,m.learned_rows,m.primitive_rows)=serde_json::from_str(z[0][1].as_str().ok_or("meta")?)?;
 for r in s.execute("MATCH (n:WordForm) RETURN n.surface,n.entries")?.into_rows(){m.lex.insert(r[0].as_str().ok_or("surface")?.into(),serde_json::from_str(r[1].as_str().ok_or("entries")?)?);}
 for r in s.execute("MATCH (n:FunctionWord) RETURN n.surface")?.into_rows(){m.functions.insert(r[0].as_str().ok_or("function")?.into());}
 for r in s.execute("MATCH (n:PredicateFrame) RETURN n.lemma,n.evidence")?.into_rows(){m.frames.insert(r[0].as_str().ok_or("lemma")?.into(),serde_json::from_str(r[1].as_str().ok_or("frame")?)?);}
 for (label,out)in [("ClauseConstruction",&mut m.rules),("ComplementConstruction",&mut m.wrap)]{for r in s.execute(&format!("MATCH (n:{label}) RETURN n.evidence"))?.into_rows(){out.push(serde_json::from_str(r[0].as_str().ok_or("rule")?)?);}out.sort();}
 for r in s.execute("MATCH (n:ModifierConstruction) RETURN n.evidence")?.into_rows(){m.pp.push(serde_json::from_str(r[0].as_str().ok_or("pp")?)?);}m.pp.sort();
 if digest(&m)!=d||fs::read_to_string(p.join("digest.txt"))?!=d{return Err("cold graph mismatch".into())}drop(s);drop(db);Ok(m)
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
fn phase32_main()->Res<()>{let a:Vec<_>=std::env::args().skip(1).collect();let raw=fs::read(arg(&a,"--data",""))?;let rows:Vec<Row>=serde_json::from_slice(&raw)?;let p=arg(&a,"--memory","");let p=Path::new(&p);let mut r=if arg(&a,"--mode","eval")=="learn"{let m=learn(&rows);persist(&m,p)?;let c=cold(p)?;assert_eq!(digest(&m),digest(&c));json!({"digest":digest(&m),"train_rows":m.train_rows,"learned_rows":m.learned_rows,"primitive_rows":m.primitive_rows,"word_forms":m.lex.len(),"frames":m.frames.len(),"function_words":m.functions.len(),"clause_rules":m.rules.len(),"complement_rules":m.wrap.len(),"modifier_rules":m.pp.len()})}else{eval(&cold(p)?,&rows)};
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

// A chart of independently learned contiguous constituent spans. NPs and
// clause subgraphs are compiled once, then reused with explicit head bindings.
const GAP:&str="__EXTERNAL_GAP__";
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]enum Ref3{Slot(usize),Gap,Query}
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]struct Arc3{h:usize,role:String,args:Vec<Ref3>}
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]struct Pattern3{kind:String,slots:Vec<String>,root:usize,arcs:Vec<Arc3>}
#[derive(Debug,Clone,Default,Serialize,Deserialize)]struct Grammar3{rules:BTreeMap<Pattern3,usize>,dets:BTreeMap<(String,bool),usize>,pp:BTreeMap<(String,String),usize>,rc:BTreeMap<String,usize>,wh:BTreeMap<Vec<String>,usize>,transfers:BTreeMap<(String,String),usize>,rows:usize,induced:usize,rejected:usize}
// JSON cannot canonically serialize composite map keys. Persist sorted records.
#[derive(Debug,Clone,Default,Serialize,Deserialize)]struct Records3{rules:Vec<(Pattern3,usize)>,dets:Vec<((String,bool),usize)>,pp:Vec<((String,String),usize)>,rc:Vec<(String,usize)>,wh:Vec<(Vec<String>,usize)>,transfers:Vec<((String,String),usize)>,rows:usize,induced:usize,rejected:usize}
impl From<&Grammar3> for Records3{fn from(g:&Grammar3)->Self{Self{rules:g.rules.iter().map(|(k,v)|(k.clone(),*v)).collect(),dets:g.dets.iter().map(|(k,v)|(k.clone(),*v)).collect(),pp:g.pp.iter().map(|(k,v)|(k.clone(),*v)).collect(),rc:g.rc.iter().map(|(k,v)|(k.clone(),*v)).collect(),wh:g.wh.iter().map(|(k,v)|(k.clone(),*v)).collect(),transfers:g.transfers.iter().map(|(k,v)|(k.clone(),*v)).collect(),rows:g.rows,induced:g.induced,rejected:g.rejected}}}
impl From<Records3> for Grammar3{fn from(r:Records3)->Self{Self{rules:r.rules.into_iter().collect(),dets:r.dets.into_iter().collect(),pp:r.pp.into_iter().collect(),rc:r.rc.into_iter().collect(),wh:r.wh.into_iter().collect(),transfers:r.transfers.into_iter().collect(),rows:r.rows,induced:r.induced,rejected:r.rejected}}}
fn dg3(g:&Grammar3)->String{sha(&serde_json::to_vec(&Records3::from(g)).unwrap())}
#[derive(Debug,Clone)]struct Span3{l:usize,r:usize,root:Arg,kind:String}
struct Induce3<'a>{w:&'a[String],g:&'a[Atom],mem:&'a mut Grammar3,stack:BTreeSet<usize>}
impl<'a> Induce3<'a>{
 fn np(&mut self,a:&Arg,depth:usize)->Option<Span3>{if depth>20{return None}let i=match a{Arg::Name(s)if s!="?"=>{let i=self.w.iter().position(|w|w==s)?;return Some(Span3{l:i,r:i+1,root:a.clone(),kind:"NP".into()})},Arg::Var(i)=>*i,_=>return None};
  let noun=self.g.iter().find(|x|head(x)==Some(i)&&x.suffix.is_empty())?;let l=i.checked_sub(1)?;let det=norm(self.w.get(l)?);if self.g.iter().any(|a|head(a)==Some(l)||a.args.iter().any(|x|matches!(x,Arg::Name(n)if n==&self.w[l]))){return None} // preceding non-anchored token: determiner candidate induced from the annotated nominal head
  *self.mem.dets.entry((det,noun.def)).or_default()+=1;
  if !self.stack.insert(i){return None}let mut r=i+1;
  let mut mods:Vec<_>=self.g.iter().filter(|x|head(x)==Some(i)&&x.suffix.contains("nmod")).cloned().collect();mods.sort_by_key(|x|match x.args.get(1){Some(Arg::Var(j))=>*j,_=>usize::MAX});
  for m in mods{let target=m.args.get(1)?;if m.suffix==". nmod"{let Arg::Var(ev)=target else{return None};let marker=norm(self.w.get(r)?);let body=self.event(*ev,Some(a.clone()),Some(r+1),None,depth+1)?;if body.l!=r+1||body.kind!="G"{return None}*self.mem.rc.entry(marker).or_default()+=1;r=body.r;}
   else{let child=self.np(target,depth+1)?;if child.l!=r+1{return None}let prep=norm(self.w.get(r)?);*self.mem.pp.entry((prep,m.suffix)).or_default()+=1;r=child.r;}}
  self.stack.remove(&i);Some(Span3{l,r,root:a.clone(),kind:"NP".into()})
 }
 fn event(&mut self,root:usize,gap:Option<Arg>,start:Option<usize>,end:Option<usize>,depth:usize)->Option<Span3>{if depth>20||!self.stack.insert(root){return None}
  // xcomp control stays in the same local rule, so its shared subject/role
  // references cannot be accidentally duplicated across a constituent boundary.
  let mut evs=BTreeSet::from([root]);loop{let before=evs.len();for a in self.g{if a.suffix==". xcomp"&&head(a).is_some_and(|h|evs.contains(&h)){if let Some(Arg::Var(j))=a.args.get(1){evs.insert(*j);}}}if evs.len()==before{break}}
  let ats:Vec<_>=self.g.iter().filter(|a|cat(a)=="V"&&head(a).is_some_and(|h|evs.contains(&h))).cloned().collect();if ats.is_empty(){return None}
  let mut chunks:BTreeMap<Arg,Span3>=BTreeMap::new();for i in &evs{chunks.insert(Arg::Var(*i),Span3{l:*i,r:*i+1,root:Arg::Var(*i),kind:"V".into()});}
  for a in &ats{for arg in a.args.iter().skip(1){if chunks.contains_key(arg)||gap.as_ref()==Some(arg)||matches!(arg,Arg::Name(s)if s=="?"){continue}
   let c=if a.suffix==". ccomp"{let Arg::Var(i)=arg else{return None};self.event(*i,gap.clone(),None,None,depth+1)?}else{self.np(arg,depth+1)?};chunks.insert(arg.clone(),c);}}
  let mut seq:Vec<_>=chunks.into_values().collect();seq.sort_by_key(|c|c.l);if seq.windows(2).any(|p|p[0].r>p[1].l){return None}let l=start.unwrap_or(seq.first()?.l);let r=end.unwrap_or(seq.last()?.r);if l>seq.first()?.l||r<seq.last()?.r||r>self.w.len(){return None}
  let mut slots=vec![];let mut pos=BTreeMap::new();let mut j=l;for c in &seq{while j<c.l{slots.push(format!("F:{}",norm(&self.w[j])));j+=1}pos.insert(c.root.clone(),slots.len());slots.push(c.kind.clone());j=c.r;}while j<r{slots.push(format!("F:{}",norm(&self.w[j])));j+=1}
  let mut arcs=vec![];let mut has_gap=seq.iter().any(|c|c.kind=="G");let mut has_q=seq.iter().any(|c|c.kind=="Q");
  for a in ats{let mut refs=vec![];for x in &a.args{let y=if gap.as_ref()==Some(x){has_gap=true;Ref3::Gap}else if matches!(x,Arg::Name(s)if s=="?"){has_q=true;Ref3::Query}else{Ref3::Slot(*pos.get(x)?)};refs.push(y)}arcs.push(Arc3{h:*pos.get(&Arg::Var(head(&a)?))?,role:a.suffix,args:refs});}
  arcs.sort();let root_slot=*pos.get(&Arg::Var(root))?;let kind=if has_gap{"G"}else if has_q{"Q"}else{"C"}.to_owned();let pat=Pattern3{kind:kind.clone(),slots,root:root_slot,arcs};
  *self.mem.rules.entry(pat.clone()).or_default()+=1;
  // Derive a reusable gap construction from a witnessed WH question. The
  // prefix (including auxiliary, if present) and role come from the aligned data.
  if kind=="Q"{let prefix=pat.slots.iter().take_while(|x|x.starts_with("F:")).count();if (1..=2).contains(&prefix)&&pat.slots[0].starts_with("F:")&&pat.arcs.iter().any(|a|a.args.contains(&Ref3::Query)){
    let pre:Vec<_>=pat.slots[..prefix].iter().map(|x|x[2..].to_owned()).collect();*self.mem.wh.entry(pre).or_default()+=1;
    let mut q=pat.clone();q.kind="G".into();q.slots.drain(..prefix);q.root-=prefix;for a in &mut q.arcs{a.h-=prefix;for x in &mut a.args{*x=match x{Ref3::Slot(i)=>Ref3::Slot(*i-prefix),Ref3::Query=>Ref3::Gap,Ref3::Gap=>Ref3::Gap}}}*self.mem.rules.entry(q).or_default()+=1;
  }}
  self.stack.remove(&root);Some(Span3{l,r,root:Arg::Var(root),kind})
 }
}
fn learn3(rows:&[Row],m:&Memory)->Grammar3{let mut q=Grammar3{rows:rows.len(),..Default::default()};
 for row in rows{if row.tag=="primitive"{continue}let Some(g)=gold(&row.g)else{q.rejected+=1;continue};let mut w=words(&row.s);if w.last().is_some_and(|x|x=="."||x=="?"){w.pop();}if w.is_empty(){continue}
  let roots:BTreeSet<_>=g.iter().filter(|a|cat(a)=="V").filter_map(head).collect();let deps:BTreeSet<_>=g.iter().filter(|a|matches!(a.suffix.as_str(),". ccomp"|". xcomp"|". nmod")).filter_map(|a|match a.args.get(1){Some(Arg::Var(i))=>Some(*i),_=>None}).collect();let roots:Vec<_>=roots.difference(&deps).copied().collect();
  let mut z=Induce3{w:&w,g:&g,mem:&mut q,stack:BTreeSet::new()};let ok=if roots.len()==1{z.event(roots[0],None,Some(0),Some(w.len()),0).is_some()}else if roots.is_empty(){let ns:Vec<_>=g.iter().filter(|a|a.suffix.is_empty()).filter_map(head).collect();if let Some(i)=ns.iter().min(){z.np(&Arg::Var(*i),0).is_some_and(|s|s.l==0&&s.r==w.len())}else{false}}else{false};if ok{q.induced+=1}else{q.rejected+=1}
 }
 // Frame transfer evidence is learned only between co-observed lexical frames.
 for f in m.frames.values(){for a in f.keys(){for b in f.keys(){if a!=b{*q.transfers.entry((a.clone(),b.clone())).or_default()+=1}}}}
 // Lift a learned clausal complement constructor to thread a single external
 // gap through the embedded clause, without changing its local semantic arcs.
 let rs:Vec<_>=q.rules.iter().filter(|(p,n)|p.kind=="C"&&**n>=3&&p.slots.contains(&"C".into())).map(|(p,n)|(p.clone(),*n)).collect();for(p,n)in rs{for (i,s)in p.slots.iter().enumerate(){if s=="C"{let mut z=p.clone();z.kind="G".into();z.slots[i]="G".into();*q.rules.entry(z).or_default()+=n;}}}q
}
fn save3(g:&Grammar3,p:&Path)->Res<()>{fs::create_dir_all(p)?;let file=p.join("constituent-chart.grafeo");if file.exists()||p.join("chart-digest.txt").exists(){return Err("existing chart graph or digest".into())}let db=GrafeoDB::open(file)?;let records=Records3::from(g);let root=db.create_node_with_props(&["ChartGrammar"],[("digest",V::from(dg3(g).as_str())),("meta",V::from(serde_json::to_string(&(g.rows,g.induced,g.rejected))?.as_str()))])?;
 for (label,kind,rr) in [("ClausePattern","RULE",records.rules.iter().map(|r|serde_json::to_string(r)).collect::<Result<Vec<_>,_>>()?),("DeterminerEvidence","DET",records.dets.iter().map(|r|serde_json::to_string(r)).collect::<Result<Vec<_>,_>>()?),("PrepositionEvidence","PP",records.pp.iter().map(|r|serde_json::to_string(r)).collect::<Result<Vec<_>,_>>()?),("RelativeMarker","RC",records.rc.iter().map(|r|serde_json::to_string(r)).collect::<Result<Vec<_>,_>>()?),("QuestionPrefix","WH",records.wh.iter().map(|r|serde_json::to_string(r)).collect::<Result<Vec<_>,_>>()?),("RoleTransfer","TRANSFER",records.transfers.iter().map(|r|serde_json::to_string(r)).collect::<Result<Vec<_>,_>>()?)]{
  for x in rr{let n=db.create_node_with_props(&[label],[("evidence",V::from(x.as_str()))])?;db.create_edge(root,n,kind)?;}}
 db.close()?;fs::write(p.join("chart-digest.txt"),dg3(g))?;Ok(())}
fn load3(p:&Path)->Res<Grammar3>{let db=GrafeoDB::open_read_only(p.join("constituent-chart.grafeo"))?;let s=db.session();let z=s.execute("MATCH (n:ChartGrammar) RETURN n.digest,n.meta")?.into_rows();let d=z[0][0].as_str().ok_or("digest")?.to_owned();let (rows,induced,rejected)=serde_json::from_str(z[0][1].as_str().ok_or("meta")?)?;let mut r=Records3{rows,induced,rejected,..Default::default()};
 macro_rules! read{($field:ident,$label:literal)=>{for a in s.execute(concat!("MATCH (n:",$label,") RETURN n.evidence"))?.into_rows(){r.$field.push(serde_json::from_str(a[0].as_str().ok_or("evidence")?)?)}r.$field.sort();}}read!(rules,"ClausePattern");read!(dets,"DeterminerEvidence");read!(pp,"PrepositionEvidence");read!(rc,"RelativeMarker");read!(wh,"QuestionPrefix");read!(transfers,"RoleTransfer");drop(s);drop(db);let g=Grammar3::from(r);if dg3(&g)!=d||fs::read_to_string(p.join("chart-digest.txt"))?!=d{return Err("cold constituent graph digest mismatch".into())}Ok(g)}
#[derive(Debug,Clone)]struct Cand3{root:Arg,lemma:String,atoms:Vec<Atom>,score:i64,transfers:usize}
fn evidence3(n:usize)->i64{(n.max(1).ilog2()+1)as i64}
fn canon3(a:&mut Vec<Atom>){a.sort();a.dedup()}
fn top3(mut x:Vec<Cand3>,limit:usize)->Vec<Cand3>{x.sort_by(|a,b|b.score.cmp(&a.score).then(a.atoms.cmp(&b.atoms)).then(a.root.cmp(&b.root)));let mut out=vec![];for c in x{if !out.iter().any(|z:&Cand3|z.root==c.root&&z.atoms==c.atoms&&z.lemma==c.lemma){out.push(c);if out.len()>=limit{break}}}out}
fn replace_gap(a:&mut [Atom],r:&Arg){for z in a{for x in &mut z.args{if matches!(x,Arg::Name(s)if s==GAP){*x=r.clone()}}}}
fn has_gap3(a:&[Atom])->bool{a.iter().any(|z|z.args.iter().any(|x|matches!(x,Arg::Name(s)if s==GAP)))}
type Chart3=BTreeMap<(String,usize,usize),Vec<Cand3>>;
fn get3<'a>(ch:&'a Chart3,k:&str,l:usize,r:usize)->&'a[Cand3]{ch.get(&(k.into(),l,r)).map(Vec::as_slice).unwrap_or(&[])}
// Provisional A16 authored-simulator frame, scoped to exact physical tokens.
// This provider cannot create grammar rules or modify historical Memory.
struct ProvisionalFrame<'a>{surface:&'a str,indices:BTreeSet<usize>}
// Check the learned construction itself, not just its unordered signature.
// R1 attests raw slot0-V-slot1 with agent=slot0, theme=slot1. Only the
// already learned active constructions and their single explicit gaps apply.
fn compatible_provisional_pattern(p:&Pattern3,slot:usize)->bool{
 let (agent,theme)=match (p.kind.as_str(),p.slots.iter().map(String::as_str).collect::<Vec<_>>().as_slice(),slot){
  ("C",["NP","V","NP"],1)=>(Ref3::Slot(0),Ref3::Slot(2)),
  ("G",["V","NP"],0)=>(Ref3::Gap,Ref3::Slot(1)),
  ("G",["NP","V"],1)=>(Ref3::Slot(0),Ref3::Gap),
  _=>return false
 };
 p.root==slot&&p.arcs.len()==2&&[(". agent",agent),(". theme",theme)].iter().all(|(role,arg)|
    p.arcs.iter().any(|a|a.h==slot&&a.role==*role&&a.args==[Ref3::Slot(slot),arg.clone()]))
}
struct Parser3<'a>{base:Engine<'a>,g:&'a Grammar3,patterns:Vec<(&'a Pattern3,usize)>,transfer:bool,provisional:Option<ProvisionalFrame<'a>>}
impl<'a> Parser3<'a>{
 fn new(m:&'a Memory,g:&'a Grammar3,transfer:bool)->Self{Self{base:Engine::new(m),g,patterns:g.rules.iter().filter(|(_,n)|**n>=2).map(|(p,n)|(p,*n)).collect(),transfer,provisional:None}}
 fn frames(&self,l:&str,req:&BTreeSet<String>)->Option<(i64,usize)>{let f=self.base.m.frames.get(l)?;let s=role_signature(req);if let Some(n)=f.get(&s){return Some((80+evidence3(*n),0))}let mut best=None;
  for (k,n) in f{let src:BTreeSet<_>=k.split('|').map(str::to_owned).collect();if req.is_subset(&src){let v=(30+evidence3(*n),0);best=Some(best.map_or(v,|b:(i64,usize)|b.max(v)));}else if self.transfer&&self.g.transfers.get(&(k.clone(),s.clone())).copied().unwrap_or(0)>=3&&req.difference(&src).all(|z|matches!(z.as_str(),". agent"|". theme"))&&src.difference(req).all(|z|matches!(z.as_str(),". agent"|". theme")){let v=(5+evidence3(*n),1);best=Some(best.map_or(v,|b:(i64,usize)|b.max(v)));}}
  best
 }
 fn leaf(&self,w:&[String],lex:&[Vec<Lexeme>],p:&Pattern3,slot:usize,i:usize)->Vec<Cand3>{let key=&p.slots[slot];if let Some(f)=key.strip_prefix("F:"){if norm(&w[i])==f{return vec![Cand3{root:Arg::Var(i),lemma:String::new(),atoms:vec![],score:0,transfers:0}]}return vec![]}
  if key!="V"{return vec![]}let rs:BTreeSet<_>=p.arcs.iter().filter(|a|a.h==slot).map(|a|a.role.clone()).collect();let mut out=vec![];for l in &lex[i]{if l.cat!="V"{continue}
   if self.provisional.as_ref().is_some_and(|f|f.indices.contains(&i)&&f.surface==l.lemma){
     if compatible_provisional_pattern(p,slot){out.push(Cand3{root:Arg::Var(i),lemma:l.lemma.clone(),atoms:vec![],score:0,transfers:0})}
     continue // no fallback, role transfer, subset, or manufactured frame score
   }
   if let Some((sc,t))=self.frames(&l.lemma,&rs){out.push(Cand3{root:Arg::Var(i),lemma:l.lemma.clone(),atoms:vec![],score:sc,transfers:t})}}top3(out,3)
 }
 fn match_rule(&self,w:&[String],lex:&[Vec<Lexeme>],ch:&Chart3,p:&Pattern3,n:usize,l:usize,r:usize)->Vec<Cand3>{if p.slots.len()>r-l{return vec![]}let mut states=vec![(l,Vec::<Cand3>::new(),0i64)];for (j,s) in p.slots.iter().enumerate(){let mut next=vec![];let rem=p.slots.len()-j-1;for (i,seq,sc) in states{if i>=r||i+1+rem>r{continue}if matches!(s.as_str(),"NP"|"C"|"G"|"Q"){
    let last=r-rem;for end in i+1..=last{if j+1==p.slots.len()&&end!=r{continue}for c in get3(ch,s,i,end){let mut q=seq.clone();q.push(c.clone());next.push((end,q,sc+c.score));}}
   }else{for c in self.leaf(w,lex,p,j,i){let mut q=seq.clone();let sum=sc+c.score;q.push(c);next.push((i+1,q,sum));}}
   }next.sort_by(|a,b|b.2.cmp(&a.2));next.truncate(100);states=next;if states.is_empty(){return vec![]}}
  let mut out=vec![];for (i,seq,sc) in states{if i!=r{continue}let mut atoms:Vec<_>=seq.iter().flat_map(|x|x.atoms.clone()).collect();let mut valid=true;for a in &p.arcs{let Some(h)=seq.get(a.h)else{valid=false;break};let args=a.args.iter().map(|x|match x{Ref3::Slot(i)=>seq.get(*i).map(|c|c.root.clone()),Ref3::Gap=>Some(Arg::Name(GAP.into())),Ref3::Query=>Some(Arg::Name("?".into()))}).collect::<Option<Vec<_>>>();let Some(args)=args else{valid=false;break};atoms.push(Atom{def:false,p:h.lemma.clone(),suffix:a.role.clone(),args});}if !valid{continue}canon3(&mut atoms);if p.kind=="G"&&!has_gap3(&atoms){continue}let root=seq[p.root].root.clone();out.push(Cand3{root,lemma:seq[p.root].lemma.clone(),atoms,score:sc+evidence3(n),transfers:seq.iter().map(|x|x.transfers).sum()});}top3(out,5)
 }
 fn candidates(&self,s:&str)->Vec<Cand3>{self.candidates_with(s,&BTreeMap::new())}
 fn candidates_with(&self,s:&str,extra:&BTreeMap<usize,Vec<Lexeme>>)->Vec<Cand3>{let mut w=words(s);let question=w.last().is_some_and(|x|x=="?");if w.last().is_some_and(|x|x=="."||x=="?"){w.pop();}let n=w.len();if n==0||n>80{return vec![]}let lex:Vec<_>=w.iter().enumerate().map(|(i,x)|{let mut v=self.base.lex(x);if let Some(e)=extra.get(&i){v.extend(e.iter().cloned());v.sort();v.dedup_by(|a,b|a.cat==b.cat&&a.lemma==b.lemma);}v}).collect();let mut ch=Chart3::new();
  for len in 1..=n{for l in 0..=n-len{let r=l+len;let mut np=vec![];if len==1{for q in &lex[l]{if q.cat=="P"&&q.lemma!="?"{np.push(Cand3{root:Arg::Name(w[l].clone()),lemma:q.lemma.clone(),atoms:vec![],score:0,transfers:0});}}}
   if len==2{for ((d,def),num) in &self.g.dets{if d!=&norm(&w[l])||*num<2{continue}for q in &lex[l+1]{if q.cat=="N"{np.push(Cand3{root:Arg::Var(l+1),lemma:q.lemma.clone(),atoms:vec![Atom{def:*def,p:q.lemma.clone(),suffix:"".into(),args:vec![Arg::Var(l+1)]}],score:evidence3(*num),transfers:0});}}}}
   if len>=4{let mid=l+2; // noun + exactly one attested modifier, recursively right-branching
    for left in get3(&ch,"NP",l,mid){for ((prep,suffix),count) in &self.g.pp{if *count<2||prep!=&norm(&w[mid]){continue}for right in get3(&ch,"NP",mid+1,r){if !matches!(left.root,Arg::Var(_)){continue}let mut atoms=left.atoms.clone();atoms.extend(right.atoms.clone());atoms.push(Atom{def:false,p:left.lemma.clone(),suffix:suffix.clone(),args:vec![left.root.clone(),right.root.clone()]});canon3(&mut atoms);np.push(Cand3{root:left.root.clone(),lemma:left.lemma.clone(),atoms,score:left.score+right.score+evidence3(*count),transfers:left.transfers+right.transfers});}}
    if let Some(count)=self.g.rc.get(&norm(&w[mid])){if *count>=2{for rc in get3(&ch,"G",mid+1,r){let mut atoms=rc.atoms.clone();replace_gap(&mut atoms,&left.root);atoms.extend(left.atoms.clone());atoms.push(Atom{def:false,p:left.lemma.clone(),suffix:". nmod".into(),args:vec![left.root.clone(),rc.root.clone()]});canon3(&mut atoms);np.push(Cand3{root:left.root.clone(),lemma:left.lemma.clone(),atoms,score:left.score+rc.score+evidence3(*count),transfers:left.transfers+rc.transfers});}}}}
   }if !np.is_empty(){ch.insert(("NP".into(),l,r),top3(np,5));}
   let mut sets=BTreeMap::<String,Vec<Cand3>>::new();for (p,count) in &self.patterns{if p.slots.len()>len{continue}let min=p.slots.len();let any=p.slots.iter().any(|x|matches!(x.as_str(),"NP"|"C"|"G"|"Q"));if !any&&min!=len{continue}if let Some(x)=p.slots.first(){if let Some(f)=x.strip_prefix("F:"){if norm(&w[l])!=f{continue}}else if x=="V"&&!lex[l].iter().any(|x|x.cat=="V"){continue}else if x=="NP"&&!(lex[l].iter().any(|x|x.cat=="P")||self.g.dets.keys().any(|(d,_)|d==&norm(&w[l]))){continue}}
    if let Some(x)=p.slots.last(){if let Some(f)=x.strip_prefix("F:"){if norm(&w[r-1])!=f{continue}}else if x=="V"&&!lex[r-1].iter().any(|x|x.cat=="V"){continue}}
    let q=self.match_rule(&w,&lex,&ch,p,*count,l,r);if !q.is_empty(){sets.entry(p.kind.clone()).or_default().extend(q)}
   }for(k,v)in sets{ch.insert((k,l,r),top3(v,5));}
  }}
  let mut result=if question{get3(&ch,"Q",0,n).to_vec()}else{let mut x=get3(&ch,"C",0,n).to_vec();if x.is_empty(){x.extend(get3(&ch,"NP",0,n).to_vec())}x};
  if question{for (pref,count) in &self.g.wh{if *count<2||n<=pref.len()||!w[..pref.len()].iter().zip(pref).all(|(a,b)|norm(a)==*b){continue}for c in get3(&ch,"G",pref.len(),n){let mut z=c.clone();replace_gap(&mut z.atoms,&Arg::Name("?".into()));canon3(&mut z.atoms);z.score+=evidence3(*count);result.push(z)}}}
  top3(result,2)
 }
 fn parse(&self,s:&str)->Option<Cand3>{let result=self.candidates(s);let z=result.first()?;if result.get(1).is_some_and(|c|c.score==z.score&&c.atoms!=z.atoms){return None}if has_gap3(&z.atoms){return None}Some(z.clone())
 }
}
fn eval3(m:&Memory,g:&Grammar3,r:&[Row])->Value{let e=Engine::new(m);let a=Parser3::new(m,g,false);let b=Parser3::new(m,g,true);let mut stats=BTreeMap::<String,Stats>::new();let mut cats=BTreeMap::<String,BTreeMap<String,Stats>>::new();let mut details=vec![];let mut invalid=0;let mut transfers=0;let mut extensional=0;let mut definite=0;let mut withheld=0;
 for (i,x)in r.iter().enumerate(){let Some(gold)=gold(&x.g)else{invalid+=1;continue};let baseline=e.run(&x.s,true,true);let strict=a.parse(&x.s);if let Some(c)=&strict{if let Some((_f,d))=extensional3(&c.atoms){extensional+=1;definite+=usize::from(!d.is_empty());}else{withheld+=1}}let candidates=[("phase32",baseline),("chart_strict",strict.map(|c|Candidate{atoms:c.atoms,evidence:c.score,rewrites:1})),("chart_transfer",b.parse(&x.s).map(|c|{transfers+=c.transfers;Candidate{atoms:c.atoms,evidence:c.score,rewrites:1}}))];let mut out=json!({});for(k,c)in candidates{stats.entry(k.into()).or_default().add(c.as_ref(),&gold);cats.entry(x.tag.clone()).or_default().entry(k.into()).or_default().add(c.as_ref(),&gold);out[k]=json!({"answered":c.is_some(),"correct":c.as_ref().is_some_and(|c|c.atoms==gold)});}
 details.push(json!({"id":x.id,"tag":x.tag,"predictions":out}));if i%500==0{eprintln!("evaluated {i}/{}",r.len())}}
 json!({"metrics":stats,"categories":cats,"details":details,"unsupported_gold":invalid,"transfer_uses":transfers,"extensional_projection":extensional,"projection_with_definite_presupposition":definite,"projection_withheld":withheld,"memory_digest":digest(m),"chart_digest":dg3(g)})}
fn main()->Res<()>{let a:Vec<_>=std::env::args().skip(1).collect();let mode=arg(&a,"--mode","eval");if mode=="parse"||mode=="compare"{let p=arg(&a,"--memory","");let p=Path::new(&p);let m=cold(p)?;let g=load3(p)?;let parser=Parser3::new(&m,&g,false);let input=arg(&a,"--sentence","");let first=parser.parse(&input);let result=if mode=="parse"{if let Some(c)=first{let fol=extensional3(&c.atoms);json!({"input":input,"status":"candidate","meaning_graph":c.atoms,"root":c.root,"extensional_projection":fol.as_ref().map(|(f,_)|format!("{f:?}")),"definite_presupposition_anchors":fol.as_ref().map(|(_,d)|d),"note":"Learned bounded candidate, not a guarantee of reference, truth or unrestricted English. Complement and question propositions are not flattened into asserted facts."})}else{json!({"input":input,"status":"abstain"})}}else{let h=arg(&a,"--hypothesis","");let second=parser.parse(&h);let f=first.as_ref().and_then(|c|extensional3(&c.atoms));let q=second.as_ref().and_then(|c|extensional3(&c.atoms));let status=if let(Some((f,d)),Some((q,e)))=(f,q){if d.is_empty()&&e.is_empty(){logic31::infer(&[f],&q).name()}else{"abstain_definite_reference"}}else{"abstain_unparsed_or_nonextensional"};json!({"premise":input,"hypothesis":h,"formal_candidate_entailment":status,"note":"Only the positive extensional event-graph candidates are compared; not a claim about arbitrary English truth."})};println!("{}",serde_json::to_string_pretty(&result)?);return Ok(())}let raw=fs::read(arg(&a,"--data",""))?;let rows:Vec<Row>=serde_json::from_slice(&raw)?;let p=arg(&a,"--memory","");let p=Path::new(&p);let mut r=if arg(&a,"--mode","eval")=="learn"{let m=learn(&rows);persist(&m,p)?;let g=learn3(&rows,&m);save3(&g,p)?;assert_eq!(digest(&m),digest(&cold(p)?));assert_eq!(dg3(&g),dg3(&load3(p)?));json!({"digest":digest(&m),"chart_digest":dg3(&g),"train_rows":m.train_rows,"chart_induced":g.induced,"chart_rejected":g.rejected,"word_forms":m.lex.len(),"frames":m.frames.len(),"chart_rules":g.rules.len(),"rules_by_kind":g.rules.keys().fold(BTreeMap::<String,usize>::new(),|mut a,r|{*a.entry(r.kind.clone()).or_default()+=1;a}),"det_evidence":Records3::from(&g).dets,"pp_evidence":Records3::from(&g).pp,"rc_evidence":g.rc,"wh_evidence":Records3::from(&g).wh,"transfer_classes":g.transfers.len()})}else{eval3(&cold(p)?,&load3(p)?,&rows)};r["source_sha"]=json!(sha(&raw));fs::write(arg(&a,"--out","report.json"),serde_json::to_vec_pretty(&r)?)?;Ok(())}

#[path="phase31/logic.rs"]mod logic31; use logic31 as logic; #[path="phase31/resolution.rs"]mod resolution;
// Conservative bridge to the existing shared first-order IR. Complement
// content is not asserted as true; questions are open rather than facts.
// A definite noun has a separate presuppositional marker: this bridge is only
// its existential weakening, never a proof of uniqueness or reference.
fn extensional3(atoms:&[Atom])->Option<(logic31::F,Vec<usize>)>{use logic31::*;if atoms.is_empty()||atoms.iter().any(|a|matches!(a.suffix.as_str(),". ccomp"|". xcomp")||a.args.iter().any(|x|matches!(x,Arg::Name(s)if s=="?"||s==GAP))){return None}
 let mut vs=BTreeSet::new();let mut definite=vec![];let mut fs=vec![];
 for a in atoms{if a.def{definite.push(head(a)?)}let ts=a.args.iter().map(|x|match x{Arg::Name(n)=>c(n),Arg::Var(i)=>{vs.insert(*i);v(&format!("x{i}"))}}).collect();fs.push(atom(&format!("{}{}",a.p,a.suffix),ts));}
 let mut f=and(fs);for i in vs.iter().rev(){f=ex(&format!("x{i}"),f)}definite.sort();definite.dedup();Some((f,definite))}
#[cfg(test)]mod chart_tests{use super::*;
 fn row(s:&str,g:&str,id:&str)->Row{Row{id:id.into(),s:s.into(),g:g.into(),tag:"toy".into()}}
 fn rows()->Vec<Row>{vec![
 row("A fox chased a mouse .","fox ( x _ 1 ) AND chase . agent ( x _ 2 , x _ 1 ) AND chase . theme ( x _ 2 , x _ 4 ) AND mouse ( x _ 4 )","a"),
 row("A dog chased a rabbit .","dog ( x _ 1 ) AND chase . agent ( x _ 2 , x _ 1 ) AND chase . theme ( x _ 2 , x _ 4 ) AND rabbit ( x _ 4 )","b"),
 row("A fox chased a mouse on a rug .","fox ( x _ 1 ) AND chase . agent ( x _ 2 , x _ 1 ) AND chase . theme ( x _ 2 , x _ 4 ) AND mouse ( x _ 4 ) AND mouse . nmod . on ( x _ 4 , x _ 7 ) AND rug ( x _ 7 )","c"),
 row("A dog chased a rabbit on a mat .","dog ( x _ 1 ) AND chase . agent ( x _ 2 , x _ 1 ) AND chase . theme ( x _ 2 , x _ 4 ) AND rabbit ( x _ 4 ) AND rabbit . nmod . on ( x _ 4 , x _ 7 ) AND mat ( x _ 7 )","d"),
 row("A fox chased a mouse that a dog chased .","fox ( x _ 1 ) AND chase . agent ( x _ 2 , x _ 1 ) AND chase . theme ( x _ 2 , x _ 4 ) AND mouse ( x _ 4 ) AND mouse . nmod ( x _ 4 , x _ 8 ) AND dog ( x _ 7 ) AND chase . agent ( x _ 8 , x _ 7 ) AND chase . theme ( x _ 8 , x _ 4 )","e"),
 row("A dog chased a rabbit that a fox chased .","dog ( x _ 1 ) AND chase . agent ( x _ 2 , x _ 1 ) AND chase . theme ( x _ 2 , x _ 4 ) AND rabbit ( x _ 4 ) AND rabbit . nmod ( x _ 4 , x _ 8 ) AND fox ( x _ 7 ) AND chase . agent ( x _ 8 , x _ 7 ) AND chase . theme ( x _ 8 , x _ 4 )","f"),
 row("A mouse was chased by a fox .","mouse ( x _ 1 ) AND chase . theme ( x _ 3 , x _ 1 ) AND chase . agent ( x _ 3 , x _ 6 ) AND fox ( x _ 6 )","g"),
 row("A rabbit was chased by a dog .","rabbit ( x _ 1 ) AND chase . theme ( x _ 3 , x _ 1 ) AND chase . agent ( x _ 3 , x _ 6 ) AND dog ( x _ 6 )","h"),
 row("A fox hoped that a mouse chased a rabbit .","fox ( x _ 1 ) AND hope . agent ( x _ 2 , x _ 1 ) AND hope . ccomp ( x _ 2 , x _ 6 ) AND mouse ( x _ 5 ) AND chase . agent ( x _ 6 , x _ 5 ) AND chase . theme ( x _ 6 , x _ 8 ) AND rabbit ( x _ 8 )","i"),
 row("A dog hoped that a rabbit chased a mouse .","dog ( x _ 1 ) AND hope . agent ( x _ 2 , x _ 1 ) AND hope . ccomp ( x _ 2 , x _ 6 ) AND rabbit ( x _ 5 ) AND chase . agent ( x _ 6 , x _ 5 ) AND chase . theme ( x _ 6 , x _ 8 ) AND mouse ( x _ 8 )","j"),
 row("What did a fox chase ?","fox ( x _ 3 ) AND chase . agent ( x _ 4 , x _ 3 ) AND chase . theme ( x _ 4 , ? )","k"),
 row("What did a dog chase ?","dog ( x _ 3 ) AND chase . agent ( x _ 4 , x _ 3 ) AND chase . theme ( x _ 4 , ? )","l"),
 ]}
 #[test]fn chart_writer_rebuilds_and_never_overwrites() {
  let base=std::env::temp_dir().join(format!("idea-a7-chart-writer-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
  let rows=rows();let m=learn(&rows);let g=learn3(&rows,&m);let expected=dg3(&g);
  let result=(||->Res<()>{
   for name in ["first","second"]{
    let p=base.join(name);persist(&m,&p)?;save3(&g,&p)?;
    let frozen=load3(&p)?;assert_eq!(dg3(&frozen),expected);
    assert_eq!(digest(&cold(&p)?),digest(&m));
    assert!(save3(&g,&p).is_err());assert_eq!(dg3(&load3(&p)?),expected);
    let parser=Parser3::new(&m,&frozen,false);
    assert!(parser.parse("A rabbit was chased by a fox .").is_some());
   }Ok(())
  })();
  let _=fs::remove_dir_all(&base);result.unwrap();
 }
 #[test]fn nested_pp_and_relative(){let m=learn(&rows());let g=learn3(&rows(),&m);let p=Parser3::new(&m,&g,false);
 let q=p.parse("A fox on a rug on a mat chased a rabbit .").unwrap();assert_eq!(q.atoms,gold("fox ( x _ 1 ) AND fox . nmod . on ( x _ 1 , x _ 4 ) AND rug ( x _ 4 ) AND rug . nmod . on ( x _ 4 , x _ 7 ) AND mat ( x _ 7 ) AND chase . agent ( x _ 8 , x _ 1 ) AND chase . theme ( x _ 8 , x _ 10 ) AND rabbit ( x _ 10 )").unwrap());
 let q=p.parse("A fox that a dog that a rabbit chased chased chased a mouse .").unwrap();assert_eq!(q.atoms,gold("fox ( x _ 1 ) AND fox . nmod ( x _ 1 , x _ 9 ) AND dog ( x _ 4 ) AND dog . nmod ( x _ 4 , x _ 8 ) AND rabbit ( x _ 7 ) AND chase . agent ( x _ 8 , x _ 7 ) AND chase . theme ( x _ 8 , x _ 4 ) AND chase . agent ( x _ 9 , x _ 4 ) AND chase . theme ( x _ 9 , x _ 1 ) AND chase . agent ( x _ 10 , x _ 1 ) AND chase . theme ( x _ 10 , x _ 12 ) AND mouse ( x _ 12 )").unwrap());}
 #[test]fn mathematical_bridge_polarity(){use logic31::*;let m=learn(&rows());let g=learn3(&rows(),&m);let p=Parser3::new(&m,&g,false);let f=extensional3(&p.parse("A rabbit chased a fox .").unwrap().atoms).unwrap().0;let h=extensional3(&p.parse("A fox was chased by a rabbit .").unwrap().atoms).unwrap().0;let bad=extensional3(&p.parse("A fox chased a rabbit .").unwrap().atoms).unwrap().0;assert_eq!(infer(&[f.clone()],&h),Answer::Yes);assert_eq!(infer(&[h],&f),Answer::Yes);assert_ne!(infer(&[f],&bad),Answer::Yes);let c=p.parse("A fox hoped that a mouse chased a rabbit .").unwrap();assert!(extensional3(&c.atoms).is_none());let q=p.parse("What did a rabbit chase ?").unwrap();assert!(q.atoms.iter().any(|a|a.args.contains(&Arg::Name("?".into()))));assert!(extensional3(&q.atoms).is_none());}
}

// The application embeds the historical learned parser rather than building
// another grammar. Public adapter exposes only verified memory + JSON graphs.
#[allow(dead_code)]
pub(crate) struct LearnedChart { m: Memory, g: Grammar3 }
#[allow(dead_code)]
impl LearnedChart {
    pub(crate) fn load(path: &Path) -> Res<Self> {
        Ok(Self { m: cold(path)?, g: load3(path)? })
    }
    pub(crate) fn metadata(&self) -> Value {
        json!({"grammar_digest": digest(&self.m), "chart_digest": dg3(&self.g),
               "word_forms":self.m.lex.len(),"verb_frames":self.m.frames.len(),
               "chart_rules":self.g.rules.len(),"training_rows":self.m.train_rows})
    }
    pub(crate) fn parse_json(&self, tokens: &str) -> Value {
        self.parse_extra_json(tokens,&BTreeMap::new())
    }
    pub(crate) fn lexical_categories(&self,word:&str)->Vec<String>{Engine::new(&self.m).lex(word).into_iter().map(|l|l.cat).collect()}
    pub(crate) fn has_function(&self,word:&str)->bool{self.m.functions.contains(&norm(word))}
    /// Read-only evidence from the exact registered Grammar3. Relative
    /// marker support comes from the same rc rule used by candidates_with;
    /// WH prefixes and indefinite determiners use the same normalized keys.
    /// This is a bounded syntax prior, not a derivation completeness proof.
    pub(crate) fn relative_scope_evidence(&self,tokens:&str)->Value{
        let w=words(tokens);
        let relative_markers=w.iter().enumerate().filter_map(|(i,s)|
            self.g.rc.get(&norm(s)).filter(|n|**n>=2).map(|n|json!({"index":i,"surface":s,"support":n}))
        ).collect::<Vec<_>>();
        let indefinite_determiners=w.iter().enumerate().filter_map(|(i,s)|
            self.g.dets.get(&(norm(s),false)).filter(|n|**n>=2).map(|n|json!({"index":i,"surface":s,"support":n}))
        ).collect::<Vec<_>>();
        let wh_prefixes=self.g.wh.iter().filter(|(p,n)|**n>=2&&w.len()>p.len()&&
            w.iter().zip(p.iter()).all(|(s,k)|norm(s)==*k))
            .map(|(p,n)|json!({"surfaces":p,"support":n})).collect::<Vec<_>>();
        json!({"relative_markers":relative_markers,"indefinite_determiners":indefinite_determiners,"wh_prefixes":wh_prefixes})
    }
    pub(crate) fn has_verb_frame(&self,lemma:&str)->bool{self.m.frames.contains_key(lemma)}
    pub(crate) fn parse_bridge_json(&self,tokens:&str,forms:&BTreeMap<usize,Vec<(String,String)>>)->Value{
        let extra=forms.iter().map(|(i,entries)|(*i,entries.iter().map(|(cat,lemma)|Lexeme{cat:cat.clone(),lemma:lemma.clone(),count:0}).collect())).collect();
        self.parse_extra_json(tokens,&extra)
    }
    fn parse_extra_json(&self,tokens:&str,extra:&BTreeMap<usize,Vec<Lexeme>>)->Value{
        let parser=Parser3::new(&self.m,&self.g,false);
        Self::candidate_json(tokens,parser.candidates_with(tokens,extra))
    }
    /// A16 narrow internal entry point. Caller has already reverified the
    /// entire R1 capsule. Unknown exact physical form only, no lexical bridge.
    pub(crate) fn parse_provisional_frame_json(&self,tokens:&str,surface:&str)->Res<Value>{
        if !self.lexical_categories(surface).is_empty()||self.has_function(surface)||self.has_verb_frame(surface){return Err("A16 surface collides with registered lexical/frame prior".into())}
        let w=words(tokens);
        let indices=w.iter().enumerate().filter(|(_,t)|t.as_str()==surface).map(|(i,_)|i).collect::<BTreeSet<_>>();
        let extra=indices.iter().map(|i|(*i,vec![Lexeme{cat:"V".into(),lemma:surface.into(),count:0}])).collect();
        let mut parser=Parser3::new(&self.m,&self.g,false);
        let pattern_evidence=parser.patterns.iter().filter(|(p,_)|compatible_provisional_pattern(p,p.root)).map(|(p,n)|json!({"pattern":p,"support":n})).collect::<Vec<_>>();
        parser.provisional=Some(ProvisionalFrame{surface,indices:indices.clone()});
        let mut out=Self::candidate_json(tokens,parser.candidates_with(tokens,&extra));
        out["provisional_frame_provider"]=json!({"surface":surface,"physical_token_indices":indices,
            "compatible_learned_patterns":pattern_evidence,"source_frame_score":0,"zero_fabricated_support":true,
            "exact_signature_only":true,"role_transfer":false,"candidate_census_complete":false});
        Ok(out)
    }
    fn candidate_json(tokens:&str,mut candidates:Vec<Cand3>)->Value{
        let question=tokens.split_whitespace().last()==Some("?");
        let to_json=|c:&Cand3| {
            let fol=if question { None } else {extensional3(&c.atoms)};
            json!({"meaning_graph":c.atoms,"root":c.root,"root_lemma":c.lemma,
                   "evidence_score":c.score,"role_transfers":c.transfers,
                   "extensional_projection":fol.as_ref().map(|(f,_)|format!("{f:?}")),
                   "definite_presupposition_anchors":fol.as_ref().map(|(_,d)|d)})
        };
        let alternatives:Vec<_>=candidates.iter().map(to_json).collect();
        let reason=match candidates.first(){
            None=>Some("no_complete_learned_derivation"),
            Some(z) if candidates.get(1).is_some_and(|c|c.score==z.score&&(c.atoms!=z.atoms||c.root!=z.root))=>Some("tied_semantic_candidates"),
            Some(z) if has_gap3(&z.atoms)=>Some("unbound_gap"),
            _=>None,
        };
        if let Some(reason)=reason {return json!({"status":"abstain","reason":reason,"candidates":alternatives});}
        let mut selected=to_json(&candidates.remove(0));
        selected["status"]=json!("candidate");
        selected["candidates"]=json!(alternatives);
        selected
    }
    pub(crate) fn compare_candidates(p:&Value,h:&Value)->Value{
        let get=|v:&Value| {
            if v["status"]!="candidate"||v["extensional_projection"].is_null(){return None;}
            let a=serde_json::from_value::<Vec<Atom>>(v["meaning_graph"].clone()).ok()?;
            extensional3(&a)
        };
        let status=match (get(p),get(h)){
            (Some((f,d)),Some((q,e))) if d.is_empty()&&e.is_empty()=>logic31::infer(&[f],&q).name(),
            (Some(_),Some(_))=>"abstain_definite_reference",
            _=>"abstain_unparsed_or_nonextensional",
        };
        json!({"formal_candidate_entailment":status})
    }
    pub(crate) fn compare_json(&self,p:&str,h:&str)->Value{
        let parser=Parser3::new(&self.m,&self.g,false);
        let get=|s:&str| {
            if s.split_whitespace().last()==Some("?") || self.parse_json(s)["status"]!="candidate" {return None;}
            parser.parse(s).and_then(|c|extensional3(&c.atoms))
        };
        let status=match (get(p),get(h)){
            (Some((f,d)),Some((q,e))) if d.is_empty()&&e.is_empty()=>logic31::infer(&[f],&q).name(),
            (Some(_),Some(_))=>"abstain_definite_reference",
            _=>"abstain_unparsed_or_nonextensional",
        };
        json!({"formal_candidate_entailment":status})
    }
}
