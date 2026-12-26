//! Source-only authored finite table interpreter. No Store, English parser,
//! dataset reader, SQL execution, external source admission, or learned weights.
//! Every result is conditional on the explicit complete supplied toy snapshot.
use serde::de::{self,Deserialize,Deserializer,MapAccess,SeqAccess,Visitor};
use serde::Serialize;
use serde_json::{json,Map,Value};
use sha2::{Digest,Sha256};
use std::{cmp::Ordering,collections::{BTreeMap,BTreeSet},fmt};

pub type R<T>=Result<T,String>;
pub const MAX_ROWS:usize=32;
pub const MAX_COLS:usize=8;
pub const MAX_NODES:usize=64;
pub const MAX_DEPTH:usize=8;
pub const MAX_TEXT_BYTES:usize=256;
pub const MAX_INT:i64=1_000_000_000;
pub const MAX_INPUT_BYTES:usize=1024*1024;
pub const MAX_RECEIPT_BYTES:usize=2*1024*1024;
const TABLE_SCHEMA:&str="idea-a11-authored-table-v1";
const RECEIPT_SCHEMA:&str="idea-a11-authored-table-proof-v1";
fn need(ok:bool,why:&str)->R<()>{if ok{Ok(())}else{Err(why.into())}}
fn fields(v:&Value,keys:&[&str])->R<()>{need(v.as_object().is_some_and(|o|o.len()==keys.len()&&keys.iter().all(|k|o.contains_key(*k))),"malformed exact field inventory")}
fn arr<'a>(v:&'a Value,why:&str)->R<&'a Vec<Value>>{v.as_array().ok_or_else(||why.into())}
fn string(v:&Value,max:usize)->R<&str>{let s=v.as_str().ok_or("expected exact string")?;need(s.len()<=max&&!s.chars().any(|c|matches!(c as u32,0..=31|127..=159)),"out of domain text")?;Ok(s)}
fn ident(v:&Value)->R<&str>{let s=v.as_str().ok_or("invalid typed ID")?;need(!s.is_empty()&&s.len()<=80&&s.bytes().all(|c|c.is_ascii_alphanumeric()||matches!(c,b'_'|b'-')),"invalid typed ID")?;Ok(s)}
fn exact_sha(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|x|x.is_ascii_digit()||matches!(x,b'a'..=b'f')))}
pub fn canonical(v:&impl Serialize)->R<Vec<u8>>{serde_json::to_vec(v).map_err(|e|e.to_string())}
pub fn digest(v:&impl Serialize)->R<String>{Ok(format!("{:x}",Sha256::digest(canonical(v)?)))}

// A strict JSON transport utility; callers must not normalize duplicate keys
// away with an earlier generic parser. serde_json recursion limit bounds depth
// before exact typed validation imposes the predicate-specific eight bound.
struct Strict(Value);
impl<'de> Deserialize<'de> for Strict{
 fn deserialize<D:Deserializer<'de>>(d:D)->Result<Self,D::Error>{d.deserialize_any(StrictVisitor)}
}
struct StrictVisitor;
impl<'de> Visitor<'de> for StrictVisitor{
 type Value=Strict;
 fn expecting(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.write_str("bounded JSON without duplicate keys")}
 fn visit_bool<E:de::Error>(self,v:bool)->Result<Strict,E>{Ok(Strict(json!(v)))}
 fn visit_i64<E:de::Error>(self,v:i64)->Result<Strict,E>{Ok(Strict(json!(v)))}
 fn visit_u64<E:de::Error>(self,v:u64)->Result<Strict,E>{Ok(Strict(json!(v)))}
 fn visit_f64<E:de::Error>(self,_v:f64)->Result<Strict,E>{Err(E::custom("floating-point transport outside exact integer domain"))}
 fn visit_str<E:de::Error>(self,v:&str)->Result<Strict,E>{Ok(Strict(json!(v)))}
 fn visit_string<E:de::Error>(self,v:String)->Result<Strict,E>{Ok(Strict(json!(v)))}
 fn visit_none<E:de::Error>(self)->Result<Strict,E>{Ok(Strict(Value::Null))}
 fn visit_unit<E:de::Error>(self)->Result<Strict,E>{Ok(Strict(Value::Null))}
 fn visit_seq<A:SeqAccess<'de>>(self,mut a:A)->Result<Strict,A::Error>{let mut out=vec![];while let Some(v)=a.next_element::<Strict>()?{out.push(v.0);}Ok(Strict(Value::Array(out)))}
 fn visit_map<A:MapAccess<'de>>(self,mut a:A)->Result<Strict,A::Error>{let mut out=Map::new();while let Some((k,v))=a.next_entry::<String,Strict>()?{if out.insert(k,v.0).is_some(){return Err(de::Error::custom("duplicate JSON field"));}}Ok(Strict(Value::Object(out)))}
}
pub(super) fn parse_wire(bytes:&[u8],limit:usize)->R<Value>{need(limit<=4*1024*1024&&bytes.len()<=limit,"input byte cap")?;let mut d=serde_json::Deserializer::from_slice(bytes);let v=Strict::deserialize(&mut d).map_err(|e|e.to_string())?;d.end().map_err(|e|e.to_string())?;Ok(v.0)}
pub fn parse_strict(bytes:&[u8])->R<Value>{parse_wire(bytes,MAX_INPUT_BYTES)}

#[derive(Clone,Copy,Debug,Eq,PartialEq)]enum Kind{Int,Text,Date}
impl Kind{fn parse(v:&Value)->R<Self>{match v.as_str(){Some("int")=>Ok(Self::Int),Some("text")=>Ok(Self::Text),Some("date")=>Ok(Self::Date),_=>Err("invalid column type".into())}} fn name(self)->&'static str{match self{Self::Int=>"int",Self::Text=>"text",Self::Date=>"date"}}}
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]enum Scalar{Null,Int(i64),Text(String),Date(String)}
impl Scalar{
 fn parse(v:&Value,expected:Kind)->R<Self>{
  fields(v,&["kind","value"])?;let k=v["kind"].as_str().ok_or("scalar type mismatch")?;let x=&v["value"];
  if k=="null"{need(x.is_null(),"explicit null must have null value")?;return Ok(Self::Null)}
  need(k==expected.name(),"scalar type mismatch")?;
  Ok(match expected{Kind::Int=>{let n=x.as_i64().ok_or("integer outside finite domain")?;need((-MAX_INT..=MAX_INT).contains(&n),"integer outside finite domain")?;Self::Int(n)},Kind::Text=>Self::Text(string(x,MAX_TEXT_BYTES)?.into()),Kind::Date=>{let d=string(x,10)?;need(valid_date(d),"invalid or noncanonical date")?;Self::Date(d.into())}})
 }
 fn json(&self)->Value{match self{Self::Null=>json!({"kind":"null","value":null}),Self::Int(n)=>json!({"kind":"int","value":n}),Self::Text(s)=>json!({"kind":"text","value":s}),Self::Date(s)=>json!({"kind":"date","value":s})}}
 fn null(&self)->bool{matches!(self,Self::Null)}
 fn compare(&self,other:&Self)->R<Option<Ordering>>{match(self,other){(Self::Null,_)|(_,Self::Null)=>Ok(None),(Self::Int(a),Self::Int(b))=>Ok(Some(a.cmp(b))),(Self::Text(a),Self::Text(b))|(Self::Date(a),Self::Date(b))=>Ok(Some(a.cmp(b))),_=>Err("typed comparison mismatch".into())}}
 fn integer(&self)->R<i64>{if let Self::Int(n)=self{Ok(*n)}else{Err("non-integer aggregate operand".into())}}
}
fn valid_date(s:&str)->bool{
 let b=s.as_bytes();if b.len()!=10||b[4]!=b'-'||b[7]!=b'-'||b.iter().enumerate().any(|(i,c)|i!=4&&i!=7&&!c.is_ascii_digit()){return false}
 let y=s[..4].parse::<u32>().unwrap_or(0);let m=s[5..7].parse::<u32>().unwrap_or(0);let d=s[8..].parse::<u32>().unwrap_or(0);
 if y==0||!(1..=12).contains(&m)||d==0{return false}
 let leap=y%4==0&&(y%100!=0||y%400==0);let max=match m{2=>if leap{29}else{28},4|6|9|11=>30,_=>31};d<=max
}
#[derive(Clone,Debug)]struct Column{id:String,kind:Kind}
#[derive(Clone,Debug)]struct Cell{value:Scalar,locator:String,sha256:String}
#[derive(Clone,Debug)]struct Row{id:String,cells:Vec<Cell>}
/// Private fields: once checked, columns and rows cannot be mutated through
/// external APIs. Exact source/projection hashes pin data; no claim that an
/// authored source commitment authenticates external rights or world truth.
#[derive(Clone,Debug)]pub struct Table{source:Value,columns:Vec<Column>,index:BTreeMap<String,usize>,rows:Vec<Row>,sha256:String}
impl Table{
 pub fn parse(raw:&Value)->R<Self>{
  fields(raw,&["schema","source","columns","rows"])?;need(raw["schema"]==TABLE_SCHEMA,"unsupported table schema")?;
  let src=&raw["source"];fields(src,&["table_id","source_group_id","asset_sha256","rights_status","source_scope","scope_complete"])?;
  ident(&src["table_id"])?;ident(&src["source_group_id"])?;need(exact_sha(&src["asset_sha256"]),"missing exact asset commitment")?;
  need(src["rights_status"]=="authored_synthetic_only"&&src["source_scope"]=="conditional_snapshot_only","external source admission unavailable")?;
  need(src["scope_complete"]==true,"source scope incomplete or unverified")?;
  let cols=arr(&raw["columns"],"finite table cardinality cap")?;let rows=arr(&raw["rows"],"finite table cardinality cap")?;
  need((1..=MAX_COLS).contains(&cols.len())&&rows.len()<=MAX_ROWS,"finite table cardinality cap")?;
  let mut columns=vec![];let mut index=BTreeMap::new();
  for c in cols{fields(c,&["id","type","source_locator"])?;let id=ident(&c["id"])?.to_string();let kind=Kind::parse(&c["type"])?;
   need(index.insert(id.clone(),columns.len()).is_none(),"invalid or duplicate column")?;need(!string(&c["source_locator"],MAX_TEXT_BYTES)?.is_empty(),"missing source column locator")?;columns.push(Column{id,kind});}
  let mut actual_rows=vec![];let mut ids=BTreeSet::new();let mut locators=BTreeSet::new();
  for r in rows{
   fields(r,&["id","cells"])?;let id=ident(&r["id"])?.to_string();let o=r["cells"].as_object().ok_or("missing/extra cell or duplicate row")?;
   need(ids.insert(id.clone())&&o.len()==columns.len()&&columns.iter().all(|c|o.contains_key(&c.id)),"missing/extra cell or duplicate row")?;
   let mut cells=vec![];
   for c in &columns{let v=&o[&c.id];fields(v,&["value","source_locator"])?;let val=Scalar::parse(&v["value"],c.kind)?;let loc=string(&v["source_locator"],MAX_TEXT_BYTES)?.to_string();
    need(!loc.is_empty()&&locators.insert(loc.clone()),"nonunique or absent exact cell source locator")?;cells.push(Cell{value:val,locator:loc,sha256:digest(v)?});}
   actual_rows.push(Row{id,cells});
  }
  Ok(Self{source:src.clone(),columns,index,rows:actual_rows,sha256:digest(raw)?})
 }
 fn col(&self,v:&Value)->R<usize>{let c=v.as_str().ok_or("unknown column")?;self.index.get(c).copied().ok_or("unknown column".into())}
 fn cref(&self,r:&Row,col:usize)->Value{let c=&r.cells[col];json!({"table_id":self.source["table_id"],"row_id":r.id,"column_id":self.columns[col].id,"value":c.value.json(),"source_locator":c.locator,"cell_sha256":c.sha256})}
}
#[derive(Clone,Copy,Debug)]enum Cmp{Eq,Ne,Lt,Le,Gt,Ge}
impl Cmp{fn parse(s:&str)->Option<Self>{Some(match s{"eq"=>Self::Eq,"ne"=>Self::Ne,"lt"=>Self::Lt,"le"=>Self::Le,"gt"=>Self::Gt,"ge"=>Self::Ge,_=>return None})}fn name(self)->&'static str{match self{Self::Eq=>"eq",Self::Ne=>"ne",Self::Lt=>"lt",Self::Le=>"le",Self::Gt=>"gt",Self::Ge=>"ge"}}fn eval(self,o:Ordering)->bool{match self{Self::Eq=>o==Ordering::Equal,Self::Ne=>o!=Ordering::Equal,Self::Lt=>o==Ordering::Less,Self::Le=>o!=Ordering::Greater,Self::Gt=>o==Ordering::Greater,Self::Ge=>o!=Ordering::Less}}}
#[derive(Clone,Debug)]enum Expr{All,Compare(Cmp,usize,Scalar),NullCheck(bool,usize),Not(Box<Expr>),And(Vec<Expr>),Or(Vec<Expr>)}
impl Expr{
 fn parse(v:&Value,t:&Table,depth:usize,n:&mut usize,allow_all:bool)->R<Self>{
  if v.is_null(){need(allow_all,"null expression child")?;return Ok(Self::All)}
  *n=n.checked_add(1).ok_or("predicate node overflow")?;need(depth<=MAX_DEPTH&&*n<=MAX_NODES&&v.is_object(),"predicate depth/node cap")?;
  let op=v["op"].as_str().ok_or("unsupported predicate operator")?;
  if let Some(cmp)=Cmp::parse(op){fields(v,&["op","column","literal"])?;let col=t.col(&v["column"])?;return Ok(Self::Compare(cmp,col,Scalar::parse(&v["literal"],t.columns[col].kind)?))}
  match op{
   "is_null"|"is_not_null"=>{fields(v,&["op","column"])?;Ok(Self::NullCheck(op=="is_null",t.col(&v["column"])?))},
   "not"=>{fields(v,&["op","child"])?;Ok(Self::Not(Box::new(Self::parse(&v["child"],t,depth+1,n,false)?)))},
   "and"|"or"=>{fields(v,&["op","children"])?;let a=arr(&v["children"],"boolean arity")?;need((2..=8).contains(&a.len()),"boolean arity")?;let x=a.iter().map(|q|Self::parse(q,t,depth+1,n,false)).collect::<R<Vec<_>>>()?;Ok(if op=="and"{Self::And(x)}else{Self::Or(x)})},
   _=>Err("unsupported predicate operator".into())
  }
 }
 fn eval(&self,t:&Table,r:&Row)->R<(Option<bool>,Value)>{
  Ok(match self{
   Self::All=>(Some(true),json!({"op":"all_rows","value":true})),
   Self::Compare(c,col,v)=>{let b=r.cells[*col].value.compare(v)?.map(|o|c.eval(o));(b,json!({"op":c.name(),"cell":t.cref(r,*col),"literal":v.json(),"value":b}))},
   Self::NullCheck(yes,col)=>{let b=Some(r.cells[*col].value.null()==*yes);(b,json!({"op":if *yes{"is_null"}else{"is_not_null"},"cell":t.cref(r,*col),"value":b}))},
   Self::Not(x)=>{let(v,p)=x.eval(t,r)?;let b=v.map(|v|!v);(b,json!({"op":"not","value":b,"child":p}))},
   Self::And(xs)|Self::Or(xs)=>{let vals=xs.iter().map(|x|x.eval(t,r)).collect::<R<Vec<_>>>()?;let and=matches!(self,Self::And(_));let decisive=vals.iter().any(|(v,_)|*v==Some(!and));let unknown=vals.iter().any(|(v,_)|v.is_none());let b=if decisive{Some(!and)}else if unknown{None}else{Some(and)};let ps=vals.into_iter().map(|(_,p)|p).collect::<Vec<_>>();(b,json!({"op":if and{"and"}else{"or"},"value":b,"children":ps}))}
  })
 }
}
#[derive(Clone,Copy,Debug)]enum Agg{CountRows,CountNonNull,CountDistinct,Sum,Min,Max,Mean}
impl Agg{fn parse(v:&Value)->R<Self>{Ok(match v.as_str(){Some("count_rows")=>Self::CountRows,Some("count_nonnull")=>Self::CountNonNull,Some("count_distinct")=>Self::CountDistinct,Some("sum")=>Self::Sum,Some("min")=>Self::Min,Some("max")=>Self::Max,Some("mean")=>Self::Mean,_=>return Err("unsupported aggregate".into())})}fn name(self)->&'static str{match self{Self::CountRows=>"count_rows",Self::CountNonNull=>"count_nonnull",Self::CountDistinct=>"count_distinct",Self::Sum=>"sum",Self::Min=>"min",Self::Max=>"max",Self::Mean=>"mean"}}}
#[derive(Clone,Copy,Debug)]enum Direction{Min,Max}
impl Direction{fn parse(v:&Value)->R<Self>{match v.as_str(){Some("min")=>Ok(Self::Min),Some("max")=>Ok(Self::Max),_=>Err("invalid extrema key/direction".into())}}fn name(self)->&'static str{match self{Self::Min=>"min",Self::Max=>"max"}}fn better(self,o:Ordering)->bool{match self{Self::Min=>o==Ordering::Less,Self::Max=>o==Ordering::Greater}}}
#[derive(Clone,Debug)]enum Operation{Project{columns:Vec<usize>,distinct:bool},Extrema{columns:Vec<usize>,distinct:bool,key:usize,direction:Direction},Aggregate{function:Agg,column:Option<usize>}}
#[derive(Clone,Debug)]struct Plan{filter:Expr,operation:Operation,raw:Value}
impl Plan{
 fn parse(raw:&Value,t:&Table)->R<Self>{
  need(raw.is_object(),"malformed query")?;let op=raw["op"].as_str().ok_or("unsupported table operation")?;
  let projection=||->R<(Vec<usize>,bool)>{let a=arr(&raw["columns"],"invalid exact projection column inventory")?;need((1..=MAX_COLS).contains(&a.len()),"invalid exact projection column inventory")?;let mut seen=BTreeSet::new();let cs=a.iter().map(|c|{let i=t.col(c)?;need(seen.insert(i),"invalid exact projection column inventory")?;Ok(i)}).collect::<R<Vec<_>>>()?;Ok((cs,raw["distinct"].as_bool().ok_or("explicit bag/distinct required")?))};
  let operation=match op{
   "project"=>{fields(raw,&["op","where","columns","distinct"])?;let(columns,distinct)=projection()?;Operation::Project{columns,distinct}},
   "extrema"=>{fields(raw,&["op","where","columns","distinct","key","direction"])?;let(columns,distinct)=projection()?;Operation::Extrema{columns,distinct,key:t.col(&raw["key"])?,direction:Direction::parse(&raw["direction"])?}},
   "aggregate"=>{fields(raw,&["op","where","function","column"])?;let f=Agg::parse(&raw["function"])?;let column=if matches!(f,Agg::CountRows){need(raw["column"].is_null(),"row count has no value column")?;None}else{let c=t.col(&raw["column"])?;if matches!(f,Agg::Sum|Agg::Mean){need(t.columns[c].kind==Kind::Int,"sum/mean require exact integer column")?}Some(c)};Operation::Aggregate{function:f,column}},
   _=>return Err("unsupported table operation".into())
  };
  let filter=Expr::parse(&raw["where"],t,0,&mut 0,true)?;Ok(Self{filter,operation,raw:raw.clone()})
 }
}
fn extremum<'a>(vals:impl IntoIterator<Item=&'a Scalar>,dir:Direction)->R<Scalar>{let mut edge:Option<&Scalar>=None;for v in vals{if v.null(){continue}if let Some(e)=edge{if dir.better(v.compare(e)?.ok_or("unexpected null extremum")?){edge=Some(v)}}else{edge=Some(v)}}Ok(edge.cloned().unwrap_or(Scalar::Null))}
fn bag(rows:Vec<Vec<Value>>,distinct:bool)->R<Value>{let mut by=BTreeMap::<Vec<u8>,(Vec<Value>,usize)>::new();for row in rows{let key=canonical(&row)?;let (_,n)=by.entry(key).or_insert((row,0));*n=if distinct{1}else{n.checked_add(1).ok_or("bag multiplicity overflow")?};}Ok(json!({"kind":"bag","rows":by.into_values().map(|(row,n)|json!({"row":row,"multiplicity":n})).collect::<Vec<_>>() }))}
fn gcd(mut a:u64,mut b:u64)->u64{while b!=0{let r=a%b;a=b;b=r;}a}
fn rational(n:i64,d:usize)->R<Value>{need(d!=0,"zero denominator")?;let d=u64::try_from(d).map_err(|_|"denominator overflow")?;let g=gcd(n.unsigned_abs(),d);let g=i64::try_from(g).map_err(|_|"GCD overflow")?;let den=i64::try_from(d).map_err(|_|"denominator overflow")?;Ok(json!({"kind":"rational","value":{"numerator":n/g,"denominator":den/g}}))}
fn sum(vals:&[&Scalar])->R<i64>{vals.iter().try_fold(0i64,|acc,v|acc.checked_add(v.integer()?).ok_or("integer sum overflow".into()))}
fn row_ids(rs:&[&Row])->Vec<String>{rs.iter().map(|r|r.id.clone()).collect()}

/// Validates the complete typed toy snapshot and exact immutable query IR,
/// then executes one finite deterministic conditional model evaluation.
/// All filter outcomes/operands/rows/ties and source cells are retained.
pub fn execute(table:&Value,query:&Value)->R<Value>{let t=Table::parse(table)?;let p=Plan::parse(query,&t)?;execute_checked(&t,&p)}
fn execute_checked(t:&Table,p:&Plan)->R<Value>{
 let mut partition=vec![];let mut selected=vec![];
 for r in &t.rows{let(b,proof)=p.filter.eval(t,r)?;let yes=b==Some(true);partition.push(json!({"row_id":r.id,"predicate_value":b,"selected":yes,"predicate_proof":proof}));if yes{selected.push(r)}}
 let mut actual=selected.clone();let mut detail=Map::new();
 let result=match &p.operation{
  Operation::Project{columns,distinct}|Operation::Extrema{columns,distinct,..}=>{
   if let Operation::Extrema{key,direction,..}=&p.operation{
    let edge=extremum(selected.iter().map(|r|&r.cells[*key].value),*direction)?;
    actual=selected.iter().copied().filter(|r|!edge.null()&&r.cells[*key].value==edge).collect();
    detail.insert("key".into(),json!(t.columns[*key].id));detail.insert("direction".into(),json!(direction.name()));detail.insert("extremum".into(),edge.json());
    detail.insert("complete_selected_key_cells".into(),json!(selected.iter().map(|r|t.cref(r,*key)).collect::<Vec<_>>()));detail.insert("all_tied_row_ids".into(),json!(row_ids(&actual)));detail.insert("nulls_excluded_from_comparison".into(),json!(true));
   }
   let rows=actual.iter().map(|r|columns.iter().map(|i|r.cells[*i].value.json()).collect::<Vec<_>>()).collect::<Vec<_>>();
   let refs=actual.iter().map(|r|json!({"row_id":r.id,"cells":columns.iter().map(|i|t.cref(r,*i)).collect::<Vec<_>>() })).collect::<Vec<_>>();
   detail.insert("projection_cells".into(),json!(refs));detail.insert("distinct".into(),json!(*distinct));bag(rows,*distinct)?
  },
  Operation::Aggregate{function,column}=>{
   let vals=column.map(|i|selected.iter().map(|r|&r.cells[i].value).collect::<Vec<_>>()).unwrap_or_default();let non=vals.iter().copied().filter(|v|!v.null()).collect::<Vec<_>>();
   let out=match function{
    Agg::CountRows=>Scalar::Int(selected.len()as i64).json(),Agg::CountNonNull=>Scalar::Int(non.len()as i64).json(),Agg::CountDistinct=>Scalar::Int(non.iter().collect::<BTreeSet<_>>().len()as i64).json(),
    Agg::Sum=>if non.is_empty(){Scalar::Null.json()}else{Scalar::Int(sum(&non)?).json()},Agg::Min=>extremum(non.iter().copied(),Direction::Min)?.json(),Agg::Max=>extremum(non.iter().copied(),Direction::Max)?.json(),Agg::Mean=>if non.is_empty(){Scalar::Null.json()}else{rational(sum(&non)?,non.len())?}
   };
   let refs=column.map(|i|selected.iter().map(|r|t.cref(r,i)).collect::<Vec<_>>()).unwrap_or_default();
   detail.insert("function".into(),json!(function.name()));detail.insert("column".into(),json!(column.map(|i|&t.columns[i].id)));detail.insert("complete_operand_cells".into(),json!(refs));detail.insert("null_operand_count".into(),json!(vals.len()-non.len()));detail.insert("non_null_operand_count".into(),json!(non.len()));detail.insert("complete_selected_row_ids".into(),json!(row_ids(&selected)));json!({"kind":"scalar","value":out})
  }
 };
 let mut receipt=json!({"schema":RECEIPT_SCHEMA,"status":"conditional_snapshot_result","table_sha256":t.sha256,"source":t.source,"query":p.raw,
  "complete_row_inventory":t.rows.iter().map(|r|&r.id).collect::<Vec<_>>(),"complete_column_inventory":t.columns.iter().map(|c|&c.id).collect::<Vec<_>>(),"complete_predicate_partition":partition,
  "selected_row_ids":row_ids(&selected),"result_row_ids":row_ids(&actual),"operation_proof":detail,"result":result,"world_truth_attested":false,"human_semantics_acquired":false,"writes":0});
 receipt["receipt_sha256"]=json!(digest(&receipt)?);
 need(canonical(&receipt)?.len()<=MAX_RECEIPT_BYTES,"complete receipt byte cap")?;Ok(receipt)
}
pub fn verify(t:&Value,q:&Value,provided:&Value)->R<Value>{
 need(canonical(provided)?.len()<=MAX_RECEIPT_BYTES,"complete verification byte cap")?;
 let expected=execute(t,q)?;need(*provided==expected,"stale, malformed, tampered, or incomplete exact table receipt")?;
 Ok(json!({"status":"verified_exact_current_conditional_snapshot_proof","receipt_sha256":provided["receipt_sha256"],"world_truth_attested":false}))
}
pub fn attempt(t:&Value,q:&Value)->Value{match execute(t,q){Ok(v)=>v,Err(e)=>json!({"schema":RECEIPT_SCHEMA,"status":"abstain_unsupported_or_incomplete","reason":e,"result":null,"world_truth_attested":false,"human_semantics_acquired":false,"writes":0})}}
#[cfg(test)]mod tests{
 use super::*;
 fn table(rows:Vec<[Value;2]>)->Value{
  let cols=json!([{"id":"num","type":"int","source_locator":"toy/header/0"},{"id":"tag","type":"text","source_locator":"toy/header/1"}]);
  let rs=rows.into_iter().enumerate().map(|(i,r)|json!({"id":format!("row-{i}"),"cells":{"num":{"value":r[0],"source_locator":format!("toy/{i}/0")},"tag":{"value":r[1],"source_locator":format!("toy/{i}/1")}}})).collect::<Vec<_>>();
  json!({"schema":TABLE_SCHEMA,"source":{"table_id":"toy-table","source_group_id":"authored-only","asset_sha256":"a".repeat(64),"rights_status":"authored_synthetic_only","source_scope":"conditional_snapshot_only","scope_complete":true},"columns":cols,"rows":rs})
 }
 fn int(n:i64)->Value{Scalar::Int(n).json()}fn txt(s:&str)->Value{Scalar::Text(s.into()).json()}fn null()->Value{Scalar::Null.json()}
 fn agg(f:&str,col:Option<&str>,filter:Value)->Value{json!({"op":"aggregate","where":filter,"function":f,"column":col})}
 fn cmp(op:&str,col:&str,literal:Value)->Value{json!({"op":op,"column":col,"literal":literal})}
 fn proj(column:&str,distinct:bool,filter:Value)->Value{json!({"op":"project","where":filter,"columns":[column],"distinct":distinct})}
 fn scalar_result(t:&Value,q:Value)->Value{execute(t,&q).unwrap()["result"]["value"].clone()}
 #[test]fn strict_transport_refuses_duplicate_float_and_trailing(){
  assert!(parse_strict(br#"{"a":{"b":1,"b":2}}"#).is_err());assert!(parse_strict(br#"{"a":1.0}"#).is_err());assert!(parse_strict(b"{} {} ").is_err());assert_eq!(parse_strict(br#"{"a":[1,null,true]}"#).unwrap(),json!({"a":[1,null,true]}));
 }
 #[test]fn exact_source_cell_and_typed_value_controls(){
  let t=table(vec![[null(),txt("é")],[int(1),null()]]);let q=agg("count_rows",None,Value::Null);
  assert_eq!(scalar_result(&t,q.clone()),int(2));
  let mut b=t.clone();b["rows"][0]["cells"].as_object_mut().unwrap().remove("num");assert!(execute(&b,&q).is_err());
  let mut b=t.clone();b["source"]["scope_complete"]=json!(false);assert!(execute(&b,&q).is_err());
  let mut b=t.clone();b["source"]["rights_status"]=json!("caller_says_licensed");assert!(execute(&b,&q).is_err());
  let mut b=t.clone();b["rows"][0]["cells"]["num"]["value"]=json!({"kind":"int","value":true});assert!(execute(&b,&q).is_err());
  let mut b=t.clone();b["rows"][0]["cells"]["num"]["value"]=int(MAX_INT+1);assert!(execute(&b,&q).is_err());
  let mut b=t.clone();b["rows"][1]["cells"]["num"]["source_locator"]=b["rows"][0]["cells"]["num"]["source_locator"].clone();assert!(execute(&b,&q).is_err());
  let mut b=t.clone();b["rows"][0]["cells"]["tag"]["value"]=txt("x\u{85}");assert!(execute(&b,&q).is_err());
  assert!(valid_date("2000-02-29"));assert!(!valid_date("1900-02-29"));assert!(!valid_date("0000-01-01"));assert!(!valid_date("2024-2-29"));assert!(!valid_date("2024-04-31"));
 }
 #[test]fn kleene_unknown_and_all_complete_predicate_proofs(){
  let t=table(vec![[null(),txt("a")],[int(0),txt("b")],[int(1),txt("a")]]);
  let q=agg("count_rows",None,json!({"op":"not","child":cmp("eq","num",null())}));let r=execute(&t,&q).unwrap();assert_eq!(r["result"]["value"],int(0));assert_eq!(r["complete_predicate_partition"].as_array().unwrap().len(),3);assert!(r["complete_predicate_partition"].as_array().unwrap().iter().all(|p|p["predicate_value"].is_null()));
  let q=agg("count_rows",None,json!({"op":"and","children":[cmp("gt","num",int(0)),cmp("eq","tag",txt("z"))]}));let r=execute(&t,&q).unwrap();assert_eq!(r["result"]["value"],int(0));assert_eq!(r["complete_predicate_partition"][0]["predicate_value"],false);assert_eq!(r["complete_predicate_partition"][0]["predicate_proof"]["children"].as_array().unwrap().len(),2);
  let q=agg("count_rows",None,json!({"op":"or","children":[cmp("gt","num",int(0)),cmp("eq","tag",txt("a"))]}));let r=execute(&t,&q).unwrap();assert_eq!(r["result"]["value"],int(2));assert_eq!(r["complete_predicate_partition"][0]["predicate_value"],true);
 }
 #[test]fn typed_bags_all_ties_exact_aggregate_and_empty(){
  let t=table(vec![[int(2),txt("a")],[int(2),txt("a")],[null(),txt("z")],[int(-3),null()]]);
  let q=json!({"op":"extrema","where":null,"columns":["tag"],"distinct":false,"key":"num","direction":"max"});let r=execute(&t,&q).unwrap();assert_eq!(r["result"],json!({"kind":"bag","rows":[{"row":[txt("a")],"multiplicity":2}]}));assert_eq!(r["operation_proof"]["all_tied_row_ids"],json!(["row-0","row-1"]));assert_eq!(r["operation_proof"]["complete_selected_key_cells"].as_array().unwrap().len(),4);
  let p=execute(&t,&proj("tag",true,Value::Null)).unwrap();assert!(p["result"]["rows"].as_array().unwrap().iter().all(|r|r["multiplicity"]==1));assert_eq!(p["result"]["rows"].as_array().unwrap().len(),3);
  assert_eq!(scalar_result(&t,agg("count_rows",None,Value::Null)),int(4));assert_eq!(scalar_result(&t,agg("count_nonnull",Some("num"),Value::Null)),int(3));assert_eq!(scalar_result(&t,agg("count_distinct",Some("num"),Value::Null)),int(2));assert_eq!(scalar_result(&t,agg("sum",Some("num"),Value::Null)),int(1));assert_eq!(scalar_result(&t,agg("mean",Some("num"),Value::Null)),json!({"kind":"rational","value":{"numerator":1,"denominator":3}}));
  let empty=table(vec![]);assert_eq!(scalar_result(&empty,agg("count_rows",None,Value::Null)),int(0));assert_eq!(scalar_result(&empty,agg("sum",Some("num"),Value::Null)),null());assert_eq!(scalar_result(&empty,agg("mean",Some("num"),Value::Null)),null());
  assert_eq!(scalar_result(&table(vec![[int(-2),null()],[int(-3),null()]]),agg("mean",Some("num"),Value::Null)),json!({"kind":"rational","value":{"numerator":-5,"denominator":2}}));
 }
 #[test]fn fixed_bounds_refuse_without_result(){
  let t=table((0..=MAX_ROWS).map(|_|[int(1),txt("a")]).collect());let q=agg("count_rows",None,Value::Null);assert_eq!(attempt(&t,&q)["result"],Value::Null);
  let t=table(vec![[int(1),txt("a")]]);let mut filter=cmp("eq","num",int(1));for _ in 0..=MAX_DEPTH{filter=json!({"op":"not","child":filter});}assert!(execute(&t,&agg("count_rows",None,filter)).is_err());
  let node=cmp("eq","num",int(1));let child=json!({"op":"and","children":vec![node;8]});let filter=json!({"op":"and","children":vec![child;8]});assert!(execute(&t,&agg("count_rows",None,filter)).is_err());
  assert!(execute(&t,&json!({"op":"aggregate","function":"count_rows","column":null})).is_err());assert!(execute(&t,&json!({"op":"raw_sql","sql":"SELECT * FROM t"})).is_err());
 }
 #[test]fn exact_proof_tamper_and_same_answer_stale(){
  let t=table(vec![[int(1),txt("a")],[null(),txt("b")]]);let q=agg("count_rows",None,Value::Null);let r=execute(&t,&q).unwrap();assert!(verify(&t,&q,&r).is_ok());
  let mut evil=r.clone();evil["complete_predicate_partition"].as_array_mut().unwrap().pop();evil.as_object_mut().unwrap().remove("receipt_sha256");evil["receipt_sha256"]=json!(digest(&evil).unwrap());assert!(verify(&t,&q,&evil).is_err());
  let mut changed=t.clone();changed["rows"][0]["cells"]["tag"]["value"]=txt("changed");assert_eq!(execute(&changed,&q).unwrap()["result"],r["result"]);assert!(verify(&changed,&q,&r).is_err());
 }
}
