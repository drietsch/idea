//! Phase 44: executable graph queries over observed GQA scene graphs.
//! No neural weights, pretrained parser, gold programs, or test-fitted lexicon.
//! A finite grammar and relation hypothesis families are supplied. Accepted
//! relation operators and category edges are grounded in train-only evidence.
use grafeo::{GrafeoDB,Value as V};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Sha256,Digest};
use std::{collections::{BTreeMap,BTreeSet},fs,path::Path};
type Res<T>=Result<T,Box<dyn std::error::Error>>;
type SSet=BTreeSet<String>;
#[derive(Clone,Debug,Serialize,Deserialize)]pub(crate) struct Edge{pub(crate) object:String,pub(crate) name:String}
#[derive(Clone,Debug,Serialize,Deserialize)]pub(crate) struct Obj{pub(crate) name:String,pub(crate) h:i64,pub(crate) w:i64,pub(crate) x:i64,pub(crate) y:i64,pub(crate) attributes:Vec<String>,pub(crate) relations:Vec<Edge>}
#[derive(Clone,Debug,Serialize,Deserialize)]pub(crate) struct Scene{pub(crate) width:i64,pub(crate) height:i64,pub(crate) objects:BTreeMap<String,Obj>,#[serde(default)]pub(crate) location:Option<String>,#[serde(default)]pub(crate) weather:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Row{id:String,scene:String,question:String,gold:String}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Data{rows:Vec<Row>,scenes:BTreeMap<String,Scene>}
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn words(s:&str)->Vec<String>{let s=s.to_lowercase().replace("isn't","is not").replace("aren't","are not").replace("doesn't","does not").replace("don't","do not").replace("what's","what is").replace("that's","that is").replace("grey","gray");s.split(|c:char|!c.is_alphanumeric()).filter(|x|!x.is_empty()).map(str::to_owned).collect()}
fn norm(s:&str)->String{words(s).join(" ")}
fn singular(s:&str)->String{let mut t=words(s);if let Some(x)=t.last_mut(){let y=x.as_str();*x=match y{"men"=>"man".into(),"women"=>"woman".into(),"people"=>"person".into(),"children"=>"child".into(),"feet"=>"foot".into(),"teeth"=>"tooth".into(),"leaves"=>"leaf".into(),"knives"=>"knife".into(),"buses"=>"bus".into(),"glasses"|"pants"|"shorts"|"jeans"|"scissors"|"news"|"grass"|"glass"|"bus"|"dress"|"tennis"=>y.into(),_ if y.len()>4&&y.ends_with("ies")=>format!("{}y",&y[..y.len()-3]),_ if y.len()>4&&(y.ends_with("ches")||y.ends_with("shes")||y.ends_with("xes")||y.ends_with("sses"))=>y[..y.len()-2].into(),_ if y.len()>3&&y.ends_with('s')&&!y.ends_with("ss")&&!y.ends_with("us")&&!y.ends_with("is")=>y[..y.len()-1].into(),_=>y.into()}}t.join(" ")}
fn starts(w:&[String],p:&[&str])->bool{w.len()>=p.len()&&w.iter().zip(p).all(|(a,b)|a==b)}
fn ends(w:&[String],p:&[&str])->bool{w.len()>=p.len()&&starts(&w[w.len()-p.len()..],p)}
fn prefix(w:&[String],p:&str)->bool{let v=words(p);w.len()>=v.len()&&w[..v.len()]==v}
fn strip_det(mut w:&[String])->&[String]{while w.first().is_some_and(|x|matches!(x.as_str(),"the"|"a"|"an"|"any"|"some"|"that"|"this"|"those"|"these"|"all")){w=&w[1..]}w}
fn trim_tail(mut w:&[String])->&[String]{for p in [&["in","the","picture"][..],&["in","this","picture"],&["in","the","image"],&["in","this","image"],&["in","the","photo"],&["in","this","photo"],&["in","the","scene"],&["in","this","scene"],&["can","you","see"],&["do","you","see"],&["are","there"],&["is","there"]]{if ends(w,p){w=&w[..w.len()-p.len()];break}}w}
fn generic(s:&str)->bool{matches!(s,"object"|"thing"|"item"|"one"|"something"|"anything"|"what")}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]pub(crate) struct Traverse{pub(crate) edges:Vec<String>,pub(crate) reverse:bool}
fn trav(edges:&[&str],reverse:bool)->Traverse{let mut edges:Vec<_>=edges.iter().map(|x|norm(x)).collect();edges.sort();edges.dedup();Traverse{edges,reverse}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]pub(crate) enum Head{Name(String),Kind(String),Any}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]pub(crate) struct Np{head:Head,attrs:Vec<(String,bool)>,rels:Vec<(String,Traverse,Box<Np>,bool)>,side:Option<String>}
fn any()->Np{Np{head:Head::Any,attrs:vec![],rels:vec![],side:None}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]pub(crate) enum Pred{Attr(String,bool),Rel(String,Traverse,Np),Name(Head),Side(String)}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]pub(crate) enum Query{Exists(Np),Name(Np),Property(String,Np),Verify(Np,Pred),Side(Np),Choose(Np,Pred,Pred,String,String),Target(Np,String,Traverse,Head),Equal(String,Np,Np,bool),And(Box<Query>,Box<Query>),Or(Box<Query>,Box<Query>),Not(Box<Query>),Scene(String,String),SceneValue(String,Vec<String>)}
#[derive(Clone,Debug,Serialize,Deserialize)]pub(crate) struct Priors{pub(crate) digest:String,pub(crate) gap:bool,pub(crate) alias:BTreeMap<String,String>}
#[derive(Clone,Debug,Serialize,Deserialize)]pub(crate) struct Lex{pub(crate) names:SSet,pub(crate) attrs:SSet,pub(crate) rels:BTreeMap<String,Traverse>,pub(crate) kinds:BTreeMap<String,SSet>,pub(crate) prior:Priors}
fn prior(p:&Path)->Res<Priors>{let db=GrafeoDB::open(p.join("human.grafeo"))?;let s=db.session();let r=s.execute("MATCH (n:HumanGrammarMemory) RETURN n.digest,n.meta")?.into_rows();let d=r[0][0].as_str().unwrap().to_owned();assert_eq!(d,fs::read_to_string(p.join("digest.txt"))?);let meta:Value=serde_json::from_str(r[0][1].as_str().unwrap())?;let rule=&meta[1];let gap=rule["direction"]=="GapAware"&&rule["head"]=="Previous"&&rule["relative"]=="FollowingPredicate"&&rule["scope"]=="Restrict";
 let mut alias=BTreeMap::new();for row in s.execute("MATCH (n:LexicalBinding) RETURN n.word,n.record")?.into_rows(){let v:Value=serde_json::from_str(row[1].as_str().unwrap())?;if v["atom"]["attr"]=="Size"{alias.insert(row[0].as_str().unwrap().into(),v["atom"]["value"].as_str().unwrap().into());}}drop(s);db.close()?;Ok(Priors{digest:d,gap,alias})}
fn lex(ds:&Data,p:Priors)->Lex{let mut l=Lex{names:SSet::new(),attrs:SSet::new(),rels:BTreeMap::new(),kinds:BTreeMap::new(),prior:p};for s in ds.scenes.values(){for o in s.objects.values(){l.names.insert(singular(&o.name));l.attrs.extend(o.attributes.iter().map(|a|norm(a)));for r in &o.relations{let k=norm(&r.name);l.rels.insert(k.clone(),Traverse{edges:vec![k],reverse:false});}}}l}
const COLORS:&[&str]=&["white","black","green","blue","brown","red","gray","yellow","orange","pink","silver","gold","tan","purple","beige","light brown","dark brown","light blue","dark blue","light green","dark green","maroon","cream","navy"," turquoise","cyan","multicolored","colorful"];
const MATERIALS:&[&str]=&["wood","metal","glass","plastic","brick","concrete","leather","paper","ceramic","stone","stainless steel","rubber","cloth","fabric","cotton","wool","silk","iron","steel","cardboard","porcelain"];
const SIZES:&[&str]=&["large","small","little","big","tiny","huge","medium"];
const SHAPES:&[&str]=&["round","rectangular","square","oval","triangular","circular","curved","straight","flat","cylindrical"];
const KINDS:&[&str]=&["animal","bird","vehicle","furniture","device","food","fruit","vegetable","appliance","clothing","person","tool","plant","sport","utensil","container","building","piece of furniture","item of clothing","type of animal","type of vehicle","kind of food","kind of animal","kind of vehicle","kind of furniture","kind of bird","kind of device","kind of clothing","kind of plant"];
fn attr_type(t:&str)->Option<&'static[&'static str]>{match t{"color"=>Some(COLORS),"material"=>Some(MATERIALS),"size"=>Some(SIZES),"shape"=>Some(SHAPES),"length"=>Some(&["long","short"]),"height"=>Some(&["tall","short"]),"pattern"=>Some(&["striped","plaid","checkered","dotted","plain","floral","spotted"]),_=>None}}
fn kind_norm(s:&str)->String{let s=singular(s);for p in ["piece of ","item of ","type of ","kind of "]{if let Some(k)=s.strip_prefix(p){return k.into()}}s}
fn attr_phrase(w:&[String],l:&Lex,s:&Scene)->Option<String>{let k=w.join(" ");if l.attrs.contains(&k)||s.objects.values().any(|o|o.attributes.iter().any(|a|norm(a)==k)) {Some(k)}else if let Some(v)=l.prior.alias.get(&k){if s.objects.values().any(|o|o.attributes.iter().any(|a|norm(a)==*v)){Some(v.clone())}else{None}}else{None}}
fn known_name(k:&str,l:&Lex,s:&Scene)->bool{l.names.contains(k)||s.objects.values().any(|o|singular(&o.name)==k)}
fn head(k:&str,l:&Lex,s:&Scene)->Option<Head>{let k=singular(k);if generic(&k){Some(Head::Any)}else if l.kinds.contains_key(&kind_norm(&k)){Some(Head::Kind(kind_norm(&k)))}else if known_name(&k,l,s){Some(Head::Name(k))}else{None}}
fn attrs(w:&[String],l:&Lex,s:&Scene)->Option<Vec<(String,bool)>>{if w.is_empty(){return Some(vec![])}let mut i=0;let mut r=vec![];while i<w.len(){if w[i]=="and" {i+=1;continue}let neg=w[i]=="not";if neg{i+=1;}let mut hit=None;for j in (i+1..=w.len()).rev(){if let Some(a)=attr_phrase(&w[i..j],l,s){hit=Some((a,j));break}}let(a,j)=hit?;r.push((a,neg));i=j}if r.is_empty(){None}else{Some(r)}}
fn np_base(w:&[String],l:&Lex,s:&Scene)->Option<Np>{let w=strip_det(w);if w.is_empty(){return None}for i in 0..w.len(){if let Some(h)=head(&w[i..].join(" "),l,s){if let Some(a)=attrs(&w[..i],l,s){let mut q=any();q.head=h;q.attrs=a;return Some(q)}}}None}
fn rel_at(w:&[String],l:&Lex)->Option<(String,Traverse,usize)>{for n in (1..=w.len().min(7)).rev(){let p=w[..n].join(" ");if let Some(t)=l.rels.get(&p){return Some((p,t.clone(),n))}}None}
fn side(w:&[String])->Option<String>{for p in ["on the left","to the left","on the right","to the right","in the center","in the middle","on the left side","on the right side","on the left of the photo","on the right of the photo","to the left of the photo","to the right of the photo","on the left of the image","on the right of the image","in the middle of the photo","in the center of the image"]{if w.join(" ")==p{return Some(if p.contains("left"){"left"}else if p.contains("right"){"right"}else{"center"}.into())}}None}
fn np(w:&[String],l:&Lex,s:&Scene,depth:usize)->Option<Np>{if depth>7{return None}let w=strip_det(trim_tail(w));if w.is_empty(){return None}if let Some(a)=np_base(w,l,s){return Some(a)}
 for i in 1..w.len(){let Some(mut a)=np_base(&w[..i],l,s)else{continue};let mut t=&w[i..];let marker=t.first().is_some_and(|x|matches!(x.as_str(),"that"|"which"|"who"));if marker{if !l.prior.gap{return None}t=&t[1..]};if t.is_empty(){continue}
  if marker&&l.prior.gap{for j in 1..t.len(){let Some((p,mut tr,n))=rel_at(&t[j..],l)else{continue};if j+n!=t.len(){continue}let mut e=j;while e>0&&matches!(t[e-1].as_str(),"is"|"are"|"was"|"were"|"does"|"do"){e-=1}if let Some(b)=np(&t[..e],l,s,depth+1){tr.reverse=!tr.reverse;a.rels.push((p,tr,Box::new(b),true));return Some(a)}}}
  while t.first().is_some_and(|x|matches!(x.as_str(),"is"|"are"|"was"|"were"|"looks"|"look"|"located")){t=&t[1..]}
  if let Some(v)=side(t){a.side=Some(v);return Some(a)}
  if let Some(aset)=attrs(t,l,s){if !aset.is_empty(){a.attrs.extend(aset);return Some(a)}}
  if let Some((p,tr,n))=rel_at(t,l){if let Some(b)=np(&t[n..],l,s,depth+1){a.rels.push((p,tr,Box::new(b),marker));return Some(a)}}
 }None}
fn pred(w:&[String],l:&Lex,s:&Scene)->Option<Pred>{let mut w=w;while w.first().is_some_and(|x|matches!(x.as_str(),"is"|"are"|"looks"|"look"|"located"|"made")){w=&w[1..]}if w.is_empty(){return None}if let Some(v)=side(w){return Some(Pred::Side(v))}let mut ww=w;let neg=ww[0]=="not";if neg{ww=&ww[1..]}if let Some(a)=attr_phrase(ww,l,s){return Some(Pred::Attr(a,neg))}if neg{return None}if let Some((p,t,n))=rel_at(w,l){return Some(Pred::Rel(p,t,np(&w[n..],l,s,0)?))}if let Some(a)=np_base(w,l,s){if a.attrs.is_empty(){return Some(Pred::Name(a.head))}}None}
fn category(w:&[String])->Option<(String,usize)>{for n in (1..=w.len().min(5)).rev(){let raw=w[..n].join(" ");let k=kind_norm(&raw);if KINDS.contains(&raw.as_str())||KINDS.contains(&k.as_str()){return Some((k,n))}}None}
fn skip_cop(mut w:&[String])->&[String]{while w.first().is_some_and(|x|matches!(x.as_str(),"is"|"are"|"was"|"were"|"located"|"can"|"you"|"see")){w=&w[1..]}w}
fn apply_pred(mut a:Np,p:Pred)->Option<Np>{match p{Pred::Attr(v,n)=>a.attrs.push((v,n)),Pred::Rel(p,t,b)=>a.rels.push((p,t,Box::new(b),false)),Pred::Side(s)=>a.side=Some(s),Pred::Name(h)=>{if a.head==Head::Any{a.head=h}else{return None}}}Some(a)}
fn compile(q:&str,l:&Lex,s:&Scene)->Vec<Query>{let v=words(q);let w=trim_tail(&v);if w.is_empty(){return vec![]}let mut out=vec![];let np0=|t:&[String]|np(t,l,s,0);
 // Image-location inquiries. Midline is determined solely by observed boxes.
 for p in ["on which side of the image is","on which side of the photo is","on which side of the picture is","on which side of the image are","on which side of the photo are","on which side is","which side of the image is","which side of the photo is","which side is","which side are","in which part of the image is"]{if prefix(w,p){if let Some(a)=np0(&w[words(p).len()..]){out.push(Query::Side(a))}return out}}
 // Property questions with a supplied finite attribute-type vocabulary.
 if matches!(w[0].as_str(),"what"|"which"){
  for j in [1,3]{if j>=w.len()||attr_type(&w[j]).is_none(){continue}if j==3&&!starts(w,&["what","is","the"])&&!starts(w,&["which","is","the"]){continue}
   let mut t=&w[j+1..];if t.first().is_some_and(|x|matches!(x.as_str(),"of"|"do"|"does")){t=&t[1..]}t=skip_cop(t);if t.last().is_some_and(|x|x=="have"){t=&t[..t.len()-1]}
   if let Some(a)=np0(t){out.push(Query::Property(w[j].clone(),a));return out}
   let choices=attr_type(&w[j]).unwrap();for k in 2..t.len(){if t[k]!="or"{continue}for i in 1..k{let x=t[i..k].join(" ");let y=t[k+1..].join(" ");if !choices.contains(&x.as_str())||!choices.contains(&y.as_str())||x==y{continue}if let Some(a)=np0(&t[..i]){out.push(Query::Choose(a,Pred::Attr(x.clone(),false),Pred::Attr(y.clone(),false),x,y));return out}}}}
 }
 // Existential statements and explicit both/either. NP semantics are closed-world
 // only for this benchmark's annotated scene, not an open-world ontology.
 let mut ex=None;for p in ["are there","is there","do you see","can you see","do you notice"]{if prefix(w,p){ex=Some(&w[words(p).len()..]);break}}
 if let Some(mut t)=ex{let neg=t.first().is_some_and(|x|x=="no");if neg{t=&t[1..]}if t.first().is_some_and(|x|x=="both"||x=="either"){let and=t[0]=="both";for j in 2..t.len(){if t[j]==if and{"and"}else{"or"}{if let(Some(a),Some(b))=(np0(&t[1..j]),np0(&t[j+1..])){let left=Box::new(Query::Exists(a.clone()));let right=Box::new(Query::Exists(b.clone()));out.push(if and{Query::And(left,right)}else{Query::Or(left,right)});
   // Shared modifier scope can be genuinely ambiguous ("small train or truck").
   // Keep both licensed readings. Do not select one using answer labels.
   if !a.attrs.is_empty()&&b.attrs.is_empty()&&a.rels.is_empty()&&b.rels.is_empty()&&strip_det(&t[j+1..]).len()==t[j+1..].len(){let mut b2=b;b2.attrs=a.attrs.clone();let x=Box::new(Query::Exists(a));let y=Box::new(Query::Exists(b2));out.push(if and{Query::And(x,y)}else{Query::Or(x,y)})}return out}}}return out}
  if let Some(a)=np0(t){let x=Query::Exists(a);out.push(if neg{Query::Not(Box::new(x))}else{x})}return out}
 // Same/different typed property equality.
 if matches!(w[0].as_str(),"are"|"is"|"do"|"does"){
  for j in 2..w.len(){if w[j]!="and"{continue}for k in j+2..w.len(){let mut t=&w[k..];while t.first().is_some_and(|x|matches!(x.as_str(),"the"|"of"|"have"|"has")){t=&t[1..]}if t.len()<2||!matches!(t[0].as_str(),"same"|"different"){continue}if attr_type(&t[1]).is_none()||t.len()!=2{continue}if let(Some(a),Some(b))=(np0(&w[1..j]),np0(&w[j+1..k])){out.push(Query::Equal(t[1].clone(),a,b,t[0]=="different"));return out}}}
 }
 // Explicit property-of wording and shared predicate coordination.
 if matches!(w[0].as_str(),"is"|"are")&&starts(&w[1..],&["the"])&&w.get(2).is_some_and(|a|attr_type(a).is_some())&&w.get(3).is_some_and(|a|a=="of"){
  let at=&w[2];let t=&w[4..];for j in 1..t.len(){let Some(a)=np0(&t[..j])else{continue};let mut r=&t[j..];if r.first().is_some_and(|x|x=="the"){r=&r[1..]}
   if r.len()>=3&&matches!(r[0].as_str(),"same"|"different")&&matches!(r[1].as_str(),"as"|"than"|"from"){if let Some(b)=np0(&r[2..]){out.push(Query::Equal(at.clone(),a,b,r[0]=="different"));return out}}
   let value=r.join(" ");if attr_type(at).unwrap().contains(&value.as_str()){out.push(Query::Verify(a,Pred::Attr(value,false)));return out}
  }return out
 }
 if matches!(w[0].as_str(),"are"|"do")&&w.get(1).is_some_and(|x|x=="both"){for j in 3..w.len(){if w[j]!="and"{continue}let Some(a)=np0(&w[2..j])else{continue};for k in j+2..w.len(){if let(Some(b),Some(p))=(np0(&w[j+1..k]),pred(&w[k..],l,s)){out.push(Query::And(Box::new(Query::Verify(a.clone(),p.clone())),Box::new(Query::Verify(b,p))));}}}out.sort();out.dedup();return out}
 // Definite nominal category descriptions ask for the grounded name, not
 // a tautological echo of the literal object's name.
 if starts(w,&["what","is"])||starts(w,&["what","are"]){
  let mut t=&w[2..];let named=starts(t,&["the","name","of"]);if named{t=&t[3..]}let called=t.last().is_some_and(|x|x=="called");if called{t=&t[..t.len()-1]}
  if let Some(a)=np0(t){if named||called||matches!(a.head,Head::Kind(_)){out.push(Query::Name(a));return out}}
 }
 // What/who category name questions and gap-free relation targets.
 if matches!(w[0].as_str(),"what"|"which"|"who"){
  let mut t=&w[1..];let who=w[0]=="who";let mut cat=None;
  if let Some((k,n))=category(t){cat=Some(k);t=&t[n..]}else if !who&&t.len()>2&&matches!(t[0].as_str(),"kind"|"type")&&t[1]=="of"{return out}
  if who{cat=Some("person".into())}
  let h=cat.as_ref().map(|x|Head::Kind(x.clone())).unwrap_or(Head::Any);
  if cat.is_some()&&!l.kinds.contains_key(cat.as_ref().unwrap()){return out}
  let tt=skip_cop(t);if tt.is_empty(){return out}
  if let Some(p)=pred(tt,l,s){let mut a=any();a.head=h.clone();if let Some(a)=apply_pred(a,p){out.push(Query::Name(a));return out}}
  // What is the man holding? What does the man hold? Raw active relation
  // with object gap; never read GQA program/annotation IDs.
  let tt=if matches!(tt[0].as_str(),"does"|"do"){&tt[1..]}else{tt};
  for j in 1..tt.len(){let Some(a)=np0(&tt[..j])else{continue};let rest=skip_cop(&tt[j..]);if let Some((p,tr,n))=rel_at(rest,l){if n==rest.len(){out.push(Query::Target(a,p,tr,h.clone()));return out}}}
  return out
 }
 // Copular/auxiliary verification. Enumerate legal constituent splits;
 // if alternatives disagree, execution abstains rather than ranking.
 if matches!(w[0].as_str(),"is"|"are"|"does"|"do"){
  for j in 2..w.len(){let Some(a)=np0(&w[1..j])else{continue};let b=&w[j..];
   if let Some(p)=pred(b,l,s){out.push(Query::Verify(a.clone(),p))}
   for k in 1..b.len(){if b[k]!="or"&&b[k]!="and"{continue}if let (Some(p),Some(r))=(pred(&b[..k],l,s),pred(&b[k+1..],l,s)){if b[k]=="and"{out.push(Query::And(Box::new(Query::Verify(a.clone(),p)),Box::new(Query::Verify(a.clone(),r))))}else if let(Pred::Attr(x,false),Pred::Attr(y,false))=(&p,&r){out.push(Query::Choose(a.clone(),p.clone(),r.clone(),x.clone(),y.clone()))}else if let(Pred::Side(x),Pred::Side(y))=(&p,&r){out.push(Query::Choose(a.clone(),p.clone(),r.clone(),x.clone(),y.clone()))}}}
  }
 }
 if w[0]=="is"&&w.get(1).is_some_and(|x|x=="it"){let t=strip_det(&w[2..]);for k in ["indoors","outdoors","indoor","outdoor"]{if t.first().is_some_and(|x|x==k){if t.len()>=3&&t[1]=="or"&&matches!(t[2].as_str(),"indoors"|"outdoors"|"indoor"|"outdoor"){out.push(Query::SceneValue("location".into(),vec![k.into(),t[2].clone()]));return out}out.push(Query::Scene("location".into(),k.trim_end_matches('s').into()));return out}}}
 out.sort();out.dedup();out
}
fn has_head(o:&Obj,h:&Head,l:&Lex)->bool{let n=singular(&o.name);match h{Head::Any=>true,Head::Name(x)=>n==*x,Head::Kind(x)=>l.kinds.get(x).is_some_and(|v|v.contains(&n))||n==*x}}
fn has_attr(o:&Obj,v:&str)->bool{o.attributes.iter().any(|a|norm(a)==v)}
fn object_side(o:&Obj,s:&Scene)->&'static str{let x=(o.x*2+o.w) as f64/(s.width*2) as f64;if x<0.45{"left"}else if x>0.55{"right"}else{"center"}}
fn link(s:&Scene,x:&str,y:&str,t:&Traverse)->bool{let(x,y)=if t.reverse{(y,x)}else{(x,y)};s.objects.get(x).is_some_and(|o|o.relations.iter().any(|e|e.object==y&&t.edges.contains(&norm(&e.name))))}
fn select(a:&Np,s:&Scene,l:&Lex)->Option<SSet>{let refs:Option<Vec<_>>=a.rels.iter().map(|(_,_,b,_)|select(b,s,l)).collect();let refs=refs?;let mut r=SSet::new();for (i,o) in &s.objects{if !has_head(o,&a.head,l)||a.attrs.iter().any(|(v,n)|has_attr(o,v)==*n)||a.side.as_ref().is_some_and(|p|object_side(o,s)!=p){continue}let mut good=true;for((_,t,_,_),r)in a.rels.iter().zip(&refs){if !r.iter().any(|j|link(s,i,j,t)){good=false;break}}if good{r.insert(i.clone());}}Some(r)}
fn single(values:impl IntoIterator<Item=String>)->Option<String>{let v:SSet=values.into_iter().collect();if v.len()==1{v.into_iter().next()}else{None}}
fn prop(o:&Obj,t:&str)->Option<String>{let valid=attr_type(t)?;single(o.attributes.iter().map(|a|norm(a)).filter(|a|valid.contains(&a.as_str())))}
fn eval_pred(i:&str,p:&Pred,s:&Scene,l:&Lex)->Option<bool>{let o=s.objects.get(i)?;Some(match p{Pred::Attr(a,n)=>has_attr(o,a)^n,Pred::Name(h)=>has_head(o,h,l),Pred::Side(v)=>object_side(o,s)==v,Pred::Rel(_,t,b)=>{let r=select(b,s,l)?;if r.is_empty(){return None}r.iter().any(|j|link(s,i,j,t))}})}
fn consensus(a:&Np,s:&Scene,l:&Lex,f:impl Fn(&str,&Obj)->Option<String>)->Option<String>{let r=select(a,s,l)?;let mut v=vec![];for i in &r{v.push(f(i,&s.objects[i])?)}single(v)}
fn yes(x:bool)->String{if x{"yes"}else{"no"}.into()}
fn boolval(x:Option<String>)->Option<bool>{match x.as_deref(){Some("yes")=>Some(true),Some("no")=>Some(false),_=>None}}
fn eval(q:&Query,s:&Scene,l:&Lex)->Option<String>{match q{
 Query::Exists(a)=>Some(yes(!select(a,s,l)?.is_empty())),Query::Name(a)=>consensus(a,s,l,|_,o|Some(norm(&o.name))),
 Query::Property(t,a)=>consensus(a,s,l,|_,o|prop(o,t)),Query::Side(a)=>consensus(a,s,l,|_,o|{let v=object_side(o,s);if v=="center"{None}else{Some(v.into())}}),
 Query::Verify(a,p)=>consensus(a,s,l,|i,_|eval_pred(i,p,s,l).map(yes)),
 Query::Choose(a,p,r,x,y)=>consensus(a,s,l,|i,_|match(eval_pred(i,p,s,l),eval_pred(i,r,s,l)){(Some(true),Some(false))=>Some(x.clone()),(Some(false),Some(true))=>Some(y.clone()),_=>None}),
 Query::Target(a,_,t,h)=>consensus(a,s,l,|i,_|single(s.objects.iter().filter(|(j,o)|has_head(o,h,l)&&link(s,i,j,t)).map(|(_,o)|norm(&o.name)))),
 Query::Equal(t,a,b,d)=>{let x=consensus(a,s,l,|_,o|prop(o,t))?;let y=consensus(b,s,l,|_,o|prop(o,t))?;Some(yes((x==y)^d))},
 Query::And(a,b)=>match(boolval(eval(a,s,l)),boolval(eval(b,s,l))){(Some(false),_)|(_,Some(false))=>Some(yes(false)),(Some(true),Some(true))=>Some(yes(true)),_=>None},
 Query::Or(a,b)=>match(boolval(eval(a,s,l)),boolval(eval(b,s,l))){(Some(true),_)|(_,Some(true))=>Some(yes(true)),(Some(false),Some(false))=>Some(yes(false)),_=>None},
 Query::Not(a)=>Some(yes(!boolval(eval(a,s,l))?)),
 Query::Scene(k,v)=>Some(yes(norm(if k=="location"{s.location.as_deref()?}else{s.weather.as_deref()?}).trim_end_matches('s')==v)),
 Query::SceneValue(k,opts)=>{let x=norm(if k=="location"{s.location.as_deref()?}else{s.weather.as_deref()?});single(opts.iter().filter(|z|z.trim_end_matches('s')==x.trim_end_matches('s')).cloned())},
}}
pub(crate) fn predict(q:&str,s:&Scene,l:&Lex)->(Option<String>,Vec<Query>){let mut p=compile(q,l,s);p.sort();p.dedup();let ans:Option<Vec<_>>=p.iter().map(|x|eval(x,s,l)).collect();(ans.and_then(single),p)}
// Candidate families are supplied, not inferred from a neural similarity
// measure. Each hypothesis is a discrete executable edge expression.
fn candidates(l:&Lex)->BTreeMap<String,Vec<Traverse>>{
 let families:&[(&[&str],&[&str])]=&[
  (&["left of","to the left of","on the left of"],&["to the left of"]),
  (&["right of","to the right of","on the right of"],&["to the right of"]),
  (&["in front of"],&["in front of","behind"]),(&["behind","in back of"],&["behind","in front of"]),
  (&["on","on top of","atop"],&["on","on top of"]),(&["above","over"],&["above","on top of","below"]),
  (&["below","under","underneath","beneath"],&["below","under","underneath","above"]),
  (&["in","inside","within"],&["in","inside"]),(&["near","next to","beside","by","close to"],&["near","next to","beside","by","close to"]),
  (&["wearing","wears","wear","dressed in"],&["wearing"]),(&["holding","holds","hold","carrying","carries","carry"],&["holding","carrying"]),
  (&["sitting on","sits on","sit on"],&["sitting on","on"]),(&["standing on","stands on","stand on"],&["standing on","on"]),
  (&["riding","rides","ride","riding on"],&["riding","riding on"]),(&["covered by","covered with"],&["covered by","covered in","covering"]),
 ];
 let mut r=BTreeMap::new();for(ph,edges)in families{let edges:Vec<_>=edges.iter().filter(|x|l.rels.contains_key(**x)).copied().collect();if edges.is_empty(){continue}for p in *ph{let mut v=BTreeSet::new();for e in &edges{v.insert(trav(&[*e],false));v.insert(trav(&[*e],true));}if edges.len()>1{v.insert(trav(&edges,false));v.insert(trav(&edges,true));}r.insert(p.to_string(),v.into_iter().collect());}}
 r
}
#[derive(Clone,Debug,Serialize,Deserialize)]pub(crate) struct Evidence{pub(crate) phrase:String,pub(crate) scene:String,pub(crate) id:String,pub(crate) gold:String,pub(crate) question:String,pub(crate) outcomes:Vec<Option<String>>,pub(crate) programs:Vec<Vec<Query>>}
#[derive(Clone,Debug,Serialize,Deserialize)]pub(crate) struct Binding{pub(crate) operator:Traverse,pub(crate) support:usize,pub(crate) contradiction:usize,pub(crate) runner_up:usize,pub(crate) evidence:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]pub(crate) struct TypeEvidence{pub(crate) kind:String,pub(crate) name:String,pub(crate) scene:String,pub(crate) id:String}
#[derive(Clone,Debug,Serialize,Deserialize)]pub(crate) struct Memory{pub(crate) lex:Lex,pub(crate) base:Lex,pub(crate) candidate:BTreeMap<String,Vec<Traverse>>,pub(crate) bindings:BTreeMap<String,Binding>,pub(crate) evidence:Vec<Evidence>,pub(crate) type_evidence:Vec<TypeEvidence>,pub(crate) train_sha:String}
fn learn(ds:&Data,p:Priors,train_sha:String)->Memory{let mut base=lex(ds,p);let mut type_ev=vec![];let mut support:BTreeMap<(String,String),SSet>=BTreeMap::new();
 // Type candidates use only raw question kind heads plus a matching
 // observed object and answer. These are proposed lexical graph edges,
 // not proofs of universal taxonomy. Require distinct scenes.
 for r in &ds.rows{let w=words(&r.question);if !matches!(w.first().map(String::as_str),Some("what"|"which"|"who")){continue}let cat=if w[0]=="who"{Some(("person".into(),1))}else{category(&w[1..])};let Some((k,_))=cat else{continue};let name=singular(&r.gold);if generic(&name)||matches!(name.as_str(),"yes"|"no")||attr_type(&name).is_some()||name==k{continue}let s=&ds.scenes[&r.scene];if !s.objects.values().any(|o|singular(&o.name)==name){continue}if support.entry((k.clone(),name.clone())).or_default().insert(r.scene.clone()){type_ev.push(TypeEvidence{kind:k,name,scene:r.scene.clone(),id:r.id.clone()})}}
 for((k,n),ss)in support{if ss.len()>=2{base.kinds.entry(k).or_default().insert(n);}}
 // Category names are not supplied memberships; baseline receives this same
 // train-only taxonomy so the controlled comparison isolates traversal learning.
 let candidate=candidates(&base);let mut evidence=vec![];let mut bindings=BTreeMap::new();let tokens:Vec<_>=ds.rows.iter().map(|r|words(&r.question)).collect();
 for (phrase,ops) in &candidate{let p=words(phrase);let mut seen=SSet::new();let variants:Vec<_>=ops.iter().map(|op|{let mut l=base.clone();l.rels.insert(phrase.clone(),op.clone());l}).collect();for (r,w) in ds.rows.iter().zip(&tokens){if !w.windows(p.len()).any(|x|x==p){continue}if seen.contains(&r.scene){continue}
  let s=&ds.scenes[&r.scene];let mut outcomes=vec![];let mut programs=vec![];for l in &variants{let(a,q)=predict(&r.question,s,l);outcomes.push(a);programs.push(q);}
  let observed:SSet=outcomes.iter().filter_map(Clone::clone).collect();if observed.len()<2||!observed.contains(&norm(&r.gold)){continue}
  seen.insert(r.scene.clone());evidence.push(Evidence{phrase:phrase.clone(),scene:r.scene.clone(),id:r.id.clone(),gold:norm(&r.gold),question:r.question.clone(),outcomes,programs});}
  let ee:Vec<_>=evidence.iter().filter(|x|x.phrase==*phrase).collect();let mut scores=vec![];for i in 0..ops.len(){let(mut s,mut c)=(0,0);for e in &ee{if let Some(a)=&e.outcomes[i]{if a==&e.gold{s+=1}else{c+=1}}}scores.push((s,c,i))}scores.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));let(s,c,i)=scores[0];let runner=scores.get(1).map(|x|x.0).unwrap_or(0);
  if s>=5&&s*5>=(s+c)*4&&s>=runner+3{bindings.insert(phrase.clone(),Binding{operator:ops[i].clone(),support:s,contradiction:c,runner_up:runner,evidence:ee.len()});}eprintln!("candidate {phrase}: {} discriminators, accepted={}",ee.len(),bindings.contains_key(phrase));
 }
 let mut l=base.clone();for(k,v)in &bindings{l.rels.insert(k.clone(),v.operator.clone());}Memory{lex:l,base,candidate,bindings,evidence,type_evidence:type_ev,train_sha}
}
pub(crate) fn digest(m:&Memory)->String{sha(&serde_json::to_vec(m).unwrap())}
fn persist(m:&Memory,p:&Path)->Res<()>{fs::create_dir_all(p)?;let db=GrafeoDB::open(p.join("real.grafeo"))?;let root=db.create_node_with_props(&["GraphLanguage"],[("digest",V::from(digest(m).as_str())),("meta",V::from(serde_json::to_string(&(&m.lex,&m.base,&m.candidate,&m.train_sha))?.as_str()))])?;
 let mut nodes=BTreeMap::new();for(k,v)in &m.bindings{let n=db.create_node_with_props(&["LearnedTraversal"],[("phrase",V::from(k.as_str())),("binding",V::from(serde_json::to_string(v)?.as_str()))])?;db.create_edge(root,n,"ACQUIRED_OPERATOR")?;nodes.insert(k,n);}
 for(i,e)in m.evidence.iter().enumerate(){let n=db.create_node_with_props(&["GraphQuestionEvidence"],[("idx",V::from(i as i64)),("record",V::from(serde_json::to_string(e)?.as_str()))])?;db.create_edge(root,n,"OBSERVATION")?;if let Some(&v)=nodes.get(&e.phrase){db.create_edge(v,n,"TESTED_BY")?;}}
 let mut kinds=BTreeMap::new();let mut names=BTreeMap::new();for(k,ns)in &m.lex.kinds{let kn=db.create_node_with_props(&["LearnedKind"],[("name",V::from(k.as_str()))])?;db.create_edge(root,kn,"ACQUIRED_KIND")?;kinds.insert(k,kn);for n in ns{let nn=if let Some(&v)=names.get(n){v}else{let v=db.create_node_with_props(&["ObservedName"],[("name",V::from(n.as_str()))])?;names.insert(n,v);v};db.create_edge(nn,kn,"IS_KIND_OF_CANDIDATE")?;}}
 for(i,e)in m.type_evidence.iter().enumerate(){let n=db.create_node_with_props(&["KindEvidence"],[("idx",V::from(i as i64)),("record",V::from(serde_json::to_string(e)?.as_str()))])?;db.create_edge(root,n,"TYPE_OBSERVATION")?;if let Some(&v)=kinds.get(&e.kind){db.create_edge(v,n,"PROPOSED_BY")?;}}
 db.close()?;fs::write(p.join("digest.txt"),digest(m))?;Ok(())}
pub(crate) fn cold(p:&Path)->Res<Memory>{let db=GrafeoDB::open(p.join("real.grafeo"))?;let s=db.session();let r=s.execute("MATCH (n:GraphLanguage) RETURN n.digest,n.meta")?.into_rows();let d=r[0][0].as_str().unwrap().to_owned();let (lex,base,candidate,train_sha)=serde_json::from_str(r[0][1].as_str().unwrap())?;let mut bindings=BTreeMap::new();let mut ev=BTreeMap::new();let mut te=BTreeMap::new();
 for r in s.execute("MATCH (n:LearnedTraversal) RETURN n.phrase,n.binding")?.into_rows(){bindings.insert(r[0].as_str().unwrap().into(),serde_json::from_str(r[1].as_str().unwrap())?);}
 for r in s.execute("MATCH (n:GraphQuestionEvidence) RETURN n.idx,n.record")?.into_rows(){ev.insert(r[0].as_int64().unwrap(),serde_json::from_str(r[1].as_str().unwrap())?);}
 for r in s.execute("MATCH (n:KindEvidence) RETURN n.idx,n.record")?.into_rows(){te.insert(r[0].as_int64().unwrap(),serde_json::from_str(r[1].as_str().unwrap())?);}
 let m=Memory{lex,base,candidate,bindings,evidence:ev.into_values().collect(),type_evidence:te.into_values().collect(),train_sha};let rr=s.execute("MATCH (n:ObservedName)-[:IS_KIND_OF_CANDIDATE]->(k:LearnedKind) RETURN n.name,k.name")?.into_rows();let mut kinds:BTreeMap<String,SSet>=BTreeMap::new();for r in rr{kinds.entry(r[1].as_str().unwrap().into()).or_default().insert(r[0].as_str().unwrap().into());}assert_eq!(kinds,m.lex.kinds);drop(s);db.close()?;assert_eq!(d,digest(&m));assert_eq!(d,fs::read_to_string(p.join("digest.txt"))?);Ok(m)}
fn usage_np(a:&Np,m:&Memory)->(usize,usize){let mut r=(0,0);for(p,t,b,g)in &a.rels{if m.bindings.get(p).is_some_and(|x|x.operator.edges==t.edges&&(x.operator.reverse==t.reverse||*g)){r.0+=1}if *g{r.1+=1}let(x,y)=usage_np(b,m);r.0+=x;r.1+=y;}r}
fn usage_pred(p:&Pred,m:&Memory)->(usize,usize){if let Pred::Rel(k,t,b)=p{let(mut x,y)=usage_np(b,m);if m.bindings.get(k).is_some_and(|a|a.operator==*t){x+=1}(x,y)}else{(0,0)}}
fn usage(q:&Query,m:&Memory)->(usize,usize){let mut r=(0,0);let mut add=|p:(usize,usize)|{r.0+=p.0;r.1+=p.1};match q{Query::Exists(a)|Query::Name(a)|Query::Side(a)|Query::Property(_,a)=>add(usage_np(a,m)),Query::Verify(a,p)=>{add(usage_np(a,m));add(usage_pred(p,m))},Query::Choose(a,p,b,..)=>{add(usage_np(a,m));add(usage_pred(p,m));add(usage_pred(b,m));},Query::Target(a,k,t,_)=>{add(usage_np(a,m));if m.bindings.get(k).is_some_and(|x|x.operator==*t){add((1,0));}},Query::Equal(_,a,b,_)=>{add(usage_np(a,m));add(usage_np(b,m));},Query::And(a,b)|Query::Or(a,b)=>{add(usage(a,m));add(usage(b,m));},Query::Not(a)=>add(usage(a,m)),Query::Scene(..)|Query::SceneValue(..)=>()};r}
fn evaluate(m:&Memory,d:&Data)->Value{let mut result=BTreeMap::new();let mut details=vec![];let mut no_types=m.lex.clone();no_types.kinds.clear();let mut no_learning=m.base.clone();no_learning.kinds.clear();for(name,l)in [("learned",&m.lex),("literal_traversal",&m.base),("no_kind_learning",&no_types),("no_learning",&no_learning)]{let(mut correct,mut answered,mut parsed)=(0,0,0);let(mut learned_calls,mut gap_calls)=(0,0);for r in &d.rows{let(a,p)=predict(&r.question,&d.scenes[&r.scene],l);if a.is_some(){answered+=1}if a.as_ref()==Some(&norm(&r.gold)){correct+=1}if !p.is_empty(){parsed+=1}if name=="learned"{for q in &p{let (x,y)=usage(q,m);learned_calls+=x;gap_calls+=y;}details.push(json!({"id":r.id,"scene":r.scene,"gold":r.gold,"question":r.question,"prediction":a,"programs":p}));}}
 result.insert(name,json!({"total":d.rows.len(),"correct":correct,"answered":answered,"parsed":parsed,"learned_calls":learned_calls,"gap_candidates":gap_calls}));}json!({"metrics":result,"details":details,"digest":digest(m),"bindings":m.bindings,"types":m.lex.kinds})}
fn arg(a:&[String],k:&str,d:&str)->String{a.windows(2).find(|x|x[0]==k).map(|x|x[1].clone()).unwrap_or(d.into())}
fn main()->Res<()>{let a:Vec<_>=std::env::args().skip(1).collect();let mode=arg(&a,"--mode","eval");let memory=arg(&a,"--memory","");let p=Path::new(&memory);let out=arg(&a,"--out","report.json");if mode=="learn"{let raw=fs::read(arg(&a,"--data",""))?;let ds:Data=serde_json::from_slice(&raw)?;let m=learn(&ds,prior(Path::new(&arg(&a,"--prior","")))?,sha(&raw));persist(&m,p)?;assert_eq!(digest(&m),digest(&cold(p)?));fs::write(out,serde_json::to_vec_pretty(&json!({"digest":digest(&m),"bindings":m.bindings,"evidence":m.evidence.len(),"kind_edges":m.lex.kinds.values().map(|x|x.len()).sum::<usize>(),"kind_evidence":m.type_evidence.len(),"prior":m.lex.prior}))?)?}else if mode=="audit"{fs::write(out,serde_json::to_vec_pretty(&cold(p)?)?)?}else{let m=cold(p)?;let ds:Data=serde_json::from_slice(&fs::read(arg(&a,"--data",""))?)?;fs::write(out,serde_json::to_vec_pretty(&evaluate(&m,&ds))?)?}Ok(())}
#[cfg(test)]mod tests{use super::*;#[test]fn plurals(){assert_eq!(singular("traffic lights"),"traffic light");assert_eq!(singular("women"),"woman");assert_eq!(singular("glass"),"glass");}#[test]fn two_edges(){let p=trav(&["wearing","holding"],false);assert_eq!(p.edges,vec!["holding","wearing"]);assert!(!p.reverse);}#[test]fn type_and_scene(){assert_eq!(kind_norm("piece of furniture"),"furniture");assert!(attr_type("color").unwrap().contains(&"blue"));}
#[test]fn incomplete_truth_and_directed_edge(){
 let s:Scene=serde_json::from_value(json!({"width":100,"height":100,"objects":{"a":{"name":"book","h":20,"w":20,"x":1,"y":1,"attributes":["red"],"relations":[{"name":"on","object":"b"}]},"b":{"name":"chair","h":20,"w":20,"x":60,"y":1,"attributes":[],"relations":[]}}})).unwrap();
 let p=Priors{digest:"test".into(),gap:true,alias:BTreeMap::new()};let l=lex(&Data{rows:vec![],scenes:BTreeMap::from([("s".into(),s.clone())])},p);
 let mut a=any();a.head=Head::Name("book".into());let mut b=any();b.head=Head::Name("chair".into());
 assert!(link(&s,"a","b",&trav(&["on"],false)));assert!(!link(&s,"b","a",&trav(&["on"],false)));assert!(link(&s,"b","a",&trav(&["on"],true)));
 let t=Query::Verify(a.clone(),Pred::Attr("red".into(),false));let unknown=Query::Equal("color".into(),a.clone(),b,false);
 assert_eq!(eval(&unknown,&s,&l),None);assert_eq!(eval(&Query::And(Box::new(t.clone()),Box::new(unknown.clone())),&s,&l),None);assert_eq!(eval(&Query::Or(Box::new(t),Box::new(unknown)),&s,&l),Some("yes".into()));
}}

