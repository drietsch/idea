//! Exact typed numeric and relational program induction from observation.
//! No hidden weights. Structural size only determines search order; exact
//! feedback constrains executable meaning.
use grafeo::{GrafeoDB,Value as V};
use serde::{Deserialize,Serialize};use serde_json::{json,Value};use sha2::{Sha256,Digest};
use std::{collections::{BTreeMap,BTreeSet},fs,path::Path,io::{BufRead,BufReader,Write},process::{Child,ChildStdin,ChildStdout,Command,Stdio}};
type Res<T>=Result<T,Box<dyn std::error::Error>>;
const TASKS:&[(&str,usize,bool)]=&[("distance",2,true),("left of",2,false),("above",2,false),("larger than",2,false),("next to",2,false),("upper left of",2,false),("horizontally between",3,false)];
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Obs{id:String,objects:[[i64;3];3]}
#[derive(Clone,Debug,Serialize,Deserialize,PartialOrd,Ord,PartialEq,Eq)]enum Num{Read(usize,usize),Const(i64),Sub(Box<Num>,Box<Num>),Add(Box<Num>,Box<Num>),Abs(Box<Num>),Min(Box<Num>,Box<Num>),Max(Box<Num>,Box<Num>),Call(String,Vec<usize>)}
#[derive(Clone,Debug,Serialize,Deserialize,PartialOrd,Ord,PartialEq,Eq)]enum Pred{Lt(Num,Num),Eq(Num,Num),And(Box<Pred>,Box<Pred>),Or(Box<Pred>,Box<Pred>),Call(String,Vec<usize>)}
#[derive(Clone,Debug,Serialize,Deserialize,PartialOrd,Ord,PartialEq,Eq)]enum Program{Numeric(Num),Boolean(Pred)}
type Book=BTreeMap<String,Program>;
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn N(x:Num)->Box<Num>{Box::new(x)}fn P(x:Pred)->Box<Pred>{Box::new(x)}
impl Num{
 fn cost(&self)->usize{match self{Self::Read(..)|Self::Const(..)|Self::Call(..)=>1,Self::Abs(x)=>1+x.cost(),Self::Sub(a,b)|Self::Add(a,b)|Self::Min(a,b)|Self::Max(a,b)=>1+a.cost()+b.cost()}}
 fn references(&self,out:&mut BTreeSet<String>){match self{Self::Call(k,_)=>{out.insert(k.clone());},Self::Abs(x)=>x.references(out),Self::Sub(a,b)|Self::Add(a,b)|Self::Min(a,b)|Self::Max(a,b)=>{a.references(out);b.references(out)},_=>{}}}
 fn eval(&self,o:&Obs,args:&[usize],book:&Book)->i64{match self{Self::Read(a,k)=>o.objects[args[*a]][*k],Self::Const(x)=>*x,Self::Sub(a,b)=>a.eval(o,args,book)-b.eval(o,args,book),Self::Add(a,b)=>a.eval(o,args,book)+b.eval(o,args,book),Self::Abs(a)=>a.eval(o,args,book).abs(),Self::Min(a,b)=>a.eval(o,args,book).min(b.eval(o,args,book)),Self::Max(a,b)=>a.eval(o,args,book).max(b.eval(o,args,book)),Self::Call(k,m)=>book[k].eval(o,&m.iter().map(|x|args[*x]).collect::<Vec<_>>(),book)}}
}
impl Pred{
 fn cost(&self)->usize{match self{Self::Call(..)=>1,Self::Lt(a,b)|Self::Eq(a,b)=>1+a.cost()+b.cost(),Self::And(a,b)|Self::Or(a,b)=>1+a.cost()+b.cost()}}
 fn references(&self,out:&mut BTreeSet<String>){match self{Self::Call(k,_)=>{out.insert(k.clone());},Self::Lt(a,b)|Self::Eq(a,b)=>{a.references(out);b.references(out)},Self::And(a,b)|Self::Or(a,b)=>{a.references(out);b.references(out)}}}
 fn eval(&self,o:&Obs,args:&[usize],book:&Book)->bool{match self{Self::Lt(a,b)=>a.eval(o,args,book)<b.eval(o,args,book),Self::Eq(a,b)=>a.eval(o,args,book)==b.eval(o,args,book),Self::And(a,b)=>a.eval(o,args,book)&&b.eval(o,args,book),Self::Or(a,b)=>a.eval(o,args,book)||b.eval(o,args,book),Self::Call(k,m)=>book[k].eval(o,&m.iter().map(|x|args[*x]).collect::<Vec<_>>(),book)!=0}}
}
impl Program{
 fn cost(&self)->usize{match self{Self::Numeric(n)=>n.cost(),Self::Boolean(p)=>p.cost()}}
 fn refs(&self)->BTreeSet<String>{let mut r=BTreeSet::new();match self{Self::Numeric(n)=>n.references(&mut r),Self::Boolean(p)=>p.references(&mut r)}r}
 fn eval(&self,o:&Obs,args:&[usize],book:&Book)->i64{match self{Self::Numeric(n)=>n.eval(o,args,book),Self::Boolean(p)=>i64::from(p.eval(o,args,book))}}
}
fn arithmetic()->Vec<Num>{
 // Field positions, not word meanings. Integer axis and magnitude fields.
 let mut basis=BTreeSet::new();for a in 0..2{for k in 0..3{basis.insert(Num::Read(a,k));}}
 for c in 0..=3{basis.insert(Num::Const(c));}
 let mut deltas=vec![];for k in 0..3{for (a,b) in [(0,1),(1,0)]{let d=Num::Sub(N(Num::Read(a,k)),N(Num::Read(b,k)));basis.insert(d.clone());let ab=Num::Abs(N(d));basis.insert(ab.clone());deltas.push(ab);}}
 for a in &deltas{for b in &deltas{
  if a<=b{basis.insert(Num::Add(N(a.clone()),N(b.clone())));basis.insert(Num::Min(N(a.clone()),N(b.clone())));basis.insert(Num::Max(N(a.clone()),N(b.clone())));}
  basis.insert(Num::Sub(N(a.clone()),N(b.clone())));
 }}
 basis.into_iter().collect()
}
fn binary_predicates(book:&Book)->Vec<Pred>{
 let mut out=BTreeSet::new();let mut ar=arithmetic();
 for (k,v)in book{if matches!(v,Program::Numeric(_)){for m in [vec![0,1],vec![1,0]]{ar.push(Num::Call(k.clone(),m));}}}
 // Comparison across same measured field and computed quantities.
 for k in 0..3{for (a,b)in [(0,1),(1,0)]{out.insert(Pred::Lt(Num::Read(a,k),Num::Read(b,k)));out.insert(Pred::Eq(Num::Read(a,k),Num::Read(b,k)));}}
 for a in ar{for c in 0..=3{
  out.insert(Pred::Lt(a.clone(),Num::Const(c)));out.insert(Pred::Lt(Num::Const(c),a.clone()));out.insert(Pred::Eq(a.clone(),Num::Const(c)));
 }}
 let calls:Vec<_>=book.iter().filter(|(_,v)|matches!(v,Program::Boolean(_))).flat_map(|(k,_)|[Pred::Call(k.clone(),vec![0,1]),Pred::Call(k.clone(),vec![1,0])]).collect();
 for a in &calls{out.insert(a.clone());for b in &calls{if a<b{out.insert(Pred::And(P(a.clone()),P(b.clone())));out.insert(Pred::Or(P(a.clone()),P(b.clone())));}}}
 out.into_iter().collect()
}
fn ternary_predicates(book:&Book)->Vec<Pred>{
 let mut atoms=vec![];
 for(k,p)in book{if matches!(p,Program::Boolean(_)){for(a,b)in [(0,1),(1,0),(0,2),(2,0)]{atoms.push((a+b,Pred::Call(k.clone(),vec![a,b])));}}}
 let mut clauses=BTreeSet::new();for (i,(a,p))in atoms.iter().enumerate(){for (b,q) in &atoms[i+1..]{if a!=b{let(mut x,mut y)=(p.clone(),q.clone());if x>y{std::mem::swap(&mut x,&mut y)}clauses.insert(Pred::And(P(x),P(y)));}}}
 let clauses:Vec<_>=clauses.into_iter().collect();let mut out=clauses.clone();
 for (i,p)in clauses.iter().enumerate(){for q in &clauses[i+1..]{out.push(Pred::Or(P(p.clone()),P(q.clone())));}}
 out
}
struct Teacher{child:Child,stdin:ChildStdin,stdout:BufReader<ChildStdout>}
impl Teacher{fn new(script:&str,seed:&str,n:usize)->Res<Self>{let mut child=Command::new("python").args([script,"serve","--seed",seed,"--n",&n.to_string()]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;let stdin=child.stdin.take().ok_or("stdin")?;let stdout=BufReader::new(child.stdout.take().ok_or("stdout")?);Ok(Self{child,stdin,stdout})}fn ask(&mut self,q:Value)->Res<Value>{writeln!(self.stdin,"{}",q)?;self.stdin.flush()?;let mut s=String::new();self.stdout.read_line(&mut s)?;Ok(serde_json::from_str(&s)?)}fn stop(mut self)->Res<()>{writeln!(self.stdin,"{{\"op\":\"stop\"}}")?;self.stdin.flush()?;assert!(self.child.wait()?.success());Ok(())}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Evidence{task:String,index:Option<usize>,value:Option<i64>,prediction:Option<i64>,kind:String,candidates:usize,checks:usize}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Memory{programs:Book,arity:BTreeMap<String,usize>,observations:Vec<Obs>,evidence:Vec<Evidence>,training_sha:String,prior_digest:String}
fn digest(m:&Memory)->String{sha(&serde_json::to_vec(m).unwrap())}
fn args(arity:usize)->Vec<usize>{(0..arity).collect()}
fn synthesize(o:&[Obs],t:&mut Teacher,training_sha:String,prior_digest:String)->Res<Memory>{
 let mut m=Memory{programs:Book::new(),arity:BTreeMap::new(),observations:o.to_vec(),evidence:vec![],training_sha,prior_digest};
 for &(task,n,numeric)in TASKS{
  let cand:Vec<Program>=if numeric{arithmetic().into_iter().map(Program::Numeric).collect()}else if n==2{binary_predicates(&m.programs).into_iter().map(Program::Boolean).collect()}else{ternary_predicates(&m.programs).into_iter().map(Program::Boolean).collect()};
  let a=args(n);
  // Sort structurally, evaluate each candidate once, deduplicate equivalent
  // training observation vectors by canonical structural ordering.
  let mut cand=cand;cand.sort_by(|x,y|x.cost().cmp(&y.cost()).then(y.refs().len().cmp(&x.refs().len())).then(x.cmp(y)));
  let mut seen=BTreeSet::new();let mut surviving=vec![];
  for p in cand{let values:Vec<_>=o.iter().map(|x|p.eval(x,&a,&m.programs)).collect();if seen.insert(values.clone()){surviving.push((p,values))}}
  let mut known=BTreeSet::new();let mut rounds=0;let mut active=0;
  loop{
    rounds+=1;if rounds>200||surviving.is_empty(){return Err(format!("no exact program: {task}").into())}
    let score=surviving.len();let ps=&surviving[0].1;
    if score>1&&active<8{
      // Only experiment allocation uses counts. No scores participate in
      // interpretation: each surviving candidate agrees with all feedback.
      let next=(0..o.len()).filter(|i|!known.contains(i)).map(|i|{
        let mut hist=BTreeMap::<i64,usize>::new();for(_,v)in &surviving{*hist.entry(v[i]).or_default()+=1;}
        (score-*hist.values().max().unwrap(),std::cmp::Reverse(i))
      }).max();
      if let Some((split,std::cmp::Reverse(i)))=next{if split>0{
        let r=t.ask(json!({"op":"query","task":task,"index":i}))?;let y=r["value"].as_i64().ok_or("label")?;known.insert(i);m.evidence.push(Evidence{task:task.into(),index:Some(i),value:Some(y),prediction:None,kind:"distinguishing".into(),candidates:score,checks:1});surviving.retain(|(_,p)|p[i]==y);active+=1;continue
      }}
    }
    let r=t.ask(json!({"op":"counterexample","task":task,"predictions":ps}))?;let checks=r["checked"].as_u64().ok_or("check")? as usize;
    if let Some(i)=r["index"].as_u64(){let i=i as usize;let y=r["value"].as_i64().ok_or("label")?;assert_ne!(ps[i],y);assert!(known.insert(i));m.evidence.push(Evidence{task:task.into(),index:Some(i),value:Some(y),prediction:Some(ps[i]),kind:"counterexample".into(),candidates:score,checks});surviving.retain(|(_,p)|p[i]==y);}
    else{assert_eq!(checks,o.len());m.evidence.push(Evidence{task:task.into(),index:None,value:None,prediction:None,kind:"all_training_verified".into(),candidates:score,checks});let p=surviving[0].0.clone();eprintln!("{task}: {p:?}; rounds {rounds}");m.programs.insert(task.into(),p);m.arity.insert(task.into(),n);break}
  }
 }
 Ok(m)
}
fn persist(m:&Memory,p:&Path)->Res<()>{
 fs::create_dir_all(p)?;let db=GrafeoDB::open(p.join("spatial.grafeo"))?;
 let root=db.create_node_with_props(&["SpatialMemory"],[("digest",V::from(digest(m).as_str())),("meta",V::from(serde_json::to_string(&(&m.training_sha,&m.prior_digest))?.as_str()))])?;
 let mut ids=BTreeMap::new();
 for(name,pr)in &m.programs{let n=db.create_node_with_props(&["WordMeaning"],[("word",V::from(name.as_str())),("arity",V::from(m.arity[name] as i64))])?;let d=db.create_node_with_props(&["Program"],[("record",V::from(serde_json::to_string(pr)?.as_str()))])?;db.create_edge(root,n,"KNOWS")?;db.create_edge(n,d,"DEFINED_BY")?;ids.insert(name.clone(),n);}
 for(name,pr)in &m.programs{for r in pr.refs(){db.create_edge(ids[name],ids[&r],"CALLS")?;}}
 let mut obsids=vec![];for(i,o)in m.observations.iter().enumerate(){let n=db.create_node_with_props(&["Observation"],[("idx",V::from(i as i64)),("record",V::from(serde_json::to_string(o)?.as_str()))])?;db.create_edge(root,n,"OBSERVED")?;obsids.push(n);}
 for(i,e)in m.evidence.iter().enumerate(){let n=db.create_node_with_props(&["Evidence"],[("idx",V::from(i as i64)),("record",V::from(serde_json::to_string(e)?.as_str()))])?;db.create_edge(ids[&e.task],n,"TESTED_BY")?;if let Some(i)=e.index{db.create_edge(n,obsids[i],"ABOUT")?;}}
 db.close()?;fs::write(p.join("digest.txt"),digest(m))?;Ok(())
}
fn cold(p:&Path)->Res<Memory>{
 let db=GrafeoDB::open(p.join("spatial.grafeo"))?;let s=db.session();let root=s.execute("MATCH (n:SpatialMemory) RETURN n.digest,n.meta")?.into_rows();let d=root[0][0].as_str().ok_or("digest")?.to_owned();let (training_sha,prior_digest)=serde_json::from_str(root[0][1].as_str().ok_or("meta")?)?;let mut programs=Book::new();let mut arity=BTreeMap::new();
 for r in s.execute("MATCH (w:WordMeaning)-[:DEFINED_BY]->(p:Program) RETURN w.word,w.arity,p.record")?.into_rows(){let k=r[0].as_str().ok_or("word")?.to_owned();arity.insert(k.clone(),r[1].as_int64().ok_or("arity")? as usize);programs.insert(k,serde_json::from_str(r[2].as_str().ok_or("record")?)?);}
 macro_rules! read{($l:literal)=>{{let mut x=BTreeMap::new();for r in s.execute(concat!("MATCH (n:",$l,") RETURN n.idx,n.record"))?.into_rows(){x.insert(r[0].as_int64().ok_or("index")?,serde_json::from_str(r[1].as_str().ok_or("record")?)?);}x.into_values().collect()}}}
 let observations=read!("Observation");let evidence=read!("Evidence");let m=Memory{programs,arity,observations,evidence,training_sha,prior_digest};let mut actual=BTreeSet::new();for r in s.execute("MATCH (w:WordMeaning)-[:CALLS]->(d:WordMeaning) RETURN w.word,d.word")?.into_rows(){actual.insert((r[0].as_str().unwrap().to_owned(),r[1].as_str().unwrap().to_owned()));}
 let expected:BTreeSet<_>=m.programs.iter().flat_map(|(n,p)|p.refs().into_iter().map(move|r|(n.clone(),r))).collect();assert_eq!(actual,expected);
 drop(s);db.close()?;assert_eq!(d,digest(&m));assert_eq!(d,fs::read_to_string(p.join("digest.txt"))?);Ok(m)
}
// Tiny supplied English syntax; relation names are acquired program bindings,
// not hardcoded rules. Unknown relation, entity, arity -> abstention.
fn query(m:&Memory,o:&Obs,s:&str)->Option<i64>{
 let w:Vec<_>=s.trim_end_matches('?').split_whitespace().collect();if w.len()<4{return None;}
 let object=|x:&str|match x{"A"=>Some(0),"B"=>Some(1),"C"=>Some(2),_=>None};
 if w[0]=="distance"&&w.get(1)==Some(&"from")&&w.get(3)==Some(&"to")&&w.len()==5{let p=m.programs.get("distance")?;return Some(p.eval(o,&[object(w[2])?,object(w[4])?],&m.programs));}
 if w[0]!="Is"{return None}let a=object(w[1])?;
 if w.len()>=7&&w[w.len()-2]=="and"{
  let relation=w[2..w.len()-3].join(" ");if m.arity.get(&relation)!=Some(&3){return None}return Some(m.programs[&relation].eval(o,&[a,object(w[w.len()-3])?,object(w[w.len()-1])?],&m.programs))
 }
 let relation=w[2..w.len()-1].join(" ");if m.arity.get(&relation)!=Some(&2){return None}Some(m.programs[&relation].eval(o,&[a,object(w[w.len()-1])?],&m.programs))
}
#[derive(Deserialize)]struct QueryRow{sentence:String,gold:i64,task:String,order:Vec<usize>}
#[derive(Deserialize)]struct Row{observation:Obs,gold:BTreeMap<String,i64>,queries:Vec<QueryRow>}
fn evaluate(m:&Memory,rows:&[Row])->Value{
 let mut tasks=BTreeMap::new();let(mut total,mut correct,mut english_correct,mut abstained)=(0,0,0,0);
 for &(t,n,_)in TASKS{let mut c=0;let mut e=0;let mut positives=0;for row in rows{let y=row.gold[t];let p=m.programs[t].eval(&row.observation,&args(n),&m.programs);c+=usize::from(y==p);positives+=usize::from(y!=0);let q=match t{"distance"=>"distance from A to B?".into(),_ if n==3=>format!("Is A {t} B and C?"),_=>format!("Is A {t} B?")};e+=usize::from(query(m,&row.observation,&q)==Some(y));}
 total+=rows.len();correct+=c;english_correct+=e;tasks.insert(t,json!({"correct":c,"total":rows.len(),"english_correct":e,"nonzero_gold":positives,"program":m.programs[t],"calls":m.programs[t].refs()}));}
 for row in rows{for q in ["Is A teleporting B?","Is A left of Z?","Is A horizontally between B?"]{abstained+=usize::from(query(m,&row.observation,q).is_none());}}
 let(mut permutation_correct,mut permutation_total,mut arithmetic_correct)=(0,0,0);
 for row in rows{for q in &row.queries{permutation_total+=1;permutation_correct+=usize::from(query(m,&row.observation,&q.sentence)==Some(q.gold));arithmetic_correct+=usize::from(m.programs[&q.task].eval(&row.observation,&q.order,&m.programs)==q.gold);}}
 json!({"worlds":rows.len(),"correct":correct,"total":total,"english_correct":english_correct,"unknown_abstained":abstained,"unknown_total":rows.len()*3,"permutation_correct":permutation_correct,"permutation_total":permutation_total,"permutation_direct_correct":arithmetic_correct,"tasks":tasks,"digest":digest(m)})
}
fn arg(a:&[String],k:&str,d:&str)->String{a.windows(2).find(|x|x[0]==k).map(|x|x[1].clone()).unwrap_or(d.into())}
fn main()->Res<()>{let a:Vec<_>=std::env::args().skip(1).collect();let mode=arg(&a,"--mode","eval");let memory=arg(&a,"--memory","");let p=Path::new(&memory);let out=arg(&a,"--out","report.json");
 if mode=="learn"{let raw=fs::read(arg(&a,"--data",""))?;let o:Vec<Obs>=serde_json::from_slice(&raw)?;let prior=fs::read_to_string(arg(&a,"--prior-digest",""))?;let mut teacher=Teacher::new(&arg(&a,"--oracle",""),&arg(&a,"--seed","39001"),o.len())?;let m=synthesize(&o,&mut teacher,sha(&raw),prior)?;teacher.stop()?;persist(&m,p)?;assert_eq!(m,cold(p)?);let counts=m.evidence.iter().fold(BTreeMap::<String,usize>::new(),|mut a,e|{*a.entry(e.kind.clone()).or_default()+=1;a});fs::write(&out,serde_json::to_vec_pretty(&json!({"digest":digest(&m),"programs":m.programs,"evidence_counts":counts,"oracle_checks":m.evidence.iter().map(|e|e.checks).sum::<usize>(),"training_worlds":m.observations.len(),"prior_digest":m.prior_digest}))?)?;
 }else if mode=="audit"{fs::write(&out,serde_json::to_vec_pretty(&cold(p)?)?)?;}else{let m=cold(p)?;let rows:Vec<Row>=serde_json::from_slice(&fs::read(arg(&a,"--data",""))?)?;fs::write(&out,serde_json::to_vec_pretty(&evaluate(&m,&rows))?)?;}Ok(())}
#[cfg(test)]mod tests{use super::*;#[test]fn numeric_program(){let o=Obs{id:String::new(),objects:[[3,-2,14],[1,5,11],[0,0,1]]};let p=Num::Add(N(Num::Abs(N(Num::Sub(N(Num::Read(0,0)),N(Num::Read(1,0)))))),N(Num::Abs(N(Num::Sub(N(Num::Read(0,1)),N(Num::Read(1,1)))))));assert_eq!(p.eval(&o,&[0,1],&Book::new()),9);}}
