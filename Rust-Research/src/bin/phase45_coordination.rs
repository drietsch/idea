//! Active induction of a reusable coordination production. English frame,
//! equality primitive and finite candidate language are supplied; connector
//! truth functions and reference bindings are *not* supplied to the learner.
use grafeo::{GrafeoDB,Value as V};
use serde::{Deserialize,Serialize};
use serde_json::json;
use sha2::{Sha256,Digest};
use std::{collections::{BTreeMap,BTreeSet},fs,path::Path};
type Res<T>=Result<T,Box<dyn std::error::Error>>;
type Objects=BTreeMap<String,BTreeMap<String,Option<String>>>;
#[derive(Clone,Debug,Serialize,Deserialize)]pub(crate) struct Observation{pub(crate) id:String,pub(crate) question:String,pub(crate) objects:Objects}
#[derive(Clone,Debug,Serialize,Deserialize)]pub(crate) struct Feedback{pub(crate) id:String,pub(crate) answer:bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]pub(crate) struct Frame{pub(crate) subject:String,pub(crate) reference:String,pub(crate) distractor:String,pub(crate) attrs:[String;2],pub(crate) connector:String}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]pub(crate) struct Rule{pub(crate) table:u8,pub(crate) bindings:[bool;2]}
pub(crate) fn parse(o:&Observation)->Option<Frame>{
 let w:Vec<_>=o.question.split(|c:char|!c.is_alphanumeric()).filter(|x|!x.is_empty()).map(|x|x.to_lowercase()).collect();
 if w.len()<9{return None}let a=w.iter().position(|x|x=="same")?;let b=w.iter().position(|x|x=="as")?;
 if b!=a+4||a<3||b+2>=w.len()||w[b+1]!="the"||b+3!=w.len(){return None}
 let subject=if w[0]=="does"&&w[1]=="the"&&w.get(3).is_some_and(|x|x=="have")&&a==5&&w[4]=="the"{w[2].clone()}
  else if w[0]=="is"&&w[1]=="the"&&w[3]=="the"&&a==4{w[2].clone()}else{return None};
 let reference=w[b+2].clone();if subject==reference||!o.objects.contains_key(&subject)||!o.objects.contains_key(&reference){return None}
 let others:Vec<_>=o.objects.keys().filter(|x|**x!=subject&&**x!=reference).cloned().collect();if others.len()!=1{return None}
 let attrs=[w[a+1].clone(),w[a+3].clone()];if attrs[0]==attrs[1]{return None}
 if attrs.iter().any(|k|!o.objects[&subject].contains_key(k)||!o.objects[&reference].contains_key(k)||!o.objects[&others[0]].contains_key(k)){return None}
 Some(Frame{subject,reference,distractor:others[0].clone(),attrs,connector:w[a+2].clone()})
}
fn equal(o:&Observation,a:&str,b:&str,k:&str)->Option<bool>{
 let x=o.objects.get(a)?.get(k)?.as_ref()?;let y=o.objects.get(b)?.get(k)?.as_ref()?;Some(x==y)
}
pub(crate) fn eval(r:Rule,o:&Observation,f:&Frame)->Option<bool>{
 let eq=|i:usize|equal(o,&f.subject,if r.bindings[i]{&f.distractor}else{&f.reference},&f.attrs[i]);
 let a=eq(0);let b=eq(1);let mut answers=BTreeSet::new();
 for x in [false,true]{for y in [false,true]{if a.is_some_and(|v|v!=x)||b.is_some_and(|v|v!=y){continue}let i=2*(x as u8)+(y as u8);answers.insert(r.table&(1<<i)!=0);}}
 if answers.len()==1{answers.into_iter().next()}else{None}
}
pub(crate) fn universe()->Vec<Rule>{(0..16).flat_map(|table|[false,true].into_iter().flat_map(move|a|[false,true].into_iter().map(move|b|Rule{table,bindings:[a,b]}))).collect()}
pub(crate) fn survivors(pool:&[Observation],fb:&[Feedback])->BTreeMap<String,Vec<Rule>>{
 let frames:BTreeMap<_,_>=pool.iter().map(|o|(&o.id,(o,parse(o).expect("well typed training frame")))).collect();
 let mut c:BTreeMap<String,Vec<Rule>>=frames.values().map(|(_,f)|(f.connector.clone(),universe())).collect();
 for e in fb{let(o,f)=&frames[&e.id];c.get_mut(&f.connector).unwrap().retain(|r|eval(*r,o,f)==Some(e.answer));}
 c
}
#[derive(Clone,Debug,Serialize,Deserialize)]pub(crate) struct Decision{pub(crate) id:String,pub(crate) connector:String,pub(crate) before:usize,pub(crate) yes:usize,pub(crate) no:usize}
pub(crate) fn next(pool:&[Observation],fb:&[Feedback],active:bool)->Option<Decision>{
 let c=survivors(pool,fb);let used:BTreeSet<_>=fb.iter().map(|e|&e.id).collect();let mut best=None;
 for o in pool{if used.contains(&o.id){continue}let f=parse(o)?;let rules=&c[&f.connector];if rules.len()<=1{continue}
 let yes=rules.iter().filter(|r|eval(**r,o,&f)==Some(true)).count();let no=rules.len()-yes;
 let d=Decision{id:o.id.clone(),connector:f.connector,before:rules.len(),yes,no};
 if !active{return Some(d)}
 if yes==0||no==0{continue}let score=yes.min(no);if best.as_ref().is_none_or(|(s,_)|*s<score){best=Some((score,d))}
 }best.map(|(_,d)|d)
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]pub(crate) struct Learned{pub(crate) rules:BTreeMap<String,Rule>,pub(crate) evidence:Vec<(String,String,bool,usize)>,pub(crate) pool_digest:String}
pub(crate) fn fit(pool:&[Observation],fb:&[Feedback])->Learned{
 let c=survivors(pool,fb);let rules=c.into_iter().filter_map(|(k,r)|if r.len()==1{Some((k,r[0]))}else{None}).collect();
 let mut evidence=vec![];for (i,e) in fb.iter().enumerate(){let o=pool.iter().find(|o|o.id==e.id).unwrap();let f=parse(o).unwrap();let count=survivors(pool,&fb[..=i])[&f.connector].len();evidence.push((e.id.clone(),f.connector,e.answer,count));}
 Learned{rules,evidence,pool_digest:sha(&serde_json::to_vec(pool).unwrap())}
}
fn sha(x:&[u8])->String{format!("{:x}",Sha256::digest(x))}
pub(crate) fn digest(l:&Learned)->String{sha(&serde_json::to_vec(l).unwrap())}
fn persist(l:&Learned,path:&Path)->Res<()>{fs::create_dir_all(path)?;let db=GrafeoDB::open(path.join("coord.grafeo"))?;
 let root=db.create_node_with_props(&["CoordinationMemory"],[("digest",V::from(digest(l).as_str())),("pool_digest",V::from(l.pool_digest.as_str()))])?;
 let mut nodes=BTreeMap::new();for(k,r)in &l.rules{let n=db.create_node_with_props(&["AcquiredProduction"],[("connector",V::from(k.as_str())),("rule",V::from(serde_json::to_string(r)?.as_str()))])?;db.create_edge(root,n,"HAS_PRODUCTION")?;nodes.insert(k,n);}
 for(i,e)in l.evidence.iter().enumerate(){let n=db.create_node_with_props(&["InquiryEvidence"],[("idx",V::from(i as i64)),("record",V::from(serde_json::to_string(e)?.as_str()))])?;db.create_edge(root,n,"OBSERVED")?;if let Some(&v)=nodes.get(&e.1){db.create_edge(v,n,"TESTED_BY")?;}}
 db.close()?;fs::write(path.join("digest.txt"),digest(l))?;Ok(())}
pub(crate) fn cold(path:&Path)->Res<Learned>{let db=GrafeoDB::open(path.join("coord.grafeo"))?;let s=db.session();let r=s.execute("MATCH (n:CoordinationMemory) RETURN n.digest,n.pool_digest")?.into_rows();let d=r[0][0].as_str().unwrap().to_owned();let pool_digest=r[0][1].as_str().unwrap().to_owned();let mut rules=BTreeMap::new();let mut ev=BTreeMap::new();
 for r in s.execute("MATCH (n:AcquiredProduction) RETURN n.connector,n.rule")?.into_rows(){rules.insert(r[0].as_str().unwrap().into(),serde_json::from_str(r[1].as_str().unwrap())?);}
 for r in s.execute("MATCH (n:InquiryEvidence) RETURN n.idx,n.record")?.into_rows(){ev.insert(r[0].as_int64().unwrap(),serde_json::from_str(r[1].as_str().unwrap())?);}
 let l=Learned{rules,evidence:ev.into_values().collect(),pool_digest};drop(s);db.close()?;assert_eq!(d,digest(&l));assert_eq!(d,fs::read_to_string(path.join("digest.txt"))?);Ok(l)}
fn arg(a:&[String],k:&str,d:&str)->String{a.windows(2).find(|x|x[0]==k).map(|x|x[1].clone()).unwrap_or(d.into())}
fn main()->Res<()>{let a:Vec<_>=std::env::args().skip(1).collect();let mode=arg(&a,"--mode","choose");let output=arg(&a,"--out","-");let input=arg(&a,"--data","");let p:Vec<Observation>=serde_json::from_slice(&fs::read(input)?)?;
 let v=if mode=="eval"{let path=arg(&a,"--memory","");let l=cold(Path::new(&path))?;let rows:Vec<_>=p.iter().map(|o|{let f=parse(o);let r=f.as_ref().and_then(|f|l.rules.get(&f.connector)).copied();let answer=r.zip(f.as_ref()).and_then(|(r,f)|eval(r,o,f));json!({"id":o.id,"frame":f,"rule":r,"answer":answer})}).collect();json!({"digest":digest(&l),"rows":rows})}
 else{let feedback:Vec<Feedback>=serde_json::from_slice(&fs::read(arg(&a,"--feedback",""))?)?;
  if mode=="fit"{let l=fit(&p,&feedback);let path=arg(&a,"--memory","");persist(&l,Path::new(&path))?;assert_eq!(l,cold(Path::new(&path))?);json!({"digest":digest(&l),"learned":l})}
  else{json!({"next":next(&p,&feedback,mode!="passive"),"remaining":survivors(&p,&feedback).iter().map(|(k,r)|(k,r.len())).collect::<BTreeMap<_,_>>()})}};
 let b=serde_json::to_vec_pretty(&v)?;if output=="-"{println!("{}",String::from_utf8(b)?)}else{fs::write(output,b)?}Ok(())}
#[cfg(test)]mod tests{use super::*;#[test]fn no_operator_is_privileged(){assert_eq!(universe().len(),64);assert_eq!(universe().iter().map(|x|x.table).collect::<BTreeSet<_>>().len(),16);}}
