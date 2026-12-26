//! Additive authored-fixture-only persistent acquisition. No live A8 world
//! projection, corpus import, human English authority or unified dispatch.
use super::{Store,Book,Record,Res,sha,rec,insert};
use super::{a12_role_core as role,a12_finite_core as finite,a12_finite_verify as verify};
use role::{Root,Experiment,Measurement,Learning,Model,Key,Program,Truth,TypedId,Kind};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::BTreeMap;
const PREFIX:&str="a12-role-authored:";
const MAX_BYTES:usize=2*1024*1024;
const MAX_WORK:usize=250_000;
const CONTRACT:&str="caller_attested_authored_fixture_only";
fn need(b:bool,e:&str)->Res<()>{if b{Ok(())}else{Err(e.into())}}
fn id(x:&str)->bool{!x.is_empty()&&x.len()<=64&&x.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'||b==b'-'||b==b'.')}
fn key(id:&str)->String{format!("{PREFIX}{id}")}
fn child(k:&str,n:usize)->String{format!("{k}:m:{n:08}")}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Start {root:Value,pool:Vec<Value>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {teacher:Teacher,measurement:Measurement,prior_learning_sha256:String,selected_model_checks:Vec<Value>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Teacher {id:String,experiment:usize,label:Option<bool>,scope:role::ScopePin,experiment_sha256:String,root_sha256:String,supersedes:Option<String>,authored_source:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Saved {external_generation:String,input:Start,root:Root,pool:Vec<Experiment>}
fn put(v:&mut Value,k:&str,x:Value)->Res<()>{let o=v.as_object_mut().ok_or("expected exact object")?;need(!o.contains_key(k),"caller supplied adapter-owned provenance pin")?;o.insert(k.into(),x);Ok(())}
fn seal_root(v:&Value)->Res<Root>{
 let mut a=v.clone();let cs=a.get_mut("concepts").and_then(Value::as_array_mut).ok_or("missing concepts")?;
 for c in cs{let h=sha(c)?;put(c,"definition_pin",json!(h))?}
 let rp=sha(&a["concepts"])?;let fp=sha(&json!({"frame":a["frame"],"slot_sorts":a["slot_sorts"]}))?;
 put(&mut a,"registry_pin",json!(rp))?;put(&mut a,"frame_pin",json!(fp))?;
 let r:Root=serde_json::from_value(a)?;role::enumerate(&r)?;Ok(r)
}
pub(super) fn seal_ex(v:&Value,r:&Root)->Res<Experiment>{
 let mut a=v.clone();let s=a.get_mut("scene").ok_or("missing scene")?;
 let raw_scene=s.clone();let raw_scope=s.get("scope").ok_or("missing scope")?.clone();
 let h=sha(&raw_scene)?;let j=sha(&json!({"scope":raw_scope,"scene_sha256":h}))?;
 let scope=s.get_mut("scope").ok_or("missing scope")?;
 put(scope,"artifact_sha256",json!(h))?;put(scope,"revision_sha256",json!(j))?;
 put(s,"registry_pin",json!(r.registry_pin))?;
 for f in ["domains","event_domains","facts"]{
  let rows=s.get_mut(f).and_then(Value::as_array_mut).ok_or("missing scene census")?;
  for row in rows{let h=sha(&json!({"raw_scene_sha256":h,"kind":f,"row":row}))?;put(row,if f=="facts"{"witness_sha256"}else{"coverage_sha256"},json!(h))?}
 }
 Ok(serde_json::from_value(a)?)
}
fn saved(input:Start,external:String,w:&mut usize)->Res<Saved>{
 let root=seal_root(&input.root)?;let pool=input.pool.iter().map(|x|seal_ex(x,&root)).collect::<Res<Vec<_>>>()?;
 // Exact pure replay validates the complete bounded candidate/pool census.
 let l=role::replay(&root,&pool,&[])?;add_work(w,l.work)?;
 // Pool qualification must check all admitted models against the actual IR.
 let all=(0..l.inventory.models.len()).collect::<Vec<_>>();
 for ex in &pool{let rows=checks(&root,&l.inventory.models,&all,ex,&external,w)?;drop(rows);}
 Ok(Saved{external_generation:external,input,root,pool})
}
fn cterm(t:&TypedId)->Value{json!({"kind":"const","sort":t.sort,"id":t.id})}
/// Lossless local snapshot projection: role predicates use an explicit event
/// sort per concept, separate identities never pooled by construction.
pub(super) fn ir_request(r:&Root,m:&Model,ex:&Experiment)->Res<Value>{
 let mut domains=BTreeMap::<String,Value>::new();for d in &ex.scene.domains{domains.insert(d.sort.clone(),json!({"members":d.members,"complete":d.complete}));}
 let mut event_sorts=BTreeMap::new();let mut relation_ids=BTreeMap::<(String,usize),String>::new();let mut signatures=vec![];
 for(i,c)in r.concepts.iter().enumerate(){
  if c.kind==Kind::Direct{
   let rel=format!("direct{i}");relation_ids.insert((c.id.clone(),0),rel.clone());
   signatures.push(json!({"id":rel,"arguments":c.roles.iter().enumerate().map(|(j,x)|json!({"position":j,"sort":x.sort,"role":x.id})).collect::<Vec<_>>()}));
  }else{
   let es=format!("a12event{i}");need(!domains.contains_key(&es),"event sort collision")?;
   let e=ex.scene.event_domains.iter().find(|x|x.concept==c.id).ok_or("missing event domain")?;
   domains.insert(es.clone(),json!({"members":e.event_ids,"complete":e.complete}));event_sorts.insert(c.id.clone(),es.clone());
   for(j,x)in c.roles.iter().enumerate(){let rel=format!("event{i}role{j}");relation_ids.insert((c.id.clone(),j),rel.clone());
    signatures.push(json!({"id":rel,"arguments":[{"position":0,"sort":es,"role":"event_identity"},{"position":1,"sort":x.sort,"role":"role_member"}]}));}
  }
 }
 let mut observations=vec![];
 for f in &ex.scene.facts{
  let(rel,args)=match &f.key{
   Key::Direct{concept,args}=>(relation_ids[&(concept.clone(),0)].clone(),args.iter().map(|x|x.id.clone()).collect::<Vec<_>>()),
   Key::EventRole{concept,event,position,member}=>(relation_ids[&(concept.clone(),*position)].clone(),vec![event.clone(),member.id.clone()]),
  };
  observations.push(json!({"atom":{"relation":rel,"args":args},"truth":f.truth,"extent":if f.truth{"witnessed_positive"}else{"declared_complete_negative"}}));
 }
 let args=m.ordered_slots.iter().map(|i|cterm(&ex.slots[*i])).collect::<Vec<_>>();
 let formula=if m.program==Program::Direct{json!({"op":"atom","relation":relation_ids[&(m.concept.clone(),0)],"args":args})}else{
  let es=&event_sorts[&m.concept];
  let atoms=args.iter().enumerate().map(|(j,a)|json!({"op":"atom","relation":relation_ids[&(m.concept.clone(),j)],"args":[{"kind":"var","binder":if m.program==Program::SameEvent{0}else{j}},a]})).collect::<Vec<_>>();
  if m.program==Program::SameEvent{json!({"op":"exists","binder":0,"sort":es,"body":{"op":"and","items":atoms}})}
  else{json!({"op":"and","items":atoms.into_iter().enumerate().map(|(j,a)|json!({"op":"exists","binder":j,"sort":es,"body":a})).collect::<Vec<_>>()})}
 };
 Ok(json!({"schema":"idea-a12-finite-request-v1","snapshot":{"schema":"idea-a12-authored-typed-snapshot-v1","scope_contract":CONTRACT,"world_id":ex.scene.scope.world,"extent_id":ex.scene.scope.extent,"revision":ex.scene.scope.revision,"domains":domains,"signatures":signatures,"observations":observations},"formula":formula}))
}
fn add_work(w:&mut usize,x:usize)->Res<()>{*w=w.checked_add(x).ok_or("work overflow")?;need(*w<=MAX_WORK,"aggregate role/IR work cap")}
fn checks(r:&Root,models:&[Model],indices:&[usize],ex:&Experiment,generation:&str,w:&mut usize)->Res<Vec<Value>>{
 let mut rows=vec![];for i in indices{
  let m=models.get(*i).ok_or("model index outside complete census")?;
  let(t,n)=role::adapter_truth(r,m,ex)?;add_work(w,n)?;
  let q=ir_request(r,m,ex)?;let ans=finite::evaluate(&q,generation)?;
  let n=ans["proof"]["evaluation_work"].as_u64().unwrap_or(0) as usize;
  // Charge actual evaluation + independent verifier relation/grounding work.
  add_work(w,n.checked_mul(2).ok_or("work overflow")?.max(1))?;
  verify::verify(&q,generation,&ans)?;
  let want=match t{Truth::True=>Some(true),Truth::False=>Some(false),Truth::Unknown=>None};
  let got=ans["answer"].as_bool();
  need(want==got,"role/IR projection not lossless or typed IR refused")?;
  need(ans.get("status").and_then(Value::as_str).is_some_and(|s|matches!(s,"conditional_true"|"conditional_false"|"abstain_unresolved_evidence"|"abstain_conflicting_evidence"|"abstain_incomplete_domain")),"typed IR unsupported/capped")?;
  rows.push(json!({"raw_model_index":i,"model":m,"truth":t,"request":q,"finite_receipt":ans}));
 }
 Ok(rows)
}
fn root_record(s:&Saved)->Res<Record>{Ok(rec("IdeaA12AuthoredRoleInquiry",serde_json::to_value(s)?,&[]))}
fn entry_record(k:&str,i:usize,e:&Entry,history:&[Entry])->Res<Record>{
 let mut links=BTreeMap::new();links.insert("AUTHORED_INQUIRY".into(),k.into());
 if i>0{links.insert("PREVIOUS".into(),child(k,i-1));}
 if let Some(old)=&e.teacher.supersedes{let n=history.iter().position(|x|&x.teacher.id==old).ok_or("unknown predecessor")?;links.insert("SUPERSEDES_MEASUREMENT".into(),child(k,n));}
 Ok(Record{kind:"IdeaA12AuthoredRoleMeasurement".into(),value:serde_json::to_value(e)?,links})
}
fn learn(s:&Saved,events:&[Entry])->Res<Learning>{Ok(role::replay(&s.root,&s.pool,&events.iter().map(|x|x.measurement.clone()).collect::<Vec<_>>())?)}
fn make_entry(s:&Saved,history:&[Entry],t:Teacher,w:&mut usize)->Res<Entry>{
 need(id(&t.id)&&t.authored_source=="independent_authored_fixture_teacher","invalid authored teacher contract")?;
 let ex=s.pool.get(t.experiment).ok_or("teacher index outside pool")?;
 need(t.root_sha256==sha(&s.root)?&&t.experiment_sha256==sha(ex)?&&t.scope==ex.scene.scope,"teacher does not bind exact root/pool/scene")?;
 let prior=learn(s,history)?;add_work(w,prior.work)?;
 let m=Measurement{id:t.id.clone(),experiment:t.experiment,scope:t.scope.clone(),label:t.label,teacher_sha256:sha(&t)?,supersedes:t.supersedes.clone()};
 let mut hs=history.iter().map(|e|e.measurement.clone()).collect::<Vec<_>>();hs.push(m.clone());
 let fresh=role::replay(&s.root,&s.pool,&hs)?;add_work(w,fresh.work)?;
 // Independent finite checker for all models, not only surviving models.
 let all=(0..prior.inventory.models.len()).collect::<Vec<_>>();
 let cs=checks(&s.root,&prior.inventory.models,&all,ex,&s.external_generation,w)?;
 Ok(Entry{teacher:t,measurement:m,prior_learning_sha256:sha(&prior)?,selected_model_checks:cs})
}
fn envelope(op:&str,g:&str,id:&str,payload:Value,writes:usize)->Res<Value>{
 let mut v=json!({"schema":"idea-a12-authored-role-receipt-v1","op":op,"generation_sha256":g,"inquiry_id":id,"scope_contract":CONTRACT,"world_commitment":false,"live_observations_persisted":false,"authored_fixture_records_persisted":true,"human_semantics_acquired":false,"payload":payload,"writes":writes});
 let h=sha(&v)?;v["receipt_sha256"]=json!(h);need(serde_json::to_vec(&v)?.len()<=MAX_BYTES,"role receipt byte cap")?;Ok(v)
}
impl Store{
 fn role_external_generation(&self)->Res<String>{
  // Conservative staleness: *any* external mutation invalidates this local
  // authored root; own independently namespaced records do not.
  let b=self.book.iter().filter(|(k,_)|!k.starts_with(PREFIX)).collect::<BTreeMap<_,_>>();
  sha(&b)
 }
 fn role_load(&self,id:&str,w:&mut usize)->Res<(Saved,Vec<Entry>)>{
  let k=key(id);let rr=self.book.get(&k).ok_or("unknown authored role root")?;
  let s:Saved=serde_json::from_value(rr.value.clone())?;
  need(s.external_generation==self.role_external_generation()?,"authored role dependency generation stale")?;
  let rebuilt=saved(s.input.clone(),s.external_generation.clone(),w)?;
  need(*rr==root_record(&rebuilt)?&&s.root.id==id,"root/registry/frame/pool provenance mismatch")?;
  let mut history=vec![];let p=format!("{k}:");
  for (i,(x,rr)) in self.book.range(p.clone()..).take_while(|(x,_)|x.starts_with(&p)).enumerate(){
   need(i<role::MAX_HISTORY&&*x==child(&k,i),"role history key/census mismatch")?;
   let e:Entry=serde_json::from_value(rr.value.clone())?;
   let expected=make_entry(&s,&history,e.teacher.clone(),w)?;
   need(*rr==entry_record(&k,i,&expected,&history)?,"measurement/projection/provenance replay mismatch")?;
   history.push(e);
  }
  Ok((s,history))
 }
 /// Mutating operations must open the physically writable Store. Reads must
 /// open read-only, with existing cooperative lock and generation CAS.
 pub fn a12_role_generation(&self)->Res<Value>{self.question_require_readonly()?;Ok(json!({"schema":"idea-a12-authored-role-generation-v1","generation_sha256":self.question_book_digest()?.0,"external_generation_sha256":self.role_external_generation()?,"records":self.book.len(),"writes":0}))}
 pub fn a12_role_dispatch(&mut self,req:Value)->Res<Value>{
  #[derive(Deserialize)]#[serde(deny_unknown_fields)]struct Req{op:String,generation_sha256:String,id:String,payload:Value}
  need(serde_json::to_vec(&req)?.len()<=MAX_BYTES,"role request byte cap")?;
  let q:Req=serde_json::from_value(req)?;need(id(&q.id),"invalid role inquiry ID")?;
  let before=self.question_book_digest()?.0;need(before==q.generation_sha256,"role stale current generation")?;
  let mut w=0;let k=key(&q.id);
  if q.op=="start"{
   need(!self.read_only&&!self.book.contains_key(&k),"invalid role start/write state")?;
   let s=saved(serde_json::from_value(q.payload)?,self.role_external_generation()?,&mut w)?;need(s.root.id==q.id,"root ID mismatch")?;
   let l=learn(&s,&[])?;add_work(&mut w,l.work)?;
   let mut b=Book::new();insert(&mut b,k,root_record(&s)?)?;
   // Pre-simulate final generation and whole receipt size before append.
   let mut preview=self.book.clone();preview.extend(b.clone());let after=sha(&preview)?;
   let result=envelope("start",&after,&q.id,json!({"root":s.root,"pool":s.pool,"learning":l}),1)?;
   need(self.append(b)?==1,"unexpected role append count")?;need(self.question_book_digest()?.0==after,"role append digest mismatch")?;return Ok(result)
  }
  let (s,history)=self.role_load(&q.id,&mut w)?;
  if q.op=="measure"{
   need(!self.read_only&&history.len()<role::MAX_HISTORY,"invalid role measure/write state")?;
   let e=make_entry(&s,&history,serde_json::from_value(q.payload)?,&mut w)?;
   let mut b=Book::new();insert(&mut b,child(&k,history.len()),entry_record(&k,history.len(),&e,&history)?)?;
   let mut preview=self.book.clone();preview.extend(b.clone());let after=sha(&preview)?;
   let mut hs=history.clone();hs.push(e.clone());let l=learn(&s,&hs)?;add_work(&mut w,l.work)?;
   let result=envelope("measure",&after,&q.id,json!({"entry":e,"learning":l,"aggregate_work":w}),1)?;
   need(self.append(b)?==1,"unexpected role measure append count")?;need(self.question_book_digest()?.0==after,"role append digest mismatch")?;return Ok(result)
  }
  self.question_require_readonly()?;
  let l=learn(&s,&history)?;add_work(&mut w,l.work)?;
  if q.op=="status"||q.op=="next"{
   need(q.payload.is_null(),"status/next payload must be null")?;
   return envelope(&q.op,&before,&q.id,json!({"root":s.root,"learning":l,"next_experiment":l.next.map(|i|->Res<Value>{Ok(json!({"index":i,"experiment":s.pool[i],"experiment_sha256":sha(&s.pool[i])?}))}).transpose()?,"root_sha256":sha(&s.root)?,"aggregate_work":w}),0)
  }
  need(q.op=="apply"||q.op=="verify","unknown role operation")?;
  #[derive(Deserialize)]#[serde(deny_unknown_fields)]struct Verification{query:Value,receipt:Value}
  let (query,old)=if q.op=="verify"{let v:Verification=serde_json::from_value(q.payload)?;(v.query,Some(v.receipt))}else{(q.payload,None)};
  let ex=seal_ex(&query,&s.root)?;
  let h=history.iter().map(|e|e.measurement.clone()).collect::<Vec<_>>();
  let p=role::predict(&s.root,&s.pool,&h,&ex)?;add_work(&mut w,p.work)?;
  // Never supply a semantic answer if any admitted survivor fails finite
  // typed verification; all alternative identities are exposed.
  let indices=p.alternatives.iter().map(|(i,_)|*i).collect::<Vec<_>>();
  let c=checks(&s.root,&l.inventory.models,&indices,&ex,&before,&mut w)?;
  let actual=envelope("apply",&before,&q.id,json!({"query_sha256":sha(&ex)?,"root_sha256":sha(&s.root)?,"learning":l,"prediction":p,"typed_model_checks":c,"aggregate_work":w}),0)?;
  if let Some(old)=old{need(old==actual,"exact current role receipt mismatch")?;return Ok(json!({"schema":"idea-a12-authored-role-verified-v1","status":"verified_exact_current_authored_receipt","generation_sha256":before,"receipt_sha256":actual["receipt_sha256"],"world_commitment":false,"writes":0}))}
  Ok(actual)
 }
}
