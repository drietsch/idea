// A10 staged interval applicability and exact authority probe. Append to
// a9z_interval_store.rs only after prior freeze. Historical descriptor replay
// is independent of current proof liveness; it never grants affirmative truth.
const A10_Z_MAX_ROWS:usize=4096;

fn a10_z_result(disposition:&str,reason:&str,scope:Value,rows:Vec<Value>,authority:Value)->Value{
 json!({"disposition":disposition,"reason":reason,"scope":scope,"rows":rows,"authority":authority,
        "work":{"historical_records":0,"truth_evaluations":0,"manifest_projections":0}})
}
fn a10_z_physical(ledger:&str,world:&str,b:&core::BoundFrame)->Value{
 json!({"ledger":ledger,"world":world,"kind":"interval","interval_id":b.interval_id,
        "start":b.endpoints[0],"end":b.endpoints[1],"class_id":b.class_id,"place_id":b.place_id})
}
fn a10_z_scope_consensus(rows:&[Value])->Value{
 let Some(first)=rows.first().map(|x|&x["scope"])else{return Value::Null};
 if rows.iter().all(|x|x["scope"]==*first){first.clone()}else{Value::Null}
}
fn a10_z_row(id:&str,binding_index:usize,hypothesis_index:usize,i:&core::Interpretation,scope:Value,answer:Option<bool>)->Value{
 json!({"identity":{"family":"a9z","inquiry_id":id,"binding_index":binding_index,"hypothesis_index":hypothesis_index,
                    "hypothesis":i.hypothesis,"q_phrase":i.q_phrase,"t_phrase":i.t_phrase,
                    "operator_id":i.operator_id,"operator_evidence_id":i.operator_evidence_id},
        "answer":answer,"scope":scope})
}
fn a10_z_compatible(i:&core::Interpretation)->bool{i.operator_id.is_some()&&i.operator_evidence_id.is_some()&&i.refusal.is_none()}
fn a10_z_interval_matches(extent:Option<&Value>,b:&core::BoundFrame)->bool{
 extent.is_none_or(|e|e["kind"]=="interval"&&e["interval_id"]==b.interval_id&&e["start"]==b.endpoints[0]&&e["end"]==b.endpoints[1])
}
fn a10_z_conflicting_labels(entries:&[Entry])->bool{
 let mut labels=BTreeMap::new();
 current_active(entries).into_iter().any(|e|e.request.label.is_some_and(|label|labels.insert(e.index,label).is_some_and(|old|old!=label)))
}
// Raw descriptor product only. No actual truth evaluations or implicit
// selection; every existing binding and every supplied raw hypothesis appears.
enum A10ZInventoryError{ProductCap,Unresolved(String)}
impl A10ZInventoryError{fn diagnostic(&self)->String{match self{Self::ProductCap=>"complete interval binding/model product exceeds cap".into(),Self::Unresolved(e)=>e.clone()}}}
fn a10_z_inventory(scene:&evidence::ProjectedScene,raw:&str,l:&Loaded,alive:&[core::Hypothesis])
 ->Result<(core::BindingInventory,Vec<Vec<core::Interpretation>>),A10ZInventoryError> {
 let a=aliases(scene).map_err(|e|A10ZInventoryError::Unresolved(e.to_string()))?;
 let inv=core::binding_inventory(raw,&a).map_err(A10ZInventoryError::Unresolved)?;
 if inv.bindings.len().checked_mul(alive.len()).is_none_or(|n|n>A10_Z_MAX_ROWS){return Err(A10ZInventoryError::ProductCap)}
 let rows=inv.bindings.iter().map(|b|core::interpretation_inventory(&l.root.models,alive,b,&l.root.operators))
  .collect::<Result<Vec<_>,_>>().map_err(A10ZInventoryError::Unresolved)?;
 if rows.iter().any(|r|r.len()!=alive.len()){return Err(A10ZInventoryError::Unresolved("A10 interval incomplete interpretation inventory".into()))}
 Ok((inv,rows))
}
fn a10_z_null_rows(id:&str,ledger:&str,world:&str,inv:&core::BindingInventory,parts:&[Vec<core::Interpretation>])->Vec<Value>{
 inv.bindings.iter().zip(parts).enumerate().flat_map(|(bi,(b,part))|part.iter().enumerate().map(move |(hi,i)|
  a10_z_row(id,bi,hi,i,a10_z_physical(ledger,world,b),None))).collect()
}

impl Store {
 // Authenticate exact immutable source descriptor references without imposing
 // current source liveness. This is only for historical applicability, never
 // executable authority. Full current A9y source replay is separately required
 // for a candidate. Every old A9x/y scene named by those source pins is cold
 // replayed at its exact historic A8 prefix and compared byte-for-value.
 fn a10_z_source_scene(&self,v:&Value)->Res<Value>{
  let ledger=v["ledger"].as_str().ok_or("A10 source scene ledger missing")?;
  let world=v["manifest"]["world"].as_str().ok_or("A10 source scene world missing")?;
  let revision=v["revision"].as_u64().ok_or("A10 source scene revision missing")?.try_into()?;
  let scene=self.a9x_scene_at_revision(ledger,world,Some(revision))?;
  if serde_json::to_value(&scene)?!=*v{return Err("A10 linked historical source scene replay mismatch".into())}
  Ok(json!({"ledger":ledger,"world":world,"revision":revision,"revision_digest":v["revision_digest"],"scene_digest":v["scene_digest"],"scene":v}))
 }
 fn a10_z_record<'a>(&'a self,key:&str,kind:&str,commit:&Value)->Res<&'a GraphRecord>{
  super::a10_work::historical(std::iter::once(key.to_owned()))?;
  let r=self.book.get(key).ok_or("A10 linked source descriptor record missing")?;
  if r.kind!=kind||commit.as_str()!=Some(sha(r)?.as_str()){return Err("A10 linked source descriptor record kind/hash mismatch".into())}Ok(r)
 }
 fn a10_z_historical_source(&self,pin:&Value,id:&str,is_y:bool)->Res<Value>{
  valid_id(id)?;
  let(schema,prefix,root_kind,act_kind,event_kind)=if is_y{
   ("idea-a9y-active-source-pin-v1","a9y-factor","IdeaA9yFactorInquiry","IdeaA9yFactorActivation","IdeaA9yFactorMeasurement")
  }else{("idea-a9x-active-source-pin-v1","a9x-event","IdeaA9xEventFrameInquiry","IdeaA9xEventFrameActivation","IdeaA9xEventFrameMeasurement")};
  let rk=format!("{prefix}:{id}");let version=pin["activation_version"].as_u64().ok_or("A10 source activation version missing")?;
  let through=pin["through_events"].as_u64().ok_or("A10 source through-events missing")?;
  if version>=256||through==0||through>if is_y{64}else{256}{return Err("A10 linked source version/history bound".into())}
  let ak=format!("{rk}:activation:{version:08}");
  if pin["schema"]!=schema||pin["id"]!=id||pin["root_key"]!=rk||pin["activation_key"]!=ak{return Err("A10 source schema or root/activation key mismatch".into())}
  let root=self.a10_z_record(&rk,root_kind,&pin["root_record_sha256"])?;
  let activation=self.a10_z_record(&ak,act_kind,&pin["activation_record_sha256"])?;
  if pin["operators"]!=root.value["operators"]||pin["raw"]!=root.value["raw"]||pin["frame"]!=root.value["binding"]["frame"]||
   pin["root_scene_digest"]!=root.value["scene"]["scene_digest"]||pin["alive"]!=activation.value["learning"]["alive"]||
   pin["activation_version"]!=activation.value["version"]||pin["through_events"]!=activation.value["through_events"]||
   pin["history_sha256"]!=activation.value["history_sha256"]||pin["operator_sha256"]!=activation.value["operator_sha256"]{
   return Err("A10 linked source identity/frame/program/activation descriptor differs from actual records".into())
  }
  let inquiry_edge=if is_y{"FACTOR_INQUIRY"}else{"FRAME_INQUIRY"};
  // The actual source module constructors and record hash establish exact
  // edges; also check root and last-measurement links explicitly here.
  let last=format!("{rk}:obs:{:08}",through-1);
  if activation.links.get(inquiry_edge)!=Some(&rk)||activation.links.get("LAST_MEASUREMENT")!=Some(&last){return Err("A10 source activation links mismatch".into())}
  if version>0&&activation.links.get("REPLACES_ACTIVATION")!=Some(&format!("{rk}:activation:{:08}",version-1)){return Err("A10 source predecessor activation link mismatch".into())}
  let root_scene=self.a10_z_source_scene(&root.value["scene"])?;
  let history=pin["history"].as_array().ok_or("A10 source historical descriptor missing")?;
  if history.len()!=through as usize{return Err("A10 source historical descriptor cardinality mismatch".into())}
  let mut records=Vec::new();
  for(i,h)in history.iter().enumerate(){
   let key=format!("{rk}:obs:{i:08}");if h["record_key"]!=key{return Err("A10 source historical measurement position mismatch".into())}
   let row=self.a10_z_record(&key,event_kind,&h["record_sha256"])?;
   if row.links.get(inquiry_edge)!=Some(&rk)||(i>0&&row.links.get("PREVIOUS")!=Some(&format!("{rk}:obs:{:08}",i-1))){return Err("A10 source historical measurement edge mismatch".into())}
   for field in ["raw","ledger","world","label","supersedes"] {if h[field]!=row.value["request"][field]{return Err("A10 source historical request descriptor mismatch".into())}}
   for field in ["index","world_signature","challenge","prior_learning_sha256"] {if h[field]!=row.value[field]{return Err("A10 source historical evidence descriptor mismatch".into())}}
   if h["teacher_id"]!=row.value["request"]["teacher"]["id"]||h["teacher_sha256"]!=row.value["request"]["teacher"]["sha256"]||h["scene_digest"]!=row.value["scene"]["scene_digest"]{
    return Err("A10 source historical teacher or scene descriptor mismatch".into())
   }
   records.push(json!({"key":key,"kind":row.kind,"links":row.links,"record_sha256":h["record_sha256"],"scene":self.a10_z_source_scene(&row.value["scene"])?}));
  }
  let mut dependencies=Vec::new();
  if is_y{
   let source_ids=root.value["source_ids"].as_array().ok_or("A10 prior factor source IDs missing")?;
   let sources=pin["source_pins"].as_array().ok_or("A10 prior factor source pin inventory missing")?;
   if source_ids.len()!=3||sources.len()!=3||pin["source_pins"]!=root.value["source_pins"]||pin["root_sha256"]!=activation.value["root_sha256"]{return Err("A10 prior factor dependency descriptor mismatch".into())}
   let mut seen=BTreeSet::new();
   for (src,p)in source_ids.iter().zip(sources){let sid=src.as_str().ok_or("A10 invalid dependency ID")?;if !seen.insert(sid){return Err("A10 duplicate linked dependency".into())}dependencies.push(self.a10_z_historical_source(p,sid,false)?);}
  }
  // The pin holds complete raw model/alive/operator identities; old records
  // retained in this descriptor independently attest their provenance. It does
  // NOT claim a historical or current proof evaluation for those source models.
  Ok(json!({"schema":"a10-z-historical-source-descriptor-v1","id":id,"family":if is_y{"a9y"}else{"a9x"},
    "source_pin_sha256":sha(pin)?,"complete_source_pin_in_interval_root":true,"root_key":rk,"root_record_kind":root.kind,"root_record_links":root.links,"root_record_sha256":pin["root_record_sha256"],"root_scene":root_scene,
    "activation_key":ak,"activation_record_kind":activation.kind,"activation_record_links":activation.links,"activation_record_sha256":pin["activation_record_sha256"],"activation_value":activation.value,
    "measurements":records,"source_descriptors":dependencies,"current_proof_validity_claimed":false}))
 }
 // Same historical root/child and correction validation as a9z_load, without
 // assuming current proof generation. Recompute the exact old interval
 // hypothesis grammar and all active-selection/activation prefixes. Root-level
 // A10 meters calls to core vector generation and A8 scene replay globally.
 fn a10_z_historical_load(&self,id:&str)->Res<(Loaded,Value)>{
  valid_id(id)?;let key=root_key(id);let prefix=format!("{key}:");
  super::a10_work::historical(std::iter::once(key.clone()).chain(self.book.range(prefix.clone()..).take_while(|(k,_)|k.starts_with(&prefix)).map(|(k,_)|k.clone())))?;
  let rr=self.book.get(&key).ok_or("A10 missing interval root")?;
  let root:Root=serde_json::from_value(rr.value.clone())?;
  if *rr!=root_record(&root)?{return Err("A10 interval root record replay mismatch".into())}
  let scene=self.a9z_historical_scene(&root.scene)?;let(inventory,binding)=exact_binding(&root.raw,&scene)?;
  let pool=core::signature_pool(4,&[1,2,3])?;
  if inventory!=root.binding_inventory||binding!=root.binding||scope(&scene,&binding)?!=root.scope||training_signature(&scene,&binding)?!=root.initial_signature||!pool.contains(&root.initial_signature)||root.pool_sha256!=sha(&pool)?{return Err("A10 interval historical root binding/scope/pool mismatch".into())}
  let descriptor=self.a10_z_historical_source(&root.source_pin,&root.source_id,true)?;
  if source_data(&root.source_pin,&root.source_id,&root.operators)?!=root.models||core::hypotheses(&root.models,&binding,&root.operators)?!=root.hypotheses{return Err("A10 interval historical descriptor model/hypothesis replay mismatch".into())}
  let obs_prefix=format!("{key}:obs:");let act_prefix=format!("{key}:activation:");
  let mut entries:Vec<Entry>=Vec::new();let mut teachers=BTreeSet::new();let mut obs_records=Vec::new();let mut act_records=Vec::new();
  for(i,(k,r))in self.book.range(obs_prefix.clone()..).take_while(|(k,_)|k.starts_with(&obs_prefix)).enumerate(){
   if i>=MAX_EVENTS{return Err("A10 interval historical measurement bound".into())}
   let e:Entry=serde_json::from_value(r.value.clone())?;
   let scene=self.a9z_historical_scene(&e.scene)?;teacher_validate(&e.request,&e.scene)?;
   let expected=exact_binding(&e.request.raw,&scene)?;let sig=training_signature(&scene,&expected.1)?;
   let index=pool.iter().position(|w|w==&sig).ok_or("A10 interval historical teaching signature outside fixed pool")?;
   if e.scene.ledger!=e.request.ledger||e.scene.world!=e.request.world||e.request.raw!=root.raw||expected!=(e.binding_inventory.clone(),e.binding.clone())||
    e.binding.before_class!=root.binding.before_class||e.binding.between_class_place!=root.binding.between_class_place||e.binding.tail!=root.binding.tail||
    scope(&scene,&e.binding)?!=e.scope||e.world_signature!=sig||e.index!=index||e.prior_learning_sha256!=learning_digest(&root,&entries)?||
    !teachers.insert(e.request.teacher.id.clone())||*k!=entry_key(id,i)||*r!=entry_record(id,i,&e,&entries)?{return Err("A10 interval historical measurement replay mismatch".into())}
   if !e.challenge{
    if e.request.supersedes.is_some()||learn(&root,&entries)?.next!=Some(index){return Err("A10 interval historical active selection mismatch".into())}
   }else if let Some(old)=e.request.supersedes.as_ref(){
    let o=current_active(&entries).into_iter().find(|x|&x.request.teacher.id==old).ok_or("A10 interval historical correction target inactive")?;
    if o.index!=index{return Err("A10 interval correction changes measured signature".into())}
   }
   obs_records.push(json!({"key":k,"record":r,"record_sha256":sha(r)?}));entries.push(e);
  }
  let mut activations:Vec<Activation>=Vec::new();
  for(i,(k,r))in self.book.range(act_prefix.clone()..).take_while(|(k,_)|k.starts_with(&act_prefix)).enumerate(){
   if i>=MAX_EVENTS{return Err("A10 interval historical activation bound".into())}
   let a:Activation=serde_json::from_value(r.value.clone())?;
   if a.through_events>entries.len()||a.version!=i||activations.last().is_some_and(|p|p.through_events>=a.through_events)||a!=activation(&root,&entries[..a.through_events],i)?||*k!=activation_key(id,i)||*r!=activation_record(id,&a)?{return Err("A10 interval historical activation replay mismatch".into())}
   act_records.push(json!({"key":k,"record":r,"record_sha256":sha(r)?}));activations.push(a);
  }
  let prefix=format!("{key}:");
  if self.book.range(prefix.clone()..).take_while(|(k,_)|k.starts_with(&prefix)).any(|(k,_)|!k.starts_with(&obs_prefix)&&!k.starts_with(&act_prefix)){return Err("A10 interval unknown child namespace".into())}
  let auth=json!({"schema":"a10-z-historical-policy-v1","id":id,"root_key":key,"root_record":rr,"root_record_sha256":sha(rr)?,
                "historical_measurements":obs_records,"historical_activations":act_records,"historical_root_child_records":1+entries.len()+activations.len(),
                "historical_source_descriptor":descriptor,"historical_policy_replay_proved":true,"current_proof_validity_claimed":false});
  Ok((Loaded{root,entries,activations},auth))
 }

 pub(super) fn a10_probe_z(&self,id:&str,question:&str,ledger:&str,world:&str,extent:Option<&serde_json::Value>)->Res<Value>{
  let(l,mut authority)=match self.a10_z_historical_load(id){
   Ok(v)=>v,Err(e)=>return Ok(a10_z_result("unresolved","integrity_unverified_historical_descriptor",Value::Null,vec![],json!({"schema":"a10-z-probe-failure-v1","id":id,"diagnostic":e.to_string(),"historical_policy_replay_proved":false})))
  };
  authority["query_extent"]=extent.cloned().unwrap_or(Value::Null);
  // The enclosing A10 request authenticates the explicit typed extent against
  // actual current manifest inventory before calling probes. Point/interval
  // disjointness is independent of stale procedure truth, but never-active
  // inquiries must still be verified current before being excluded.
  if !l.activations.is_empty()&&extent.is_some_and(|e|e["kind"]=="point_ticks"){
   authority["exclusion_proof"]=json!({"type":"typed_family_disjoint","family":"interval","authenticated_explicit_extent":extent});
   return Ok(a10_z_result("excluded","typed_extent_disjoint",Value::Null,vec![],authority));
  }
  // Applicability preflight: current actual interval scene and complete alias
  // product. Missing/failed scene never proves absence or no-frame match.
  let scene_result=self.a9z_scene_at(ledger,world,None);
  let mut preflight=None;
  if let Ok(scene)=&scene_result{
   authority["query_scene"]=json!(ScenePin::new(scene)?);
   match a10_z_inventory(scene,question,&l,&l.root.hypotheses){
    Ok((i,parts))=>{authority["binding_inventory"]=json!(i);authority["all_historical_hypothesis_interpretations"]=json!(parts);preflight=Some((i,parts));},
    Err(e)=>{
     authority["query_binding_diagnostic"]=json!(e.diagnostic());
     if matches!(e,A10ZInventoryError::ProductCap){return Ok(a10_z_result("unresolved","candidate_product_cap",Value::Null,vec![],authority));}
    }
   }
   // A complete, independently authenticated alias inventory with zero legal
   // covers rules out every interval hypothesis without relying on proof state.
   if !l.activations.is_empty()&&preflight.as_ref().is_some_and(|(i,_)|i.bindings.is_empty()){
    authority["exclusion_proof"]=json!({"type":"complete_no_legal_alias_cover","all_alias_hits_retained":true,"historical_root_hypotheses":l.root.hypotheses});
    return Ok(a10_z_result("excluded","verified_no_compatible_interval_cover",Value::Null,vec![],authority));
   }
  }else if let Err(e)=&scene_result{authority["query_scene_diagnostic"]=json!(e.to_string());}
  let blocker_rows=||preflight.as_ref().map(|(i,p)|a10_z_null_rows(id,ledger,world,i,p)).unwrap_or_default();
  let blocked=|disposition:&str,reason:&str,mut auth:Value,diagnostic:Option<String>|{
   if let Some(d)=diagnostic{auth["authority_diagnostic"]=json!(d)}let rows=blocker_rows();let s=a10_z_scope_consensus(&rows);a10_z_result(disposition,reason,s,rows,auth)
  };
  // Live source authority: same exact current source loader and complete
  // proof-linked operator inventory as A9z. The old descriptor alone never
  // warrants lexical exclusion based on a stale model assignment.
  let (pin,models,operators)=match self.a9z_source_data(&l.root.source_id){Ok(x)=>x,Err(e)=>return Ok(blocked(if l.activations.is_empty(){"unresolved"}else{"stale"},"current_source_replay_failed",authority,Some(e.to_string())))};
  if pin!=l.root.source_pin||models!=l.root.models||operators!=l.root.operators{
   authority["changed_current_source_pin"]=json!(pin);authority["changed_current_operators"]=json!(operators);authority["changed_current_source_models"]=json!(models);
   return Ok(blocked(if l.activations.is_empty(){"unresolved"}else{"stale"},"current_source_or_proof_pin_changed",authority,None));
  }
  // Full machine source evidence is already retained in root_record.value;
  // current replay proved exact Value/typed model and operator equality. This
  // avoids duplicating the same immutable source pin multiple times in receipts.
  authority["current_source_equality"]=json!({"exact_pin":true,"exact_models":true,"exact_operators":true,
   "pin_path":"root_record.value.source_pin","models_path":"root_record.value.models","operators_path":"root_record.value.operators"});
  authority["current_proof_validity_claimed"]=json!(true);
  // A verified root with no activation has no semantic authority, irrespective
  // of the current query's spelling. Historical malformed roots already fail.
  if l.activations.is_empty(){
   if let Err(e)=self.a9z_live(&l){return Ok(blocked("unresolved","never_activated_root_live_evidence_unverified",authority,Some(e.to_string())))}
   if a10_z_conflicting_labels(&l.entries){return Ok(blocked("unresolved","contradictory_active_evidence",authority,None))}
   if let Err(e)=learn(&l.root,&l.entries){return Ok(blocked("unresolved","never_activated_learning_unverified",authority,Some(e)))}
   authority["exclusion_proof"]=json!({"type":"verified_never_activated","activation_count":0});
   return Ok(a10_z_result("excluded","verified_no_activation",Value::Null,vec![],authority));
  }
  // Exclude only an exhaustive current authenticated no-factor-match. If one
  // model interprets and another does not, preserve both as blocking rows.
  if preflight.as_ref().is_some_and(|(i,p)|!i.bindings.is_empty()&&!p.iter().flatten().any(a10_z_compatible)){
   authority["exclusion_proof"]=json!({"type":"complete_no_compatible_root_factor","all_raw_hypotheses_checked":true});
   return Ok(a10_z_result("excluded","verified_no_compatible_interval_factor",Value::Null,vec![],authority));
  }
  if let Err(e)=self.a9z_live(&l){return Ok(blocked("stale","current_grounded_policy_evidence_changed",authority,Some(e.to_string())))}
  if a10_z_conflicting_labels(&l.entries){return Ok(blocked("unresolved","contradictory_active_evidence",authority,None))}
  let learning=match learn(&l.root,&l.entries){Ok(v)=>v,Err(e)=>return Ok(blocked("unresolved","current_learning_replay_refused",authority,Some(e)))};
  authority["current_learning"]=json!(learning);
  let Some(active)=l.activations.last().filter(|a|a.through_events==l.entries.len())else{return Ok(blocked("stale","current_activation_missing_after_revision",authority,None))};
  if active.learning!=learning{return Ok(blocked("unresolved","current_activation_exact_replay_mismatch",authority,None))}
  authority["active_activation"]=json!({"key":activation_key(id,active.version),"activation":active,"record_sha256":sha(self.book.get(&activation_key(id,active.version)).ok_or("A10 active activation record missing")?)?});
  authority["active_raw_hypotheses"]=json!(active.learning.alive);
  let scene=match scene_result{Ok(s)=>s,Err(_)=>return Ok(blocked("unresolved","query_interval_scene_unresolved",authority,None))};
  if preflight.is_none(){return Ok(blocked("unresolved","complete_historical_interpretation_inventory_refused",authority,None));}
  let (inventory,parts)=match a10_z_inventory(&scene,question,&l,&active.learning.alive){Ok(v)=>v,Err(e)=>{
   let reason=if matches!(&e,A10ZInventoryError::ProductCap){"candidate_product_cap"}else{"complete_active_interpretation_inventory_refused"};
   return Ok(blocked("unresolved",reason,authority,Some(e.diagnostic())));
  }};
  authority["binding_inventory"]=json!(inventory);authority["active_interpretation_inventory"]=json!(parts);
  if inventory.bindings.is_empty()||!parts.iter().flatten().any(a10_z_compatible){
   authority["exclusion_proof"]=json!({"type":"complete_no_compatible_active_interpretation","all_raw_active_hypotheses_checked":true});
   return Ok(a10_z_result("excluded","verified_no_compatible_active_interval_interpretation",Value::Null,vec![],authority));
  }
  if inventory.bindings.iter().any(|b|!a10_z_interval_matches(extent,b)){
   authority["extent_conflict"]=json!({"authenticated_extent":extent,"raw_bound_scopes":inventory.bindings.iter().map(|b|a10_z_physical(ledger,world,b)).collect::<Vec<_>>(),"no_scope_reinterpretation":true});
   let rows=a10_z_null_rows(id,ledger,world,&inventory,&parts);return Ok(a10_z_result("unresolved","explicit_interval_extent_disagrees_with_raw_binding",a10_z_scope_consensus(&rows),rows,authority));
  }
  // Query evaluation through the exact existing physical-scope executor. It
  // returns all model alternatives and member/completion proofs, not a vote.
  let mut rows=Vec::new();let mut grounds=Vec::new();let mut scope_failed=false;let mut mixed=false;
  for (bi,(b,part))in inventory.bindings.iter().zip(&parts).enumerate(){
   let physical=a10_z_physical(ledger,world,b);
   let(s,evaluation,refusal)=match scope(&scene,b){
    Ok(s)=>match core::evaluate_scope(&l.root.models,&active.learning.alive,b,&l.root.operators,&s){Ok(e)=>(Some(s),Some(e),None),Err(e)=>(Some(s),None,Some(e))},
    Err(e)=>(None,None,Some(e.to_string())),
   };
   if evaluation.is_none(){scope_failed=true;}
   if let Some(e)=&evaluation{if e.interpretation_evaluations.len()!=part.len()||e.interpretation_evaluations.iter().zip(part).any(|(r,i)|r.interpretation!=*i){return Err("A10 interval evaluator lost or changed raw interpretation rows".into())}}
   for (hi,i) in part.iter().enumerate(){if !a10_z_compatible(i){mixed=true;}let answer=evaluation.as_ref().and_then(|e|e.interpretation_evaluations[hi].answer);rows.push(a10_z_row(id,bi,hi,i,physical.clone(),answer));}
   grounds.push(Grounding{binding_index:bi,scope:s,interpretation_inventory:part.clone(),evaluation,refusal});
  }
  authority["groundings"]=json!(grounds);
  // Each Grounding carries the exact active interpretation inventory; avoid
  // an additional duplicate full array after successful evaluation.
  authority.as_object_mut().ok_or("A10 malformed authority object")?.remove("active_interpretation_inventory");
  authority["active_interpretation_inventory_path"]=json!("groundings[].interpretation_inventory");
  let s=a10_z_scope_consensus(&rows);
  let (disposition,reason)=if inventory.refusal.is_some(){("unresolved","ambiguous_missing_or_extra_interval_alias_cover")}
   else if mixed{("unresolved","incomplete_interval_model_interpretations")}
   else if scope_failed{("unresolved","interval_physical_scope_or_evaluation_unresolved")}
   else{("candidate","current_applicable_interval_models")};
  Ok(a10_z_result(disposition,reason,s,rows,authority))
 }
}
