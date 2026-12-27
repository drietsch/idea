//! A16 R2: replay one R1 authored-simulator activation, use a narrowly
//! compatible provisional frame in the exact registered Phase33 chart, and
//! feed bounded positive relative candidates to the existing A15 checker.
//! No persistent promotion, lexeme alias, human semantic acquisition, or
//! independent world authentication is claimed.
use super::{Res,Store,a16_frame_acquisition as acquisition,a15_relative_semantics as relative};
use serde_json::{json,Value};
use sha2::{Sha256,Digest};
use std::collections::{BTreeMap,BTreeSet};
const MAX_INPUT:usize=4*1024*1024;
const MAX_OUTPUT:usize=2*1024*1024;
fn sha(v:&Value)->Res<String>{Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(v)?)))}
fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn need(x:bool,e:&str)->Res<()>{if x{Ok(())}else{Err(e.into())}}
fn seal(mut v:Value)->Res<Value>{v["receipt_sha256"]=json!(sha(&v)?);need(serde_json::to_vec(&v)?.len()<=MAX_OUTPUT,"A16 R2 receipt budget")?;Ok(v)}
// Require exact role labels, equal entity type, and observed physical scaffold
// mapping. A survivor with reversed argument order or pooled-event semantics
// cannot be made into the historical active chart's predicate frame. Refuse
// ambiguous identities even if the remaining candidates share role geometry.
fn projection(state:&Value,active:&Value)->Res<Value>{
 let root=&state["root"];
 let surface=root["surface"].as_str().ok_or("A16 R2 root surface")?;
 let rows=active["payload"]["overlay_candidates"].as_array().ok_or("A16 R2 candidate inventory")?;
 need(active["payload"]["overlay_candidate_count"].as_u64()==Some(rows.len() as u64)&&!rows.is_empty(),"A16 R2 exact candidate census")?;
 let compatible_surface=surface.len()<=64&&!surface.is_empty()&&surface.chars().all(|c|c.is_alphabetic()&&!c.is_uppercase())&&surface.to_lowercase()==surface;
 let compatible_scaffold=root["frame"]==json!([{"Slot":0},{"Literal":surface},{"Slot":1}])&&root["slot_sorts"]==json!(["entity","entity"]);
 let mut examined=Vec::new();
 for row in rows{
  let roles=row["roles"].as_array().ok_or("A16 R2 role inventory")?;
  let slots=row["ordered_slots"].as_array().ok_or("A16 R2 ordered slot mapping")?;
  let mapping:BTreeMap<_,_>=roles.iter().zip(slots).filter_map(|(r,s)|Some((r["id"].as_str()?,(r["sort"].as_str()?,s.as_u64()?)))).collect();
  let compatible=compatible_surface&&compatible_scaffold&&row["surface"]==surface&&row["model"]["program"]=="SameEvent"&&row["model"]["ordered_slots"]==row["ordered_slots"]&&roles.len()==2&&slots.len()==2&&mapping.len()==2&&mapping.get("agent")==Some(&("entity",0))&&mapping.get("theme")==Some(&("entity",1));
  examined.push(json!({"exact_activation_candidate":row,"chart_frame_compatible":compatible,"physical_slot_role_map":mapping}));
 }
 let admission=rows.len()==1&&examined[0]["chart_frame_compatible"]==true;
 Ok(json!({"admitted":admission,"reason":if admission {"one_exact_compatible_conditional_model"} else if rows.len()!=1 {"multiple_conditional_model_identities_unresolved"} else {"unsupported_exact_surface_scaffold_or_roles"},
  "surface":surface,"compatible_surface":compatible_surface,"compatible_scaffold":compatible_scaffold,"all_activation_candidates":examined,
  "exact_candidate_count":rows.len(),"candidate_selection_by_score":false,"predicate_spellings_are_capsule_local":true,"role_labels_supplied_in_authored_teacher_contract":true,
  "new_human_role_labels_acquired":false,"inflection_or_tense_claimed":false,"lexeme_sense_resolved":false,"world_commitment":false}))
}
// Independently account for every physical occurrence in every emitted graph.
// This compares exact token anchors and the same-event role atoms, not a
// confidence score; the actual learned parser additionally enforces compatible
// *ordered* C/G rules at each physical V leaf before candidate construction.
fn verify_chart_projection(chart:&Value,text:&str,surface:&str,activation:&str)->Res<Value>{
 let ts=super::chart::token_spans(text);
 need(chart["token_spans"]==ts,"A16 chart token provenance mismatch")?;
 let indices=ts.as_array().ok_or("A16 chart physical token census")?.iter().filter(|x|x["surface"]==surface).map(|x|x["index"].as_u64().ok_or("A16 chart token index")).collect::<Result<BTreeSet<_>,_>>()?;
 if chart["reason"]=="learned_chart_not_registered"{return Ok(json!({"registered":false,"physical_token_indices":indices,"candidate_rows":[]}))}
 let provider=&chart["provisional_frame_provider"];
 need(chart["provenance"]["provisional_frame_activation_sha256"]==activation&&provider["surface"]==surface&&provider["physical_token_indices"]==json!(indices)&&provider["source_frame_score"]==0&&provider["zero_fabricated_support"]==true&&provider["candidate_census_complete"]==false&&provider["exact_signature_only"]==true&&provider["role_transfer"]==false&&provider["compatible_learned_patterns"].as_array().is_some_and(|p|p.iter().all(|r|r["support"].as_u64().is_some_and(|n|n>=2))),"A16 provisional token, source or pattern census mismatch")?;
 let mut rows=Vec::new();
 for (i,c) in chart["candidates"].as_array().ok_or("A16 graph candidate census")?.iter().enumerate(){
  let mut uses=BTreeMap::<u64,BTreeSet<String>>::new();
  for a in c["meaning_graph"].as_array().ok_or("A16 graph atoms")?{
    if a["p"]!=surface {continue}
    let x=a["args"].as_array().ok_or("A16 event atom arguments")?;
    need(a["def"]==false&&x.len()==2,"A16 opaque predicate used outside frame role")?;
    let h=x[0]["Var"].as_u64().ok_or("A16 event head must be physical Var")?;
    let role=a["suffix"].as_str().ok_or("A16 event role suffix")?;
    need(indices.contains(&h)&&matches!(role,". agent"|". theme")&&uses.entry(h).or_default().insert(role.into()),"A16 unexpected/duplicate opaque frame role")?;
  }
  need(uses.keys().copied().collect::<BTreeSet<_>>()==indices&&uses.values().all(|s|s==&BTreeSet::from([". agent".into(),". theme".into()])),"A16 chart candidate omitted a physical exact frame or role")?;
  rows.push(json!({"candidate_index":i,"physical_role_census":uses,"complete_local_overlay_role_census":true}));
 }
 Ok(json!({"registered":true,"physical_token_indices":indices,"candidate_rows":rows,"all_retained_graphs_separately_checked":true,"complete_syntax_census_claimed":false}))
}
// Separately check the exact ordered slot projection of all A15-admitted
// typed graph diagnostics. Unsupported raw branches remain visible in A15;
// they cannot contribute a typed proof. No branch is selected by score.
fn ordered_projection(r:&Value,side:&str,surface:&str,raw:&Value)->Res<Value>{
 let key=format!("{side}_graph_diagnostics");
 let Some(diags)=r[&key].as_array()else{
   need(r["status"]=="unknown_resource_limit"&&r["positive_witnesses_emitted"]==0,"missing ordered projection diagnostic census")?;
   return Ok(json!({"status":"not_executed_resource_refusal","rows":[]}))
 };
 let expected=r["chart_gate_census"][side]["retained_for_scope"].as_u64().ok_or("A16 missing chart gate census")?;
 need(diags.len() as u64==expected,"A16 incomplete ordered graph diagnostic census")?;
 let chart=&r[format!("{side}_chart")];let ts=chart["token_spans"].as_array().ok_or("A16 ordered projection token census")?;
 let check_anchor=|i:u64,a:&Value|->bool{ts.get(i as usize).is_some_and(|t|t["index"]==i&&a["index"]==i&&a["text"]==t["surface"]&&a["start_byte"]==t["start_byte"]&&a["end_byte"]==t["end_byte"])};
 let phys=raw["physical_token_indices"].as_array().ok_or("A16 ordered physical token census")?.iter().map(|x|x.as_u64().ok_or("A16 ordered physical token index")).collect::<Result<BTreeSet<_>,_>>()?;
 let mut rows=Vec::new();
 for (i,d) in diags.iter().enumerate(){
  need(d["index"].as_u64()==Some(i as u64),"A16 ordered graph index mismatch")?;
  if d["status"]!="conditional_graph"{need(d["status"]=="unsupported_graph","A16 unknown diagnostic status")?;rows.push(json!({"candidate_index":i,"status":"unsupported_by_A15"}));continue}
  let graph=&d["graph"];let root=graph["root"].as_u64().ok_or("A16 graph root Var")?;
  let relative=&graph["relative"];
  let noms=graph["nominals"].as_array().ok_or("A16 graph nominal census")?;
  let nominal=|v:&Value|->Option<u64>{let j=v["Var"].as_u64()?;let n=noms.iter().find(|x|x["variable"]==j)?;
      if v.as_object()?.len()!=1||!check_anchor(j,&n["head"])||j==0||!check_anchor(j-1,&n["determiner"]){return None}Some(j)};
  let mut seen=BTreeSet::new();let mut uses=Vec::new();
  for ev in graph["events"].as_array().ok_or("A16 graph event census")?{
    if ev["predicate"]!=surface{continue}
    let h=ev["variable"].as_u64().ok_or("A16 event physical index")?;
    need(phys.contains(&h)&&seen.insert(h)&&check_anchor(h,&ev["head"])&&ev["head"]["text"]==surface&&ev["roles"].as_object().is_some_and(|m|m.len()==2&&m.contains_key("agent")&&m.contains_key("theme")),"A16 exact ordered event role/anchor mismatch")?;
    let a=&ev["roles"]["agent"];let t=&ev["roles"]["theme"];
    let av=nominal(a);let tv=nominal(t);
    let kind=if h==root{
      if av.is_some_and(|v|v<h)&&tv.is_some_and(|v|v>h){"active"}
      else if side=="question"&&a=="Gap"&&tv.is_some_and(|v|v>h){"root_agent_gap"}
      else if side=="question"&&t=="Gap"&&av.is_some_and(|v|v<h){"root_theme_gap"}
      else{return Err("A16 root ordered slot geometry mismatch".into())}
    }else{
      let owner=relative["nominal"].as_u64().ok_or("A16 missing relative owner")?;
      let marker=owner.checked_add(1).ok_or("A16 marker overflow")?;
      need(relative["child"]==h&&marker<h&&check_anchor(marker,&relative["marker"])&&relative["registered_support"].as_u64().is_some_and(|n|n>=2),"A16 relative owner/marker/child mismatch")?;
      if av==Some(owner)&&tv.is_some_and(|v|v>h){"child_agent_gap"}
      else if tv==Some(owner)&&av.is_some_and(|v|marker<v&&v<h){"child_theme_gap"}
      else{return Err("A16 relative ordered slot geometry mismatch".into())}
    };
    // Independently bind the checked physical arguments to the exact
    // corresponding supported *learned* Pattern3 record emitted by the
    // registered provider. No invented production/support or transfer.
    let (k,slots,v,sa,st)=match kind{
      "active"=>("C",json!(["NP","V","NP"]),1,json!({"Slot":0}),json!({"Slot":2})),
      "root_agent_gap"|"child_agent_gap"=>("G",json!(["V","NP"]),0,json!("Gap"),json!({"Slot":1})),
      "root_theme_gap"|"child_theme_gap"=>("G",json!(["NP","V"]),1,json!({"Slot":0}),json!("Gap")),
      _=>return Err("A16 unknown slot geometry".into())
    };
    let pat=json!({"kind":k,"slots":slots,"root":v,"arcs":[{"h":v,"role":". agent","args":[{"Slot":v},sa]},{"h":v,"role":". theme","args":[{"Slot":v},st]}]});
    let matches=chart["provisional_frame_provider"]["compatible_learned_patterns"].as_array().ok_or("A16 learned pattern inventory")?.iter().filter(|row|row["pattern"]==pat&&row["support"].as_u64().is_some_and(|n|n>=2)).collect::<Vec<_>>();
    need(matches.len()==1,"A16 exact learned pattern record missing or duplicated")?;
    uses.push(json!({"physical_verb_index":h,"agent":a,"theme":t,"geometry":kind,"role_slot_mapping":{"agent":0,"theme":1},"exact_learned_pattern":matches[0],"exact_learned_pattern_sha256":sha(matches[0])?}));
  }
  need(seen==phys,"A16 typed graph missing exact opaque physical event")?;
  rows.push(json!({"candidate_index":i,"status":"exact_ordered_slot_projection","uses":uses}));
 }
 Ok(json!({"status":"checked_conditional_graphs_only","rows":rows,"all_conditional_graph_diagnostics_checked":true,"complete_syntax_census_claimed":false}))
}
impl Store{
 pub fn a16_frame_acquisition(&self,req:Value)->Res<Value>{self.question_require_readonly()?;acquisition::dispatch(req).map_err(Into::into)}
 pub fn a16_frame_relative_propose(&self,req:Value)->Res<Value>{
  self.question_require_readonly()?;
  need(serde_json::to_vec(&req)?.len()<=MAX_INPUT&&req.as_object().is_some_and(|o|o.len()==4&&["state","activation","passage","question"].iter().all(|k|o.contains_key(*k))),"A16 R2 exact request fields/input budget")?;
  let p=req["passage"].as_str().ok_or("A16 passage string")?;let q=req["question"].as_str().ok_or("A16 question string")?;
  let g=self.question_book_digest()?.0;
  let mut out=json!({"schema":"idea-a16-frame-relative-v1","status":"unknown","request_sha256":sha(&req)?,"generation_sha256":g,
   "passage_sha256":raw_sha(p),"question_sha256":raw_sha(q),"frame_projection":null,"relative_receipt":null,"positive_witnesses_emitted":0,
   "complete_candidate_census":false,"positive_witness_census_complete":false,"final_answer_verified":false,"world_commitment":false,"writes":0,
   "note":"Caller-supplied authored grounded role identities and experimental teacher receipts are exact-replayed, not independently authenticated human meanings. Only one compatible SameEvent model with exact active physical slot roles admits a capsule-local surface. Historical Phase33 constructions, authored A15 relative semantics and finite positive witness proofs are reused. No persistent promotion or cross-capsule equivalence."});
  if let Some(reason)=relative::input_resource_reason(p,q){out["status"]=json!("unknown_resource_limit");out["reason"]=json!(reason);return seal(out)}
  // Exact R1 full candidate/experiment activation replays, rather than trusting
  // the caller's claimed active bit, selection, proof hash, or surviving model.
  let active=acquisition::dispatch(json!({"op":"activate","state":req["state"]})).map_err(|e|format!("A16 R1 activation refused: {e}"))?;
  need(active==req["activation"],"A16 R1 activation receipt mismatch or stale capsule")?;
  let proj=projection(&req["state"],&active)?;
  out["activation_receipt_sha256"]=active["receipt_sha256"].clone();out["capsule_sha256"]=active["capsule_sha256"].clone();out["root_sha256"]=active["root_sha256"].clone();out["frame_projection"]=proj.clone();
  if proj["admitted"]!=true{out["status"]=json!("unsupported_or_unresolved_frame_projection");return seal(out)}
  let surface=proj["surface"].as_str().ok_or("A16 projected surface")?;
  let exact_occurs=[p,q].iter().all(|x|super::chart::token_spans(x).as_array().unwrap().iter().any(|t|t["surface"]==surface));
  if !exact_occurs{out["status"]=json!("no_exact_activated_surface");return seal(out)}
  let pin=active["receipt_sha256"].as_str().ok_or("A16 activation pin")?;
  let pc=self.chart_parse_provisional_frame(p,surface,pin)?;let qc=self.chart_parse_provisional_frame(q,surface,pin)?;
  let ps=self.chart_relative_scope_evidence(p)?;let qs=self.chart_relative_scope_evidence(q)?;
  out["passage_overlay_census"]=verify_chart_projection(&pc,p,surface,pin)?;out["question_overlay_census"]=verify_chart_projection(&qc,q,surface,pin)?;
  let r=relative::propose(p,q,&pc,&ps,&qc,&qs,&g)?;
  out["passage_ordered_slot_audit"]=ordered_projection(&r,"passage",surface,&out["passage_overlay_census"])?;
  out["question_ordered_slot_audit"]=ordered_projection(&r,"question",surface,&out["question_overlay_census"])?;
  out["status"]=r["status"].clone();out["positive_witnesses_emitted"]=r["positive_witnesses_emitted"].clone();out["relative_receipt"]=r;
  seal(out)
 }
 pub fn a16_frame_relative_verify(&self,req:Value,receipt:Value)->Res<Value>{
  let exact=self.a16_frame_relative_propose(req)?;need(exact==receipt,"A16 R2 receipt mismatch or stale Store/capsule")?;
  Ok(json!({"schema":"idea-a16-frame-relative-verified-v1","receipt_sha256":exact["receipt_sha256"],"conditional_replay_verified":true,"final_answer_verified":false,"world_commitment":false,"writes":0}))
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 fn f()->(Value,Value){(json!({"root":{"surface":"zuv","frame":[{"Slot":0},{"Literal":"zuv"},{"Slot":1}],"slot_sorts":["entity","entity"]}}),json!({"payload":{"overlay_candidate_count":1,"overlay_candidates":[{"surface":"zuv","roles":[{"id":"theme","sort":"entity"},{"id":"agent","sort":"entity"}],"ordered_slots":[1,0],"model":{"program":"SameEvent","ordered_slots":[1,0]}}]}}))}
 #[test]fn projection_requires_exact_label_order_scope(){let (s,a)=f();assert_eq!(projection(&s,&a).unwrap()["admitted"],true);let mut r=a.clone();r["payload"]["overlay_candidates"][0]["ordered_slots"]=json!([0,1]);r["payload"]["overlay_candidates"][0]["model"]["ordered_slots"]=json!([0,1]);assert_eq!(projection(&s,&r).unwrap()["admitted"],false);let mut r=a.clone();r["payload"]["overlay_candidates"][0]["model"]["program"]=json!("PooledRoles");assert_eq!(projection(&s,&r).unwrap()["admitted"],false);let mut r=a.clone();let row=r["payload"]["overlay_candidates"][0].clone();r["payload"]["overlay_candidates"].as_array_mut().unwrap().push(row);r["payload"]["overlay_candidate_count"]=json!(2);assert_eq!(projection(&s,&r).unwrap()["admitted"],false);assert_eq!(projection(&s,&a).unwrap()["exact_candidate_count"],1);}
 #[test]fn exact_chart_use_census_rejects_omission(){let text="A zuv .";let chart=json!({"token_spans":super::super::chart::token_spans(text),"provenance":{"provisional_frame_activation_sha256":"pin"},"provisional_frame_provider":{"surface":"zuv","physical_token_indices":[1],"source_frame_score":0,"zero_fabricated_support":true,"candidate_census_complete":false,"exact_signature_only":true,"role_transfer":false,"compatible_learned_patterns":[]},"candidates":[{"meaning_graph":[{"p":"zuv","def":false,"suffix":". agent","args":[{"Var":1},{"Var":0}]},{"p":"zuv","def":false,"suffix":". theme","args":[{"Var":1},{"Name":"?"}]}]}]});assert!(verify_chart_projection(&chart,text,"zuv","pin").is_ok());let mut c=chart.clone();c["candidates"][0]["meaning_graph"].as_array_mut().unwrap().pop();assert!(verify_chart_projection(&c,text,"zuv","pin").is_err());}
 #[test]fn ordered_geometry_rejects_reversed_or_unowned_argument(){
  let a=|i:u64,t:&str|json!({"index":i,"start_byte":i*4,"end_byte":i*4+t.len() as u64,"text":t});
  let ts=["A","cat","zuv","a","dog"].iter().enumerate().map(|(i,t)|json!({"index":i,"start_byte":i*4,"end_byte":i*4+t.len(),"surface":t})).collect::<Vec<_>>();
  let mut r=json!({"chart_gate_census":{"passage":{"retained_for_scope":1}},"passage_chart":{"token_spans":ts,"provisional_frame_provider":{"compatible_learned_patterns":[{"support":2,"pattern":{"kind":"C","slots":["NP","V","NP"],"root":1,"arcs":[{"h":1,"role":". agent","args":[{"Slot":1},{"Slot":0}]},{"h":1,"role":". theme","args":[{"Slot":1},{"Slot":2}]}]}}]}},"passage_graph_diagnostics":[{"index":0,"status":"conditional_graph","graph":{"root":2,"relative":null,"nominals":[{"variable":1,"head":a(1,"cat"),"determiner":a(0,"A")},{"variable":4,"head":a(4,"dog"),"determiner":a(3,"a")}],"events":[{"variable":2,"predicate":"zuv","head":a(2,"zuv"),"roles":{"agent":{"Var":1},"theme":{"Var":4}}}]}}]});
  let raw=json!({"physical_token_indices":[2]});assert!(ordered_projection(&r,"passage","zuv",&raw).is_ok());let mut omitted=r.clone();omitted["passage_chart"]["provisional_frame_provider"]["compatible_learned_patterns"]=json!([]);assert!(ordered_projection(&omitted,"passage","zuv",&raw).is_err());
  let role=&mut r["passage_graph_diagnostics"][0]["graph"]["events"][0]["roles"];role["agent"]=json!({"Var":4});role["theme"]=json!({"Var":1});assert!(ordered_projection(&r,"passage","zuv",&raw).is_err());
  r["passage_graph_diagnostics"][0]["graph"]["events"][0]["roles"]=json!({"agent":{"Var":0},"theme":{"Var":4}});assert!(ordered_projection(&r,"passage","zuv",&raw).is_err());
 }

}
