//! A9u independent finite checker with branch-local support constraints. Reuses independent A9s raw-source verification
//! and finite incoming-parent assignments, not producer join/search code.
//! Separate from frozen A9r: every raw lexical member remains independently
//! verified and the exact quotient partition is checked before any tree claim. The producer
//! joins fragment instances. This checker instead enumerates possible incoming
//! parent/reading assignments, then evaluates all applicable fragment leaves
//! against each *complete* tree. Neither the producer's joins nor its pruning
//! or candidate count is trusted. The Store must first load the verified
//! current catalogue and replay the current raw lexical lattice; hashes here
//! bind those inputs but do not authenticate external corpus bytes.
use super::a9r_catalog::{FragmentCatalog,FragmentBody,Incoming,Lexical,Shape,Support};
use super::a9r_lattice::A9rLattice;
use super::a9s_lattice::A9sLattice;

use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const MAX_INPUT_BYTES:usize=1024;
const MAX_CATALOG_ENTRIES:usize=50_000;
const MAX_SPANS:usize=256;
const CATALOGUE_EXAMINATION_LIMIT:usize=1_000_000;
// Additional independent work ceiling. Counts catalogue fitting attempts, leaf
// checks and candidate compatibility checks, rather than producer join states.
const CHECK_WORK_LIMIT:usize=8_000_000;

fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn canonical_sha<T:Serialize>(v:&T)->Result<String,String>{
 let j=serde_json::to_value(v).map_err(|e|e.to_string())?;
 Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(&j).map_err(|e|e.to_string())?)))
}
fn serialized_sha<T:Serialize>(v:&T)->Result<String,String>{
 Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(v).map_err(|e|e.to_string())?)))
}
fn hash_ok(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn without_id(v:&Value,key:&str,prefix:&str)->Result<(),String>{
 let mut core=v.clone(); let id=core.as_object_mut().ok_or("receipt not an object")?.remove(key).ok_or("receipt ID absent")?;
 if id!=format!("{prefix}{}",canonical_sha(&core)?){return Err(format!("{key} does not bind canonical receipt"))} Ok(())
}
#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Limits{max_tokens:usize,max_classes_per_span:usize,max_instances:usize,max_states:usize,max_candidates:usize,max_proof_edges:usize}
impl Limits{
 fn valid(&self)->bool{[self.max_tokens,self.max_classes_per_span,self.max_instances,self.max_states,self.max_candidates,self.max_proof_edges].into_iter().zip([16,8,4096,65536,128,4096]).all(|(v,max)|v>0&&v<=max)}
}
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Edge{child:usize,head:usize,relation:String}
// Exact producer digest contract: serialization order is part of schema v1.
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Tree{path_id:String,span_indices:Vec<usize>,class_ids:Vec<String>,root:usize,edges:Vec<Edge>}
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Leaf{fragment_id:String,mapping:Vec<usize>,class_ids:Vec<String>}
#[derive(Debug,Clone,PartialEq,Eq,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct ClassEvidence{span_index:usize,class_id:String,member_ids:Vec<String>,admitted_member_ids:Vec<String>}
#[derive(Debug,Clone,PartialEq,Eq,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Candidate{candidate_id:String,tree:Tree,instances:Vec<Leaf>,proof_instances:Vec<Leaf>,class_evidence:Vec<ClassEvidence>,reusable_cover:bool,lexical_admitted:bool,protected:bool}

// The lexical receipt is validated by its registered producer in the Store.
// This independent projection checks raw byte incidence, digest and typed
// reading binding, and keeps weak readings as possible competitors.
#[derive(Clone,Debug)]
struct Reading{id:String,lemma:String,lemma_sha256:String,shape:Shape,admitted:bool,member_ids:Vec<String>,admitted_member_ids:Vec<String>}
#[derive(Clone,Debug)]
struct Span{context:Context,start:usize,end:usize,orthographic:bool,reusable_wrapper:bool,weak_wrapper:bool,readings:Vec<Reading>}
fn u(v:&Value,k:&str)->Result<usize,String>{v[k].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or_else(||format!("invalid {k}"))}
fn s<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().ok_or_else(||format!("invalid {k}"))}
fn b(v:&Value,k:&str)->Result<bool,String>{v[k].as_bool().ok_or_else(||format!("invalid {k}"))}
fn skip_space(text:&str,start:usize)->Option<usize>{let tail=text.get(start..)?;Some(start+tail.char_indices().find(|(_,c)|!c.is_whitespace()).map(|(i,_)|i).unwrap_or(tail.len()))}
// Independent source-evidence binding checks for the actual registered
// catalogue (authored fixtures use in-memory, non-source observations). The
// live Store lexical replay still checks source membership/extraction and the
// morphology procedure itself; this stage checks the exact evidence envelope,
// source support threshold and raw reading fields independently.
fn qualified_documents(support:&Value)->Result<usize,String>{
 let ids=|key:&str|->Result<BTreeSet<String>,String>{let a=support[key].as_array().ok_or_else(||format!("missing {key}"))?;
  let out=a.iter().map(|v|v.as_str().filter(|x|hash_ok(x)).map(str::to_owned).ok_or_else(||format!("invalid {key} digest"))).collect::<Result<BTreeSet<_>,_>>()?;
  if out.len()!=a.len(){return Err(format!("duplicate {key} support"))}Ok(out)};
 let docs=ids("document_ids")?;let sentences=ids("sentence_ids")?;
 if docs.is_empty()||docs.len()>sentences.len()||sentences.len()>u(support,"occurrences")?{return Err("invalid exact lexical support cardinality".into())}Ok(docs.len())
}
fn same_reading(r:&Value,source:&Value)->bool{["lemma","upos","xpos","feats"].iter().all(|k|r[*k]==source[*k])}
fn check_reading_source(r:&Value,token:&Value,artifact:&str)->Result<(),String>{
 let e=&r["evidence"];if e["source_artifact_sha256"]!=artifact{return Err("lexical evidence artifact mismatch".into())}
 let prov=s(r,"provenance")?;
 match prov{
  "ewt_exact_observation"|"ewt_case_variant_observation"=>{
   let record=&e["source_record"];let docs=qualified_documents(&record["support"])?;let exact=prov=="ewt_exact_observation";
   let surface=s(r,"surface")?;let form=s(record,"form")?;
   if e["source_record_sha256"]!=canonical_sha(record)?||e["document_count"]!=docs||!same_reading(r,&record["reading"])||b(r,"admitted")?!=(docs>=2)||b(r,"source_attested_exact_form")?!=exact||
      (exact&&surface!=form)||(!exact&&(surface==form||surface.to_lowercase()!=form.to_lowercase()))||e["split"]!="train"||e["source"]!="UniversalDependencies/UD_English-EWT"||e["source_commit"]!="b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c"{
    return Err("observed lexical receipt support/reading inconsistent".into())
   }
  },
  "derived_ewt_train_inflection_procedure"=>{
   let m=&token["morphology"];let receipt=&m["receipt"];let replay=&m["verification"];
   without_id(receipt,"receipt_id","morphq-receipt-")?;
   let cs=receipt["candidates"].as_array().ok_or("derived candidate inventory absent")?;
   if cs.len()!=1||receipt["candidate_count"]!=1||receipt["status"]!="derived_noun_plural_candidate_requires_attestation"||receipt["surface_sha256"]!=raw_sha(s(r,"surface")?)||
      receipt["source_attested_exact_form"]!=false||receipt["world_commitment"]!=false||receipt["human_semantics_acquired"]!=false||m["status"]!="replayed_morphology_attempt"||
      replay["receipt_id"]!=receipt["receipt_id"]||replay["status"]!="verified_exact_derived_morphology_receipt"||replay["deterministic_source_replay_verified"]!=true||replay["source_attested_exact_form"]!=false||
      e["morphology_receipt_id"]!=receipt["receipt_id"]||e["verified_exact_morphology_receipt"]!=true||b(r,"source_attested_exact_form")?||!b(r,"admitted")?{
    return Err("invalid derived morphology evidence binding".into())
   }
   let c=&cs[0];without_id(c,"candidate_id","morphq-")?;
   if c["source_artifact_sha256"]!=artifact||c["candidate_id"]!=e["morphology_candidate_id"]||e["morphology_candidate_sha256"]!=canonical_sha(c)?||!same_reading(r,&c["reading"])||
      c["span"]!=json!({"start_byte":0,"end_byte":s(r,"surface")?.len(),"surface":r["surface"]})||c["source_attested_exact_form"]!=false||c["exact_forward_inverse_replay_verified"]!=true{
    return Err("derived morphology candidate does not bind exact lexical reading".into())
   }
  },_=>return Err("unsupported actual lexical provenance".into()),
 }Ok(())
}
fn check_wrapper_source(w:&Value,artifact:&str)->Result<(),String>{
 let record=&w["source_record"];let docs=qualified_documents(&record["support"])?;
 let components=record["components"].as_array().ok_or("wrapper source components absent")?;
 let mapped=w["components"].as_array().ok_or("wrapper mapped components absent")?;
 if components.len()<2||mapped.len()!=components.len()||w["source_artifact_sha256"]!=artifact||w["source_record_sha256"]!=canonical_sha(record)?||w["support"]!=record["support"]||b(w,"reusable")?!=(docs>=2){return Err("wrapper source lineage/support mismatch".into())}
 let surface=s(w,"surface")?;let form=s(record,"form")?;
 if form.to_lowercase()!=surface.to_lowercase()||b(w,"source_attested_exact_form")?!=(form==surface){return Err("wrapper raw surface mismatch".into())}
 let joined=components.iter().map(|c|s(c,"form")).collect::<Result<Vec<_>,_>>()?.join("");let aligned=joined==surface;
 if b(w,"exact_component_alignment")?!=aligned||b(w,"admitted")?!=(docs>=2&&aligned){return Err("wrapper alignment/admission mismatch".into())}
 let mut at=u(w,"start")?;
 for (a,m) in components.iter().zip(mapped){let f=s(a,"form")?;
  let bounds=if aligned{let start=at;at+=f.len();json!({"start":start,"end":at,"surface":f})}else{Value::Null};
  if m["form"]!=a["form"]||m["reading"]!=a["reading"]||m["lemma_sha256"]!=raw_sha(s(&a["reading"],"lemma")?)||m["span"]!=bounds{return Err("wrapper component source span mismatch".into())}
 }
 if aligned&&at!=u(w,"end")?{return Err("wrapper component lengths differ from exact span".into())}Ok(())
}

fn independent_lattice(text:&str,lattice:&Value,production:bool)->Result<Vec<Span>,String>{
 without_id(lattice,"receipt_id","a9r-lattice-")?;
 if s(lattice,"text_sha256")?!=raw_sha(text){return Err("lexical receipt bound to different raw source".into())}
 let tokens=lattice["tokens"].as_array().ok_or("missing lexical span inventory")?;
 let mut seen=BTreeSet::new();let mut reading_ids=BTreeSet::new();let mut spans=Vec::new();let mut previous=None;
 if tokens.len()>MAX_SPANS{return Err("complete lexical lattice exceeds span limit".into())}
 let artifact=lattice["source_artifact_sha256"].as_str();
 if production&&!artifact.is_some_and(hash_ok){return Err("actual lexical source artifact fingerprint missing".into())}
 for t in tokens{
  let start=u(t,"start")?;let end=u(t,"end")?;let surface=s(t,"text")?;
  if start>=end||text.get(start..end)!=Some(surface)||surface.chars().any(char::is_whitespace)||!seen.insert((start,end))||previous.is_some_and(|p|p>=(start,end))||!matches!(s(t,"kind")?,"word"|"punctuation"|"symbol"|"mixed"){
   return Err("invalid or duplicate exact lexical span".into())
  }
  previous=Some((start,end));let mut readings=Vec::new();
  for r in t["readings"].as_array().ok_or("missing lexical readings")?{
   without_id(r,"id","a9r-read-")?;
   let lemma=s(r,"lemma")?;let lemma_sha256=s(r,"lemma_sha256")?;
   if lemma.is_empty()||lemma_sha256!=raw_sha(lemma)||u(r,"start")?!=start||u(r,"end")?!=end||s(r,"surface")?!=surface{return Err("lexical reading is not bound to exact raw span/lemma".into())}
   let id=s(r,"id")?;if !reading_ids.insert(id.to_owned()){return Err("duplicate lexical reading receipt ID".into())}
   let shape=Shape{upos:s(r,"upos")?.to_owned(),xpos:s(r,"xpos")?.to_owned(),feats:serde_json::from_value(r["feats"].clone()).map_err(|e|e.to_string())?};
   if shape.upos.is_empty()||shape.xpos.is_empty()||s(r,"provenance")?.is_empty()||!r["evidence"].is_object(){return Err("empty typed lexical shape or missing member evidence".into())}
   if production{check_reading_source(r,t,artifact.unwrap())?;}
   let admitted=b(r,"admitted")?;readings.push(Reading{id:id.into(),lemma:lemma.into(),lemma_sha256:lemma_sha256.into(),shape,admitted,member_ids:vec![id.into()],admitted_member_ids:if admitted{vec![id.into()]}else{vec![]}});
  }
  let mut reusable_wrapper=false;let mut weak_wrapper=false;let mut wrapper_ids=BTreeSet::new();
  for w in t["wrappers"].as_array().ok_or("missing wrapper alternatives")?{
   without_id(w,"id","a9r-wrapper-")?;
   if !wrapper_ids.insert(s(w,"id")?)||u(w,"start")?!=start||u(w,"end")?!=end||s(w,"surface")?!=surface{return Err("wrapper receipt not bound to exact raw span".into())}
   if production{check_wrapper_source(w,artifact.unwrap())?;}
   let reusable=b(w,"reusable")?;reusable_wrapper|=reusable;weak_wrapper|=!reusable;
  }
  spans.push(Span{context:Context::Plain,start,end,orthographic:b(t,"orthographic")?,reusable_wrapper,weak_wrapper,readings});
 }
 // Verify the exact base partition separately from alternative span edges.
 let mut orth=spans.iter().filter(|v|v.orthographic).collect::<Vec<_>>();orth.sort_by_key(|s|s.start);
 let mut cursor=0;
 for span in &orth{if skip_space(text,cursor)!=Some(span.start){return Err("incomplete/overlapping orthographic partition".into())}cursor=span.end;}
 if skip_space(text,cursor)!=Some(text.len()){return Err("orthographic partition omits source bytes".into())}
 for m in spans.iter().filter(|v|!v.orthographic){
  let mut cursor=m.start;for q in orth.iter().filter(|q|q.start>=m.start&&q.start<m.end){if q.start!=cursor||q.end>m.end{return Err("merged lexical edge crosses base boundary or whitespace gap".into())}cursor=q.end;}
  if cursor!=m.end||m.readings.is_empty()&&!m.reusable_wrapper&&!m.weak_wrapper{return Err("unjustified or misaligned merged lexical edge".into())}
 }
 Ok(spans)
}
// A9s equivalence is syntactic *only*, not a merger of evidence. Construct
// the equivalence classes by exact typed key, independently of the lexical
// quotient producer (grouping is by key, not by producer class ID). The
// original A9r lexical receipt was live-replayed by Store; every actual
// observed/derived member and wrapper is additionally checked above.
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,Serialize)]
struct ClassKey{start:usize,end:usize,surface:String,lemma:String,lemma_sha256:String,upos:String,xpos:String,feats:BTreeMap<String,String>}
#[derive(Default,Debug)]
struct PartitionCounts{members:usize,classes:usize,admitted_members:usize,admitted_classes:usize,reusable_wrappers:usize,weak_wrappers:usize,base_spans:usize}
fn independent_quotient(source:&A9rLattice,quotient:&A9sLattice,text:&str,production:bool)->Result<(Vec<Span>,PartitionCounts),String>{
 let lv=serde_json::to_value(source).map_err(|e|e.to_string())?;let qv=serde_json::to_value(quotient).map_err(|e|e.to_string())?;
 if source.schema!="idea-a9r-raw-lexical-lattice-v1"||source.classic_weights||source.human_semantics_acquired||source.world_commitment||source.text_sha256!=raw_sha(text){return Err("invalid original lexical lattice envelope".into())}
 without_id(&lv,"receipt_id","a9r-lattice-")?;
 without_id(&qv,"receipt_id","a9s-lattice-")?;
 let complete=source.status=="lexical_lattice_candidates";
 if !complete&&!matches!(source.status.as_str(),"abstain_resource_limit"|"abstain_missing_lexical_prior"|"abstain_empty_input"){return Err("unknown original lexical status".into())}
 if qv["source_lattice_complete"]!=complete||qv["schema"]!="idea-a9s-class-lattice-v1"||qv["text_sha256"]!=source.text_sha256||qv["source_lattice_receipt_id"]!=source.receipt_id||qv["source_lattice_sha256"]!=canonical_sha(&lv)?||qv["source_lattice"]!=lv||qv["source_artifact_sha256"]!=lv["source_artifact_sha256"]||qv["fixed_class_cap"]!=8||qv["status"]!=(if complete{"lexical_class_lattice_candidates"}else{"abstain_source_lexical_lattice"}){
  return Err("quotient does not bind exact original lexical receipt/status".into())
 }
 let replay=json!({"status":"verified_exact_lexical_lattice_receipt","receipt_id":source.receipt_id,"text_sha256":source.text_sha256,"source_artifact_sha256":source.source_artifact_sha256,"exact_source_replay_verified":true,"complete_lattice":complete,"world_commitment":false,"human_semantics_acquired":false});
 if qv["source_replay"]!=replay{return Err("quotient original-source replay linkage differs".into())}
 for field in ["classic_weights","human_semantics_acquired","world_commitment","semantic_equivalence_claimed","sense_resolved"]{if qv[field]!=false{return Err(format!("quotient makes prohibited claim: {field}"))}}
 let src=lv["tokens"].as_array().ok_or("original lexical token inventory absent")?;let qs=qv["tokens"].as_array().ok_or("class token inventory absent")?;
 if src.len()!=qs.len()||!complete&&!src.is_empty(){return Err("quotient/source token inventory mismatch".into())}
 if !complete&&qv["fixed_class_cap_satisfied"]!=false{return Err("incomplete source cannot certify fixed class cap satisfaction".into())}
 let mut spans=if complete{
  if text.len()>MAX_INPUT_BYTES||!text.chars().any(|c|!c.is_whitespace())||src.is_empty()||src.len()>MAX_SPANS||source.source_artifact_sha256.as_deref().is_none_or(|s|!hash_ok(s))||serde_json::to_vec(&lv).map_err(|e|e.to_string())?.len()>3*1024*1024+128{return Err("complete original lexical inventory exceeds A9r source limits".into())}
  independent_lattice(text,&lv,production)?
 }else{vec![]};
 let mut counts=PartitionCounts::default();let mut cap_ok=true;let mut class_ids=BTreeSet::new();let mut diagnostics=source.diagnostics.clone();
 for (i,(src,q)) in src.iter().zip(qs).enumerate(){
  for field in ["start","end","text","kind","orthographic"]{if src[field]!=q[field]{return Err(format!("quotient changed exact source token {field}"))}}
  let span=&mut spans[i];let surface=s(src,"text")?;
  if span.orthographic{counts.base_spans+=1;}
  let mut groups:BTreeMap<ClassKey,(Vec<String>,Vec<String>)>=BTreeMap::new();
  for original in &span.readings{
   let key=ClassKey{start:span.start,end:span.end,surface:surface.into(),lemma:original.lemma.clone(),lemma_sha256:original.lemma_sha256.clone(),upos:original.shape.upos.clone(),xpos:original.shape.xpos.clone(),feats:original.shape.feats.clone()};
   let (all,admitted)=groups.entry(key).or_default();all.push(original.id.clone());if original.admitted{admitted.push(original.id.clone());counts.admitted_members+=1;}counts.members+=1;
  }
  let mut expected=BTreeMap::new();let mut rebuilt=BTreeMap::new();
  for (key,(mut members,mut admitted)) in groups{
   members.sort();admitted.sort();let id=format!("a9s-class-{}",canonical_sha(&key)?);
   if !class_ids.insert(id.clone()){return Err("duplicate or colliding exact syntactic class ID".into())}
   let qualified=!admitted.is_empty();
   let reading=Reading{id:id.clone(),lemma:key.lemma.clone(),lemma_sha256:key.lemma_sha256.clone(),shape:Shape{upos:key.upos.clone(),xpos:key.xpos.clone(),feats:key.feats.clone()},admitted:qualified,member_ids:members.clone(),admitted_member_ids:admitted.clone()};
   let mut value=serde_json::to_value(&key).map_err(|e|e.to_string())?;let fields=value.as_object_mut().ok_or("typed class key not an object")?;
   fields.insert("class_id".into(),json!(id));fields.insert("member_ids".into(),json!(members));fields.insert("admitted_member_ids".into(),json!(admitted));fields.insert("admitted".into(),json!(qualified));
   if expected.insert(id.clone(),value).is_some(){return Err("class key hash collision".into())}rebuilt.insert(id,reading);counts.classes+=1;counts.admitted_classes+=usize::from(qualified);
  }
  let member_n=span.readings.len();let expected_classes=expected.into_values().collect::<Vec<_>>();
  if q["classes"]!=json!(expected_classes){return Err("class claims are not the complete exact partition of independently verified source members".into())}
  cap_ok&=expected_classes.len()<=8;
  if member_n!=expected_classes.len()||expected_classes.len()>8{diagnostics.push(json!({"reason":"exact_syntax_class_partition","start":span.start,"end":span.end,"provenance_member_count":member_n,"syntax_class_count":expected_classes.len(),"fixed_class_cap":8,"fixed_class_cap_satisfied":expected_classes.len()<=8,"all_original_members_preserved":true}));}
  span.readings=rebuilt.into_values().collect();
  let mut wrappers=Vec::new();for w in src["wrappers"].as_array().ok_or("source wrapper inventory absent")?{
   let reusable=b(w,"reusable")?;if reusable{counts.reusable_wrappers+=1}else{counts.weak_wrappers+=1;}
   wrappers.push(json!({"id":w["id"],"reusable":reusable,"admitted":b(w,"admitted")?,"exact_component_alignment":b(w,"exact_component_alignment")?}));
  }
  if q["wrappers"]!=json!(wrappers)||q["morphology_receipt_sha256"]!=canonical_sha(&src["morphology"])?{return Err("quotient omitted or altered wrapper or morphology evidence".into())}
 }
 if qv["fixed_class_cap_satisfied"]!=(complete&&cap_ok)||counts.base_spans>64||counts.members+counts.reusable_wrappers+counts.weak_wrappers>2048{
  return Err("quotient/source bound or fixed class cap status mismatch".into())
 }
 if qv["diagnostics"]!=json!(diagnostics)||qv["provenance_member_count"]!=counts.members||qv["syntax_class_count"]!=counts.classes||qv["admitted_member_count"]!=counts.admitted_members||qv["admitted_class_count"]!=counts.admitted_classes||qv["reusable_wrapper_count"]!=counts.reusable_wrappers||qv["weak_wrapper_count"]!=counts.weak_wrappers{return Err("quotient exact counts or preserved diagnostics differ from independent partition".into())}
 Ok((spans,counts))
}

#[derive(Debug)]
enum Stop{Resource(&'static str),Invalid(String)}
impl From<String> for Stop{fn from(x:String)->Self{Self::Invalid(x)}}
#[derive(Default,Debug)]
struct Counts{path_id:String,pruned_placements:usize,pruned_values:usize,trace_events:usize,trace_refs:usize,paths:usize,catalog_entries_examined:usize,placements:usize,states:usize,leaf_refs:usize,work:usize,partition:PartitionCounts,complete_source:bool}
impl Counts{
 fn work(&mut self,n:usize)->Result<(),Stop>{self.work=self.work.saturating_add(n);if self.work>CHECK_WORK_LIMIT{return Err(Stop::Resource("independent_structural_work_limit"))}Ok(())}
 fn state(&mut self,l:&Limits)->Result<(),Stop>{self.states+=1;if self.states>l.max_states{return Err(Stop::Resource("independent_assignment_state_limit"))}Ok(())}
}
#[derive(Default)]
struct Blockers{wrapper:bool,weak_wrapper:bool,unknown:bool}
fn paths(text:&str,spans:&[Span],l:&Limits,c:&mut Counts)->Result<Vec<Vec<usize>>,Stop>{
 fn walk(text:&str,spans:&[Span],l:&Limits,c:&mut Counts,path:&mut Vec<usize>,at:usize,out:&mut Vec<Vec<usize>>)->Result<(),Stop>{
  c.state(l)?;let start=skip_space(text,at).ok_or_else(||Stop::Invalid("invalid raw path UTF8 offset".into()))?;
  if start==text.len(){if !path.is_empty(){c.paths+=1;out.push(path.clone())}return Ok(())}
  for (i,s) in spans.iter().enumerate().filter(|(_,r)|r.start==start){
   if path.len()==l.max_tokens{return Err(Stop::Resource("independent_path_token_limit"))}
   path.push(i);walk(text,spans,l,c,path,s.end,out)?;path.pop();
  }Ok(())
 }
 let mut out=vec![];walk(text,spans,l,c,&mut vec![],0,&mut out)?;Ok(out)
}

// Validate the finite fragment body independently of the parser. Loader
// validates exact witness/support replay; here check body identity and the
// logical shape needed by all complete-star proofs. All pairs are observed
// order/adjacency constraints, not just internal edge pairs.
fn body_valid(id:&str,x:&FragmentBody)->Result<(),String>{
 let n=x.vertices.len();
 if !(1..=4).contains(&n)||x.semantic_claim||!x.complete_basic_stars_only{return Err("unsupported fragment body contract".into())}
 let digest=canonical_sha(x)?;
 if id!=digest{return Err("fragment body ID mismatch".into())}
 let mut incoming=BTreeMap::new();let mut pairs=BTreeSet::new();let mut roots=0;
 for e in &x.edges{if e.child>=n||e.head>=n||e.child==e.head||e.relation.is_empty()||e.relation=="root"||incoming.insert(e.child,(e.head,e.relation.as_str())).is_some(){return Err("invalid internal directed edge".into())}}
 for (i,v) in x.vertices.iter().enumerate(){
  if v.vertex!=i||v.shape.upos.is_empty()||v.shape.xpos.is_empty(){return Err("noncanonical fragment vertex/shape".into())}
  match &v.lexical{Lexical::Literal{lemma_sha256} if hash_ok(lemma_sha256)=>{},Lexical::Slot{slot} if *slot==i&&!v.protected&&matches!(v.shape.upos.as_str(),"NOUN"|"ADJ")=>{},_=>return Err("invalid literal/slot fragment binding".into())}
  match &v.incoming{
   Incoming::Consumed{head_vertex,relation}=>if incoming.get(&i)!=Some(&(*head_vertex,relation.as_str())){return Err("consumed incoming differs from explicit edge".into())},
   Incoming::Root{relation}=>{roots+=1;if relation!="root"||incoming.contains_key(&i){return Err("invalid root fragment vertex".into())}},
   Incoming::Open{relation,endpoint_shape,..}=>if relation.is_empty()||relation=="root"||endpoint_shape.upos.is_empty()||incoming.contains_key(&i){return Err("invalid open incoming port".into())},
  }
  if v.outbound_state!=(if v.outbound_open.is_empty(){"closed_complete_basic_star"}else{"open"})||v.outbound_open.iter().any(|p|p.state!="open"||p.relation.is_empty()||p.relation=="root"||p.endpoint_shape.upos.is_empty()){
   return Err("inconsistent outbound complete-star contract".into())
  }
 }
 if roots>1||x.edges.len()!=n-1{return Err("fragment is not a connected acyclic subtree".into())}
 let max_children=(0..n).map(|i|x.edges.iter().filter(|e|e.head==i).count()).max().unwrap_or(0);
 let kind=match n{1 if roots==1=>"root_singleton",2=>"edge",3 if max_children==2=>"star2",3 if max_children==1=>"chain2",4 if max_children==3=>"star3",_=>return Err("fragment outside bounded projection family".into())};
 if x.kind!=kind{return Err("fragment kind differs from structural family".into())}
 // Connected undirected subtree, and all edges already checked one head.
 let mut seen=BTreeSet::from([0]);for _ in 0..n{for e in &x.edges{if seen.contains(&e.child)||seen.contains(&e.head){seen.insert(e.child);seen.insert(e.head);}}}
 if seen.len()!=n{return Err("fragment is disconnected".into())}
 for p in &x.order_pairs{if p.before>=p.after||p.after>=n||!pairs.insert((p.before,p.after)){return Err("invalid/repeated fragment order pair".into())}}
 if pairs.len()!=n*(n-1)/2{return Err("fragment omits observed pair order constraints".into())}
 Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum Context {
 Plain,
 Wrapper{variant_id:String,ordinal:usize,arity:usize,virtual_component:bool},
}
struct VerifyEntry<'a> {
 body:&'a FragmentBody,
 support:&'a Support,
 contexts:Vec<Context>,
 incoming_contexts:Vec<Option<Context>>,
 outbound_contexts:Vec<Vec<Context>>,
}
struct VerifyCatalog<'a>{entries:BTreeMap<String,VerifyEntry<'a>>}

fn reading_fits(lex:&Lexical,shape:&Shape,r:&Reading)->bool{
 shape==&r.shape&&match lex{Lexical::Literal{lemma_sha256}=>lemma_sha256==&r.lemma_sha256,Lexical::Slot{..}=>true}
}
#[derive(Clone,Debug)]
struct Placement{leaf:Leaf,reading_indices:Vec<usize>}
fn matching_placements(catalog:&VerifyCatalog,spans:&[Span],path:&[usize],l:&Limits,c:&mut Counts)->Result<Vec<Placement>,Stop>{
 fn walk(id:&str,entry:&VerifyEntry,spans:&[Span],path:&[usize],l:&Limits,c:&mut Counts,mapping:&mut Vec<usize>,reading_indices:&mut Vec<usize>,out:&mut Vec<Placement>)->Result<(),Stop>{
  let body=entry.body;let i=mapping.len();if i==body.vertices.len(){
   c.placements+=1;if c.placements>l.max_instances{return Err(Stop::Resource("independent_instance_limit"))}
   let ids=mapping.iter().zip(reading_indices.iter()).map(|(p,r)|spans[path[*p]].readings[*r].id.clone()).collect();
   out.push(Placement{leaf:Leaf{fragment_id:id.into(),mapping:mapping.clone(),class_ids:ids},reading_indices:reading_indices.clone()});return Ok(())
  }
  let v=&body.vertices[i];let first=mapping.last().map(|n|*n+1).unwrap_or(0);
  let remaining=body.vertices.len()-i;
  if remaining>path.len()||first>path.len()-remaining{return Ok(())}
  for p in first..=path.len()-remaining{
   c.work(1)?;
   if spans[path[p]].context!=entry.contexts[i]{continue}
   if body.order_pairs.iter().filter(|o|o.after==i).any(|o|(p==mapping[o.before]+1)!=o.adjacent){continue}
   for (ri,r) in spans[path[p]].readings.iter().enumerate(){
    c.work(1)?;if !reading_fits(&v.lexical,&v.shape,r){continue}
    mapping.push(p);reading_indices.push(ri);walk(id,entry,spans,path,l,c,mapping,reading_indices,out)?;reading_indices.pop();mapping.pop();
   }
  }Ok(())
 }
 let mut out=Vec::new();for (id,e) in &catalog.entries{
  c.catalog_entries_examined+=1;if c.catalog_entries_examined>CATALOGUE_EXAMINATION_LIMIT{return Err(Stop::Resource("independent_catalogue_examination_limit"))}
  c.work(1)?;if e.body.vertices.len()>path.len(){continue}
  walk(id,e,spans,path,l,c,&mut vec![],&mut vec![],&mut out)?;
 }Ok(out)
}

// Independent enumeration operates on possible incoming assignments per
// source-span position, not on fragment-join states. Each legal complete tree
// necessarily has explicit body support for every head and root; therefore
// taking all such choices before exact port/cover filtering is exhaustive.
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct ParentChoice{child_reading:usize,head:Option<usize>,head_reading:Option<usize>,relation:String}
fn parent_domains(catalog:&VerifyCatalog,places:&[Placement],n:usize)->Vec<Vec<ParentChoice>>{
 let mut d=vec![BTreeSet::new();n];
 for p in places{let b=&catalog.entries[&p.leaf.fragment_id].body;
  for v in &b.vertices{if let Incoming::Root{relation}=&v.incoming{d[p.leaf.mapping[v.vertex]].insert(ParentChoice{child_reading:p.reading_indices[v.vertex],head:None,head_reading:None,relation:relation.clone()});}}
  for e in &b.edges{d[p.leaf.mapping[e.child]].insert(ParentChoice{child_reading:p.reading_indices[e.child],head:Some(p.leaf.mapping[e.head]),head_reading:Some(p.reading_indices[e.head]),relation:e.relation.clone()});}
 }
 d.into_iter().map(|s|s.into_iter().collect()).collect()
}
fn binds(i:usize,p:&ParentChoice,readings:&[Option<usize>],roots:usize)->bool{
 if readings[i].is_some_and(|r|r!=p.child_reading){return false}
 if let Some(h)=p.head{h!=i&&p.head_reading.is_some()&&readings[h].is_none_or(|r|Some(r)==p.head_reading)}else{roots==0&&p.head_reading.is_none()}
}
fn no_cycle(i:usize,heads:&[Option<ParentChoice>])->bool{
 let mut seen=BTreeSet::new();let mut at=i;
 loop{if !seen.insert(at){return false}match heads[at].as_ref().and_then(|h|h.head){Some(next)=>at=next,None=>return true}}
}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct PortKey{context:Context,relation:String,shape:Shape,child_before_head:bool,adjacent:bool}
fn key(child:usize,head:usize,relation:&str,endpoint_shape:&Shape,context:&Context)->PortKey{PortKey{context:context.clone(),relation:relation.into(),shape:endpoint_shape.clone(),child_before_head:child<head,adjacent:child.abs_diff(head)==1}}
fn full_compatible(place:&Placement,entry:&VerifyEntry,reads:&[usize],parents:&[ParentChoice],shapes:&[&Shape],contexts:&[&Context])->bool{
 let body=entry.body;
 // A placement is only a leaf when its chosen lexical readings and its
 // entire surrounding observed dependency star all agree with this tree.
 let m=&place.leaf.mapping;
 if m.iter().zip(&place.reading_indices).any(|(i,r)|reads[*i]!=*r){return false}
 for v in &body.vertices{
  let i=m[v.vertex];let par=&parents[i];
  match &v.incoming{
   Incoming::Root{relation}=>if par.head.is_some()||&par.relation!=relation{return false},
   Incoming::Consumed{head_vertex,relation}=>if par.head!=Some(m[*head_vertex])||&par.relation!=relation{return false},
   Incoming::Open{relation,endpoint_shape,child_before_head,adjacent}=>{
    let Some(h)=par.head else{return false};
    if m.contains(&h)||&par.relation!=relation||shapes[h]!=endpoint_shape||entry.incoming_contexts[v.vertex].as_ref()!=Some(contexts[h])||(i<h)!=*child_before_head||(i.abs_diff(h)==1)!=*adjacent{return false}
   }
  }
  let mut actual_open=Vec::new();
  for (child,p) in parents.iter().enumerate().filter(|(_,p)|p.head==Some(i)){
   if let Some(local)=m.iter().position(|g|*g==child){
    if !body.edges.iter().any(|e|e.child==local&&e.head==v.vertex&&e.relation==p.relation){return false}
   }else{actual_open.push(key(child,i,&p.relation,shapes[child],contexts[child]));}
  }
  let mut expected_open=v.outbound_open.iter().zip(&entry.outbound_contexts[v.vertex]).map(|(p,ctx)|PortKey{context:ctx.clone(),relation:p.relation.clone(),shape:p.endpoint_shape.clone(),child_before_head:p.child_before_head,adjacent:p.adjacent}).collect::<Vec<_>>();
  actual_open.sort();expected_open.sort();if actual_open!=expected_open{return false}
 }true
}
#[derive(Default)]
struct Cover{vertices:BTreeSet<usize>,edges:BTreeSet<usize>,root:bool}
impl Cover{
 fn add(&mut self,p:&Placement,b:&FragmentBody){self.vertices.extend(p.leaf.mapping.iter().copied());for e in &b.edges{self.edges.insert(p.leaf.mapping[e.child]);}self.root|=b.vertices.iter().any(|v|matches!(v.incoming,Incoming::Root{..}));}
 fn complete(&self,n:usize)->bool{self.vertices.len()==n&&self.edges.len()+1==n&&self.root}
}
fn candidate(catalog:&VerifyCatalog,spans:&[Span],path:&[usize],places:&[Placement],reads:&[usize],parents:&[ParentChoice],l:&Limits,c:&mut Counts)->Result<Option<Candidate>,Stop>{
 let n=path.len();let root=parents.iter().position(|p|p.head.is_none()).ok_or_else(||Stop::Invalid("complete assignment missing root".into()))?;
 if parents.iter().filter(|p|p.head.is_none()).count()!=1{return Ok(None)}
 let shapes=reads.iter().enumerate().map(|(i,r)|&spans[path[i]].readings[*r].shape).collect::<Vec<_>>();
 let contexts=path.iter().map(|i|&spans[*i].context).collect::<Vec<_>>();
 let mut all_cover=Cover::default();let mut reusable=Cover::default();let mut instances=Vec::new();let mut proof_instances=Vec::new();let mut protected=false;
 for p in places{c.work(1)?;let e=&catalog.entries[&p.leaf.fragment_id];
  if !full_compatible(p,e,reads,parents,&shapes,&contexts){continue}
  all_cover.add(p,&e.body);instances.push(p.leaf.clone());protected|=e.body.vertices.iter().any(|v|v.protected);
  if e.support.reusable&&p.leaf.mapping.iter().all(|i|spans[path[*i]].readings[reads[*i]].admitted){reusable.add(p,&e.body);proof_instances.push(p.leaf.clone());}
 }
 if !all_cover.complete(n){return Ok(None)}
 instances.sort();proof_instances.sort();
 let class_evidence=reads.iter().enumerate().map(|(i,r)|{let r=&spans[path[i]].readings[*r];ClassEvidence{span_index:path[i],class_id:r.id.clone(),member_ids:r.member_ids.clone(),admitted_member_ids:r.admitted_member_ids.clone()}}).collect::<Vec<_>>();
 c.leaf_refs+=instances.len()+proof_instances.len()+class_evidence.iter().map(|v|v.member_ids.len()+v.admitted_member_ids.len()).sum::<usize>();if c.leaf_refs>l.max_proof_edges{return Err(Stop::Resource("independent_proof_leaf_reference_limit"))}
 let tree=Tree{path_id:c.path_id.clone(),span_indices:path.to_vec(),class_ids:reads.iter().enumerate().map(|(i,r)|spans[path[i]].readings[*r].id.clone()).collect(),root,edges:parents.iter().enumerate().filter_map(|(child,p)|p.head.map(|head|Edge{child,head,relation:p.relation.clone()})).collect()};
 let candidate_id=format!("a9uc-{}",serialized_sha(&tree)?);
 Ok(Some(Candidate{candidate_id,tree,instances,proof_instances,class_evidence,reusable_cover:reusable.complete(n),lexical_admitted:reads.iter().enumerate().all(|(i,r)|spans[path[i]].readings[*r].admitted),protected}))
}
fn parent_search(catalog:&VerifyCatalog,spans:&[Span],path:&[usize],places:&[Placement],domains:&[Vec<ParentChoice>],l:&Limits,c:&mut Counts,assigned:&mut Vec<Option<ParentChoice>>,reads:&mut Vec<Option<usize>>,root_count:usize,out:&mut BTreeMap<String,Candidate>)->Result<(),Stop>{
 c.state(l)?;let n=path.len();
 // Choose the next unassigned incoming edge by smallest compatible domain.
 let mut next=None;let mut best=usize::MAX;
 for i in 0..n{if assigned[i].is_some(){continue}c.work(domains[i].len())?;let count=domains[i].iter().filter(|p|binds(i,p,reads,root_count)).count();
  if count==0{return Ok(())}if count<best{next=Some(i);best=count}
 }
 let Some(i)=next else{
  if root_count!=1{return Ok(())}
  // Every parent chain must reach the unique root, not simply have a
  // matching local edge. This explicit traversal is independent of joins.
  for i in 0..n{let mut p=i;let mut hops=0;while let Some(h)=assigned[p].as_ref().unwrap().head{p=h;hops+=1;if hops>=n{return Ok(())}}}
  let concrete=assigned.iter().map(|x|x.clone().unwrap()).collect::<Vec<_>>();let reading=reads.iter().map(|x|x.unwrap()).collect::<Vec<_>>();
  if let Some(found)=candidate(catalog,spans,path,places,&reading,&concrete,l,c)?{
   if out.insert(found.candidate_id.clone(),found).is_some(){return Err(Stop::Invalid("duplicate independent candidate ID".into()))}
   if out.len()>l.max_candidates{return Err(Stop::Resource("independent_candidate_limit"))}
  }return Ok(())
 };
 for p in &domains[i]{c.work(1)?;if !binds(i,p,reads,root_count){continue}
  let old_i=reads[i];reads[i]=Some(p.child_reading);let mut old_head=None;
  if let Some(h)=p.head{old_head=Some((h,reads[h]));reads[h]=p.head_reading;}
  assigned[i]=Some(p.clone());if no_cycle(i,assigned){parent_search(catalog,spans,path,places,domains,l,c,assigned,reads,root_count+usize::from(p.head.is_none()),out)?}
  assigned[i]=None;reads[i]=old_i;if let Some((h,old))=old_head{reads[h]=old}
 }Ok(())
}

fn verify_catalogue(catalog:&FragmentCatalog)->Result<(),String>{
 if ![&catalog.catalog_sha256,&catalog.aggregate_sha256,&catalog.receipt_sha256].into_iter().all(|v|hash_ok(v)){return Err("invalid current catalogue fingerprint".into())}
 for (id,e) in &catalog.entries{
  body_valid(id,&e.body)?;
  let support=&e.support;
  let slots=e.body.vertices.iter().filter_map(|v|match v.lexical{Lexical::Slot{slot}=>Some(slot.to_string()),_=>None}).collect::<BTreeSet<_>>();
  let witnesses=e.witness_sha256.iter().collect::<BTreeSet<_>>();
  if !matches!(e.body.abstraction.as_str(),"literal"|"abstract")||e.body.scope!="unresolved"||((e.body.abstraction=="abstract")!=(!slots.is_empty()))||
   support.document_count==0||support.document_count>support.witness_count||support.witness_count!=e.witness_sha256.len()||witnesses.len()!=e.witness_sha256.len()||witnesses.iter().any(|id|!hash_ok(id))||slots!=support.slots.keys().cloned().collect::<BTreeSet<_>>(){return Err("invalid fragment support/witness envelope".into())}
  for v in support.slots.values(){if v.doc_count!=support.document_count||v.lemma_count==0||v.lemma_count>support.witness_count||v.cross_doc_distinct!=(v.doc_count>=2&&v.lemma_count>=2){return Err("invalid typed slot support/diversity".into())}}
  if support.reusable!=(support.document_count>=2&&support.slots.values().all(|v|v.cross_doc_distinct)){return Err("invalid independently recomputed reusable support flag".into())}
 }
 Ok(())
}

// Structural replay of the immutable source-derived wrapper catalogue. This
// checks exact IDs, UTF8 byte ownership, witness uniqueness, and recurrence
// independently of the source loader. It does NOT authenticate raw corpus
// bytes from hashes; the real Store supplies an exact registered catalogue.
fn sorted_json_digest(v:&Value)->Result<String,String>{
 fn write(v:&Value,out:&mut Vec<u8>)->Result<(),String>{match v{
  Value::Object(m)=>{let mut ks=m.keys().collect::<Vec<_>>();ks.sort_unstable();out.push(b'{');for(i,k)in ks.iter().enumerate(){if i>0{out.push(b',')}serde_json::to_writer(&mut *out,k).map_err(|e|e.to_string())?;out.push(b':');write(&m[*k],out)?;}out.push(b'}');},
  Value::Array(xs)=>{out.push(b'[');for(i,x)in xs.iter().enumerate(){if i>0{out.push(b',')}write(x,out)?;}out.push(b']');},
  _=>serde_json::to_writer(out,v).map_err(|e|e.to_string())?
 }Ok(())}
 let mut bytes=Vec::new();write(v,&mut bytes)?;Ok(format!("{:x}",Sha256::digest(&bytes)))
}
fn a9t_id_without(v:&Value, fields:&[&str])->Result<String,String>{
 let mut core=v.clone();let obj=core.as_object_mut().ok_or("expected an object")?;
 for f in fields{obj.remove(*f).ok_or("identity field absent")?;} sorted_json_digest(&core)
}
fn arr<'a>(v:&'a Value,k:&str)->Result<&'a Vec<Value>,String>{v[k].as_array().ok_or_else(||format!("missing array {k}"))}
fn feats(v:&str)->Result<BTreeMap<String,String>,String>{
 let mut m=BTreeMap::new();if v=="_"{return Ok(m)}
 for f in v.split('|'){let (k,v)=f.split_once('=').ok_or("malformed feature")?;
  if k.is_empty()||v.is_empty()||m.insert(k.to_owned(),v.to_owned()).is_some(){return Err("duplicate/malformed feature".into())}
 }Ok(m)
}
fn verify_wrapper_variant(v:&Value)->Result<(),String>{
 let id=s(v,"id")?;let kind=s(v,"kind")?;let surface=s(v,"surface")?;
 if !hash_ok(id)||id!=a9t_id_without(v,&["id","witnesses","reusable"])?||surface.is_empty()||surface.chars().count()>32||surface.chars().any(char::is_whitespace){
  return Err("invalid wrapper identity or exact parent".into())
 }
 let comps=arr(v,"components")?;let n=comps.len();
 if !((kind=="plain"&&n==1)||(kind=="wrapper"&&(2..=4).contains(&n))){return Err("invalid typed wrapper arity/kind".into())}
 let mut forms=Vec::new();for c in comps{
  let form=s(c,"form")?;if form.is_empty()||s(c,"lemma")?.is_empty()||s(c,"upos")?.is_empty()||s(c,"xpos")?.is_empty(){return Err("empty component".into())}
  feats(s(c,"feats")?)?;forms.push(form);
 }
 if forms.iter().map(|f|f.len()).sum::<usize>()>128{return Err("normalized forms exceed bound".into())}
 let joined=forms.join("");
 let alignment=&v["alignment"];
 match s(alignment,"kind")?{
 "exact_partition"=>{
  let ranges=arr(alignment,"ranges")?;if joined!=surface||ranges.len()!=n{return Err("invalid exact partition alignment".into())}
  let mut at=0;for (f,r) in forms.iter().zip(ranges){let lo=u(r,"start")?;let hi=u(r,"end")?;
   if lo!=at||hi<=lo||surface.get(lo..hi)!=Some(*f){return Err("raw ownership gap/overlap/UTF8 boundary".into())}at=hi;
  }if at!=surface.len(){return Err("raw ownership incomplete".into())}
 },
 "virtual_replace_whole"=>if joined==surface||kind!="wrapper"||alignment.as_object().is_none_or(|o|o.len()!=1){return Err("invalid whole-parent virtual program".into())},
 _=>return Err("unsupported alignment program".into())
 }
 let mut groups=BTreeSet::new();let mut ids=BTreeSet::new();
 for w in arr(v,"witnesses")?{
  for f in ["id","group","sentence_id_sha256","sentence_sha256","block_sha256","parent_row_sha256","complete_tree_sha256"]{if !hash_ok(s(w,f)?){return Err(format!("invalid wrapper witness {f}"))}}
  if s(w,"id")?!=a9t_id_without(w,&["id"])?||!ids.insert(s(w,"id")?){return Err("duplicate/noncanonical witness".into())}
  groups.insert(s(w,"group")?);
  let rows=arr(w,"component_rows")?;let basic_ids=arr(w,"component_ids")?;
  if rows.len()!=n||basic_ids.len()!=n||rows.iter().any(|r|!r.as_str().is_some_and(hash_ok))||rows.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>().len()!=n{
   return Err("anonymous/incomplete component witness".into())
  }
  let nums=basic_ids.iter().map(|r|r.as_u64().filter(|x|*x>0&&*x<=u32::MAX as u64).ok_or("invalid basic token ID").map_err(str::to_owned)).collect::<Result<Vec<_>,_>>()?;
  if nums.windows(2).any(|p|p[0].checked_add(1)!=Some(p[1])){return Err("unordered/nonconsecutive basic token witnesses".into())}
  let lo=u(&w["span"],"start")?;let hi=u(&w["span"],"end")?;
  if hi.checked_sub(lo)!=Some(surface.len()){return Err("witness parent raw byte length mismatch".into())}
 }
 if ids.is_empty()||b(v,"reusable")?!=(groups.len()>=2){return Err("distinct group recurrence mismatch".into())}
 Ok(())
}
fn check_wrapper_catalogue(v:&Value)->Result<BTreeMap<&str,Vec<&Value>>,String>{
 if v["source_sha256"]!="d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143"||v["license_sha256"]!="b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7"||v["prereg_sha256"]!=super::a9t_wrapper::PREREG_SHA||v["schema"]!="idea-a9t-wrapper-catalog-v1"{return Err("wrapper TRAIN/license/prereg pin mismatch".into())}
 let mut ids=BTreeSet::new();let mut out:BTreeMap<&str,Vec<&Value>>=BTreeMap::new();
 for v in arr(v,"variants")?{
  verify_wrapper_variant(v)?;
  if !ids.insert(s(v,"id")?){return Err("duplicate catalogue variant".into())}
  out.entry(s(v,"surface")?).or_default().push(v);
 }
 Ok(out)
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct ComponentOwnership{ordinal:usize,raw_start:Option<usize>,raw_end:Option<usize>,virtual_component:bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct ParentChoiceReceipt{span_index:usize,start:usize,end:usize,variant_id:Option<String>,upstream_wrapper_ids:Vec<String>,plain_variant_links:Vec<(String,String)>,unresolved_reason:Option<String>,alignment:String,ownership:Vec<ComponentOwnership>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct ComponentClass{class_id:String,form:String,lemma:String,lemma_sha256:String,upos:String,xpos:String,feats:BTreeMap<String,String>,member_ids:Vec<String>,admitted_member_ids:Vec<String>,admitted:bool,span_index:usize,context:Context}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct PathAlternative{path_id:String,choices:Vec<ParentChoiceReceipt>,components:Vec<Vec<ComponentClass>>,unresolved:bool,has_wrapper:bool}
#[derive(Serialize)]
struct ComponentIdKey<'a>{form:&'a str,lemma:&'a str,upos:&'a str,xpos:&'a str,feats:&'a str}
fn component_tuple(c:&Value)->Result<ComponentIdKey<'_>,String>{Ok(ComponentIdKey{form:s(c,"form")?,lemma:s(c,"lemma")?,upos:s(c,"upos")?,xpos:s(c,"xpos")?,feats:s(c,"feats")?})}
fn wrapper_class(i:usize,v:&Value,ordinal:usize,c:&Value)->Result<ComponentClass,String>{
 let tuple=component_tuple(c)?;let id=s(v,"id")?.to_owned();let mut members=arr(v,"witnesses")?.iter().map(|w|s(w,"id").map(str::to_owned)).collect::<Result<Vec<_>,_>>()?;members.sort();
 let reusable=b(v,"reusable")?&&v["alignment"]["kind"]!="virtual_replace_whole";
 Ok(ComponentClass{class_id:format!("a9tc-class-{}",serialized_sha(&(i,&id,ordinal,&tuple))?),form:tuple.form.into(),lemma:tuple.lemma.into(),lemma_sha256:raw_sha(tuple.lemma),upos:tuple.upos.into(),xpos:tuple.xpos.into(),feats:feats(tuple.feats)?,member_ids:members.clone(),admitted_member_ids:if reusable{members}else{Vec::new()},admitted:reusable,span_index:i,context:Context::Wrapper{variant_id:id,ordinal,arity:arr(v,"components")?.len(),virtual_component:v["alignment"]["kind"]=="virtual_replace_whole"}})
}

fn exact_plain_classes(l:&A9sLattice,i:usize)->Vec<ComponentClass>{
 l.tokens[i].classes.iter().map(|x|ComponentClass{class_id:x.class_id.clone(),form:x.surface.clone(),lemma:x.lemma.clone(),lemma_sha256:x.lemma_sha256.clone(),upos:x.upos.clone(),xpos:x.xpos.clone(),feats:x.feats.clone(),member_ids:x.member_ids.clone(),admitted_member_ids:x.admitted_member_ids.clone(),admitted:x.admitted,span_index:i,context:Context::Plain}).collect()
}
fn component_reading_agrees(c:&Value,form:&str,lemma:&str,upos:&str,xpos:&str,f:&BTreeMap<String,String>)->Result<bool,String>{
 Ok(s(c,"form")?==form&&s(c,"lemma")?==lemma&&s(c,"upos")?==upos&&s(c,"xpos")?==xpos&&features(c)?==*f)
}
fn features(c:&Value)->Result<BTreeMap<String,String>,String>{
 feats(s(c,"feats")?)
}
fn matches_source_wrapper(w:&Value,v:&Value)->Result<bool,String>{
 let a=arr(w,"components")?;let d=arr(v,"components")?;
 if a.len()!=d.len(){return Ok(false)}
 for (raw,c) in a.iter().zip(d){
  let r=&raw["reading"];let f:BTreeMap<String,String>=serde_json::from_value(r["feats"].clone()).map_err(|e|e.to_string())?;
  if !component_reading_agrees(c,s(raw,"form")?,s(r,"lemma")?,s(r,"upos")?,s(r,"xpos")?,&f)?{return Ok(false)}
 }Ok(true)
}
type Choice = (ParentChoiceReceipt,Vec<Vec<ComponentClass>>);
fn new_parent(i:usize,start:usize,end:usize)->ParentChoiceReceipt{
 ParentChoiceReceipt{span_index:i,start,end,variant_id:None,upstream_wrapper_ids:Vec::new(),plain_variant_links:Vec::new(),unresolved_reason:None,alignment:"unresolved".into(),ownership:Vec::new()}
}
fn independently_expand_parent(l:&A9sLattice,i:usize,inventory:&BTreeMap<&str,Vec<&Value>>,c:&mut Counts)->Result<Vec<Choice>,Stop>{
 let t=&l.tokens[i];let source=serde_json::to_value(&l.source_lattice.tokens[i]).map_err(|e|e.to_string())?;
 let raw=arr(&source,"wrappers")?;
 let variants=inventory.get(t.text.as_str()).cloned().unwrap_or_default();
 if variants.len()>16{return Err(Stop::Resource("independent_wrapper_alignment_limit"))}
 let mut all=Vec::new();let mut links=Vec::new();let mut matched=BTreeSet::new();let plain=exact_plain_classes(l,i);
 for v in variants{
  c.work(1)?;let mut p=new_parent(i,t.start,t.end);let id=s(v,"id")?;p.variant_id=Some(id.into());
  if v["kind"]=="plain"{
   let component=&v["components"][0];let mut fits=false;
   for class in &plain{if component_reading_agrees(component,&class.form,&class.lemma,&class.upos,&class.xpos,&class.feats)?{links.push((id.into(),class.class_id.clone()));fits=true;}}
   if !fits{p.unresolved_reason=Some("catalogue_plain_variant_missing_from_lexical_lattice".into());all.push((p,Vec::new()))}
  }else{
   for w in raw{c.work(1)?;if matches_source_wrapper(w,v)?{let x=s(w,"id")?.to_owned();matched.insert(x.clone());p.upstream_wrapper_ids.push(x)}}
   p.upstream_wrapper_ids.sort();let alignment=s(&v["alignment"],"kind")?;p.alignment=alignment.into();
   let components=arr(v,"components")?;let mut positions=Vec::new();
   for (ordinal,component) in components.iter().enumerate(){
    c.work(1)?;
    let owner=if alignment=="exact_partition"{
     let r=&v["alignment"]["ranges"][ordinal];let lo=t.start.checked_add(u(r,"start")?).ok_or_else(||"ownership overflow".to_owned())?;let hi=t.start.checked_add(u(r,"end")?).ok_or_else(||"ownership overflow".to_owned())?;
     ComponentOwnership{ordinal,raw_start:Some(lo),raw_end:Some(hi),virtual_component:false}
    }else{ComponentOwnership{ordinal,raw_start:None,raw_end:None,virtual_component:true}};
    p.ownership.push(owner);positions.push(vec![wrapper_class(i,v,ordinal,component)?]);
   }
   all.push((p,positions));
  }
 }
 if !plain.is_empty(){let mut p=new_parent(i,t.start,t.end);p.alignment="plain".into();links.sort();p.plain_variant_links=links;p.ownership.push(ComponentOwnership{ordinal:0,raw_start:Some(t.start),raw_end:Some(t.end),virtual_component:false});all.push((p,vec![plain]))}
 for w in raw{let id=s(w,"id")?;if !matched.contains(id){let mut p=new_parent(i,t.start,t.end);p.upstream_wrapper_ids.push(id.into());p.unresolved_reason=Some("upstream_wrapper_without_verified_exact_catalogue_alignment".into());all.push((p,Vec::new()));}}
 if all.is_empty(){let mut p=new_parent(i,t.start,t.end);p.unresolved_reason=Some("no_component_evidence".into());all.push((p,Vec::new()));}
 Ok(all)
}
fn independent_component_paths(text:&str,l:&A9sLattice,inventory:&BTreeMap<&str,Vec<&Value>>,limits:&Limits,c:&mut Counts)->Result<Vec<PathAlternative>,Stop>{
 let mut options=Vec::new();for i in 0..l.tokens.len(){options.push(independently_expand_parent(l,i,inventory,c)?);}
 // Independent physical partition walk followed by a Cartesian expansion
 // of parent alternatives. Every component path is reconstructed separately
 // from the source; producer inventory/hash never determines enumeration.
 let mut result=Vec::new();
 for path in paths(text,&independent_plain_spans(l)?,limits,c)?{
  let mut partials=vec![(Vec::<ParentChoiceReceipt>::new(),Vec::<Vec<ComponentClass>>::new())];
  for span in path{
   let mut next=Vec::new();
   for (parents,components) in partials{
    for (p,cs) in &options[span]{
     c.state(limits)?;c.work(1)?;
     if parents.len()>=limits.max_tokens||components.len()+cs.len()>limits.max_tokens||next.len()>=limits.max_candidates{return Err(Stop::Resource("independent_component_path_limit"))}
     let mut ps=parents.clone();let mut xs=components.clone();ps.push(p.clone());xs.extend(cs.clone());next.push((ps,xs));
    }
   }partials=next;
  }
  for (choices,components) in partials{
   if result.len()>=limits.max_candidates{return Err(Stop::Resource("independent_complete_path_limit"))}
   let mut n=0usize;for p in &choices{n+=p.ownership.len()+p.upstream_wrapper_ids.len()+p.plain_variant_links.len()*2+1;}
   for cl in components.iter().flatten(){n+=cl.member_ids.len()+cl.admitted_member_ids.len()+1;}
   c.leaf_refs+=n;if c.leaf_refs>limits.max_proof_edges{return Err(Stop::Resource("independent_component_proof_limit"))}
   let path_id=format!("a9tp-{}",serialized_sha(&(&choices,&components))?);
   let unresolved=choices.iter().any(|x|x.unresolved_reason.is_some());
   let has_wrapper=choices.iter().any(|x|matches!(x.alignment.as_str(),"exact_partition"|"virtual_replace_whole")||!x.upstream_wrapper_ids.is_empty());
   result.push(PathAlternative{path_id,choices,components,unresolved,has_wrapper});
  }
 }
 result.sort_by(|x,y|x.path_id.cmp(&y.path_id));
 if result.windows(2).any(|p|p[0].path_id==p[1].path_id){return Err("duplicate independently generated component path".to_owned().into())}
 Ok(result)
}
/// A9w independent raw-source path audit. Reconstructs every lexical
/// member and physical/component alternative; receives no producer paths.
/// Retains the A9u independent limits and counters; cap refusal is atomic.
pub(super) fn a9w_independent_paths(text:&str,lattice:&A9sLattice,wrapper:&super::a9t_wrapper::WrapperCatalog,requested:&super::a9u_compose::ComposeLimits)->Result<Value,String>{
 let limits:Limits=serde_json::from_value(serde_json::to_value(requested).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 if !limits.valid(){return Err("A9w independent path limits outside declared bounds".into())}
 let source=&lattice.source_lattice;
 let (_,partition)=independent_quotient(source,lattice,text,!cfg!(test))?;
 let complete_source=source.status=="lexical_lattice_candidates";
 let mut c=Counts{partition,complete_source,..Counts::default()};
 let (complete,reason,paths)=if !complete_source{
  (false,Some("abstain_lexical_lattice"),vec![])
 }else if text.len()>MAX_INPUT_BYTES||lattice.tokens.len()>MAX_SPANS||!lattice.fixed_class_cap_satisfied||lattice.tokens.iter().any(|t|t.classes.len()>limits.max_classes_per_span){
  (false,Some("input_or_lexical_class_lattice_limit"),vec![])
 }else{
  let w=serde_json::to_value(wrapper).map_err(|e|e.to_string())?;
  let inventory=check_wrapper_catalogue(&w)?;
  match independent_component_paths(text,lattice,&inventory,&limits,&mut c){
   Ok(v)=>(true,None,v),Err(Stop::Resource(r))=>(false,Some(r),vec![]),Err(Stop::Invalid(e))=>return Err(e)
  }
 };
 Ok(json!({"schema":"idea-a9w-independent-path-inventory-v1","source_sha256":raw_sha(text),"lattice_receipt_id":lattice.receipt_id,"source_lattice_receipt_id":source.receipt_id,"wrapper_catalog_sha256":serialized_sha(wrapper)?,"limits":limits,"complete":complete,"reason":reason,"paths":paths,"path_count":paths.len(),"search_states":c.states,"physical_paths":c.paths,"proof_references_charged":c.leaf_refs,"structural_work":c.work}))
}

fn independent_plain_spans(l:&A9sLattice)->Result<Vec<Span>,String>{
 Ok(l.tokens.iter().map(|t|Span{context:Context::Plain,start:t.start,end:t.end,orthographic:t.orthographic,reusable_wrapper:false,weak_wrapper:false,readings:Vec::new()}).collect())
}
/// A contextual endpoint identifies its exact wrapper variant and ordinal,
/// but does not state whether another incidence belongs to the same parent
/// occurrence. Repeating the variant therefore blocks unique admission;
/// retain the full finite path and all diagnostic tree candidates.
fn repeated_wrapper_variant(p:&PathAlternative)->bool{
 let mut seen=BTreeSet::new();
 p.choices.iter().filter(|x|matches!(x.alignment.as_str(),"exact_partition"|"virtual_replace_whole"))
  .filter_map(|x|x.variant_id.as_ref()).any(|id|!seen.insert(id))
}
fn flat_spans(p:&PathAlternative)->Result<Vec<Span>,String>{
 let mut spans=Vec::new();
 for classes in &p.components{
  let ctx=classes.first().ok_or("empty flattened component domain")?.context.clone();
  if classes.iter().any(|c|c.context!=ctx){return Err("mixed wrapper context classes in one basic component".into())}
  let readings=classes.iter().map(|c|Reading{id:c.class_id.clone(),lemma:c.lemma.clone(),lemma_sha256:c.lemma_sha256.clone(),shape:Shape{upos:c.upos.clone(),xpos:c.xpos.clone(),feats:c.feats.clone()},admitted:c.admitted,member_ids:c.member_ids.clone(),admitted_member_ids:c.admitted_member_ids.clone()}).collect();
  spans.push(Span{context:ctx,start:0,end:0,orthographic:false,reusable_wrapper:false,weak_wrapper:false,readings});
 }Ok(spans)
}

fn context_shape_check(ctx:&Context,shape:&Shape,variants:&BTreeMap<&str,&Value>,lexical:Option<&Lexical>)->Result<(),String>{
 if let Context::Wrapper{variant_id,ordinal,arity,virtual_component}=ctx{
  let v=variants.get(variant_id.as_str()).ok_or("star refers to missing exact wrapper variant")?;
  let cs=arr(v,"components")?;
  if v["kind"]!="wrapper"||cs.len()!=*arity||*ordinal>=*arity||*virtual_component!=(v["alignment"]["kind"]=="virtual_replace_whole"){return Err("star wrapper context ordinal/arity/alignment mismatch".into())}
  let c=&cs[*ordinal];
  if s(c,"upos")?!=shape.upos||s(c,"xpos")?!=shape.xpos||features(c)?!=shape.feats{return Err("star component typed context mismatch".into())}
  if let Some(Lexical::Literal{lemma_sha256})=lexical{if lemma_sha256!=&raw_sha(s(c,"lemma")?){return Err("star component literal lemma mismatch".into())}}
 }
 Ok(())
}
fn combined_catalogue<'a>(old:&'a FragmentCatalog,stars:&'a super::a9t_star::StarCatalog,variant_index:&BTreeMap<&str,&Value>)->Result<VerifyCatalog<'a>,String>{
 verify_catalogue(old)?;
 let mut entries=BTreeMap::new();for(id,e)in &old.entries{
  entries.insert(id.clone(),VerifyEntry{body:&e.body,support:&e.support,contexts:vec![Context::Plain;e.body.vertices.len()],incoming_contexts:e.body.vertices.iter().map(|v|matches!(v.incoming,Incoming::Open{..}).then_some(Context::Plain)).collect(),outbound_contexts:e.body.vertices.iter().map(|v|vec![Context::Plain;v.outbound_open.len()]).collect()});
 }
 for (id,e) in &stars.entries{
  let v=serde_json::to_value(e).map_err(|e|e.to_string())?;
  let expected=canonical_sha(&json!({"body":v["body"],"contexts":v["contexts"],"incoming_contexts":v["incoming_contexts"],"outbound_contexts":v["outbound_contexts"]}))?;
  if &expected!=id{return Err("contextual star exact body digest mismatch".into())}
  body_valid(&canonical_sha(&e.body)?,&e.body)?;
  let contexts:Vec<Context>=serde_json::from_value(v["contexts"].clone()).map_err(|e|e.to_string())?;
  let incoming_contexts:Vec<Option<Context>>=serde_json::from_value(v["incoming_contexts"].clone()).map_err(|e|e.to_string())?;
  let outbound_contexts:Vec<Vec<Context>>=serde_json::from_value(v["outbound_contexts"].clone()).map_err(|e|e.to_string())?;
  let n=e.body.vertices.len();if contexts.len()!=n||incoming_contexts.len()!=n||outbound_contexts.len()!=n{return Err("star context vectors wrong arity".into())}
  if contexts.iter().chain(incoming_contexts.iter().flatten()).chain(outbound_contexts.iter().flatten()).all(|x|*x==Context::Plain){return Err("contextual catalogue entry has no wrapper incidence".into())}
  let slots=e.body.vertices.iter().filter_map(|v|match v.lexical{Lexical::Slot{slot}=>Some(slot.to_string()),_=>None}).collect::<BTreeSet<_>>();
  let witness=e.witness_sha256.iter().collect::<BTreeSet<_>>();let support=&e.support;
  if e.body.scope!="unresolved"||((e.body.abstraction=="abstract")!=(!slots.is_empty()))||!matches!(e.body.abstraction.as_str(),"literal"|"abstract")||slots!=support.slots.keys().cloned().collect::<BTreeSet<_>>()||
   support.document_count==0||support.document_count>support.witness_count||support.witness_count!=e.witness_sha256.len()||witness.len()!=e.witness_sha256.len()||e.witness_sha256.iter().any(|id|!hash_ok(id)){return Err("contextual star support/witness mismatch".into())}
  for slot in support.slots.values(){if slot.doc_count!=support.document_count||slot.lemma_count==0||slot.lemma_count>support.witness_count||slot.cross_doc_distinct!=(slot.doc_count>=2&&slot.lemma_count>=2){return Err("contextual star slot diversity mismatch".into())}}
  if support.reusable!=(support.document_count>=2&&support.slots.values().all(|v|v.cross_doc_distinct)){return Err("contextual reusable flag mismatch".into())}
  for(i,node)in e.body.vertices.iter().enumerate(){
   context_shape_check(&contexts[i],&node.shape,variant_index,Some(&node.lexical))?;
   match (&node.incoming,&incoming_contexts[i]){
    (Incoming::Open{endpoint_shape,..},Some(ctx))=>context_shape_check(ctx,endpoint_shape,variant_index,None)?,
    (Incoming::Open{..},None)|(_,Some(_))=>return Err("open incoming context inventory mismatch".into()),
    _=>{}
   }
   if node.outbound_open.len()!=outbound_contexts[i].len(){return Err("outbound context multiset length mismatch".into())}
   for (port,ctx) in node.outbound_open.iter().zip(&outbound_contexts[i]){context_shape_check(ctx,&port.endpoint_shape,variant_index,None)?;}
  }
  if entries.insert(id.clone(),VerifyEntry{body:&e.body,support,contexts,incoming_contexts,outbound_contexts}).is_some(){return Err("duplicate plain/contextual star ID".into())}
 }
 Ok(VerifyCatalog{entries})
}
// Independent joint state, separate from producer's CSP types and code. Wire
// order is frozen solely for exact trace identity; branch search below is an
// independently implemented parent-value enumeration.
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum TraceParent{Root,Edge{head:usize,relation:String}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct JointValue{class_id:String,parent:TraceParent}
#[derive(Clone,Debug,PartialEq,Eq)]
struct Domains{values:Vec<BTreeSet<JointValue>>,active:BTreeSet<usize>}
fn root_value(x:&JointValue)->bool{matches!(x.parent,TraceParent::Root)}
fn attached(x:&JointValue,to:usize)->bool{matches!(x.parent,TraceParent::Edge{head,..}if head==to)}
fn edge_value(class:&str,head:usize,relation:&str)->JointValue{JointValue{class_id:class.into(),parent:TraceParent::Edge{head,relation:relation.into()}}}
fn placement_explicit(p:&Placement,b:&FragmentBody)->Vec<(usize,JointValue)>{
 let mut out=Vec::new();
 for v in &b.vertices{if matches!(v.incoming,Incoming::Root{..}){out.push((p.leaf.mapping[v.vertex],JointValue{class_id:p.leaf.class_ids[v.vertex].clone(),parent:TraceParent::Root}))}}
 for e in &b.edges{out.push((p.leaf.mapping[e.child],edge_value(&p.leaf.class_ids[e.child],p.leaf.mapping[e.head],&e.relation)));}
 out.sort();out
}
fn domain_start(cat:&VerifyCatalog,placements:&[Placement],n:usize,c:&mut Counts)->Result<Domains,Stop>{
 let mut ds=Domains{values:vec![BTreeSet::new();n],active:(0..placements.len()).collect()};
 for p in placements{let e=&cat.entries[&p.leaf.fragment_id];c.work(e.body.vertices.len()+e.body.edges.len()+1)?;
  for (i,v) in placement_explicit(p,e.body){ds.values[i].insert(v);}
 }Ok(ds)
}
fn domain_id(path_id:&str,d:&Domains)->Result<String,String>{serialized_sha(&(path_id,&d.values,&d.active))}
fn class_matches(spans:&[Span],i:usize,class:&str,shape:&Shape,ctx:&Context,c:&mut Counts)->Result<bool,Stop>{
 c.work(spans[i].readings.len()+1)?;
 Ok(&spans[i].context==ctx&&spans[i].readings.iter().any(|r|r.id==class&&&r.shape==shape))
}
fn incoming_possible(p:&Placement,e:&VerifyEntry,local:usize,d:&Domains,spans:&[Span],c:&mut Counts)->Result<bool,Stop>{
 let i=p.leaf.mapping[local];let v=&e.body.vertices[local];
 let Incoming::Open{relation,endpoint_shape,child_before_head,adjacent}=&v.incoming else{return Ok(true)};
 let ctx=e.incoming_contexts[local].as_ref().ok_or("missing incoming context".to_owned())?;
 for a in &d.values[i]{
  c.work(1)?;if a.class_id!=p.leaf.class_ids[local]{continue}
  let TraceParent::Edge{head,relation:r}=&a.parent else{continue};
  if r!=relation||p.leaf.mapping.contains(head)||(i<*head)!=*child_before_head||(i.abs_diff(*head)==1)!=*adjacent{continue}
  for b in &d.values[*head]{c.work(1)?;if class_matches(spans,*head,&b.class_id,endpoint_shape,ctx,c)?{return Ok(true)}}
 }
 Ok(false)
}
fn explicit_possible(p:&Placement,e:&VerifyEntry,local:usize,d:&Domains,c:&mut Counts)->Result<bool,Stop>{
 let i=p.leaf.mapping[local];let v=&e.body.vertices[local];let class=&p.leaf.class_ids[local];c.work(d.values[i].len()+1)?;
 if !d.values[i].iter().any(|a|&a.class_id==class){return Ok(false)}
 let expected=match &v.incoming{
  Incoming::Root{..}=>Some(JointValue{class_id:class.clone(),parent:TraceParent::Root}),
  Incoming::Consumed{head_vertex,relation}=>Some(edge_value(class,p.leaf.mapping[*head_vertex],relation)),
  Incoming::Open{..}=>None,
 };
 Ok(expected.is_none_or(|x|d.values[i].contains(&x)))
}

/// Independent mandatory-first augmenting matcher. First match every mandatory
/// child to a distinct port using alternating paths. Then augment each empty
/// port to an unmatched optional child (all previously matched mandatory
/// children remain matched along an augmenting path). Both phases find a
/// maximum matching of their bipartite graph. Failure certifies no matching
/// covering all ports and mandatory children; success is only a necessary
/// condition. Duplicate ports remain distinct indices.
fn exact_bipartite_feasible(edges:&[Vec<usize>],mandatory:&BTreeSet<usize>,n:usize,c:&mut Counts)->Result<bool,Stop>{
 if mandatory.len()>edges.len()||edges.len()>n{return Ok(false)}
 let mut port_to=vec![None;edges.len()];let mut child_to=vec![None;n];
 fn add_child(child:usize,edges:&[Vec<usize>],port_to:&mut[Option<usize>],child_to:&mut[Option<usize>],seen:&mut[bool],c:&mut Counts)->Result<bool,Stop>{
  for p in 0..edges.len(){c.work(1+edges[p].len())?;if seen[p]||!edges[p].contains(&child){continue}seen[p]=true;
   let old=port_to[p];if old.is_none()||add_child(old.unwrap(),edges,port_to,child_to,seen,c)?{
    port_to[p]=Some(child);child_to[child]=Some(p);return Ok(true)
   }
  }Ok(false)
 }
 for &j in mandatory{if j>=n||!add_child(j,edges,&mut port_to,&mut child_to,&mut vec![false;edges.len()],c)?{return Ok(false)}}
 fn add_port(p:usize,edges:&[Vec<usize>],port_to:&mut[Option<usize>],child_to:&mut[Option<usize>],seen:&mut[bool],c:&mut Counts)->Result<bool,Stop>{
  for &j in &edges[p]{c.work(1)?;if j>=child_to.len(){return Err("invalid child matching index".to_owned().into())}if seen[j]{continue}seen[j]=true;
   let old=child_to[j];if old.is_none()||add_port(old.unwrap(),edges,port_to,child_to,seen,c)?{
    port_to[p]=Some(j);child_to[j]=Some(p);return Ok(true)
   }
  }Ok(false)
 }
 for p in 0..edges.len(){if port_to[p].is_none()&&!add_port(p,edges,&mut port_to,&mut child_to,&mut vec![false;n],c)?{return Ok(false)}}
 Ok(port_to.iter().all(Option::is_some)&&mandatory.iter().all(|j|child_to[*j].is_some()))
}
fn outbound_possible(p:&Placement,e:&VerifyEntry,local:usize,d:&Domains,spans:&[Span],c:&mut Counts)->Result<bool,Stop>{
 let center=p.leaf.mapping[local];let v=&e.body.vertices[local];let n=d.values.len();
 let consumed=e.body.edges.iter().filter(|x|x.head==local).map(|x|p.leaf.mapping[x.child]).collect::<BTreeSet<_>>();
 let mut mandatory=BTreeSet::new();
 for (i,ds) in d.values.iter().enumerate(){if i==center{continue}c.work(ds.len()+1)?;
  if !ds.is_empty()&&ds.iter().all(|a|attached(a,center)){
   if p.leaf.mapping.contains(&i){if !consumed.contains(&i){return Ok(false)}}else{mandatory.insert(i);}
  }
 }
 if v.outbound_open.len()>n-p.leaf.mapping.len(){return Ok(false)}
 let mut edges=Vec::new();
 for (k,port) in v.outbound_open.iter().enumerate(){
  let mut eligible=Vec::new();let ctx=&e.outbound_contexts[local][k];
  for j in 0..n{c.work(1)?;if p.leaf.mapping.contains(&j)||(j<center)!=port.child_before_head||(j.abs_diff(center)==1)!=port.adjacent{continue}
   for a in &d.values[j]{c.work(1)?;
    if matches!(&a.parent,TraceParent::Edge{head,relation}if *head==center&&relation==&port.relation)&&class_matches(spans,j,&a.class_id,&port.endpoint_shape,ctx,c)?{eligible.push(j);break}
   }
  }edges.push(eligible);
 }
 exact_bipartite_feasible(&edges,&mandatory,n,c)
}
fn placement_feasible(p:&Placement,e:&VerifyEntry,d:&Domains,spans:&[Span],c:&mut Counts)->Result<bool,Stop>{
 for i in 0..e.body.vertices.len(){
  if !explicit_possible(p,e,i,d,c)?||!incoming_possible(p,e,i,d,spans,c)?||!outbound_possible(p,e,i,d,spans,c)?{return Ok(false)}
 }Ok(true)
}
fn supported_values(cat:&VerifyCatalog,places:&[Placement],d:&Domains,c:&mut Counts)->Result<Vec<BTreeSet<JointValue>>,Stop>{
 let mut supports=vec![BTreeSet::new();d.values.len()];
 for &i in &d.active{let p=places.get(i).ok_or("unknown placement".to_owned())?;let e=&cat.entries[&p.leaf.fragment_id];c.work(e.body.vertices.len()+e.body.edges.len()+1)?;
  for (pos,j) in placement_explicit(p,e.body){supports[pos].insert(j);}
 }Ok(supports)
}
fn forced_roots(d:&Domains,c:&mut Counts)->Result<Vec<usize>,Stop>{
 let mut out=Vec::new();for(i,ds)in d.values.iter().enumerate(){c.work(ds.len()+1)?;if !ds.is_empty()&&ds.iter().all(root_value){out.push(i)}}
 Ok(out)
}
fn branch_impossible(d:&Domains,reason:&str,c:&mut Counts)->Result<bool,Stop>{
 let n=d.values.len();match reason{
 "empty_domain"=>Ok(d.values.iter().any(BTreeSet::is_empty)),
 "no_possible_root"=>{for ds in &d.values{c.work(ds.len()+1)?;if ds.iter().any(root_value){return Ok(false)}}Ok(true)},
 "multiple_forced_roots"=>Ok(forced_roots(d,c)?.len()>1),
 "committed_cycle"=>{
  // A directed parent may be committed without fixing its lexical class.
  let mut heads=vec![None;n];for(i,ds)in d.values.iter().enumerate(){
   c.work(ds.len()+1)?;let mut it=ds.iter();let Some(first)=it.next()else{continue};let TraceParent::Edge{head,..}=first.parent else{continue};
   if it.all(|x|attached(x,head)){heads[i]=Some(head);}
  }
  for i in 0..n{let mut seen=BTreeSet::new();let mut j=i;while let Some(h)=heads[j]{c.work(1)?;if !seen.insert(j){return Ok(true)}j=h;}}
  Ok(false)
 },_=>Err("unknown producer branch rejection reason".to_owned().into())
 }
}
fn impossible_any(d:&Domains,c:&mut Counts)->Result<bool,Stop>{
 for reason in ["empty_domain","no_possible_root","multiple_forced_roots","committed_cycle"]{if branch_impossible(d,reason,c)?{return Ok(true)}}Ok(false)
}
// This checker propagates by recomputing a necessary complete-star
// compatibility upper bound, not producer queues or prune trace. Every
// removal from the joint domains is justified by absence of explicit
// witness among potentially compatible original placements.
fn independent_propagation(cat:&VerifyCatalog,places:&[Placement],spans:&[Span],d:&mut Domains,c:&mut Counts,l:&Limits)->Result<bool,Stop>{
 loop{
  c.state(l)?;if impossible_any(d,c)?{return Ok(false)}
  let mut compatible=BTreeSet::new();for i in &d.active{
   c.work(1)?;let p=&places[*i];let e=&cat.entries[&p.leaf.fragment_id];
   if placement_feasible(p,e,d,spans,c)?{compatible.insert(*i);}
  }
  let mut changed=compatible!=d.active;c.pruned_placements+=d.active.len()-compatible.len();d.active=compatible;
  let supports=supported_values(cat,places,d,c)?;let roots=forced_roots(d,c)?;
  for (i,ds) in d.values.iter_mut().enumerate(){let before=ds.len();c.work(before+1)?;
   ds.retain(|v|supports[i].contains(v)&&(!root_value(v)||roots.len()!=1||roots[0]==i));c.pruned_values+=before-ds.len();changed|=before!=ds.len();
  }
  if !changed{return Ok(!impossible_any(d,c)?)}
 }
}
fn joint_search(cat:&VerifyCatalog,spans:&[Span],path:&[usize],places:&[Placement],mut d:Domains,limits:&Limits,c:&mut Counts,out:&mut BTreeMap<String,Candidate>)->Result<(),Stop>{
 c.state(limits)?;if !independent_propagation(cat,places,spans,&mut d,c,limits)?{return Ok(())}
 let n=d.values.len();
 // Independent deterministic value branch ordering: MRV, ties by reverse
 // basic position, then exact typed values in reverse sorted order (not
 // producer state order). All values are visited, no score or frequency.
 if let Some(i)=(0..n).filter(|i|d.values[*i].len()>1).min_by_key(|i|(d.values[*i].len(),std::cmp::Reverse(*i))){
  for value in d.values[i].iter().rev(){c.work(d.values.iter().map(BTreeSet::len).sum::<usize>()+d.active.len()+1)?;
   let mut child=d.clone();child.values[i]=BTreeSet::from([value.clone()]);joint_search(cat,spans,path,places,child,limits,c,out)?;
  }return Ok(())
 }
 let selected=d.values.iter().map(|ds|ds.iter().next().unwrap()).collect::<Vec<_>>();
 let mut reads=Vec::new();for(i,v)in selected.iter().enumerate(){reads.push(spans[path[i]].readings.iter().position(|r|r.id==v.class_id).ok_or("joint class absent".to_owned())?);}
 let mut parents=Vec::new();for(i,v)in selected.iter().enumerate(){let (head,head_reading,rel)=match &v.parent{TraceParent::Root=>(None,None,"root".into()),TraceParent::Edge{head,relation}=>(Some(*head),Some(reads[*head]),relation.clone())};parents.push(ParentChoice{child_reading:reads[i],head,head_reading,relation:rel})}
 // Independent full original placement compatibility and explicit cover, not
 // a subset chosen by propagation. Single-root/cycle checked on singleton
 // domains by impossible_any above.
 if let Some(found)=candidate(cat,spans,path,places,&reads,&parents,limits,c)?{
  if out.insert(found.candidate_id.clone(),found).is_some(){return Err("duplicate independent complete tree".to_owned().into())}
  if out.len()>limits.max_candidates{return Err(Stop::Resource("independent_candidate_limit"))}
 }
 Ok(())
}


#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct ProblemReceipt{path_id:String,original_placement_inventory_sha256:String,initial_state_id:String}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct PlacementRemoval{placement:usize,reason:String,vertex:Option<usize>}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct ValueRemoval{position:usize,value:JointValue,reason:String}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum TraceAction{Branch{position:usize,value:JointValue},RemovePlacements{items:Vec<PlacementRemoval>},RemoveValues{items:Vec<ValueRemoval>},Reject{reason:String}}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Certificate{path_id:String,before_state_id:String,after_state_id:String,action:TraceAction}
#[derive(Default)]
struct TraceCounts{branches:usize,placement_removals:usize,value_removals:usize,rejected_branches:usize}
fn charge_state(d:&Domains,c:&mut Counts)->Result<(),Stop>{c.work(d.values.iter().map(BTreeSet::len).sum::<usize>()+d.active.len()+d.values.len()+1)}
fn charge_trace(n:usize,c:&mut Counts,l:&Limits)->Result<(),Stop>{c.trace_refs+=n;c.leaf_refs+=n;if c.leaf_refs>l.max_proof_edges{return Err(Stop::Resource("independent_trace_reference_limit"))}Ok(())}

// Replay every producer branch-local prune proof independently. It is not
// sufficient to prove one derivation: the separate complete candidate-set
// enumeration below still runs from the original full exact inventory.
fn verify_trace(path_id:&str,cat:&VerifyCatalog,places:&[Placement],spans:&[Span],problem:&ProblemReceipt,certs:&[&Certificate],initial:&Domains,limits:&Limits,c:&mut Counts,totals:&mut TraceCounts)->Result<(),Stop>{
 let leaves=places.iter().map(|p|&p.leaf).collect::<Vec<_>>();c.work(leaves.len()+1)?;
 if problem.path_id!=path_id||problem.original_placement_inventory_sha256!=serialized_sha(&leaves)?||problem.initial_state_id!=domain_id(path_id,initial)?{return Err("producer problem receipt not bound to independent original placement/domain inventory".to_owned().into())}
 charge_trace(1,c,limits)?;
 let mut states=BTreeMap::new();states.insert(problem.initial_state_id.clone(),initial.clone());
 
 for cert in certs{
  c.work(1)?;c.trace_events+=1;
  if cert.path_id!=path_id{return Err("cross-path propagation certificate".to_owned().into())}
  let before=states.get(&cert.before_state_id).ok_or("certificate prior state is not independently reachable".to_owned())?;charge_state(before,c)?;
  let mut after=before.clone();
  let refs=match &cert.action{
   TraceAction::Branch{position,value}=>{
    let ds=before.values.get(*position).ok_or("branch position out of range".to_owned())?;
    if ds.len()<=1||!ds.contains(value){return Err("invalid branch value in prior domain".to_owned().into())}
    after.values[*position]=BTreeSet::from([value.clone()]);totals.branches+=1;2
   },
   TraceAction::RemovePlacements{items}=>{
    if items.is_empty(){return Err("empty placement pruning batch".to_owned().into())}
    let mut ids=BTreeSet::new();
    for x in items{
     if !before.active.contains(&x.placement)||!ids.insert(x.placement){return Err("placement absent or duplicate in prune batch".to_owned().into())}
     let p=places.get(x.placement).ok_or("prune placement out of independent inventory".to_owned())?;let e=&cat.entries[&p.leaf.fragment_id];
     let v=x.vertex.filter(|i|*i<e.body.vertices.len()).ok_or("prune certificate vertex missing/out of range".to_owned())?;
     let impossible=match x.reason.as_str(){
      "explicit_commitment_absent"=>!explicit_possible(p,e,v,before,c)?,
      "incoming_pair_absent"=>!incoming_possible(p,e,v,before,spans,c)?,
      "outbound_matching_impossible"=>!outbound_possible(p,e,v,before,spans,c)?,
      _=>return Err("unrecognized placement proof reason".to_owned().into())
     };
     if !impossible{return Err(format!("unsound placement pruning certificate {}",x.reason).into())}
     after.active.remove(&x.placement);
    }totals.placement_removals+=items.len();items.len()
   },
   TraceAction::RemoveValues{items}=>{
    if items.is_empty(){return Err("empty value pruning batch".to_owned().into())}
    let supports=supported_values(cat,places,before,c)?;let roots=forced_roots(before,c)?;let mut unique=BTreeSet::new();
    for x in items{
     let ds=before.values.get(x.position).ok_or("value prune position out of range".to_owned())?;
     if !ds.contains(&x.value)||!unique.insert((x.position,x.value.clone())){return Err("value absent or duplicate in prune batch".to_owned().into())}
     let impossible=match x.reason.as_str(){
      "no_surviving_explicit_witness"=>!supports[x.position].contains(&x.value),
      "unique_root_constraint"=>roots.iter().any(|r|*r!=x.position)&&root_value(&x.value),
      _=>return Err("unknown value-removal reason".to_owned().into())
     };
     if !impossible{return Err("unsound value pruning certificate".to_owned().into())}
     after.values[x.position].remove(&x.value);
    }totals.value_removals+=items.len();items.len()*2
   },
   TraceAction::Reject{reason}=>{
    if !branch_impossible(before,reason,c)?{return Err("unsound branch rejection certificate".to_owned().into())}
    totals.rejected_branches+=1;0
   }
  };
  charge_trace(1+refs,c,limits)?;charge_state(&after,c)?;
  if domain_id(path_id,&after)?!=cert.after_state_id{return Err("producer prune after-state digest differs from independent update".to_owned().into())}
  if let Some(old)=states.get(&cert.after_state_id){if old!=&after{return Err("domain-state identity collision".to_owned().into())}}else{states.insert(cert.after_state_id.clone(),after);}
 }
 Ok(())
}

fn unsigned_receipt(status:&str,claimed:&Value,c:&Counts,reason:Option<&str>,paths:Option<&[PathAlternative]>,verified:Option<&BTreeMap<String,Candidate>>)->Result<Value,String>{
 let unique=verified.is_some()&&claimed["status"]=="syntax_candidate_requires_independent_verification";
 let mut v=json!({"schema":"idea-a9u-independent-verification-v1","status":status,"reason":reason,
  "catalog_sha256":claimed["catalog_sha256"],"lattice_receipt_id":claimed["lattice_receipt_id"],"source_sha256":claimed["source_sha256"],"source_lattice_receipt_id":claimed["source_lattice_receipt_id"],
  "wrapper_catalog_sha256":claimed["wrapper_catalog_sha256"],"star_catalog_sha256":claimed["star_catalog_sha256"],
  "parser_result_sha256":canonical_sha(claimed)?,"checker_algorithm":"independent_source_partition_joint_parent_assignment_with_context_star_feasibility_and_exact_complete_star_replay_v1",
  "limits":claimed["limits"],"additional_structural_work_limit":CHECK_WORK_LIMIT,
  "independent_counts":{"physical_paths":c.paths,"catalog_entries_examined":c.catalog_entries_examined,"fragment_placements":c.placements,"assignment_states_and_path_steps":c.states,"proof_refs":c.leaf_refs,"structural_work_units":c.work,"independently_pruned_placements":c.pruned_placements,"independently_pruned_values":c.pruned_values,"trace_events":c.trace_events,"trace_proof_refs":c.trace_refs},
  "source_quotient_receipt_verified":true,"complete_source_lattice":c.complete_source,
  "complete_component_path_inventory_verified":paths.is_some(),"component_path_count":paths.map(|x|x.len()),"component_path_inventory_sha256":paths.map(|x|canonical_sha(&x)).transpose()?,
  "propagation_trace_soundness_verified":verified.is_some(),"producer_trace_exhaustion_independently_claimed":false,"complete_independent_enumeration":verified.is_some(),"candidate_set_sha256":verified.map(canonical_sha).transpose()?,"verified_candidate_count":verified.map(|x|x.len()),
  "candidate_soundness_and_completeness_verified":verified.is_some(),"uniqueness_verified_within_bounded_catalogue":unique,
  "syntax_candidate_requires_attestation":unique,"semantic_equivalence_claimed":false,"sense_resolved":false,"human_parse_attested":false,"scope_verified":false,"world_commitment":false,"human_semantics_acquired":false});
 v["verification_sha256"]=json!(canonical_sha(&v)?);Ok(v)
}
pub(super) fn verify_finite(catalog:&FragmentCatalog,source:&A9rLattice,lattice:&A9sLattice,text:&str,wrapper:&super::a9t_wrapper::WrapperCatalog,stars:&super::a9t_star::StarCatalog,claimed:&super::a9u_compose::ComposeResult)->Result<Value,String>{
 let pinned=catalog.catalog_sha256==super::a9r_catalog::CATALOG_SHA&&catalog.aggregate_sha256==super::a9r_catalog::AGGREGATE_SHA&&catalog.receipt_sha256==super::a9r_catalog::RECEIPT_SHA;
 if !cfg!(test)&&(!pinned||stars.catalog_sha256!=super::a9t_star::CATALOG_SHA){return Err("independent A9u checker requires pinned production plain/context catalogue".into())}
 let claim=serde_json::to_value(claimed).map_err(|e|e.to_string())?;
 let limits:Limits=serde_json::from_value(claim["limits"].clone()).map_err(|e|e.to_string())?;
 if claim["schema"]!="idea-a9u-compose-v1"||claim["catalog_sha256"]!=catalog.catalog_sha256||claim["lattice_receipt_id"]!=lattice.receipt_id||claim["source_lattice_receipt_id"]!=source.receipt_id||claim["source_sha256"]!=raw_sha(text)||!limits.valid()||
   claim["wrapper_catalog_sha256"]!=serialized_sha(wrapper)?||claim["star_catalog_sha256"]!=serialized_sha(stars)?{return Err("A9u stale current source/catalogue/lattice/limit binding".into())}
 let (_,partition)=independent_quotient(source,lattice,text,pinned)?;
 let complete_source=source.status=="lexical_lattice_candidates";
 let mut c=Counts{partition,complete_source,..Counts::default()};
 if !b(&claim,"complete_search")?{
  if !arr(&claim,"candidates")?.is_empty()||!arr(&claim,"path_inventory")?.is_empty()||!arr(&claim,"path_problems")?.is_empty()||!arr(&claim,"propagation_proofs")?.is_empty()||
   (complete_source&&claim["status"]!="abstain_resource_limit")||(!complete_source&&claim["status"]!="abstain_lexical_lattice"){return Err("incomplete composer leaked partial proof or inconsistent refusal".into())}
  return unsigned_receipt("verified_composer_refusal_no_uniqueness",&claim,&c,Some("producer_did_not_claim_complete_finite_search"),None,None)
 }
 if !complete_source||!lattice.fixed_class_cap_satisfied||text.len()>MAX_INPUT_BYTES||catalog.entries.len().saturating_add(stars.entries.len())>MAX_CATALOG_ENTRIES||lattice.tokens.len()>MAX_SPANS||lattice.tokens.iter().any(|t|t.classes.len()>limits.max_classes_per_span){return Err("producer claimed complete search despite fixed limits".into())}
 if arr(&claim,"candidates")?.len()>limits.max_candidates||arr(&claim,"path_inventory")?.len()>limits.max_candidates||u(&claim,"catalog_entries_examined")?>CATALOGUE_EXAMINATION_LIMIT||u(&claim,"enumerated_instances")?>limits.max_instances||u(&claim,"search_states")?>limits.max_states||u(&claim["propagation_counts"],"proof_references_charged")?>limits.max_proof_edges||arr(&claim,"propagation_proofs")?.len()>limits.max_proof_edges||arr(&claim,"path_problems")?.len()>limits.max_candidates{return Err("producer claimed completed output above bounds".into())}
 let w=serde_json::to_value(wrapper).map_err(|e|e.to_string())?;
 let inventory=check_wrapper_catalogue(&w)?;
 let by_id=arr(&w,"variants")?.iter().map(|v|Ok((s(v,"id")?,v))).collect::<Result<BTreeMap<_,_>,String>>()?;
 let combined=combined_catalogue(catalog,stars,&by_id)?;
 let independent_paths=match independent_component_paths(text,lattice,&inventory,&limits,&mut c){
  Ok(v)=>v,Err(Stop::Resource(r))=>return unsigned_receipt("abstain_independent_resource_limit",&claim,&c,Some(r),None,None),Err(Stop::Invalid(e))=>return Err(e)
 };
 let provided_paths:Vec<PathAlternative>=serde_json::from_value(claim["path_inventory"].clone()).map_err(|e|e.to_string())?;
 if independent_paths!=provided_paths||independent_paths.len()!=u(&claim,"path_count")?{return Err("producer omitted or altered exact component alternatives, ownership or path inventory".into())}
 let problems:Vec<ProblemReceipt>=serde_json::from_value(claim["path_problems"].clone()).map_err(|e|e.to_string())?;
 let certs:Vec<Certificate>=serde_json::from_value(claim["propagation_proofs"].clone()).map_err(|e|e.to_string())?;
 let mut by_path=BTreeMap::new();for problem in &problems{if by_path.insert(problem.path_id.as_str(),problem).is_some(){return Err("duplicate producer path problem".into())}}
 let mut trace_by_path:BTreeMap<&str,Vec<&Certificate>>=BTreeMap::new();for cert in &certs{trace_by_path.entry(&cert.path_id).or_default().push(cert)}
 let mut totals=TraceCounts::default();let mut unresolved=independent_paths.is_empty();let mut missing_cover=false;let mut expected=BTreeMap::new();
 let computation=(||->Result<(),Stop>{
  for p in &independent_paths{
   if p.unresolved||p.components.is_empty(){unresolved=true;continue}
   unresolved|=repeated_wrapper_variant(p)||p.components.iter().flatten().any(|x|matches!(x.context,Context::Wrapper{..})&&!x.admitted);
   let spans=flat_spans(p)?;let n=spans.len();if n>limits.max_tokens||spans.iter().any(|s|s.readings.len()>limits.max_classes_per_span){return Err(Stop::Resource("independent_component_class_or_token_limit"))}
   let path=(0..n).collect::<Vec<_>>();c.path_id=p.path_id.clone();
   let mut placements=matching_placements(&combined,&spans,&path,&limits,&mut c)?;
   placements.sort_by(|a,b|a.leaf.cmp(&b.leaf));if placements.windows(2).any(|p|p[0].leaf==p[1].leaf){return Err("duplicate independently enumerated placement".to_owned().into())}
   let initial=domain_start(&combined,&placements,n,&mut c)?;
   let problem=by_path.remove(p.path_id.as_str()).ok_or("missing producer path problem".to_owned())?;
   let events=trace_by_path.remove(p.path_id.as_str()).unwrap_or_default();
   verify_trace(&p.path_id,&combined,&placements,&spans,problem,&events,&initial,&limits,&mut c,&mut totals)?;
   let before=expected.len();
   joint_search(&combined,&spans,&path,&placements,initial,&limits,&mut c,&mut expected)?;
   missing_cover|=expected.len()==before;
  }Ok(())
 })();
 match computation{Ok(())=>{},Err(Stop::Resource(r))=>return unsigned_receipt("abstain_independent_resource_limit",&claim,&c,Some(r),Some(&independent_paths),None),Err(Stop::Invalid(e))=>return Err(e)}
 if !by_path.is_empty()||!trace_by_path.is_empty(){return Err("producer trace/problem receipt on unknown or unresolved path".into())}
 let pc=&claim["propagation_counts"];
 if u(pc,"branches")?!=totals.branches||u(pc,"placement_removals")?!=totals.placement_removals||u(pc,"value_removals")?!=totals.value_removals||u(pc,"rejected_branches")?!=totals.rejected_branches||u(pc,"proof_events")?!=c.trace_events||u(pc,"initial_placements")?!=c.placements||u(pc,"proof_references_charged")?<c.trace_refs{return Err("producer trace counters disagree with independently replayed inventory".into())}
 let mut claimed_candidates:BTreeMap<String,Candidate>=BTreeMap::new();
 let candidates:Vec<Candidate>=serde_json::from_value(claim["candidates"].clone()).map_err(|e|e.to_string())?;
 for mut p in candidates{p.instances.sort();p.proof_instances.sort();if claimed_candidates.insert(p.candidate_id.clone(),p).is_some(){return Err("duplicate candidate identity".into())}}
 if expected!=claimed_candidates{return Err("candidate/full proof set differs from independent complete context/star enumeration".into())}
 let status=if unresolved{"abstain_unresolved_component_path"}else if expected.is_empty(){"abstain_no_complete_syntax"}else if missing_cover{"abstain_unresolved_star_path"}else if expected.len()>1{"abstain_ambiguous_syntax"}else if expected.values().any(|v|!v.reusable_cover||!v.lexical_admitted){"abstain_unadmitted_syntax"}else{"syntax_candidate_requires_independent_verification"};
 if claim["status"]!=status{return Err("producer status differs from independent complete finite determination".into())}
 unsigned_receipt("verified_exact_complete_candidate_set",&claim,&c,None,Some(&independent_paths),Some(&expected))
}

#[cfg(test)]
mod tests{
 use super::*;
 use super::super::a9r_catalog::{Edge as FragmentEdge,OrderPair,Vertex};
 use super::super::a9r_lattice::A9rToken;
 use super::super::a9s_lattice::a9s_partition;
 use super::super::a9t_wrapper::WrapperCatalog;
 use super::super::a9t_star::{StarEntry,StarCatalog,Context as SourceContext};
 use super::super::a9u_compose::{compose_finite,ComposeLimits};
 fn reseal(v:&mut Value,fields:&[&str]){let id=a9t_id_without(v,fields).unwrap();v["id"]=json!(id)}
 fn typed(form:&str,upos:&str)->Value{json!({"form":form,"lemma":form,"upos":upos,"xpos":upos,"feats":"_"})}
 fn variant(raw:&str,forms:&[&str],virtual_:bool,weak:bool)->Value{
  let mut at=0;let ranges=forms.iter().map(|x|{let a=at;at+=x.len();json!({"start":a,"end":at})}).collect::<Vec<_>>();
  let components=forms.iter().enumerate().map(|(i,f)|typed(f,if i==0{"NOUN"}else{"VERB"})).collect::<Vec<_>>();
  let witnesses=(0..2).map(|i|{
   let key=|s:&str|raw_sha(&format!("invented-{s}-{i}"));
   let mut w=json!({"id":"","group":raw_sha(if weak||i==0{"invented group A"}else{"invented group B"}),"sentence_id_sha256":key("sentence id"),"sentence_sha256":key("sentence"),"block_sha256":key("block"),"parent_row_sha256":key("parent"),"span":{"start":0,"end":raw.len()},"component_rows":(0..forms.len()).map(|j|key(&format!("row {j}"))).collect::<Vec<_>>(),"component_ids":(1..=forms.len()).collect::<Vec<_>>(),"complete_tree_sha256":key("tree")});
   reseal(&mut w,&["id"]);w
  }).collect::<Vec<_>>();
  let mut v=json!({"id":"","kind":"wrapper","surface":raw,"components":components,"alignment":if virtual_{json!({"kind":"virtual_replace_whole"})}else{json!({"kind":"exact_partition","ranges":ranges})},"witnesses":witnesses,"reusable":!weak});
  reseal(&mut v,&["id","witnesses","reusable"]);v
 }
 fn wrapper_catalog(variants:Vec<Value>)->WrapperCatalog{serde_json::from_value(json!({"schema":"idea-a9t-wrapper-catalog-v1","source_sha256":super::super::a9t_wrapper::SOURCE_SHA,"license_sha256":super::super::a9t_wrapper::LICENSE_SHA,"prereg_sha256":super::super::a9t_wrapper::PREREG_SHA,"variants":variants})).unwrap()}
 #[test]
 fn authored_exact_unicode_ownership_and_distinct_group_witness_controls(){
  let v=variant("µβ",&["µ","β"],false,false);
  verify_wrapper_variant(&v).unwrap();
  for ranges in [json!([{"start":0,"end":1},{"start":1,"end":4}]),json!([{"start":0,"end":2},{"start":1,"end":4}]),json!([{"start":0,"end":2}]),json!([{"start":2,"end":4},{"start":0,"end":2}])]{let mut b=v.clone();b["alignment"]["ranges"]=ranges;reseal(&mut b,&["id","witnesses","reusable"]);assert!(verify_wrapper_variant(&b).is_err());}
  let mut b=v.clone();b["witnesses"][1]=b["witnesses"][0].clone();assert!(verify_wrapper_variant(&b).is_err());
  let mut b=variant("µβ",&["µ","β"],false,true);b["reusable"]=json!(true);assert!(verify_wrapper_variant(&b).is_err());
  let mut b=v.clone();b["witnesses"][0]["component_ids"]=json!([2,1]);reseal(&mut b["witnesses"][0],&["id"]);assert!(verify_wrapper_variant(&b).is_err());
 }
 #[test]
 fn authored_virtual_whole_parent_never_fabricates_component_offsets(){
  let v=variant("zx",&["z","xy"],true,false);verify_wrapper_variant(&v).unwrap();
  let c=wrapper_class(0,&v,1,&v["components"][1]).unwrap();assert_eq!(c.form,"xy");assert!(!c.admitted);assert!(c.admitted_member_ids.is_empty());assert!(matches!(c.context,Context::Wrapper{virtual_component:true,..}));
  let mut b=v.clone();b["alignment"]["kind"]=json!("exact_partition");b["alignment"]["ranges"]=json!([{"start":0,"end":1},{"start":1,"end":2}]);reseal(&mut b,&["id","witnesses","reusable"]);assert!(verify_wrapper_variant(&b).is_err());
  let mut b=v.clone();b["alignment"]["phantom_offsets"]=json!([1,3]);reseal(&mut b,&["id","witnesses","reusable"]);assert!(verify_wrapper_variant(&b).is_err());
 }
 fn fixture(variants:Vec<Value>)->(WrapperCatalog,FragmentCatalog,StarCatalog,A9sLattice){
  let wrapper=wrapper_catalog(variants);let v=&wrapper.variants[0];
  let raw=v.surface.as_str();
  let mut source=A9rLattice{schema:"idea-a9r-raw-lexical-lattice-v1".into(),status:"lexical_lattice_candidates".into(),text_sha256:raw_sha(raw),source_artifact_sha256:Some(raw_sha("invented source artifact")),tokens:vec![A9rToken{start:0,end:raw.len(),text:raw.into(),kind:"word".into(),orthographic:true,readings:vec![],wrappers:vec![],morphology:Value::Null}],diagnostics:vec![],receipt_id:String::new(),classic_weights:false,human_semantics_acquired:false,world_commitment:false};
  let mut j=serde_json::to_value(&source).unwrap();j.as_object_mut().unwrap().remove("receipt_id");source.receipt_id=format!("a9r-lattice-{}",canonical_sha(&j).unwrap());
  let replay=json!({"status":"verified_exact_lexical_lattice_receipt","receipt_id":source.receipt_id,"text_sha256":source.text_sha256,"source_artifact_sha256":source.source_artifact_sha256,"exact_source_replay_verified":true,"complete_lattice":true,"world_commitment":false,"human_semantics_acquired":false});
  let lattice=a9s_partition(raw,source,replay).unwrap();
  let plain=FragmentCatalog{catalog_sha256:raw_sha("invented plain"),aggregate_sha256:raw_sha("invented aggregate"),receipt_sha256:raw_sha("invented receipt"),entries:BTreeMap::new()};
  let shape=|i:usize|Shape{upos:v.components[i].upos.clone(),xpos:v.components[i].xpos.clone(),feats:BTreeMap::new()};
  let body=FragmentBody{kind:"edge".into(),vertices:vec![
   Vertex{vertex:0,shape:shape(0),lexical:Lexical::Literal{lemma_sha256:raw_sha(&v.components[0].lemma)},protected:false,incoming:Incoming::Consumed{head_vertex:1,relation:"invented_dep".into()},outbound_open:vec![],outbound_state:"closed_complete_basic_star".into()},
   Vertex{vertex:1,shape:shape(1),lexical:Lexical::Literal{lemma_sha256:raw_sha(&v.components[1].lemma)},protected:true,incoming:Incoming::Root{relation:"root".into()},outbound_open:vec![],outbound_state:"closed_complete_basic_star".into()}],
   edges:vec![FragmentEdge{child:0,head:1,relation:"invented_dep".into()}],order_pairs:vec![OrderPair{before:0,after:1,adjacent:true}],abstraction:"literal".into(),scope:"unresolved".into(),semantic_claim:false,complete_basic_stars_only:true};
  let e=StarEntry{body,contexts:(0..2).map(|ordinal|SourceContext::Wrapper{variant_id:v.id.clone(),ordinal,arity:2,virtual_component:matches!(v.alignment,super::super::a9t_wrapper::Alignment::VirtualReplaceWhole)}).collect(),incoming_contexts:vec![None,None],outbound_contexts:vec![vec![],vec![]],support:Support{document_count:2,witness_count:2,slots:BTreeMap::new(),reusable:true},witness_sha256:vec![raw_sha("authored star witness 1"),raw_sha("authored star witness 2")]};
  let id=canonical_sha(&json!({"body":e.body,"contexts":e.contexts,"incoming_contexts":e.incoming_contexts,"outbound_contexts":e.outbound_contexts})).unwrap();
  let stars=StarCatalog{catalog_sha256:raw_sha("invented star catalogue"),entries:BTreeMap::from([(id,e)])};(wrapper,plain,stars,lattice)
 }
 #[test]
 fn authored_exact_context_tree_and_proof_omission_controls(){
  let (w,cat,stars,q)=fixture(vec![variant("µβ",&["µ","β"],false,false)]);
  let c=compose_finite(&cat,&q,"µβ",&w,&stars,&ComposeLimits::default()).unwrap();
  assert_eq!(c.candidates.len(),1);assert_eq!(c.status,"syntax_candidate_requires_independent_verification");
  let v=verify_finite(&cat,&q.source_lattice,&q,"µβ",&w,&stars,&c).unwrap();assert_eq!(v["uniqueness_verified_within_bounded_catalogue"],true);
  let mut omitted=c.clone();omitted.candidates.clear();assert!(verify_finite(&cat,&q.source_lattice,&q,"µβ",&w,&stars,&omitted).is_err());
  let mut wrong=c.clone();wrong.candidates[0].tree.edges[0].relation="wrong".into();assert!(verify_finite(&cat,&q.source_lattice,&q,"µβ",&w,&stars,&wrong).is_err());
  let mut wrong=c.clone();wrong.path_inventory[0].choices[0].ownership[0].raw_end=Some(1);assert!(verify_finite(&cat,&q.source_lattice,&q,"µβ",&w,&stars,&wrong).is_err());
  let mut wrong=c.clone();wrong.candidates[0].proof_instances.clear();assert!(verify_finite(&cat,&q.source_lattice,&q,"µβ",&w,&stars,&wrong).is_err());
 }
 #[test]
 fn authored_weak_virtual_competitor_and_resource_refusal(){
  let (w,cat,stars,q)=fixture(vec![variant("zx",&["z","x"],false,false),variant("zx",&["z","xy"],true,true)]);
  let c=compose_finite(&cat,&q,"zx",&w,&stars,&ComposeLimits::default()).unwrap();
  assert_eq!(c.path_inventory.len(),2);assert_eq!(c.status,"abstain_unresolved_component_path");
  let v=verify_finite(&cat,&q.source_lattice,&q,"zx",&w,&stars,&c).unwrap();assert_eq!(v["uniqueness_verified_within_bounded_catalogue"],false);
  let mut bad=c.clone();bad.path_inventory.retain(|p|p.choices[0].alignment!="virtual_replace_whole");bad.path_count=1;assert!(verify_finite(&cat,&q.source_lattice,&q,"zx",&w,&stars,&bad).is_err());
  let mut lim=ComposeLimits::default();lim.max_states=1;let c=compose_finite(&cat,&q,"zx",&w,&stars,&lim).unwrap();
  let v=verify_finite(&cat,&q.source_lattice,&q,"zx",&w,&stars,&c).unwrap();assert_eq!(v["uniqueness_verified_within_bounded_catalogue"],false);assert!(!c.complete_search);
 }
 // This helper wraps the actual two independently executed mechanics under the
 // same exact application seal, without registering invented source evidence.
 fn reader_bridge_parent(raw:&str,w:&WrapperCatalog,cat:&FragmentCatalog,stars:&StarCatalog,q:&A9sLattice,lim:&ComposeLimits)->Value{
  let c=compose_finite(cat,q,raw,w,stars,lim).unwrap();
  let v=verify_finite(cat,&q.source_lattice,q,raw,w,stars,&c).unwrap();
  let unique=v["uniqueness_verified_within_bounded_catalogue"]==true;
  let mut app=json!({"schema":"idea-a9u-app-syntax-receipt-v1","status":if unique{"syntax_candidate_requires_attestation"}else{c.status.as_str()},"source_sha256":raw_sha(raw),"syntax_candidate_admitted":unique,"human_parse_attested":false,"human_semantics_acquired":false,"scope_verified":false,"world_commitment":false,"measurement_written":false,"classic_weights":false,"lexical_semantic_equivalence_claimed":false,"parser":c,"independent_verification":v});
  app["receipt_sha256"]=json!(super::super::sha(&app).unwrap());app
 }
 #[test]
 fn reader_bridge_preserves_exact_unicode_components_and_dependencies(){
  use super::super::a9u_reader_bridge::project_verified;
  let (w,cat,stars,q)=fixture(vec![variant("µβ",&["µ","β"],false,false)]);
  let parent=reader_bridge_parent("µβ",&w,&cat,&stars,&q,&ComposeLimits::default());
  let got=project_verified("µβ",&parent).unwrap();
  assert_eq!(got["status"],"conditional_unique_bounded_syntax");
  assert_eq!(got["candidate_count"],1);assert_eq!(got["known_catalogue_candidate_set_verified"],true);
  assert_eq!(got["human_parse_attested"],false);assert_eq!(got["semantic_roles_assigned"],false);assert_eq!(got["world_commitment"],false);
  let a=&got["alternatives"][0];assert_eq!(a["root_component_index"],1);assert_eq!(a["components"][0]["source_surface"],"µ");
  assert_eq!(a["components"][0]["source_start_byte"],0);assert_eq!(a["components"][0]["source_end_byte"],2);
  assert_eq!(a["components"][1]["source_start_byte"],2);assert_eq!(a["components"][1]["source_end_byte"],4);
  assert_eq!(a["components"][0]["parent_source_surface"],"µβ");assert_eq!(a["root_children"][0]["dependency_relation"],"invented_dep");
  assert_eq!(a["root_children"][0]["subtree_components"],json!([0]));assert_eq!(a["root_children"][0]["exact_contiguous_source_span"]["surface"],"µ");
  assert_eq!(a["root_children"][0]["semantic_role"],Value::Null);
  assert_eq!(a["all_compatible_fragment_instances"],parent["parser"]["candidates"][0]["instances"]);
  assert_eq!(a["components"][0]["class_evidence"],parent["parser"]["candidates"][0]["class_evidence"][0]);
  assert_eq!(got,project_verified("µβ",&parent).unwrap());
  assert!(project_verified("µα",&parent).is_err());
  let mut bad=parent.clone();bad["parser"]["candidates"][0]["tree"]["edges"][0]["relation"]=json!("tampered");
  bad.as_object_mut().unwrap().remove("receipt_sha256");bad["receipt_sha256"]=json!(super::super::sha(&bad).unwrap());
  assert!(project_verified("µβ",&bad).is_err());
 }
 #[test]
 fn reader_bridge_keeps_two_independently_verified_alternative_trees(){
  use super::super::a9u_reader_bridge::project_verified;
  let (w,cat,mut stars,q)=fixture(vec![variant("µβ",&["µ","β"],false,false)]);
  let mut second=stars.entries.values().next().unwrap().clone();
  second.body.edges[0].relation="invented_other_dep".into();
  if let Incoming::Consumed{relation,..}=&mut second.body.vertices[0].incoming{*relation="invented_other_dep".into();}
  let id=canonical_sha(&json!({"body":second.body,"contexts":second.contexts,"incoming_contexts":second.incoming_contexts,"outbound_contexts":second.outbound_contexts})).unwrap();
  stars.entries.insert(id,second);
  let parent=reader_bridge_parent("µβ",&w,&cat,&stars,&q,&ComposeLimits::default());
  let got=project_verified("µβ",&parent).unwrap();
  assert_eq!(got["status"],"conditional_alternative_bounded_syntax");
  assert_eq!(got["unique_syntax_within_catalogue"],false);assert_eq!(got["usable_for_conditional_syntax_hypothesis"],true);
  assert_eq!(got["candidate_count"],2);assert_eq!(got["physical_path_inventory"][0]["known_candidate_count"],2);
  let labels=got["alternatives"].as_array().unwrap().iter().map(|a|a["root_children"][0]["dependency_relation"].as_str().unwrap()).collect::<BTreeSet<_>>();
  assert_eq!(labels,BTreeSet::from(["invented_dep","invented_other_dep"]));
  assert!(got["alternatives"].as_array().unwrap().iter().all(|a|a["conditional_not_answer"]==true&&a["semantic_roles_assigned"]==false));
 }
 #[test]
 fn reader_bridge_keeps_weak_virtual_competitor_and_withholds_partial_search(){
  use super::super::a9u_reader_bridge::project_verified;
  let (w,cat,stars,q)=fixture(vec![variant("zx",&["z","x"],false,false),variant("zx",&["z","xy"],true,true)]);
  let parent=reader_bridge_parent("zx",&w,&cat,&stars,&q,&ComposeLimits::default());
  let got=project_verified("zx",&parent).unwrap();
  assert_eq!(got["status"],"syntax_diagnostic_only_unresolved_or_weak_inventory");
  assert_eq!(got["known_catalogue_candidate_set_verified"],true);assert_eq!(got["usable_for_conditional_syntax_hypothesis"],false);assert_eq!(got["unique_syntax_within_catalogue"],false);
  assert_eq!(got["physical_path_inventory"].as_array().unwrap().len(),2);
  let virtual_path=got["physical_path_inventory"].as_array().unwrap().iter().find(|p|p["parent_choices"][0]["alignment"]=="virtual_replace_whole").unwrap();
  assert_eq!(virtual_path["parent_choices"][0]["ownership"][0]["raw_start"],Value::Null);
  assert_eq!(virtual_path["parent_choices"][0]["ownership"][0]["virtual_component"],true);
  let mut lim=ComposeLimits::default();lim.max_states=1;
  let parent=reader_bridge_parent("zx",&w,&cat,&stars,&q,&lim);let got=project_verified("zx",&parent).unwrap();
  assert_eq!(got["status"],"abstain_incomplete_independent_inventory");assert_eq!(got["candidate_count"],Value::Null);
  assert_eq!(got["alternatives"],json!([]));assert_eq!(got["physical_path_inventory"],json!([]));
 }
 #[test]
 fn reader_bridge_keeps_complete_empty_inventory_as_unknown_not_false(){
  use super::super::a9u_reader_bridge::project_verified;
  let (w,cat,mut stars,q)=fixture(vec![variant("µβ",&["µ","β"],false,false)]);
  stars.entries.clear();
  let parent=reader_bridge_parent("µβ",&w,&cat,&stars,&q,&ComposeLimits::default());
  let got=project_verified("µβ",&parent).unwrap();
  assert_eq!(got["status"],"abstain_no_known_syntax_tree");assert_eq!(got["candidate_count"],0);
  assert_eq!(got["known_catalogue_candidate_set_verified"],true);
  assert_eq!(got["physical_path_inventory"].as_array().unwrap().len(),1);assert_eq!(got["physical_path_inventory"][0]["known_candidate_count"],0);
  assert_eq!(got["complete_answer_verified"],false);assert_eq!(got["world_commitment"],false);
 }
 #[test]
 fn authored_open_port_is_not_internal_edge_or_optional_child(){
  use super::super::a9r_catalog::OpenPort;
  let (w,cat,mut stars,q)=fixture(vec![variant("µβ",&["µ","β"],false,false)]);
  let (_,mut e)=stars.entries.pop_first().unwrap();
  let child_shape=e.body.vertices[0].shape.clone();e.body.vertices[1].outbound_open.push(OpenPort{state:"open".into(),relation:"invented_dep".into(),endpoint_shape:child_shape,child_before_head:true,adjacent:true});
  e.body.vertices[1].outbound_state="open".into();e.outbound_contexts[1].push(SourceContext::Plain);
  let id=canonical_sha(&json!({"body":e.body,"contexts":e.contexts,"incoming_contexts":e.incoming_contexts,"outbound_contexts":e.outbound_contexts})).unwrap();
  stars.entries.insert(id,e);
  let c=compose_finite(&cat,&q,"µβ",&w,&stars,&ComposeLimits::default()).unwrap();assert!(c.candidates.is_empty());
  let checked=verify_finite(&cat,&q.source_lattice,&q,"µβ",&w,&stars,&c).unwrap();
  assert_eq!(checked["complete_independent_enumeration"],true);assert_eq!(checked["verified_candidate_count"],0);assert_eq!(checked["uniqueness_verified_within_bounded_catalogue"],false);
 }

 #[test]
 fn authored_repeated_wrapper_occurrence_is_diagnostic_not_unique(){
  let (w,cat,stars,q)=fixture(vec![variant("µβ",&["µ","β"],false,false)]);
  let c=compose_finite(&cat,&q,"µβ",&w,&stars,&ComposeLimits::default()).unwrap();
  let original:PathAlternative=serde_json::from_value(serde_json::to_value(&c.path_inventory[0]).unwrap()).unwrap();
  assert!(!repeated_wrapper_variant(&original));
  let mut two=original.clone();let mut second=two.choices[0].clone();second.start=5;second.end=9;second.span_index=1;
  for owner in &mut second.ownership{owner.raw_start=owner.raw_start.map(|x|x+5);owner.raw_end=owner.raw_end.map(|x|x+5);}
  two.choices.push(second);assert!(repeated_wrapper_variant(&two));
  two.choices[1].variant_id=Some(raw_sha("invented other variant"));assert!(!repeated_wrapper_variant(&two));
 }

 #[test]
 fn authored_mandatory_matching_equals_bruteforce_for_all_three_by_three_graphs(){
  fn brute(edges:&[Vec<usize>],mandatory:&BTreeSet<usize>,p:usize,chosen:&mut BTreeSet<usize>)->bool{
   if p==edges.len(){return mandatory.is_subset(chosen)}
   for child in &edges[p]{if chosen.insert(*child){let yes=brute(edges,mandatory,p+1,chosen);chosen.remove(child);if yes{return true}}}false
  }
  let mut total=0;
  // Every finite 3×3 port adjacency matrix and mandatory subset; port
  // multiplicity matters even if two rows of the matrix are identical.
  for mask in 0u16..512{let edges=(0..3).map(|p|(0..3).filter(|c|mask&(1<<(p*3+c))!=0).collect::<Vec<_>>()).collect::<Vec<_>>();
   for required in 0u8..8{let mandatory=(0..3).filter(|j|required&(1<<j)!=0).collect::<BTreeSet<_>>();
    let expected=brute(&edges,&mandatory,0,&mut BTreeSet::new());
    assert_eq!(exact_bipartite_feasible(&edges,&mandatory,3,&mut Counts::default()).unwrap(),expected);total+=1;
   }
  }
  assert_eq!(total,4096);
  assert!(!exact_bipartite_feasible(&[vec![1],vec![1]],&BTreeSet::new(),3,&mut Counts::default()).unwrap());
  assert!(!exact_bipartite_feasible(&[vec![1]],&BTreeSet::from([2usize]),3,&mut Counts::default()).unwrap());
  assert!(exact_bipartite_feasible(&[vec![0,1],vec![0,2]],&BTreeSet::from([0usize,2]),3,&mut Counts::default()).unwrap());
  assert!(exact_bipartite_feasible(&[],&BTreeSet::new(),3,&mut Counts::default()).unwrap());
  assert!(!exact_bipartite_feasible(&[],&BTreeSet::from([1usize]),3,&mut Counts::default()).unwrap());
 }
 #[test]
 fn authored_new_checker_exact_set_matches_unpruned_parent_assignment(){
  let (w,cat,stars,q)=fixture(vec![variant("µβ",&["µ","β"],false,false)]);
  let wc=serde_json::to_value(&w).unwrap();let inventory=check_wrapper_catalogue(&wc).unwrap();
  let by_id=arr(&wc,"variants").unwrap().iter().map(|v|(s(v,"id").unwrap(),v)).collect::<BTreeMap<_,_>>();
  let combined=combined_catalogue(&cat,&stars,&by_id).unwrap();
  let limits=Limits{max_tokens:16,max_classes_per_span:8,max_instances:4096,max_states:65536,max_candidates:128,max_proof_edges:4096};
  let paths=independent_component_paths("µβ",&q,&inventory,&limits,&mut Counts::default()).unwrap();assert_eq!(paths.len(),1);
  let p=&paths[0];let spans=flat_spans(p).unwrap();let n=spans.len();let path=(0..n).collect::<Vec<_>>();
  let mut c=Counts{path_id:p.path_id.clone(),..Counts::default()};
  let places=matching_placements(&combined,&spans,&path,&limits,&mut c).unwrap();
  let domains=parent_domains(&combined,&places,n);let mut unpruned=BTreeMap::new();
  parent_search(&combined,&spans,&path,&places,&domains,&limits,&mut c,&mut vec![None;n],&mut vec![None;n],0,&mut unpruned).unwrap();
  let mut c=Counts{path_id:p.path_id.clone(),..Counts::default()};let initial=domain_start(&combined,&places,n,&mut c).unwrap();let mut pruned=BTreeMap::new();
  joint_search(&combined,&spans,&path,&places,initial,&limits,&mut c,&mut pruned).unwrap();
  assert_eq!(pruned,unpruned);assert_eq!(pruned.len(),1);
 }
 #[test]
 fn authored_prune_trace_tamper_mandatory_impossibility(){
  use super::super::a9r_catalog::OpenPort;
  let (w,cat,mut stars,q)=fixture(vec![variant("µβ",&["µ","β"],false,false)]);
  let (_,mut e)=stars.entries.pop_first().unwrap();let shape=e.body.vertices[0].shape.clone();
  e.body.vertices[1].outbound_open.push(OpenPort{state:"open".into(),relation:"invented_dep".into(),endpoint_shape:shape,child_before_head:true,adjacent:true});
  e.body.vertices[1].outbound_state="open".into();e.outbound_contexts[1].push(SourceContext::Plain);
  let id=canonical_sha(&json!({"body":e.body,"contexts":e.contexts,"incoming_contexts":e.incoming_contexts,"outbound_contexts":e.outbound_contexts})).unwrap();stars.entries.insert(id,e);
  let c=compose_finite(&cat,&q,"µβ",&w,&stars,&ComposeLimits::default()).unwrap();
  assert!(c.complete_search&&c.candidates.is_empty());assert!(!c.propagation_proofs.is_empty());
  let checked=verify_finite(&cat,&q.source_lattice,&q,"µβ",&w,&stars,&c).unwrap();
  assert_eq!(checked["propagation_trace_soundness_verified"],true);
  let mut bad=c.clone();bad.propagation_proofs[0].before_state_id=raw_sha("invented false before");assert!(verify_finite(&cat,&q.source_lattice,&q,"µβ",&w,&stars,&bad).is_err());
  let mut bad=c.clone();bad.propagation_proofs[0].after_state_id=raw_sha("invented false after");assert!(verify_finite(&cat,&q.source_lattice,&q,"µβ",&w,&stars,&bad).is_err());
  let mut bad=c.clone();if let super::super::a9u_compose::PruneAction::RemovePlacements{items}=&mut bad.propagation_proofs[0].action{items[0].reason="explicit_commitment_absent".into();}else{panic!("expected outgoing-star impossibility certificate");}
  assert!(verify_finite(&cat,&q.source_lattice,&q,"µβ",&w,&stars,&bad).is_err());
  let mut bad=c.clone();bad.path_problems.clear();assert!(verify_finite(&cat,&q.source_lattice,&q,"µβ",&w,&stars,&bad).is_err());
 }

}
