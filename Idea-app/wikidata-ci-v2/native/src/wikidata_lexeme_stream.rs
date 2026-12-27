//! Source-only, prospective exact structural Wikidata lexeme projection.
//! No network, compression, Store, claims, sense meaning, or authority.
//! Custody verifies exact compressed asset before providing decompressed stream.
use std::{collections::{BTreeMap,BTreeSet},io::{BufReader,Read},};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
pub(super) const MAX_RECORD:usize=8*1024*1024;
pub(super) const MAX_STREAM:u64=64*1024*1024*1024;
const MAX_DEPTH:usize=64;
const MAX_NODES:usize=100_000;
const MAX_FIELDS:usize=4096;
const MAX_STRING:usize=64*1024;
const MAX_ID:usize=32;
type R<T>=Result<T,&'static str>;
fn hex(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn ws(b:u8)->bool{matches!(b,b' '|b'\n'|b'\r'|b'\t')}
fn require(x:bool,e:&'static str)->R<()>{if x{Ok(())}else{Err(e)}}
#[derive(Clone,Debug)]
pub(super) struct Framed{pub(super) ordinal:u64,pub(super) raw_bytes:u64,pub(super) raw_sha256:String,pub(super) bytes:Option<Vec<u8>>}
/// One array, object entities only, zero-based order, exact raw object bytes.
/// Oversized complete-balanced object is held unvalidated; never a sealed
/// complete id census. Syntax/framing/decompression failures stop whole stream.
pub(super) struct Framer<Rd:Read>{reader:BufReader<Rd>,started:bool,after:bool,done:bool,n:u64,read:u64,digest:Sha256}
impl<Rd:Read> Framer<Rd>{
 pub(super) fn new(reader:Rd)->Self{Self{reader:BufReader::with_capacity(64*1024,reader),started:false,after:false,done:false,n:0,read:0,digest:Sha256::new()}}
 fn byte(&mut self)->R<Option<u8>>{
  let mut b=[0];match self.reader.read(&mut b){
   Ok(0)=>Ok(None),Ok(1)=>{self.read=self.read.checked_add(1).ok_or("stream byte overflow")?;require(self.read<=MAX_STREAM,"stream byte cap")?;self.digest.update(b);Ok(Some(b[0]))},
   Ok(_)=>Err("impossible read count"),Err(_)=>Err("stream IO/decompression failure")
  }
 }
 fn nonws(&mut self)->R<Option<u8>>{while let Some(b)=self.byte()?{if !ws(b){return Ok(Some(b))}}Ok(None)}
 pub(super) fn next(&mut self)->R<Option<Framed>>{
  if self.done{return Ok(None)}
  if !self.started{require(self.nonws()?==Some(b'['),"missing array open")?;self.started=true;}
  let mut first=self.nonws()?.ok_or("truncated array")?;
  if self.after && first!=b']'{require(first==b',',"missing object separator")?;first=self.nonws()?.ok_or("truncated separator")?;require(first!=b']',"trailing comma")?}
  if first==b']'{require(self.nonws()?.is_none(),"trailing bytes")?;self.done=true;return Ok(None)}
  require(first==b'{',"entity not object")?;
  let mut bytes=Some(vec![first]);let mut hash=Sha256::new();hash.update([first]);let mut len=1u64;
  let mut stack=vec![b'}'];let(mut quoted,mut escape)=(false,false);
  while !stack.is_empty(){
   let b=self.byte()?.ok_or("truncated entity")?;
   len=len.checked_add(1).ok_or("record length overflow")?;hash.update([b]);
   if len as u64>MAX_RECORD as u64{bytes=None}else if let Some(v)=&mut bytes{v.push(b)}
   if quoted{if escape{escape=false}else if b==b'\\'{escape=true}else if b==b'"'{quoted=false}continue}
   match b{
    b'"'=>quoted=true,b'{'=>stack.push(b'}'),b'['=>stack.push(b']'),
    b'}'|b']'=>require(stack.pop()==Some(b),"unbalanced entity")?,_=>()
   }
   require(stack.len()<=MAX_DEPTH,"framing depth cap")?;
  }
  require(!quoted&&!escape,"truncated string")?;let ordinal=self.n;self.n=self.n.checked_add(1).ok_or("record count overflow")?;self.after=true;
  Ok(Some(Framed{ordinal,raw_bytes:len,raw_sha256:format!("{:x}",hash.finalize()),bytes}))
 }
 pub(super) fn finish(self)->R<(u64,u64,String)>{require(self.done,"array not completely consumed")?;Ok((self.n,self.read,format!("{:x}",self.digest.finalize())))}
}
#[derive(Clone,Debug)]
enum K{Object(BTreeMap<String,N>),Array(Vec<N>),String(String),Number(Value),Other}
#[derive(Clone,Debug)]struct N{start:usize,end:usize,k:K}
impl N{
 fn obj(&self)->Option<&BTreeMap<String,N>>{if let K::Object(x)=&self.k{Some(x)}else{None}}
 fn arr(&self)->Option<&[N]>{if let K::Array(x)=&self.k{Some(x)}else{None}}
 fn string(&self)->Option<&str>{if let K::String(x)=&self.k{Some(x)}else{None}}
 fn u64(&self)->Option<u64>{if let K::Number(x)=&self.k{x.as_u64()}else{None}}
 fn count(&self)->Option<usize>{self.obj().map(|x|x.len()).or_else(||self.arr().map(|x|x.len()))}
}
/// Independent span-preserving strict JSON parser. Only string/number scalar
/// decode uses existing serde_json, never parse whole record with last-wins.
struct Parser<'a>{b:&'a [u8],p:usize,n:usize}
impl<'a> Parser<'a>{
 fn skip(&mut self){while self.b.get(self.p).copied().is_some_and(ws){self.p+=1}}
 fn pop(&mut self)->R<u8>{let b=*self.b.get(self.p).ok_or("truncated JSON value")?;self.p+=1;Ok(b)}
 fn take(&mut self,b:u8)->R<()>{self.skip();require(self.pop()?==b,"JSON expected delimiter")}
 fn str_raw(&mut self)->R<String>{
  self.skip();let a=self.p;require(self.pop()?==b'"',"JSON expected string")?;
  let mut escaped=false;loop{let b=self.pop()?;
   if escaped{escaped=false}else if b==b'\\'{escaped=true}else if b==b'"'{break}
   require(self.p-a<=MAX_STRING,"parser string cap")?;
  }
  require(self.p-a<=MAX_STRING,"parser string cap")?;
  serde_json::from_slice::<String>(&self.b[a..self.p]).map_err(|_|"invalid JSON UTF-8/string/escape")
 }
 fn value(&mut self,depth:usize)->R<N>{
  require(depth<=MAX_DEPTH,"parser depth cap")?;self.n=self.n.checked_add(1).ok_or("parser node overflow")?;require(self.n<=MAX_NODES,"parser node cap")?;
  self.skip();let a=self.p;let c=*self.b.get(self.p).ok_or("missing value")?;
  let k=match c{
   b'{'=>{self.p+=1;self.skip();let mut m=BTreeMap::new();
    if self.b.get(self.p)==Some(&b'}'){self.p+=1}else{loop{
     let k=self.str_raw()?;self.take(b':')?;let v=self.value(depth+1)?;
     require(m.insert(k,v).is_none(),"duplicate decoded JSON key")?;require(m.len()<=MAX_FIELDS,"parser field cap")?;
     self.skip();match self.pop()?{b'}'=>break,b','=>(),_=>return Err("invalid object separator")}
    }}K::Object(m)},
   b'['=>{self.p+=1;self.skip();let mut v=vec![];
    if self.b.get(self.p)==Some(&b']'){self.p+=1}else{loop{
     v.push(self.value(depth+1)?);require(v.len()<=MAX_FIELDS,"parser array cap")?;
     self.skip();match self.pop()?{b']'=>break,b','=>(),_=>return Err("invalid array separator")}
    }}K::Array(v)},
   b'"'=>K::String(self.str_raw()?),
   b't'|b'f'|b'n'=>{let tok:&[u8]=if c==b't'{b"true"}else if c==b'f'{b"false"}else{b"null"};require(self.b.get(self.p..self.p+tok.len())==Some(tok),"invalid JSON literal")?;self.p+=tok.len();K::Other},
   b'-'|b'0'..=b'9'=>{while self.b.get(self.p).copied().is_some_and(|x|!ws(x)&&!matches!(x,b','|b']'|b'}')){self.p+=1;require(self.p-a<=128,"parser number cap")?}
    let v:Value=serde_json::from_slice(&self.b[a..self.p]).map_err(|_|"invalid JSON number")?;require(v.is_number(),"not JSON number")?;K::Number(v)},
   _=>return Err("invalid JSON value")
  };Ok(N{start:a,end:self.p,k})
 }
}
fn parse(b:&[u8])->R<N>{let mut p=Parser{b,p:0,n:0};let n=p.value(1)?;p.skip();require(p.p==b.len(),"JSON trailing data")?;Ok(n)}
fn id(s:&str,lead:u8)->bool{let b=s.as_bytes();(2..=MAX_ID).contains(&b.len())&&b[0]==lead&&matches!(b[1],b'1'..=b'9')&&b[1..].iter().all(|x|x.is_ascii_digit())}
fn child_id(s:&str,parent:&str,lead:u8)->bool{(s.len()<=MAX_ID)&&s.strip_prefix(parent).and_then(|x|x.strip_prefix('-')).is_some_and(|x|id(x,lead))}
fn tag(s:&str)->bool{matches!(s,"en"|"en-GB"|"en-US"|"en-CA"|"en-AU"|"en-NZ"|"en-IE"|"en-ZA"|"en-gb"|"en-us"|"en-ca"|"en-au"|"en-nz"|"en-ie"|"en-za")}
fn gloss_tag(s:&str)->bool{!s.is_empty()&&s.len()<=64&&s.split('-').all(|x|!x.is_empty()&&x.bytes().all(|b|b.is_ascii_alphanumeric()))}
fn base_letter(c:char)->bool{c.is_ascii_alphabetic()||matches!(c,'\u{00C0}'..='\u{00D6}'|'\u{00D8}'..='\u{00F6}'|'\u{00F8}'..='\u{024F}')}
fn comb(c:char)->bool{matches!(c,'\u{0300}'..='\u{036F}')}
fn token(s:&str)->bool{
 if s.is_empty()||s.len()>128{return false}
 let v=s.chars().collect::<Vec<_>>();if !base_letter(v[0]){return false}
 for(i,&c)in v.iter().enumerate(){if base_letter(c){continue}
  if comb(c)&&i>0&&(base_letter(v[i-1])||comb(v[i-1])){continue}
  if matches!(c,'-'|'\''|'\u{2019}')&&i>0&&i+1<v.len()&&(base_letter(v[i-1])||comb(v[i-1]))&&base_letter(v[i+1]){continue}return false
 }true
}
fn modified(s:&str)->bool{let b=s.as_bytes();b.len()==20&&b.iter().enumerate().all(|(i,x)|match i{4|7=>*x==b'-',10=>*x==b'T',13|16=>*x==b':',19=>*x==b'Z',_=>x.is_ascii_digit()})}
fn path(p:&str,k:&str)->String{let a=k.replace('~',"~0").replace('/',"~1");format!("{p}/{a}")}
fn ix(p:&str,i:usize)->String{path(p,&i.to_string())}
fn str_field<'a>(o:&'a BTreeMap<String,N>,k:&str)->Option<&'a str>{o.get(k).and_then(N::string)}
fn object_fields(o:&BTreeMap<String,N>,names:&[&str])->bool{o.keys().all(|k|names.contains(&k.as_str()))}
struct Holds<'a>{raw:&'a [u8],rows:Vec<Value>}
impl<'a> Holds<'a>{
 fn add(&mut self,p:&str,n:Option<&N>,reason:&str){
  let b=n.map(|x|&self.raw[x.start..x.end]).unwrap_or(&[]);
  self.rows.push(json!({"path_sha256":hex(p.as_bytes()),"raw_sha256":hex(b),"raw_bytes":b.len(),"reason":reason,"entry_count":n.and_then(N::count)}));
 }
 fn unknown(&mut self,p:&str,o:&BTreeMap<String,N>,names:&[&str]){for(k,v)in o{if !names.contains(&k.as_str()){self.add(&path(p,k),Some(v),"unknown_field")}}}
 fn claim(&mut self,p:&str,o:&BTreeMap<String,N>){if let Some(v)=o.get("claims"){self.add(&path(p,"claims"),Some(v),"excluded_claims")}}
}
fn variants(n:Option<&N>,p:&str,h:&mut Holds)->Vec<Value>{
 let Some(o)=n.and_then(N::obj)else{h.add(p,n,"invalid_variant_map");return vec![]};if o.is_empty(){h.add(p,n,"empty_variant_map")}
 let mut out=vec![];for(k,v)in o{let q=path(p,k);
  let Some(m)=v.obj()else{h.add(&q,Some(v),"invalid_variant");continue};
  h.unknown(&q,m,&["language","value"]);
  if m.len()!=2||str_field(m,"language")!=Some(k.as_str()){h.add(&q,Some(v),"invalid_variant");continue}
  let Some(value)=str_field(m,"value")else{h.add(&q,Some(v),"invalid_variant");continue};
  if !tag(k){h.add(&q,Some(v),"unsupported_tag");continue}
  if !token(value){h.add(&q,Some(v),"held_lexical_token");continue}
  out.push(json!({"tag":k,"value":value}));
 }out
}
fn children_dups(rows:&[N],p:&str,k:u8)->BTreeSet<String>{
 let mut count=BTreeMap::<String,usize>::new();for r in rows{if let Some(x)=r.obj().and_then(|o|str_field(o,"id")).filter(|x|child_id(x,p,k)){*count.entry(x.into()).or_default()+=1}}
 count.into_iter().filter(|(_,n)|*n>1).map(|(x,_)|x).collect()
}
fn forms(rows:&[N],parent:&str,h:&mut Holds)->Vec<Value>{
 let mut out=vec![];let dups=children_dups(rows,parent,b'F');
 for(i,r)in rows.iter().enumerate(){let p=ix("/forms",i);let Some(o)=r.obj()else{h.add(&p,Some(r),"invalid_form");continue};
  h.unknown(&p,o,&["id","representations","grammaticalFeatures","claims"]);h.claim(&p,o);
  let fid=str_field(o,"id");let reps=variants(o.get("representations"),&path(&p,"representations"),h);
  let fp=path(&p,"grammaticalFeatures");let fnn=o.get("grammaticalFeatures");let mut feats=vec![];let mut good=true;
  if let Some(a)=fnn.and_then(N::arr){if a.is_empty(){h.add(&fp,fnn,"empty_feature_list");good=false}
   let mut counts=BTreeMap::<String,usize>::new();for f in a{if let Some(x)=f.string().filter(|x|id(x,b'Q')){*counts.entry(x.into()).or_default()+=1;}}
   for(j,f)in a.iter().enumerate(){if let Some(x)=f.string().filter(|x|id(x,b'Q')){if counts[x]>1{h.add(&ix(&fp,j),Some(f),"duplicate_feature_id");good=false}else{feats.push(x)}}else{h.add(&ix(&fp,j),Some(f),"invalid_feature_id");good=false}}
  }else{h.add(&fp,fnn,"invalid_feature_list");good=false}
  if fid.is_some_and(|x|dups.contains(x)){h.add(&p,Some(r),"duplicate_form_id");continue}
  if !fid.is_some_and(|x|child_id(x,parent,b'F'))||!object_fields(o,&["id","representations","grammaticalFeatures","claims"])||reps.is_empty()||!good{h.add(&p,Some(r),"invalid_form");continue}
  out.push(json!({"id":fid,"representations":reps,"grammatical_features":feats}));
 }out
}
fn gloss_shape(n:Option<&N>)->bool{n.and_then(N::obj).is_some_and(|o|!o.is_empty()&&o.iter().all(|(k,v)|gloss_tag(k)&&v.obj().is_some_and(|m|m.len()==2&&str_field(m,"language")==Some(k.as_str())&&str_field(m,"value").is_some_and(|v|!v.is_empty()))))}
fn senses(rows:&[N],parent:&str,h:&mut Holds)->Vec<Value>{
 let mut out=vec![];let dups=children_dups(rows,parent,b'S');
 for(i,r)in rows.iter().enumerate(){let p=ix("/senses",i);let Some(o)=r.obj()else{h.add(&p,Some(r),"invalid_sense");continue};
  h.unknown(&p,o,&["id","glosses","claims"]);h.claim(&p,o);
  let g=o.get("glosses");h.add(&path(&p,"glosses"),g,"excluded_glosses");
  let sid=str_field(o,"id");if sid.is_some_and(|x|dups.contains(x)){h.add(&p,Some(r),"duplicate_sense_id");continue}
  if !sid.is_some_and(|x|child_id(x,parent,b'S'))||!object_fields(o,&["id","glosses","claims"])||!gloss_shape(g){h.add(&p,Some(r),"invalid_sense");continue}
  out.push(json!({"id":sid}));
 }out
}
fn hold_raw(f:&Framed,reason:&str)->Value{json!({"path_sha256":hex(b""),"raw_sha256":f.raw_sha256,"raw_bytes":f.raw_bytes,"reason":reason,"entry_count":null})}
fn receipt(f:&Framed,l:Option<&str>,q:Option<&str>,disposition:&str,projection:Value,mut holds:Vec<Value>)->Value{
 holds.sort_by(|x,y|[x["path_sha256"].as_str(),x["reason"].as_str(),x["raw_sha256"].as_str()].cmp(&[y["path_sha256"].as_str(),y["reason"].as_str(),y["raw_sha256"].as_str()]));
 json!({"schema":"idea-wikidata-lexical-receipt-v2","ordinal":f.ordinal,"raw_sha256":f.raw_sha256,"raw_bytes":f.raw_bytes,"lexeme_id":l,"language":q,"disposition":disposition,"projection":projection,"holds":holds})
}
fn valid_l(n:&N)->Option<&str>{n.obj().and_then(|o|str_field(o,"id")).filter(|x|id(x,b'L'))}
/// Strict parse on each pass. Resource cap can preserve hash-only accounting
/// but makes complete identity/projection seal impossible. Syntax failure
/// including decoded duplicate key stops whole source, not a resync.
fn parsed(f:&Framed)->R<Option<N>>{match &f.bytes{None=>Ok(None),Some(b)=>match parse(b){
 Ok(n)=>Ok(Some(n)),Err(e)if e.starts_with("parser ")&&e.ends_with(" cap")=>Ok(None),Err(e)=>Err(e)
}}}
/// Pass-1 index witness. Valid exact parent L-ID even if other fields invalid
/// or language non-English. No parsed record with valid ID may be omitted.
pub(super) fn identity(f:&Framed)->R<(Option<String>,bool)>{let n=parsed(f)?;Ok((n.as_ref().and_then(valid_l).map(str::to_owned),n.is_some()))}
/// Pass-2 local projection. 'duplicate' comes ONLY from independently
/// verified complete external exact ID census, not user hints.
pub(super) fn project(f:&Framed,duplicate:bool)->R<Value>{
 let Some(n)=parsed(f)?else{return Ok(receipt(f,None,None,"oversized_unvalidated",Value::Null,vec![hold_raw(f,"resource_unvalidated")]))};
 let b=f.bytes.as_ref().ok_or("missing framed bytes")?;let mut h=Holds{raw:b,rows:vec![]};let o=n.obj().ok_or("entity not object")?;
 let l=valid_l(&n);let q=str_field(o,"language").filter(|x|id(x,b'Q'));
 let names=["type","id","language","lexicalCategory","lemmas","forms","senses","claims","lastrevid","modified","pageid","ns","title"];
 if duplicate{h.add("",Some(&n),"duplicate_identity");return Ok(receipt(f,l,q,"duplicate_identity",Value::Null,h.rows))}
 if l.is_none()||q.is_none()||str_field(o,"type")!=Some("lexeme"){h.add("",Some(&n),"invalid_record_identity_or_language");return Ok(receipt(f,l,q,"held",Value::Null,h.rows))}
 if q!=Some("Q1860"){h.add("",Some(&n),"non_english");return Ok(receipt(f,l,q,"non_english",Value::Null,h.rows))}
 h.unknown("",o,&names);h.claim("",o);
 // Explicitly documented page metadata is excluded, never projected. Validate
 // each present field independently; malformed metadata vetoes the parent.
 let mut metadata_valid=true;
 for key in ["pageid","ns","title"] {
  if let Some(v)=o.get(key) {
   let valid=match key {
    "pageid"=>v.u64().is_some_and(|x|x>0),
    "ns"=>v.u64()==Some(146),
    "title"=>v.string().is_some_and(|x|x.is_ascii()&&x.len()<=39&&x.strip_prefix("Lexeme:")==l),
    _=>false,
   };
   metadata_valid &= valid;
   h.add(&path("",key),Some(v),if valid{"excluded_page_metadata"}else{"invalid_page_metadata"});
  }
 }

 let cat=str_field(o,"lexicalCategory").filter(|x|id(x,b'Q'));if cat.is_none(){h.add("/lexicalCategory",o.get("lexicalCategory"),"invalid_category")}
 let lemmas=variants(o.get("lemmas"),"/lemmas",&mut h);let fs=o.get("forms").and_then(N::arr);let ss=o.get("senses").and_then(N::arr);
 if fs.is_none(){h.add("/forms",o.get("forms"),"invalid_forms_array")}if ss.is_none(){h.add("/senses",o.get("senses"),"invalid_senses_array")}
 let parent=l.ok_or("invalid parent")?;
 let forms=fs.map(|x|forms(x,parent,&mut h)).unwrap_or_default();let senses=ss.map(|x|senses(x,parent,&mut h)).unwrap_or_default();
 let rev=o.get("lastrevid").and_then(N::u64).filter(|x|*x>0);if o.contains_key("lastrevid")&&rev.is_none(){h.add("/lastrevid",o.get("lastrevid"),"invalid_revision")}
 let modif=str_field(o,"modified").filter(|x|modified(x));if o.contains_key("modified")&&modif.is_none(){h.add("/modified",o.get("modified"),"invalid_modified")}
 if !metadata_valid||!object_fields(o,&names)||cat.is_none()||lemmas.is_empty()||fs.is_none()||ss.is_none(){h.add("",Some(&n),"record_schema_or_identity");return Ok(receipt(f,l,q,"held",Value::Null,h.rows))}
 let projection=json!({"id":l,"language":q,"lexical_category":cat,"lemmas":lemmas,"forms":forms,"senses":senses,"lastrevid":rev,"modified":modif});
 Ok(receipt(f,l,q,"candidate",projection,h.rows))
}

#[cfg(test)]mod tests{
 use super::*;
 fn f(s:&str)->Framed{let mut x=Framer::new(s.as_bytes());let r=x.next().unwrap().unwrap();assert!(x.next().unwrap().is_none());assert_eq!(x.finish().unwrap().0,1);r}
 const EXAMPLE:&str=r#"[{"type":"lexeme","id":"L987654321","language":"Q1860","lexicalCategory":"Q9001","lemmas":{"en-US":{"language":"en-US","value":"caféx"},"en":{"language":"en","value":"cafe\u0301x"},"en-x-mock":{"language":"en-x-mock","value":"heldx"}},"forms":[{"id":"L987654321-F1","representations":{"en":{"language":"en","value":"caféx"}},"grammaticalFeatures":["Q9002","Q9003"],"claims":{"Q1":"OPAQUE-SECRET"}},{"id":"L987654321-F2","representations":{"en":{"language":"en","value":"caféx"}},"grammaticalFeatures":["Q9004"]}],"senses":[{"id":"L987654321-S1","glosses":{"en":{"language":"en","value":"OPAQUE-GLOSS"}},"claims":{}},{"id":"L987654321-S2","glosses":{"zz":{"language":"zz","value":"OPAQUE-GLOSS-2"}}}],"claims":{"Q2":[{"external":"OPAQUE-REFERENCE"}]},"lastrevid":42,"modified":"2026-01-02T03:04:05Z"}]"#;
 #[test]fn exact_unicode_forms_senses_and_no_opaque_values(){
  let r=f(EXAMPLE);let v=project(&r,false).unwrap();assert_eq!(v["disposition"],"candidate");let p=&v["projection"];
  assert_eq!(p["lemmas"][0]["value"],"cafe\u{301}x");assert_eq!(p["lemmas"][1]["value"],"caféx");assert_eq!(p["forms"].as_array().unwrap().len(),2);
  assert_eq!(p["forms"][0]["grammatical_features"],json!(["Q9002","Q9003"]));assert_eq!(p["forms"][1]["grammatical_features"],json!(["Q9004"]));assert_eq!(p["senses"],json!([{"id":"L987654321-S1"},{"id":"L987654321-S2"}]));
  assert!(!v.to_string().contains("OPAQUE"));assert!(v["holds"].as_array().unwrap().iter().any(|h|h["reason"]=="unsupported_tag"));
  let d=project(&r,true).unwrap();assert_eq!(d["disposition"],"duplicate_identity");assert!(d["projection"].is_null());assert_eq!(d["holds"].as_array().unwrap().len(),1);
 }
 #[test]fn foreign_language_and_duplicate_decoded_keys(){
  let x=EXAMPLE.replace("Q1860","Q9999");let v=project(&f(&x),false).unwrap();assert_eq!(v["disposition"],"non_english");assert!(v["projection"].is_null());
  let x=f(r#"[{"id":"L1","\u0069d":"L2"}]"#);assert_eq!(identity(&x).unwrap_err(),"duplicate decoded JSON key");
 }
 #[test]fn duplicate_form_and_feature_unknowns_not_silent_dedup(){
  let s=EXAMPLE.replace("L987654321-F2","L987654321-F1");let v=project(&f(&s),false).unwrap();assert_eq!(v["projection"]["forms"],json!([]));assert_eq!(v["holds"].as_array().unwrap().iter().filter(|x|x["reason"]=="duplicate_form_id").count(),2);
  let s=EXAMPLE.replace("Q9003","Q9002");let v=project(&f(&s),false).unwrap();assert_eq!(v["projection"]["forms"].as_array().unwrap().len(),1);assert_eq!(v["holds"].as_array().unwrap().iter().filter(|x|x["reason"]=="duplicate_feature_id").count(),2);
 }
 #[test]fn exact_framing_and_invalid_strings(){
  for s in ["[{},{},]","[{}]x","[{}","[{} {}]","[{}]]"]{let mut r=Framer::new(s.as_bytes());let mut failed=false;loop{match r.next(){Ok(Some(_))=>(),Ok(None)=>break,Err(_)=>{failed=true;break}}}assert!(failed)}
  let x=f(r#"[{"id":"L1","value":"\ud800"}]"#);assert!(identity(&x).is_err());
  assert!(token("a-b"));assert!(token("a\u{2019}b"));assert!(!token("-ab"));assert!(!token("a--b"));assert!(!token("a b"));assert!(!token("x\u{0000}y"));
 }
}
