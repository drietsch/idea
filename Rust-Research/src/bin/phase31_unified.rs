//! Shared typed semantic compiler/solver and learned graph alias evidence.
use grafeo::GrafeoDB;use serde::{Serialize,Deserialize};use serde_json::{json,Value};use sha2::{Sha256,Digest};
use std::{collections::{BTreeMap,BTreeSet,HashMap},fs,path::Path};
type Res<T>=Result<T,Box<dyn std::error::Error>>;
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
#[derive(Serialize,Deserialize,Default)]struct Syn{lemmas:Vec<String>,parents:Vec<String>}
#[derive(Serialize,Deserialize,Default)]struct LexData{syn:BTreeMap<String,Syn>,exc:BTreeMap<String,Vec<String>>}
struct Lex{words:HashMap<String,BTreeSet<char>>,exc:BTreeMap<String,Vec<String>>,syn:BTreeMap<String,Syn>,noun_senses:BTreeMap<String,BTreeSet<String>>,digest:String}
fn load(dir:&Path)->Res<Lex>{
 let db=GrafeoDB::open(dir.join("natural-logic.grafeo"))?;let s=db.session();let mut d=LexData::default();
 for r in s.execute("MATCH (n:LexSynset) RETURN n.sid,n.lemmas")?.into_rows(){d.syn.insert(r[0].as_str().ok_or("sid")?.into(),Syn{lemmas:serde_json::from_str(r[1].as_str().ok_or("lemmas")?)?,parents:vec![]});}
 for r in s.execute("MATCH (a:LexSynset)-[:IS_A]->(b:LexSynset) RETURN a.sid,b.sid")?.into_rows(){d.syn.get_mut(r[0].as_str().ok_or("sid")?).ok_or("unknown parent")?.parents.push(r[1].as_str().ok_or("target")?.into())}
 for r in s.execute("MATCH (m:MorphException) RETURN m.key,m.lemmas")?.into_rows(){d.exc.insert(r[0].as_str().ok_or("key")?.into(),serde_json::from_str(r[1].as_str().ok_or("value")?)?);}
 for v in d.syn.values_mut(){v.lemmas.sort();v.lemmas.dedup();v.parents.sort();v.parents.dedup()}for v in d.exc.values_mut(){v.sort();v.dedup()}
 let digest=sha(&serde_json::to_vec(&d)?);
 if digest!=fs::read_to_string(dir.join("prior-sha256.txt"))?.trim(){return Err("WordNet graph hash mismatch".into())}
 let mut words:HashMap<String,BTreeSet<char>>=HashMap::new();let mut noun_senses:BTreeMap<String,BTreeSet<String>>=BTreeMap::new();for(id,n)in &d.syn{let p=id.chars().next().unwrap();for w in &n.lemmas{words.entry(w.clone()).or_default().insert(p);if p=='n'{noun_senses.entry(w.clone()).or_default().insert(id.clone());}}}
 drop(s);db.close()?;Ok(Lex{words,exc:d.exc,syn:d.syn,noun_senses,digest})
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
fn noun(lex:&Lex,w:&str)->String{let l=lex.lemmas(w,'n');l.first().cloned().unwrap_or(w.into())}

#[path="phase31/logic.rs"] mod logic;
#[path="phase31/raw.rs"] mod raw;
#[path="phase31/resolution.rs"] mod resolution;
use logic::*;
use raw::{Parser,OrMode};
#[derive(Clone,Deserialize)]struct Row{id:String,story:u64,p:Vec<String>,h:String,label:String,#[serde(default)]gold_p:Vec<String>,#[serde(default)]gold_h:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]struct Edge{a:String,b:String,support:usize,conflicts:usize,stories:Vec<u64>}
#[derive(Clone,Debug,Serialize,Deserialize,Default)]struct Memory{edges:Vec<Edge>,shapes:BTreeMap<String,usize>,validated_shapes:BTreeMap<String,usize>,operator_support:BTreeMap<String,usize>,aligned_sentences:usize,training_stories:usize}
fn key(p:&str,a:usize)->String{format!("{a}:{p}")}
fn shape(f:&F)->String{match f{F::A(_,t)=>format!("P{}",t.len()),F::Not(a)=>format!("N({})",shape(a)),F::And(a)=>format!("A({})",a.iter().map(shape).collect::<Vec<_>>().join(",")),F::Or(a)=>format!("O({})",a.iter().map(shape).collect::<Vec<_>>().join(",")),F::Imp(a,b)=>format!("I({},{})",shape(a),shape(b)),F::Iff(a,b)=>format!("E({},{})",shape(a),shape(b)),F::Xor(a,b)=>format!("X({},{})",shape(a),shape(b)),F::All(_,a)=>format!("U({})",shape(a)),F::Ex(_,a)=>format!("S({})",shape(a))}}
fn align(a:&F,b:&F,z:&mut Vec<(String,String)>)->bool{
 match (a,b){
 (F::A(a,at),F::A(b,bt)) if at.len()==bt.len()&&at.iter().zip(bt).all(|(a,b)|match(a,b){(Term::Var(_),Term::Var(_))=>true,(Term::Const(a),Term::Const(b))=>a.replace('_',"").eq_ignore_ascii_case(&b.replace('_',"")),_=>false})=>{z.push((key(a,at.len()),key(b,bt.len())));true},
 (F::Not(a),F::Not(b))|(F::All(_,a),F::All(_,b))|(F::Ex(_,a),F::Ex(_,b))=>align(a,b,z),
 (F::Imp(a,b),F::Imp(c,d))=>align(a,c,z)&&align(b,d,z),
 // Ambiguous permutations of commutative operands are not training evidence.
 (F::And(a),F::And(b))|(F::Or(a),F::Or(b)) if a.len()==b.len()=>{
  let mut seen=BTreeSet::new();for x in a{let sh=shape(x);if !seen.insert(sh.clone()){return false}let y:Vec<_>=b.iter().filter(|y|shape(y)==sh).collect();if y.len()!=1||!align(x,y[0],z){return false}}true
 },_=>false}
}
fn count_op(f:&F,kind:&str)->bool{match f{F::Xor(a,b)=>kind=="xor"||count_op(a,kind)||count_op(b,kind),F::Or(a)=>kind=="or"||a.iter().any(|a|count_op(a,kind)),F::And(a)=>kind=="and"||a.iter().any(|a|count_op(a,kind)),F::Imp(a,b)=>kind=="imp"||count_op(a,kind)||count_op(b,kind),F::Iff(a,b)=>kind=="iff"||count_op(a,kind)||count_op(b,kind),F::Not(a)=>kind=="not"||count_op(a,kind),F::All(_,a)=>kind=="all"||count_op(a,kind),F::Ex(_,a)=>kind=="ex"||count_op(a,kind),_=>false}}
fn learn(lex:&Lex,rows:&[Row])->Memory{
 let mut m=Memory::default();let mut unique=BTreeSet::new();let mut groups:BTreeMap<u64,BTreeMap<String,BTreeSet<String>>>=BTreeMap::new();
 for r in rows{let mut all=r.p.clone();all.push(r.h.clone());let names=raw::names(lex,&all);let p=Parser{lex,names,or_mode:OrMode::Inclusive};
 for (s,g) in r.p.iter().zip(&r.gold_p){if !unique.insert((r.story,s.clone(),g.clone())){continue}let Some(b)=parse_gold(g)else{continue};
 let tok=raw::tokens(s);
 for (marker,ops) in [("either",vec!["xor","or"]),("neither",vec!["not","and","or"]),("if",vec!["imp","iff"]),("all",vec!["all","ex"]),("some",vec!["ex","all"])]{if tok.iter().any(|t|t==marker){*m.operator_support.entry(format!("{marker}:total")).or_default()+=1;for k in ops{if count_op(&b,k){*m.operator_support.entry(format!("{marker}:{k}")).or_default()+=1;}}}}
 let Some(a)=p.parse(s)else{continue};let sh=shape(&a);*m.shapes.entry(sh.clone()).or_default()+=1;let mut z=vec![];if align(&a,&b,&mut z){m.aligned_sentences+=1;*m.validated_shapes.entry(sh).or_default()+=1;let m=groups.entry(r.story).or_default();for (a,b) in z{m.entry(a).or_default().insert(b);}}}}
 m.training_stories=rows.iter().map(|r|r.story).collect::<BTreeSet<_>>().len();
 let mut pairs:BTreeMap<(String,String),BTreeSet<u64>>=BTreeMap::new();
 for (sid,g) in &groups{let a:Vec<_>=g.iter().filter(|(_,gs)|gs.len()==1).collect();for i in 0..a.len(){for j in i+1..a.len(){if a[i].1==a[j].1{pairs.entry((a[i].0.clone(),a[j].0.clone())).or_default().insert(*sid);}}}}
 for ((a,b),stories) in pairs{let conflicts=groups.values().filter(|g|match(g.get(&a),g.get(&b)){(Some(x),Some(y))=>x.is_disjoint(y),_=>false}).count();m.edges.push(Edge{a,b,support:stories.len(),conflicts,stories:stories.into_iter().collect()})}
 m.edges.sort();m
}
fn memory_digest(m:&Memory)->String{sha(&serde_json::to_vec(m).unwrap())}
fn persist(m:&Memory,dir:&Path)->Res<()>{
 fs::create_dir_all(dir)?;let path=dir.join("semantic-alias.grafeo");if path.exists(){return Err("existing learned graph; use fresh directory".into())}
 let db=GrafeoDB::open(path)?;use grafeo::Value as V;
 let d=memory_digest(m);
 let root=db.create_node_with_props(&["SemanticCompiler"],[("digest",V::from(d.as_str())),("aligned",V::from(m.aligned_sentences.to_string().as_str())),("stories",V::from(m.training_stories.to_string().as_str()))])?;
 let mut ids=BTreeMap::new();for e in &m.edges{for p in [&e.a,&e.b]{if !ids.contains_key(p){let node=db.create_node_with_props(&["SurfacePredicate"],[("key",V::from(p.as_str()))])?;ids.insert(p.clone(),node);db.create_edge(root,node,"HAS_PREDICATE")?;}}}
 for e in &m.edges{let edge=db.create_edge(ids[&e.a],ids[&e.b],"EQUIV_CANDIDATE")?;db.set_edge_property(edge,"support",V::from(e.support.to_string().as_str()))?;db.set_edge_property(edge,"conflicts",V::from(e.conflicts.to_string().as_str()))?;db.set_edge_property(edge,"stories",V::from(serde_json::to_string(&e.stories)?.as_str()))?;}
 for (sh,n) in &m.shapes{let node=db.create_node_with_props(&["Construction"],[("shape",V::from(sh.as_str())),("count",V::from(n.to_string().as_str())),("aligned",V::from(m.validated_shapes.get(sh).copied().unwrap_or(0).to_string().as_str()))])?;db.create_edge(root,node,"HAS_CONSTRUCTION")?;}
 for (k,n) in &m.operator_support{let node=db.create_node_with_props(&["OperatorEvidence"],[("key",V::from(k.as_str())),("count",V::from(n.to_string().as_str()))])?;db.create_edge(root,node,"HAS_OPERATOR_EVIDENCE")?;}
 db.close()?;fs::write(dir.join("semantic-sha256.txt"),format!("{d}\n"))?;Ok(())
}
fn cold(dir:&Path)->Res<Memory>{
 let db=GrafeoDB::open(dir.join("semantic-alias.grafeo"))?;let s=db.session();let mut m=Memory::default();
 let r=s.execute("MATCH (n:SemanticCompiler) RETURN n.digest,n.aligned,n.stories")?.into_rows();if r.len()!=1{return Err("missing compiler root".into())}let digest=r[0][0].as_str().ok_or("digest")?.to_owned();m.aligned_sentences=r[0][1].as_str().ok_or("aligned")?.parse()?;m.training_stories=r[0][2].as_str().ok_or("stories")?.parse()?;
 for r in s.execute("MATCH (a:SurfacePredicate)-[e:EQUIV_CANDIDATE]->(b:SurfacePredicate) RETURN a.key,b.key,e.support,e.conflicts,e.stories")?.into_rows(){m.edges.push(Edge{a:r[0].as_str().ok_or("a")?.into(),b:r[1].as_str().ok_or("b")?.into(),support:r[2].as_str().ok_or("support")?.parse()?,conflicts:r[3].as_str().ok_or("conflicts")?.parse()?,stories:serde_json::from_str(r[4].as_str().ok_or("stories")?)?})}
 for r in s.execute("MATCH (n:SemanticCompiler)-[:HAS_CONSTRUCTION]->(c:Construction) RETURN c.shape,c.count,c.aligned")?.into_rows(){let sh=r[0].as_str().ok_or("shape")?.to_owned();m.shapes.insert(sh.clone(),r[1].as_str().ok_or("count")?.parse()?);let al:usize=r[2].as_str().ok_or("aligned")?.parse()?;if al>0{m.validated_shapes.insert(sh,al);}}
 for r in s.execute("MATCH (n:SemanticCompiler)-[:HAS_OPERATOR_EVIDENCE]->(e:OperatorEvidence) RETURN e.key,e.count")?.into_rows(){m.operator_support.insert(r[0].as_str().ok_or("key")?.into(),r[1].as_str().ok_or("count")?.parse()?);}
 m.edges.sort();if memory_digest(&m)!=digest||fs::read_to_string(dir.join("semantic-sha256.txt"))?.trim()!=digest{return Err("cold semantic graph digest mismatch".into())}drop(s);db.close()?;Ok(m)
}
fn compatible_alias(a:&str,b:&str)->bool{
 let a=a.split_once(':').and_then(|x|x.1.split_once(':')).map(|x|x.1).unwrap_or(a);
 let b=b.split_once(':').and_then(|x|x.1.split_once(':')).map(|x|x.1).unwrap_or(b);
 let normalize=|s:&str|s.split('_').filter(|w|!matches!(*w,"thing"|"person"|"individual"|"one")).map(str::to_owned).collect::<Vec<_>>();
 let a=normalize(a);let b=normalize(b);!a.is_empty()&&a==b
}
fn aliases(m:&Memory)->BTreeMap<String,String>{
 let mut graph:BTreeMap<String,BTreeSet<String>>=BTreeMap::new();for e in &m.edges{if e.support>=2&&e.conflicts==0&&compatible_alias(&e.a,&e.b){graph.entry(e.a.clone()).or_default().insert(e.b.clone());graph.entry(e.b.clone()).or_default().insert(e.a.clone());}}
 let mut out=BTreeMap::new();for (a,b) in &graph{if b.len()==1{let bb=b.first().unwrap();if graph.get(bb).is_some_and(|x|x.len()==1){let canon=a.min(bb);out.insert(a.clone(),canon.clone());}}}out
}
fn alias(f:&F,a:&BTreeMap<String,String>)->F{
 match f{F::A(p,t)=>{let k=key(p,t.len());F::A(a.get(&k).and_then(|x|x.split_once(':').map(|(_,x)|x.to_owned())).unwrap_or(p.clone()),t.clone())},F::Not(x)=>not(alias(x,a)),F::And(x)=>and(x.iter().map(|x|alias(x,a)).collect()),F::Or(x)=>or(x.iter().map(|x|alias(x,a)).collect()),F::Imp(x,y)=>imp(alias(x,a),alias(y,a)),F::Iff(x,y)=>F::Iff(Box::new(alias(x,a)),Box::new(alias(y,a))),F::Xor(x,y)=>F::Xor(Box::new(alias(x,a)),Box::new(alias(y,a))),F::All(v,x)=>all(v,alias(x,a)),F::Ex(v,x)=>ex(v,alias(x,a))}
}
fn gold(s:&str)->Answer{match s.to_lowercase().as_str(){"true"|"yes"=>Answer::Yes,"false"|"no"=>Answer::No,"unknown"=>Answer::Unknown,_=>Answer::Abstain}}
#[derive(Default,Serialize)]struct Stats{n:usize,answered:usize,correct:usize,confusion:[[usize;4];3],same_baseline_correct:usize}
impl Stats{fn add(&mut self,a:Answer,g:Answer,base:Answer){let ix=|x|match x{Answer::Yes=>0,Answer::No=>1,Answer::Unknown=>2,Answer::Abstain=>3};self.n+=1;self.confusion[ix(g)][ix(a)]+=1;if a!=Answer::Abstain{self.answered+=1;self.correct+=usize::from(a==g);self.same_baseline_correct+=usize::from(base==g)}}}

fn symbols(f:&F,out:&mut BTreeSet<String>){match f{F::A(p,t)=>{out.insert(key(p,t.len()));},F::Not(a)|F::All(_,a)|F::Ex(_,a)=>symbols(a,out),F::And(a)|F::Or(a)=>for a in a{symbols(a,out)},F::Imp(a,b)|F::Iff(a,b)|F::Xor(a,b)=>{symbols(a,out);symbols(b,out)}}}
fn connected(ps:&[F],h:&F)->bool{let mut p=BTreeSet::new();for f in ps{symbols(f,&mut p)}let mut q=BTreeSet::new();symbols(h,&mut q);!q.is_empty()&&q.is_subset(&p)}
fn known_shape(m:&Memory,f:&F)->bool{let s=shape(f);let n=m.shapes.get(&s).copied().unwrap_or(0);let a=m.validated_shapes.get(&s).copied().unwrap_or(0);n>=3&&2*a>=n}
fn unary(f:&F,out:&mut BTreeSet<String>){match f{F::A(p,t) if t.len()==1&&p.starts_with("p:")=>{out.insert(p.clone());},F::A(..)=>{},F::Not(a)|F::All(_,a)|F::Ex(_,a)=>unary(a,out),F::And(a)|F::Or(a)=>for a in a{unary(a,out)},F::Imp(a,b)|F::Iff(a,b)|F::Xor(a,b)=>{unary(a,out);unary(b,out)}}}
fn directed(lex:&Lex,a:&str,b:&str)->bool{
 if a==b{return true}
 let mut q=vec![a.to_owned()];let mut visited=BTreeSet::new();
 for _ in 0..4{let mut next=vec![];for s in q{if !visited.insert(s.clone()){continue}if let Some(n)=lex.syn.get(&s){for p in &n.parents{if p==b{return true}next.push(p.clone())}}}q=next;}false
}
fn lexical_axioms(lex:&Lex,ps:&[F],h:&F)->Vec<F>{
 let mut preds=BTreeSet::new();for p in ps{unary(p,&mut preds)}unary(h,&mut preds);
 let maps:Vec<_>=preds.iter().filter_map(|p|{let a=p.strip_prefix("p:")?;let s=lex.noun_senses.get(a)?;if s.len()==1{Some((p,s.first()?))}else{None}}).collect();
 if maps.len()>30{return vec![]}
 let mut axioms=vec![];for (a,x)in &maps{for (b,y)in &maps{if a!=b&&directed(lex,x,y){axioms.push(all("wn",imp(atom(a,vec![v("wn")]),atom(b,vec![v("wn")]))))}}}axioms
}

fn evaluate(lex:&Lex,m:&Memory,rows:&[Row])->Value{
 let mut report:BTreeMap<String,Stats>=BTreeMap::new();let mut details=vec![];let mut parsed=BTreeMap::<String,usize>::new();let mut changed=0;let mut lexical_edges=0;let am=aliases(m);
 for (i,r) in rows.iter().enumerate(){let g=gold(&r.label);if g==Answer::Abstain{continue}let mut s=r.p.clone();s.push(r.h.clone());let names=raw::names(lex,&s);let base=if r.p.iter().any(|s|raw::tokens(s)==raw::tokens(&r.h)){Answer::Yes}else{Answer::Unknown};
 let mut pred=BTreeMap::new();pred.insert("surface".to_string(),base);let mut formulas=vec![];let mut acc=vec![];let mut partial=vec![];let mut graphs=vec![];let mut grounded=vec![];let mut strict=vec![];
 for (n,mode) in [("inclusive",OrMode::Inclusive),("exclusive",OrMode::Exclusive)]{
  let p=Parser{lex,names:names.clone(),or_mode:mode};let parts:Vec<Option<F>>=r.p.iter().map(|s|p.parse(s)).collect();let ps:Option<Vec<_>>=parts.iter().cloned().collect();let h=p.parse(&r.h);
  let ans=match(&ps,&h){(Some(p),Some(h))=>{*parsed.entry(n.into()).or_default()+=1;infer(p,h)},_=>Answer::Abstain};
  pred.insert(n.into(),ans);
  let a=match(&ps,&h){(Some(p),Some(h))=>{let pp:Vec<_>=p.iter().map(|x|alias(x,&am)).collect();let hh=alias(h,&am);if p!=&pp||h!=&hh{changed+=1}if p==&pp&&h==&hh{ans}else{infer(&pp,&hh)}},_=>Answer::Abstain};
  pred.insert(format!("alias_{n}"),a);acc.push(ans);acc.push(a);
  let pa=if let Some(h)=&h{let subset:Vec<_>=parts.iter().flatten().cloned().collect();if subset.is_empty(){Answer::Abstain}else if ps.is_some(){ans}else{match infer(&subset,h){Answer::Yes=>Answer::Yes,Answer::No=>Answer::No,_=>Answer::Abstain}}}else{Answer::Abstain};partial.push(pa);pred.insert(format!("partial_{n}"),pa);
  let co=if pa==Answer::Unknown{if let(Some(p),Some(h))=(&ps,&h){if connected(p,h){pa}else{Answer::Abstain}}else{Answer::Abstain}}else{pa};grounded.push(co);pred.insert(format!("connected_{n}"),co);
  let sh=if co!=Answer::Abstain{if let(Some(p),Some(h))=(&ps,&h){if p.iter().all(|p|known_shape(m,p))&&known_shape(m,h){co}else{Answer::Abstain}}else{Answer::Abstain}}else{co};strict.push(sh);
  let ga=if let(Some(p),Some(h))=(&ps,&h){let axioms=lexical_axioms(lex,p,h);lexical_edges+=axioms.len();if axioms.is_empty(){ans}else{let mut p=p.clone();p.extend(axioms);infer(&p,h)}}else{Answer::Abstain};graphs.push(ga);pred.insert(format!("graph_{n}"),ga);
  if n=="inclusive"{if let(Some(p),Some(h))=(&ps,&h){let mut yes=false;let mut no=false;for x in p{let a=infer(&[x.clone()],h);yes|=a==Answer::Yes;no|=a==Answer::No}pred.insert("single".into(),match(yes,no){(true,false)=>Answer::Yes,(false,true)=>Answer::No,_=>Answer::Unknown});}else{pred.insert("single".into(),Answer::Abstain);}}
  formulas.push(json!({"mode":n,"premises":parts.iter().map(|x|x.as_ref().map(|f|format!("{f:?}"))).collect::<Vec<_>>(),"hypothesis":h.as_ref().map(|v|format!("{v:?}"))}));
 }
 let consensus=if acc.iter().all(|x|*x!=Answer::Abstain&&*x==acc[0]){acc[0]}else{Answer::Abstain};pred.insert("consensus".into(),consensus);
 let part=if partial[0]!=Answer::Abstain&&partial[0]==partial[1]{partial[0]}else{Answer::Abstain};pred.insert("partial_consensus".into(),part);
 let proof=if matches!(part,Answer::Yes|Answer::No){part}else{Answer::Abstain};pred.insert("proof_only".into(),proof);
 let ground=if grounded[0]!=Answer::Abstain&&grounded[0]==grounded[1]{grounded[0]}else{Answer::Abstain};pred.insert("connected_consensus".into(),ground);
 let strict=if strict[0]!=Answer::Abstain&&strict[0]==strict[1]{strict[0]}else{Answer::Abstain};pred.insert("shape_consensus".into(),strict);
 let graph=if graphs[0]!=Answer::Abstain&&graphs[0]==graphs[1]{graphs[0]}else{Answer::Abstain};pred.insert("graph_consensus".into(),graph);
 for(k,v)in &pred{report.entry(k.clone()).or_default().add(*v,g,base)}
 details.push(json!({"id":r.id,"story":r.story,"gold":g.name(),"predictions":pred.iter().map(|(k,v)|(k.clone(),v.name())).collect::<BTreeMap<_,_>>(),"typed":formulas}));
 if i%100==99{eprintln!("processed {} / {}",i+1,rows.len())}
 }
 json!({"metrics":report,"parsed":parsed,"alias_variant_changes":changed,"wordnet_axiom_instances":lexical_edges,"alias_symbols":am.len(),"memory_digest":memory_digest(m),"lexical_digest":lex.digest,"details":details})
}
fn diagnose(rows:&[Row])->Value{let mut seen=BTreeSet::new();let(mut stories,mut parsed,mut sat,mut unsat,mut limit,mut provable,mut challenges)=(0,0,0,0,0,0,0);let(mut gp,mut gc)=(0,0);let mut exact_gold=Stats::default();
 for r in rows{if seen.insert(r.story){stories+=1;let ps:Option<Vec<_>>=r.gold_p.iter().map(|s|parse_gold(s)).collect();if let Some(ps)=ps{if !ps.is_empty(){parsed+=1;let a=check(&ps);match a{Check::Sat=>sat+=1,Check::Unsat=>unsat+=1,Check::Limit=>limit+=1}if a==Check::Sat{for p in ps.iter().take(2){challenges+=1;provable+=usize::from(infer(&ps,p)==Answer::Yes)}}}}}
 if let Some(h)=&r.gold_h{gc+=1;if let(Some(p),Some(h))=(r.gold_p.iter().map(|s|parse_gold(s)).collect::<Option<Vec<_>>>(),parse_gold(h)){gp+=1;let g=gold(&r.label);if g!=Answer::Abstain{exact_gold.add(infer(&p,&h),g,Answer::Unknown)}}}
 }
 json!({"distinct_stories":stories,"parsed_premise_stories":parsed,"premise_sat":sat,"premise_unsat":unsat,"premise_limit":limit,"premise_entailment_sanity_total":challenges,"premise_entailment_sanity_yes":provable,"provided_gold_conclusions":gc,"parsed_gold_conclusions":gp,"gold_inference":exact_gold})
}
fn arg(a:&[String],k:&str,d:&str)->String{a.windows(2).find(|p|p[0]==k).map(|p|p[1].clone()).unwrap_or(d.into())}
fn main()->Res<()>{
 let a:Vec<String>=std::env::args().skip(1).collect();let path=arg(&a,"--data","");let bytes=fs::read(&path)?;let rows:Vec<Row>=serde_json::from_slice(&bytes)?;
 let mode=arg(&a,"--mode","eval");let out=arg(&a,"--out","report.json");
 let mut report=if mode=="diagnose"{diagnose(&rows)}else{
 let lex=load(Path::new(&arg(&a,"--prior","")))?;let md=arg(&a,"--memory","");let dir=Path::new(&md);
 if mode=="learn"{let m=learn(&lex,&rows);persist(&m,dir)?;let recovered=cold(dir)?;if memory_digest(&m)!=memory_digest(&recovered){return Err("cold learned graph differs".into())}json!({"memory":m,"digest":memory_digest(&m),"alias_symbols":aliases(&m).len(),"edge_count":m.edges.len(),"construction_count":m.shapes.len(),"lexical_digest":lex.digest})}
 else{let m=cold(dir)?;evaluate(&lex,&m,&rows)}
 };report["source_sha"]=json!(sha(&bytes));fs::write(out,serde_json::to_vec_pretty(&report)?)?;Ok(())
}
#[cfg(test)]mod tests {use super::*;#[test]fn alias_graph_conflict(){let m=Memory{edges:vec![Edge{a:"1:p:dog".into(),b:"1:p:canine".into(),support:2,conflicts:1,stories:vec![1,2]}],..Default::default()};assert!(aliases(&m).is_empty());}}
