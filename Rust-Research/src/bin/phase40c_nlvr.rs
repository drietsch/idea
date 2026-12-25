//! Grounded human-English construction induction using exact version spaces.
//! Each retained construction has an explicit executable program; no
//! weights, nearest-neighbour retrieval, learned rankings, or LLM.
use grafeo::{GrafeoDB,Value as V};
use serde::{Deserialize,Serialize};use serde_json::json;use sha2::{Sha256,Digest};
use std::{collections::{BTreeMap,BTreeSet},fs,path::Path};
type Res<T>=Result<T,Box<dyn std::error::Error>>;
#[derive(Clone,Debug,Serialize,Deserialize)]struct Obj{#[serde(rename="type")]kind:String,color:String,size:i64,x_loc:i64,y_loc:i64}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Row{sentence:String,label:String,identifier:String,structured_rep:Vec<Vec<Obj>>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,Default)]struct Slots{colors:Vec<String>,shapes:Vec<String>,sizes:Vec<i64>,numbers:Vec<i64>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Parsed{key:String,slots:Slots}
fn parse(s:&str)->Parsed{
 let mut slots=Slots::default();let mut key=vec![];
 for w in s.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()){
  match w{
   "black"|"yellow"|"blue"=>{let v=if w=="blue"{"#0099ff"}else if w=="black"{"Black"}else{"Yellow"};key.push(format!("C{}",slots.colors.len()));slots.colors.push(v.into());}
   "circle"|"circles"|"triangle"|"triangles"|"square"|"squares"=>{key.push(format!("S{}",slots.shapes.len()));slots.shapes.push(w.trim_end_matches('s').into());}
   "small"|"medium"|"large"|"big"=>{key.push(format!("Z{}",slots.sizes.len()));slots.sizes.push(match w{"small"=>10,"medium"=>20,_=>30});}
   "a"|"an"|"zero"|"one"|"two"|"three"|"four"|"five"|"six"|"seven"|"eight"|"nine"|"ten"|"0"|"1"|"2"|"3"|"4"|"5"|"6"|"7"|"8"|"9"|"10"=>{let n=match w{"zero"=>0,"a"|"an"|"one"=>1,"two"=>2,"three"=>3,"four"=>4,"five"=>5,"six"=>6,"seven"=>7,"eight"=>8,"nine"=>9,"ten"=>10,_=>w.parse().unwrap()};key.push(format!("N{}",slots.numbers.len()));slots.numbers.push(n);}
   "the"=>{},"is"|"are"|"be"=>key.push("be".into()),"contains"|"contain"|"containing"=>key.push("contain".into()),
   "has"|"have"|"having"=>key.push("have".into()),"objects"|"object"|"items"|"item"|"blocks"|"block"|"shapes"|"shape"=>key.push("object".into()),
   "boxes"|"box"=>key.push("box".into()),"towers"|"tower"=>key.push("tower".into()),"each"|"every"=>key.push("every".into()),
   "bottom"|"base"=>key.push("bottom".into()),"topmost"|"top"=>key.push("top".into()),"grey"|"gray"=>key.push("gray".into()),
   "closely"=>{},_=>key.push(w.into())
  }
 }
 Parsed{key:key.join(" "),slots}
}

// A supplied, conservative syntactic abstraction, NOT a learned word meaning.
// It identifies count-phrase roles and preserves quantifier/region words in
// the key; all executable interpretations remain learned by exact feedback.
fn abstract_parse(p:&Parsed)->Option<Parsed>{
 if p.slots.colors.len()>1||p.slots.shapes.len()>1||p.slots.sizes.len()>1{return None}
 let mut words:Vec<String>=p.key.split_whitespace().map(str::to_owned).collect();
 // Normalize spelling and transparent grammatical alternations.
 for w in &mut words{*w=match w.as_str(){"atleast"=>"at_least","atmost"=>"at_most","only"=>"exactly","contain"|"have"=>"with","edge"=>"wall",_=>w}.to_owned()}
 let mut clean=vec![];let mut j=0;
 while j<words.len(){if words[j]=="at"&&j+1<words.len()&&matches!(words[j+1].as_str(),"least"|"most"){clean.push(format!("at_{}",words[j+1]));j+=2;continue}if matches!(words[j].as_str(),"there"|"be"|"gray"|"which"|"that"|"present"){j+=1;continue}clean.push(words[j].clone());j+=1;}
 let mut slots=p.slots.clone();if slots.colors.is_empty(){slots.colors.push(String::new())}if slots.shapes.is_empty(){slots.shapes.push(String::new())}if slots.sizes.is_empty(){slots.sizes.push(0)}
 let marker=|ws:&[String]|->Option<String>{
  let mut m=vec![];for w in ws{if matches!(w.as_str(),"exactly"|"at_least"|"at_most"|"no"|"none"|"not"|"all"|"every"|"any"){m.push(w.clone())}}
  if m.len()>2{return None}Some(if m.is_empty(){"plain".into()}else{m.join("+")})
 };
 let attr=|w:&str|matches!(w,"C0"|"S0"|"Z0"|"object");
 let quant=|w:&str|matches!(w,"exactly"|"at_least"|"at_most"|"no"|"none"|"not"|"all"|"every"|"any");
 let number=|w:&str|w.starts_with('N')&&w[1..].chars().all(|c|c.is_ascii_digit());
 let scope=clean.iter().position(|w|matches!(w.as_str(),"box"|"tower")&&clean.iter().any(|x|x=="with"));
 let region_words=["touching","touch","wall","corner","top","bottom","left","right","side","on","at","of","center","middle"];
 let region=|ws:&[String]|->Option<String>{
  let mut r=vec![];for w in ws{if region_words.contains(&w.as_str())&&!matches!(w.as_str(),"on"|"at"|"of"){r.push(w.clone())}}
  if r.len()>3{return None}Some(if r.is_empty(){"any".into()}else{r.join(" ")})
 };
 if let Some(i)=scope{
  let b=clean.iter().position(|w|w=="with")?;if b<=i{return None}
  let outer=&clean[..i];let inner=&clean[b+1..];
  if !outer.iter().all(|w|quant(w)||number(w)){return None}
  if !inner.iter().all(|w|quant(w)||number(w)||attr(w)||region_words.contains(&w.as_str())){return None}
  let nums=|ws:&[String]|->Vec<usize>{ws.iter().filter(|w|number(w)).filter_map(|w|w[1..].parse().ok()).collect()};
  let a=nums(outer);let b=nums(inner);if a.len()>1||b.len()>1{return None}
  slots.numbers=vec![a.first().map_or(1,|i|p.slots.numbers[*i]),b.first().map_or(1,|i|p.slots.numbers[*i])];
  return Some(Parsed{key:format!("@box {} outer={} inner={} region={}",clean[i],marker(outer)?,marker(inner)?,region(inner)?),slots})
 }
 // Landmark box after a spatial phrase is not a quantified box scope.
 let mut core=clean.clone();if let Some(i)=clean.iter().position(|w|w=="box"){if clean[..i].iter().any(|w|region_words.contains(&w.as_str())){if clean[i+1..].iter().any(|w|!matches!(w.as_str(),"box"|"of")){return None}core.truncate(i);while core.last().is_some_and(|w|number(w)||w=="of"){core.pop();}}else{return None}}
 if !core.iter().all(|w|quant(w)||number(w)||attr(w)||region_words.contains(&w.as_str())){return None}
 if !core.iter().any(|w|attr(w)){return None}
 let nums:Vec<_>=core.iter().filter(|w|number(w)).map(|w|w[1..].parse::<usize>().unwrap()).collect();
 if nums.len()>1{return None}
 slots.numbers=vec![nums.first().map_or(1,|i|p.slots.numbers[*i])];
 Some(Parsed{key:format!("@global quant={} region={}",marker(&core)?,region(&core)?),slots})
}
#[derive(Copy,Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]enum Region{Any,TopWall,BottomWall,LeftWall,RightWall,Wall,Corner,Topmost,Bottommost,Center}
impl Region{fn eval(self,o:&Obj,b:&[Obj])->bool{let(x,y,z)=(o.x_loc,o.y_loc,o.size);match self{Self::Any=>true,Self::TopWall=>y==0,Self::BottomWall=>y+z==100,Self::LeftWall=>x==0,Self::RightWall=>x+z==100,Self::Wall=>x==0||y==0||x+z==100||y+z==100,Self::Corner=>(x==0||x+z==100)&&(y==0||y+z==100),Self::Topmost=>b.iter().all(|other|y<=other.y_loc),Self::Bottommost=>b.iter().all(|other|y+z>=other.y_loc+other.size),Self::Center=>(2*x+z-100).abs()<=z&&(2*y+z-100).abs()<=z}}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]struct Filter{color:Option<usize>,shape:Option<usize>,size:Option<usize>,region:Region}
impl Filter{fn all()->Self{Self{color:None,shape:None,size:None,region:Region::Any}}fn eval(&self,o:&Obj,b:&[Obj],s:&Slots)->bool{self.color.is_none_or(|i|s.colors[i].is_empty()||o.color==s.colors[i])&&self.shape.is_none_or(|i|s.shapes[i].is_empty()||o.kind==s.shapes[i])&&self.size.is_none_or(|i|s.sizes[i]==0||o.size==s.sizes[i])&&self.region.eval(o,b)}}
#[derive(Copy,Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]enum Cmp{Eq,Ge,Le,Ne}
impl Cmp{fn eval(self,a:i64,b:i64)->bool{match self{Self::Eq=>a==b,Self::Ge=>a>=b,Self::Le=>a<=b,Self::Ne=>a!=b}}}
#[derive(Copy,Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]enum Threshold{Const(i64),Num(usize),All}
impl Threshold{fn eval(self,s:&Slots,all:usize)->i64{match self{Self::Const(n)=>n,Self::Num(i)=>s.numbers[i],Self::All=>all as i64}}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]struct Condition{filter:Filter,cmp:Cmp,n:Threshold}
impl Condition{fn compare(&self,n:usize,total:usize,s:&Slots)->bool{self.cmp.eval(n as i64,self.n.eval(s,total))}fn eval(&self,b:&[Obj],s:&Slots)->bool{self.compare(b.iter().filter(|o|self.filter.eval(o,b,s)).count(),b.len(),s)}}
#[derive(Copy,Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]enum Rel{Left,Right,Above,Below,UpperLeft,SameHeight,Touch,Near}
impl Rel{fn eval(self,a:&Obj,b:&Obj)->bool{let ax=2*a.x_loc+a.size;let ay=2*a.y_loc+a.size;let bx=2*b.x_loc+b.size;let by=2*b.y_loc+b.size;let gx=(a.x_loc-b.x_loc-b.size).max(b.x_loc-a.x_loc-a.size).max(0);let gy=(a.y_loc-b.y_loc-b.size).max(b.y_loc-a.y_loc-a.size).max(0);match self{Self::Left=>ax<bx,Self::Right=>ax>bx,Self::Above=>ay<by,Self::Below=>ay>by,Self::UpperLeft=>ax<bx&&ay<by,Self::SameHeight=>ay==by,Self::Touch=>gx==0&&gy==0,Self::Near=>gx+gy<=10}}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]enum Program{Global(Condition),Boxes(Condition,Cmp,Threshold),BoxesAnd(Condition,Condition,Cmp,Threshold),Pair(Filter,Rel,Filter,Cmp,Threshold)}
impl Program{fn eval(&self,scene:&[Vec<Obj>],s:&Slots)->bool{match self{
 Self::Global(c)=>{let n=scene.iter().map(|b|b.iter().filter(|o|c.filter.eval(o,b,s)).count()).sum();c.compare(n,scene.iter().map(Vec::len).sum(),s)}
 Self::Boxes(c,cmp,t)=>cmp.eval(scene.iter().filter(|b|c.eval(b,s)).count() as i64,t.eval(s,scene.len())),
 Self::BoxesAnd(c,d,cmp,t)=>cmp.eval(scene.iter().filter(|b|c.eval(b,s)&&d.eval(b,s)).count() as i64,t.eval(s,scene.len())),
 Self::Pair(f,r,g,cmp,t)=>{let n=scene.iter().map(|b|b.iter().enumerate().filter(|(i,a)|f.eval(a,b,s)&&b.iter().enumerate().any(|(j,z)|i!=&j&&g.eval(z,b,s)&&r.eval(a,z))).count()).sum::<usize>();cmp.eval(n as i64,t.eval(s,scene.iter().map(Vec::len).sum()))}
}}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Template{key:String,programs:Vec<Program>,observations:usize,positives:usize,sentences:usize}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]struct Memory{templates:BTreeMap<String,Template>,training_sha:String,prior_digest:String,total_rows:usize,eligible_templates:usize,contradicted_templates:usize}
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}fn digest(m:&Memory)->String{sha(&serde_json::to_vec(m).unwrap())}
const CMPS:[Cmp;4]=[Cmp::Eq,Cmp::Ge,Cmp::Le,Cmp::Ne];
fn opts(n:usize)->Vec<Option<usize>>{std::iter::once(None).chain((0..n).map(Some)).collect()}
fn filters(s:&Slots,regional:bool)->Vec<Filter>{let mut out=vec![];let regions:Vec<_>=if regional{vec![Region::Any,Region::TopWall,Region::BottomWall,Region::LeftWall,Region::RightWall,Region::Wall,Region::Corner,Region::Topmost,Region::Bottommost,Region::Center]}else{vec![Region::Any]};for c in opts(s.colors.len()){for h in opts(s.shapes.len()){for z in opts(s.sizes.len()){for &region in &regions{out.push(Filter{color:c,shape:h,size:z,region});}}}}out}
fn thresholds(s:&Slots,boxes:bool)->Vec<Threshold>{let mut t=vec![Threshold::Const(0),Threshold::Const(1),Threshold::Const(2),Threshold::Const(3),Threshold::All];if !boxes{t.push(Threshold::Const(4));}t.extend((0..s.numbers.len()).map(Threshold::Num));t}
fn truth(r:&Row)->bool{r.label.eq_ignore_ascii_case("true")}
type Group=Vec<(Row,Slots)>;
fn fits(p:&Program,g:&Group)->bool{g.iter().all(|(r,s)|p.eval(&r.structured_rep,s)==truth(r))}

// Linguistic admissibility is a hard compositional constraint: a referential
// attribute cannot disappear from the program, and a count phrase must use
// its argument. It does NOT rank programs by evidence frequency.
fn admissible(p:&Program,key:&str,s:&Slots)->bool{
 let mut colors=BTreeSet::new();let mut shapes=BTreeSet::new();let mut sizes=BTreeSet::new();let mut ns=BTreeSet::new();let mut regional=false;
 fn used(f:&Filter,c:&mut BTreeSet<usize>,h:&mut BTreeSet<usize>,z:&mut BTreeSet<usize>,r:&mut bool){if let Some(i)=f.color{c.insert(i);}if let Some(i)=f.shape{h.insert(i);}if let Some(i)=f.size{z.insert(i);}*r|=f.region!=Region::Any;}
 fn num(t:Threshold,ns:&mut BTreeSet<usize>){if let Threshold::Num(i)=t{ns.insert(i);}}
 let scope=match p{
 Program::Global(c)=>{used(&c.filter,&mut colors,&mut shapes,&mut sizes,&mut regional);num(c.n,&mut ns);0},
 Program::Boxes(c,_,n)=>{used(&c.filter,&mut colors,&mut shapes,&mut sizes,&mut regional);num(c.n,&mut ns);num(*n,&mut ns);1},
 Program::BoxesAnd(c,d,_,n)=>{for q in [c,d]{used(&q.filter,&mut colors,&mut shapes,&mut sizes,&mut regional);num(q.n,&mut ns)}num(*n,&mut ns);1},
 Program::Pair(a,_,b,_,n)=>{for f in [a,b]{used(f,&mut colors,&mut shapes,&mut sizes,&mut regional)}num(*n,&mut ns);2}
 };
 if (0..s.colors.len()).any(|i|!colors.contains(&i))||(0..s.shapes.len()).any(|i|!shapes.contains(&i))||(0..s.sizes.len()).any(|i|!sizes.contains(&i)){return false}
 let explicit_scope=key.starts_with("@box")||["box with","box contain","box have","tower with","tower contain","tower have","tower which","box which","every box","every tower"].iter().any(|w|key.contains(w));
 let known_pair=key.split_whitespace().any(|w|matches!(w,"above"|"below"|"under"|"over"|"beside"|"between"))&&s.colors.len()+s.shapes.len()>=2;
 if known_pair&&scope!=2{return false}
 if explicit_scope&&!known_pair&&scope!=1{return false}
 if key.starts_with("@global")&&scope!=0{return false}
 let region_word=["top","bottom","wall","corner","center","edge"].iter().any(|w|key.contains(w));
 if region_word&&scope!=2&&!regional{return false}
 if !s.numbers.is_empty()&&!ns.contains(&0){return false}
 if explicit_scope&&s.numbers.len()>=2&&!ns.contains(&1){return false}
 true
}
fn learn_group(key:&str,g:&Group)->Option<Template>{
 let pos=g.iter().filter(|(r,_)|truth(r)).count();if g.len()<4||pos==0||pos==g.len(){return None}
 let s=&g[0].1;if s.colors.len()>2||s.shapes.len()>2||s.sizes.len()>2||s.numbers.len()>4{return None}
 let words:Vec<_>=key.split_whitespace().collect();let global_only=key.starts_with("@global");let box_only=key.starts_with("@box");
 let regional=words.iter().any(|x|["top","bottom","wall","side","corner","edge","touch","center","middle","under","above","below"].iter().any(|y|x.contains(y)));
 let pair=words.iter().any(|x|matches!(*x,"left"|"right"|"above"|"below"|"under"|"over"|"next"|"touching"|"touch"|"beside"|"side"|"between"|"same"));
 let fs=filters(s,regional);let ts=thresholds(s,false);let bs=thresholds(s,true);
 let mut programs=BTreeSet::new();
 // Keep every exact program; no score selects a semantic winner. Candidate
 // families are explicitly bounded and use only typed slots and observations.
 let mut conds=vec![];
 for f in &fs{for &cmp in &CMPS{for &n in &ts{let c=Condition{filter:f.clone(),cmp,n};let p=Program::Global(c.clone());if !box_only&&fits(&p,g){programs.insert(p);}conds.push(c);}}}
 // Reusing the program condition inside a box quantifier is compositional.
 if !global_only{for c in &conds{for &cmp in &CMPS{for &n in &bs{let p=Program::Boxes(c.clone(),cmp,n);if fits(&p,g){programs.insert(p);}}}}}
 // A bounded nested conjunction: a total quantity condition and an attribute
 // condition. Activated when the construction has two or more number slots
 // or a box/tower with an explicit regional attribute.
 if !global_only&&s.numbers.len()>=2&&(words.contains(&"tower")||words.contains(&"box")){
  let globals:Vec<_>=conds.iter().filter(|c|c.filter==Filter::all()&&matches!(c.n,Threshold::Num(_))&&matches!(c.cmp,Cmp::Eq|Cmp::Ge)).collect();
  // Pre-evaluate conditions as box-mask vectors to make large exact search cheap.
  let masks:Vec<Vec<u8>>=conds.iter().map(|c|g.iter().map(|(r,s)|r.structured_rep.iter().enumerate().fold(0u8,|a,(i,b)|a|((c.eval(b,s) as u8)<<i))).collect()).collect();
  for total in globals{let tm:Vec<u8>=g.iter().map(|(r,s)|r.structured_rep.iter().enumerate().fold(0u8,|a,(i,b)|a|((total.eval(b,s)as u8)<<i))).collect();
   for(c,cm)in conds.iter().zip(&masks){if c.filter==Filter::all(){continue}
    for &cmp in &[Cmp::Eq,Cmp::Ge,Cmp::Le]{for &n in &bs{
     if g.iter().enumerate().all(|(i,(r,s))|cmp.eval((tm[i]&cm[i]).count_ones() as i64,n.eval(s,r.structured_rep.len()))==truth(r)){
      programs.insert(Program::BoxesAnd(total.clone(),c.clone(),cmp,n));
     }
    }}
   }
  }
 }
 if pair&&s.colors.len()+s.shapes.len()>=1{
   let ps=filters(s,false);
   for f in &ps{for g2 in &ps{for rel in [Rel::Left,Rel::Right,Rel::Above,Rel::Below,Rel::UpperLeft,Rel::SameHeight,Rel::Touch,Rel::Near]{for &cmp in &CMPS{for &n in &ts{let p=Program::Pair(f.clone(),rel,g2.clone(),cmp,n);if fits(&p,g){programs.insert(p);}}}}}}
 }
 programs.retain(|p|admissible(p,key,s));
 if programs.is_empty(){return None}
 let sentences=g.iter().map(|(r,_)|r.sentence.to_lowercase()).collect::<BTreeSet<_>>().len();
 Some(Template{key:key.into(),programs:programs.into_iter().collect(),observations:g.len(),positives:pos,sentences})
}
fn readrows(path:&str)->Res<Vec<Row>>{let data=fs::read_to_string(path)?;Ok(data.lines().filter(|l|!l.trim().is_empty()).map(serde_json::from_str).collect::<Result<_,_>>()?)}
fn train(rows:Vec<Row>,training_sha:String,prior_digest:String)->Memory{
 let total_rows=rows.len();let mut groups=BTreeMap::<String,Group>::new();for row in rows{let p=parse(&row.sentence);if let Some(q)=abstract_parse(&p){groups.entry(q.key).or_default().push((row.clone(),q.slots));}groups.entry(p.key).or_default().push((row,p.slots));}
 let mut templates=BTreeMap::new();let mut eligible_templates=0;let mut contradicted_templates=0;
 for (i,(key,g))in groups.iter().enumerate(){if g.len()<4||g.iter().all(|(r,_)|truth(r))||g.iter().all(|(r,_)|!truth(r)){continue}eligible_templates+=1;if let Some(t)=learn_group(key,g){templates.insert(key.clone(),t);}else{contradicted_templates+=1;}if i%200==0{eprintln!("{i}/{} groups, {} learned",groups.len(),templates.len());}}
 Memory{templates,training_sha,prior_digest,total_rows,eligible_templates,contradicted_templates}
}
fn persist(m:&Memory,p:&Path)->Res<()>{
 fs::create_dir_all(p)?;let db=GrafeoDB::open(p.join("constructions.grafeo"))?;
 let root=db.create_node_with_props(&["ConstructionMemory"],[("digest",V::from(digest(m).as_str())),("meta",V::from(serde_json::to_string(&(&m.training_sha,&m.prior_digest,m.total_rows,m.eligible_templates,m.contradicted_templates))?.as_str()))])?;
 for(k,t)in &m.templates{let n=db.create_node_with_props(&["Construction"],[("pattern",V::from(k.as_str())),("meta",V::from(serde_json::to_string(&(t.observations,t.positives,t.sentences))?.as_str()))])?;db.create_edge(root,n,"KNOWS")?;
 // Canonical executable version space in graph; preserve alternatives rather
 // than compress them into a probability distribution.
 let d=db.create_node_with_props(&["ExecutableVersionSpace"],[("programs",V::from(serde_json::to_string(&t.programs)?.as_str()))])?;db.create_edge(n,d,"HAS_EXACT_PROGRAMS")?;}
 db.close()?;fs::write(p.join("digest.txt"),digest(m))?;Ok(())
}
fn cold(p:&Path)->Res<Memory>{
 let db=GrafeoDB::open(p.join("constructions.grafeo"))?;let s=db.session();let z=s.execute("MATCH (n:ConstructionMemory) RETURN n.digest,n.meta")?.into_rows();let d=z[0][0].as_str().ok_or("digest")?.to_owned();let (training_sha,prior_digest,total_rows,eligible_templates,contradicted_templates)=serde_json::from_str(z[0][1].as_str().ok_or("meta")?)?;let mut templates=BTreeMap::new();for r in s.execute("MATCH (c:Construction)-[:HAS_EXACT_PROGRAMS]->(p:ExecutableVersionSpace) RETURN c.pattern,c.meta,p.programs")?.into_rows(){let key=r[0].as_str().ok_or("key")?.to_owned();let (observations,positives,sentences)=serde_json::from_str(r[1].as_str().ok_or("meta")?)?;let programs=serde_json::from_str(r[2].as_str().ok_or("programs")?)?;templates.insert(key.clone(),Template{key,programs,observations,positives,sentences});}
 let m=Memory{templates,training_sha,prior_digest,total_rows,eligible_templates,contradicted_templates};drop(s);db.close()?;assert_eq!(d,digest(&m));assert_eq!(d,fs::read_to_string(p.join("digest.txt"))?);Ok(m)
}

fn predict(m:&Memory,row:&Row)->(Option<bool>,String,usize){
 let p=parse(&row.sentence);let q=abstract_parse(&p);
 let mut result=None;let mut found=false;let mut candidates=0;let mut abstract_used=false;
 for (r,abs) in std::iter::once((&p,false)).chain(q.as_ref().map(|q|(q,true))){
   if let Some(t)=m.templates.get(&r.key){
    found=true;abstract_used|=abs;candidates+=t.programs.len();
    for pr in &t.programs{let z=pr.eval(&row.structured_rep,&r.slots);if result.is_some_and(|x|x!=z){return(None,"inconsistent_meanings".into(),candidates)}result=Some(z)}
   }
 }
 if !found{return(None,"unlearned_construction".into(),0)}
 (result,if abstract_used{"entailed_including_abstract_construction"}else{"entailed_by_all_programs"}.into(),candidates)
}
fn evaluate(m:&Memory,rows:&[Row])->serde_json::Value{
 let(mut answered,mut correct)=(0,0);let mut reasons=BTreeMap::<String,usize>::new();let mut detail=vec![];
 for row in rows{let(p,reason,candidates)=predict(m,row);*reasons.entry(reason.clone()).or_default()+=1;if let Some(y)=p{answered+=1;correct+=usize::from(y==truth(row));}detail.push(json!({"id":row.identifier,"prediction":p,"gold":truth(row),"reason":reason,"candidates":candidates,"key":parse(&row.sentence).key}));}
 json!({"total":rows.len(),"answered":answered,"correct":correct,"coverage":answered as f64/rows.len() as f64,"selective_accuracy":if answered>0{correct as f64/answered as f64}else{0.0},"overall":correct as f64/rows.len() as f64,"reasons":reasons,"memory_digest":digest(m),"detail":detail})
}
fn arg(a:&[String],k:&str,d:&str)->String{a.windows(2).find(|x|x[0]==k).map(|x|x[1].clone()).unwrap_or(d.into())}
fn main()->Res<()>{let a:Vec<_>=std::env::args().skip(1).collect();let mode=arg(&a,"--mode","eval");let memory=arg(&a,"--memory","");let p=Path::new(&memory);let out=arg(&a,"--out","report.json");
 if mode=="learn"{let path=arg(&a,"--data","");let m=train(readrows(&path)?,sha(&fs::read(&path)?),fs::read_to_string(arg(&a,"--prior-digest",""))?);persist(&m,p)?;assert_eq!(m,cold(p)?);let total_programs=m.templates.values().map(|t|t.programs.len()).sum::<usize>();let supported_rows=m.templates.values().map(|t|t.observations).sum::<usize>();let multiple_variants=m.templates.values().filter(|t|t.sentences>1).count();fs::write(out,serde_json::to_vec_pretty(&json!({"digest":digest(&m),"total_rows":m.total_rows,"eligible_templates":m.eligible_templates,"contradicted_or_unsupported_templates":m.contradicted_templates,"learned_templates":m.templates.len(),"total_exact_programs":total_programs,"training_group_memberships_supported":supported_rows,"multiple_sentence_variants":multiple_variants,"abstract_templates":m.templates.keys().filter(|k|k.starts_with("@")).count(),"prior_digest":m.prior_digest}))?)?;
 }else if mode=="audit"{fs::write(out,serde_json::to_vec_pretty(&cold(p)?)?)?;}else{let m=cold(p)?;let rows=readrows(&arg(&a,"--data",""))?;fs::write(out,serde_json::to_vec_pretty(&evaluate(&m,&rows))?)?;}Ok(())}
#[cfg(test)]mod tests{use super::*;#[test]fn slots(){let a=parse("There are 2 blue circles.");let b=parse("There is one yellow square.");assert_eq!(a.key,b.key);assert_ne!(a.slots,b.slots);}}
