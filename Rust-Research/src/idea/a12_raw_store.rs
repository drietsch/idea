//! Actual additive authored raw-text acquisition adapter. No old role roots
//! imported/activated, no corpus or external world claim. All raw hypotheses and
//! typed cells are rebuilt from immutable source/teacher records on every open.
use super::{Store,Book,Record,Res,sha,rec,insert};
use super::{a12_raw_core as raw,a12_role_core as role,a12_role_store as adapter,chart};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
const PREFIX:&str="a12-raw-authored:";
const CONTRACT:&str="caller_attested_authored_fixture_only";
const MAX_BYTES:usize=2*1024*1024;
fn need(x:bool,e:&str)->Res<()>{if x{Ok(())}else{Err(e.into())}}
fn key(id:&str)->String{format!("{PREFIX}{id}")}
fn child(k:&str,i:usize)->String{format!("{k}:m:{i:08}")}
fn id(x:&str)->bool{!x.is_empty()&&x.len()<=64&&x.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-'||b==b'_'||b==b'.')}
fn pin(x:&str)->bool{x.len()==64&&x.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
fn project(r:&role::Root,m:&role::Model,e:&role::Experiment)->Result<Value,String>{adapter::ir_request(r,m,e).map_err(|e|e.to_string())}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct RawPool{ text:String,scene_index:usize }
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct RawStart{ scope_contract:String, raw:Vec<String>, members:Vec<role::TypedId>, concepts:Vec<Value>, scenes:Vec<Value>, pool:Vec<RawPool> }
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct RawExtend{ scope_contract:String,parent:String,raw:Vec<String>,scenes:Vec<Value>,pool:Vec<RawPool> }
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
enum Input{Start(RawStart),Extend(RawExtend)}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct ParentPin{ parent_id:String, root_sha256:String, history_sha256:String, inventory_sha256:String, learning_sha256:String }
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct Saved{ id:String,external_generation:String,input:Input,parent:Option<ParentPin>,inventory_sha256:String,scene_sha256:String,pool_sha256:String,table_sha256:String,proof_cell_count:usize,raw_model_count:usize,raw_reference_count:usize,parent_raw_indices:Vec<usize>,prior_sha256:String }
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct Teacher{ id:String,experiment:usize,label:Option<bool>,scope:role::ScopePin,experiment_sha256:String,root_sha256:String,prior_learning_sha256:String,authored_source:String,supersedes:Option<String> }
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct Entry{ teacher:Teacher,measurement:raw::Measurement,prior_learning_sha256:String,learning_sha256:String }
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct QueryRequest{ text:String,scene:Value }
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct VerifyRequest{ query:QueryRequest,receipt:Value }
#[derive(Clone)]
struct Loaded{ saved:Saved,inventory:raw::Inventory,scenes:Vec<role::Scene>,pool:Vec<raw::PoolRow>,table:raw::Table,ok_scope:Vec<bool>,history:Vec<Entry>,learning:raw::Learning,prior:Vec<Value> }
fn exact_concepts(v:&[Value])->Res<(Vec<role::Concept>,String)>{
 let mut cs=vec![];for c in v{let mut d=c.clone();let h=sha(c)?;let o=d.as_object_mut().ok_or("concept object")?;need(!o.contains_key("definition_pin"),"caller supplied definition pin")?;o.insert("definition_pin".into(),json!(h));cs.push(d);}
 let p=sha(&cs)?;Ok((serde_json::from_value(json!(cs))?,p))
}
/// Initial raw lessons have no family IDs. Group by exact chart token length
/// in first-observed order, never by role/sense or gold grammatical category.
fn initial_families(raw:&[String])->Res<Vec<Vec<String>>>{
 need((2..=48).contains(&raw.len()),"raw lesson census")?;let mut groups:Vec<(usize,Vec<String>)>=vec![];
 for s in raw{let ts=chart::token_spans(s);let n=ts.as_array().ok_or("chart token list")?.len();if let Some(row)=groups.iter_mut().find(|r|r.0==n){row.1.push(s.clone())}else{groups.push((n,vec![s.clone()]));}}
 Ok(groups.into_iter().map(|(_,x)|x).collect())
}
fn first_frame(i:&raw::Inventory)->Res<&role::Root>{Ok(&i.families.first().and_then(|f|f.frames.first()).ok_or("no complete raw frame")?.root)}
fn scene(v:&Value,i:&raw::Inventory)->Res<role::Scene>{
 // The existing exact local seal derives all provenance pins itself. Dummy
 // typed slot tuple is adapter-owned, not a supplied query role/alias binding.
 let r=first_frame(i)?;let t=i.members.first().ok_or("empty alias scope")?;
 let e=adapter::seal_ex(&json!({"id":"raw-scene-seal","scene":v,"slots":[t,t]}),r)?;Ok(e.scene)
}
fn pool(input:&[RawPool],inv:&raw::Inventory,scenes:&[role::Scene],extension:bool)->Res<Vec<raw::PoolRow>>{
 let mut out=vec![];let mut used=BTreeSet::new();
 for p in input{need(p.scene_index<scenes.len(),"pool scene index")?;
 let fs=inv.families.iter().enumerate().filter(|(j,f)|(!extension||*j+1==inv.families.len())&&f.raw.contains(&p.text)).map(|(j,_)|j).collect::<Vec<_>>();
 need(fs.len()==1,"pool raw literal absent or ambiguous lesson membership")?;out.push(raw::PoolRow{family:fs[0],text:p.text.clone(),scene_index:p.scene_index});used.insert(p.scene_index);
 }
 need(used.len()==scenes.len(),"unreferenced source scene")?;Ok(out)
}
fn ok_scope(t:&raw::Table)->Res<Vec<bool>>{
 let n=t.raw_refs.first().ok_or("empty raw reference table")?.len();let mut result=vec![true;n];
 for row in &t.raw_refs{for(j,i)in row.iter().enumerate(){let s=t.cells.get(*i).ok_or("invalid cell reference")?.finite_receipt["status"].as_str().ok_or("finite proof outcome")?;result[j]&=matches!(s,"conditional_true"|"conditional_false"|"abstain_unresolved_evidence");}}
 Ok(result)
}
fn root_record(s:&Saved)->Res<Record>{
 let links=s.parent.as_ref().map(|p|BTreeMap::from([("AUTHORED_PARENT".into(),key(&p.parent_id))])).unwrap_or_default();
 Ok(Record{kind:"IdeaA12AuthoredRawInquiry".into(),value:serde_json::to_value(s)?,links})
}
fn history_sha(h:&[Entry])->Res<String>{sha(&h)}
fn entry_record(k:&str,i:usize,e:&Entry,h:&[Entry])->Res<Record>{let mut links=BTreeMap::from([("AUTHORED_INQUIRY".into(),k.into())]);
 if i>0{links.insert("PREVIOUS".into(),child(k,i-1));}
 if let Some(old)=&e.teacher.supersedes{let n=h.iter().position(|v|&v.teacher.id==old).ok_or("missing teacher predecessor")?;links.insert("SUPERSEDES_MEASUREMENT".into(),child(k,n));}
 Ok(Record{kind:"IdeaA12AuthoredRawMeasurement".into(),value:serde_json::to_value(e)?,links})
}
fn learn(x:&Loaded,h:&[Entry])->Res<raw::Learning>{Ok(raw::replay(&x.table,&h.iter().map(|e|e.measurement.clone()).collect::<Vec<_>>(),&x.ok_scope)?)}
fn experiment(x:&Loaded,j:usize)->Res<Value>{let p=x.pool.get(j).ok_or("experiment index")?;Ok(json!({"index":j,"text":p.text,"scene":x.scenes[p.scene_index],"scene_index":p.scene_index}))}
fn make_entry(x:&Loaded,h:&[Entry],t:Teacher)->Res<Entry>{
 need(id(&t.id)&&t.authored_source=="independent_authored_fixture_teacher","invalid authored teacher source/id")?;
 let p=x.pool.get(t.experiment).ok_or("teacher index outside pool")?;
 let prior=learn(x,h)?;let prior_hash=sha(&prior)?;
 need(t.scope==x.scenes[p.scene_index].scope&&t.experiment_sha256==sha(&experiment(x,t.experiment)?)?&&t.root_sha256==sha(&x.saved)?&&t.prior_learning_sha256==prior_hash,"teacher raw/scene/root/prior receipt mismatch")?;
 let m=raw::Measurement{id:t.id.clone(),pool_index:t.experiment,label:t.label,supersedes:t.supersedes.clone(),teacher_sha256:sha(&t)?,pool_sha256:x.table.pool_sha256.clone(),scene_sha256:x.table.scene_sha256.clone(),inventory_sha256:x.table.inventory_sha256.clone()};
 let mut mh=h.iter().map(|e|e.measurement.clone()).collect::<Vec<_>>();mh.push(m.clone());let after=raw::replay(&x.table,&mh,&x.ok_scope)?;
 Ok(Entry{teacher:t,measurement:m,prior_learning_sha256:prior_hash,learning_sha256:sha(&after)?})
}
fn envelope(op:&str,g:&str,id:&str,p:Value,writes:usize)->Res<Value>{
 let mut v=json!({"schema":"idea-a12-authored-raw-receipt-v1","op":op,"generation_sha256":g,"inquiry_id":id,"scope_contract":CONTRACT,"world_commitment":false,"live_observations_persisted":false,"human_semantics_acquired":false,"gold_syntax_supplied":false,"payload":p,"writes":writes});let h=sha(&v)?;v["receipt_sha256"]=json!(h);need(serde_json::to_vec(&v)?.len()<=MAX_BYTES,"raw receipt byte cap")?;Ok(v)
}
fn status(x:&Loaded)->Res<Value>{Ok(json!({"root_sha256":sha(&x.saved)?,"history_sha256":history_sha(&x.history)?,"learning_sha256":sha(&x.learning)?,"inventory_sha256":x.saved.inventory_sha256,"scene_sha256":x.saved.scene_sha256,"pool_sha256":x.saved.pool_sha256,"table_sha256":x.saved.table_sha256,"raw_model_count":x.saved.raw_model_count,"raw_reference_count":x.saved.raw_reference_count,"proof_cell_count":x.saved.proof_cell_count,"reference_work":x.table.reference_work,"proof_work":x.table.proof_work,"external_generation_sha256":x.saved.external_generation,"parent":x.saved.parent,"parent_raw_indices":x.saved.parent_raw_indices,"learning":x.learning,"next_experiment":x.learning.next.map(|j|experiment(x,j).and_then(|v|Ok(json!({"experiment":v,"experiment_sha256":sha(&v)?})))).transpose()?,"prior_sha256":x.saved.prior_sha256,"prior_absent_envelopes":x.prior}))}
impl Store{
 fn raw_external_generation(&self)->Res<String>{let b=self.book.iter().filter(|(k,_)|!k.starts_with(PREFIX)).collect::<BTreeMap<_,_>>();sha(&b)}
 /// Deliberate first-slice prior policy: existing A6/A7 registered sources are
 /// not a complete raw grammar, so require explicit absent-source envelopes;
 /// any registered prior or integrity error fails closed, no silent fallback.
 fn raw_prior(&self,text:&str)->Res<Value>{
  need(text.len()<=512,"raw byte budget")?;
  let chart=self.chart_parse(text)?;let syn=self.a7b_decode(text)?;let roles=self.a7f_decode(text)?;let scope=self.a7h_scope_propose(text)?;
  let reasons=[chart["reason"].as_str(),syn["reason"].as_str(),roles["reason"].as_str(),scope["reason"].as_str()];
  let absent=reasons==[Some("learned_chart_not_registered"),Some("ewt_syntax_not_registered"),Some("ewt_syntax_not_registered"),Some("syntax_prior_not_registered")];
  Ok(json!({"text":text,"a6_chart":chart,"a7b":syn,"a7f":roles,"a7h":scope,"eligible_closed_authored_prior_absence":absent,"asserted_world_fact":false}))
 }
 fn raw_rebuild(&self,id:&str,input:Input,depth:usize,seen:&mut BTreeSet<String>)->Res<Loaded>{
  need(depth<=2&&seen.insert(id.into()),"raw parent cycle/depth")?;let ext=self.raw_external_generation()?;
  let (inv,raw_scenes,raw_pool,parent,parent_raw_indices,extension)=match &input{
   Input::Start(s)=>{need(s.scope_contract==CONTRACT,"wrong authored raw scope")?;let(c,p)=exact_concepts(&s.concepts)?;let raw=initial_families(&s.raw)?;let i=raw::inventory(&raw,&s.members,&c,&p)?;(i,&s.scenes,&s.pool,None,vec![],false)},
   Input::Extend(e)=>{need(e.scope_contract==CONTRACT&&id!=e.parent&&crate_id(&e.parent),"invalid raw parent")?;let p=self.raw_load(&e.parent,depth+1,seen)?;let child=raw::extend(&p.inventory,&p.learning,&e.raw)?;
    let pp=ParentPin{parent_id:e.parent.clone(),root_sha256:sha(&p.saved)?,history_sha256:history_sha(&p.history)?,inventory_sha256:child.parent_inventory_sha256,learning_sha256:child.parent_learning_sha256};(child.inventory,&e.scenes,&e.pool,Some(pp),child.parent_indices,true)}
  };
  let seen_raw=inv.families.iter().flat_map(|f|f.raw.iter()).collect::<BTreeSet<_>>();let mut prior=vec![];for s in seen_raw{let v=self.raw_prior(s)?;need(v["eligible_closed_authored_prior_absence"]==true,"registered/incomplete prior outside authored raw slice")?;prior.push(v);}
  let scenes=raw_scenes.iter().map(|v|scene(v,&inv)).collect::<Res<Vec<_>>>()?;let pool=pool(raw_pool,&inv,&scenes,extension)?;
  let table=raw::table(&inv,&scenes,&pool,&ext,project)?;let ok_scope=ok_scope(&table)?;
  let learning=raw::replay(&table,&[],&ok_scope)?;
  let saved=Saved{id:id.into(),external_generation:ext,input,parent,inventory_sha256:table.inventory_sha256.clone(),scene_sha256:table.scene_sha256.clone(),pool_sha256:table.pool_sha256.clone(),table_sha256:sha(&table)?,proof_cell_count:table.cells.len(),raw_model_count:inv.hypotheses.len(),raw_reference_count:table.reference_work,parent_raw_indices,prior_sha256:sha(&prior)?};
  seen.remove(id);Ok(Loaded{saved,inventory:inv,scenes,pool,table,ok_scope,history:vec![],learning,prior})
 }
 fn raw_load(&self,id:&str,depth:usize,seen:&mut BTreeSet<String>)->Res<Loaded>{
  let k=key(id);let r=self.book.get(&k).ok_or("unknown authored raw root")?;let saved:Saved=serde_json::from_value(r.value.clone())?;
  need(saved.id==id&&saved.external_generation==self.raw_external_generation()?,"stale raw source generation")?;
  let mut x=self.raw_rebuild(id,saved.input,depth,seen)?;need(*r==root_record(&x.saved)?,"stale/corrupt raw root, parent or proof table")?;
  let p=format!("{k}:");for(i,(k2,v))in self.book.range(p.clone()..).take_while(|(k,_)|k.starts_with(&p)).enumerate(){need(i<64&&*k2==child(&k,i),"raw history census/order")?;
   let e:Entry=serde_json::from_value(v.value.clone())?;let actual=make_entry(&x,&x.history,e.teacher)?;need(*v==entry_record(&k,i,&actual,&x.history)?,"raw teacher/history replay mismatch")?;x.history.push(actual);
  }
  x.learning=learn(&x,&x.history)?;Ok(x)
 }
 fn raw_commit(&mut self,op:&str,id:&str,add:Book,p:Value)->Res<Value>{
  need(!self.read_only&&add.len()==1,"raw commit state/count")?;let mut preview=self.book.clone();preview.extend(add.clone());let after=sha(&preview)?;let receipt=envelope(op,&after,id,p,1)?;
  need(self.append(add)?==1,"raw append count")?;need(self.question_book_digest()?.0==after,"raw append generation mismatch")?;Ok(receipt)
 }
 pub fn a12_raw_generation(&self)->Res<Value>{self.question_require_readonly()?;Ok(json!({"schema":"idea-a12-authored-raw-generation-v1","generation_sha256":self.question_book_digest()?.0,"external_generation_sha256":self.raw_external_generation()?,"records":self.book.len(),"writes":0}))}
 fn raw_query(&self,id:&str,x:&Loaded,q:&QueryRequest,g:&str)->Res<Value>{
  let prior=self.raw_prior(&q.text)?;let s=scene(&q.scene,&x.inventory)?;
  let prediction=if prior["eligible_closed_authored_prior_absence"]==true{serde_json::to_value(raw::query(&x.inventory,&x.learning,&q.text,&s,g,project)?)?}else{json!({"status":"abstain_prior_outside_authored_slice","answer":null,"world_commitment":false})};
  envelope("apply",g,id,json!({"request_sha256":sha(q)?,"scene":s,"prior":prior,"root_sha256":sha(&x.saved)?,"history_sha256":history_sha(&x.history)?,"learning_sha256":sha(&x.learning)?,"prediction":prediction}),0)
 }
 pub fn a12_raw_dispatch(&mut self,req:Value)->Res<Value>{
  #[derive(Deserialize)]#[serde(deny_unknown_fields)]struct Req{op:String,generation_sha256:String,id:String,payload:Value}
  need(serde_json::to_vec(&req)?.len()<=MAX_BYTES,"raw request byte cap")?;let q:Req=serde_json::from_value(req)?;need(id(&q.id)&&pin(&q.generation_sha256),"raw ID/generation")?;
  let before=self.question_book_digest()?.0;need(before==q.generation_sha256,"stale raw current generation")?;let k=key(&q.id);
  if matches!(q.op.as_str(),"start"|"extend"){
   need(!self.read_only&&!self.book.contains_key(&k),"raw root write state")?;
   // This version never imports/activates old role roots; adding raw records would
   // deliberately stale them under their current conservative generation rule.
   need(!self.book.keys().any(|k|k.starts_with("a12-role-authored:")),"existing role root outside raw synthetic fixture generation")?;
   let input=if q.op=="start"{Input::Start(serde_json::from_value(q.payload)?)}else{Input::Extend(serde_json::from_value(q.payload)?)};
   let x=self.raw_rebuild(&q.id,input,0,&mut BTreeSet::new())?;let mut b=Book::new();insert(&mut b,k,root_record(&x.saved)?)?;
   return self.raw_commit(&q.op,&q.id,b,status(&x)?);
  }
  let mut x=self.raw_load(&q.id,0,&mut BTreeSet::new())?;
  if q.op=="measure"{
   need(!self.read_only&&x.history.len()<64,"raw measure state/history cap")?;let t:Teacher=serde_json::from_value(q.payload)?;let e=make_entry(&x,&x.history,t)?;
   let mut b=Book::new();insert(&mut b,child(&k,x.history.len()),entry_record(&k,x.history.len(),&e,&x.history)?)?;x.history.push(e.clone());x.learning=learn(&x,&x.history)?;
   return self.raw_commit("measure",&q.id,b,json!({"entry":e,"status":status(&x)?}));
  }
  self.question_require_readonly()?;
  if matches!(q.op.as_str(),"status"|"next"){need(q.payload.is_null(),"status/next exact null")?;return envelope(&q.op,&before,&q.id,status(&x)?,0)}
  if q.op=="audit-manifest"{need(q.payload.is_null(),"audit manifest exact null")?;
   return envelope(&q.op,&before,&q.id,json!({"status":status(&x)?,"saved":x.saved,"history":x.history,"inventory_meta":{"members":x.inventory.members,"registry_pin":x.inventory.registry_pin},"table_meta":{"generation":x.table.generation,"inventory_sha256":x.table.inventory_sha256,"scene_sha256":x.table.scene_sha256,"pool_sha256":x.table.pool_sha256,"reference_work":x.table.reference_work,"proof_work":x.table.proof_work},"counts":{"families":x.inventory.families.len(),"hypotheses":x.inventory.hypotheses.len(),"scenes":x.scenes.len(),"pool":x.pool.len(),"cells":x.table.cells.len(),"raw_refs":x.table.raw_refs.len()}}),0)
  }
  if q.op=="audit-chunk"{
   #[derive(Deserialize)]#[serde(deny_unknown_fields)]struct Chunk{section:String,offset:usize,count:usize,table_sha256:String}
   let c:Chunk=serde_json::from_value(q.payload)?;need(c.table_sha256==x.saved.table_sha256,"stale audit table")?;
   let(total,rows)=match c.section.as_str(){
    "families"=>chunk(&x.inventory.families,c.offset,c.count,3)?,"hypotheses"=>chunk(&x.inventory.hypotheses,c.offset,c.count,128)?,"scenes"=>chunk(&x.scenes,c.offset,c.count,4)?,"pool"=>chunk(&x.pool,c.offset,c.count,64)?,"cells"=>chunk(&x.table.cells,c.offset,c.count,8)?,"raw_refs"=>chunk(&x.table.raw_refs,c.offset,c.count,128)?,_=>return Err("unknown audit section".into())};
   return envelope(&q.op,&before,&q.id,json!({"table_sha256":c.table_sha256,"section":c.section,"offset":c.offset,"count":c.count,"total":total,"rows_sha256":sha(&rows)?,"rows":rows}),0)
  }
  if q.op=="apply"{return self.raw_query(&q.id,&x,&serde_json::from_value(q.payload)?,&before)}
  if q.op=="verify"{let v:VerifyRequest=serde_json::from_value(q.payload)?;let a=self.raw_query(&q.id,&x,&v.query,&before)?;need(v.receipt==a,"exact current raw receipt mismatch")?;return envelope("verify",&before,&q.id,json!({"status":"verified_exact_current_authored_raw_receipt","verified_receipt_sha256":a["receipt_sha256"]}),0)}
  if q.op=="apply-batch"{let qs:Vec<QueryRequest>=serde_json::from_value(q.payload)?;need((1..=12).contains(&qs.len()),"raw batch count")?;let mut rows=vec![];for v in qs{rows.push(self.raw_query(&q.id,&x,&v,&before)?);}return envelope(&q.op,&before,&q.id,json!({"rows":rows}),0)}
  Err("raw operation unknown".into())
 }
}
fn crate_id(s:&str)->bool{id(s)}
fn chunk<T:Serialize>(v:&[T],o:usize,n:usize,cap:usize)->Res<(usize,Value)>{let e=o.checked_add(n).ok_or("audit chunk overflow")?;need(n>0&&n<=cap&&e<=v.len(),"audit chunk bounds")?;Ok((v.len(),serde_json::to_value(&v[o..e])?))}
