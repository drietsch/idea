//! A16 R3a: immutable caller-attested authored frame capsules in the actual
//! committed Book/Grafeo Store. Exact R1 prefix replay, exact R2 conditional
//! reuse, historical activation invalidation. No A12 root merge, world
//! authority, chart-prior changes, or physical crash-atomicity claim.
use super::{Store,Res,Book,Record,sha,rec,insert,a16_frame_acquisition as r1};
use serde::Serialize;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},io::{self,Write}};
const P:&str="a16-persisted-frame:";
const RK:&str="IdeaA16PersistedFrameInquiry";
const TK:&str="IdeaA16PersistedSimulatorTrace";
const EK:&str="IdeaA16PersistedFrameExperiment";
const OK:&str="IdeaA16PersistedTeacherObservation";
const LK:&str="IdeaA16PersistedLearnedTransition";
const AK:&str="IdeaA16PersistedFrameActivation";
const CH:&str="source:phase33-chart";
const CONTRACT:&str="caller_attested_authored_simulator_trace_only";
const MAX_ROOTS:usize=4;
const MAX_POOL:usize=32;
const MAX_HISTORY:usize=16;
const MAX_ACTIVATIONS:usize=8;
const MAX_NS:usize=16*1024*1024;
const MAX_BOOK:usize=128*1024*1024;
const MAX_BOOK_RECORDS:usize=50_000;
const MAX_WIRE:usize=2*1024*1024;
const MAX_WORK:usize=250_000;
const MAX_CALLS:usize=32;
fn need(x:bool,e:&str)->Res<()>{if x{Ok(())}else{Err(e.into())}}
fn id(x:&str)->bool{!x.is_empty()&&x.len()<=64&&x.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'_'|b'-'|b'.'))}
fn pin(x:&str)->bool{x.len()==64&&x.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
fn st<'a>(v:&'a Value,k:&str)->Res<&'a str>{v[k].as_str().ok_or_else(||"A16 R3 required string field".into())}
fn n(v:&Value,k:&str)->Res<usize>{Ok(v[k].as_u64().ok_or("A16 R3 required integer field")?.try_into()?)}
fn ar<'a>(v:&'a Value,k:&str)->Res<&'a Vec<Value>>{v[k].as_array().ok_or_else(||"A16 R3 required array field".into())}
fn exact(v:&Value,keys:&[&str])->Res<()>{need(v.as_object().is_some_and(|o|o.len()==keys.len()&&keys.iter().all(|k|o.contains_key(*k))),"A16 R3 exact fields")}
fn raw_sha(x:&str)->String{format!("{:x}",Sha256::digest(x.as_bytes()))}
fn root(id:&str)->String{format!("{P}{id}")}
fn child(id:&str,f:&str,j:usize)->String{format!("{}:{f}{j:08}",root(id))}
fn trace_key(id:&str,h:&str)->String{format!("{}:trace:{h}",root(id))}
fn key_obs(id:&str,j:usize)->String{child(id,"obs:",j)}
fn key_trans(id:&str,j:usize)->String{child(id,"transition:",j)}
fn key_act(id:&str,j:usize)->String{child(id,"activation:",j)}
fn key_exp(id:&str,j:usize)->String{child(id,"experiment:",j)}
// Same sorted typed Book encoding as Store::question_book_digest(), checked
// streaming size avoids unbounded JSON allocation for base and preview pins.
struct DigestSink{hash:Sha256,bytes:usize,cap:usize}
impl Write for DigestSink{fn write(&mut self,b:&[u8])->io::Result<usize>{let n=self.bytes.checked_add(b.len()).ok_or_else(||io::Error::other("A16 R3 byte overflow"))?;if n>self.cap{return Err(io::Error::other("A16 R3 byte cap"))}self.bytes=n;self.hash.update(b);Ok(b.len())}fn flush(&mut self)->io::Result<()>{Ok(())}}
fn digest<T:Serialize>(v:&T,cap:usize)->Res<(String,usize)>{let mut w=DigestSink{hash:Sha256::new(),bytes:0,cap};serde_json::to_writer(&mut w,v)?;Ok((format!("{:x}",w.hash.finalize()),w.bytes))}
fn wire(v:&Value)->Res<()>{digest(v,MAX_WIRE)?;Ok(())}
fn scope(mut v:Value)->Value{
 v["scope_contract"]=json!(CONTRACT);v["external_teacher_authentication_claimed"]=json!(false);v["human_semantics_acquired"]=json!(false);v["world_commitment"]=json!(false);v["chart_activated"]=json!(false);v
}
fn record(kind:&str,v:Value,links:BTreeMap<String,String>)->Record{Record{kind:kind.into(),value:scope(v),links}}
fn rr(kind:&str,v:Value,links:&[(&str,&str)])->Record{rec(kind,scope(v),links)}
#[derive(Default,Debug)]struct Group{root:bool,traces:BTreeSet<String>,experiments:BTreeSet<usize>,obs:BTreeSet<usize>,trans:BTreeSet<usize>,acts:BTreeSet<usize>}
fn ordinal(x:&str)->Res<usize>{need(x.len()==8&&x.bytes().all(|b|b.is_ascii_digit()),"A16 R3 malformed ordinal")?;Ok(x.parse()?)}
fn contiguous(s:&BTreeSet<usize>)->bool{s.iter().copied().eq(0..s.len())}
fn namespace(book:&Book)->Res<BTreeMap<String,Group>>{
 need(book.len()<=MAX_BOOK_RECORDS,"A16 R3 Book record cap")?;
 let mut all=BTreeMap::<String,Group>::new();let mut local=BTreeMap::new();
 for(k,r)in book{
   need(!k.starts_with("a12-role-authored:")&&!k.starts_with("a12-raw-authored:")&&!r.kind.starts_with("IdeaA12AuthoredRole")&&!r.kind.starts_with("IdeaA12AuthoredRaw"),"A16 R3 incompatible A12 authored persistence root")?;
   let inside=k.starts_with(P);let kind=r.kind.starts_with("IdeaA16Persisted");need(inside==kind,"A16 R3 namespace/kind mismatch")?;if !inside{continue}
   local.insert(k,r);
   let parts=k[P.len()..].split(':').collect::<Vec<_>>();let name=parts.first().copied().ok_or("A16 R3 namespace key")?;need(id(name),"A16 R3 invalid root ID")?;
   let g=all.entry(name.into()).or_default();let rk=root(name);
   let good=match parts.as_slice(){
      [_]=>{let old=g.root;g.root=true;!old&&r.kind==RK&&r.links==BTreeMap::from([("CHART_PRIOR".into(),CH.into())])},
      [_,"trace",h]=>r.kind==TK&&pin(h)&&g.traces.insert((*h).into()),
      [_,"experiment",i]=>r.kind==EK&&g.experiments.insert(ordinal(i)?),
      [_,"obs",i]=>r.kind==OK&&g.obs.insert(ordinal(i)?),
      [_,"transition",i]=>r.kind==LK&&g.trans.insert(ordinal(i)?),
      [_,"activation",i]=>r.kind==AK&&g.acts.insert(ordinal(i)?),
      _=>false};need(good,"A16 R3 unexpected record kind/key/census")?;
   if parts.len()>1{need(r.links.get("FRAME_INQUIRY")==Some(&rk)&&r.links.values().all(|v|v==&rk||v.starts_with(&format!("{rk}:"))),"A16 R3 orphan or cross-root link")?;}
 }
 need(all.len()<=MAX_ROOTS,"A16 R3 root cap")?;digest(&local,MAX_NS)?;
 for (name,g) in &all{need(g.root&&!g.experiments.is_empty()&&g.experiments.len()<=MAX_POOL&&g.traces.len()<=g.experiments.len()&&!g.traces.is_empty()&&g.obs.len()<=MAX_HISTORY&&g.obs==g.trans&&g.acts.len()<=MAX_ACTIVATIONS&&contiguous(&g.experiments)&&contiguous(&g.obs)&&contiguous(&g.acts),"A16 R3 incomplete/orphan namespace ordinal census")?;validate_shapes(book,name,g)?;}
 Ok(all)
}
#[derive(Clone,Debug,PartialEq,Eq)]struct Pins{external:String,chart_record:String,grammar:String,chart:String}
impl Store{
 // Generic Store verifies committed physical edge sets. For the new namespace
 // additionally verify exact committed typed-node/edge multiplicity; duplicate
 // physical commit/contains rows or two identical edges must fail closed.
 // Uncommitted orphan work is not selected by this committed-view audit.
 fn a16_r3_physical_census(&self)->Res<()> {
  let local=self.book.iter().filter(|(k,_)|k.starts_with(P)).map(|(k,r)|->Res<(String,(u64,String))>{let x=self.ids.get(k).ok_or("A16 R3 missing committed node identity")?;Ok((k.clone(),(x.0,r.kind.clone()))) }).collect::<Res<BTreeMap<_,_>>>()?;
  // Empty logical namespace still requires zero physical committed typed rows.
  let ids=local.values().map(|(i,_)|*i).collect::<BTreeSet<_>>();need(ids.len()==local.len(),"A16 R3 duplicate committed node identity")?;
  let mut expected=BTreeSet::<(u64,String,u64)>::new();for (k,(from,_)) in &local{for(t,target)in &self.book[k].links{
      let x=self.ids.get(target).ok_or("A16 R3 missing linked node")?;need(expected.insert((*from,t.clone(),x.0)),"A16 R3 duplicate expected physical edge")?;
  }}
  let session=self.db.session();let mut seen=BTreeSet::new();let mut actual=BTreeSet::new();
  for kind in [RK,TK,EK,OK,LK,AK]{
   let q=format!("MATCH (c:IdeaCommit)-[:COMMITS]->(b:IdeaBatch)-[:CONTAINS]->(r:{kind}) RETURN r.key,id(r)");
   for row in session.execute(&q)?.into_rows(){let key=row[0].as_str().ok_or("A16 R3 physical node key")?;let nid:u64=row[1].as_int64().ok_or("A16 R3 physical node identity")?.try_into()?;
     need(local.get(key).is_some_and(|(x,k)|*x==nid&&k==kind)&&seen.insert(key.to_owned()),"A16 R3 physical typed node/commit multiplicity mismatch")?;}
   if ids.is_empty(){continue}
   let q=format!("MATCH (n:{kind})-[e]->(r) RETURN id(n),type(e),id(r)");
   for row in session.execute(&q)?.into_rows(){let from:u64=row[0].as_int64().ok_or("A16 R3 physical edge origin")?.try_into()?;if !ids.contains(&from){continue}
     let typ=row[1].as_str().ok_or("A16 R3 physical edge type")?.to_owned();let target:u64=row[2].as_int64().ok_or("A16 R3 physical edge target")?.try_into()?;
     need(actual.insert((from,typ,target)),"A16 R3 duplicate physical outgoing edge")?;}
  }
  need(seen.len()==local.len()&&seen.iter().all(|k|local.contains_key(k))&&actual==expected,"A16 R3 physical committed node/link census mismatch")
 }
 fn a16_r3_pins(&self)->Res<Pins>{
  // The caller already performed the global strict namespace census.
  let other=self.book.iter().filter(|(k,_)|!k.starts_with(P)).collect::<BTreeMap<_,_>>();let(external,_)=digest(&other,MAX_BOOK)?;
  let r=self.book.get(CH).ok_or("A16 R3 registered chart source absent")?;need(r.kind=="IdeaLearnedChartPrior","A16 R3 chart record kind")?;
  let m=self.chart_relative_scope_evidence("")?;let g=st(&m,"grammar_digest")?;let c=st(&m,"chart_digest")?;
  need(m["registered"]==true&&m["source"]==CH&&pin(g)&&pin(c)&&r.value["grammar_digest"]==g&&r.value["chart_digest"]==c,"A16 R3 exact registered chart digest mismatch")?;
  Ok(Pins{external,chart_record:sha(r)?,grammar:g.into(),chart:c.into()})
 }
}
#[derive(Default)]struct Meter{work:usize,calls:usize}
impl Meter{
 fn take(&mut self,n:usize)->Res<()>{self.calls=self.calls.checked_add(1).ok_or("A16 R3 call overflow")?;self.work=self.work.checked_add(n).ok_or("A16 R3 work overflow")?;need(self.calls<=MAX_CALLS&&self.work<=MAX_WORK,"A16 R3 aggregate reported role/finite work cap")}
 fn run(&mut self,req:Value)->Res<Value>{need(self.calls<MAX_CALLS&&self.work<MAX_WORK,"A16 R3 aggregate replay budget")?;let r=r1::dispatch(req).map_err(|e|format!("A16 R3 pure replay refused: {e}"))?;
   need(r["aggregate_role_and_finite_work_cap"].as_u64()==Some(MAX_WORK as u64)&&r["chart_activated"]==false&&r["world_commitment"]==false&&r["persisted_store_writes"]==0&&r["human_semantics_acquired"]==false,"A16 R3 R1 receipt scope/work contract")?;
   self.take(n(&r,"aggregate_role_and_finite_work")?)?;Ok(r)}
}
fn sources(name:&str,pins:&Pins,state:&Value,status:&Value)->Res<Book>{
 exact(state,&["root","pool","history"])?;let spec=&state["root"];let pool=ar(state,"pool")?;need(st(spec,"id")?==name&&!pool.is_empty()&&pool.len()<=MAX_POOL,"A16 R3 root/pool scope cap")?;
 need(ar(state,"history")?.is_empty()&&status["operation"]=="status"&&status["root_sha256"]==sha(spec)?&&status["pool_sha256"]==sha(pool)?,"A16 R3 empty-state source replay mismatch")?;
 let rk=root(name);let mut b=Book::new();let mut traces=BTreeSet::new();let mut exs=Vec::new();
 for(i,e)in pool.iter().enumerate(){exact(e,&["id","raw","slots","trace"])?;let tr=&e["trace"];let th=sha(tr)?;let tk=trace_key(name,&th);let raw=raw_sha(st(e,"raw")?);let eh=sha(e)?;let ek=key_exp(name,i);
  insert(&mut b,tk.clone(),rr(TK,json!({"schema":"idea-a16-persisted-simulator-trace-v1","trace":tr,"trace_sha256":th}),&[("FRAME_INQUIRY",&rk)]))?;traces.insert(tk.clone());
  let mut links=BTreeMap::from([("FRAME_INQUIRY".into(),rk.clone()),("TRACE".into(),tk.clone())]);if i>0{links.insert("PREVIOUS_EXPERIMENT".into(),key_exp(name,i-1));}
  insert(&mut b,ek.clone(),record(EK,json!({"schema":"idea-a16-persisted-frame-experiment-v1","ordinal":i,"experiment_id":e["id"],"raw":e["raw"],"slots":e["slots"],"trace_sha256":th,"experiment_sha256":eh,"raw_sha256":raw}),links))?;
  exs.push(json!({"key":ek,"experiment_sha256":eh,"trace_key":tk,"trace_sha256":th}));
 }
 insert(&mut b,rk.clone(),rr(RK,json!({"schema":"idea-a16-persisted-frame-inquiry-v1","id":name,"root":spec,"root_sha256":status["root_sha256"],"pool_sha256":status["pool_sha256"],"pool_count":pool.len(),"trace_keys":traces,"ordered_experiments":exs,"external_generation_sha256":pins.external,"chart_source_record_sha256":pins.chart_record,"grammar_digest":pins.grammar,"chart_digest":pins.chart,"raw_frame_structure_supplied":true,"grounded_entity_slots_supplied":true}),&[("CHART_PRIOR",CH)]))?;
 Ok(b)
}
fn build_observation(name:&str,b:&mut Book,state:&Value,old:&Value,o:&Value,next:&Value)->Res<()> {
 let h=ar(state,"history")?;let i=h.len();need(i<MAX_HISTORY,"A16 R3 observation cap")?;
 let mut want=h.clone();want.push(o.clone());need(next["operation"]=="observe"&&next["payload"]["new_history"]==json!(want)&&next["history_sha256"]==sha(&want)?,"A16 R3 exact R1 history replay mismatch")?;
 let j=n(o,"experiment_index")?;let ek=key_exp(name,j);let ex=b.get(&ek).ok_or("A16 R3 observation experiment absent")?;
 need(ex.value["experiment_id"]==o["experiment_id"]&&ex.value["trace_sha256"]==o["trace_sha256"]&&ex.value["raw_sha256"]==o["raw_sha256"],"A16 R3 teacher observation trace/raw/experiment mismatch")?;
 let tk=trace_key(name,st(o,"trace_sha256")?);let rk=root(name);let ok=key_obs(name,i);let lk=key_trans(name,i);
 let mut ol=BTreeMap::from([("FRAME_INQUIRY".into(),rk.clone()),("EXPERIMENT".into(),ek),("TRACE".into(),tk)]);
 let mut ll=BTreeMap::from([("FRAME_INQUIRY".into(),rk.clone()),("OBSERVATION".into(),ok.clone())]);
 if i>0{ol.insert("PREVIOUS_OBSERVATION".into(),key_obs(name,i-1));ll.insert("PREVIOUS_TRANSITION".into(),key_trans(name,i-1));}
 if let Some(s)=o["supersedes"].as_str(){let k=h.iter().position(|x|x["id"]==s).ok_or("A16 R3 supersedes absent observation")?;ol.insert("SUPERSEDES_OBSERVATION".into(),key_obs(name,k));ll.insert("SUPERSEDES_TRANSITION".into(),key_trans(name,k));}
 insert(b,ok,record(OK,json!({"schema":"idea-a16-persisted-teacher-observation-v1","ordinal":i,"observation":o,"teacher_receipt_sha256":o["teacher_receipt_sha256"],"teacher_source_sha256":o["teacher_source_sha256"]}),ol))?;
 let c=&next["payload"]["observation_checks"];
 insert(b,lk,record(LK,json!({"schema":"idea-a16-persisted-learned-transition-v1","ordinal":i,"before_history_sha256":old["history_sha256"],"after_history_sha256":next["history_sha256"],"before_capsule_sha256":old["capsule_sha256"],"after_capsule_sha256":next["capsule_sha256"],"r1_observe_receipt_sha256":next["receipt_sha256"],"ordered_checks_sha256":c["ordered_checks_sha256"],"checked_models":c["checked_models"],"learning_sha256":sha(&next["payload"]["learning"])?,"learning_status":next["payload"]["status"]}),ll))?;Ok(())
}
#[derive(Clone)]struct Active{version:usize,through:usize,receipt:Value,record_sha:String}
fn build_activation(name:&str,b:&mut Book,version:usize,state:&Value,a:&Value)->Res<Active>{
 let through=ar(state,"history")?.len();need(through>0&&version<MAX_ACTIVATIONS&&a["operation"]=="activate"&&a["payload"]["status"]=="active_conditional_frame_capsule"&&a["payload"]["chart_admission_authorized"]==false&&a["history_sha256"]==sha(&state["history"])?,"A16 R3 exact conditional activation scope")?;
 let rk=root(name);let mut links=BTreeMap::from([("FRAME_INQUIRY".into(),rk),("THROUGH_TRANSITION".into(),key_trans(name,through-1)),("THROUGH_OBSERVATION".into(),key_obs(name,through-1))]);if version>0{links.insert("PREVIOUS_ACTIVATION".into(),key_act(name,version-1));}
 let p=&a["payload"];let value=json!({"schema":"idea-a16-persisted-frame-activation-v1","version":version,"through_history_count":through,"history_sha256":a["history_sha256"],"capsule_sha256":a["capsule_sha256"],"root_sha256":a["root_sha256"],"pool_sha256":a["pool_sha256"],"r1_activation_receipt_sha256":a["receipt_sha256"],"learning_sha256":p["learning_sha256"],"inventory_sha256":p["inventory_sha256"],"checked_cells":p["full_candidate_pool_proof"]["checked_cells"],"ordered_checks_sha256":p["full_candidate_pool_proof"]["ordered_checks_sha256"],"overlay_candidates":p["overlay_candidates"],"overlay_candidate_count":p["overlay_candidate_count"],"chart_admission_authorized":false,"r1_operational_only":true});
 let r=record(AK,value,links);let h=sha(&r)?;insert(b,key_act(name,version),r)?;Ok(Active{version,through,receipt:a.clone(),record_sha:h})
}
// Global exact structural/hash/link proof before excluding A16 records from
// the parent digest. This is not semantic replay of unrelated roots; selected
// root alone replays every independent R1 transition and activation proof.
fn cap_sha_fields(v:&Value,fields:&[&str])->Res<()>{need(fields.iter().all(|k|v[*k].as_str().is_some_and(pin)),"A16 R3 structural proof/source hash fields")}
fn local_capsule(root_sha:&str,pool_sha:&str,h:&[Value])->Res<String>{sha(&json!({"root_sha256":root_sha,"pool_sha256":pool_sha,"history_sha256":sha(&h)?}))}
fn validate_shapes(book:&Book,name:&str,g:&Group)->Res<()> {
 let rk=root(name);let r=book.get(&rk).ok_or("A16 R3 structural root missing")?;
 let pins=Pins{external:st(&r.value,"external_generation_sha256")?.into(),chart_record:st(&r.value,"chart_source_record_sha256")?.into(),grammar:st(&r.value,"grammar_digest")?.into(),chart:st(&r.value,"chart_digest")?.into()};
 need([&pins.external,&pins.chart_record,&pins.grammar,&pins.chart].into_iter().all(|x|pin(x)),"A16 R3 structural dependency pins")?;
 let spec=&r.value["root"];exact(spec,&["schema","id","surface","frame","slot_sorts","concepts","teacher_source_sha256"])?;
 need(spec["schema"]=="idea-a16-frame-root-v1"&&spec["id"]==name&&spec["teacher_source_sha256"].as_str().is_some_and(pin)&&spec["surface"].as_str().is_some()&&spec["frame"].is_array()&&spec["concepts"].is_array()&&spec["slot_sorts"].is_array(),"A16 R3 structural root spec")?;
 let mut pool=Vec::new();for i in &g.experiments{let e=&book[&key_exp(name,*i)].value;let h=st(e,"trace_sha256")?;need(pin(h)&&g.traces.contains(h),"A16 R3 structural trace link")?;let t=&book[&trace_key(name,h)].value;exact(&t["trace"],&["scope","domains","event_domains","events"])?;
  pool.push(json!({"id":e["experiment_id"],"raw":e["raw"],"slots":e["slots"],"trace":t["trace"]}));}
 let root_sha=sha(spec)?;let pool_sha=sha(&pool)?;let state=json!({"root":spec,"pool":pool,"history":[]});
 let structural_status=json!({"operation":"status","root_sha256":root_sha,"pool_sha256":pool_sha});
 // Pure source reconstruction only, not a R1 status receipt or semantic evidence.
 let mut expected=sources(name,&pins,&state,&structural_status)?;
 let mut history:Vec<Value>=Vec::new();let mut effective=BTreeMap::<usize,usize>::new();let mut teachers=BTreeSet::<String>::new();let mut model_count:Option<usize>=None;
 for i in &g.obs{
   let ok=key_obs(name,*i);let lk=key_trans(name,*i);let o=&book[&ok].value["observation"];let tr=&book[&lk].value;
   exact(o,&["schema","id","experiment_index","experiment_id","root_sha256","pool_sha256","trace_sha256","raw_sha256","scope","teacher_source_sha256","label","supersedes","teacher_receipt_sha256"])?;
   need(o["schema"]=="idea-a16-observation-v1"&&id(st(o,"id")?)&&teachers.insert(st(o,"id")?.into())&&o["root_sha256"]==root_sha&&o["pool_sha256"]==pool_sha&&o["teacher_source_sha256"]==spec["teacher_source_sha256"]&&(o["label"].is_boolean()||o["label"].is_null()),"A16 R3 structural teacher claim binding")?;
   cap_sha_fields(o,&["teacher_receipt_sha256","trace_sha256","raw_sha256"])?;let mut body=o.clone();body.as_object_mut().ok_or("A16 R3 teacher object")?.remove("teacher_receipt_sha256");need(o["teacher_receipt_sha256"]==sha(&body)?,"A16 R3 structural teacher receipt hash")?;
   let j=n(o,"experiment_index")?;let e=pool.get(j).ok_or("A16 R3 structural experiment index")?;need(o["experiment_id"]==e["id"]&&o["trace_sha256"]==sha(&e["trace"])?&&o["raw_sha256"]==raw_sha(st(e,"raw")?),"A16 R3 structural experiment binding")?;
   exact(&o["scope"],&["ledger","world","extent","revision","artifact_sha256","revision_sha256"])?;let sc=&e["trace"]["scope"];need(["ledger","world","extent","revision"].iter().all(|k|o["scope"][*k]==sc[*k]),"A16 R3 structural observation scope")?;cap_sha_fields(&o["scope"],&["artifact_sha256","revision_sha256"])?;
   let mut ol=BTreeMap::from([("FRAME_INQUIRY".into(),rk.clone()),("EXPERIMENT".into(),key_exp(name,j)),("TRACE".into(),trace_key(name,st(o,"trace_sha256")?))]);
   let mut ll=BTreeMap::from([("FRAME_INQUIRY".into(),rk.clone()),("OBSERVATION".into(),ok.clone())]);if *i>0{ol.insert("PREVIOUS_OBSERVATION".into(),key_obs(name,i-1));ll.insert("PREVIOUS_TRANSITION".into(),key_trans(name,i-1));}
   if let Some(old)=effective.insert(j,*i){need(o["supersedes"]==history[old]["id"],"A16 R3 structural supersession predecessor")?;ol.insert("SUPERSEDES_OBSERVATION".into(),key_obs(name,old));ll.insert("SUPERSEDES_TRANSITION".into(),key_trans(name,old));}else{need(o["supersedes"].is_null(),"A16 R3 structural unbound supersession")?;}
   insert(&mut expected,ok,record(OK,json!({"schema":"idea-a16-persisted-teacher-observation-v1","ordinal":i,"observation":o,"teacher_receipt_sha256":o["teacher_receipt_sha256"],"teacher_source_sha256":o["teacher_source_sha256"]}),ol))?;
   let bh=sha(&history)?;let bc=local_capsule(&root_sha,&pool_sha,&history)?;history.push(o.clone());let ah=sha(&history)?;let ac=local_capsule(&root_sha,&pool_sha,&history)?;
   cap_sha_fields(tr,&["r1_observe_receipt_sha256","ordered_checks_sha256","learning_sha256"])?;
   let models=n(tr,"checked_models")?;need(models>0&&models<=4096&&model_count.is_none_or(|m|m==models)&&matches!(tr["learning_status"].as_str(),Some("learning"|"ready_conditional"|"unresolved"|"contradicted")),"A16 R3 structural transition proof fields/candidate census")?;model_count=Some(models);
   insert(&mut expected,lk,record(LK,json!({"schema":"idea-a16-persisted-learned-transition-v1","ordinal":i,"before_history_sha256":bh,"after_history_sha256":ah,"before_capsule_sha256":bc,"after_capsule_sha256":ac,"r1_observe_receipt_sha256":tr["r1_observe_receipt_sha256"],"ordered_checks_sha256":tr["ordered_checks_sha256"],"checked_models":tr["checked_models"],"learning_sha256":tr["learning_sha256"],"learning_status":tr["learning_status"]}),ll))?;
 }
 let mut last=0;
 for i in &g.acts{let ak=key_act(name,*i);let a=&book[&ak].value;let through=n(a,"through_history_count")?;need(through>last&&through<=history.len(),"A16 R3 structural activation prefix")?;last=through;
   cap_sha_fields(a,&["r1_activation_receipt_sha256","learning_sha256","inventory_sha256","ordered_checks_sha256"])?;let cells=n(a,"checked_cells")?;let overlays=ar(a,"overlay_candidates")?;
   let models=model_count.ok_or("A16 R3 structural activation missing model census")?;let prefix=&book[&key_trans(name,through-1)].value;
   need(cells==pool.len()*models&&!overlays.is_empty()&&overlays.len()<=models&&overlays.len()==n(a,"overlay_candidate_count")?&&prefix["learning_status"]=="ready_conditional"&&prefix["learning_sha256"]==a["learning_sha256"],"A16 R3 structural activation proof/prefix census")?;
   let concepts=ar(spec,"concepts")?;let sorts=ar(spec,"slot_sorts")?;let mut prev=None;
   for row in overlays{
     exact(row,&["surface","model_index","model","roles","ordered_slots","typed_model_sha256","provisional_only","world_commitment"])?;
     let index=n(row,"model_index")?;let m=&row["model"];exact(m,&["concept","definition_pin","program","ordered_slots"])?;
     let c=concepts.iter().filter(|x|x["id"]==m["concept"]).collect::<Vec<_>>();need(c.len()==1,"A16 R3 structural overlay exact concept identity")?;let c=c[0];
     let roles=ar(c,"roles")?;let ordered=ar(row,"ordered_slots")?;let raw_indices=ordered.iter().map(|x|x.as_u64().and_then(|i|usize::try_from(i).ok()).ok_or("A16 R3 structural overlay slot index")).collect::<Result<Vec<_>,_>>()?;
     need(index<models&&prev.is_none_or(|x|x<index)&&row["surface"]==spec["surface"]&&row["roles"]==c["roles"]&&m["definition_pin"]==sha(c)?&&row["typed_model_sha256"]==sha(m)?&&m["ordered_slots"]==row["ordered_slots"]&&matches!(m["program"].as_str(),Some("SameEvent"|"PooledRoles"))&&c["kind"]=="Event"&&row["provisional_only"]==true&&row["world_commitment"]==false&&roles.len()==sorts.len()&&raw_indices.len()==roles.len()&&raw_indices.iter().copied().collect::<BTreeSet<_>>()==(0..sorts.len()).collect()&&roles.iter().zip(&raw_indices).all(|(r,j)|r["sort"]==sorts[*j]),"A16 R3 structural activation overlay source/role/identity census")?;prev=Some(index);
   }
   let mut links=BTreeMap::from([("FRAME_INQUIRY".into(),rk.clone()),("THROUGH_TRANSITION".into(),key_trans(name,through-1)),("THROUGH_OBSERVATION".into(),key_obs(name,through-1))]);if *i>0{links.insert("PREVIOUS_ACTIVATION".into(),key_act(name,i-1));}
   insert(&mut expected,ak,record(AK,json!({"schema":"idea-a16-persisted-frame-activation-v1","version":i,"through_history_count":through,"history_sha256":sha(&&history[..through])?,"capsule_sha256":local_capsule(&root_sha,&pool_sha,&history[..through])?,"root_sha256":root_sha,"pool_sha256":pool_sha,"r1_activation_receipt_sha256":a["r1_activation_receipt_sha256"],"learning_sha256":a["learning_sha256"],"inventory_sha256":a["inventory_sha256"],"checked_cells":cells,"ordered_checks_sha256":a["ordered_checks_sha256"],"overlay_candidates":overlays,"overlay_candidate_count":overlays.len(),"chart_admission_authorized":false,"r1_operational_only":true}),links))?;
 }
 let pp=format!("{rk}:");let actual=book.iter().filter(|(k,_)|k.as_str()==rk.as_str()||k.starts_with(&pp)).map(|(k,r)|(k.clone(),r.clone())).collect::<Book>();
 need(expected==actual,"A16 R3 global structural record/hash/link shape mismatch")
}
struct Loaded{state:Value,status:Value,book:Book,activations:usize,active:Option<Active>}
// All activation prefixes are replayed in chronological order. Caller import
// can supply at most one exact final activation receipt. Cold load supplies
// only historical through counts extracted from records; never trusts bits.
fn rebuild(name:&str,pins:&Pins,full:&Value,throughs:&[usize],import_activation:Option<&Value>,w:&mut Meter)->Res<Loaded>{
 exact(full,&["root","pool","history"])?;let history=ar(full,"history")?;need(history.len()<=MAX_HISTORY&&throughs.len()<=MAX_ACTIVATIONS&&throughs.iter().all(|x|*x>0&&*x<=history.len())&&throughs.windows(2).all(|p|p[0]<p[1]),"A16 R3 activation/history prefix census")?;
 if import_activation.is_some(){need(throughs==[history.len()],"A16 R3 import activation prefix")?;}
 let mut state=json!({"root":full["root"],"pool":full["pool"],"history":[]});let mut last=w.run(json!({"op":"status","state":state}))?;let mut records=sources(name,pins,&state,&last)?;let mut ver=0usize;let mut active=None;
 for i in 0..=history.len(){
   if throughs.get(ver)==Some(&i){let a=w.run(json!({"op":"activate","state":state}))?;if let Some(old)=import_activation{need(old==&a,"A16 R3 imported activation exact replay mismatch")?;}
     let x=build_activation(name,&mut records,ver,&state,&a)?;if i==history.len(){active=Some(x)}ver+=1;
   }
   if let Some(o)=history.get(i){let next=w.run(json!({"op":"observe","state":state,"observation":o}))?;build_observation(name,&mut records,&state,&last,o,&next)?;state["history"]=next["payload"]["new_history"].clone();last=next;}
 }
 need(ver==throughs.len()&&state==*full,"A16 R3 exact reconstructed caller capsule mismatch")?;
 if !history.is_empty(){last=w.run(json!({"op":"status","state":state}))?;}
 Ok(Loaded{state,status:last,book:records,activations:ver,active})
}
impl Store{
 fn a16_r3_load(&self,name:&str,g:&Group,pins:&Pins,w:&mut Meter)->Res<Loaded>{
  let rk=root(name);let r=self.book.get(&rk).ok_or("A16 R3 unknown inquiry root")?;
  need(r.value["external_generation_sha256"]==pins.external&&r.value["chart_source_record_sha256"]==pins.chart_record&&r.value["grammar_digest"]==pins.grammar&&r.value["chart_digest"]==pins.chart,"A16 R3 stale external Book/chart dependency")?;
  let mut pool=Vec::new();for i in &g.experiments{let e=&self.book[&key_exp(name,*i)].value;let h=st(e,"trace_sha256")?;need(pin(h)&&g.traces.contains(h),"A16 R3 absent exact trace")?;let t=&self.book[&trace_key(name,h)].value;
   pool.push(json!({"id":e["experiment_id"],"raw":e["raw"],"slots":e["slots"],"trace":t["trace"]}));}
  let h=g.obs.iter().map(|i|self.book[&key_obs(name,*i)].value["observation"].clone()).collect::<Vec<_>>();
  let throughs=g.acts.iter().map(|i|n(&self.book[&key_act(name,*i)].value,"through_history_count")).collect::<Res<Vec<_>>>()?;
  let state=json!({"root":r.value["root"],"pool":pool,"history":h});let l=rebuild(name,pins,&state,&throughs,None,w)?;
  let pp=format!("{rk}:");let actual=self.book.iter().filter(|(k,_)|k.as_str()==rk.as_str()||k.starts_with(&pp)).map(|(k,r)|(k.clone(),r.clone())).collect::<Book>();
  need(actual==l.book,"A16 R3 exact cold persisted record/proof/link census mismatch")?;Ok(l)
 }
}
fn active_value(l:&Loaded)->Value{l.active.as_ref().map(|a|json!({"version":a.version,"through_history_count":a.through,"activation_record_sha256":a.record_sha,"r1_activation_receipt_sha256":a.receipt["receipt_sha256"],"capsule_sha256":a.receipt["capsule_sha256"]})).unwrap_or(Value::Null)}
fn status_name(l:&Loaded)->&str{if l.active.is_some(){"current_conditional_R1_activation"}else if l.activations>0{"historical_activation_stale"}else{l.status["payload"]["status"].as_str().unwrap_or("unresolved")}}
fn payload_status(l:&Loaded)->Res<Value>{Ok(json!({"learner_status":l.status["payload"]["status"],"learning_sha256":sha(&l.status["payload"]["learning"])?,"next_observation_binding":l.status["payload"]["next_observation_binding"],"R1_status_receipt_sha256":l.status["receipt_sha256"],"activation_count":l.activations,"chart_eligibility_evaluated_per_query":true,"new_observation_journaling_supported":false,"global_namespace_structural_census_verified":true,"selected_root_exact_semantic_replay":true,"unrelated_roots_semantic_replay_claimed":false}))}
fn receipt(name:&str,op:&str,before:&str,after:&str,pins:&Pins,l:&Loaded,status:&str,payload:Value,w:&Meter,count:usize)->Res<Value>{
 let mut v=scope(json!({"schema":"idea-a16-persistent-frame-receipt-v1","operation":op,"id":name,"generation_before_sha256":before,"generation_sha256":after,"external_generation_sha256":pins.external,"chart_source_record_sha256":pins.chart_record,"root_record_sha256":sha(l.book.get(&root(name)).ok_or("A16 R3 root receipt")?)?,"root_sha256":l.status["root_sha256"],"pool_sha256":l.status["pool_sha256"],"history_sha256":l.status["history_sha256"],"capsule_sha256":l.status["capsule_sha256"],"history_count":ar(&l.state,"history")?.len(),"current_activation":active_value(l),"status":status,"aggregate_reported_role_finite_work":w.work,"logical_records_appended":count,"payload":payload}));v["receipt_sha256"]=json!(sha(&v)?);wire(&v)?;Ok(v)
}
impl Store{
 fn a16_r3_commit(&mut self,op:&str,name:&str,before:&str,pins:&Pins,l:&Loaded,w:&Meter)->Res<Value>{
  need(!self.read_only,"A16 R3 requires writable Store")?;let mut add=Book::new();for(k,r)in &l.book{if let Some(old)=self.book.get(k){need(old==r,"A16 R3 immutable prior record mismatch")?;}else{insert(&mut add,k.clone(),r.clone())?;}}
  need(!add.is_empty(),"A16 R3 no new logical records")?;let count=add.len();
  need(match op{"import"=>!self.book.contains_key(&root(name)),"revise"=>count==2,"activate"=>count==1,_=>false},"A16 R3 logical append op/count mismatch")?;
  let mut preview=self.book.clone();for(k,r)in &add{insert(&mut preview,k.clone(),r.clone())?;}namespace(&preview)?;let(after,_)=digest(&preview,MAX_BOOK)?;
  let out=receipt(name,op,before,&after,pins,l,status_name(l),payload_status(l)?,w,count)?;
  let committed=self.append(add).map_err(|_|"A16 R3 append outcome uncertain; cold committed audit required")?;need(committed==count,"A16 R3 post-append logical delta uncertain; cold audit required")?;let got=self.question_book_digest().map_err(|_|"A16 R3 post-append digest uncertain; cold audit required")?.0;need(got==after,"A16 R3 post-append generation uncertain; cold audit required")?;self.a16_r3_physical_census().map_err(|_|"A16 R3 post-append physical census uncertain; cold audit required")?;Ok(out)
 }
 fn a16_r3_propose(&self,name:&str,g:&str,pins:&Pins,l:&Loaded,p:&Value,w:&mut Meter)->Res<Value>{
  exact(p,&["passage","question"])?;st(p,"passage")?;st(p,"question")?;
  let Some(active)=&l.active else{return receipt(name,"propose-relative",g,g,pins,l,"no_current_activation",json!({"relative_receipt":null,"positive_witnesses_emitted":0,"final_answer_verified":false}),w,0)};
  // R2 repeats the exact same deterministic R1 activation; reserve its already
  // cold-replayed reported cost before entering the bounded parser/joins.
  let pre=super::a15_relative_semantics::input_resource_reason(st(p,"passage")?,st(p,"question")?);
  if pre.is_none(){w.take(n(&active.receipt,"aggregate_role_and_finite_work")?)?;}
  let inner=self.a16_frame_relative_propose(json!({"state":l.state,"activation":active.receipt,"passage":p["passage"],"question":p["question"]}))?;
  need(inner["generation_sha256"]==g&&inner["world_commitment"]==false&&inner["final_answer_verified"]==false&&inner["writes"]==0,"A16 R3 exact R2 proposal scope")?;
  if pre.is_none(){need(inner["activation_receipt_sha256"]==active.receipt["receipt_sha256"]&&inner["capsule_sha256"]==active.receipt["capsule_sha256"],"A16 R3 nested capsule/activation mismatch")?;}else{need(inner["status"]=="unknown_resource_limit"&&inner["positive_witnesses_emitted"]==0&&inner["activation_receipt_sha256"].is_null(),"A16 R3 pre-activation resource scope mismatch")?;}
  receipt(name,"propose-relative",g,g,pins,l,st(&inner,"status")?,json!({"positive_witnesses_emitted":inner["positive_witnesses_emitted"],"final_answer_verified":false,"relative_receipt":inner}),w,0)
 }
 pub fn a16_frame_store(&mut self,req:Value)->Res<Value>{
  wire(&req)?;let op=st(&req,"op")?;let groups=namespace(&self.book)?;self.a16_r3_physical_census()?;let(g,_)=self.question_book_digest()?;let pins=self.a16_r3_pins()?;
  if op=="generation"{exact(&req,&["op"])?;self.question_require_readonly()?;return Ok(scope(json!({"schema":"idea-a16-persistent-frame-generation-v1","operation":"generation","generation_sha256":g,"external_generation_sha256":pins.external,"chart_source_record_sha256":pins.chart_record,"grammar_digest":pins.grammar,"chart_digest":pins.chart,"root_count":groups.len(),"logical_records_appended":0,"global_namespace_structural_census_verified":true,"unrelated_roots_semantic_replay_claimed":false})));}
  exact(&req,&["op","id","generation_sha256","payload"])?;let name=st(&req,"id")?;need(id(name)&&req["generation_sha256"]==g,"A16 R3 invalid ID or stale Store generation")?;
  let write=matches!(op,"import"|"revise"|"activate");need(matches!(op,"import"|"revise"|"activate"|"status"|"propose-relative"|"verify-relative"),"A16 R3 unknown operation")?;
  if write{need(!self.read_only,"A16 R3 writable mode required")?;}else{self.question_require_readonly()?;}
  let p=&req["payload"];let mut w=Meter::default();
  if op=="import"{exact(p,&["state","activation"])?;need(!groups.contains_key(name)&&groups.len()<MAX_ROOTS,"A16 R3 existing inquiry or root cap")?;
   let state=&p["state"];exact(state,&["root","pool","history"])?;let h=ar(state,"history")?.len();let active=(!p["activation"].is_null()).then_some(&p["activation"]);let through=if active.is_some(){vec![h]}else{vec![]};
   let l=rebuild(name,&pins,state,&through,active,&mut w)?;return self.a16_r3_commit(op,name,&g,&pins,&l,&w)
  }
  let mut l=self.a16_r3_load(name,groups.get(name).ok_or("A16 R3 unknown inquiry")?,&pins,&mut w)?;
  match op{
   "status"=>{need(p.is_null(),"A16 R3 status exact null")?;receipt(name,op,&g,&g,&pins,&l,status_name(&l),payload_status(&l)?,&w,0)},
   "revise"=>{need(p["supersedes"].as_str().is_some()&&ar(&l.state,"history")?.len()<MAX_HISTORY,"A16 R3 revise requires existing correction predecessor and bounded history")?;
    let next=w.run(json!({"op":"observe","state":l.state,"observation":p}))?;build_observation(name,&mut l.book,&l.state,&l.status,p,&next)?;l.state["history"]=next["payload"]["new_history"].clone();l.active=None;
    l.status=w.run(json!({"op":"status","state":l.state}))?;self.a16_r3_commit(op,name,&g,&pins,&l,&w)},
   "activate"=>{need(p.is_null(),"A16 R3 activate exact null")?;if l.active.is_some(){return receipt(name,op,&g,&g,&pins,&l,status_name(&l),payload_status(&l)?,&w,0)}
    let a=w.run(json!({"op":"activate","state":l.state}))?;l.active=Some(build_activation(name,&mut l.book,l.activations,&l.state,&a)?);l.activations+=1;self.a16_r3_commit(op,name,&g,&pins,&l,&w)},
   "propose-relative"=>self.a16_r3_propose(name,&g,&pins,&l,p,&mut w),
   "verify-relative"=>{exact(p,&["passage","question","receipt"])?;let actual=self.a16_r3_propose(name,&g,&pins,&l,&json!({"passage":p["passage"],"question":p["question"]}),&mut w)?;
    need(p["receipt"]==actual,"A16 R3 exact current persistent relative receipt mismatch")?;receipt(name,op,&g,&g,&pins,&l,"verified_exact_current_persistent_receipt",json!({"verified_receipt_sha256":actual["receipt_sha256"],"conditional_replay_verified":true,"final_answer_verified":false}),&w,0)},
   _=>Err("A16 R3 impossible operation".into())
  }
 }
}
