// A10 STAGED additive probe: append inside canonical a9x_event_store.rs only
// after the prior A9z candidate is frozen and all A10 source gates are set.
// This keeps legacy a9x_event_apply semantics and authority unchanged.
fn a10_x_result(disposition:&str,reason:&str,scope:Option<Value>,rows:Vec<Value>,authority:Value,_query_truth_evaluations:usize)->Value{
 json!({"disposition":disposition,"reason":reason,"scope":scope,"rows":rows,"authority":authority,
  // Historical records / A8 projection and training-vector work are metered
  // by the A10 request-local exact-generation instrumentation, not again here.
  "work":{"historical_records":0,"truth_evaluations":0,"manifest_projections":0}})
}
fn a10_x_scope(scene:&GroundedScene,b:&Binding)->Value{
 json!({"ledger":scene.ledger,"world":scene.manifest.world,"kind":"point_ticks","ticks":scene.manifest.times,"class_id":b.class_id,"place_id":b.place_id})
}
fn a10_x_common_scope(scopes:&[Value])->Option<Value>{
 if scopes.len()==1{Some(scopes[0].clone())}else{None}
}
fn a10_x_pin_graph_records(book:&Book,id:&str)->Res<Option<Vec<Value>>>{
 let rk=root_key(id);let p=format!("{rk}:");
 let exact=book.get_key_value(&rk).into_iter().chain(book.range(p.clone()..).take_while(|(k,_)|k.starts_with(&p))).collect::<Vec<_>>();
 // Charge actual distinct direct historical record reads, even when no-match
 // excludes without invoking a full policy loader. Shared metering dedups.
 super::a10_work::historical(exact.iter().map(|(k,_)|(*k).clone()))?;
 let mut rows=Vec::new();let mut bytes=2usize;
 for (key,record) in exact{
  let row=json!({"key":key,"record":record});
  let n=serde_json::to_vec(&row)?.len().checked_add(1).ok_or("A10 point authority byte overflow")?;
  bytes=bytes.checked_add(n).ok_or("A10 point authority byte overflow")?;
  // The exact record list alone cannot fit the existing complete 2 MiB
  // receipt. Refuse atomically before keeping a potentially huge prefix.
  if bytes>super::a10_question_core::MAX_RECEIPT_BYTES{return Ok(None)}
  rows.push(row);
 }
 Ok(Some(rows))
}
impl Store {
 // Historical raw frame descriptor does not need current program semantics:
 // it is the exact independently re-projected historical A8 root scene and
 // raw alias cover, plus actual immutable root record/kind/edges. It can
 // prove a frame mismatch even if the historical operator proof became stale.
 fn a10_x_descriptor(&self,id:&str)->Res<Root>{
  valid_id(id)?;let rk=root_key(id);super::a10_work::historical(std::iter::once(rk.clone()))?;let record=self.book.get(&rk).ok_or("A10 missing A9x root record")?;
  let root:Root=serde_json::from_value(record.value.clone())?;
  if *record!=root_record(&root)?||root.pool_sha256!=sha(&core::pool(&[1,2,3]))?||exact_binding(&root.raw,&root.scene)?!=(root.binding_inventory.clone(),root.binding.clone()){
   return Err("A10 historical A9x raw descriptor replay mismatch".into())
  }
  self.a9x_snapshot_check(&root.scene)?;
  let _=core::candidates(&root.operators)?;
  let _=root.scene.world_signature(&root.binding.class_id,&root.binding.place_id)?;
  Ok(root)
 }
 // Sibling A9y applicability may consume this descriptor to prove a lexical
 // no-match over a superset of every historical source scaffold, without
 // assuming stale operator values are current. No semantic authority granted.
 pub(super) fn a10_x_historical_descriptor(&self,id:&str)->Res<Value>{
  let r=self.a10_x_descriptor(id)?;let rk=root_key(id);
  let record=self.book.get(&rk).ok_or("A10 missing authenticated A9x historical root")?;
  Ok(json!({"schema":"idea-a10-a9x-historical-descriptor-v1","id":id,"root_key":rk,"root_record":record,"root_record_sha256":sha(record)?,
   "raw":r.raw,"frame":r.binding.frame,"historical_binding_inventory":r.binding_inventory,"historical_scene":r.scene,
   "historical_descriptor_replayed":true,"current_semantic_authority_claimed":false}))
 }
 pub(super) fn a10_probe_x(&self,id:&str,question:&str,ledger:&str,world:&str,extent:Option<&Value>)->Res<Value>{
  let graph_records=match a10_x_pin_graph_records(&self.book,id)?{Some(v)=>v,None=>return Ok(a10_x_result("unresolved","work_cap_preflight_refusal",None,vec![],json!({"family":"a9x","id":id,"complete_authority_record_list_exceeds_receipt_cap":true}),0))};
  let ever_activated=graph_records.iter().any(|r|r["record"]["kind"]=="IdeaA9xEventFrameActivation");
  let mut authority=json!({"family":"a9x","id":id,"ever_activated":ever_activated,"root_and_child_records":graph_records,"current_historical_replay":false,"query_scene":null,"query_binding_inventory":null,"candidate_scopes":[],"program_inventory":null,"human_semantics_acquired":false,"world_commitment":false});
  let descriptor=match self.a10_x_historical_descriptor(id){Ok(x)=>x,Err(e)=>{
   authority["descriptor_error"]=json!(e.to_string());
   return Ok(a10_x_result("unresolved","unverified_historical_descriptor",None,vec![],authority,0))
  }};
  let frame:Vec<FrameToken>=serde_json::from_value(descriptor["frame"].clone())?;
  authority["historical_descriptor"]=descriptor;
  // A never-activated root must be a complete verified inquiry, even if its
  // lexical frame looks irrelevant. A malformed never-activated root blocks.
  let loaded_never=if !ever_activated {
   match self.a9x_event_load(id){
    Ok(l) if l.activations.is_empty()=>Some(l),
    Ok(_)=>return Ok(a10_x_result("unresolved","activation_inventory_mismatch",None,vec![],authority,0)),
    Err(e)=>{authority["history_error"]=json!(e.to_string());return Ok(a10_x_result("unresolved","unverified_never_activated_inquiry",None,vec![],authority,0))}
   }
  }else{None};
  if let Some(l)=loaded_never.as_ref(){
   authority["current_historical_replay"]=json!(true);authority["history_entry_count"]=json!(l.entries.len());authority["activation_count"]=json!(0);
   if let Err(e)=self.a9x_live(l){authority["live_error"]=json!(e.to_string());return Ok(a10_x_result("unresolved","unverified_never_activated_inquiry",None,vec![],authority,0))}
   authority["current_semantic_authority"]=json!(false);
   return Ok(a10_x_result("excluded","verified_never_activated_inquiry",None,vec![],authority,0))
  }
  // Extent is independently authenticated by the A10 controller before it
  // reaches this adapter. A typed interval is disjoint from all point frames.
  if extent.is_some_and(|e|e["kind"]=="interval"){
   authority["authenticated_extent"]=json!(extent);
   return Ok(a10_x_result("excluded","incompatible_extent_family",None,vec![],authority,0))
  }
  let scene=match self.a9x_scene(ledger,world){Ok(s)=>s,Err(e)=>{
   authority["query_scene_error"]=json!(e.to_string());
   return Ok(a10_x_result("unresolved","unresolved_query_scene",None,vec![],authority,0))
  }};
  authority["query_scene"]=serde_json::to_value(&scene)?;
  if let Some(e)=extent {
   if e["kind"]!="point_ticks"||e["ticks"]!=serde_json::to_value(&scene.manifest.times)?{
    authority["authenticated_extent"]=e.clone();return Ok(a10_x_result("unresolved","incompatible_explicit_extent",None,vec![],authority,0))
   }
  }
  let inv=match scene.grounded_aliases().and_then(|a|Ok(core::binding_inventory(question,&a)?)){
   Ok(i)=>i,Err(e)=>{authority["binding_error"]=json!(e.to_string());return Ok(a10_x_result("unresolved","unresolved_query_binding_inventory",None,vec![],authority,0))}
  };
  authority["query_binding_inventory"]=serde_json::to_value(&inv)?;
  let matches=inv.bindings.iter().enumerate().filter(|(_,b)|b.frame==frame).collect::<Vec<_>>();
  authority["matching_binding_indices"]=json!(matches.iter().map(|(i,_)|i).collect::<Vec<_>>());
  // Complete verified alias inventory plus historical frame equality is a
  // sound lexical no-match; no stale program values were needed.
  if matches.is_empty(){return Ok(a10_x_result("excluded","no_compatible_frame",None,vec![],authority,0))}
  let scopes=matches.iter().map(|(_,b)|a10_x_scope(&scene,b)).collect::<Vec<_>>();
  let scope=a10_x_common_scope(&scopes);authority["candidate_scopes"]=json!(scopes);
  // Use exact original loader. A stale historical operator namespace, an
  // invalid history, or any unavailable relevant proof blocks rather than
  // parsing a legacy apply error or falling back to another policy.
  let l=match self.a9x_event_load(id){Ok(l)=>l,Err(e)=>{
   authority["history_error"]=json!(e.to_string());
   return Ok(a10_x_result("stale","potentially_applicable_unverified_history",scope,vec![],authority,0))
  }};
  authority["current_historical_replay"]=json!(true);authority["history_entry_count"]=json!(l.entries.len());authority["activation_count"]=json!(l.activations.len());
  // Full exact history/activation records already retained once in authority.root_and_child_records.
  let current_learning=learn(&l.root.operators,&l.entries);
  authority["current_learning_disposition"]=json!(if current_learning.is_ok(){"consistent"}else if super::a10_work::snapshot().blocked{"work_cap_preflight_refusal"}else{"contradictory_or_no_surviving_program"});
  authority["contradictory_active_evidence"]=json!(current_learning.is_err()&&!super::a10_work::snapshot().blocked);
  let a=match self.a9x_active(&l){Ok(a)=>a,Err(e)=>{
   authority["active_error"]=json!(e.to_string());
   return Ok(a10_x_result("stale","potentially_applicable_stale_activation",scope,vec![],authority,0))
  }};
  // Full stable proof inventory, with cache hit/miss telemetry removed from
  // semantic receipt: identical current generation gives identical bytes.
  let mut proofs=self.a9x_procedure_inventory_report()?;
  if let Some(m)=proofs.as_object_mut(){m.remove("independent_program_proofs_replayed_this_request");m.remove("exact_unchanged_record_generation_cache_used");}
  authority["program_inventory"]=proofs;
  authority["active_policy"]=serde_json::to_value(a)?;authority["active_policy_key"]=json!(activation_key(id,a.version));
  authority["source_root_sha256"]=json!(sha(&l.root)?);authority["operators"]=serde_json::to_value(&l.root.operators)?;
  let product=matches.len().checked_mul(a.learning.alive.len()).ok_or("A10 A9x candidate product arithmetic")?;
  if product>4096||a.learning.alive.is_empty(){return Ok(a10_x_result("unresolved","candidate_product_cap_or_empty",scope,vec![],authority,0))}
  let ambiguous=inv.hits.len()!=2||inv.bindings.len()!=1;
  let mut rows=Vec::new();let mut predicted=0usize;let mut worlds=Vec::new();let mut missing=false;
  for (i,b) in matches {
   let s=a10_x_scope(&scene,b);
   let w=scene.world_signature(&b.class_id,&b.place_id);
   if let Err(e)=&w{missing=true;worlds.push(json!({"binding_index":i,"world_signature":null,"refusal":e.to_string()}));}
   if let Ok(w)=&w{worlds.push(json!({"binding_index":i,"world_signature":w,"refusal":null}));}
   for (j,p) in a.learning.alive.iter().enumerate(){
    // Legacy exact alias contract does not grant Boolean authority when
    // competing/extra hits exist. Preserve every raw candidate and scope.
    let answer=if !ambiguous{if let Ok(w)=&w{predicted+=1;Some(core::predict(&l.root.operators,p,w)?)}else{None}}else{None};
    rows.push(json!({"identity":{"family":"a9x","root_id":id,"activation_version":a.version,"binding_index":i,"program_index":j,"program":p},"answer":answer,"scope":s}));
   }
  }
  authority["world_signatures"]=json!(worlds);authority["query_truth_evaluations"]=json!(predicted);
  let (disposition,reason)=if ambiguous{("unresolved","ambiguous_alias_cover")}else if missing{("unresolved","incomplete_point_grounding")}else{("candidate","current_complete_candidate")};
  Ok(a10_x_result(disposition,reason,scope,rows,authority,predicted))
 }
}
