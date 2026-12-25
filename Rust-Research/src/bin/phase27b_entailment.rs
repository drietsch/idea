//! Phase27: directed lexical alignment, polarity and role-pattern
//! evidence for human compositional entailment. No pretrained model,
//! supplied syntax, or formal proof assertion for arbitrary text.
use grafeo::{GrafeoDB,Session,Value as V};
use serde::{Deserialize,Serialize};use serde_json::json;use sha2::{Sha256,Digest};
use std::{collections::{BTreeMap,BTreeSet,HashMap},fs,path::Path};
type Res<T>=Result<T,Box<dyn std::error::Error>>;
const LABELS:[&str;3]=["NEUTRAL","ENTAILMENT","CONTRADICTION"];
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
#[derive(Deserialize)]struct Row{id:String,a:String,b:String,label:String}
#[derive(Default,Serialize,Deserialize)]struct Bank{tot:[u64;3],feat:BTreeMap<String,[u64;3]>}
impl Bank{
 fn observe(&mut self,feats:&[String],y:usize){self.tot[y]+=1;for k in feats{self.feat.entry(k.clone()).or_default()[y]+=1}}
 fn scores(&self,f:&[String],scale:f64)->[f64;3]{
  let n=self.tot.iter().sum::<u64>()as f64+1.5;let prior=std::array::from_fn::<_,3,_>(|i|(self.tot[i]as f64+0.5)/n);
  let mut lift=[0.;3];let mut k=0.;
  for x in f{if let Some(c)=self.feat.get(x){let z=c.iter().sum::<u64>()as f64+12.;for i in 0..3{let p=(c[i]as f64+12.*prior[i])/z;lift[i]+=(p/prior[i]).ln();}k+=1.;}}
  std::array::from_fn(|i|prior[i].ln()+scale*lift[i]/if k>1.{k}else{1.})
 }
}
#[derive(Serialize,Deserialize)]struct Model{source_sha:String,pairs:usize,surface:Bank,align:Bank,full:Bank}
fn tokenize(s:&str)->Vec<String>{
 let mut out=vec![];let mut w=String::new();
 for c in s.chars().flat_map(|x|x.to_lowercase()){
  if c.is_alphanumeric()||matches!(c,'\''|'’') {w.push(if c=='’'{'\''}else{c})}else if !w.is_empty(){out.push(std::mem::take(&mut w))}
 }
 if !w.is_empty(){out.push(w)}
 let mut split=vec![];
 for w in out{
  if let Some(p)=w.strip_suffix("n't"){split.push(match p{"ca"=>"can".into(),"wo"=>"will".into(),_=>p.into()});split.push("not".into())}
  else if w=="cannot"{split.push("can".into());split.push("not".into())}
  else{split.push(w)}
 }split
}
fn neg(s:&str)->bool{matches!(s,"not"|"no"|"never"|"none"|"nobody"|"nothing"|"without"|"neither"|"nor")}
fn quant(s:&str)->bool{matches!(s,"all"|"every"|"each"|"some"|"many"|"few"|"several"|"one"|"two"|"three"|"four"|"five"|"most"|"any"|"both"|"no"|"none")||s.chars().all(|c|c.is_ascii_digit())}
fn aux(s:&str)->bool{matches!(s,"is"|"are"|"was"|"were"|"am"|"be"|"been"|"being"|"has"|"have"|"had"|"do"|"does"|"did"|"will"|"would"|"can"|"could"|"may"|"might"|"must"|"should")}
fn func(s:&str)->bool{aux(s)||matches!(s,"a"|"an"|"the"|"of"|"to"|"in"|"on"|"at"|"from"|"for"|"by"|"with"|"and"|"or")}
fn stem(s:&str)->String{
 match s{"men"=>return "man".into(),"women"=>return "woman".into(),"children"=>return "child".into(),"people"=>return "person".into(),"went"|"gone"=>return "go".into(),"ran"=>return "run".into(),"saw"|"seen"=>return "see".into(),"ate"|"eaten"=>return "eat".into(),_=>{}}
 if s.len()>4&&s.ends_with("ies"){return format!("{}y",&s[..s.len()-3])}
 let mut z=s;let mut stripped=false;
 if s.len()>5&&s.ends_with("ing"){z=&s[..s.len()-3];stripped=true}
 else if s.len()>4&&s.ends_with("ed"){z=&s[..s.len()-2];stripped=true}
 else if s.len()>3&&s.ends_with('s')&&!s.ends_with("ss"){z=&s[..s.len()-1]}
 if stripped&&z.len()>=3&&z.is_ascii(){let b=z.as_bytes();if b[b.len()-1]==b[b.len()-2]{z=&z[..z.len()-1]}}
 z.into()
}
fn content(w:&[String])->Vec<String>{w.iter().filter(|x|!func(x)&&!neg(x)).map(|x|stem(x)).collect()}
fn ordered(w:&[String])->Vec<String>{w.iter().filter(|x|!func(x)).map(|x|stem(x)).collect()}
fn set(w:&[String])->BTreeSet<String>{w.iter().cloned().collect()}
fn overlap(a:&[String],b:&[String])->usize{set(a).intersection(&set(b)).count()}
fn bin(x:usize,n:usize)->usize{if n==0{0}else{(x*5/n).min(5)}}
fn diffbin(a:usize,b:usize)->i16{(a as i16-b as i16).clamp(-5,5)}
fn lcs(a:&[String],b:&[String])->Vec<(usize,usize)>{
 let n=a.len();let m=b.len();let mut d=vec![vec![0u16;m+1];n+1];
 for i in(0..n).rev(){for j in(0..m).rev(){d[i][j]=if a[i]==b[j]{d[i+1][j+1]+1}else{d[i+1][j].max(d[i][j+1])}}}
 let(mut i,mut j)=(0,0);let mut out=vec![];while i<n&&j<m{if a[i]==b[j]{out.push((i,j));i+=1;j+=1}else if d[i+1][j]>=d[i][j+1]{i+=1}else{j+=1}}out
}
fn surface(a:&[String],b:&[String])->Vec<String>{
 let sa=set(a);let sb=set(b);let ov=sa.intersection(&sb).count();let oa=bin(ov,sa.len());let ob=bin(ov,sb.len());
 vec![format!("overlap:{oa}:{ob}"),format!("jaccard:{}",bin(ov,sa.union(&sb).count())),format!("diff-len:{}",diffbin(a.len(),b.len())),format!("subset:{}:{}",sa.is_subset(&sb),sb.is_subset(&sa)),format!("exact:{}",a==b),format!("length:{}:{}",a.len().min(20)/4,b.len().min(20)/4)]
}
fn alignment(a:&[String],b:&[String],ca:&[String],cb:&[String])->(Vec<String>,bool){
 let mut f=surface(a,b);let links=lcs(ca,cb);let mut p=(0,0);let mut swaps=0usize;let mut deletes=0;let mut inserts=0;let mut reps=0;
 for (i,j)in links.iter().copied().chain(std::iter::once((ca.len(),cb.len()))){
  let x=&ca[p.0..i];let y=&cb[p.1..j];if !x.is_empty()||!y.is_empty(){
   f.push(format!("op-shape:{}:{}",x.len().min(5),y.len().min(5)));
   if x.is_empty(){inserts+=y.len();for k in y{f.push(format!("insert:{k}"))}}
   else if y.is_empty(){deletes+=x.len();for k in x{f.push(format!("delete:{k}"))}}
   else{reps+=1;if x.len()<=3&&y.len()<=3{f.push(format!("replace:{}>{}",x.join("_"),y.join("_")));}if x.len()==1&&y.len()==1{f.push(format!("single-replace:{}>{}",x[0],y[0]));}if set(x)==set(y)&&x!=y{swaps+=1;}}
  }p=(i+1,j+1);
 }
 let an=a.iter().filter(|x|neg(x)).count();let bn=b.iter().filter(|x|neg(x)).count();let mismatch=(an>0)!=(bn>0);
 let aq:Vec<_>=a.iter().filter(|x|quant(x)).collect();let bq:Vec<_>=b.iter().filter(|x|quant(x)).collect();
 f.extend([format!("align-overlap:{}:{}",bin(links.len(),ca.len()),bin(links.len(),cb.len())),format!("align-deletes:{}",deletes.min(6)),format!("align-inserts:{}",inserts.min(6)),format!("align-replace:{}",reps.min(5)),format!("align-swaps:{}",swaps.min(4)),
 format!("neg:{}:{}",an.min(3),bn.min(3)),format!("neg-mismatch:{mismatch}"),format!("neg-same-content:{mismatch}:{}",ca==cb),format!("quant-equal:{}",aq==bq),format!("quant:{:?}>{:?}",aq,bq),
 format!("content-subset:{}:{}",set(ca).is_subset(&set(cb)),set(cb).is_subset(&set(ca))),format!("content-exact:{}",ca==cb),format!("ordered-exact:{}",ordered(a)==ordered(b))]);
 (f,mismatch)
}
struct Roles{subject:Vec<String>,event:String,object:Vec<String>,passive:bool}
fn roles(w:&[String])->Roles{
 let pivot=w.iter().position(|x|aux(x)).or_else(||w.iter().position(|x|x.ends_with("ing")||x.ends_with("ed"))).unwrap_or(w.len().min(1));
 let mut v=pivot;while v<w.len()&&(aux(&w[v])||neg(&w[v])||w[v].ends_with("ly")){v+=1}
 let event=w.get(v).map(|s|stem(s)).unwrap_or_default();let mut sub=content(&w[..pivot]);let mut obj=content(w.get(v+1..).unwrap_or_default());
 let by=w.iter().enumerate().skip(v).find(|(_,s)|s.as_str()=="by").map(|(i,_)|i);let passive=by.is_some()&&w.get(v).is_some_and(|s|s.ends_with("ed")||s.ends_with("en"));
 if passive{let i=by.unwrap();obj=sub;sub=content(&w[i+1..])}
 Roles{subject:sub,event,object:obj,passive}
}
fn unique(mut v:Vec<String>)->Vec<String>{v.sort();v.dedup();v}
fn features(r:&Row)->(Vec<String>,Vec<String>,Vec<String>,bool,bool){
 let a=tokenize(&r.a);let b=tokenize(&r.b);let ca=content(&a);let cb=content(&b);let s=surface(&a,&b);let(al,ng)=alignment(&a,&b,&ca,&cb);let ra=roles(&a);let rb=roles(&b);let mut full=al.clone();
 let ss=overlap(&ra.subject,&rb.subject);let oo=overlap(&ra.object,&rb.object);let so=overlap(&ra.subject,&rb.object);let os=overlap(&ra.object,&rb.subject);let swap=so>ss&&os>oo;
 full.extend([format!("role-sub-overlap:{}",ss.min(4)),format!("role-obj-overlap:{}",oo.min(4)),format!("role-cross:{}:{}",so.min(4),os.min(4)),format!("role-event-equal:{}",ra.event==rb.event),format!("role-event:{}>{}",ra.event,rb.event),format!("role-swap:{swap}"),format!("role-neg-swap:{ng}:{swap}"),format!("role-passive:{}:{}",ra.passive,rb.passive),format!("role-subset:{}:{}",set(&ra.subject).is_subset(&set(&rb.subject)),set(&rb.object).is_subset(&set(&ra.object)))]);
 (unique(s),unique(al),unique(full),ng,swap)
}
fn rule(r:&Row)->usize{let a=tokenize(&r.a);let b=tokenize(&r.b);if a==b{1}else if content(&a)==content(&b)&&(a.iter().any(|x|neg(x))!=b.iter().any(|x|neg(x))){2}else{0}}
fn y(r:&Row)->usize{LABELS.iter().position(|&x|x==r.label).unwrap()}
fn train(raw:&[u8])->Res<Model>{let rows:Vec<Row>=serde_json::from_slice(raw)?;let mut m=Model{source_sha:sha(raw),pairs:rows.len(),surface:Bank::default(),align:Bank::default(),full:Bank::default()};
 for r in &rows{let(s,a,f,_,_)=features(r);let y=y(r);m.surface.observe(&s,y);m.align.observe(&a,y);m.full.observe(&f,y)}Ok(m)}
#[derive(Default,Serialize,Clone)]struct Counts{matrix:[[usize;3];3]}
impl Counts{fn add(&mut self,y:usize,p:usize){self.matrix[y][p]+=1}}
#[derive(Serialize,Deserialize,Clone)]struct Selection{primary:String,baseline:String}
fn predict(v:[f64;3])->usize{(0..3).max_by(|&a,&b|v[a].total_cmp(&v[b]).then(b.cmp(&a))).unwrap()}
fn eval(m:&Model,rows:&[Row],sel:Option<Selection>)->serde_json::Value{
 let mut metrics:BTreeMap<String,BTreeMap<String,Counts>>=BTreeMap::new();let maj=(0..3).max_by_key(|&i|m.full.tot[i]).unwrap();
 for r in rows{let(s,a,f,ng,sw)=features(r);let y=y(r);
  let mut update=|name:&str,p:usize|{let row=metrics.entry(name.into()).or_default();for k in ["all",if ng{"negation-mismatch"}else{"same-polarity"},if sw{"role-swap-proxy"}else{"no-role-swap-proxy"}]{row.entry(k.into()).or_default().add(y,p)}};
  update("rule",rule(r));update("majority",maj);
  for(name,bank,feats)in [("surface",&m.surface,&s),("align",&m.align,&a),("full",&m.full,&f)]{for scale in [3,6]{let k=format!("{name}:{scale}");
    if sel.as_ref().is_some_and(|x|x.primary!=k&&x.baseline!=k){continue}
    update(&k,predict(bank.scores(feats,scale as f64)))
  }}
 }
 json!({"metrics":metrics,"pairs":rows.len(),"labels":LABELS})
}
fn gql(s:&Session,q:&str,params:&[(&str,&str)])->Res<Vec<Vec<V>>>{let p:HashMap<String,V>=params.iter().map(|(k,v)|(k.to_string(),V::from(*v))).collect();Ok(s.execute_with_params(q,p)?.into_rows())}
fn save(d:&Path,m:&Model)->Res<String>{
 fs::create_dir_all(d)?;let raw=serde_json::to_string(m)?;let h=sha(raw.as_bytes());let db=GrafeoDB::open(d.join("knowledge.grafeo"))?;let mut s=db.session();s.begin_transaction()?;
 if !gql(&s,"MATCH (q:ResearchModel {key:'phase27b'}) RETURN q.key",&[])?.is_empty(){return Err("already trained".into())}
 gql(&s,"INSERT (:ResearchModel {key:'phase27b',sha:$h,scope:'SNLI CC BY-SA 4.0 textual entailment count evidence'})",&[("h",&h)])?;
 for(kind,val)in [("surface",serde_json::to_string(&m.surface)?),("align",serde_json::to_string(&m.align)?),("full",serde_json::to_string(&m.full)?),("model",raw.clone())]{
  let mut chunks=vec![];let mut i=0;while i<val.len(){let mut j=(i+262144).min(val.len());while !val.is_char_boundary(j){j-=1}chunks.push(&val[i..j]);i=j}
  gql(&s,"MATCH (q:ResearchModel {key:'phase27b'}) INSERT (q)-[:HAS_BANK]->(:EvidenceBank {kind:$k,sha:$h,n:$n})",&[("k",kind),("h",&sha(val.as_bytes())),("n",&chunks.len().to_string())])?;
  for(i,v)in chunks.iter().enumerate(){gql(&s,"MATCH (q:ResearchModel {key:'phase27b'})-[:HAS_BANK]->(b:EvidenceBank {kind:$k}) INSERT (b)-[:HAS_CHUNK]->(:EvidenceChunk {ordinal:$i,payload:$p,sha:$h})",&[("k",kind),("i",&format!("{i:06}")),("p",v),("h",&sha(v.as_bytes()))])?;}
 }
 s.commit()?;drop(s);db.close()?;fs::write(d.join("model.json"),raw)?;Ok(h)
}
fn load(d:&Path)->Res<Model>{
 let db=GrafeoDB::open(d.join("knowledge.grafeo"))?;let s=db.session();let q=gql(&s,"MATCH (q:ResearchModel {key:'phase27b'}) RETURN q.sha",&[])?;
 if q.len()!=1{return Err("invalid model".into())}let h=q[0][0].as_str().ok_or("hash")?.to_owned();
 let mut banks=BTreeMap::new();
 for kind in ["model","surface","align","full"]{
  let q=gql(&s,"MATCH (q:ResearchModel {key:'phase27b'})-[:HAS_BANK]->(b:EvidenceBank {kind:$k}) RETURN b.sha,b.n",&[("k",kind)])?;
  if q.len()!=1{return Err("wrong bank count".into())}let hash=q[0][0].as_str().ok_or("bank hash")?.to_owned();let n:usize=q[0][1].as_str().ok_or("count")?.parse()?;let mut r=BTreeMap::new();
  for row in gql(&s,"MATCH (q:ResearchModel {key:'phase27b'})-[:HAS_BANK]->(b:EvidenceBank {kind:$k})-[:HAS_CHUNK]->(c:EvidenceChunk) RETURN c.ordinal,c.payload,c.sha",&[("k",kind)])?{
   let i:usize=row[0].as_str().ok_or("ordinal")?.parse()?;let p=row[1].as_str().ok_or("payload")?.to_owned();if row[2].as_str()!=Some(sha(p.as_bytes()).as_str())||r.insert(i,p).is_some(){return Err("invalid chunk".into())}
  }
  if r.len()!=n{return Err("chunk mismatch".into())}let mut b=String::new();for i in 0..n{b.push_str(r.get(&i).ok_or("missing chunk")?)}
  if sha(b.as_bytes())!=hash{return Err("bank digest mismatch".into())}banks.insert(kind,b);
 }
 let raw=banks.get("model").ok_or("model")?;
 if sha(raw.as_bytes())!=h||fs::read(d.join("model.json"))?!=raw.as_bytes(){return Err("model mismatch".into())}
 let m:Model=serde_json::from_str(raw)?;
 if serde_json::to_string(&m.surface)?!=banks["surface"]||serde_json::to_string(&m.align)?!=banks["align"]||serde_json::to_string(&m.full)?!=banks["full"]{return Err("separate Grafeo bank disagrees".into())}drop(s);db.close()?;Ok(m)
}
fn arg(a:&[String],k:&str,d:&str)->String{a.windows(2).find(|p|p[0]==k).map(|p|p[1].clone()).unwrap_or(d.into())}
fn main()->Res<()>{
 let a:Vec<String>=std::env::args().skip(1).collect();let dir=arg(&a,"--state","phase27b-state");let d=Path::new(&dir);
 match a.first().map(String::as_str){
 Some("train")=>{let m=train(&fs::read(arg(&a,"--data",""))?)?;let h=save(d,&m)?;println!("{}",json!({"model_sha":h,"pairs":m.pairs,"class_counts":m.full.tot,"surface_features":m.surface.feat.len(),"align_features":m.align.feat.len(),"full_features":m.full.feat.len()}));}
 Some("replay")=>{let m=load(d)?;println!("{}",json!({"model_sha":sha(&serde_json::to_vec(&m)?),"verified_independent_graph_banks":3}));}
 Some("eval")=>{let m=load(d)?;let raw=fs::read(arg(&a,"--data",""))?;let rows:Vec<Row>=serde_json::from_slice(&raw)?;let ss=arg(&a,"--selection","");let selection=if ss.is_empty(){None}else{Some(serde_json::from_slice(&fs::read(ss)?)?)};
 let mut r=eval(&m,&rows,selection);r["source_sha"]=json!(sha(&raw));r["model_sha"]=json!(sha(&serde_json::to_vec(&m)?));fs::write(arg(&a,"--out","report.json"),serde_json::to_vec_pretty(&r)?)?;println!("evaluated {} pairs",rows.len());}
 _=>return Err("train/replay/eval".into())
 }Ok(())
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn lcs_direction(){let a=tokenize("the dog chased a cat");let b=tokenize("a cat chased the dog");let x=lcs(&content(&a),&content(&b));assert_eq!(x.len(),1);}
 #[test]fn negation_comparison(){let r=Row{id:"1".into(),a:"A dog is running".into(),b:"A dog is not running".into(),label:"CONTRADICTION".into()};assert_eq!(rule(&r),2);assert!(features(&r).3);}
}
