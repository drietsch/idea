//! A9s independent finite proof checker for exact syntactic lexical classes.
//! Separate from frozen A9r: every raw lexical member remains independently
//! verified and the exact quotient partition is checked before any tree claim. The producer
//! joins fragment instances. This checker instead enumerates possible incoming
//! parent/reading assignments, then evaluates all applicable fragment leaves
//! against each *complete* tree. Neither the producer's joins nor its pruning
//! or candidate count is trusted. The Store must first load the verified
//! current catalogue and replay the current raw lexical lattice; hashes here
//! bind those inputs but do not authenticate external corpus bytes.
use super::a9r_catalog::{FragmentCatalog,FragmentBody,Incoming,Lexical,Shape};
use super::a9r_lattice::A9rLattice;
use super::a9s_lattice::A9sLattice;
use super::a9s_compose::ComposeResult;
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
struct Tree{span_indices:Vec<usize>,class_ids:Vec<String>,root:usize,edges:Vec<Edge>}
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Leaf{fragment_id:String,mapping:Vec<usize>,class_ids:Vec<String>}
#[derive(Debug,Clone,PartialEq,Eq,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct ClassEvidence{span_index:usize,class_id:String,member_ids:Vec<String>,admitted_member_ids:Vec<String>}
#[derive(Debug,Clone,PartialEq,Eq,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Candidate{candidate_id:String,tree:Tree,instances:Vec<Leaf>,proof_instances:Vec<Leaf>,class_evidence:Vec<ClassEvidence>,reusable_cover:bool,lexical_admitted:bool,protected:bool}
#[derive(Debug,Clone,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Claim{schema:String,status:String,complete_search:bool,catalog_sha256:String,lattice_receipt_id:String,source_lattice_receipt_id:String,source_sha256:String,limits:Limits,path_count:usize,catalog_entries_examined:usize,enumerated_instances:usize,search_states:usize,candidates:Vec<Candidate>,diagnostics:Vec<String>}

// The lexical receipt is validated by its registered producer in the Store.
// This independent projection checks raw byte incidence, digest and typed
// reading binding, and keeps weak readings as possible competitors.
#[derive(Clone,Debug)]
struct Reading{id:String,lemma:String,lemma_sha256:String,shape:Shape,admitted:bool,member_ids:Vec<String>,admitted_member_ids:Vec<String>}
#[derive(Clone,Debug)]
struct Span{start:usize,end:usize,orthographic:bool,reusable_wrapper:bool,weak_wrapper:bool,readings:Vec<Reading>}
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
  spans.push(Span{start,end,orthographic:b(t,"orthographic")?,reusable_wrapper,weak_wrapper,readings});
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
struct Counts{paths:usize,catalog_entries_examined:usize,placements:usize,states:usize,leaf_refs:usize,work:usize,partition:PartitionCounts,complete_source:bool}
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

fn reading_fits(lex:&Lexical,shape:&Shape,r:&Reading)->bool{
 shape==&r.shape&&match lex{Lexical::Literal{lemma_sha256}=>lemma_sha256==&r.lemma_sha256,Lexical::Slot{..}=>true}
}
#[derive(Clone,Debug)]
struct Placement{leaf:Leaf,reading_indices:Vec<usize>}
fn matching_placements(catalog:&FragmentCatalog,spans:&[Span],path:&[usize],l:&Limits,c:&mut Counts)->Result<Vec<Placement>,Stop>{
 fn walk(id:&str,body:&FragmentBody,spans:&[Span],path:&[usize],l:&Limits,c:&mut Counts,mapping:&mut Vec<usize>,reading_indices:&mut Vec<usize>,out:&mut Vec<Placement>)->Result<(),Stop>{
  let i=mapping.len();if i==body.vertices.len(){
   c.placements+=1;if c.placements>l.max_instances{return Err(Stop::Resource("independent_instance_limit"))}
   let ids=mapping.iter().zip(reading_indices.iter()).map(|(p,r)|spans[path[*p]].readings[*r].id.clone()).collect();
   out.push(Placement{leaf:Leaf{fragment_id:id.into(),mapping:mapping.clone(),class_ids:ids},reading_indices:reading_indices.clone()});return Ok(())
  }
  let v=&body.vertices[i];let first=mapping.last().map(|n|*n+1).unwrap_or(0);
  let remaining=body.vertices.len()-i;
  if remaining>path.len()||first>path.len()-remaining{return Ok(())}
  for p in first..=path.len()-remaining{
   c.work(1)?;
   if body.order_pairs.iter().filter(|o|o.after==i).any(|o|(p==mapping[o.before]+1)!=o.adjacent){continue}
   for (ri,r) in spans[path[p]].readings.iter().enumerate(){
    c.work(1)?;if !reading_fits(&v.lexical,&v.shape,r){continue}
    mapping.push(p);reading_indices.push(ri);walk(id,body,spans,path,l,c,mapping,reading_indices,out)?;reading_indices.pop();mapping.pop();
   }
  }Ok(())
 }
 let mut out=Vec::new();for (id,e) in &catalog.entries{
  c.catalog_entries_examined+=1;if c.catalog_entries_examined>CATALOGUE_EXAMINATION_LIMIT{return Err(Stop::Resource("independent_catalogue_examination_limit"))}
  c.work(1)?;if e.body.vertices.len()>path.len(){continue}
  walk(id,&e.body,spans,path,l,c,&mut vec![],&mut vec![],&mut out)?;
 }Ok(out)
}

// Independent enumeration operates on possible incoming assignments per
// source-span position, not on fragment-join states. Each legal complete tree
// necessarily has explicit body support for every head and root; therefore
// taking all such choices before exact port/cover filtering is exhaustive.
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct ParentChoice{child_reading:usize,head:Option<usize>,head_reading:Option<usize>,relation:String}
fn parent_domains(catalog:&FragmentCatalog,places:&[Placement],n:usize)->Vec<Vec<ParentChoice>>{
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
struct PortKey{relation:String,shape:Shape,child_before_head:bool,adjacent:bool}
fn key(child:usize,head:usize,relation:&str,endpoint_shape:&Shape)->PortKey{PortKey{relation:relation.into(),shape:endpoint_shape.clone(),child_before_head:child<head,adjacent:child.abs_diff(head)==1}}
fn full_compatible(place:&Placement,body:&FragmentBody,reads:&[usize],parents:&[ParentChoice],shapes:&[&Shape])->bool{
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
    if m.contains(&h)||&par.relation!=relation||shapes[h]!=endpoint_shape||(i<h)!=*child_before_head||(i.abs_diff(h)==1)!=*adjacent{return false}
   }
  }
  let mut actual_open=Vec::new();
  for (child,p) in parents.iter().enumerate().filter(|(_,p)|p.head==Some(i)){
   if let Some(local)=m.iter().position(|g|*g==child){
    if !body.edges.iter().any(|e|e.child==local&&e.head==v.vertex&&e.relation==p.relation){return false}
   }else{actual_open.push(key(child,i,&p.relation,shapes[child]));}
  }
  let mut expected_open=v.outbound_open.iter().map(|p|PortKey{relation:p.relation.clone(),shape:p.endpoint_shape.clone(),child_before_head:p.child_before_head,adjacent:p.adjacent}).collect::<Vec<_>>();
  actual_open.sort();expected_open.sort();if actual_open!=expected_open{return false}
 }true
}
#[derive(Default)]
struct Cover{vertices:BTreeSet<usize>,edges:BTreeSet<usize>,root:bool}
impl Cover{
 fn add(&mut self,p:&Placement,b:&FragmentBody){self.vertices.extend(p.leaf.mapping.iter().copied());for e in &b.edges{self.edges.insert(p.leaf.mapping[e.child]);}self.root|=b.vertices.iter().any(|v|matches!(v.incoming,Incoming::Root{..}));}
 fn complete(&self,n:usize)->bool{self.vertices.len()==n&&self.edges.len()+1==n&&self.root}
}
fn candidate(catalog:&FragmentCatalog,spans:&[Span],path:&[usize],places:&[Placement],reads:&[usize],parents:&[ParentChoice],l:&Limits,c:&mut Counts)->Result<Option<Candidate>,Stop>{
 let n=path.len();let root=parents.iter().position(|p|p.head.is_none()).ok_or_else(||Stop::Invalid("complete assignment missing root".into()))?;
 if parents.iter().filter(|p|p.head.is_none()).count()!=1{return Ok(None)}
 let shapes=reads.iter().enumerate().map(|(i,r)|&spans[path[i]].readings[*r].shape).collect::<Vec<_>>();
 let mut all_cover=Cover::default();let mut reusable=Cover::default();let mut instances=Vec::new();let mut proof_instances=Vec::new();let mut protected=false;
 for p in places{c.work(1)?;let e=&catalog.entries[&p.leaf.fragment_id];
  if !full_compatible(p,&e.body,reads,parents,&shapes){continue}
  all_cover.add(p,&e.body);instances.push(p.leaf.clone());protected|=e.body.vertices.iter().any(|v|v.protected);
  if e.support.reusable&&p.leaf.mapping.iter().all(|i|spans[path[*i]].readings[reads[*i]].admitted){reusable.add(p,&e.body);proof_instances.push(p.leaf.clone());}
 }
 if !all_cover.complete(n){return Ok(None)}
 instances.sort();proof_instances.sort();
 let class_evidence=reads.iter().enumerate().map(|(i,r)|{let r=&spans[path[i]].readings[*r];ClassEvidence{span_index:path[i],class_id:r.id.clone(),member_ids:r.member_ids.clone(),admitted_member_ids:r.admitted_member_ids.clone()}}).collect::<Vec<_>>();
 c.leaf_refs+=instances.len()+proof_instances.len()+class_evidence.iter().map(|v|v.member_ids.len()+v.admitted_member_ids.len()).sum::<usize>();if c.leaf_refs>l.max_proof_edges{return Err(Stop::Resource("independent_proof_leaf_reference_limit"))}
 let tree=Tree{span_indices:path.to_vec(),class_ids:reads.iter().enumerate().map(|(i,r)|spans[path[i]].readings[*r].id.clone()).collect(),root,edges:parents.iter().enumerate().filter_map(|(child,p)|p.head.map(|head|Edge{child,head,relation:p.relation.clone()})).collect()};
 let candidate_id=format!("a9sc-{}",serialized_sha(&tree)?);
 Ok(Some(Candidate{candidate_id,tree,instances,proof_instances,class_evidence,reusable_cover:reusable.complete(n),lexical_admitted:reads.iter().enumerate().all(|(i,r)|spans[path[i]].readings[*r].admitted),protected}))
}
fn parent_search(catalog:&FragmentCatalog,spans:&[Span],path:&[usize],places:&[Placement],domains:&[Vec<ParentChoice>],l:&Limits,c:&mut Counts,assigned:&mut Vec<Option<ParentChoice>>,reads:&mut Vec<Option<usize>>,root_count:usize,out:&mut BTreeMap<String,Candidate>)->Result<(),Stop>{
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

fn complete_status(blockers:&Blockers,candidates:&BTreeMap<String,Candidate>)->&'static str{
 if blockers.wrapper{"abstain_unsupported_wrapper"}else if blockers.weak_wrapper{"abstain_unresolved_weak_wrapper"}else if blockers.unknown{"abstain_unresolved_lexical_path"}else if candidates.is_empty(){"abstain_no_complete_syntax"}else if candidates.len()>1{"abstain_ambiguous_syntax"}else if candidates.values().any(|v|!v.reusable_cover||!v.lexical_admitted){"abstain_unadmitted_syntax"}else{"syntax_candidate_requires_independent_verification"}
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
fn independent_enumerate(catalog:&FragmentCatalog,spans:&[Span],text:&str,l:&Limits,c:&mut Counts)->Result<(Blockers,BTreeMap<String,Candidate>),Stop>{
 let mut blockers=Blockers::default();let mut out=BTreeMap::new();
 let all=paths(text,spans,l,c)?;
 if all.is_empty(){blockers.unknown=true;}
 for path in all{
  if path.iter().any(|i|spans[*i].readings.len()>l.max_classes_per_span){return Err(Stop::Resource("independent_class_limit"))}
  blockers.wrapper|=path.iter().any(|i|spans[*i].reusable_wrapper);
  blockers.weak_wrapper|=path.iter().any(|i|spans[*i].weak_wrapper);
  if path.iter().any(|i|spans[*i].readings.is_empty()){blockers.unknown=true;continue}
  let placements=matching_placements(catalog,spans,&path,l,c)?;
  let d=parent_domains(catalog,&placements,path.len());
  parent_search(catalog,spans,&path,&placements,&d,l,c,&mut vec![None;path.len()],&mut vec![None;path.len()],0,&mut out)?;
 }
 Ok((blockers,out))
}
fn normalize_candidate(mut candidate:Candidate)->Result<Candidate,String>{
 let n=candidate.tree.span_indices.len();
 if n==0||candidate.tree.class_ids.len()!=n||candidate.tree.root>=n||candidate.tree.edges.len()+1!=n||
  candidate.tree.edges.windows(2).any(|p|p[0].child>=p[1].child)||candidate.tree.edges.iter().any(|e|e.child>=n||e.head>=n||e.child==e.head||e.child==candidate.tree.root||e.relation=="root"||e.relation.is_empty()){
  return Err("claimed tree is not canonical complete parent vector".into())
 }
 let parents=candidate.tree.edges.iter().map(|e|(e.child,e.head)).collect::<BTreeMap<_,_>>();
 for i in 0..n{let mut p=i;let mut hops=0;while p!=candidate.tree.root{p=*parents.get(&p).ok_or("claimed tree disconnected from root")?;hops+=1;if hops>=n{return Err("claimed tree has a cycle".into())}}}
 if candidate.candidate_id!=format!("a9sc-{}",serialized_sha(&candidate.tree)?){return Err("claimed candidate ID differs from full typed tree".into())}
 for leaves in [&mut candidate.instances,&mut candidate.proof_instances]{
  leaves.sort();if leaves.windows(2).any(|p|p[0]==p[1]){return Err("duplicate claimed fragment proof leaf".into())}
  if leaves.iter().any(|p|p.mapping.len()!=p.class_ids.len()||p.mapping.is_empty()||p.mapping.len()>4||p.mapping.iter().any(|i|*i>=n)||p.mapping.windows(2).any(|x|x[0]>=x[1])||p.mapping.iter().zip(&p.class_ids).any(|(i,r)|candidate.tree.class_ids[*i]!=*r)){
   return Err("claimed fragment proof leaf not bound to exact tree reading/mapping".into())
  }
 }
 if candidate.proof_instances.iter().any(|p|candidate.instances.binary_search(p).is_err()){return Err("claimed reusable proof leaf absent from diagnostic leaf set".into())}
 if candidate.class_evidence.len()!=n||candidate.class_evidence.iter().enumerate().any(|(i,e)|e.span_index!=candidate.tree.span_indices[i]||e.class_id!=candidate.tree.class_ids[i]||e.member_ids.is_empty()||e.member_ids.windows(2).any(|p|p[0]>=p[1])||e.admitted_member_ids.windows(2).any(|p|p[0]>=p[1])||e.admitted_member_ids.iter().any(|id|e.member_ids.binary_search(id).is_err())){return Err("candidate class membership proof not bound to complete exact tree".into())}
 Ok(candidate)
}
fn receipt(status:&str,claim:&Claim,c:&Counts,reason:Option<&str>,verified:Option<&BTreeMap<String,Candidate>>)->Result<Value,String>{
 let unique=verified.is_some()&&claim.status=="syntax_candidate_requires_independent_verification";
 let mut v=json!({"schema":"idea-a9s-independent-verification-v1","status":status,"reason":reason,
  "catalog_sha256":claim.catalog_sha256,"lattice_receipt_id":claim.lattice_receipt_id,"source_sha256":claim.source_sha256,"source_lattice_receipt_id":claim.source_lattice_receipt_id,
  "parser_result_sha256":canonical_sha(claim)?,"checker_algorithm":"independent_exact_class_partition_incoming_parent_assignment_and_complete_star_replay_v1",
  "limits":claim.limits,"additional_structural_work_limit":CHECK_WORK_LIMIT,"catalogue_examination_limit":CATALOGUE_EXAMINATION_LIMIT,
  "independent_counts":{"raw_paths":c.paths,"catalog_entries_examined":c.catalog_entries_examined,"fragment_placements":c.placements,"assignment_states_and_path_steps":c.states,"proof_leaf_references":c.leaf_refs,"structural_work_units":c.work},
  "source_quotient_receipt_verified":true,"complete_source_lattice":c.complete_source,"independent_source_member_count":c.partition.members,"independent_syntax_class_count":c.partition.classes,"independent_admitted_member_count":c.partition.admitted_members,"independent_admitted_class_count":c.partition.admitted_classes,"independent_reusable_wrapper_count":c.partition.reusable_wrappers,"independent_weak_wrapper_count":c.partition.weak_wrappers,
  "complete_independent_enumeration":verified.is_some(),"candidate_set_sha256":verified.map(canonical_sha).transpose()?,"verified_candidate_count":verified.map(|x|x.len()),
  "candidate_soundness_and_completeness_verified":verified.is_some(),"uniqueness_verified_within_bounded_catalogue":unique,
  "syntax_candidate_requires_attestation":unique,"semantic_equivalence_claimed":false,"sense_resolved":false,"human_parse_attested":false,"scope_verified":false,"world_commitment":false,"human_semantics_acquired":false});
 v["verification_sha256"]=json!(canonical_sha(&v)?);Ok(v)
}

/// The producer and checker share only the input data/schema, never search
/// code or a producer-generated index. `Store` must supply the actual current
/// registered catalogue and exact live-replayed lexical receipt, not caller
/// authored source attestations. On a bounded resource refusal we *do not*
/// certify candidate soundness, completeness or uniqueness. An invalid claim
/// on a completed independent enumeration is an error, not a smaller parse.
pub(super) fn verify_finite(catalog:&FragmentCatalog,source:&A9rLattice,lattice:&A9sLattice,text:&str,claimed:&ComposeResult)->Result<Value,String>{
 let pinned=catalog.catalog_sha256==super::a9r_catalog::CATALOG_SHA&&catalog.aggregate_sha256==super::a9r_catalog::AGGREGATE_SHA&&catalog.receipt_sha256==super::a9r_catalog::RECEIPT_SHA;
 // A synthetic catalogue is permitted only in compiled native tests. The
 // real Store has no caller-provided catalogue/reading injection route.
 if (!cfg!(test)||catalog.catalog_sha256==super::a9r_catalog::CATALOG_SHA)&&!pinned{return Err("independent checker requires exact pinned production catalogue/aggregate/receipt".into())}
 let claim:Claim=serde_json::from_value(serde_json::to_value(claimed).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 if claim.schema!="idea-a9s-compose-v1"||claim.catalog_sha256!=catalog.catalog_sha256||claim.lattice_receipt_id!=lattice.receipt_id||claim.source_lattice_receipt_id!=source.receipt_id||claim.source_sha256!=raw_sha(text)||!claim.limits.valid(){return Err("A9s claimed result has stale source/catalogue/lattice/limit binding".into())}
 // The exact member partition is checked *before* accepting even a parser
 // refusal. Over-cap complete lexical receipts retain every member/class.
 let (spans,partition)=independent_quotient(source,lattice,text,pinned)?;
 let complete_source=source.status=="lexical_lattice_candidates";
 let mut counts=Counts{partition,complete_source,..Counts::default()};
 let above_class_limit=spans.iter().any(|t|t.readings.len()>claim.limits.max_classes_per_span);
 if !claim.complete_search{
  if !claim.candidates.is_empty()||!matches!(claim.status.as_str(),"abstain_lexical_lattice"|"abstain_resource_limit")||(!complete_source&&claim.status!="abstain_lexical_lattice")||(complete_source&&claim.status!="abstain_resource_limit"){
   return Err("incomplete parser search claimed a complete candidate or inconsistent source refusal".into())
  }
  return receipt("verified_parser_refusal_no_uniqueness",&claim,&counts,Some("parser_did_not_claim_complete_finite_search"),None)
 }
 if !complete_source||above_class_limit||text.len()>MAX_INPUT_BYTES||catalog.entries.len()>MAX_CATALOG_ENTRIES||spans.len()>MAX_SPANS{return Err("parser claimed completion without a complete bounded lexical class lattice".into())}
 if claim.candidates.len()>claim.limits.max_candidates||claim.catalog_entries_examined>CATALOGUE_EXAMINATION_LIMIT||claim.enumerated_instances>claim.limits.max_instances||claim.search_states>claim.limits.max_states||claim.candidates.iter().map(|p|p.instances.len()+p.proof_instances.len()+p.class_evidence.iter().map(|v|v.member_ids.len()+v.admitted_member_ids.len()).sum::<usize>()).sum::<usize>()>claim.limits.max_proof_edges{return Err("parser claimed completed output above declared limits".into())}
 // First check all untrusted claimed trees and proof references, even if the
 // independent exhaustive enumeration later reaches a resource bound.
 let mut given=BTreeMap::new();for candidate in claim.candidates.clone(){
  let p=normalize_candidate(candidate)?;
  if p.tree.span_indices.len()>claim.limits.max_tokens{return Err("claimed tree exceeds raw span limit".into())}
  if p.instances.iter().any(|leaf|!catalog.entries.contains_key(&leaf.fragment_id))||p.proof_instances.iter().any(|leaf|!catalog.entries.get(&leaf.fragment_id).is_some_and(|e|e.support.reusable)){
   return Err("claimed leaf refers to missing/nonreusable source fragment".into())
  }
  if given.insert(p.candidate_id.clone(),p).is_some(){return Err("duplicate claimed full candidate".into())}
 }
 verify_catalogue(catalog)?;
 for p in given.values(){
  let mut cursor=0;
  for (j,(&i,r)) in p.tree.span_indices.iter().zip(&p.tree.class_ids).enumerate(){let span=spans.get(i).ok_or("claimed span index does not exist")?;
   let class=span.readings.iter().find(|v|&v.id==r).ok_or("claimed syntactic class does not exist in independently rebuilt partition")?;
   if skip_space(text,cursor)!=Some(span.start)||p.class_evidence[j].member_ids!=class.member_ids||p.class_evidence[j].admitted_member_ids!=class.admitted_member_ids{return Err("claimed tree lexical path or complete class membership evidence differs from exact source".into())}cursor=span.end;
  }
  if skip_space(text,cursor)!=Some(text.len()){return Err("claimed tree omits source suffix".into())}
 }
 let exact=match independent_enumerate(catalog,&spans,text,&claim.limits,&mut counts){
  Ok(x)=>x,Err(Stop::Resource(reason))=>return receipt("verification_resource_abstention",&claim,&counts,Some(reason),None),Err(Stop::Invalid(e))=>return Err(e),
 };
 let (blockers,expected)=exact;
 if claim.path_count!=counts.paths||claim.catalog_entries_examined!=counts.catalog_entries_examined||claim.enumerated_instances!=counts.placements{return Err("claimed completed raw path/placement count differs from independent enumeration".into())}
 if given!=expected{return Err("claimed full typed candidates or compatible/reusable proof leaf sets differ from independent exhaustive enumeration".into())}
 if claim.status!=complete_status(&blockers,&expected){return Err("claimed composition outcome differs from independent exact blockers/candidate set".into())}
 receipt("verified_complete_candidate_set",&claim,&counts,None,Some(&expected))
}

#[cfg(test)]
mod tests{
 use super::*;
 use super::super::a9r_catalog::{CatalogEntry,Edge as FragmentEdge,OpenPort,OrderPair,Support,Vertex};
 use super::super::a9r_lattice::{A9rReading,A9rToken};
 use super::super::a9s_lattice::a9s_partition;
 use super::super::a9s_compose::{compose_finite,ComposeLimits};
 const TEXT:&str="Quiet leaves sway";
 fn seal_reading(mut reading:A9rReading)->A9rReading{let mut v=serde_json::to_value(&reading).unwrap();v.as_object_mut().unwrap().remove("id");reading.id=format!("a9r-read-{}",canonical_sha(&v).unwrap());reading}
 fn seal_source(mut lattice:A9rLattice)->A9rLattice{let mut v=serde_json::to_value(&lattice).unwrap();v.as_object_mut().unwrap().remove("receipt_id");lattice.receipt_id=format!("a9r-lattice-{}",canonical_sha(&v).unwrap());lattice}
 fn seal_quotient(mut lattice:A9sLattice)->A9sLattice{let mut v=serde_json::to_value(&lattice).unwrap();v.as_object_mut().unwrap().remove("receipt_id");lattice.receipt_id=format!("a9s-lattice-{}",canonical_sha(&v).unwrap());lattice}
 fn partition(text:&str,s:&A9rLattice)->A9sLattice{let replay=json!({"status":"verified_exact_lexical_lattice_receipt","receipt_id":s.receipt_id,"text_sha256":s.text_sha256,"source_artifact_sha256":s.source_artifact_sha256,"exact_source_replay_verified":true,"complete_lattice":s.status=="lexical_lattice_candidates","world_commitment":false,"human_semantics_acquired":false});a9s_partition(text,s.clone(),replay).unwrap()}
 fn fixture()->(FragmentCatalog,A9rLattice){
  let fields=[("Quiet","quiet","ADJ","JJ",0,5),("leaves","leaf","NOUN","NNS",6,12),("sway","sway","VERB","VBP",13,17)];
  let tokens=fields.into_iter().map(|(surface,lemma,upos,xpos,start,end)|{
   let r=seal_reading(A9rReading{id:String::new(),start,end,surface:surface.into(),lemma:lemma.into(),lemma_sha256:raw_sha(lemma),upos:upos.into(),xpos:xpos.into(),feats:BTreeMap::new(),provenance:"authored_a9s_checker_fixture".into(),admitted:true,source_attested_exact_form:false,evidence:json!({"authored_only":true,"fixture_member":0})});
   A9rToken{start,end,text:surface.into(),kind:"word".into(),orthographic:true,readings:vec![r],wrappers:vec![],morphology:Value::Null}
  }).collect();
  let lattice=seal_source(A9rLattice{schema:"idea-a9r-raw-lexical-lattice-v1".into(),status:"lexical_lattice_candidates".into(),text_sha256:raw_sha(TEXT),source_artifact_sha256:Some(raw_sha("authored A9s lexical artifact")),tokens,diagnostics:vec![],receipt_id:String::new(),classic_weights:false,human_semantics_acquired:false,world_commitment:false});
  let mut cat=FragmentCatalog{catalog_sha256:raw_sha("authored A9s checker catalogue"),aggregate_sha256:raw_sha("authored A9s aggregate"),receipt_sha256:raw_sha("authored A9s receipt"),entries:BTreeMap::new()};
  add_tree(&mut cat,&lattice,&[Some((1,"amod")),Some((2,"nsubj")),None]);(cat,lattice)
 }
 fn shape(lattice:&A9rLattice,i:usize)->Shape{let r=&lattice.tokens[i].readings[0];Shape{upos:r.upos.clone(),xpos:r.xpos.clone(),feats:r.feats.clone()}}
 fn add_entry(cat:&mut FragmentCatalog,body:FragmentBody){let id=canonical_sha(&body).unwrap();let e=CatalogEntry{body,support:Support{document_count:2,witness_count:2,slots:BTreeMap::new(),reusable:true},witness_sha256:(0..2).map(|w|raw_sha(&format!("authored-a9s-witness-{id}-{w}"))).collect()};cat.entries.insert(id,e);}
 // Toy projections of an explicitly specified typed dependency tree. No
 // source corpus or producer search participates in constructing the fixture.
 fn add_tree(catalog:&mut FragmentCatalog,lattice:&A9rLattice,parents:&[Option<(usize,&str)>]){
  for (child,par) in parents.iter().enumerate(){let Some((head,_))=*par else{continue};
   let mut map=vec![child,head];map.sort();let mut vertices=vec![];let mut edges=vec![];
   for (local,&i) in map.iter().enumerate(){let incoming=match parents[i]{None=>Incoming::Root{relation:"root".into()},Some((p,r))=>{
     if let Some(h)=map.iter().position(|v|*v==p){edges.push(FragmentEdge{child:local,head:h,relation:r.into()});Incoming::Consumed{head_vertex:h,relation:r.into()}}
     else{Incoming::Open{relation:r.into(),endpoint_shape:shape(lattice,p),child_before_head:i<p,adjacent:i.abs_diff(p)==1}}
    }};
    let outward=parents.iter().enumerate().filter_map(|(c,p)|match p{Some((h,r)) if *h==i&&!map.contains(&c)=>Some(OpenPort{state:"open".into(),relation:(*r).into(),endpoint_shape:shape(lattice,c),child_before_head:c<i,adjacent:c.abs_diff(i)==1}),_=>None}).collect::<Vec<_>>();
    let v=Vertex{vertex:local,shape:shape(lattice,i),lexical:Lexical::Literal{lemma_sha256:lattice.tokens[i].readings[0].lemma_sha256.clone()},protected:!matches!(lattice.tokens[i].readings[0].upos.as_str(),"NOUN"|"ADJ"),incoming,outbound_state:if outward.is_empty(){"closed_complete_basic_star".into()}else{"open".into()},outbound_open:outward};vertices.push(v);
   }
   add_entry(catalog,FragmentBody{kind:"edge".into(),vertices,edges,order_pairs:vec![OrderPair{before:0,after:1,adjacent:map[0].abs_diff(map[1])==1}],abstraction:"literal".into(),scope:"unresolved".into(),semantic_claim:false,complete_basic_stars_only:true});
  }
 }
 fn same_key_members(mut source:A9rLattice,n:usize)->A9rLattice{
  let member=source.tokens[0].readings[0].clone();for i in 1..n{let mut m=member.clone();m.admitted=false;m.evidence=json!({"authored_only":true,"fixture_member":i});source.tokens[0].readings.push(seal_reading(m));}seal_source(source)
 }
 #[test]
 fn exact_class_quotient_recovers_unique_finite_tree_without_pruning_twelve_members(){
  let (cat,source)=fixture();let source=same_key_members(source,12);let q=partition(TEXT,&source);
  assert_eq!(q.tokens[0].classes.len(),1);assert_eq!(q.tokens[0].classes[0].member_ids.len(),12);assert_eq!(q.tokens[0].classes[0].admitted_member_ids.len(),1);
  let old=super::super::a9r_compose::compose_finite(&cat,&source,TEXT,&super::super::a9r_compose::ComposeLimits::default()).unwrap();assert_eq!(old.status,"abstain_resource_limit");
  let c=compose_finite(&cat,&q,TEXT,&ComposeLimits::default()).unwrap();assert_eq!(c.status,"syntax_candidate_requires_independent_verification");assert_eq!(c.candidates.len(),1);assert_eq!(c.candidates[0].tree.root,2);assert_eq!(c.candidates[0].class_evidence[0].member_ids.len(),12);
  let v=verify_finite(&cat,&source,&q,TEXT,&c).unwrap();assert_eq!(v["status"],"verified_complete_candidate_set");assert_eq!(v["independent_source_member_count"],14);assert_eq!(v["independent_syntax_class_count"],3);assert_eq!(v["independent_admitted_member_count"],3);assert_eq!(v["human_semantics_acquired"],false);assert_eq!(v["semantic_equivalence_claimed"],false);assert_eq!(v["uniqueness_verified_within_bounded_catalogue"],true);
  assert_eq!(v,verify_finite(&cat,&source,&q,TEXT,&c).unwrap());
  let mut bad=c.clone();bad.candidates[0].class_evidence[0].member_ids.pop();assert!(verify_finite(&cat,&source,&q,TEXT,&bad).is_err());
  let mut bad=c.clone();bad.candidates[0].proof_instances.pop();assert!(verify_finite(&cat,&source,&q,TEXT,&bad).is_err());
  let mut forged=q.clone();forged.tokens[0].classes[0].member_ids.pop();forged=seal_quotient(forged);let mut bad=c.clone();bad.lattice_receipt_id=forged.receipt_id.clone();assert!(verify_finite(&cat,&source,&forged,TEXT,&bad).is_err());
 }
 #[test]
 fn distinct_weak_only_class_stays_complete_competitor_and_omission_is_rejected(){
  let (mut cat,mut source)=fixture();let mut weak=source.tokens[0].readings[0].clone();weak.lemma="calm".into();weak.lemma_sha256=raw_sha("calm");weak.admitted=false;weak.evidence=json!({"authored_only":true,"weak_distinct_key":true});source.tokens[0].readings.push(seal_reading(weak));source=seal_source(source);
  let body=cat.entries.values().find(|e|e.body.vertices.iter().any(|v|v.lexical==(Lexical::Literal{lemma_sha256:raw_sha("quiet")}))).unwrap().body.clone();let mut alternative=body;
  for v in &mut alternative.vertices{if v.lexical==(Lexical::Literal{lemma_sha256:raw_sha("quiet")}){v.lexical=Lexical::Literal{lemma_sha256:raw_sha("calm")};}}
  add_entry(&mut cat,alternative);
  let q=partition(TEXT,&source);assert_eq!(q.tokens[0].classes.len(),2);assert_eq!(q.tokens[0].classes.iter().filter(|v|v.admitted).count(),1);
  let c=compose_finite(&cat,&q,TEXT,&ComposeLimits::default()).unwrap();assert_eq!(c.status,"abstain_ambiguous_syntax");assert_eq!(c.candidates.len(),2);assert_eq!(c.candidates.iter().filter(|v|v.lexical_admitted).count(),1);
  let v=verify_finite(&cat,&source,&q,TEXT,&c).unwrap();assert_eq!(v["status"],"verified_complete_candidate_set");assert_eq!(v["uniqueness_verified_within_bounded_catalogue"],false);
  let mut omitted=c.clone();omitted.candidates.retain(|v|v.lexical_admitted);omitted.status="syntax_candidate_requires_independent_verification".into();assert!(verify_finite(&cat,&source,&q,TEXT,&omitted).is_err());
 }
 #[test]
 fn distinct_class_cap_refusal_preserves_full_partition_and_rejects_resealed_tamper(){
  let (cat,mut source)=fixture();let member=source.tokens[0].readings[0].clone();for i in 1..9{let mut m=member.clone();m.lemma=format!("invented-class-{i}");m.lemma_sha256=raw_sha(&m.lemma);m.admitted=false;m.evidence=json!({"authored_only":true,"fixture_member":i});source.tokens[0].readings.push(seal_reading(m));}source=seal_source(source);
  let q=partition(TEXT,&source);assert_eq!(q.tokens[0].classes.len(),9);assert!(!q.fixed_class_cap_satisfied);
  let c=compose_finite(&cat,&q,TEXT,&ComposeLimits::default()).unwrap();assert_eq!(c.status,"abstain_resource_limit");assert!(!c.complete_search);assert!(c.candidates.is_empty());
  let v=verify_finite(&cat,&source,&q,TEXT,&c).unwrap();assert_eq!(v["status"],"verified_parser_refusal_no_uniqueness");assert_eq!(v["independent_syntax_class_count"],11);assert_eq!(v["source_quotient_receipt_verified"],true);assert_eq!(v["uniqueness_verified_within_bounded_catalogue"],false);
  let mut forged=q.clone();forged.tokens[0].classes.pop();forged=seal_quotient(forged);let mut bad=c.clone();bad.lattice_receipt_id=forged.receipt_id.clone();assert!(verify_finite(&cat,&source,&forged,TEXT,&bad).is_err());
 }
 #[test]
 fn member_reference_proof_cap_and_mrv_work_limit_are_real_refusals(){
  let (cat,source)=fixture();let source=same_key_members(source,12);let q=partition(TEXT,&source);
  let mut l=ComposeLimits::default();l.max_proof_edges=10;let c=compose_finite(&cat,&q,TEXT,&l).unwrap();assert!(!c.complete_search);assert_eq!(c.status,"abstain_resource_limit");assert_eq!(verify_finite(&cat,&source,&q,TEXT,&c).unwrap()["status"],"verified_parser_refusal_no_uniqueness");
  let mut good=compose_finite(&cat,&q,TEXT,&ComposeLimits::default()).unwrap();good.limits.max_states=1;good.search_states=1;assert_eq!(verify_finite(&cat,&source,&q,TEXT,&good).unwrap()["status"],"verification_resource_abstention");
  let (spans,partition_counts)=independent_quotient(&source,&q,TEXT,false).unwrap();let path=vec![0,1,2];let lim=Limits{max_tokens:16,max_classes_per_span:8,max_instances:4096,max_states:65536,max_candidates:128,max_proof_edges:4096};
  let mut counts=Counts{partition:partition_counts,..Counts::default()};let places=matching_placements(&cat,&spans,&path,&lim,&mut counts).unwrap();let domains=parent_domains(&cat,&places,path.len());assert!(domains.iter().all(|d|!d.is_empty()));counts.work=CHECK_WORK_LIMIT;
  let result=parent_search(&cat,&spans,&path,&places,&domains,&lim,&mut counts,&mut vec![None;path.len()],&mut vec![None;path.len()],0,&mut BTreeMap::new());assert!(matches!(result,Err(Stop::Resource("independent_structural_work_limit"))));assert_eq!(counts.states,1); // MRV scan charged before branching.
 }
 #[test]
 fn exact_source_refusal_and_weak_wrapper_never_confirm_uniqueness(){
  let (cat,mut source)=fixture();let mut wrapper=json!({"start":0,"end":5,"surface":"Quiet","reusable":false,"admitted":false,"exact_component_alignment":false});wrapper["id"]=json!(format!("a9r-wrapper-{}",canonical_sha(&wrapper).unwrap()));source.tokens[0].wrappers.push(wrapper);source=seal_source(source);
  let q=partition(TEXT,&source);let c=compose_finite(&cat,&q,TEXT,&ComposeLimits::default()).unwrap();assert_eq!(c.status,"abstain_unresolved_weak_wrapper");let v=verify_finite(&cat,&source,&q,TEXT,&c).unwrap();assert_eq!(v["status"],"verified_complete_candidate_set");assert_eq!(v["uniqueness_verified_within_bounded_catalogue"],false);
  source.status="abstain_resource_limit".into();source.tokens.clear();source.diagnostics=vec![json!({"reason":"authored source refusal"})];source=seal_source(source);
  let q=partition(TEXT,&source);let c=compose_finite(&cat,&q,TEXT,&ComposeLimits::default()).unwrap();assert_eq!(c.status,"abstain_lexical_lattice");let v=verify_finite(&cat,&source,&q,TEXT,&c).unwrap();assert_eq!(v["status"],"verified_parser_refusal_no_uniqueness");assert_eq!(v["complete_source_lattice"],false);
 }
}
