//! A9p read-only feasibility of learning an existing opaque finite Nat inquiry.
//! Replays the actual catalog/current survivor classes; no annotations, target
//! formula, reserve counts, policy activation, measurement or corpus loader.
//! A sealed bank count is usable only with exact label-blind projection replay.
use super::{Res,Store,sha};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

const SCHEMA:&str="idea-a9p-count-feasibility-v1";
const GRAMMAR:&str="a9n_nat_comparison_v1";
const MAX_GROUPS:usize=36;
const MAX_REQUEST_BYTES:usize=10*1024*1024;
const MAX_PROJECTION_BYTES:usize=256*1024;
fn hash_ok(x:&str)->bool{x.len()==64&&x.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn field<'a>(v:&'a Value,k:&str)->Res<&'a str>{v[k].as_str().ok_or_else(||format!("missing feasibility field {k}").into())}
fn usize_field(v:&Value,k:&str)->Res<usize>{Ok(v[k].as_u64().ok_or_else(||format!("missing feasibility integer {k}"))?.try_into()?)}
fn bool_field(v:&Value,k:&str)->Res<bool>{v[k].as_bool().ok_or_else(||format!("missing feasibility bool {k}").into())}

#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct GroupKey{artifact_sha256:String,group_sha256:String}
impl GroupKey{fn valid(&self)->bool{hash_ok(&self.artifact_sha256)&&hash_ok(&self.group_sha256)}}
#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct ConditionalGroup{artifact_sha256:String,group_sha256:String,count:usize}
impl ConditionalGroup{fn key(&self)->GroupKey{GroupKey{artifact_sha256:self.artifact_sha256.clone(),group_sha256:self.group_sha256.clone()}}}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProjectionProof{projection_request:Value,projection_receipt:Value}
#[derive(Deserialize)]
#[serde(tag="mode",rename_all="snake_case",deny_unknown_fields)]
enum Request{
 AuthoredConditional{acquisition_groups:Vec<ConditionalGroup>,reserve_groups:Vec<GroupKey>},
 SealedBankReplay{acquisition_projections:Vec<ProjectionProof>},
}
#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct SealedRow{row_sha256:String,group_sha256:String,sentence_sha256:String,scene_sha256:String,candidate_id:String,construction_id:String,projection_sha256:String,syntax_projection_sha256:String,source_custodian_receipt_sha256:String,partition:String}
impl SealedRow{fn group(&self,artifact:&str)->GroupKey{GroupKey{artifact_sha256:artifact.into(),group_sha256:self.group_sha256.clone()}}}
#[derive(Clone,Debug,Serialize)]
struct Permitted{group:GroupKey,count:usize,row_sha256:Option<String>,projection_sha256:Option<String>,projection_request_sha256:Option<String>}
#[derive(Clone,Debug,Serialize)]
struct Availability{
 mode:&'static str,complete:bool,source_count_projections_replayed:bool,
 bank_sha256:Option<String>,eligible_manifest_sha256:Option<String>,grounded_root_sha256:Option<String>,grounded_link_history_sha256:Option<String>,
 remaining_bank_acquisition_groups:Option<usize>,unverified_acquisition_rows:Vec<String>,
 reserve_group_count:usize,reserve_group_set_sha256:String,permitted_acquisition_groups:Vec<Permitted>,
}
fn consumed(s:&Value)->Res<BTreeSet<GroupKey>>{
 let rows:Vec<GroupKey>=serde_json::from_value(s["consumed_groups"].clone())?;
 let set=rows.iter().cloned().collect::<BTreeSet<_>>();if set.len()!=rows.len()||set.iter().any(|g|!g.valid()){return Err("invalid replayed consumed group set".into())}Ok(set)
}
fn authored(s:&Value,groups:Vec<ConditionalGroup>,reserve:Vec<GroupKey>)->Res<Availability>{
 if s["grounded"]!=false{return Err("conditional authored availability forbidden for grounded inquiry".into())}
 if groups.len().saturating_add(reserve.len())>MAX_GROUPS{return Err("authored availability group budget".into())}
 let used=consumed(s)?;let m=usize_field(s,"max_count")?;
 let rset=reserve.iter().cloned().collect::<BTreeSet<_>>();
 if rset.len()!=reserve.len()||rset.iter().any(|g|!g.valid()||g.artifact_sha256==super::a9n_count_grounded::NLVR_ARTIFACT||used.contains(g)){return Err("duplicate, previously consumed, reserved-human or invalid reserve group".into())}
 let mut seen=BTreeSet::new();let mut permitted=Vec::new();
 for x in groups{let key=x.key();if !key.valid()||key.artifact_sha256==super::a9n_count_grounded::NLVR_ARTIFACT||x.count>m||used.contains(&key)||rset.contains(&key)||!seen.insert(key.clone()){return Err("duplicate, consumed, reserve, reserved-human or invalid acquisition group/count".into())}permitted.push(Permitted{group:key,count:x.count,row_sha256:None,projection_sha256:None,projection_request_sha256:None});}
 if permitted.len()>usize_field(s,"remaining_group_budget")?{return Err("conditional pool exceeds current acquisition group budget".into())}
 permitted.sort_by(|a,b|a.group.cmp(&b.group));
 Ok(Availability{mode:"authored_conditional",complete:true,source_count_projections_replayed:false,bank_sha256:None,eligible_manifest_sha256:None,grounded_root_sha256:None,grounded_link_history_sha256:None,remaining_bank_acquisition_groups:None,unverified_acquisition_rows:vec![],reserve_group_count:rset.len(),reserve_group_set_sha256:sha(&rset)?,permitted_acquisition_groups:permitted})
}

fn verify_bank_count(store:&Store,root:&Value,row:&SealedRow,p:&ProjectionProof,m:usize)->Res<Permitted>{
 if serde_json::to_vec(&p.projection_request)?.len()+serde_json::to_vec(&p.projection_receipt)?.len()>MAX_PROJECTION_BYTES{return Err("acquisition projection proof budget exceeded".into())}
 let req=&p.projection_request;let claim=&p.projection_receipt;let source=&req["source"];let first=&root["first_projection"];
 // Compare bank partition and sealed digests *before* live replay. A reserve
 // row or unsealed row is never passed through scene verification here.
 if row.partition!="acquisition"||source["row_sha256"]!=row.row_sha256||source["group_sha256"]!=row.group_sha256||source["sentence_sha256"]!=row.sentence_sha256||source["scene_sha256"]!=row.scene_sha256||source["candidate_id"]!=row.candidate_id||req["candidate_id"]!=row.candidate_id||source["construction_id"]!=row.construction_id||source["attestation_sha256"]!=row.source_custodian_receipt_sha256||source["artifact_sha256"]!=first["artifact_sha256"]||source["license_sha256"]!=first["license_sha256"]||source["source_id"]!=first["source_id"]||source["source_kind"]!=first["source_kind"]||
  claim["source_sha256"]!=row.sentence_sha256||claim["scene_sha256"]!=row.scene_sha256||claim["candidate_id"]!=row.candidate_id||claim["construction_id"]!=row.construction_id||claim["syntax_projection_sha256"]!=row.syntax_projection_sha256||sha(claim)?!=row.projection_sha256||claim["request_sha256"]!=sha(req)?||claim["source_lineage_sha256"]!=sha(source)?||claim["domain_receipt"]["domain_sha256"]!=root["supplied_domain_sha256"]||claim["construction_symbol_sha256"]!=root["construction_symbol_sha256"]||claim["opaque_symbol_sha256"]!=root["opaque_symbol_sha256"]{
  return Err("acquisition projection differs from sealed bank row/root lineage".into())
 }
 if claim["status"]!="conditional_complete_count_world_verified"||claim["independent_membership_replay"]!=true||claim["label_seen"]!=false||claim["target_program_selected"]!=false||claim["numeral_interpreted"]!=false||claim["human_semantics_acquired"]!=false||claim["world_commitment"]!=false||claim["measurement_written"]!=false{return Err("only sealed label-blind complete count projection allowed".into())}
 // The actual strict scene verifier rejects unknown fields, label injection,
 // malformed membership, forged counts, invalid raw syntax/source receipt.
 let v=store.nat_count_scene_verify(req.clone(),claim.clone())?;
 if v["status"]!="verified_exact_conditional_count_projection"||v["independent_membership_replay"]!=true||v["receipt_id"]!=claim["receipt_id"]||v["request_sha256"]!=claim["request_sha256"]||v["measurement_written"]!=false{return Err("exact acquisition scene projection replay failed".into())}
 let w=&claim["world"];let count=usize_field(claim,"count")?;
 if count>m||w["scope"]!="whole_scene"||w["complete_membership"]!=true||w["members"].as_array().is_none_or(|x|x.len()!=count)||w["complete_ids"].as_array().is_none_or(|x|x.len()>m){return Err("verified count or full scope invalid for declared domain".into())}
 Ok(Permitted{group:row.group(field(first,"artifact_sha256")?),count,row_sha256:Some(row.row_sha256.clone()),projection_sha256:Some(row.projection_sha256.clone()),projection_request_sha256:Some(field(claim,"request_sha256")?.into())})
}
fn bank(store:&Store,id:&str,s:&Value,proofs:Vec<ProjectionProof>)->Res<Availability>{
 if s["grounded"]!=true{return Err("sealed bank availability requires grounded inquiry".into())}if proofs.len()>MAX_GROUPS{return Err("acquisition projection proof group budget".into())}
 let b=store.nat_count_grounded_status(id)?;
 if b["stored_link_replay_verified"]!=true||b["nat_status"]["history_sha256"]!=s["history_sha256"]||b["nat_status"]["root"]["catalog_sha256"]!=s["catalog_sha256"]{return Err("grounded and core history replay disagree".into())}
 let root=&b["grounded_root"];let first=&root["first_projection"];let sealed=&root["sealed_bank"];
 if sealed.is_null(){return Err("grounded inquiry has no sealed label-blind bank; no inferred availability".into())}
 let artifact=field(first,"artifact_sha256")?;let m=usize_field(s,"max_count")?;if usize_field(root,"max_count")?!=m||root["scope"]!=s["scope"]{return Err("grounded feasibility domain mismatch".into())}
 let rows:Vec<SealedRow>=serde_json::from_value(sealed["bank"].clone())?;
 let bank_sha=field(sealed,"bank_sha256")?;let manifest=field(sealed,"eligible_manifest_sha256")?;
 if !hash_ok(bank_sha)||!hash_ok(manifest)||sha(&sealed["bank"])?!=bank_sha||!(2..=MAX_GROUPS).contains(&rows.len())||rows.windows(2).any(|p|p[0].row_sha256>=p[1].row_sha256){return Err("invalid replayed bank shape".into())}
 let used=consumed(s)?;let mut acq=BTreeMap::<String,&SealedRow>::new();let mut reserves=BTreeSet::new();let mut all=BTreeSet::new();
 for row in &rows{let g=row.group(artifact);if !g.valid()||!all.insert(g.clone())||!hash_ok(&row.row_sha256)||!hash_ok(&row.projection_sha256){return Err("invalid or duplicate sealed bank group".into())}match row.partition.as_str(){"acquisition"=>{if !used.contains(&g){acq.insert(row.row_sha256.clone(),row);}},"reserved_confirmation"=>{if used.contains(&g){return Err("reserve group appears consumed in acquisition history".into())}reserves.insert(g);},_=>return Err("invalid sealed partition".into())}}
 if reserves.is_empty()||used.iter().any(|g|!all.contains(g)){return Err("replayed bank consumed group/reserve mismatch".into())}
 let mut seen=BTreeSet::new();let mut permitted=vec![];
 for p in &proofs{
  // Only inspect fixed source digest metadata to find eligible row. In
  // particular no reserve projection is replayed, no reserve count decoded.
  let row_sha=field(&p.projection_request["source"],"row_sha256")?;
  let row=acq.get(row_sha).ok_or("projection is not an unused sealed acquisition row (reserve/consumed/unsealed refused)")?;
  if !seen.insert(row_sha.to_owned()){return Err("duplicate acquisition projection proof".into())}
  permitted.push(verify_bank_count(store,root,row,p,m)?);
 }
 if permitted.len()>usize_field(s,"remaining_group_budget")?{return Err("sealed acquisition group budget exceeded".into())}
 permitted.sort_by(|a,b|a.group.cmp(&b.group));let missing:Vec<_>=acq.keys().filter(|k|!seen.contains(*k)).cloned().collect();
 Ok(Availability{mode:"sealed_bank_replay",complete:missing.is_empty(),source_count_projections_replayed:true,bank_sha256:Some(bank_sha.into()),eligible_manifest_sha256:Some(manifest.into()),grounded_root_sha256:Some(field(&b,"grounded_root_sha256")?.into()),grounded_link_history_sha256:Some(field(&b,"link_history_sha256")?.into()),remaining_bank_acquisition_groups:Some(acq.len()),unverified_acquisition_rows:missing,reserve_group_count:reserves.len(),reserve_group_set_sha256:sha(&reserves)?,permitted_acquisition_groups:permitted})
}

// Independent small executable interpretation of the existing frozen Nat
// catalog schema. It validates, never generates or narrows learned hypotheses.
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
enum Op{Eq,Lt,Le,Gt,Ge}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum Ast{Constant{value:bool},Compare{op:Op,k:usize}}
impl Ast{fn eval(&self,n:usize,m:usize)->Res<bool>{if n>m{return Err("count outside catalog domain".into())}Ok(match self{Self::Constant{value}=>*value,Self::Compare{op,k}=>{if *k>m{return Err("constant outside catalog domain".into())}let o=n.cmp(k);match op{Op::Eq=>o.is_eq(),Op::Lt=>o.is_lt(),Op::Le=>!o.is_gt(),Op::Gt=>o.is_gt(),Op::Ge=>!o.is_lt()}}})}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Candidate{id:String,ast:Ast,behavior:Vec<bool>,equivalent_ast_count:usize}
fn candidates(s:&Value,m:usize)->Res<Vec<Candidate>>{
 if s["schema"]!=GRAMMAR||s["independent_replay"]!=true||!(1..=24).contains(&m){return Err("invalid replayed finite Nat catalog snapshot".into())}
 let mut c:Vec<Candidate>=serde_json::from_value(s["remaining_candidates"].clone())?;let mut seen=BTreeSet::new();let mut behaviors=BTreeSet::new();
 if c.len()>usize_field(s,"catalog_behavior_count")?||usize_field(s,"catalog_behavior_count")?!=3*m+1{return Err("invalid finite Nat catalog behavior count".into())}
 for h in &c{let direct=(0..=m).map(|n|h.ast.eval(n,m)).collect::<Res<Vec<_>>>()?;if direct!=h.behavior||h.equivalent_ast_count==0||h.id!=format!("natp-{}",sha(&(GRAMMAR,m,&h.ast,&h.behavior))?)||!seen.insert(h.id.clone())||!behaviors.insert(h.behavior.clone()){return Err("independent survivor AST/behavior/identity replay mismatch".into())}}
 c.sort_by(|a,b|a.id.cmp(&b.id));Ok(c)
}
#[derive(Clone,Debug,Serialize)]
struct CountRank{count:usize,permitted_acquisition_groups:usize,true_behaviors:usize,false_behaviors:usize,worst_case_elimination:usize,current_behavior_pairs_separated:usize,indistinguishable_pairs_separated:usize}
fn partitions<'a>(c:&'a[Candidate],counts:&[usize])->BTreeMap<Vec<bool>,Vec<&'a Candidate>>{let mut p=BTreeMap::<Vec<bool>,Vec<&Candidate>>::new();for h in c{p.entry(counts.iter().map(|n|h.behavior[*n]).collect()).or_default().push(h)}p}
fn rank(c:&[Candidate],p:&BTreeMap<Vec<bool>,Vec<&Candidate>>,n:usize,ng:usize)->CountRank{let t=c.iter().filter(|h|h.behavior[n]).count();let f=c.len()-t;let pairs=p.values().map(|g|{let a=g.iter().filter(|h|h.behavior[n]).count();a*(g.len()-a)}).sum();CountRank{count:n,permitted_acquisition_groups:ng,true_behaviors:t,false_behaviors:f,worst_case_elimination:t.min(f),current_behavior_pairs_separated:t*f,indistinguishable_pairs_separated:pairs}}
fn witness(group:&[&Candidate],signature:&[bool],counts:&[usize],missing:&[CountRank],m:usize)->Res<Option<Value>>{
 if group.len()<2{return Ok(None)}
 for w in missing{let n=w.count;let f=group.iter().find(|h|!h.behavior[n]);let t=group.iter().find(|h|h.behavior[n]);
  if let (Some(a),Some(b))=(f,t){
   if counts.contains(&n)||a.ast.eval(n,m)?||!b.ast.eval(n,m)?||counts.iter().zip(signature).any(|(i,x)|a.behavior[*i]!=*x||b.behavior[*i]!=*x){return Err("independent missing-count witness mismatch".into())}
   let mut receipt=json!({"missing_count":n,"false_behavior":a,"true_behavior":b,"permitted_counts":counts,"same_available_count_behavior":signature,"agrees_on_every_permitted_count":true,"independent_ast_witness_verified":true,"not_a_source_label_or_measurement":true,"missing_count_rank":w});receipt["witness_sha256"]=json!(sha(&receipt)?);return Ok(Some(receipt))
  }
 }Err("distinct full-domain behaviors unexpectedly identical".into())
}
fn certificate(s:&Value,availability:&Availability,request_sha256:&str)->Res<Value>{
 let m=usize_field(s,"max_count")?;let c=candidates(s,m)?;let mut counts_map=BTreeMap::<usize,usize>::new();for p in &availability.permitted_acquisition_groups{*counts_map.entry(p.count).or_default()+=1}
 let counts:Vec<_>=counts_map.keys().copied().collect();let p=partitions(&c,&counts);
 let mut allowed:Vec<_>=counts_map.iter().map(|(n,g)|rank(&c,&p,*n,*g)).collect();allowed.sort_by_key(|r|(std::cmp::Reverse(r.worst_case_elimination),r.count));
 let mut missing:Vec<_>=(0..=m).filter(|n|!counts_map.contains_key(n)).map(|n|rank(&c,&p,n,0)).filter(|r|r.indistinguishable_pairs_separated>0).collect();missing.sort_by_key(|r|(std::cmp::Reverse(r.worst_case_elimination),std::cmp::Reverse(r.indistinguishable_pairs_separated),r.count));
 let mut classes=vec![];let mut selected_missing=None;
 for(sig,g)in &p{let w=witness(g,sig,&counts,&missing,m)?;if let Some(ref x)=w{let this=usize_field(x,"missing_count")?;let pos=missing.iter().position(|r|r.count==this).ok_or("witness rank missing")?;let old_pos=selected_missing.as_ref().and_then(|v:&Value|v["missing_count"].as_u64().and_then(|n|missing.iter().position(|r|r.count==n as usize)));if old_pos.is_none_or(|old|pos<old){selected_missing=Some(x.clone());}}
  let behavior_ids=g.iter().map(|h|&h.id).collect::<Vec<_>>();classes.push(json!({"class_id":format!("nat-feas-class-{}",sha(&(&counts,sig,&behavior_ids))?),"signature":sig,"behavior_ids":behavior_ids,"size":g.len(),"missing_count_witness":w}));
 }
 let singleton_classes=p.values().filter(|g|g.len()==1).count();let ambiguous_classes=p.len()-singleton_classes;
 let all_distinguishable=c.len()>0&&ambiguous_classes==0;let any_distinguishable_singleton=singleton_classes>0;
 let group_budget=usize_field(s,"remaining_group_budget")?.min(usize_field(s,"remaining_event_budget")?);
 let joint_counts_measurable=counts.len()<=group_budget;
 let true_known=bool_field(s,"known_true")?;let false_known=bool_field(s,"known_false")?;let zero_known=bool_field(s,"known_zero")?;let groups=usize_field(s,"active_known_groups")?;
 let potential_true=c.iter().any(|h|counts.iter().any(|n|h.behavior[*n]));let potential_false=c.iter().any(|h|counts.iter().any(|n|!h.behavior[*n]));
 let missing_outcome_observations=usize::from(!true_known)+usize::from(!false_known);
 let potential_both_one_survivor=group_budget>=missing_outcome_observations&&c.iter().any(|h|(true_known||counts.iter().any(|n|h.behavior[*n]))&&(false_known||counts.iter().any(|n|!h.behavior[*n])));
 let pair_collision_count=p.values().map(|g|g.len()*(g.len().saturating_sub(1))/2).sum::<usize>();
 let max_known_groups=groups+availability.permitted_acquisition_groups.len().min(group_budget);
 let support=json!({"current_known_true":true_known,"current_known_false":false_known,"current_known_zero_count":zero_known,"current_distinct_known_groups":groups,"required_additional_known_groups":3usize.saturating_sub(groups),"zero_count_available_for_acquisition":counts_map.contains_key(&0),"max_possible_known_groups_if_all_available_measurements_known":max_known_groups,"possible_true_prediction_for_some_survivor_on_permitted_count":potential_true,"possible_false_prediction_for_some_survivor_on_permitted_count":potential_false,"some_survivor_can_satisfy_both_outcome_gate_using_permitted_counts":potential_both_one_survivor,"current_mathematical_policy_readiness":s["mathematical_policy_readiness"],"active_policy_present":s["active_policy_present"],"human_binding_confirmation_required":true,"reserve_counts_consulted":false,"predictions_are_not_observed_labels":true});
 let identifiability=if c.is_empty(){"no_compatible_full_domain_behavior"}else if c.len()==1{if s["mathematical_policy_readiness"]==true{"current_unique_behavior_math_ready"}else{"current_unique_behavior_support_incomplete"}}else if p.len()==1{"no_current_distinguishing_acquisition_count"}else if all_distinguishable&&joint_counts_measurable{"all_current_behaviors_distinguishable_under_available_counts"}else if all_distinguishable{"available_count_vectors_distinct_but_joint_group_or_event_budget_insufficient"}else{"some_surviving_behaviors_indistinguishable_under_available_counts"};
 let status=if !availability.complete{"partial_scoped_availability_certificate"}else{identifiability};
 let mut out=json!({"schema":SCHEMA,"status":status,"identifiability_within_provided_pool":identifiability,"id":s["id"],"request_sha256":request_sha256,"root_sha256":s["root_sha256"],"history_sha256":s["history_sha256"],"catalog_sha256":s["catalog_sha256"],"all_ast_receipt_sha256":s["all_ast_receipt_sha256"],"declared_domain_receipt_sha256":s["declared_domain_receipt_sha256"],"scope":s["scope"],"full_count_domain":[0,m],"measurement_count":s["measurement_count"],"remaining_behavior_count":c.len(),"conflicting_counts":s["conflicting_counts"]});
 let partitions_value=json!({"availability":availability,"available_counts":counts,"permitted_count_equivalence_classes":classes,"equivalence_class_count":p.len(),"singleton_class_count":singleton_classes,"ambiguous_class_count":ambiguous_classes,"indistinguishable_behavior_pair_count":pair_collision_count,"all_current_behaviors_distinguishable_on_permitted_count_vectors":all_distinguishable,"any_singleton_possible_on_permitted_count_vectors":any_distinguishable_singleton,"all_distinct_permitted_counts_jointly_measurable_with_distinct_groups_within_budget":joint_counts_measurable,"available_count_ranking":allowed,"missing_count_ranking":missing,"selected_missing_count_witness":selected_missing,"current_remaining_group_budget":s["remaining_group_budget"],"current_remaining_event_budget":s["remaining_event_budget"]});
 let guards=json!({"acquisition_support_gates":support,"limits":{"max_groups":MAX_GROUPS,"max_request_bytes":MAX_REQUEST_BYTES,"max_projection_bytes_per_row":MAX_PROJECTION_BYTES,"max_count":24,"wall_clock_timeout_enforced_by_caller_not_runtime":true},"independent_survivor_ast_table_replay":true,"label_seen_by_selector":false,"new_source_label_accessed":false,"measurement_written":false,"activation_written":false,"bank_written":false,"may_not_authorize_measurement_or_activation":true,"human_semantics_acquired":false,"world_commitment":false,"source_identity_independently_verified":false});
 for part in [partitions_value,guards]{for(k,v)in part.as_object().ok_or("internal feasibility object")?{out[k.as_str()]=v.clone();}}
 out["certificate_sha256"]=json!(sha(&out)?);Ok(out)
}

impl Store{
 /// Read-only certificate: supplied group counts for authored-only standalone
 /// inquiry; exact live projection proofs for grounded sealed bank acquisition.
 pub fn nat_count_feasibility(&self,id:&str,request:Value)->Res<Value>{
  if serde_json::to_vec(&request)?.len()>MAX_REQUEST_BYTES{return Err("Nat feasibility request budget".into())}
  let request_sha=sha(&request)?;let r:Request=serde_json::from_value(request)?;let s=self.nat_count_feasibility_snapshot(id)?;
  let a=match r{Request::AuthoredConditional{acquisition_groups,reserve_groups}=>authored(&s,acquisition_groups,reserve_groups)?,Request::SealedBankReplay{acquisition_projections}=>bank(self,id,&s,acquisition_projections)?};
  certificate(&s,&a,&request_sha)
 }
 pub fn nat_count_feasibility_verify(&self,id:&str,request:Value,receipt:Value)->Res<Value>{let exact=self.nat_count_feasibility(id,request)?;if exact!=receipt{return Err("exact current count feasibility certificate mismatch".into())}Ok(json!({"status":"verified_exact_read_only_count_feasibility_certificate","certificate_sha256":exact["certificate_sha256"],"available_scope_complete":exact["availability"]["complete"],"survivor_ast_table_replay":true,"new_source_label_accessed":false,"reserve_counts_consulted":false,"measurement_written":false,"activation_written":false,"human_semantics_acquired":false,"world_commitment":false}))}
}

#[cfg(test)]
mod tests{
 use super::*;
 use sha2::{Digest,Sha256};
 use std::{fs,path::PathBuf,time::{SystemTime,UNIX_EPOCH}};
 fn hash(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
 fn spec(m:usize)->Value{json!({"opaque_symbol":"a9p-fictional-opaque","max_count":m,"scope":"whole_scene","declared_domain_receipt_sha256":hash("a9p-authored-domain"),"persist_inquiry":true})}
 fn world(n:usize,m:usize)->Value{let ids=(0..m).map(|i|format!("a9p-object-{i:02}")).collect::<Vec<_>>();json!({"scope":"whole_scene","complete_ids":ids,"members":ids.iter().take(n).collect::<Vec<_>>(),"complete_membership":true})}
 fn artifact()->String{hash("a9p-authored-artifact")}
 fn group(g:&str)->GroupKey{GroupKey{artifact_sha256:artifact(),group_sha256:hash(g)}}
 fn fb(mid:&str,g:&str,n:usize,m:usize,t:Option<bool>)->Value{json!({"measurement_id":mid,"world":world(n,m),"truth":t,"source":{"source_id":"a9p-authored-source","source_kind":"authored_development_control","artifact_sha256":artifact(),"license_sha256":hash("a9p-authored-license"),"row_sha256":hash(&format!("row-{g}")),"group_sha256":hash(g),"scene_sha256":hash(&format!("scene-{g}")),"projection_sha256":hash(&format!("projection-{g}")),"annotation_sha256":hash(&format!("{t:?}")),"complete_world_attested":true,"interpretation_attested":true},"persist_measurement":true})}
 fn request(groups:&[(&str,usize)])->Value{json!({"mode":"authored_conditional","acquisition_groups":groups.iter().map(|(g,n)|ConditionalGroup{artifact_sha256:artifact(),group_sha256:hash(g),count:*n}).collect::<Vec<_>>(),"reserve_groups":[group("a9p-reserve-unused")]})}
 struct Temp(PathBuf);impl Temp{fn new()->Self{let p=std::env::temp_dir().join(format!("idea-a9p-count-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&p).unwrap();Self(p)}}impl Drop for Temp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
 fn verify_pair(r:&Value){let w=&r["selected_missing_count_witness"];assert!(!w.is_null());let n=w["missing_count"].as_u64().unwrap() as usize;let a=&w["false_behavior"]["behavior"];let b=&w["true_behavior"]["behavior"];assert_eq!(a[n],false);assert_eq!(b[n],true);for i in r["available_counts"].as_array().unwrap(){let i=i.as_u64().unwrap() as usize;assert_eq!(a[i],b[i]);}assert!(r["available_counts"].as_array().unwrap().iter().all(|i|i.as_u64()!=Some(n as u64)));assert_eq!(w["independent_ast_witness_verified"],true);let mut copy=w.clone();let d=copy.as_object_mut().unwrap().remove("witness_sha256").unwrap();assert_eq!(d,sha(&copy).unwrap());}

 #[test]
 fn actual_store_fictional_three_counts_and_exact_certificate(){
  let t=Temp::new();let path=t.0.join("a9p.grafeo");let receipt;let final_request=request(&[]);
  {let mut s=Store::open(&path).unwrap();s.nat_count_start("a9p-fictional",spec(24)).unwrap();
   let r0=request(&[("a9p-g7",7),("a9p-g0",0),("a9p-g8",8)]);let f0=s.nat_count_feasibility("a9p-fictional",r0.clone()).unwrap();assert_eq!(f0["remaining_behavior_count"],73);assert_eq!(f0["availability"]["reserve_group_count"],1);assert_eq!(f0["acquisition_support_gates"]["reserve_counts_consulted"],false);assert_eq!(f0["available_counts"],json!([0,7,8]));verify_pair(&f0);let chosen=&f0["available_count_ranking"][0];let exact=s.nat_count_next("a9p-fictional",json!({"available_counts":[0,7,8]})).unwrap();assert_eq!(chosen["count"],exact["selection"]["count"]);assert_eq!(chosen["worst_case_elimination"],exact["selection"]["worst_case_elimination"]);assert_eq!(s.nat_count_feasibility_verify("a9p-fictional",r0.clone(),f0.clone()).unwrap()["status"],"verified_exact_read_only_count_feasibility_certificate");
   // Fictional measurements, not inferred from spelling or bank labels.
   s.nat_count_observe("a9p-fictional",fb("a9p-m7","a9p-g7",7,24,Some(true))).unwrap();let f1=s.nat_count_feasibility("a9p-fictional",request(&[("a9p-g0",0),("a9p-g8",8)])).unwrap();assert_eq!(f1["remaining_behavior_count"],26);verify_pair(&f1);assert!(s.nat_count_feasibility_verify("a9p-fictional",r0,f0).is_err());
   s.nat_count_observe("a9p-fictional",fb("a9p-m0","a9p-g0",0,24,Some(false))).unwrap();let f2=s.nat_count_feasibility("a9p-fictional",request(&[("a9p-g8",8)])).unwrap();assert_eq!(f2["remaining_behavior_count"],8);assert_eq!(f2["equivalence_class_count"],2);assert_eq!(f2["singleton_class_count"],1);assert_eq!(f2["ambiguous_class_count"],1);verify_pair(&f2);assert_eq!(f2["available_count_ranking"][0]["worst_case_elimination"],1);
   s.nat_count_observe("a9p-fictional",fb("a9p-m8","a9p-g8",8,24,Some(false))).unwrap();receipt=s.nat_count_feasibility("a9p-fictional",final_request.clone()).unwrap();assert_eq!(receipt["remaining_behavior_count"],1);assert_eq!(receipt["status"],"current_unique_behavior_math_ready");assert_eq!(receipt["acquisition_support_gates"]["active_policy_present"],false);assert_eq!(receipt["activation_written"],false);assert_eq!(receipt["human_semantics_acquired"],false);assert!(receipt["selected_missing_count_witness"].is_null());assert!(s.nat_count_feasibility("a9p-fictional",request(&[("a9p-g7",7)])).is_err());}
  let before=fs::read(&path).unwrap();{let s=Store::open(&path).unwrap();assert_eq!(s.nat_count_feasibility("a9p-fictional",final_request.clone()).unwrap(),receipt);assert!(s.nat_count_feasibility_verify("a9p-fictional",final_request,receipt).is_ok());}assert_eq!(fs::read(&path).unwrap(),before);
 }
 #[test]
 fn all_negative_ambiguity_and_constant_not_ready(){let t=Temp::new();let mut s=Store::open(&t.0.join("a9p.grafeo")).unwrap();s.nat_count_start("a9p-negative",spec(2)).unwrap();s.nat_count_observe("a9p-negative",fb("a9p-n0","a9p-neg-g0",0,2,Some(false))).unwrap();s.nat_count_observe("a9p-negative",fb("a9p-n1","a9p-neg-g1",1,2,Some(false))).unwrap();let f=s.nat_count_feasibility("a9p-negative",request(&[])).unwrap();assert_eq!(f["remaining_behavior_count"],2);assert_eq!(f["status"],"no_current_distinguishing_acquisition_count");verify_pair(&f);assert_eq!(f["selected_missing_count_witness"]["missing_count"],2);assert_eq!(f["acquisition_support_gates"]["current_known_true"],false);s.nat_count_observe("a9p-negative",fb("a9p-n2","a9p-neg-g2",2,2,Some(false))).unwrap();let f=s.nat_count_feasibility("a9p-negative",request(&[])).unwrap();assert_eq!(f["remaining_behavior_count"],1);assert_eq!(f["status"],"current_unique_behavior_support_incomplete");assert_eq!(f["acquisition_support_gates"]["some_survivor_can_satisfy_both_outcome_gate_using_permitted_counts"],false);assert_eq!(f["acquisition_support_gates"]["current_mathematical_policy_readiness"],false);assert!(s.nat_count_activate("a9p-negative").is_err());}
 #[test]
 fn group_role_budget_and_no_label_bypass(){let t=Temp::new();let mut s=Store::open(&t.0.join("a9p.grafeo")).unwrap();s.nat_count_start("a9p-guard",spec(4)).unwrap();assert!(s.nat_count_feasibility("a9p-guard",request(&[("same",1),("same",2)])).is_err());assert!(s.nat_count_feasibility("a9p-guard",request(&[("a9p-reserve-unused",1)])).is_err());assert!(s.nat_count_feasibility("a9p-guard",request(&[("bad",5)])).is_err());let mut bad=request(&[("x",1)]);bad["acquisition_groups"][0]["truth"]=json!(true);assert!(s.nat_count_feasibility("a9p-guard",bad).is_err());let mut bad=request(&[("x",1)]);bad["acquisition_groups"][0]["artifact_sha256"]=json!(super::super::a9n_count_grounded::NLVR_ARTIFACT);assert!(s.nat_count_feasibility("a9p-guard",bad).is_err());assert!(s.nat_count_feasibility("a9p-guard",json!({"mode":"sealed_bank_replay","acquisition_projections":[]})).is_err());}
 #[test]
 fn partial_scope_and_independent_survivor_guard(){let t=Temp::new();let mut s=Store::open(&t.0.join("a9p.grafeo")).unwrap();s.nat_count_start("a9p-partial",spec(4)).unwrap();let snap=s.nat_count_feasibility_snapshot("a9p-partial").unwrap();let mut a=authored(&snap,vec![],vec![]).unwrap();a.complete=false;a.unverified_acquisition_rows.push(hash("unverified-row"));let f=certificate(&snap,&a,&hash("partial-fixture")).unwrap();assert_eq!(f["status"],"partial_scoped_availability_certificate");assert_eq!(f["identifiability_within_provided_pool"],"no_current_distinguishing_acquisition_count");verify_pair(&f);let mut bad=snap.clone();let last=bad["remaining_candidates"].as_array_mut().unwrap().last_mut().unwrap();last["behavior"][0]=json!(!last["behavior"][0].as_bool().unwrap());assert!(certificate(&bad,&a,&hash("partial-fixture")).is_err());}
}
