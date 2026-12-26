// A10 STAGED additive probe: append inside canonical a9y_factor_store.rs
// only after prior freeze. Historical lexical no-match is proved via a
// conservative *superset* of all scaffold cuts from verified source frame
// descriptors, not historical operator assignments that could be stale.
fn a10_y_result(disposition:&str,reason:&str,scope:Option<Value>,rows:Vec<Value>,authority:Value)->Value{
 json!({"disposition":disposition,"reason":reason,"scope":scope,"rows":rows,"authority":authority,
  // Shared A10 request-local exact-generation instrumentation meters actual
  // historical record, query/teaching truth, and A8 projection work centrally.
  "work":{"historical_records":0,"truth_evaluations":0,"manifest_projections":0}})
}
fn a10_y_scope(scene:&GroundedScene,b:&Binding)->Value{
 json!({"ledger":scene.ledger,"world":scene.manifest.world,"kind":"point_ticks","ticks":scene.manifest.times,"class_id":b.class_id,"place_id":b.place_id})
}
fn a10_y_common_scope(scopes:&[Value])->Option<Value>{
 if scopes.len()==1{Some(scopes[0].clone())}else{None}
}
fn a10_y_pin_graph_records(book:&Book,id:&str)->Res<Option<Vec<Value>>>{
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
type A10YPhrase=Vec<String>;
fn a10_y_regions(frame:&[FrameToken])->Res<[A10YPhrase;3]>{
 if frame.len()>16{return Err("A10 A9y historical residual frame bound".into())}
 let mut r=[vec![],vec![],vec![]];let mut k=0;
 for x in frame {
  match x{
   FrameToken::Raw{text} if !text.is_empty()=>r[k].push(text.clone()),
   FrameToken::Hole{anchor:event::AnchorKind::Class} if k==0=>k=1,
   FrameToken::Hole{anchor:event::AnchorKind::Place} if k==1=>k=2,
   _=>return Err("A10 A9y historical frame hole order".into()),
  }
 }
 if k!=2||r[0].is_empty()||r[1].is_empty(){return Err("A10 A9y missing required historical factor region".into())}Ok(r)
}
fn a10_y_cuts(xs:&[&A10YPhrase])->Vec<(A10YPhrase,A10YPhrase)>{
 if xs.is_empty(){return vec![]};let n=xs.iter().map(|x|x.len()).min().unwrap_or(0);
 let mut out=vec![];
 for p in 0..n{for s in 0..n-p{
  let pre=&xs[0][..p];let suf=&xs[0][xs[0].len()-s..];
  if xs.iter().all(|x|x.starts_with(pre)&&x.ends_with(suf)){out.push((pre.to_vec(),suf.to_vec()));}
 }}
 out
}
fn a10_y_middle(x:&[String],p:&[String],s:&[String])->Option<A10YPhrase>{
 if x.len()<=p.len()+s.len()||!x.starts_with(p)||!x.ends_with(s){return None}
 Some(x[p.len()..x.len()-s.len()].to_vec())
}
#[derive(Clone,Debug,Serialize)]
struct A10YLexicalShape {prefix0:A10YPhrase,suffix0:A10YPhrase,prefix1:A10YPhrase,suffix1:A10YPhrase,tail:A10YPhrase,swap:bool,q_phrases:BTreeSet<A10YPhrase>,t_phrases:BTreeSet<A10YPhrase>}
fn a10_y_split(shape:&A10YLexicalShape,r:&[A10YPhrase;3])->Option<(A10YPhrase,A10YPhrase)>{
 if r[2]!=shape.tail{return None}
 let a=a10_y_middle(&r[0],&shape.prefix0,&shape.suffix0)?;let b=a10_y_middle(&r[1],&shape.prefix1,&shape.suffix1)?;
 Some(if shape.swap{(b,a)}else{(a,b)})
}
// All shared literal scaffolds (both role assignments) from historical source
// frames, retaining every potential lexical factor from the source frames and
// the extension frame. No operator ID, point mask or teacher truth used.
// This is an overapproximation: inconsistent factor semantics are *not*
// removed, so no-match is sound even if a source/procedure pin later changed.
fn a10_y_lexical_superset(frames:&[Vec<FrameToken>],extension:&[FrameToken])->Res<Vec<A10YLexicalShape>>{
 if frames.len()!=3{return Err("A10 A9y historical source frame denominator".into())}
 let r=frames.iter().map(|f|a10_y_regions(f)).collect::<Res<Vec<_>>>()?;let e=a10_y_regions(extension)?;
 if r.iter().any(|x|x[2]!=r[0][2]){return Err("A10 A9y inconsistent historical literal tails".into())}
 let p0=a10_y_cuts(&r.iter().map(|x|&x[0]).collect::<Vec<_>>());let p1=a10_y_cuts(&r.iter().map(|x|&x[1]).collect::<Vec<_>>());
 let total=p0.len().checked_mul(p1.len()).and_then(|n|n.checked_mul(2)).ok_or("A10 A9y historical lexical product overflow")?;
 if total>4096||total==0{return Err("A10 A9y historical lexical product bound".into())}
 let mut out=vec![];
 for (a,b) in p0{for (c,d) in &p1{for swap in [false,true]{
  let mut shape=A10YLexicalShape{prefix0:a.clone(),suffix0:b.clone(),prefix1:c.clone(),suffix1:d.clone(),tail:r[0][2].clone(),swap,q_phrases:BTreeSet::new(),t_phrases:BTreeSet::new()};
  // Every real extended model must parse all three sources AND its root
  // extension frame. Retain even models with 0 or 2 new factors (superset).
  let cuts=r.iter().chain(std::iter::once(&e)).map(|x|a10_y_split(&shape,x)).collect::<Option<Vec<_>>>();
  if let Some(cuts)=cuts{for(q,t)in cuts{shape.q_phrases.insert(q);shape.t_phrases.insert(t);}out.push(shape);}
 }}}
 if out.is_empty(){return Err("A10 A9y no historically plausible lexical scaffold".into())}Ok(out)
}
fn a10_y_possible_shapes(shapes:&[A10YLexicalShape],f:&[FrameToken])->Vec<usize>{
 let Ok(r)=a10_y_regions(f)else{return vec![]};
 shapes.iter().enumerate().filter_map(|(i,s)|a10_y_split(s,&r).filter(|(q,t)|s.q_phrases.contains(q)&&s.t_phrases.contains(t)).map(|_|i)).collect()
}
impl Store {
 // Authenticate historical A9y root + actual A8 historical scene, and every
 // linked A9x source frame descriptor independently. Historical source
 // activation records and ordered compact pin rows must match immutable
 // actual graph records. This does not certify stale historical operator
 // meanings; the lexical superset never consumes those values.
 fn a10_y_descriptor(&self,id:&str)->Res<(Root,Value,Vec<A10YLexicalShape>)>{
  valid_id(id)?;let rk=root_key(id);super::a10_work::historical(std::iter::once(rk.clone()))?;let record=self.book.get(&rk).ok_or("A10 missing A9y root record")?;
  let root:Root=serde_json::from_value(record.value.clone())?;
  if *record!=root_record(&root)?||root.pool_sha256!=sha(&event::pool(&[1,2,3]))?||exact_binding(&root.raw,&root.scene)?!=(root.binding_inventory.clone(),root.binding.clone()){
   return Err("A10 historical A9y raw descriptor replay mismatch".into())
  }
  self.a9y_snapshot_check(&root.scene)?;let _=root.scene.world_signature(&root.binding.class_id,&root.binding.place_id)?;
  if root.source_ids.len()!=3||root.source_pins.len()!=3||root.source_ids.iter().collect::<BTreeSet<_>>().len()!=3{return Err("A10 A9y historical source descriptor count".into())}
  let mut source_descriptors=vec![];let mut frames=vec![];
  for (source_id,pin) in root.source_ids.iter().zip(&root.source_pins){
   let d=self.a10_x_historical_descriptor(source_id)?;
   if pin["schema"]!="idea-a9x-active-source-pin-v1"||pin["id"]!=*source_id||pin["root_key"]!=d["root_key"]||pin["root_record_sha256"]!=d["root_record_sha256"]||pin["frame"]!=d["frame"]||pin["raw"]!=d["raw"]||pin["root_scene_digest"]!=d["historical_scene"]["scene_digest"]{
    return Err("A10 A9y historical source descriptor pin mismatch".into())
   }
   // Validate every exact historical source policy record key/hash against
   // the actual Book; current policy may have appended later revisions.
   let version=pin["activation_version"].as_u64().ok_or("A10 missing historical source activation version")?;
   let key=format!("a9x-event:{source_id}:activation:{version:08}");
   super::a10_work::historical(std::iter::once(key.clone()))?;
   let a=self.book.get(&key).ok_or("A10 missing historical source activation record")?;
   if pin["activation_key"]!=key||pin["activation_record_sha256"]!=sha(a)?||a.kind!="IdeaA9xEventFrameActivation"||a.value["version"]!=version||a.value["through_events"]!=pin["through_events"]||a.value["history_sha256"]!=pin["history_sha256"]||a.value["learning"]["alive"]!=pin["alive"]||a.value["operator_sha256"]!=pin["operator_sha256"]{
    return Err("A10 A9y historical source activation record mismatch".into())
   }
   let history=pin["history"].as_array().ok_or("A10 missing historical source compact history")?;
   if history.len()>256||pin["through_events"].as_u64()!=Some(history.len() as u64){return Err("A10 A9y source history pin denominator mismatch".into())}
   for (n,h) in history.iter().enumerate(){
    let key=format!("a9x-event:{source_id}:obs:{n:08}");super::a10_work::historical(std::iter::once(key.clone()))?;let r=self.book.get(&key).ok_or("A10 missing historical source measurement record")?;
    if h["record_key"]!=key||h["record_sha256"]!=sha(r)?||r.kind!="IdeaA9xEventFrameMeasurement"{return Err("A10 A9y source history record pin mismatch".into())}
   }
   frames.push(serde_json::from_value::<Vec<FrameToken>>(d["frame"].clone())?);
   source_descriptors.push(json!({"descriptor":d,"historical_activation_key":key,"historical_activation_record":a,"historical_history_pins":history}));
  }
  // Historical raw structure must also reproduce exactly from the actual
  // source candidate pins and historical operator IDs. This is a shape and
  // identity consistency check only, not current executable authority.
  let sources=source_frames(&root.source_ids,&root.source_pins,&root.operators)?;
  let structural=core::discover(&sources,&root.operators)?;
  let extension=core::extend(&structural.models,&root.binding.frame,&root.operators)?;
  if structural!=root.structural||extension!=root.extension{return Err("A10 A9y historical raw structure/extension replay mismatch".into())}
  let shapes=a10_y_lexical_superset(&frames,&root.binding.frame)?;
  let descriptor=json!({"schema":"idea-a10-a9y-historical-lexical-superset-v1","id":id,"root_key":rk,"root_record_sha256":sha(record)?,"raw":root.raw,"frame":root.binding.frame,
   "historical_binding_inventory":root.binding_inventory,"historical_scene":root.scene,"historical_source_descriptors":source_descriptors,
   "lexical_superset":shapes,"historical_raw_structure_replayed":true,"operator_values_used_for_exclusion":false,"current_semantic_authority_claimed":false});
  Ok((root,descriptor,shapes))
 }
 pub(super) fn a10_probe_y(&self,id:&str,question:&str,ledger:&str,world:&str,extent:Option<&Value>)->Res<Value>{
  let graph_records=match a10_y_pin_graph_records(&self.book,id)?{Some(v)=>v,None=>return Ok(a10_y_result("unresolved","work_cap_preflight_refusal",None,vec![],json!({"family":"a9y","id":id,"complete_authority_record_list_exceeds_receipt_cap":true})))};let ever_activated=graph_records.iter().any(|r|r["record"]["kind"]=="IdeaA9yFactorActivation");
  let mut authority=json!({"family":"a9y","id":id,"ever_activated":ever_activated,"root_and_child_records":graph_records,"current_historical_replay":false,"query_scene":null,"query_binding_inventory":null,"candidate_scopes":[],"program_inventory":null,"human_semantics_acquired":false,"world_commitment":false});
  let (_historical_root,descriptor,shapes)=match self.a10_y_descriptor(id){Ok(x)=>x,Err(e)=>{
   authority["descriptor_error"]=json!(e.to_string());return Ok(a10_y_result("unresolved","unverified_historical_descriptor",None,vec![],authority))
  }};
  authority["historical_descriptor"]=descriptor;
  if !ever_activated{
   let l=match self.a9y_load(id){Ok(l) if l.activations.is_empty()=>l,Ok(_)=>return Ok(a10_y_result("unresolved","activation_inventory_mismatch",None,vec![],authority)),Err(e)=>{
    authority["history_error"]=json!(e.to_string());return Ok(a10_y_result("unresolved","unverified_never_activated_inquiry",None,vec![],authority))
   }};
   authority["current_historical_replay"]=json!(true);authority["history_entry_count"]=json!(l.entries.len());authority["activation_count"]=json!(0);
   if let Err(e)=self.a9y_live(&l){authority["live_error"]=json!(e.to_string());return Ok(a10_y_result("unresolved","unverified_never_activated_inquiry",None,vec![],authority))}
   authority["current_semantic_authority"]=json!(false);return Ok(a10_y_result("excluded","verified_never_activated_inquiry",None,vec![],authority))
  }
  if extent.is_some_and(|e|e["kind"]=="interval"){
   authority["authenticated_extent"]=json!(extent);return Ok(a10_y_result("excluded","incompatible_extent_family",None,vec![],authority))
  }
  let scene=match self.a9x_scene(ledger,world){Ok(s)=>s,Err(e)=>{
   authority["query_scene_error"]=json!(e.to_string());return Ok(a10_y_result("unresolved","unresolved_query_scene",None,vec![],authority))
  }};
  authority["query_scene"]=serde_json::to_value(&scene)?;
  if let Some(e)=extent {
   if e["kind"]!="point_ticks"||e["ticks"]!=serde_json::to_value(&scene.manifest.times)?{
    authority["authenticated_extent"]=e.clone();return Ok(a10_y_result("unresolved","incompatible_explicit_extent",None,vec![],authority))
   }
  }
  let inv=match scene.grounded_aliases().and_then(|a|Ok(event::binding_inventory(question,&a)?)){
   Ok(i)=>i,Err(e)=>{authority["binding_error"]=json!(e.to_string());return Ok(a10_y_result("unresolved","unresolved_query_binding_inventory",None,vec![],authority))}
  };
  authority["query_binding_inventory"]=serde_json::to_value(&inv)?;
  if inv.bindings.len().checked_mul(shapes.len()).is_none_or(|n|n>4096){return Ok(a10_y_result("unresolved","candidate_product_cap_or_empty",None,vec![],authority))}
  let potential=inv.bindings.iter().enumerate().map(|(i,b)|(i,a10_y_possible_shapes(&shapes,&b.frame))).collect::<Vec<_>>();
  authority["lexical_superset_matches"]=json!(potential);
  let scopes=potential.iter().filter(|(_,indices)|!indices.is_empty()).map(|(i,_)|a10_y_scope(&scene,&inv.bindings[*i])).collect::<Vec<_>>();
  let scope=a10_y_common_scope(&scopes);authority["candidate_scopes"]=json!(scopes);
  if scopes.is_empty(){return Ok(a10_y_result("excluded","no_compatible_factor_scaffold",None,vec![],authority))}
  let l=match self.a9y_load(id){Ok(l)=>l,Err(e)=>{
   authority["history_error"]=json!(e.to_string());return Ok(a10_y_result("stale","potentially_applicable_unverified_history",scope,vec![],authority))
  }};
  authority["current_historical_replay"]=json!(true);authority["history_entry_count"]=json!(l.entries.len());authority["activation_count"]=json!(l.activations.len());
  let current_learning=learn(&l.root,&l.entries);
  authority["current_learning_disposition"]=json!(if current_learning.is_ok(){"consistent"}else if super::a10_work::snapshot().blocked{"work_cap_preflight_refusal"}else{"contradictory_or_no_surviving_program"});
  authority["contradictory_active_evidence"]=json!(current_learning.is_err()&&!super::a10_work::snapshot().blocked);
  let a=match self.a9y_active(&l){Ok(a)=>a,Err(e)=>{
   authority["active_error"]=json!(e.to_string());return Ok(a10_y_result("stale","potentially_applicable_stale_activation",scope,vec![],authority))
  }};
  let mut proofs=self.a9x_procedure_inventory_report()?;
  if let Some(m)=proofs.as_object_mut(){m.remove("independent_program_proofs_replayed_this_request");m.remove("exact_unchanged_record_generation_cache_used");}
  authority["program_inventory"]=proofs;authority["source_pins"]=serde_json::to_value(&l.root.source_pins)?;authority["operators"]=serde_json::to_value(&l.root.operators)?;
  authority["active_policy"]=serde_json::to_value(a)?;authority["active_policy_key"]=json!(activation_key(id,a.version));
  authority["source_root_sha256"]=json!(sha(&l.root)?);
  let models=a.learning.models();authority["model_inventory"]=serde_json::to_value(&models)?;
  if inv.bindings.len().checked_mul(models.len()).is_none_or(|x|x>4096)||models.is_empty(){return Ok(a10_y_result("unresolved","candidate_product_cap_or_empty",scope,vec![],authority))}
  let ambiguous=inv.hits.len()!=2||inv.bindings.len()!=1;
  let mut grounds=vec![];let mut rows=vec![];let mut matched_scopes=vec![];let mut predicted=0usize;let mut incomplete=false;let mut missing=false;
  for(i,b)in inv.bindings.iter().enumerate(){
   let interpretations=core::interpretation_inventory(&models,&b.frame)?;
   let any=interpretations.iter().any(|x|x.candidate.is_some());
   let w=scene.world_signature(&b.class_id,&b.place_id);
   let (sig,refusal)=match &w{Ok(w)=>(Some(w.clone()),None),Err(e)=>(None,Some(e.to_string()))};
   grounds.push(json!({"binding_index":i,"interpretations":interpretations,"world_signature":sig,"world_refusal":refusal,"any_compatible_model":any}));
   // A wholly nonmatching binding is an explicit rejected alternative in
   // authority, but not a possible proposition scope row. A binding with at
   // least one compatible model retains ALL model rows (including refusals).
   if !any{continue}
   let s=a10_y_scope(&scene,b);matched_scopes.push(s.clone());
   if w.is_err(){missing=true}
   if interpretations.iter().any(|x|x.candidate.is_none()){incomplete=true}
   for it in interpretations {
    let answer=if !ambiguous{if let(Some(p),Ok(w))=(&it.candidate,&w){predicted+=1;Some(event::predict(&l.root.operators,p,w)?)}else{None}}else{None};
    rows.push(json!({"identity":{"family":"a9y","root_id":id,"activation_version":a.version,"binding_index":i,"model_index":it.model_index,"model":models[it.model_index],"candidate":it.candidate},"answer":answer,"scope":s}));
   }
  }
  authority["groundings"]=json!(grounds);authority["candidate_scopes"]=json!(matched_scopes);authority["query_truth_evaluations"]=json!(predicted);
  let scope=a10_y_common_scope(&matched_scopes);
  if matched_scopes.is_empty(){return Ok(a10_y_result("excluded","no_compatible_factor_model",None,vec![],authority))}
  let (disposition,reason)=if ambiguous{("unresolved","ambiguous_alias_cover")}else if incomplete{("unresolved","incomplete_model_interpretation")}else if missing{("unresolved","incomplete_point_grounding")}else{("candidate","current_complete_candidate")};
  Ok(a10_y_result(disposition,reason,scope,rows,authority))
 }
}
