//! A10b answer-blind scoped clarification and trusted process-local registry. No direct Store access,
//! no prediction, no writes. The caller must pass independently replayed
//! trusted historical/current A10 receipts; matching caller-controlled hashes
//! alone cannot authenticate receipt issuance or the current graph.
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};
type R<T>=Result<T,String>;
const MAX_A10_BYTES:usize=2*1024*1024;
const MAX_SCOPES:usize=8;
const TOP:&[&str]=&["answer","base_work","candidate_count","causes","compact_refusal","diagnostic","generation_sha256","gold_syntax_supplied","human_semantics_acquired","integrity_errors","inventory","live_candidate_count","probes","receipt_sha256","request","request_error","root_count","root_keys","schema","scope_count","scope_inventory","status","work","world_commitment"];
fn sha(v:&impl Serialize)->R<String>{Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(v).map_err(|e|e.to_string())?)))}
fn fields(v:&Value,keys:&[&str])->bool{v.as_object().is_some_and(|o|o.len()==keys.len()&&keys.iter().all(|k|o.contains_key(*k)))}
fn array<'a>(v:&'a Value,what:&str)->R<&'a Vec<Value>>{v.as_array().ok_or_else(||format!("missing {what}"))}
fn text<'a>(v:&'a Value,what:&str)->R<&'a str>{v.as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("missing {what}"))}
fn id(v:&Value)->R<&str>{let s=text(v,"typed ID")?;if s.len()>160||s.contains(':')||s.chars().any(|c|c.is_control()){return Err("invalid typed ID".into())}Ok(s)}
fn label(s:&str)->bool{!s.is_empty()&&s.len()<=160&&s.trim()==s&&!s.chars().any(char::is_control)}
fn digest(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()&&!b.is_ascii_uppercase())}
#[derive(Clone,Debug)]
pub(super) struct VerifiedReceipt {raw:Value}
impl VerifiedReceipt{
 /// This private-to-idea constructor accepts only the actual complete
 /// `Store::question` result (or the selected evaluator's fresh under-lock
 /// unscoped replay result). It checks exact wire schema/size/digest/flags;
 /// it does NOT claim an independent second replay. No untrusted request
 /// body invokes this constructor; historical trusted issuance is retained
 /// in the process-local registry, not established from receipt hashes.
 pub(super) fn from_actual_store(provided:&Value)->R<Self>{
  if serde_json::to_vec(provided).map_err(|e|e.to_string())?.len()>MAX_A10_BYTES||!fields(provided,TOP)||provided["schema"]!="idea-a10-unified-question-receipt-v1"||provided["compact_refusal"]!=false{return Err("not an exact complete actual Store A10 receipt".into())}
  let mut v=provided.clone();let h=v.as_object_mut().unwrap().remove("receipt_sha256").ok_or("missing authority digest")?;
  if h!=sha(&v)?||!provided["generation_sha256"].as_str().is_some_and(digest)||provided["world_commitment"]!=false||provided["human_semantics_acquired"]!=false||provided["gold_syntax_supplied"]!=false{return Err("A10 receipt digest/flags mismatch".into())}
  Ok(Self{raw:provided.clone()})
 }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Descriptor {scope:Value,alias:String,byte_span:[usize;2],token_span:[usize;2],class_alias:String,place_alias:String,label:String,id:String,meaning_inventory_sha256:String}
impl Descriptor{
 fn new(scope:Value,alias:String,byte_span:[usize;2],token_span:[usize;2],class_alias:String,place_alias:String)->R<Self>{
  let display=if scope["kind"]=="interval"{format!("{alias} (ticks {} < t ≤ {})",scope["start"],scope["end"])}else{return Err("pilot interval descriptor only".into())};
  let id=sha(&json!([scope,alias,byte_span,token_span,class_alias,place_alias]))?;
  Ok(Self{scope,alias,byte_span,token_span,class_alias,place_alias,label:display,id,meaning_inventory_sha256:String::new()})
 }
}
#[derive(Clone,Debug)]
struct Choices{descriptors:Vec<Descriptor>,conditional_point_roots:Vec<String>}
fn extent(s:&Value)->Value{
 if s["kind"]=="interval"{json!({"kind":"interval","interval_id":s["interval_id"],"start":s["start"],"end":s["end"]})}else{json!({"kind":"point_ticks","ticks":s["ticks"]})}
}
fn request_ok(r:&Value)->bool{
 fields(&r["request"],&["question","scope"])&&fields(&r["request"]["scope"],&["ledger","world","extent"])&&
 r["request"]["question"].as_str().is_some_and(|q|!q.is_empty()&&q.len()<=1024)&&id(&r["request"]["scope"]["ledger"]).is_ok()&&id(&r["request"]["scope"]["world"]).is_ok()
}
fn complete(r:&Value)->bool{request_ok(r)&&r["integrity_errors"].as_array().is_some_and(Vec::is_empty)&&r["request_error"].is_null()&&r["work"]["cap_complete"]==true&&r["work"]["inventory_complete"]==true&&r["work"]["scope_resolved"]==true}
fn actual_manifest<'a>(r:&'a Value)->R<&'a Value>{
 let c=&r["inventory"]["manifest_catalogue"]["interval"];
 if c["status"]!="verified"||c["scene"]["manifest"]["ledger"]!=r["request"]["scope"]["ledger"]||c["scene"]["manifest"]["world"]!=r["request"]["scope"]["world"]{return Err("unverified exact interval manifest".into())}
 Ok(&c["scene"]["manifest"])
}
fn span(v:&Value)->R<[usize;2]>{let a: [usize;2]=serde_json::from_value(v.clone()).map_err(|_|"invalid alias span")?;if a[0]>=a[1]{return Err("empty alias span".into())}Ok(a)}
fn exact_alias(manifest:&Value,kind:&str,id:&Value,phrase:&str)->R<()>{
 if !label(phrase)||array(&manifest["aliases"],"manifest aliases")?.iter().filter(|a|a["kind"]==kind&&a["id"]==*id&&a["text"]==phrase).count()!=1{return Err("unverified manifest alias label".into())}Ok(())
}
fn binding_scope(m:&Value,b:&Value)->Value{json!({"ledger":m["ledger"],"world":m["world"],"kind":"interval","class_id":b["class_id"],"place_id":b["place_id"],"interval_id":b["interval_id"],"start":b["endpoints"][0],"end":b["endpoints"][1]})}
fn descriptor(m:&Value,inv:&Value,b:&Value,raw:&str)->R<Descriptor>{
 let s=binding_scope(m,b);for k in ["class_id","place_id","interval_id"]{id(&s[k])?;}
 let start=s["start"].as_u64().ok_or("invalid interval start")?;let end=s["end"].as_u64().ok_or("invalid interval end")?;
 if start>=end||end>20||array(&m["intervals"],"manifest intervals")?.iter().filter(|i|i["id"]==s["interval_id"]&&i["start"]==s["start"]&&i["end"]==s["end"]).count()!=1{return Err("interval identity/endpoints mismatch".into())}
 let mut spans=Vec::new();let mut phrases=Vec::new();
 for (kind,key) in [("class","class_id"),("place","place_id"),("interval","interval_id")]{
  let a=&b[format!("{kind}_alias")];let phrase=text(&a["phrase"],"bound alias")?;
  if a["identity"]!=s[key]||a["kind"]!=kind{return Err("bound alias kind/identity mismatch".into())}
  exact_alias(m,kind,&s[key],phrase)?;
  let hits=array(&inv["hits"],"alias hits")?.iter().filter(|h|h["alias"]==*a).collect::<Vec<_>>();
  if hits.len()!=1{return Err("alias hit not unique for binding".into())}
  let byte=span(&hits[0]["byte_span"])?;let tok=span(&hits[0]["token_span"])?;
  if raw.get(byte[0]..byte[1])!=Some(phrase){return Err("raw span mismatch".into())}
  spans.push((byte,tok));phrases.push(phrase.to_string());
 }
 if spans[0].0[1]>spans[1].0[0]||spans[1].0[1]>spans[2].0[0]||spans[0].1[1]>spans[1].1[0]||spans[1].1[1]>spans[2].1[0]{return Err("overlapping or reordered binding spans".into())}
 Descriptor::new(s,phrases[2].clone(),spans[2].0,spans[2].1,phrases[0].clone(),phrases[1].clone())
}
fn choices(r:&Value)->R<Choices>{
 if !complete(r)||r["status"]!="abstain_ambiguous_scope"||!r["request"]["scope"]["extent"].is_null(){return Err("no complete unscoped ambiguity".into())}
 let causes=array(&r["causes"],"causes")?;
 if causes.iter().any(|c|c!="abstain_ambiguous_scope"&&c!="abstain_unresolved_evidence"){return Err("higher-priority or incompatible blocker".into())}
 let m=actual_manifest(r)?;let raw=text(&r["request"]["question"],"raw question")?;
 let mut byscope=BTreeMap::<String,Descriptor>::new();let mut conditional=vec![];let mut observed_scope_keys=BTreeSet::new();let mut meaning_rows=Vec::<Value>::new();let mut executable_pair:Option<Value>=None;let mut per_interval_root_scopes=Vec::<BTreeSet<String>>::new();
 for outer in array(&r["probes"],"root probes")?{let p=&outer["probe"];let key=text(&outer["root_key"],"root key")?;
  if p["disposition"]=="excluded"{continue}
  let rows=array(&p["rows"],"raw candidate rows")?;
  if key.starts_with("a9x-event:")||key.starts_with("a9y-factor:"){
   // C7 special: point-family blockers remain unresolved. They may become
   // typed-disjoint ONLY when the user explicitly selects an authenticated
   // interval and the actual A10 controller reruns. Never infer absence alone.
   let a=&p["authority"];let family=if key.starts_with("a9x-event:"){"a9x"}else{"a9y"};
   let d=&a["historical_descriptor"];let typed=if family=="a9x"{d["schema"]=="idea-a10-a9x-historical-descriptor-v1"&&d["historical_descriptor_replayed"]==true}else{d["schema"]=="idea-a10-a9y-historical-lexical-superset-v1"&&d["historical_raw_structure_replayed"]==true&&d["operator_values_used_for_exclusion"]==false};
   if !typed||p["disposition"]!="unresolved"||p["reason"]!="unresolved_query_scene"||!rows.is_empty()||!p["scope"].is_null()||!a["candidate_scopes"].as_array().is_some_and(Vec::is_empty)||a["family"]!=family||!a["historical_descriptor"].is_object()||a["historical_descriptor"]["current_semantic_authority_claimed"]!=false||a["historical_descriptor"]["root_key"]!=key||r["inventory"]["manifest_catalogue"]["point"]["status"]!="verified_absent_manifest"{return Err("unresolved non-disjoint point blocker".into())}
   conditional.push(key.to_string());continue
  }
  if !key.starts_with("a9z-interval:")||p["disposition"]!="unresolved"||p["reason"]!="ambiguous_missing_or_extra_interval_alias_cover"||rows.is_empty(){return Err("unresolved non-selectable authority".into())}
  let a=&p["authority"];let inv=&a["binding_inventory"];
  if a["query_scene"]["scene_digest"]!=r["inventory"]["manifest_catalogue"]["interval"]["scene"]["scene_digest"]||a["historical_policy_replay_proved"]!=true||!(a["current_source_equality"]["exact_models"]==true&&a["current_source_equality"]["exact_operators"]==true&&a["current_source_equality"]["exact_pin"]==true)||a["current_proof_validity_claimed"]!=true{return Err("unverified interval authority grounding".into())}
  let bindings=array(&inv["bindings"],"binding alternatives")?;let hits=array(&inv["hits"],"alias hits")?;
  if !(2..=MAX_SCOPES).contains(&bindings.len())||hits.len()!=bindings.len()+2{return Err("unresolved extra hits or non-bounded coverage".into())}
  let hyps=array(&a["active_raw_hypotheses"],"raw active hypotheses")?;if hyps.is_empty()||hyps.len()>4096{return Err("raw model denominator invalid".into())}
  let first=bindings.first().ok_or("missing bindings")?;
  if hits.iter().filter(|h|h["alias"]["kind"]=="class").count()!=1||hits.iter().filter(|h|h["alias"]["kind"]=="place").count()!=1||hits.iter().filter(|h|h["alias"]["kind"]=="interval").count()!=bindings.len(){return Err("competing class/place or extra alias hits".into())}
  let grounds=array(&a["groundings"],"complete interpretation groundings")?;
  if grounds.len()!=bindings.len(){return Err("grounding denominator mismatch".into())}
  let mut prior_identities:Option<Vec<Value>>=None;let mut root_scopes=BTreeSet::new();
  for (bi,b) in bindings.iter().enumerate(){
   if ["class_alias","place_alias","before_class","between_class_place","tail"].iter().any(|k|b[*k]!=first[*k]){return Err("rephrase_referent".into())}
   let d=descriptor(m,inv,b,raw)?;let related=rows.iter().filter(|x|x["identity"]["binding_index"].as_u64()==Some(bi as u64)).collect::<Vec<_>>();
   if related.len()!=hyps.len()||related.iter().any(|x|x["scope"]!=d.scope){return Err("incomplete binding/model row inventory".into())}
   let ground=grounds.iter().filter(|g|g["binding_index"].as_u64()==Some(bi as u64)).collect::<Vec<_>>();if ground.len()!=1{return Err("grounding identity mismatch".into())}
   let interpretations=array(&ground[0]["interpretation_inventory"],"interpretation inventory")?;if interpretations.len()!=hyps.len(){return Err("incomplete interpretation inventory".into())}
   let mut seen=BTreeSet::new();let mut identities=vec![];
   for row in related{
    let i=&row["identity"];let hi=i["hypothesis_index"].as_u64().ok_or("missing hypothesis index")? as usize;
    if hi>=hyps.len()||!seen.insert(hi)||i["hypothesis"]!=hyps[hi]||i["family"]!="a9z"||format!("a9z-interval:{}",text(&i["inquiry_id"],"inquiry ID")?)!=key{return Err("raw active model identity mismatch".into())}
    let matching=interpretations.iter().filter(|p|p["hypothesis"]==i["hypothesis"]&&p["operator_id"]==i["operator_id"]&&p["operator_evidence_id"]==i["operator_evidence_id"]&&p["q_phrase"]==i["q_phrase"]&&p["t_phrase"]==i["t_phrase"]&&p["refusal"].is_null()).count();
    if matching!=1||i["operator_id"].as_str().is_none_or(str::is_empty)||!i["operator_evidence_id"].as_str().is_some_and(digest){return Err("unresolved exact interpretation/proof".into())}
    let pair=json!({"operator_id":i["operator_id"],"program":i["hypothesis"]["program"],"operator_evidence_id":i["operator_evidence_id"]});
    if executable_pair.as_ref().is_some_and(|p|p!=&pair){return Err("competing executable meanings; extent choice cannot choose a program".into())}executable_pair=Some(pair);
    let mut norm=i.clone();norm.as_object_mut().ok_or("identity not object")?.remove("binding_index");identities.push(norm);
   }
   identities.sort_by_key(|i|serde_json::to_string(i).unwrap_or_default());
   if prior_identities.as_ref().is_some_and(|x|x!=&identities){return Err("different raw model inventories across scope alternatives".into())}
   if prior_identities.is_none(){prior_identities=Some(identities.clone());for mut i in identities{ i.as_object_mut().unwrap().remove("operator_evidence_id");meaning_rows.push(json!({"root_key":key,"identity":i}));}}
   // Raw answers are deliberately NEVER inspected for presentation.
   let key=sha(&d.scope)?;observed_scope_keys.insert(key.clone());if !root_scopes.insert(key.clone()){return Err("duplicate physical scope binding".into())}
   if let Some(old)=byscope.insert(key,d.clone()){if old!=d{return Err("same scope has incompatible display descriptor".into())}}
  }
  if rows.iter().any(|x|x["identity"]["binding_index"].as_u64().is_none_or(|i|i as usize>=bindings.len())){return Err("orphan row".into())}
  per_interval_root_scopes.push(root_scopes);
 }
 let declared=array(&r["scope_inventory"],"scope inventory")?.iter().map(sha).collect::<R<BTreeSet<_>>>()?;
 if per_interval_root_scopes.is_empty()||per_interval_root_scopes.iter().any(|s|s!=&declared)||declared!=observed_scope_keys||declared.len()!=r["scope_count"].as_u64().unwrap_or(0)as usize||!(2..=MAX_SCOPES).contains(&declared.len()){return Err("scope inventory incomplete".into())}
 meaning_rows.sort_by_key(|i|serde_json::to_string(i).unwrap_or_default());let meaning_sha=sha(&meaning_rows)?;
 let mut descriptors=byscope.into_values().collect::<Vec<_>>();
 for d in &mut descriptors{d.meaning_inventory_sha256=meaning_sha.clone();d.id=sha(&json!([d.scope,d.alias,d.byte_span,d.token_span,d.class_alias,d.place_alias,d.meaning_inventory_sha256]))?;}
 let first=descriptors.first().ok_or("no scope descriptors")?;
 if descriptors.iter().any(|d|d.scope["ledger"]!=first.scope["ledger"]||d.scope["world"]!=first.scope["world"]||d.scope["class_id"]!=first.scope["class_id"]||d.scope["place_id"]!=first.scope["place_id"]||d.alias!=first.alias||d.class_alias!=first.class_alias||d.place_alias!=first.place_alias||d.byte_span!=first.byte_span||d.token_span!=first.token_span){return Err("rephrase_referent".into())}
 if descriptors.iter().map(|d|&d.label).collect::<BTreeSet<_>>().len()!=descriptors.len()||descriptors.iter().map(|d|sha(&extent(&d.scope))).collect::<R<BTreeSet<_>>>()?.len()!=descriptors.len(){return Err("rephrase_referent".into())}
 descriptors.sort_by(|a,b|a.alias.cmp(&b.alias).then(a.scope["start"].as_u64().cmp(&b.scope["start"].as_u64())).then(a.scope["end"].as_u64().cmp(&b.scope["end"].as_u64())));conditional.sort();Ok(Choices{descriptors,conditional_point_roots:conditional})
}
/// Independently validates the actual fresh unscoped receipt produced under the
/// *same* read-only lock/meter as the selected evaluator. This function binds
/// referent/meaning descriptors to a strict explicit request; never grants
/// user issuance authority from caller data. The live session separately
/// validates the process-local random handle and original issuance.
pub(super) fn validate_current_selected_extent(replay:&Value,fresh_request:&Value)->R<Value>{
 let trusted=VerifiedReceipt::from_actual_store(replay)?;
 let c=choices(&trusted.raw)?;
 if !fields(fresh_request,&["question","scope"])||!fields(&fresh_request["scope"],&["ledger","world","extent"]){return Err("invalid exact selected request fields".into())}
 let ext=&fresh_request["scope"]["extent"];
 if !fields(ext,&["kind","interval_id","start","end"])||ext["kind"]!="interval"{return Err("A10b selects exactly one authenticated interval extent".into())}
 let mut unscoped=fresh_request.clone();unscoped["scope"]["extent"]=Value::Null;
 if unscoped!=trusted.raw["request"]{return Err("selected request changes original raw question or locator".into())}
 let selected=c.descriptors.iter().filter(|d|extent(&d.scope)==*ext).collect::<Vec<_>>();
 if selected.len()!=1{return Err("selected extent does not identify one exact current physical scope".into())}
 Ok(json!({"schema":"idea-a10b-current-selected-descriptor-v1","selected_descriptor":selected[0],"descriptors":c.descriptors,"conditional_point_roots":c.conditional_point_roots,
   "selected_extent":ext,"original_request_sha256":sha(&unscoped)?,"current_authority_receipt_sha256":replay["receipt_sha256"],"generation_sha256":replay["generation_sha256"]}))
}
fn token(nonce:&str,r:&Value,descriptor_id:&str)->R<String>{sha(&json!(["a10b-selection-v1",nonce,r["receipt_sha256"],r["generation_sha256"],r["request"],descriptor_id]))}
#[derive(Clone,Debug)]
struct IssuedClarification {trusted:VerifiedReceipt,nonce:String,private_receipt:Value,descriptors:Vec<Descriptor>}
impl IssuedClarification{
 pub fn private_receipt(&self)->&Value{&self.private_receipt}
 /// This object alone is safe to send to user-facing presentation. Private
 /// full authority receipt / raw candidates and previous truths stay internal.
 pub fn presentation(&self)->&Value{&self.private_receipt["presentation"]}
}
fn observation_request(r:&Value)->Option<(Value,Value)>{
 // Unique verified *explicitly bound* interval with actual typed unknown
 // member coverage. No inference from unresolved generic error strings.
 if !complete(r)||r["status"]!="abstain_unresolved_evidence"||r["causes"]!=json!(["abstain_unresolved_evidence"]){return None}
 let scopes=r["scope_inventory"].as_array()?;if scopes.len()!=1{return None}let s=&scopes[0];
 if s["kind"]!="interval"||r["request"]["scope"]["extent"]!=extent(s){return None}
 let m=actual_manifest(r).ok()?;let mut member_ids=BTreeSet::new();let mut exact_scope=None;let mut class_label=None;let mut site_label=None;
 for outer in r["probes"].as_array()?{let p=&outer["probe"];if p["disposition"]=="excluded"{continue}let a=&p["authority"];
  if !outer["root_key"].as_str()?.starts_with("a9z-interval:")||p["disposition"]!="candidate"||!a["groundings"].is_array(){return None}
  for g in a["groundings"].as_array()?{
   let ev=g["evaluation"]["interpretation_evaluations"].as_array()?;
   if ev.is_empty()||ev.iter().any(|e|!e["interpretation"]["refusal"].is_null()||!e["completion"]["answer"].is_null()||e["completion"]["unknown"].as_u64().unwrap_or(0)==0){return None}
   let scope=&g["scope"];if scope["class_id"]!=s["class_id"]||scope["place_id"]!=s["place_id"]||scope["interval_id"]!=s["interval_id"]||scope["start"]!=s["start"]||scope["end"]!=s["end"]{return None}
   if let Some(prev)=&exact_scope{if prev!=scope{return None}}else{exact_scope=Some(scope.clone())}
   for o in scope["objects"].as_array()?{if o["member"]==true&&o["coverage"].is_null(){member_ids.insert(o["object_id"].as_str()?.to_string());}}
  }
  let b=a["binding_inventory"]["bindings"].as_array()?;if b.len()!=1{return None}
  class_label=Some(b[0]["class_alias"]["phrase"].as_str()?.to_string());site_label=Some(b[0]["place_alias"]["phrase"].as_str()?.to_string());
 }
 if member_ids.len()!=1||exact_scope.as_ref()?.get("objects")?.as_array()?.iter().filter(|o|o["member"]==true).count()!=1{return None}let class=class_label?;let site=site_label?;
 exact_alias(m,"class",&s["class_id"],&class).ok()?;exact_alias(m,"place",&s["place_id"],&site).ok()?;
 let places=m["places"].as_array()?;if places.len()!=2{return None}let other=places.iter().find(|p|**p!=s["place_id"])?;
 let other_labels=m["aliases"].as_array()?.iter().filter(|a|a["kind"]=="place"&&a["id"]==*other).filter_map(|a|a["text"].as_str()).collect::<BTreeSet<_>>();if other_labels.len()!=1{return None}let other_label=*other_labels.iter().next()?;
 if !label(other_label){return None}
 let prompt=json!({"question":format!("Can you provide the complete transition log for the {class} between {site} and {other_label} (ticks {} < t ≤ {}), including occupancy at both endpoints and all transitions?",s["start"],s["end"]),"labels":[]});
 let gap=json!({"kind":"complete_transition_coverage","scope":s,"member_ids":member_ids,"site_pair":[s["place_id"],other],"required":["start_occupancy","all_ordered_transition_witnesses","end_occupancy","complete_interval_attestation"],"request_only":true,"writes":0});Some((prompt,gap))
}
/// Neutral typed need-observation prompt for a fresh *selected A10b* interval
/// with exact scope + valid interpretations but missing witnessed coverage. It
/// inspects actual selected grounds, never an edited fictional binder result.
/// The caller invokes this only on a current unresolved scoped reduction.
pub(super) fn selected_observation_request(replay:&Value,selected_request:&Value,parts:&[Value])->Option<(Value,Value)>{
 let valid=validate_current_selected_extent(replay,selected_request).ok()?;
 let d=&valid["selected_descriptor"];let scope=&d["scope"];let m=actual_manifest(replay).ok()?;
 let class=d["class_alias"].as_str()?;let site=d["place_alias"].as_str()?;
 exact_alias(m,"class",&scope["class_id"],class).ok()?;exact_alias(m,"place",&scope["place_id"],site).ok()?;
 let places=m["places"].as_array()?;if places.len()!=2{return None}let other=places.iter().find(|p|**p!=scope["place_id"])?;
 let labels=m["aliases"].as_array()?.iter().filter(|a|a["kind"]=="place"&&a["id"]==*other).filter_map(|a|a["text"].as_str()).collect::<BTreeSet<_>>();
 if labels.len()!=1{return None}let other_label=*labels.iter().next()?;if !label(other_label){return None}
 let expected=replay["probes"].as_array()?.iter().filter(|p|p["root_key"].as_str().is_some_and(|k|k.starts_with("a9z-interval:"))&&p["probe"]["disposition"]!="excluded").filter_map(|p|p["root_key"].as_str()).collect::<BTreeSet<_>>();
 let mut seen=BTreeSet::new();let mut member_ids=BTreeSet::new();let mut scope_pins=BTreeSet::new();
 for part in parts{
  let key=part["root_key"].as_str()?;if !expected.contains(key)||!seen.insert(key){return None}
  let g=&part["selected_grounding"];let s=&g["scope"];
  if s["class_id"]!=scope["class_id"]||s["place_id"]!=scope["place_id"]||s["interval_id"]!=scope["interval_id"]||s["start"]!=scope["start"]||s["end"]!=scope["end"]{return None}
  let objects=s["objects"].as_array()?;let member=objects.iter().filter(|o|o["member"]==true).collect::<Vec<_>>();
  // No fabricated display alias for internal object ID. Initial prompt can
  // name the unambiguous single-member class, not an unnamed multi-member.
  if member.len()!=1||!member[0]["coverage"].is_null(){return None}
  let member_id=member[0]["object_id"].as_str()?;member_ids.insert(member_id.to_string());scope_pins.insert(s["scope_pin"].as_str()?.to_string());
  let ev=g["evaluation"]["interpretation_evaluations"].as_array()?;if ev.is_empty(){return None}
  for e in ev{
   if !e["interpretation"]["refusal"].is_null()||!e["answer"].is_null()||!e["completion"]["answer"].is_null()||e["completion"]["unknown"].as_u64().unwrap_or(0)==0{return None}
   let members=e["members"].as_array()?;if !members.iter().any(|o|o["object_id"]==member_id&&o["value"].is_null()&&o["supporting_coverage"].is_null()){return None}
  }
 }
 if seen!=expected||member_ids.len()!=1||expected.is_empty(){return None}
 let prompt=json!({"question":format!("Can you provide the complete transition log for the {class} between {site} and {other_label} (ticks {} < t ≤ {}), including occupancy at both endpoints and all transitions?",scope["start"],scope["end"]),"labels":[]});
 let gap=json!({"kind":"complete_transition_coverage","scope":scope,"member_ids":member_ids,"site_pair":[scope["place_id"],other],"scope_pins":scope_pins,"required":["start_occupancy","all_ordered_transition_witnesses","end_occupancy","complete_interval_attestation"],"request_only":true,"writes":0});Some((prompt,gap))
}
fn clarify(trusted:&VerifiedReceipt,nonce:&str)->R<IssuedClarification>{
 if !label(nonce){return Err("invalid issuance nonce".into())}let r=&trusted.raw;
 let mut mode="withhold";let mut presentation_reason=String::from("no_selectable_verified_scope");let mut presentation=Value::Null;let mut options=vec![];let mut conditional=vec![];let mut descriptors=vec![];let mut observation=Value::Null;
 match choices(r){Ok(c)=>{mode="choose_extent";presentation_reason="same_span_interval_referent_choices".into();conditional=c.conditional_point_roots;descriptors=c.descriptors;
  let labels=descriptors.iter().map(|d|d.label.clone()).chain(std::iter::once("Neither / not sure".into())).collect::<Vec<_>>();
  presentation=json!({"question":"Which logged interval do you mean?","labels":labels});
  for d in &descriptors{options.push(json!({"token":token(nonce,r,&d.id)?,"label":d.label,"descriptor":d}));}
  options.push(json!({"token":token(nonce,r,"neither")?,"label":"Neither / not sure","descriptor":null}));
 },Err(e) if e=="rephrase_referent"||(r["status"]=="abstain_ambiguous_scope"&&!r["request"]["scope"]["extent"].is_null()&&complete(r))=>{mode="rephrase_referent";presentation_reason="needs_more_specific_referent".into();presentation=json!({"question":"Which exact referent or logged extent do you mean? Please name it in your own words.","labels":[]});},Err(e)=>{
  presentation_reason=e;
  if complete(r)&&r["status"]=="conditional_executable_consensus"{mode="no_clarification";presentation_reason="current_consensus_no_clarification".into()}
  else if let Some((p,g))=observation_request(r){mode="request_observation";presentation_reason="complete_transition_coverage_needed".into();presentation=p;observation=g;}
 }}
 let mut private=json!({"schema":"idea-a10b-clarification-receipt-v1","mode":mode,"presentation_reason":presentation_reason,"nonce":nonce,"authority_receipt_sha256":r["receipt_sha256"],"authority_receipt":r,"presentation":presentation,"presentation_sha256":if presentation.is_null(){None}else{Some(sha(&presentation)?)},"options":options,"conditional_unresolved_point_roots":conditional,"observation_request":observation,"human_semantics_acquired":false,"world_commitment":false,"writes":0});
 private["receipt_sha256"]=json!(sha(&private)?);
 if serde_json::to_vec(&private).map_err(|e|e.to_string())?.len()>MAX_A10_BYTES{return Err("complete clarification receipt exceeds exact 2 MiB bound".into())}
 Ok(IssuedClarification{trusted:trusted.clone(),nonce:nonce.into(),private_receipt:private,descriptors})
}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]struct Selection{receipt_sha256:String,token:String}
fn selected(status:&str,request:Option<Value>)->Value{let reason=match status{"invalid_selection"=>"invalid_or_expired_trusted_issuance_handle","stale_scope_selection"=>"current_exact_descriptor_or_authority_changed","no_scope_selected"=>"person_chose_neither_or_not_sure","fresh_question"=>"trusted_extent_selected_and_current_descriptor_revalidated",_=>"selection_refused"};json!({"schema":"idea-a10b-selection-v1","status":status,"reason":reason,"fresh_request":request,"writes":0,"learning":false,"world_commitment":false})}
/// Requires exact previously issued private receipt held in trusted memory;
/// not a caller-recomputed unkeyed hash. Current actual replay is separate.
fn select(issued:&IssuedClarification,supplied:&Value,selection:Value,current:&VerifiedReceipt)->R<Value>{
 let sel:Selection=match serde_json::from_value(selection){Ok(s)=>s,Err(_)=>return Ok(selected("invalid_selection",None))};
 if supplied!=issued.private_receipt()||clarify(&issued.trusted,&issued.nonce)?.private_receipt!=*supplied||supplied["receipt_sha256"]!=sel.receipt_sha256||supplied["mode"]!="choose_extent"{return Ok(selected("invalid_selection",None))}
 let matches=array(&supplied["options"],"issued choices")?.iter().filter(|o|o["token"]==sel.token).collect::<Vec<_>>();if matches.len()!=1{return Ok(selected("invalid_selection",None))}
 if matches[0]["descriptor"].is_null(){return Ok(selected("no_scope_selected",None))}
 let d:Descriptor=serde_json::from_value(matches[0]["descriptor"].clone()).map_err(|e|e.to_string())?;
 let c=match choices(&current.raw){Ok(c)=>c,Err(_)=>return Ok(selected("stale_scope_selection",None))};
 if current.raw["request"]!=issued.trusted.raw["request"]||c.descriptors!=issued.descriptors||json!(c.conditional_point_roots)!=supplied["conditional_unresolved_point_roots"]||c.descriptors.iter().filter(|x|*x==&d).count()!=1{return Ok(selected("stale_scope_selection",None))}
 let mut request=issued.trusted.raw["request"].clone();request["scope"]["extent"]=extent(&d.scope);
 // No answer, no fresh prediction here; only actual current A10 evaluation
 // on this new strict explicit extent can resolve earlier conditional blocks.
 Ok(selected("fresh_question",Some(request)))
}
/// Stage-only trusted process-local registry. Actual service must construct
/// current VerifiedReceipt from a fresh actual read-only Store replay before
/// invoking select_handle. Public UI gets only visible prompt and random
/// opaque handles; it never receives nonce, raw candidate truth or receipt.
const MAX_ISSUANCES:usize=8;const MAX_REGISTRY_BYTES:usize=16*1024*1024;
struct RegistryEntry{issue:IssuedClarification,handles:BTreeMap<String,String>,bytes:usize}
#[derive(Default)]pub(super) struct IssuanceRegistry{entries:BTreeMap<String,RegistryEntry>,bytes:usize}
fn opaque()->R<String>{let mut b=[0u8;32];getrandom::fill(&mut b).map_err(|e|format!("secure option handle RNG unavailable: {e}"))?;Ok(b.iter().map(|x|format!("{x:02x}")).collect())}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]struct HandleSelection{issuance_id:String,option_handle:String}
impl IssuanceRegistry{
 pub(super) fn issue(&mut self,verified:&VerifiedReceipt)->R<(Value,Value)>{
  let issue=clarify(verified,&opaque()?)?;
  if issue.private_receipt()["mode"]!="choose_extent"{return Ok((json!({"issuance_id":null,"presentation":issue.presentation(),"option_handles":[]}),issue.private_receipt().clone()))}
  if self.entries.len()>=MAX_ISSUANCES{return Err("outstanding issuance count cap".into())}
  let issuance_id=opaque()?;if self.entries.contains_key(&issuance_id){return Err("opaque issuance collision".into())}
  let mut handles=BTreeMap::new();let mut public_handles=vec![];
  for option in array(&issue.private_receipt()["options"],"issued choices")?{
   let opaque_handle=opaque()?;if self.entries.values().any(|e|e.handles.contains_key(&opaque_handle))||handles.insert(opaque_handle.clone(),text(&option["token"],"internal token")?.to_string()).is_some(){return Err("opaque option collision".into())}
   public_handles.push(json!({"label":option["label"],"option_handle":opaque_handle}));
  }
  // Count both retained exact authority copies in the staging object plus
  // handle maps and issuance id; no claim that this is measured process RSS.
  let bytes=serde_json::to_vec(&issue.private_receipt).map_err(|e|e.to_string())?.len().checked_add(serde_json::to_vec(&issue.trusted.raw).map_err(|e|e.to_string())?.len()).and_then(|n|n.checked_add(serde_json::to_vec(&handles).ok()?.len())).and_then(|n|n.checked_add(issuance_id.len())).ok_or("registry byte overflow")?;
  if self.bytes.checked_add(bytes).is_none_or(|n|n>MAX_REGISTRY_BYTES){return Err("trusted issuance byte cap".into())}
  let public=json!({"issuance_id":issuance_id,"presentation":issue.presentation(),"option_handles":public_handles});
  // Private audit envelope explicitly records random handle-to-issued-option
  // association. It is not itself an authorization substitute for registry.
  let mut private=json!({"schema":"idea-a10b-trusted-issuance-audit-v1","issuance_id":issuance_id,"handle_to_internal_token":handles,"clarification_receipt":issue.private_receipt});
  private["issuance_sha256"]=json!(sha(&private)?);
  if serde_json::to_vec(&private).map_err(|e|e.to_string())?.len()>MAX_A10_BYTES{return Err("complete issuance audit exceeds exact 2 MiB bound".into())}
  self.entries.insert(issuance_id,RegistryEntry{issue,handles,bytes});self.bytes+=bytes;Ok((public,private))
 }

}
/// A short-lived internal selection request. No public deserialization and no
/// caller-supplied scope. It is generated only by a matching live random
/// registry issuance+handle pair, and revalidated against the unchanged
/// registry entry at actual current evaluation time.
pub(super) struct PreparedSelection {issuance_id:String,option_handle:String,internal_token:String,original_request:Value}
impl PreparedSelection {pub(super) fn original_request(&self)->Value{self.original_request.clone()}}
pub(super) enum PrepareHandle {Immediate(Value),Selected(PreparedSelection)}
impl IssuanceRegistry {
 fn consume(&mut self,id:&str)->R<()> {
  let removed=self.entries.remove(id).ok_or("issuance vanished")?;
  self.bytes=self.bytes.checked_sub(removed.bytes).ok_or("registry byte underflow")?;Ok(())
 }
 pub(super) fn prepare_handle(&mut self,selection:Value)->R<PrepareHandle>{
  let req:HandleSelection=match serde_json::from_value(selection){Ok(r)=>r,Err(_)=>return Ok(PrepareHandle::Immediate(selected("invalid_selection",None)))};
  let Some(entry)=self.entries.get(&req.issuance_id)else{return Ok(PrepareHandle::Immediate(selected("invalid_selection",None)))};
  let Some(t)=entry.handles.get(&req.option_handle)else{return Ok(PrepareHandle::Immediate(selected("invalid_selection",None)))};
  let opts=array(&entry.issue.private_receipt()["options"],"trusted issued options")?;
  let matches=opts.iter().filter(|o|o["token"]==*t).collect::<Vec<_>>();
  if matches.len()!=1{return Ok(PrepareHandle::Immediate(selected("invalid_selection",None)))}
  if matches[0]["descriptor"].is_null(){self.consume(&req.issuance_id)?;return Ok(PrepareHandle::Immediate(selected("no_scope_selected",None)))}
  Ok(PrepareHandle::Selected(PreparedSelection{issuance_id:req.issuance_id,option_handle:req.option_handle,internal_token:t.clone(),original_request:entry.issue.trusted.raw["request"].clone()}))
 }
 /// Called exclusively inside actual selected evaluation, after fresh
 /// complete unscoped A10 authority has been reconstructed in the same
 /// generation/work meter. Stale or incomplete current receipts never select.
 pub(super) fn revalidate_prepared(&mut self,prepared:PreparedSelection,replayed:&Value)->R<Value>{
  let Some(entry)=self.entries.get(&prepared.issuance_id)else{return Ok(selected("invalid_selection",None))};
  if entry.handles.get(&prepared.option_handle)!=Some(&prepared.internal_token)||entry.issue.trusted.raw["request"]!=prepared.original_request{return Ok(selected("invalid_selection",None))}
  let input=json!({"receipt_sha256":entry.issue.private_receipt()["receipt_sha256"],"token":prepared.internal_token});
  let out=match VerifiedReceipt::from_actual_store(replayed){Ok(current)=>select(&entry.issue,entry.issue.private_receipt(),input,&current)?,Err(e)=>{let mut out=selected("stale_scope_selection",None);out["refusal_detail"]=json!(e);out}};
  if matches!(out["status"].as_str(),Some("fresh_question"|"no_scope_selected"|"stale_scope_selection")){self.consume(&prepared.issuance_id)?;}
  Ok(out)
 }
}
