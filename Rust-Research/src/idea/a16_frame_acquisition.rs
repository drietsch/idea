//! Bounded A16 R1 source-neutral acquisition over independently attested
//! authored simulator traces. No word/role answer dictionary, corpus, external
//! world authority, chart activation, graph merge or persistent Store writes.
//! Exact supplied raw frame scaffold + grounded role facts are prerequisites.
use super::{a12_role_core as role,a12_role_store as adapter,a12_finite_core as finite,a12_finite_verify as verify};
use serde::{Deserialize,Serialize,de::DeserializeOwned};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};
type R<T>=Result<T,String>;
const MAX_INPUT:usize=2*1024*1024;
const MAX_OUTPUT:usize=2*1024*1024;
const MAX_PROOF_WORK:usize=250_000;
fn need(x:bool,e:&str)->R<()>{if x{Ok(())}else{Err(e.into())}}
fn id(x:&str)->bool{!x.is_empty()&&x.len()<=64&&x.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'_'|b'-'|b'.'))}
fn literal(x:&str)->bool{!x.is_empty()&&x.len()<=64&&x.chars().all(|c|!c.is_whitespace()&&!c.is_control())}
fn pin(x:&str)->bool{x.len()==64&&x.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
fn value(x:&impl Serialize)->R<Value>{serde_json::to_value(x).map_err(|_|"canonical value serialization".into())}
fn sha(x:&impl Serialize)->R<String>{Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(&value(x)?).map_err(|_|"canonical receipt encoding")?)))}
fn raw_sha(x:&str)->String{format!("{:x}",Sha256::digest(x.as_bytes()))}
fn exact<T:DeserializeOwned+Serialize>(v:Value)->R<T>{let x:T=serde_json::from_value(v.clone()).map_err(|_|"invalid exact typed A16 input")?;need(value(&x)?==v,"noncanonical/missing exact input fields")?;Ok(x)}
fn keys(v:&Value,want:&[&str])->R<()>{need(v.as_object().is_some_and(|o|o.len()==want.len()&&want.iter().all(|k|o.contains_key(*k))),"exact operation fields")}
fn seal(mut v:Value)->R<Value>{let h=sha(&v)?;v["receipt_sha256"]=json!(h);need(serde_json::to_vec(&v).map_err(|_|"receipt encoding")?.len()<=MAX_OUTPUT,"receipt resource cap")?;Ok(v)}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct ConceptSpec{id:String,roles:Vec<role::Role>,kind:role::Kind}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct RootSpec{schema:String,id:String,surface:String,frame:Vec<role::Token>,slot_sorts:Vec<String>,concepts:Vec<ConceptSpec>,teacher_source_sha256:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]#[serde(deny_unknown_fields)]
struct Scope{ledger:String,world:String,extent:String,revision:u64}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct DomainSpec{sort:String,members:Vec<String>,complete:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct EventDomainSpec{concept:String,complete:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct EventSpec{concept:String,id:String,members:Vec<role::TypedId>}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct Trace{scope:Scope,domains:Vec<DomainSpec>,event_domains:Vec<EventDomainSpec>,events:Vec<EventSpec>}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct Exp{id:String,raw:String,slots:Vec<role::TypedId>,trace:Trace}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct Observation{schema:String,id:String,experiment_index:usize,experiment_id:String,root_sha256:String,pool_sha256:String,trace_sha256:String,raw_sha256:String,
 scope:role::ScopePin,teacher_source_sha256:String,label:Option<bool>,supersedes:Option<String>,teacher_receipt_sha256:String}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
struct State{root:RootSpec,pool:Vec<Exp>,history:Vec<Observation>}
struct Loaded{state:State,root:role::Root,root_sha:String,pool_sha:String,pool:Vec<role::Experiment>,history:Vec<role::Measurement>,learning:role::Learning,scope_pins:BTreeMap<Scope,String>}
fn prepare_root(r:&RootSpec)->R<role::Root>{
 need(r.schema=="idea-a16-frame-root-v1"&&id(&r.id)&&literal(&r.surface)&&pin(&r.teacher_source_sha256),"root schema/identity/teacher source pin")?;
 let n=r.slot_sorts.len();need((1..=4).contains(&n)&&!r.frame.is_empty()&&r.frame.len()<=8,"root typed frame cap")?;
 need(r.frame.iter().filter(|x|matches!(x,role::Token::Literal(t) if t==&r.surface)).count()==1&&r.frame.iter().all(|x|match x{role::Token::Literal(t)=>literal(t),_=>true}),"opaque form exact once in supplied scaffold")?;
 need((2..=4).contains(&r.concepts.len())&&r.concepts.iter().all(|c|c.kind==role::Kind::Event&&c.roles.len()==n),"bounded competing event frame candidates")?;
 let mut cs=Vec::new();for c in &r.concepts{cs.push(role::Concept{id:c.id.clone(),definition_pin:sha(c)?,roles:c.roles.clone(),kind:c.kind});}
 let root=role::Root{id:r.id.clone(),registry_pin:sha(&cs)?,frame_pin:sha(&json!({"frame":r.frame,"slot_sorts":r.slot_sorts,"surface":r.surface}))?,frame:r.frame.clone(),slot_sorts:r.slot_sorts.clone(),concepts:cs};
 let inv=role::enumerate(&root)?;need(!inv.models.is_empty(),"no typed compatible candidate event frame")?;Ok(root)
}
fn lexical_geometry(root:&role::Root,e:&Exp)->R<Vec<Value>>{
 need(id(&e.id)&&e.raw.len()<=512&&e.slots.len()==root.slot_sorts.len(),"experiment raw/frame identity")?;
 let mut text=String::new();let mut anchors=Vec::new();
 for (i,t) in root.frame.iter().enumerate(){if i>0{text.push(' ')}let start=text.len();let (s,slot)=match t{role::Token::Literal(x)=>(x.as_str(),None),role::Token::Slot(j)=>{
  let x=e.slots.get(*j).ok_or("missing grounded raw slot")?;need(id(&x.id)&&x.sort==root.slot_sorts[*j],"grounded raw slot sort/id")?;(x.id.as_str(),Some(*j))}};text.push_str(s);
  anchors.push(json!({"index":i,"start_byte":start,"end_byte":text.len(),"surface":s,"slot":slot}));
 }
 need(text==e.raw,"raw phrase not exact supplied grounded frame")?;Ok(anchors)
}
fn project(root:&role::Root,e:&Exp)->R<role::Experiment>{
 lexical_geometry(root,e)?;let t=&e.trace;let s=&t.scope;
 need(id(&s.ledger)&&id(&s.world)&&id(&s.extent),"trace scope identity")?;
 need((1..=4).contains(&t.domains.len())&&t.event_domains.len()==root.concepts.len()&&t.events.len()<=16,"trace domain/event caps")?;
 let mut ds=BTreeMap::new();for d in &t.domains{need(id(&d.sort)&&d.members.len()<=4&&d.members.iter().all(|x|id(x))&&d.members.iter().collect::<BTreeSet<_>>().len()==d.members.len()&&ds.insert(d.sort.as_str(),d).is_none(),"trace typed domain identities")?;}
 let mut es=BTreeMap::new();for d in &t.event_domains{need(root.concepts.iter().any(|c|c.id==d.concept)&&es.insert(d.concept.as_str(),d).is_none(),"trace event domain identity")?;}
 let member=|x:&role::TypedId|ds.get(x.sort.as_str()).is_some_and(|d|d.members.contains(&x.id));
 need(e.slots.iter().all(member)&&root.concepts.iter().all(|c|c.roles.iter().all(|r|ds.contains_key(r.sort.as_str())&&es.contains_key(c.id.as_str()))),"unknown grounded slot/sort/concept domain")?;
 let mut seen=BTreeSet::new();let mut groups=BTreeMap::<&str,Vec<&EventSpec>>::new();for ev in &t.events{
  let c=root.concepts.iter().find(|c|c.id==ev.concept).ok_or("unregistered trace event concept")?;
  need(id(&ev.id)&&seen.insert((ev.concept.as_str(),ev.id.as_str()))&&ev.members.len()==c.roles.len()&&ev.members.iter().zip(&c.roles).all(|(m,r)|m.sort==r.sort&&member(m)),"duplicate or ill-typed exact event tuple")?;
  let g=groups.entry(ev.concept.as_str()).or_default();g.push(ev);need(g.len()<=4,"event domain member cap")?;
 }
 let complete=t.domains.iter().all(|d|d.complete)&&t.event_domains.iter().all(|d|d.complete);
 let mut domains=Vec::new();for d in &t.domains{domains.push(json!({"sort":d.sort,"members":d.members,"complete":d.complete}));}
 let mut event_domains=Vec::new();let mut facts=Vec::new();for c in &root.concepts{
  let evs=groups.get(c.id.as_str()).map(Vec::as_slice).unwrap_or(&[]);
  event_domains.push(json!({"concept":c.id,"event_ids":evs.iter().map(|e|&e.id).collect::<Vec<_>>(),"complete":es[c.id.as_str()].complete}));
  for ev in evs{for (i,r) in c.roles.iter().enumerate(){for m in &ds[r.sort.as_str()].members{
    let truth=ev.members[i].id==*m;if truth||complete{facts.push(json!({"key":{"EventRole":{"concept":c.id,"event":ev.id,"position":i,"member":{"sort":r.sort,"id":m}}},"truth":truth,"complete_negative":!truth}));}
  }}}
 }
 need(facts.len()<=4096,"trace fact projection cap")?;
 let raw=json!({"id":e.id,"slots":e.slots,"scene":{"scope":s,"domains":domains,"event_domains":event_domains,"facts":facts}});
 adapter::seal_ex(&raw,root).map_err(|_|"typed trace attestation projection refused".into())
}
fn binding_parts(state:&State,root_sha:&str,pool_sha:&str,pool:&[role::Experiment],i:usize)->R<Value>{let e=state.pool.get(i).ok_or("experiment index outside pool")?;let p=pool.get(i).ok_or("projected experiment absent")?;
 Ok(json!({"experiment_index":i,"experiment_id":e.id,"root_sha256":root_sha,"pool_sha256":pool_sha,"trace_sha256":sha(&e.trace)?,"raw_sha256":raw_sha(&e.raw),"scope":p.scene.scope,"teacher_source_sha256":state.root.teacher_source_sha256}))}
fn binding(l:&Loaded,i:usize)->R<Value>{binding_parts(&l.state,&l.root_sha,&l.pool_sha,&l.pool,i)}
fn measurement_parts(state:&State,root_sha:&str,pool_sha:&str,pool:&[role::Experiment],o:&Observation)->R<role::Measurement>{
 need(o.schema=="idea-a16-observation-v1"&&id(&o.id)&&pin(&o.teacher_receipt_sha256)&&o.supersedes.as_ref().is_none_or(|x|id(x)),"observation identity/schema")?;
 let v=value(o)?;let b=binding_parts(state,root_sha,pool_sha,pool,o.experiment_index)?;need(b.as_object().ok_or("binding object")?.iter().all(|(k,x)|v.get(k)==Some(x)),"observation not exact selected trace/raw/teacher binding")?;
 let mut x=v;x.as_object_mut().ok_or("observation object")?.remove("teacher_receipt_sha256");need(sha(&x)?==o.teacher_receipt_sha256,"independent observation receipt hash mismatch")?;
 // Teacher authority is externally controlled; we authenticate exact content
 // and scope/selection, not the hidden simulator mapping or external world.
 Ok(role::Measurement{id:o.id.clone(),experiment:o.experiment_index,scope:o.scope.clone(),label:o.label,teacher_sha256:o.teacher_receipt_sha256.clone(),supersedes:o.supersedes.clone()})
}
fn measurement(l:&Loaded,o:&Observation)->R<role::Measurement>{measurement_parts(&l.state,&l.root_sha,&l.pool_sha,&l.pool,o)}
fn load(state:State,w:&mut Meter)->R<Loaded>{
 need(!state.pool.is_empty()&&state.pool.len()<=role::MAX_POOL&&state.history.len()<=role::MAX_HISTORY,"state pool/history cap")?;
 let root=prepare_root(&state.root)?;let root_sha=sha(&state.root)?;let pool_sha=sha(&state.pool)?;let mut pool=Vec::new();let mut scopes=BTreeMap::new();let mut ids=BTreeSet::new();
 for e in &state.pool{
   need(ids.insert(e.id.clone()),"duplicate experiment identity")?;let h=sha(&e.trace)?;
   if let Some(old)=scopes.insert(e.trace.scope.clone(),h.clone()){need(old==h,"conflicting trace at same world scope/revision")?;}
   pool.push(project(&root,e)?);
 }
 let history=state.history.iter().map(|o|measurement_parts(&state,&root_sha,&pool_sha,&pool,o)).collect::<R<Vec<_>>>()?;
 let learning=role::replay(&root,&pool,&history)?;w.add(learning.work)?;
 Ok(Loaded{state,root,root_sha,pool_sha,pool,history,learning,scope_pins:scopes})
}
fn status_name(s:role::Status)->&'static str{match s{role::Status::Learning=>"learning",role::Status::ReadyConditional=>"ready_conditional",role::Status::Unresolved=>"unresolved",role::Status::Contradicted=>"contradicted"}}
fn capsule_sha(l:&Loaded)->R<String>{sha(&json!({"root_sha256":l.root_sha,"pool_sha256":l.pool_sha,"history_sha256":sha(&l.state.history)?}))}
fn envelope(l:&Loaded,op:&str,payload:Value,work:usize)->R<Value>{seal(json!({"schema":"idea-a16-frame-receipt-v1","operation":op,"capsule_sha256":capsule_sha(l)?,"root_sha256":l.root_sha,"pool_sha256":l.pool_sha,"history_sha256":sha(&l.state.history)?,"teacher_source_sha256":l.state.root.teacher_source_sha256,
 "scope":"independent_authored_simulator_trace_contract_only","raw_frame_structure_supplied":true,"grounded_entity_slots_supplied":true,"external_teacher_authentication_claimed":false,
 "human_semantics_acquired":false,"world_commitment":false,"chart_activated":false,"persisted_store_writes":0,"aggregate_role_and_finite_work":work,"aggregate_role_and_finite_work_cap":MAX_PROOF_WORK,"payload":payload}))}
fn status(l:&Loaded,op:&str,extra:Option<Value>,work:usize)->R<Value>{
 let next=if let Some(i)=l.learning.next{binding(l,i)?}else{Value::Null};
 envelope(l,op,json!({"status":status_name(l.learning.status),"learning":l.learning,"next_observation_binding":next,"observation_count":l.state.history.len(),"new_history":if op=="observe"{value(&l.state.history)?}else{Value::Null},"observation_checks":extra}),work)
}
#[derive(Default)]struct Meter{work:usize}
impl Meter{fn add(&mut self,n:usize)->R<()>{self.work=self.work.checked_add(n).ok_or("aggregate proof work overflow")?;need(self.work<=MAX_PROOF_WORK,"aggregate frame/finite proof work cap")}}
fn check_models(l:&Loaded,ex:&role::Experiment,indices:&[usize],g:&str,w:&mut Meter)->R<Vec<Value>>{
 let mut out=Vec::new();for i in indices{
  let m=l.learning.inventory.models.get(*i).ok_or("candidate model index outside inventory")?;
  let(t,n)=role::adapter_truth(&l.root,m,ex)?;w.add(n)?;
  let request=adapter::ir_request(&l.root,m,ex).map_err(|_|"A12 typed role request projection refused")?;
  let receipt=finite::evaluate(&request,g)?;let n=receipt["proof"]["evaluation_work"].as_u64().unwrap_or(0) as usize;w.add(n.checked_mul(2).ok_or("finite verification work overflow")?.max(1))?;
  let checked=verify::verify(&request,g,&receipt)?;let expected=match t{role::Truth::True=>Some(true),role::Truth::False=>Some(false),role::Truth::Unknown=>None};
  need(receipt["answer"].as_bool()==expected&&checked["answer"].as_bool()==expected,"A12 role/finite independent interpretation mismatch")?;
  need(matches!(receipt["status"].as_str(),Some("conditional_true"|"conditional_false"|"abstain_unresolved_evidence"|"abstain_conflicting_evidence"|"abstain_incomplete_domain")),"A12 finite resource or unsupported projection")?;
  out.push(json!({"model_index":i,"model_sha256":sha(m)?,"typed_truth":t,"request_sha256":sha(&request)?,"finite_receipt_sha256":receipt["receipt_sha256"],"verification_sha256":sha(&checked)?,"world_commitment":false}));
 }Ok(out)
}
fn check_pool(l:&Loaded,w:&mut Meter)->R<Value>{
 let g=capsule_sha(l)?;let idx=(0..l.learning.inventory.models.len()).collect::<Vec<_>>();let start=w.work;let mut rows=Vec::new();let mut n=0usize;
 for (i,ex) in l.pool.iter().enumerate(){let checks=check_models(l,ex,&idx,&g,w)?;n+=checks.len();rows.push(json!({"experiment_index":i,"experiment_id":ex.id,"checks":checks}));}
 need(n==l.pool.len()*idx.len(),"incomplete typed candidate/experiment check census")?;
 Ok(json!({"checked_candidate_count":idx.len(),"checked_experiment_count":l.pool.len(),"checked_cells":n,"aggregate_proof_work":w.work-start,"ordered_checks_sha256":sha(&rows)?,"ordered_checks":rows,"independent_A12_role_and_finite_checks":true,"world_commitment":false}))
}
fn activate(l:&Loaded,w:&mut Meter)->R<Value>{
 need(l.learning.status==role::Status::ReadyConditional&&l.learning.next.is_none()&&!l.learning.survivors.is_empty(),"conditional frame not ready for activation")?;
 let overlays=l.learning.survivors.iter().map(|i|->R<Value>{let m=l.learning.inventory.models.get(*i).ok_or("survivor index")?;
   let c=l.root.concepts.iter().find(|c|c.id==m.concept).ok_or("surviving concept")?;
   Ok(json!({"surface":l.state.root.surface,"model_index":i,"model":m,"roles":c.roles,"ordered_slots":m.ordered_slots,"typed_model_sha256":sha(m)?,"provisional_only":true,"world_commitment":false}))}).collect::<R<Vec<_>>>()?;
 let proof=check_pool(l,w)?;
 envelope(l,"activate",json!({"status":"active_conditional_frame_capsule","generation_scope":"local_capsule_not_Store_generation","learning_sha256":sha(&l.learning)?,"inventory_sha256":sha(&l.learning.inventory)?,"full_candidate_pool_proof":proof,"overlay_candidates":overlays,"overlay_candidate_count":overlays.len(),
   "raw_model_identities_preserved":true,"provisional_overlay_only":true,"chart_admission_authorized":false,"lexeme_sense_resolved":false,"inflection_or_tense_claimed":false,"unbounded_equivalence_claimed":false}),w.work)
}
fn predict(l:&Loaded,activation:&Value,q:Exp,w:&mut Meter)->R<Value>{
 let fresh=activate(l,w)?;need(&fresh==activation,"stale/forged provisional frame activation")?;
 if let Some(h)=l.scope_pins.get(&q.trace.scope){need(h==&sha(&q.trace)?,"heldout query conflicts with known trace scope/revision")?;}
 let p=project(&l.root,&q)?;let g=capsule_sha(l)?;
 let prediction=role::predict(&l.root,&l.pool,&l.history,&p)?;w.add(prediction.work)?;
 let ids=prediction.alternatives.iter().map(|(i,_)|*i).collect::<Vec<_>>();let start=w.work;let checks=check_models(l,&p,&ids,&g,w)?;
 need(checks.len()==prediction.alternatives.len()&&checks.iter().zip(&prediction.alternatives).all(|(r,(i,t))|r["model_index"].as_u64()==Some(*i as u64)&&r["typed_truth"]==value(t).unwrap_or(Value::Null)),"incomplete alternative prediction proof census")?;
 envelope(l,"predict",json!({"activation_receipt_sha256":fresh["receipt_sha256"],"query_id":q.id,"query_raw_sha256":raw_sha(&q.raw),"query_trace_sha256":sha(&q.trace)?,"query_scope":p.scene.scope,"raw_geometry":lexical_geometry(&l.root,&q)?,"prediction":prediction,"exact_survivor_finite_checks":checks,"aggregate_proof_work":w.work-start,"conditional_prediction_only":true}),w.work)
}
pub(super) fn dispatch(req:Value)->R<Value>{
 need(serde_json::to_vec(&req).map_err(|_|"request encoding")?.len()<=MAX_INPUT,"A16 input resource cap")?;
 let op=req["op"].as_str().ok_or("missing exact operation")?;let want=match op{"status"|"activate"=>vec!["op","state"],"observe"=>vec!["op","state","observation"],"predict"=>vec!["op","state","activation","query"],"verify"=>vec!["op","state","activation","query","receipt"],_=>return Err("unknown A16 operation".into())};keys(&req,&want)?;
 let mut w=Meter::default();let mut l=load(exact(req["state"].clone())?,&mut w)?;
 match op{
  "status"=>status(&l,op,None,w.work),
  "observe"=>{
   need(l.state.history.len()<role::MAX_HISTORY,"observation history cap")?;let o:Observation=exact(req["observation"].clone())?;let m=measurement(&l,&o)?;
   let mut h=l.history.clone();h.push(m);let learned=role::replay(&l.root,&l.pool,&h)?;w.add(learned.work)?;
   let i=o.experiment_index;let idx=(0..l.learning.inventory.models.len()).collect::<Vec<_>>();let start=w.work;let rows=check_models(&l,&l.pool[i],&idx,&capsule_sha(&l)?,&mut w)?;
   let check=json!({"experiment_index":i,"checked_models":rows.len(),"ordered_checks_sha256":sha(&rows)?,"ordered_checks":rows,"aggregate_work":w.work-start,"teacher_receipt_sha256":o.teacher_receipt_sha256});
   l.state.history.push(o);l.history=h;l.learning=learned;status(&l,op,Some(check),w.work)
  },
  "activate"=>activate(&l,&mut w),
  "predict"=>predict(&l,&req["activation"],exact(req["query"].clone())?,&mut w),
  "verify"=>{let actual=predict(&l,&req["activation"],exact(req["query"].clone())?,&mut w)?;need(req["receipt"]==actual,"exact conditional prediction receipt mismatch")?;envelope(&l,"verify",json!({"status":"verified_exact_current_conditional_prediction","prediction_receipt_sha256":actual["receipt_sha256"],"conditional_prediction_only":true}),w.work)},
  _=>Err("impossible dispatch operation".into())
 }
}
