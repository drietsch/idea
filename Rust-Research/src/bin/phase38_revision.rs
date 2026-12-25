//! Counterexample-guided executable concept invention, no statistical model.
//! All learned knowledge is a symbolic program, observational evidence, or
//! testable invariant. A finite external world oracle supplies feedback.
use grafeo::{GrafeoDB,Value as V};use serde::{Deserialize,Serialize};use serde_json::{json,Value};use sha2::{Sha256,Digest};use std::{collections::{BTreeMap,BTreeSet},fs,path::Path,io::{BufRead,BufReader,Write},process::{Child,ChildStdin,ChildStdout,Command,Stdio}};
type Res<T>=Result<T,Box<dyn std::error::Error>>;fn sha(x:&[u8])->String{format!("{:x}",Sha256::digest(x))}
const TASKS:&[(&str,&str)]=&[("house","concept"),("cabin","concept"),("office","concept"),("enter","action"),("hold","action"),("vacant","action"),("rent","action")];
#[derive(Debug,Clone,Serialize,Deserialize,PartialEq,Eq)]struct Obs{id:String,facts:BTreeMap<String,bool>,area:Option<i64>,occupancy:i64}
#[derive(Debug,Clone,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord,Hash)]enum Atom{Bool(String,bool),AreaLE(i64),CountLE(i64),Call(String)}
#[derive(Debug,Clone,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]struct Program{terms:Vec<Vec<Atom>>}
impl Program{fn constant(b:bool)->Self{Self{terms:if b{vec![vec![]]}else{vec![]}}}fn literal_count(&self)->usize{self.terms.iter().map(Vec::len).sum()}fn calls(&self)->usize{self.terms.iter().flatten().filter(|a|matches!(a,Atom::Call(_))).count()}}
fn atom(a:&Atom,o:&Obs,k:&BTreeMap<String,Program>)->bool{match a{Atom::Bool(f,v)=>o.facts.get(f).copied()==Some(*v),Atom::AreaLE(n)=>o.area.is_some_and(|x|x<=*n),Atom::CountLE(n)=>o.occupancy<=*n,Atom::Call(s)=>k.get(s).is_some_and(|p|eval(p,o,k))}}
fn eval(p:&Program,o:&Obs,k:&BTreeMap<String,Program>)->bool{p.terms.iter().any(|t|t.iter().all(|a|atom(a,o,k)))}
type Mask=Vec<u64>;
fn mask(o:&[Obs],f:impl Fn(&Obs)->bool)->Mask{let mut b=vec![0;(o.len()+63)/64];for(i,x)in o.iter().enumerate(){if f(x){b[i/64]|=1u64<<(i%64)}}b}
fn has(m:&Mask,i:usize)->bool{m[i/64]&(1u64<<(i%64))!=0}fn and(a:&Mask,b:&Mask)->Mask{a.iter().zip(b).map(|(x,y)|x&y).collect()}fn or(a:&Mask,b:&Mask)->Mask{a.iter().zip(b).map(|(x,y)|x|y).collect()}fn empty(a:&Mask)->bool{a.iter().all(|x|*x==0)}fn covers(a:&Mask,b:&Mask)->bool{a.iter().zip(b).all(|(x,y)|x&y==*y)}fn disjoint(a:&Mask,b:&Mask)->bool{a.iter().zip(b).all(|(x,y)|x&y==0)}
#[derive(Clone)]struct Term{a:Vec<Atom>,m:Mask}
fn atoms(o:&[Obs],k:&BTreeMap<String,Program>)->Vec<Atom>{let mut a=vec![];for f in o[0].facts.keys(){a.push(Atom::Bool(f.clone(),true));a.push(Atom::Bool(f.clone(),false));}for (f,vals)in [(0,o.iter().filter_map(|x|x.area).collect::<BTreeSet<_>>()),(1,o.iter().map(|x|x.occupancy).collect::<BTreeSet<_>>())]{let max=vals.last().copied();for v in vals{if Some(v)==max{continue}a.push(if f==0{Atom::AreaLE(v)}else{Atom::CountLE(v)})}}for k in k.keys(){a.push(Atom::Call(k.clone()))}a.sort();a}
fn terms(o:&[Obs],k:&BTreeMap<String,Program>)->Vec<Term>{let a=atoms(o,k);let m:Vec<_>=a.iter().map(|a|mask(o,|x|atom(a,x,k))).collect();let mut z=vec![];for i in 0..a.len(){if empty(&m[i]){continue}z.push(Term{a:vec![a[i].clone()],m:m[i].clone()});for j in i+1..a.len(){let p=and(&m[i],&m[j]);if empty(&p){continue}z.push(Term{a:vec![a[i].clone(),a[j].clone()],m:p.clone()});for l in j+1..a.len(){let q=and(&p,&m[l]);if empty(&q){continue}z.push(Term{a:vec![a[i].clone(),a[j].clone(),a[l].clone()],m:q});}}}z}
fn synth(o:&[Obs],ts:&[Term],known:&BTreeMap<usize,bool>)->Option<Vec<(Program,Mask)>>{if !known.values().any(|v|*v){return Some(vec![(Program::constant(false),mask(o,|_|false))])}if !known.values().any(|v|!*v){return Some(vec![(Program::constant(true),mask(o,|_|true))])}
 let mut pos=vec![0;(o.len()+63)/64];let mut neg=pos.clone();for(i,y)in known{if *y{pos[i/64]|=1u64<<(i%64)}else{neg[i/64]|=1u64<<(i%64)}}
 let valid:Vec<_>=ts.iter().filter(|t|disjoint(&t.m,&neg)&&!disjoint(&t.m,&pos)).collect();
 for cost in 1..=6{let mut candidates=BTreeMap::<Mask,Program>::new();let mut ins=|m:Mask,mut terms:Vec<Vec<Atom>>|{terms.sort();let p=Program{terms};if let Some(old)=candidates.get(&m){if old.calls()>p.calls()||(old.calls()==p.calls()&&old<=&p){return}}candidates.insert(m,p);};for t in &valid{if t.a.len()==cost&&covers(&t.m,&pos){ins(t.m.clone(),vec![t.a.clone()]);}}
 for(i,a)in valid.iter().enumerate(){if a.a.len()>=cost{continue}for b in &valid[i+1..]{if a.a.len()+b.a.len()!=cost{continue}let u=or(&a.m,&b.m);if covers(&u,&pos){ins(u,vec![a.a.clone(),b.a.clone()]);}}}
 if !candidates.is_empty(){let mut v:Vec<_>=candidates.into_iter().map(|(m,p)|(p,m)).collect();v.sort_by(|a,b|b.0.calls().cmp(&a.0.calls()).then(a.0.cmp(&b.0)));return Some(v)}}None}
struct Teacher{child:Child,stdin:ChildStdin,stdout:BufReader<ChildStdout>}
impl Teacher{fn new(script:&str,seed:&str,n:usize)->Res<Self>{let mut child=Command::new("python").args([script,"serve","--seed",seed,"--n",&n.to_string()]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;let stdin=child.stdin.take().ok_or("oracle stdin")?;let stdout=BufReader::new(child.stdout.take().ok_or("oracle stdout")?);Ok(Self{child,stdin,stdout})}fn ask(&mut self,q:Value)->Res<Value>{writeln!(self.stdin,"{}",q)?;self.stdin.flush()?;let mut s=String::new();self.stdout.read_line(&mut s)?;Ok(serde_json::from_str(&s)?)}fn stop(mut self)->Res<()>{writeln!(self.stdin,"{{\"op\":\"stop\"}}")?;self.stdin.flush()?;let s=self.child.wait()?;if s.success(){Ok(())}else{Err("teacher failed".into())}}}
#[derive(Debug,Clone,Serialize,Deserialize,PartialEq,Eq)]struct Evidence{task:String,index:usize,entity:String,value:bool,kind:String,predicted:Option<bool>,candidates:usize,oracle_checks:usize}
#[derive(Debug,Clone,Serialize,Deserialize,PartialEq,Eq)]struct Invariant{a:String,b:String,a_witnesses:usize,b_witnesses:usize,worlds:usize}
#[derive(Debug,Clone,Serialize,Deserialize,PartialEq,Eq)]struct Learned{programs:BTreeMap<String,Program>,kinds:BTreeMap<String,String>,invariants:Vec<Invariant>,evidence:Vec<Evidence>,training_worlds:usize,source_sha:String,observations:Vec<Obs>}
fn digest(l:&Learned)->String{sha(&serde_json::to_vec(l).unwrap())}
fn teach(o:&[Obs],teacher:&mut Teacher,source_sha:String,prior:&Learned)->Res<Learned>{let mut l=Learned{programs:BTreeMap::new(),kinds:BTreeMap::new(),invariants:vec![],evidence:vec![],training_worlds:o.len(),source_sha,observations:o.to_vec()};
 let fields:Vec<_>=o[0].facts.keys().cloned().collect();for(i,a)in fields.iter().enumerate(){for b in &fields[i+1..]{let ac=o.iter().filter(|x|x.facts[a]).count();let bc=o.iter().filter(|x|x.facts[b]).count();if ac>0&&bc>0&&!o.iter().any(|x|x.facts[a]&&x.facts[b]){l.invariants.push(Invariant{a:a.clone(),b:b.clone(),a_witnesses:ac,b_witnesses:bc,worlds:o.len()})}}}
 for &(task,kind)in TASKS{let ts=terms(o,&l.programs);let mut known=BTreeMap::new();let mut trials=0;let mut active=0;
  if let Some(old)=prior.programs.get(task){
    // Revalidate inherited procedures with *new* context observations;
    // earlier dependency versions are already independently revalidated.
    let predictions:Vec<_>=o.iter().map(|x|eval(old,x,&l.programs)).collect();
    let a=teacher.ask(json!({"op":"counterexample","task":task,"predictions":predictions}))?;
    let checks=a["checked"].as_u64().ok_or("checks")? as usize;
    if let Some(i)=a["index"].as_u64(){let i=i as usize;let label=a["value"].as_bool().ok_or("label")?;assert_ne!(label,predictions[i]);known.insert(i,label);
      l.evidence.push(Evidence{task:task.into(),index:i,entity:o[i].id.clone(),value:label,kind:"inherited_falsified".into(),predicted:Some(predictions[i]),candidates:1,oracle_checks:checks});
    }else{assert_eq!(checks,o.len());l.evidence.push(Evidence{task:task.into(),index:usize::MAX,entity:String::new(),value:true,kind:"inherited_revalidated".into(),predicted:None,candidates:1,oracle_checks:checks});
      l.programs.insert(task.into(),old.clone());l.kinds.insert(task.into(),kind.into());continue}
  }
  loop{trials+=1;if trials>120{return Err(format!("synthesis did not converge: {task}").into())}let candidates=synth(o,&ts,&known).ok_or_else(||format!("no program in hypothesis grammar: {task}"))?;let (p,m)=&candidates[0];
   // Attention is an experiment allocation policy, not the meaning. Request
   // a world outcome that distinguishes surviving equal-cost hypotheses.
   if candidates.len()>1&&active<5{let n=candidates.len();let next=(0..o.len()).filter(|i|!known.contains_key(i)).filter_map(|i|{let yes=candidates.iter().filter(|(_,m)|has(m,i)).count();let split=yes.min(n-yes);(split>0).then_some((split,std::cmp::Reverse(i))) }).max();if let Some((_,std::cmp::Reverse(i)))=next{let a=teacher.ask(json!({"op":"query","task":task,"index":i}))?;let value=a["value"].as_bool().ok_or("query label")?;known.insert(i,value);l.evidence.push(Evidence{task:task.into(),index:i,entity:o[i].id.clone(),value,kind:"distinguishing_experiment".into(),predicted:None,candidates:n,oracle_checks:1});active+=1;continue}}
   let predictions:Vec<_>=(0..o.len()).map(|i|has(m,i)).collect();let a=teacher.ask(json!({"op":"counterexample","task":task,"predictions":predictions}))?;let checks=a["checked"].as_u64().ok_or("checked")?as usize;
   if let Some(i)=a["index"].as_u64(){let i=i as usize;let label=a["value"].as_bool().ok_or("counterexample label")?;assert_ne!(label,predictions[i]);assert!(!known.contains_key(&i));known.insert(i,label);l.evidence.push(Evidence{task:task.into(),index:i,entity:o[i].id.clone(),value:label,kind:"counterexample".into(),predicted:Some(predictions[i]),candidates:candidates.len(),oracle_checks:checks});}
   else{assert_eq!(checks,o.len());l.evidence.push(Evidence{task:task.into(),index:usize::MAX,entity:String::new(),value:true,kind:"all_training_worlds_verified".into(),predicted:None,candidates:candidates.len(),oracle_checks:checks});l.programs.insert(task.into(),p.clone());l.kinds.insert(task.into(),kind.into());eprintln!("{task}: learned {} literals, {} terms in {trials} rounds",p.literal_count(),p.terms.len());break}
  }
 }Ok(l)}
fn persist(l:&Learned,p:&Path)->Res<()>{fs::create_dir_all(p)?;let db=GrafeoDB::open(p.join("concept-procedures.grafeo"))?;let d=digest(l);let root=db.create_node_with_props(&["GroundedMemory"],[("digest",V::from(d.as_str())),("meta",V::from(serde_json::to_string(&(l.training_worlds,&l.source_sha))?.as_str()))])?;let mut ids=BTreeMap::new();for(i,o)in l.observations.iter().enumerate(){let n=db.create_node_with_props(&["WorldObservation"],[("idx",V::from(i as i64)),("record",V::from(serde_json::to_string(o)?.as_str()))])?;db.create_edge(root,n,"OBSERVED_WORLD")?;ids.insert(o.id.clone(),n);}
 let mut concepts=BTreeMap::new();for(name,pr)in &l.programs{let n=db.create_node_with_props(&["ConceptOrAction"],[("name",V::from(name.as_str())),("kind",V::from(l.kinds[name].as_str()))])?;let proc=db.create_node_with_props(&["ExecutableProcedure"],[("record",V::from(serde_json::to_string(pr)?.as_str()))])?;db.create_edge(root,n,"KNOWS")?;db.create_edge(n,proc,"DEFINED_BY")?;concepts.insert(name.clone(),n);}
 for(name,p)in &l.programs{for a in p.terms.iter().flatten(){if let Atom::Call(k)=a{db.create_edge(concepts[name],concepts[k],"REUSES_PROCEDURE")?;}}}
 for(i,e)in l.evidence.iter().enumerate(){let n=db.create_node_with_props(&["ExperimentEvidence"],[("idx",V::from(i as i64)),("record",V::from(serde_json::to_string(e)?.as_str()))])?;db.create_edge(concepts[&e.task],n,"TESTED_BY")?;if let Some(o)=ids.get(&e.entity){db.create_edge(n,*o,"OBSERVED_IN")?;}}
 for(i,x)in l.invariants.iter().enumerate(){let n=db.create_node_with_props(&["ObservedInvariant"],[("idx",V::from(i as i64)),("record",V::from(serde_json::to_string(x)?.as_str()))])?;db.create_edge(root,n,"SUPPORTED_INVARIANT")?;}
 db.close()?;fs::write(p.join("digest.txt"),d)?;Ok(())}
fn cold(p:&Path)->Res<Learned>{let db=GrafeoDB::open(p.join("concept-procedures.grafeo"))?;let s=db.session();let z=s.execute("MATCH (n:GroundedMemory) RETURN n.digest,n.meta")?.into_rows();let d=z[0][0].as_str().ok_or("digest")?.to_owned();let (training_worlds,source_sha)=serde_json::from_str(z[0][1].as_str().ok_or("meta")?)?;let mut programs=BTreeMap::new();let mut kinds=BTreeMap::new();for r in s.execute("MATCH (n:ConceptOrAction)-[:DEFINED_BY]->(p:ExecutableProcedure) RETURN n.name,n.kind,p.record")?.into_rows(){let n=r[0].as_str().ok_or("name")?.to_owned();kinds.insert(n.clone(),r[1].as_str().ok_or("kind")?.to_owned());programs.insert(n,serde_json::from_str(r[2].as_str().ok_or("procedure")?)?);}
 macro_rules! read{($label:literal)=>{{let mut out=BTreeMap::new();for r in s.execute(concat!("MATCH (n:",$label,") RETURN n.idx,n.record"))?.into_rows(){out.insert(r[0].as_int64().ok_or("idx")?,serde_json::from_str(r[1].as_str().ok_or("record")?)?);}out.into_values().collect()}}}let observations=read!("WorldObservation");let evidence=read!("ExperimentEvidence");let invariants=read!("ObservedInvariant");let l=Learned{programs,kinds,invariants,evidence,training_worlds,source_sha,observations};drop(s);db.close()?;if digest(&l)!=d||fs::read_to_string(p.join("digest.txt"))?!=d{return Err("cold graph digest mismatch".into())}Ok(l)}
// Exhaustive finite propositional/numeric threshold model. Every possible
// Boolean valuation and representative interval for nonnegative numeric
// comparison atoms is enumerated; observed pairwise exclusions restrict it.
// This proves logical consequences conditional on the explicit invariants,
// never their universal real-world truth.
fn valuations(l:&Learned)->Vec<Obs>{let fields:Vec<_>=l.observations[0].facts.keys().cloned().collect();let(mut areas,mut counts)=(BTreeSet::from([0]),BTreeSet::from([0]));for p in l.programs.values(){for a in p.terms.iter().flatten(){match a{Atom::AreaLE(v)=>{areas.insert(*v);areas.insert(*v+1);},Atom::CountLE(v)=>{counts.insert(*v);counts.insert(*v+1);},_=>{}}}}let mut out=vec![];for b in 0..(1usize<<fields.len()){let facts:BTreeMap<_,_>=fields.iter().enumerate().map(|(i,f)|(f.clone(),b&(1<<i)!=0)).collect();if l.invariants.iter().any(|q|facts[&q.a]&&facts[&q.b]){continue}for area in std::iter::once(None).chain(areas.iter().copied().map(Some)){for &occupancy in &counts{out.push(Obs{id:"valuation".into(),facts:facts.clone(),area,occupancy});}}}out}
#[derive(Debug,Clone,Serialize,Deserialize)]struct ContextResult{query:String,status:String,concept:Option<String>,action:Option<String>,selected_terms:Vec<usize>,witness_counts:Vec<usize>,finite_valuations:usize}
fn resolve(l:&Learned,vs:&[Obs],query:&str)->ContextResult{let w:Vec<_>=query.split(|c:char|!c.is_alphabetic()).filter(|x|!x.is_empty()).map(str::to_lowercase).collect();let concepts:Vec<_>=w.iter().filter(|s|l.kinds.get(*s).is_some_and(|k|k=="concept")).collect();let actions:Vec<_>=w.iter().filter(|s|l.kinds.get(*s).is_some_and(|k|k=="action")).collect();let unknown=w.iter().any(|x|!l.kinds.contains_key(x)&&!matches!(x.as_str(),"the"|"a"|"an"|"is"|"can"|"you"));let mut r=ContextResult{query:query.into(),status:"abstain".into(),concept:None,action:None,selected_terms:vec![],witness_counts:vec![],finite_valuations:vs.len()};if unknown||concepts.len()!=1||actions.len()!=1{return r}let c=concepts[0];let a=actions[0];r.concept=Some(c.clone());r.action=Some(a.clone());for(i,t)in l.programs[c].terms.iter().enumerate(){let n=vs.iter().filter(|o|t.iter().all(|x|atom(x,o,&l.programs))&&eval(&l.programs[a],o,&l.programs)).count();r.witness_counts.push(n);if n>0{r.selected_terms.push(i)}}r.status=match r.selected_terms.len(){0=>"incompatible",1=>"unique_sense",_=>"ambiguous"}.into();r}
fn implication(l:&Learned,vs:&[Obs],a:&str,b:&str)->Value{let counter=vs.iter().find(|o|eval(&l.programs[a],o,&l.programs)&&!eval(&l.programs[b],o,&l.programs));json!({"premise":a,"conclusion":b,"conditional_proof":counter.is_none(),"valuations_checked":vs.len(),"counterexample":counter})}
#[derive(Deserialize)]struct TestRow{observation:Obs,gold:BTreeMap<String,bool>}
fn evaluate(l:&Learned,rows:&[TestRow])->Value{let vs=valuations(l);let queries=[("enter the office",1usize),("hold the office",1),("is the office vacant",2),("enter the cabin",1),("teleport the office",0)];let rs:Vec<_>=queries.iter().map(|(q,_)|resolve(l,&vs,q)).collect();let mut metrics=BTreeMap::<String,Value>::new();let mut all=0;let mut total=0;for(name,pr)in &l.programs{let mut correct=0;let mut positive=0;let mut predicted=0;for row in rows{let y=eval(pr,&row.observation,&l.programs);correct+=usize::from(y==row.gold[name]);positive+=usize::from(row.gold[name]);predicted+=usize::from(y)}metrics.insert(name.clone(),json!({"correct":correct,"n":rows.len(),"gold_positive":positive,"predicted_positive":predicted}));all+=correct;total+=rows.len();}let mut context_metrics=vec![];for(r,(_,want))in rs.iter().zip(queries){let mut correct=0;let mut n=0;if let(Some(c),Some(a))=(&r.concept,&r.action){for row in rows{let result=r.selected_terms.iter().any(|i|l.programs[c].terms[*i].iter().all(|x|atom(x,&row.observation,&l.programs)))&&eval(&l.programs[a],&row.observation,&l.programs);correct+=usize::from(result==(row.gold[c]&&row.gold[a]));n+=1}}context_metrics.push(json!({"resolution":r,"expected_sense_count":want,"correct_sense_count":r.selected_terms.len()==want,"denotation_correct":correct,"denotation_total":n}));}
 let inv_errors=rows.iter().filter(|r|l.invariants.iter().any(|i|r.observation.facts[&i.a]&&r.observation.facts[&i.b])).count();json!({"worlds":rows.len(),"tasks":metrics,"all_task_correct":all,"all_task_total":total,"new_world_invariant_violations":inv_errors,"proof":implication(l,&vs,"cabin","house"),"context_queries":context_metrics,"programs":l.programs,"invariants":l.invariants,"memory_digest":digest(l)})}
fn arg(a:&[String],k:&str,d:&str)->String{a.windows(2).find(|x|x[0]==k).map(|x|x[1].clone()).unwrap_or(d.into())}

fn version_graph(prior:&Learned,new:&Learned,p:&Path)->Res<()>{
 fs::create_dir_all(p)?;
 let db=GrafeoDB::open(p.join("versions.grafeo"))?;
 let a=db.create_node_with_props(&["Context"],[("name",V::from("old")),("digest",V::from(digest(prior).as_str()))])?;
 let b=db.create_node_with_props(&["Context"],[("name",V::from("new")),("digest",V::from(digest(new).as_str()))])?;
 db.create_edge(b,a,"REVISION_OF")?;
 let mut ids=BTreeMap::new();
 for (ctx,l) in [(a,prior),(b,new)]{
  for (name,pr) in &l.programs{
    let key=sha(&serde_json::to_vec(&(name,pr))?);
    let id=if let Some(id)=ids.get(&key){*id}else{
      let id=db.create_node_with_props(&["DefinitionVersion"],[("name",V::from(name.as_str())),("id",V::from(key.as_str())),("record",V::from(serde_json::to_string(pr)?.as_str()))])?;
      ids.insert(key,id);id
    };
    db.create_edge(ctx,id,"HAS_DEFINITION")?;
  }
 }
 for (name,old) in &prior.programs{if new.programs.get(name).is_some_and(|x|x!=old){
   let a=ids[&sha(&serde_json::to_vec(&(name,old))?)];let b=ids[&sha(&serde_json::to_vec(&(name,&new.programs[name]))?)];db.create_edge(b,a,"SUPERSEDES_IN_CONTEXT")?;
 }}
 db.close()?;Ok(())
}
fn check_versions(prior:&Learned,new:&Learned,p:&Path)->Res<Value>{
 let db=GrafeoDB::open(p.join("versions.grafeo"))?;let s=db.session();
 let mut found=BTreeMap::<String,BTreeMap<String,Program>>::new();
 for row in s.execute("MATCH (c:Context)-[:HAS_DEFINITION]->(p:DefinitionVersion) RETURN c.name,p.name,p.record")?.into_rows(){
   found.entry(row[0].as_str().ok_or("context")?.into()).or_default().insert(row[1].as_str().ok_or("name")?.into(),serde_json::from_str(row[2].as_str().ok_or("program")?)?);
 }
 let links=s.execute("MATCH (n:DefinitionVersion)-[:SUPERSEDES_IN_CONTEXT]->(o:DefinitionVersion) RETURN n.name,o.name")?.into_rows();
 let mut revised=Vec::new();for row in links{assert_eq!(row[0].as_str(),row[1].as_str());revised.push(row[0].as_str().ok_or("name")?.to_owned());}revised.sort();
 let expected:BTreeMap<String,BTreeMap<String,Program>>=BTreeMap::from([("old".into(),prior.programs.clone()),("new".into(),new.programs.clone())]);
 assert_eq!(found,expected);
 drop(s);db.close()?;
 Ok(json!({"contexts":found.keys().collect::<Vec<_>>(),"revised_links":revised,"old_definitions":found["old"].len(),"new_definitions":found["new"].len(),"cold_verified":true}))
}
fn contextual(prior:&Learned,new:&Learned,o:&Obs,task:&str,context:&str)->String{
 let value=|l:&Learned|l.programs.get(task).map(|p|eval(p,o,&l.programs));
 let v=match context{"old"=>value(prior),"new"=>value(new),"unknown"=>{let(a,b)=(value(prior),value(new));if a==b{a}else{None}},_=>None};
 match v{Some(true)=>"true",Some(false)=>"false",None=>"abstain"}.into()
}
#[derive(Deserialize)]struct VersionRow{observation:Obs,old:BTreeMap<String,bool>,new:BTreeMap<String,bool>}
fn version_eval(prior:&Learned,new:&Learned,rows:&[VersionRow],p:&Path)->Res<Value>{
 let mut metrics=BTreeMap::<String,Value>::new();let(mut correct,mut total,mut unknown_correct,mut unknown_total,mut abstained)=(0,0,0,0,0);
 for &(task,_)in TASKS{let(mut c,mut n,mut uc,mut un,mut abst)=(0,0,0,0,0);
  for x in rows{for (ctx,gold)in [("old",&x.old),("new",&x.new)]{if let Some(y)=gold.get(task){n+=1;c+=usize::from(contextual(prior,new,&x.observation,task,ctx)==y.to_string());}}
   let expected=match (x.old.get(task),x.new.get(task)){(Some(a),Some(b))if a==b=>a.to_string(),_=>"abstain".into()};let result=contextual(prior,new,&x.observation,task,"unknown");un+=1;uc+=usize::from(result==expected);abst+=usize::from(result=="abstain");
  }correct+=c;total+=n;unknown_correct+=uc;unknown_total+=un;abstained+=abst;metrics.insert(task.into(),json!({"correct":c,"total":n,"unknown_correct":uc,"unknown_total":un,"abstentions":abst}));
 }
 Ok(json!({"worlds":rows.len(),"correct":correct,"total":total,"unknown_correct":unknown_correct,"unknown_total":unknown_total,"abstentions":abstained,"tasks":metrics,"old_digest":digest(prior),"new_digest":digest(new),"version_graph":check_versions(prior,new,p)?,"old_cabin_proof":implication(prior,&valuations(prior),"cabin","house"),"new_cabin_proof":implication(new,&valuations(new),"cabin","house")}))
}
fn main()->Res<()>{
 let a:Vec<_>=std::env::args().skip(1).collect();let mode=arg(&a,"--mode","eval");
 let prior=cold(Path::new(&arg(&a,"--prior","")))?;
 let p=arg(&a,"--memory","");let p=Path::new(&p);
 let out=arg(&a,"--out","report.json");
 if mode=="learn"{
  let raw=fs::read(arg(&a,"--data",""))?;let o:Vec<Obs>=serde_json::from_slice(&raw)?;
  let mut teacher=Teacher::new(&arg(&a,"--oracle",""),&arg(&a,"--seed","38001"),o.len())?;
  let l=teach(&o,&mut teacher,sha(&raw),&prior)?;teacher.stop()?;persist(&l,p)?;version_graph(&prior,&l,p)?;
  assert_eq!(digest(&l),digest(&cold(p)?));let versions=check_versions(&prior,&l,p)?;
  let changes:Vec<_>=prior.programs.iter().filter(|(k,v)|l.programs.get(*k)!=Some(*v)).map(|(k,_)|k.clone()).collect();
  let evidence=l.evidence.iter().fold(BTreeMap::<String,usize>::new(),|mut a,e|{*a.entry(e.kind.clone()).or_default()+=1;a});
  let count=l.evidence.iter().map(|e|e.oracle_checks).sum::<usize>();
  let r=json!({"old_digest":digest(&prior),"new_digest":digest(&l),"worlds":o.len(),"changed":changes,"old_programs":prior.programs,"new_programs":l.programs,"rent_reuse":l.programs["rent"].calls(),"evidence_counts":evidence,"oracle_checks":count,"version_graph":versions});
  fs::write(out,serde_json::to_vec_pretty(&r)?)?;
 }else if mode=="audit"{let l=cold(p)?;fs::write(out,serde_json::to_vec_pretty(&l)?)?;}
 else{let l=cold(p)?;let rows:Vec<VersionRow>=serde_json::from_slice(&fs::read(arg(&a,"--data",""))?)?;let r=version_eval(&prior,&l,&rows,p)?;fs::write(out,serde_json::to_vec_pretty(&r)?)?;}
 Ok(())
}
#[cfg(test)]mod tests{use super::*;#[test]fn no_scores_in_program(){let a=Program{terms:vec![vec![Atom::Bool("extent".into(),true),Atom::Bool("work".into(),true)],vec![Atom::Bool("term".into(),true),Atom::Bool("authority".into(),true)]]};let o=Obs{id:"x".into(),facts:BTreeMap::from([("extent".into(),true),("work".into(),true),("term".into(),false),("authority".into(),false)]),area:Some(20),occupancy:0};assert!(eval(&a,&o,&BTreeMap::new()));assert_eq!(a.literal_count(),4);}#[test]fn exact_version_space_with_counterexamples(){let o:Vec<_>=(0..4).map(|i|Obs{id:i.to_string(),facts:BTreeMap::from([("x".into(),i&1!=0),("y".into(),i&2!=0)]),area:None,occupancy:0}).collect();let t=terms(&o,&BTreeMap::new());let knew=BTreeMap::from([(0,false),(1,false),(2,false),(3,true)]);let p=synth(&o,&t,&knew).unwrap();assert_eq!(p[0].0.literal_count(),2);assert!(eval(&p[0].0,&o[3],&BTreeMap::new()));}}
#[cfg(test)]mod revision_tests {
 use super::*;
 fn mem(programs:BTreeMap<String,Program>)->Learned{Learned{programs,kinds:BTreeMap::new(),invariants:vec![],evidence:vec![],training_worlds:0,source_sha:String::new(),observations:vec![]}}
 #[test]fn no_context_guess(){let old=mem(BTreeMap::from([("cabin".into(),Program{terms:vec![vec![Atom::AreaLE(60)]]})]));let new=mem(BTreeMap::from([("cabin".into(),Program{terms:vec![vec![Atom::AreaLE(40)]]}),("rent".into(),Program::constant(true))]));let mut o=Obs{id:"x".into(),facts:BTreeMap::new(),area:Some(50),occupancy:0};assert_eq!(contextual(&old,&new,&o,"cabin","unknown"),"abstain");assert_eq!(contextual(&old,&new,&o,"cabin","old"),"true");assert_eq!(contextual(&old,&new,&o,"cabin","new"),"false");assert_eq!(contextual(&old,&new,&o,"rent","unknown"),"abstain");o.area=Some(30);assert_eq!(contextual(&old,&new,&o,"cabin","unknown"),"true");}
}
