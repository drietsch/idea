use grafeo::GrafeoDB;
use serde_json::Value;
use std::{path::Path,collections::{BTreeMap,BTreeSet}};
fn visit(v:&Value,text:&mut BTreeSet<String>,k:&str){
    match v{
        Value::String(s)=>{if matches!(k,"form"|"lemma"|"surface"|"text"){text.insert(s.to_owned());}},
        Value::Array(a)=>for x in a{visit(x,text,k)},
        Value::Object(o)=>for (k,x) in o{visit(x,text,k)},
        _=>{}
    }
}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let root=std::env::args().nth(1).ok_or("missing snapshot directory")?;
 let mut result=BTreeMap::new();
 for (f,l) in [("idea.grafeo.ewt-lexicon/lexicon.grafeo","A7LexicalReading"),("idea.grafeo.ewt-syntax/syntax.grafeo","A7SyntaxPattern"),("idea.grafeo.propbank-ewt-roles/roles.grafeo","A7RoleRecord")]{
    let db=GrafeoDB::open_read_only(Path::new(&root).join(f))?;
    let session=db.session();let rows=session.execute(&format!("MATCH (r:{l}) RETURN r.payload"))?.into_rows();
    let mut t=BTreeSet::new();
    for row in &rows{let v:Value=serde_json::from_str(row[0].as_str().ok_or("payload")?)?;visit(&v,&mut t,"");}
    let mut email=0;let mut url=0;let mut digits=0;let mut long=0;let mut whitespace=0;let mut max=0;
    for s in &t{
        if s.contains('@')&&s.split_once('@').is_some_and(|(a,b)|!a.is_empty()&&b.contains('.')&&!b.ends_with('.')){email+=1}
        if s.starts_with("https://")||s.starts_with("http://")||s.starts_with("www."){url+=1}
        if s.chars().filter(|x|x.is_ascii_digit()).count()>=10 && s.chars().all(|x|x.is_ascii_digit()||matches!(x,'-'|'+'|' '|'.'|'('|')')){digits+=1}
        if s.len()>100{long+=1}
        if s.split_whitespace().count()>1{whitespace+=1}
        max=max.max(s.len());
    }
    result.insert(l,serde_json::json!({"records":rows.len(),"distinct_surface_fields":t.len(),"email_like":email,"url_like":url,"phone_like":digits,"long_over_100_bytes":long,"multiword":whitespace,"max_bytes":max}));
 }
 println!("{}",serde_json::to_string_pretty(&result)?);Ok(())
}
