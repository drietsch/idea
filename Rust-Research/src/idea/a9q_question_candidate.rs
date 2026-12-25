//! A9q opt-in acquired-question candidate composition. Unlike the frozen
//! A9p strict syntax route, this may use exact learned morphological procedure
//! receipts and an explicitly selected acquired typed grammar inquiry. It
//! never promotes derived forms to exact lexical observations, asserts whole-
//! scene scope, selects a sense, reads labels, projects a scene or writes data.
use super::{Res,Store,sha};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const SCHEMA:&str="idea-a9q-acquired-question-candidates-v1";
const LEX:&str="source:ewt-lexicon-a7b";
const MORPH_SCHEMA:&str="idea-a9q-noun-plural-morphology-proposals-v1";
const CONTRACT:&str="clevr_literal_shape_color_v1";
const MAX_BYTES:usize=1024;
const MAX_TOKENS:usize=16;
const MAX_ROLE_OPTIONS:usize=12;
const MAX_COMBINATIONS:usize=64;
const MAX_RECEIPT_BYTES:usize=512*1024;
const SHAPES:[&str;3]=["cube","sphere","cylinder"];
const COLORS:[&str;8]=["gray","red","blue","green","brown","purple","cyan","yellow"];
const GEN_NOUNS:[&str;3]=["object","thing","item"];
fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn hash_ok(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn id_ok(s:&str)->bool{!s.is_empty()&&s.len()<=80&&s.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'-'|b'_'|b'.'))}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct Span{start_byte:usize,end_byte:usize,surface:String}
impl Span{fn exact(&self,text:&str)->bool{self.start_byte<self.end_byte&&text.get(self.start_byte..self.end_byte)==Some(&self.surface)}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct Reading{lemma:String,upos:String,xpos:String,feats:BTreeMap<String,String>}
impl Reading{fn feat(&self,k:&str)->Option<&str>{self.feats.get(k).map(String::as_str)}}
#[derive(Clone,Copy,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="snake_case")]
enum Role{
 Interrogative,QuantityModifier,PluralNominal,AttributeModifier,FiniteCopula,Expletive,Locative,QuestionMark,
 Visibility,Negation,Reference,OtherQuestion,Unsupported,
}
impl Role{
 fn scope_blocking(self)->bool{matches!(self,Self::Visibility|Self::Negation|Self::Reference|Self::Locative)}
}
// Supplied typed normalization of attested/inferred lexical classes ONLY.
// This does not assign word meanings, choose a raw reading, or encode a
// learned grammar layout. The separately acquired grammar receives the
// typed role sequence in original source order and decides its own outcome.
fn normalize(r:&Reading)->Role{
 let l=r.lemma.as_str();let u=r.upos.as_str();let x=r.xpos.as_str();
 if r.feat("Polarity")==Some("Neg")||matches!(l,"not"|"never"|"no")&&matches!(u,"PART"|"ADV"|"DET"|"INTJ"){return Role::Negation}
 if matches!(l,"see"|"visible"|"view"|"look"|"show"|"appear")&&matches!(u,"VERB"|"ADJ"|"NOUN"){return Role::Visibility}
 if matches!(l,"can"|"could"|"may"|"might")&&matches!(u,"AUX"|"VERB"){return Role::Visibility}
 if l=="there"&&u=="PRON"&&x=="EX"{return Role::Expletive}
 if l=="there"&&u=="ADV"&&x=="RB"{return Role::Locative}
 if l=="how"&&u=="ADV"&&x=="WRB"&&r.feat("PronType")==Some("Int"){return Role::Interrogative}
 if matches!(l,"how"|"what"|"which"|"where"|"when"|"who"|"why")&&matches!(u,"ADV"|"PRON"|"DET"){return Role::OtherQuestion}
 if l=="many"&&((u=="ADJ"&&x=="JJ"&&r.feat("Degree")==Some("Pos"))||(u=="DET"&&x=="PDT"&&r.feat("PronType")==Some("Ind"))){return Role::QuantityModifier}
 if l=="?"&&u=="PUNCT"&&x=="."{return Role::QuestionMark}
 if u=="NOUN"&&x=="NNS"&&r.feat("Number")==Some("Plur"){return Role::PluralNominal}
 if u=="ADJ"&&x=="JJ"&&r.feat("Degree")==Some("Pos"){return Role::AttributeModifier}
 if l=="be"&&matches!(u,"AUX"|"VERB")&&x=="VBP"&&r.feat("VerbForm")==Some("Fin")&&r.feat("Mood")==Some("Ind")&&r.feat("Tense")==Some("Pres")&&r.feat("Number")==Some("Plur")&&r.feat("Person")==Some("3"){return Role::FiniteCopula}
 if matches!(u,"PRON"|"PROPN")||u=="DET"&&matches!(r.feat("PronType"),Some("Dem"|"Rel"|"Prs")){return Role::Reference}
 if matches!(l,"in"|"on"|"inside"|"within"|"behind"|"beside"|"near"|"under"|"above"|"below"|"next"|"left"|"right")&&matches!(u,"ADP"|"ADV"|"NOUN"|"ADJ"){return Role::Locative}
 Role::Unsupported
}

fn ids(v:&Value)->Option<BTreeSet<String>>{let mut out=BTreeSet::new();for x in v.as_array()?{let s=x.as_str()?;if !hash_ok(s)||!out.insert(s.into()){return None}}Some(out)}
fn support(v:&Value)->Option<Value>{let d=ids(&v["document_ids"])?;let s=ids(&v["sentence_ids"])?;let n=v["occurrences"].as_u64()?;if d.is_empty()||s.len()<d.len()||n<s.len()as u64{return None}Some(json!({"document_count":d.len(),"sentence_count":s.len(),"occurrences":n,"document_ids_sha256":sha(&d).ok()?,"sentence_ids_sha256":sha(&s).ok()?,"support_sha256":sha(&(d,s)).ok()?}))}
fn reusable(v:&Value)->bool{v["document_count"].as_u64().unwrap_or(0)>=2}
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
struct OptionRole{role:Role,lemma:String,evidence:Vec<Value>}
#[derive(Clone,Debug)]
struct Token{span:Span,options:Vec<OptionRole>,exact_observations:Vec<Value>,unadmitted_observations:Vec<Value>,wrapper_paths:Vec<Value>,merged_paths:Vec<Value>,morphology:Option<Value>,issues:Vec<String>}
impl Token{
 fn add_role(&mut self,reading:&Reading,evidence:Value){let role=normalize(reading);if let Some(option)=self.options.iter_mut().find(|x|x.role==role&&x.lemma==reading.lemma){option.evidence.push(evidence)}else{self.options.push(OptionRole{role,lemma:reading.lemma.clone(),evidence:vec![evidence]})}}
 fn sort(&mut self){self.options.sort_by(|a,b|(a.role,&a.lemma).cmp(&(b.role,&b.lemma)))}
 fn receipt(&self)->Value{json!({"span":self.span,"source":LEX,"exact_or_case_variant_reusable_observations":self.exact_observations,"unadmitted_observations":self.unadmitted_observations,"wrapper_paths":self.wrapper_paths,"competing_merged_spans":self.merged_paths,"derived_morphology":self.morphology,"typed_role_options":self.options,"issues":self.issues,"sense_resolved":false,"world_commitment":false})}
}
fn tokens_from_lattice(text:&str,lattice:&Value)->Res<Result<Vec<Token>,&'static str>>{
 if lattice["text"]!=text||lattice["status"]!="lexical_proposals"||lattice["source_key"]!=LEX||lattice["selected_path"]!=Value::Null||lattice["world_commitment"]!=false{return Ok(Err("lexical_prior_missing_or_unverified"))}
 let spans=lattice["orthographic_spans"].as_array().ok_or("missing A9q orthographic spans")?;let entries=lattice["span_lattice"].as_array().ok_or("missing A9q lexical spans")?;
 if spans.is_empty()||spans.len()>MAX_TOKENS{return Ok(Err("question_token_budget"))}
 let mut tokens=Vec::new();let mut end=0;
 for v in spans{let span:Span=serde_json::from_value(v.clone())?;if !span.exact(text)||span.start_byte<end||!text.get(end..span.start_byte).is_some_and(|x|x.chars().all(char::is_whitespace)){return Err("invalid exact A9q source span coverage".into())}end=span.end_byte;
  let found=entries.iter().filter(|e|e["start_byte"]==span.start_byte&&e["end_byte"]==span.end_byte).collect::<Vec<_>>();if found.len()!=1||found[0]["surface"]!=span.surface{return Ok(Err("unresolved_exact_token_span"))}let e=found[0];
  let mut t=Token{span,options:vec![],exact_observations:vec![],unadmitted_observations:vec![],wrapper_paths:vec![],merged_paths:vec![],morphology:None,issues:vec![]};
  for w in e["observed_wrapper_paths"].as_array().ok_or("missing wrapper candidate bank")?{let sup=support(&w["support"]).ok_or("malformed wrapper support")?;let form=w["form"].as_str().ok_or("malformed wrapper form")?;let components=w["components"].as_array().ok_or("malformed wrapper components")?;if form.is_empty()||components.len()<2||components.iter().any(|c|c["form"].as_str().is_none_or(str::is_empty)||c["reading"].as_object().is_none()){return Err("malformed wrapper components/source".into())}let competing=reusable(&sup);if competing{t.issues.push("competing_reusable_wrapper_path".into())}t.wrapper_paths.push(json!({"form":form,"components":components,"support":sup,"admitted":false,"reason":if competing{"competing_reusable_wrapper_path"}else{"below_reusable_two_document_threshold"}}));}
  t.merged_paths=entries.iter().filter(|x|x["start_byte"]==t.span.start_byte&&x["end_byte"].as_u64().unwrap_or(0)>t.span.end_byte as u64).map(|x|json!({"start_byte":x["start_byte"],"end_byte":x["end_byte"],"surface":x["surface"],"admitted":false})).collect();if !t.merged_paths.is_empty(){t.issues.push("competing_merged_tokenization".into())}
  for kind in ["exact_readings","case_variant_readings"]{for r in e[kind].as_array().ok_or("missing lexical reading bank")?{let sup=support(&r["support"]).ok_or("malformed lexical support")?;let reading:Reading=serde_json::from_value(r["reading"].clone())?;let form=r["form"].as_str().ok_or("missing lexical form")?;
   if kind=="exact_readings"&&form!=t.span.surface{return Err("exact lexical form differs from raw source span".into())}
   let exact=kind=="exact_readings";let ev=json!({"provenance_kind":if exact{"observed_ewt_train_exact_surface"}else{"observed_ewt_train_case_variant"},"form":form,"reading":reading,"support":sup,"source_attested_exact_form":exact,"derived_procedure":false,"sense_resolved":false});
   if reusable(&sup){t.exact_observations.push(ev.clone());t.add_role(&reading,ev)}else{t.unadmitted_observations.push(json!({"evidence":ev,"admitted":false,"reason":"below_reusable_two_document_threshold"}));}
  }}
  t.sort();if t.options.len()>MAX_ROLE_OPTIONS{t.issues.push("typed_lexical_role_budget".into())}tokens.push(t);
 }
 if !text.get(end..).is_some_and(|s|s.chars().all(char::is_whitespace)){return Err("uncovered trailing question text".into())}Ok(Ok(tokens))
}

// The grammar-stage adapter follows the exact agent-owned dependency APIs;
// source-only tokenization/typed evidence above does not create a candidate.

fn strict_reading(v:&Value)->Res<Reading>{Ok(serde_json::from_value(v.clone())?)}
fn receipt_digest(v:&Value,field:&str,prefix:&str)->Res<bool>{let mut core=v.clone();let Some(object)=core.as_object_mut()else{return Ok(false)};let Some(claim)=object.remove(field)else{return Ok(false)};Ok(claim==format!("{prefix}{}",sha(&core)?))}
fn procedure_summary(p:&Value)->Res<Value>{
 let id=p["procedure_id"].as_str().ok_or("derived morphology procedure ID absent")?;let support=&p["support"];
 if !id.strip_prefix("morphq-rule-").is_some_and(hash_ok)||p["deterministic_support_application_replay_verified"]!=true||p["universal_inflection_proven"]!=false||["source_records_sha256","document_ids_sha256","sentence_ids_sha256"].iter().any(|k|!support[*k].as_str().is_some_and(hash_ok))||!p["known_training_exceptions_sha256"].as_str().is_some_and(hash_ok){return Err("invalid derived morphology procedure evidence receipt".into())}
 Ok(json!({"procedure_id":id,"procedure_receipt_sha256":sha(p)?,"operation":p["operation"],"guard_suffix":p["guard_suffix"],"structural_specificity":p["structural_specificity"],"support":{"distinct_training_lemmas":support["distinct_training_lemmas"],"distinct_training_documents":support["distinct_training_documents"],"distinct_training_sentences":support["distinct_training_sentences"],"source_records_sha256":support["source_records_sha256"],"document_ids_sha256":support["document_ids_sha256"],"sentence_ids_sha256":support["sentence_ids_sha256"]},"known_training_exceptions_sha256":p["known_training_exceptions_sha256"],"deterministic_support_application_replay_verified":true,"universal_inflection_proven":false}))
}
fn morphology_added(t:&mut Token,p:Value,v:Value)->Res<()> {
 if p["schema"]!=MORPH_SCHEMA||p["surface_sha256"]!=raw_sha(&t.span.surface)||p["selected_candidate"]!=Value::Null||p["source_attested_exact_form"]!=false||p["world_commitment"]!=false||p["human_semantics_acquired"]!=false||!receipt_digest(&p,"receipt_id","morphq-receipt-")?{
  return Err("invalid exact A9q morphology envelope receipt".into())
 }
 let admitted=p["status"]=="derived_noun_plural_candidate_requires_attestation";
 if v["status"]!=(if admitted{"verified_exact_derived_morphology_receipt"}else{"verified_exact_morphology_refusal"})||v["source_attested_exact_form"]!=false||v["world_commitment"]!=false||v["human_semantics_acquired"]!=false||v["deterministic_source_replay_verified"]!=true||v["surface_sha256"]!=p["surface_sha256"]||v["receipt_id"]!=p["receipt_id"]{return Err("A9q morphology live receipt verification failed".into())}
 let p_sha=sha(&p)?;
 let mut admitted_proof=Value::Null;
 if admitted{
  let cs=p["candidates"].as_array().ok_or("missing morphology candidate bank")?;
  if cs.len()!=1||p["candidate_count"]!=1{return Err("nonunique admitted morphology candidate".into())}
  let c=&cs[0];let span:Span=serde_json::from_value(c["span"].clone())?;
  let reading=strict_reading(&c["reading"])?;
  if span.start_byte!=0||span.end_byte!=t.span.surface.len()||span.surface!=t.span.surface||normalize(&reading)!=Role::PluralNominal||c["provenance_kind"]!="derived_ewt_train_inflection_procedure"||c["source_attested_exact_form"]!=false||c["sense_resolved"]!=false||c["human_semantics_acquired"]!=false||c["world_commitment"]!=false||c["exact_forward_inverse_replay_verified"]!=true||!c["source_artifact_sha256"].as_str().is_some_and(hash_ok)||!c["catalog_sha256"].as_str().is_some_and(hash_ok)||!c["procedure_evidence"].as_array().is_some_and(|x|!x.is_empty())||!receipt_digest(c,"candidate_id","morphq-")?{return Err("derived morphology candidate is not exact scoped typed plural inference".into())}
  // Full actual morphology response has been exactly verified above. Keep
  // every procedure's proof identity and support digests, not duplicate its
  // potentially huge training-source record bank inside each grammar token.
  // The full canonical morphology receipt is reproducible by the live
  // morphology route and pinned here byte-for-byte; no partial proof is
  // ever treated as exact source observation.
  let procedures=c["procedure_evidence"].as_array().unwrap().iter().map(procedure_summary).collect::<Res<Vec<_>>>()?;
  let ev=json!({"provenance_kind":"derived_ewt_train_inflection_procedure","reading":reading,"raw_source_span":t.span,"local_morphology_span":span,"source_attested_exact_form":false,"derived_procedure":true,"morphology_receipt_id":p["receipt_id"],"morphology_receipt_sha256":p_sha,"morphology_candidate_id":c["candidate_id"],"verified_morphology_receipt":v,"procedure_evidence":procedures,"complete_procedure_evidence_sha256":sha(&c["procedure_evidence"])?,"wordnet_noun_candidates_sha256":sha(&c["wordnet_noun_candidates"])?,"wordnet_noun_candidate_count":c["wordnet_noun_candidates"].as_array().map(Vec::len),"wordnet_exception_veto_evidence_sha256":sha(&c["wordnet_exception_veto_evidence"])?,"known_source_paradigm_sha256":sha(&c["known_source_paradigm"])?,"weaker_rule_alternatives_sha256":sha(&c["weaker_rule_alternatives"])?,"withheld_rule_alternatives_sha256":sha(&c["withheld_rule_alternatives"])?,"original_exact_ewt_readings_sha256":sha(&c["exact_ewt_readings"])?,"source_artifact_sha256":c["source_artifact_sha256"],"catalog_sha256":c["catalog_sha256"],"full_morphology_receipt_recoverable_by_exact_live_replay":true,"sense_resolved":false});
  admitted_proof=ev.clone();t.add_role(&reading,ev);
 }
 // Retain every alternative's identity/digest and reason even on refusal;
 // no hidden ranking or selecting a weaker candidate. Large source-support
 // bodies remain in their exact independently replayable original receipt.
 let alternatives=p["candidates"].as_array().ok_or("missing morphology candidate list")?.iter().map(|x|Ok(json!({"candidate_id":x["candidate_id"],"reading":x["reading"],"candidate_sha256":sha(x)?,"source_attested_exact_form":false}))).collect::<Res<Vec<_>>>()?;
 let withheld=p["withheld_candidates"].as_array().ok_or("missing withheld morphology alternatives")?.iter().map(|x|Ok(json!({"candidate_id":x["candidate"]["candidate_id"],"lemma":x["lemma"],"reason":x["reason"],"derived_forms":x["derived_forms"],"wordnet_exception_veto_evidence_sha256":sha(&x["wordnet_exception_veto_evidence"])?,"withheld_alternative_sha256":sha(x)?}))).collect::<Res<Vec<_>>>()?;
 t.morphology=Some(json!({"receipt_id":p["receipt_id"],"receipt_sha256":p_sha,"status":p["status"],"reason":p["reason"],"candidate_count":p["candidate_count"],"candidate_alternatives":alternatives,"withheld_alternatives":withheld,"verification":v,"admitted_typed_procedure_proof":admitted_proof,"used_as_derived_typed_reading":admitted,"source_attested_exact_form":false,"full_morphology_receipt_recoverable_by_exact_live_replay":true}));t.sort();Ok(())
}
fn grammar_readings(t:&Token)->Res<Vec<Value>>{
 // Group identical typed Reading values, preserving *all* evidence paths.
 // Do not collapse distinct lemma/UPOS/XPOS/features or promote derived
 // inference to exact lexical observation. Grammar sees the raw reading
 // classes and learns its own layout/role assignment; Role above is safety
 // diagnostics/conditional literal contract only, not a selected grammar.
 let mut readings=BTreeMap::<Reading,Vec<Value>>::new();
 for opt in &t.options{for e in &opt.evidence{let r=strict_reading(&e["reading"])?;readings.entry(r).or_default().push(e.clone());}}
 let mut out=Vec::new();for(r,evidence) in readings{let source_exact=evidence.iter().any(|e|e["source_attested_exact_form"]==true&&e["derived_procedure"]==false);let derived=evidence.iter().any(|e|e["derived_procedure"]==true);let mut item=serde_json::to_value(&r)?;item["evidence"]=json!({"schema":"idea-a9q-typed-lexical-evidence-v1","reading_evidence":evidence,"source_attested_exact_form":source_exact,"includes_derived_lexical_procedure":derived,"sense_resolved":false,"scope_or_word_meaning_verified":false});out.push(item);}
 Ok(out)
}
fn grammar_lattice(tokens:&[Token])->Res<Value>{let mut out=Vec::new();for t in tokens{out.push(json!({"span":t.span,"readings":grammar_readings(t)?}));}Ok(json!({"tokens":out}))}
#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Request{question:String,grammar_inquiry_id:String}
impl Request{fn refusal(&self)->Option<&'static str>{if self.question.is_empty()||self.question.len()>MAX_BYTES{return Some("abstain_unsupported_question_size")}if !id_ok(&self.grammar_inquiry_id){return Some("abstain_invalid_grammar_inquiry_id")}None}}
fn base(req:&Request,request_sha:&str)->Value{
 json!({"schema":SCHEMA,"request_sha256":request_sha,"source_sha256":raw_sha(&req.question),"grammar_inquiry_id":req.grammar_inquiry_id,"status":"abstain_unresolved_or_unsupported_question","candidate_count":0,"candidates":[],"blocked_alternatives":[],"selected_candidate":null,"explicit_candidate_selection_required":true,"opt_in_acquired_question_path":true,"frozen_a9p_strict_route_unchanged":true,"grammar_policy_currently_replayed":false,"lexical_procedure_is_not_exact_observation":true,"interpretation_exhaustive":false,"human_scope_verified":false,"source_semantics_verified":false,"human_semantics_acquired":false,"numeric_value_assigned":false,"answer":null,"answer_token_parse":false,"label_seen":false,"scene_projected":false,"world_commitment":false,"measurement_written":false,"graph_written":false})
}
fn finish(mut v:Value)->Res<Value>{
 if serde_json::to_vec(&v)?.len()>MAX_RECEIPT_BYTES-256{
  let withheld=sha(&v)?;let req=v["request_sha256"].clone();let source=v["source_sha256"].clone();let inquiry=v["grammar_inquiry_id"].clone();
  // All-or-nothing resource refusal: keep exact digest, never select a
  // partial candidate set or silently erase a competing source reading.
  v=json!({"schema":SCHEMA,"request_sha256":req,"source_sha256":source,"grammar_inquiry_id":inquiry,"status":"abstain_acquired_question_composition_budget","reason":"complete_receipt_byte_budget","withheld_complete_evidence_sha256":withheld,"candidate_count":0,"candidates":[],"blocked_alternatives":[],"selected_candidate":null,"interpretation_exhaustive":false,"human_scope_verified":false,"human_semantics_acquired":false,"numeric_value_assigned":false,"answer":null,"label_seen":false,"scene_projected":false,"world_commitment":false,"measurement_written":false,"graph_written":false});
 }
 let h=sha(&v)?;v["receipt_id"]=json!(format!("a9q-question-receipt-{h}"));Ok(v)
}
#[derive(Clone,Debug)]
struct Selected{index:usize,span:Span,role:String,reading:Reading,offered:Value}
// Do not accept a grammar receipt's selected reading unless the exact
// source span and full typed lexical reading were in the live offered lattice.
// Evidence can be wrapped by the grammar receipt; the bridge reconstructs
// its actual original offered evidence rather than trusting a summary flag.
fn selected_tokens(text:&str,interpretation:&Value,lattice:&Value)->Res<Vec<Selected>>{
 let source=lattice["tokens"].as_array().ok_or("missing offered lexical lattice tokens")?;
 let chosen=interpretation["tokens"].as_array().ok_or("grammar interpretation missing selected tokens")?;
 if chosen.len()!=source.len()||chosen.is_empty(){return Err("grammar interpretation must cover every original lexical span".into())}
 let mut seen=BTreeSet::new();let mut result=Vec::new();
 for t in chosen{let i=t["index"].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("grammar token index missing")?;
  if i>=source.len()||!seen.insert(i){return Err("grammar interpretation duplicate/outside lexical span".into())}
  let span:Span=serde_json::from_value(t["span"].clone())?;let exact:Span=serde_json::from_value(source[i]["span"].clone())?;
  if span!=exact||!span.exact(text){return Err("grammar interpretation exact lexical source span mismatch".into())}
  let raw=&t["selected_lexical_reading"];let reading=Reading{lemma:raw["lemma"].as_str().ok_or("selected lexical lemma absent")?.into(),upos:raw["upos"].as_str().ok_or("selected lexical UPOS absent")?.into(),xpos:raw["xpos"].as_str().ok_or("selected lexical XPOS absent")?.into(),feats:serde_json::from_value(raw["feats"].clone())?};
  let offered=source[i]["readings"].as_array().ok_or("offered lexical reading list absent")?.iter().filter(|v|v["lemma"]==reading.lemma&&v["upos"]==reading.upos&&v["xpos"]==reading.xpos&&v["feats"]==serde_json::to_value(&reading.feats).unwrap_or(Value::Null)).collect::<Vec<_>>();
  if offered.len()!=1{return Err("grammar selected lexical class not uniquely present in offered source/procedure lattice".into())}
  if raw["evidence"]!=offered[0]["evidence"]||t["class"]!=json!({"upos":reading.upos,"xpos":reading.xpos,"feats":reading.feats}){return Err("grammar changed selected lexical provenance or source typed class".into())}
  let role=t["role"].as_str().ok_or("grammar selected token role absent")?.to_owned();result.push(Selected{index:i,span,role,reading,offered:offered[0].clone()});
 }
 result.sort_by_key(|x|x.index);if interpretation["role_order"]!=json!(result.iter().map(|x|&x.role).collect::<Vec<_>>()){return Err("grammar interpretation role order differs from exact source order".into())}Ok(result)
}
fn protected_role(role:&str)->bool{matches!(role,"scope_marker"|"location"|"visibility"|"negation"|"reference"|"other")}
fn executable_role(role:&str)->bool{matches!(role,"operator"|"restrictor_head"|"attribute_modifier"|"predicate"|"auxiliary"|"expletive"|"punctuation"|"literal_syntactic")}
fn block(reason:&str,c:&Value,details:Value)->Value{json!({"reason":reason,"grammar_candidate_id":c["candidate_id"],"scope":c["interpretation"]["scope"],"visibility":c["interpretation"]["visibility"],"negation":c["interpretation"]["negation"],"reference":c["interpretation"]["reference"],"interpretation":c["interpretation"],"details":details,"executable_whole_scene_count":false,"candidate_selected":false})}
fn make_candidate(req:&Request,c:&Value,grammar:&Value,lattice:&Value,lexical_lattice_sha:&str)->Res<Result<Value,Value>>{
 let i=&c["interpretation"];let core=&c["candidate_core"];
 if c["candidate_id"]!=format!("qgc-{}",sha(core)?)||core["source_sha256"]!=raw_sha(&req.question)||core["grammar_sha256"]!=grammar["grammar_sha256"]||core["interpretation"]!=*i||core["supporting_layout_ids"]!=c["supporting_layout_ids"]||core["reusable_layout_ids"]!=c["reusable_layout_ids"]||c["human_semantics_acquired"]!=false||c["numeric_value_assigned"]!=false||c["program_selected"]!=false||c["world_commitment"]!=false||i["semantic_membership_assigned"]!=false||i["scope_requires_attestation"]!=true||i["syntactic_tree_observed_from_teaching"]!=true{return Err("exact acquired grammar candidate core or syntax-only flags mismatch".into())}
 let selected=selected_tokens(&req.question,i,lattice)?;
 let protected=selected.iter().filter(|x|protected_role(&x.role)||normalize(&x.reading).scope_blocking()||x.reading.feat("PronType")==Some("Rel")).map(|x|json!({"index":x.index,"span":x.span,"grammar_role":x.role,"source_lexical_scope_guard":normalize(&x.reading)})).collect::<Vec<_>>();
 if i["scope"]!="whole_scene"||i["visibility"]!="none"||i["negation"]!="none"||i["reference"]!="none"||c["blocked_for_whole_scene"]!=false||i["blocked_reasons"].as_array().is_none_or(|a|!a.is_empty())||!protected.is_empty(){return Ok(Err(block("blocked_or_unresolved_scope_visibility_negation_reference",c,json!(protected))))}
 if c["reusable"]!=true||!c["reusable_layout_ids"].as_array().is_some_and(|a|!a.is_empty())||!c["supporting_layout_ids"].as_array().is_some_and(|a|!a.is_empty()&&c["reusable_layout_ids"].as_array().is_some_and(|r|r.iter().all(|id|a.contains(id)))){return Ok(Err(block("insufficient_reusable_acquired_grammar_evidence",c,json!(null))))}
 if i["question_mode"]!="count"||selected.iter().any(|x|!executable_role(&x.role))||c["scope_requires_attestation"]!=true||c["syntax_only"]!=true{return Ok(Err(block("unsupported_or_unattested_typed_question_role",c,json!(null))))}
 let restriction=selected.iter().filter(|x|x.role=="restrictor_head").collect::<Vec<_>>();let modifiers=selected.iter().filter(|x|x.role=="attribute_modifier").collect::<Vec<_>>();let operators=selected.iter().filter(|x|x.role=="operator").collect::<Vec<_>>();let punctuation=selected.iter().filter(|x|x.role=="punctuation").collect::<Vec<_>>();
 if restriction.len()!=1||modifiers.len()>1||operators.is_empty()||punctuation.len()!=1||punctuation[0].index+1!=selected.len()||punctuation[0].span.surface!="?"||normalize(&restriction[0].reading)!=Role::PluralNominal{return Ok(Err(block("unsupported_complete_question_roles_or_plural_head",c,json!(null))))}
 let head=restriction[0];let lemma=head.reading.lemma.as_str();let generic=GEN_NOUNS.contains(&lemma);let mut attrs=Vec::new();
 // The only projection meaning here is the existing explicitly SUPPLIED
 // CLEVR literal contract. Grammar/morphology do not learn these aliases,
 // actual object membership, or the meaning of the operator/questions.
 if SHAPES.contains(&lemma){attrs.push(json!({"kind":"shape","value":lemma}));}else if !generic{return Ok(Err(block("unsupported_supplied_literal_restrictor_contract",c,json!({"lemma":lemma}))))}
 if let Some(a)=modifiers.first(){let l=a.reading.lemma.as_str();if normalize(&a.reading)!=Role::AttributeModifier||!COLORS.contains(&l){return Ok(Err(block("unsupported_supplied_literal_attribute_contract",c,json!({"lemma":l}))))}attrs.push(json!({"kind":"color","value":l}));}
 let offered_scope_alternatives=lattice["tokens"].as_array().ok_or("offered lexical lattice absent")?.iter().enumerate().flat_map(|(idx,t)|t["readings"].as_array().into_iter().flatten().map(move |r|(idx,t,r))).filter_map(|(idx,t,r)|{
  let reading=Reading{lemma:r["lemma"].as_str()?.into(),upos:r["upos"].as_str()?.into(),xpos:r["xpos"].as_str()?.into(),feats:serde_json::from_value(r["feats"].clone()).ok()?};let role=normalize(&reading);
  if !role.scope_blocking()&&reading.feat("PronType")!=Some("Rel"){return None}
  if selected.iter().any(|s|s.index==idx&&s.offered==*r){return None}
  Some(json!({"index":idx,"span":t["span"],"offered_lexical_reading":r,"scope_guard":role,"not_ruled_out_by_unmatched_learned_layout":true,"scope_requires_attestation":true}))
 }).collect::<Vec<_>>();
 let role_spans=selected.iter().map(|x|json!({"index":x.index,"span":x.span,"role":x.role,"reading":x.reading,"lexical_evidence":x.offered["evidence"]})).collect::<Vec<_>>();
 let derived_count=selected.iter().filter(|x|x.offered["evidence"]["includes_derived_lexical_procedure"]==true).count();
 let grammar_policy=grammar["grammar_sha256"].as_str().ok_or("grammar candidate missing current grammar digest")?;let history=grammar["history_sha256"].as_str().ok_or("grammar candidate missing history digest")?;if !hash_ok(grammar_policy)||!hash_ok(history){return Err("invalid current acquired grammar version digest".into())}
 let construction=json!({"schema":"idea-a9q-count-question-construction-v1","grammar_inquiry_id":req.grammar_inquiry_id,"grammar_sha256":grammar_policy,"grammar_history_sha256":history,"grammar_source_kind":c["source_kind"],"scope":"whole_scene","scope_requires_attestation":true,"question_mode":i["question_mode"],"output_role":"conditional_count_requested","output_role_supplied_not_grounded":true,"role_order":i["role_order"],"supporting_layout_ids":c["supporting_layout_ids"],"reusable_layout_ids":c["reusable_layout_ids"],"membership_contract":CONTRACT,"literal_membership_contract_supplied":true,"typed_grammar_syntax_only":true,"human_semantics_acquired":false});
 let cid=format!("a9q-count-construction-{}",sha(&construction)?);
 let projection=json!({"source_sha256":raw_sha(&req.question),"construction_id":cid,"grammar_candidate_id":c["candidate_id"],"grammar_envelope_sha256":sha(grammar)?,"grammar_inquiry_id":req.grammar_inquiry_id,"grammar_sha256":grammar_policy,"grammar_history_sha256":history,"lexical_lattice_sha256":lexical_lattice_sha,"scope":"whole_scene","scope_requires_attestation":true,"human_scope_verified":false,"question_mode":i["question_mode"],"output_role":"conditional_count_requested","output_role_supplied_not_grounded":true,"role_spans":role_spans,"unselected_scope_lexical_alternatives":offered_scope_alternatives,"interpretation_exhaustive":false,"operator_spans":operators.iter().map(|x|&x.span).collect::<Vec<_>>(),"restrictor_head_span":head.span,"attribute_modifier_span":modifiers.first().map(|x|&x.span),"grammar_interpretation":i,"supporting_layout_ids":c["supporting_layout_ids"],"reusable_layout_ids":c["reusable_layout_ids"],"derived_morphology_reading_count":derived_count,"derived_morphology_is_exact_observation":false,"membership_contract":CONTRACT,"restrictor_attributes":attrs,"literal_restrictor_lemma":lemma,"generic_all_present_objects_contract_supplied":generic,"literal_membership_contract_supplied":true,"word_sense_resolved":false,"numeric_value_assigned":false,"answer":null,"scene_projected":false,"world_commitment":false});
 let id=format!("a9q-question-candidate-{}",sha(&projection)?);
 Ok(Ok(json!({"candidate_id":id,"construction_id":cid,"construction":construction,"projection":projection,"scope":"whole_scene","scope_requires_attestation":true,"candidate_selected":false,"typed_acquired_grammar_candidate_only":true,"typed_lexical_procedure_evidence_preserved":true,"human_semantics_acquired":false,"world_commitment":false})))
}

impl Store{
 /// Opt-in current learned morphology + learned typed grammar composition.
 /// This path never changes the A9p strict syntax/projector, and its own
 /// candidates are not admitted by the old A9p count-scene route.
 pub fn a9q_question_candidate_propose(&self,request:Value)->Res<Value>{
  if serde_json::to_vec(&request)?.len()>128*1024{return Err("question candidate request budget".into())}
  let req:Request=serde_json::from_value(request.clone())?;let mut out=base(&req,&sha(&request)?);
  if let Some(reason)=req.refusal(){out["status"]=json!(reason);return finish(out)}
  let lex=self.ewt_lexicon_lookup(&req.question)?;
  let mut tokens=match tokens_from_lattice(&req.question,&lex)?{Ok(x)=>x,Err(reason)=>{out["status"]=json!("abstain_lexical_prior_or_source_span");out["reason"]=json!(reason);return finish(out)}};
  let art=lex["source_artifact_sha256"].as_str().ok_or("lexical prior fingerprint absent")?;if !hash_ok(art){return Err("invalid lexical prior fingerprint".into())}out["lexical_prior"]=json!({"source":LEX,"artifact_sha256":art,"exact_source_observations_and_derived_procedures_separate":true});
  if tokens.iter().any(|t|!t.issues.is_empty()){
   out["status"]=json!("abstain_unresolved_tokenization_or_lexical_budget");out["token_evidence"]=json!(tokens.iter().map(Token::receipt).collect::<Vec<_>>());return finish(out)
  }
  // New derived morphology is a fallback for an unresolved reusable lexical
  // span; it never replaces or hides an existing exact/case source reading.
  // The actual morphology kernel also independently refuses competing weak
  // exact readings. No lexical class is fabricated from spelling here.
  for t in &mut tokens{if t.exact_observations.is_empty(){let p=self.a9q_morphology_propose(&t.span.surface)?;let v=self.a9q_morphology_verify(&t.span.surface,p.clone())?;morphology_added(t,p,v)?;if let Some(m)=&t.morphology{if m["used_as_derived_typed_reading"]==true&&m["admitted_typed_procedure_proof"]["source_artifact_sha256"]!=art{return Err("derived morphology/question lexical prior source pin mismatch".into())}}}}
  let l=grammar_lattice(&tokens)?;let offered=l["tokens"].as_array().ok_or("missing built lexical lattice")?;let mut combinations=1usize;let mut unresolved=Vec::new();
  for (i,t) in offered.iter().enumerate(){let n=t["readings"].as_array().ok_or("missing offered typed readings")?.len();if n==0{unresolved.push(i)}if n>MAX_ROLE_OPTIONS{combinations=MAX_COMBINATIONS+1}else{combinations=combinations.saturating_mul(n.max(1))}}
  out["token_evidence"]=json!(tokens.iter().map(Token::receipt).collect::<Vec<_>>());out["typed_lexical_lattice_sha256"]=json!(sha(&l)?);out["lexical_reading_combinations"]=json!(combinations);out["unresolved_lexical_span_indices"]=json!(unresolved);
  if !unresolved.is_empty(){out["status"]=json!("abstain_unresolved_typed_lexical_reading");return finish(out)}
  if combinations>MAX_COMBINATIONS||serde_json::to_vec(&l)?.len()>128*1024{out["status"]=json!("abstain_acquired_question_composition_budget");return finish(out)}
  // Live grammar runtime uses this exact bridge-built typed lexical lattice.
  // It cannot promote it to source-observed forms; this bridge owns the
  // exact evidence validation and the current combined receipt replay.
  let g=self.question_grammar_propose_with_lexical_lattice(&req.grammar_inquiry_id,&req.question,&l)?;
  if g["schema"]!="idea-a9q-question-grammar-proposal-v1"||g["source_sha256"]!=raw_sha(&req.question)||g["id"]!=req.grammar_inquiry_id||g["lexical_evidence_origin"]!="conditional_external_lexical_evidence"||g["selected_candidate"]!=Value::Null||g["human_semantics_acquired"]!=false||g["numeric_value_assigned"]!=false||g["program_selected"]!=false||g["world_commitment"]!=false||!receipt_digest(&g,"proposal_sha256","")?{return Err("current grammar proposal source/inquiry mismatch".into())}
  out["grammar_runtime_replayed"]=json!(true);out["grammar_policy_currently_replayed"]=json!(g["grammar_sha256"].as_str().is_some_and(hash_ok)&&g["history_sha256"].as_str().is_some_and(hash_ok)&&g["candidates"].as_array().is_some_and(|x|!x.is_empty()));out["grammar_envelope_sha256"]=json!(sha(&g)?);out["grammar_receipt"]=g.clone();out["grammar_history_sha256"]=g["history_sha256"].clone();out["grammar_sha256"]=g["grammar_sha256"].clone();
  let mut blocked=BTreeMap::<String,Value>::new();let mut candidates=BTreeMap::<String,Value>::new();
  for b in g["blocked_alternatives"].as_array().ok_or("grammar blocked alternative bank absent")?{let id=b["candidate_id"].as_str().ok_or("blocked grammar candidate ID absent")?.to_owned();if blocked.insert(id.clone(),json!({"grammar_candidate_id":id,"grammar_blocked_alternative":b,"bridge_blocked_alternative":null})).is_some(){return Err("duplicate grammar blocked candidate ID".into())}}
  let cs=g["candidates"].as_array().ok_or("grammar candidate bank absent")?;if g["candidate_count"]!=cs.len(){return Err("grammar candidate count mismatch".into())}
  for c in cs{let gid=c["candidate_id"].as_str().ok_or("grammar candidate ID absent")?.to_owned();match make_candidate(&req,c,&g,&l,&sha(&l)?)?{Ok(candidate)=>{if g["status"]=="abstain_conflicting_teaching"{blocked.entry(gid.clone()).or_insert(json!({"grammar_candidate_id":gid,"grammar_blocked_alternative":null,"bridge_blocked_alternative":null}))["bridge_blocked_alternative"]=block("conflicting_acquired_grammar_teaching",c,json!(null));}else{let id=candidate["candidate_id"].as_str().ok_or("composed candidate ID absent")?.to_owned();if candidates.insert(id,candidate).is_some(){return Err("duplicate composed question candidate identity".into())}}},Err(b)=>{blocked.entry(gid.clone()).or_insert(json!({"grammar_candidate_id":gid,"grammar_blocked_alternative":null,"bridge_blocked_alternative":null}))["bridge_blocked_alternative"]=b;}}}
  out["candidate_count"]=json!(candidates.len());out["candidates"]=json!(candidates.into_values().collect::<Vec<_>>());out["blocked_alternative_count"]=json!(blocked.len());out["blocked_alternatives"]=json!(blocked.into_values().collect::<Vec<_>>());
  if out["candidate_count"]==0{out["status"]=json!(if out["blocked_alternative_count"].as_u64().unwrap_or(0)>0{"abstain_unresolved_or_blocked_question_scope"}else{"abstain_no_current_learned_question_candidate"})}
  else if out["candidate_count"]!=1||out["blocked_alternative_count"].as_u64().unwrap_or(0)>0||g["status"]!="syntax_candidate_requires_attestation"{out["status"]=json!("abstain_ambiguous_or_competing_acquired_question_scope")}
  else{out["status"]=json!("conditional_acquired_question_candidate_requires_attestation")}
  finish(out)
 }
 /// Read-only current combined replay. Refusals are verified as refusals,
 /// never false answers or human semantic truth. A changed grammar history,
 /// prior, procedure or source span invalidates the old current receipt.
 pub fn a9q_question_candidate_verify(&self,request:Value,claim:Value)->Res<Value>{
  if serde_json::to_vec(&claim)?.len()>MAX_RECEIPT_BYTES{return Err("question candidate receipt budget".into())}
  let exact=self.a9q_question_candidate_propose(request)?;if exact!=claim{return Err("exact current acquired question candidate receipt mismatch".into())}
  let candidate=exact["status"]=="conditional_acquired_question_candidate_requires_attestation";
  Ok(json!({"status":if candidate{"verified_exact_conditional_acquired_question_candidate"}else{"verified_exact_acquired_question_candidate_refusal"},"receipt_id":exact["receipt_id"],"request_sha256":exact["request_sha256"],"current_exact_replay":true,"refusal_is_not_false":!candidate,"human_scope_verified":false,"human_semantics_acquired":false,"world_commitment":false,"measurement_written":false,"graph_written":false}))
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 // Authored mock lexical/grammar/morphology envelopes only for bridge
 // structural mechanics. Not EWT data, learned grammar or runtime admission.
 fn ids_authored(n:usize)->Value{let d=(0..n).map(|i|raw_sha(&format!("a9q-authored-doc-{i}"))).collect::<Vec<_>>();let s=(0..n).map(|i|raw_sha(&format!("a9q-authored-sentence-{i}"))).collect::<Vec<_>>();json!({"document_ids":d,"sentence_ids":s,"occurrences":n})}
 fn r(lemma:&str,upos:&str,xpos:&str,feats:Value)->Value{json!({"lemma":lemma,"upos":upos,"xpos":xpos,"feats":feats})}
 fn q()->&'static str{"How\u{2003}many blue cubes are there?"}
 fn lattice_fixture(text:&str)->Value{
  let spec=vec![
   ("How",vec![r("how","ADV","WRB",json!({"PronType":"Int"})),r("how","ADV","WRB",json!({"PronType":"Rel"}))]),
   ("many",vec![r("many","ADJ","JJ",json!({"Degree":"Pos"}))]),
   ("blue",vec![r("blue","ADJ","JJ",json!({"Degree":"Pos"}))]),
   // Unknown exact plural in this authored fixture; only derived morphology
   // can contribute its typed noun reading, never an attested surface.
   ("cubes",vec![]),
   ("are",vec![r("be","VERB","VBP",json!({"Number":"Plur","Person":"3","VerbForm":"Fin","Mood":"Ind","Tense":"Pres"}))]),
   ("there",vec![r("there","PRON","EX",json!({"PronType":"Dem"})),r("there","ADV","RB",json!({"PronType":"Dem"}))]),
   ("?",vec![r("?","PUNCT",".",json!({}))])];
  let mut spans=Vec::new();let mut entries=Vec::new();let mut end=0;
  for(form,rr)in spec{let start=end+text[end..].find(form).unwrap();end=start+form.len();let span=json!({"start_byte":start,"end_byte":end,"surface":form});spans.push(span.clone());let mut entry=span;entry["observed_wrapper_paths"]=json!([]);entry["exact_readings"]=json!(rr.into_iter().map(|reading|json!({"form":form,"reading":reading,"support":ids_authored(2)})).collect::<Vec<_>>());entry["case_variant_readings"]=json!([]);entries.push(entry);}
  json!({"text":text,"status":"lexical_proposals","source_key":LEX,"source_artifact_sha256":raw_sha("a9q-authored-mock-prior"),"selected_path":null,"world_commitment":false,"orthographic_spans":spans,"span_lattice":entries})
 }
 fn mock_morph(surface:&str)->(Value,Value){
  let mut c=json!({"span":{"start_byte":0,"end_byte":surface.len(),"surface":surface},"reading":r("cube","NOUN","NNS",json!({"Number":"Plur"})),"provenance_kind":"derived_ewt_train_inflection_procedure","source_attested_exact_form":false,"procedure_evidence":[{"procedure_id":format!("morphq-rule-{}",raw_sha("a9q-authored-mock-inflection")),"operation":{"kind":"bounded_suffix_edit","remove_suffix":"","append_suffix":"s"},"guard_suffix":"","structural_specificity":0,"support":{"distinct_training_lemmas":2,"distinct_training_documents":2,"distinct_training_sentences":2,"source_records_sha256":raw_sha("a9q-authored-mock-rule-rows"),"document_ids_sha256":raw_sha("a9q-authored-mock-rule-docs"),"sentence_ids_sha256":raw_sha("a9q-authored-mock-rule-sentences")},"known_training_exceptions_sha256":raw_sha("a9q-authored-mock-rule-exceptions"),"deterministic_support_application_replay_verified":true,"universal_inflection_proven":false}],"wordnet_noun_candidates":[],"exact_ewt_readings":[],"source_artifact_sha256":raw_sha("a9q-authored-mock-prior"),"catalog_sha256":raw_sha("a9q-authored-mock-catalog"),"exact_forward_inverse_replay_verified":true,"sense_resolved":false,"human_semantics_acquired":false,"world_commitment":false});c["candidate_id"]=json!(format!("morphq-{}",sha(&c).unwrap()));
  let mut p=json!({"schema":MORPH_SCHEMA,"surface_sha256":raw_sha(surface),"status":"derived_noun_plural_candidate_requires_attestation","candidate_count":1,"candidates":[c],"withheld_candidates":[],"selected_candidate":null,"source_attested_exact_form":false,"world_commitment":false,"human_semantics_acquired":false});p["receipt_id"]=json!(format!("morphq-receipt-{}",sha(&p).unwrap()));
  let v=json!({"status":"verified_exact_derived_morphology_receipt","receipt_id":p["receipt_id"],"surface_sha256":p["surface_sha256"],"deterministic_source_replay_verified":true,"source_attested_exact_form":false,"world_commitment":false,"human_semantics_acquired":false});(p,v)
 }
 fn fixture()->(Request,Vec<Token>,Value){let req=Request{question:q().into(),grammar_inquiry_id:"a9q-authored-mock-question-inquiry".into()};let mut tokens=tokens_from_lattice(q(),&lattice_fixture(q())).unwrap().unwrap();let(p,v)=mock_morph("cubes");morphology_added(&mut tokens[3],p,v).unwrap();let l=grammar_lattice(&tokens).unwrap();(req,tokens,l)}
 fn mock_grammar(req:&Request,l:&Value,locative:bool,scope:&str)->(Value,Value){
  let roles=["operator","operator","attribute_modifier","restrictor_head","predicate","expletive","punctuation"];
  let selected=l["tokens"].as_array().unwrap().iter().enumerate().map(|(i,t)|{
   let readings=t["readings"].as_array().unwrap();let rd=if i==0{readings.iter().find(|r|r["feats"]["PronType"]=="Int").unwrap()}else if i==5{readings.iter().find(|r|r["xpos"]==if locative{"RB"}else{"EX"}).unwrap()}else{&readings[0]};
   json!({"index":i,"span":t["span"],"role":roles[i],"class":{"upos":rd["upos"],"xpos":rd["xpos"],"feats":rd["feats"]},"selected_lexical_reading":rd})
  }).collect::<Vec<_>>();
  let i=json!({"scope":scope,"visibility":"none","negation":"none","reference":"none","question_mode":"count","tokens":selected,"role_order":roles,"edges":[],"slot_bindings":[],"blocked_reasons":[],"scope_requires_attestation":true,"syntactic_tree_observed_from_teaching":true,"semantic_membership_assigned":false});
  let core=json!({"grammar_sha256":raw_sha("a9q-authored-mock-grammar-version"),"source_sha256":raw_sha(&req.question),"interpretation":i,"supporting_layout_ids":["a9q-authored-mock-layout"],"reusable_layout_ids":["a9q-authored-mock-layout"]});
  let c=json!({"candidate_id":format!("qgc-{}",sha(&core).unwrap()),"candidate_core":core,"interpretation":i,"supporting_layout_ids":["a9q-authored-mock-layout"],"reusable_layout_ids":["a9q-authored-mock-layout"],"reusable":true,"blocked_for_whole_scene":false,"scope_requires_attestation":true,"syntax_only":true,"source_kind":"authored_teaching","human_semantics_acquired":false,"numeric_value_assigned":false,"program_selected":false,"world_commitment":false});
  let mut g=json!({"schema":"idea-a9q-question-grammar-proposal-v1","id":req.grammar_inquiry_id,"source_sha256":raw_sha(&req.question),"history_sha256":raw_sha("a9q-authored-mock-grammar-history"),"grammar_sha256":raw_sha("a9q-authored-mock-grammar-version"),"status":"syntax_candidate_requires_attestation","candidates":[c.clone()],"candidate_count":1,"blocked_alternatives":[],"selected_candidate":null,"lexical_evidence_origin":"conditional_external_lexical_evidence","human_semantics_acquired":false,"numeric_value_assigned":false,"program_selected":false,"world_commitment":false});g["proposal_sha256"]=json!(sha(&g).unwrap());(g,c)
 }
 #[test]fn exact_source_spans_and_derived_not_observed_lexical_reading(){
  let(req,t,l)=fixture();assert_eq!(t.len(),7);assert_eq!(t[1].span.start_byte,6);assert_eq!(&req.question[t[3].span.start_byte..t[3].span.end_byte],"cubes");assert!(t[3].exact_observations.is_empty());assert_eq!(l["tokens"][3]["readings"][0]["lemma"],"cube");assert_eq!(l["tokens"][3]["readings"][0]["evidence"]["includes_derived_lexical_procedure"],true);assert_eq!(l["tokens"][3]["readings"][0]["evidence"]["source_attested_exact_form"],false);assert_eq!(l["tokens"][5]["readings"].as_array().unwrap().len(),2);assert_eq!(l["tokens"][0]["readings"].as_array().unwrap().len(),2);
  let mut broken=lattice_fixture(q());broken["orthographic_spans"][1]["start_byte"]=4.into();assert!(tokens_from_lattice(q(),&broken).is_err());
 }
 #[test]fn morphology_receipt_tampering_and_weak_observation_coverage(){
  let mut t=tokens_from_lattice(q(),&lattice_fixture(q())).unwrap().unwrap();let(mut p,mut v)=mock_morph("cubes");p["candidates"][0]["reading"]["upos"]=json!("VERB");p["candidates"][0].as_object_mut().unwrap().remove("candidate_id");let h=sha(&p["candidates"][0]).unwrap();p["candidates"][0]["candidate_id"]=json!(format!("morphq-{h}"));p.as_object_mut().unwrap().remove("receipt_id");p["receipt_id"]=json!(format!("morphq-receipt-{}",sha(&p).unwrap()));v["receipt_id"]=p["receipt_id"].clone();assert!(morphology_added(&mut t[3],p,v).is_err());
  let(p,mut v)=mock_morph("cubes");v["source_attested_exact_form"]=true.into();assert!(morphology_added(&mut t[3],p,v).is_err());
  let mut l=lattice_fixture(q());l["span_lattice"][3]["exact_readings"]=json!([{"form":"cubes","reading":r("cube","NOUN","NNS",json!({"Number":"Plur"})),"support":ids_authored(1)}]);let t=tokens_from_lattice(q(),&l).unwrap().unwrap();assert!(t[3].options.is_empty());assert_eq!(t[3].unadmitted_observations.len(),1);
 }
 #[test]fn conditional_typed_composition_and_blocked_scope_preserve_alternatives(){
  let(req,_t,l)=fixture();let(g,c)=mock_grammar(&req,&l,false,"whole_scene");let candidate=make_candidate(&req,&c,&g,&l,&sha(&l).unwrap()).unwrap().unwrap();let p=&candidate["projection"];assert_eq!(p["restrictor_attributes"],json!([{"kind":"shape","value":"cube"},{"kind":"color","value":"blue"}]));assert_eq!(p["derived_morphology_reading_count"],1);assert_eq!(p["unselected_scope_lexical_alternatives"].as_array().unwrap().len(),2);assert_eq!(p["interpretation_exhaustive"],false);assert_eq!(p["scope_requires_attestation"],true);assert_eq!(p["human_scope_verified"],false);assert_eq!(p["output_role"],"conditional_count_requested");assert_eq!(p["output_role_supplied_not_grounded"],true);assert_eq!(p["grammar_sha256"],g["grammar_sha256"]);assert_eq!(p["answer"],Value::Null);assert_eq!(candidate["candidate_selected"],false);
  let(g,c)=mock_grammar(&req,&l,true,"whole_scene");let b=make_candidate(&req,&c,&g,&l,&sha(&l).unwrap()).unwrap().unwrap_err();assert_eq!(b["reason"],"blocked_or_unresolved_scope_visibility_negation_reference");assert_eq!(b["details"][0]["source_lexical_scope_guard"],"locative");
  let(g,c)=mock_grammar(&req,&l,false,"unresolved");assert!(make_candidate(&req,&c,&g,&l,&sha(&l).unwrap()).unwrap().is_err());
  let(g,mut c)=mock_grammar(&req,&l,false,"whole_scene");c["interpretation"]["visibility"]=json!("explicit");c["candidate_core"]["interpretation"]=c["interpretation"].clone();c["candidate_id"]=json!(format!("qgc-{}",sha(&c["candidate_core"]).unwrap()));assert!(make_candidate(&req,&c,&g,&l,&sha(&l).unwrap()).unwrap().is_err());
 }
 fn reseal_mock(c:&mut Value){c["candidate_core"]["interpretation"]=c["interpretation"].clone();c["candidate_id"]=json!(format!("qgc-{}",sha(&c["candidate_core"]).unwrap()));}
 #[test]fn source_span_and_selected_provenance_tamper_no_partial_receipt(){
  let(req,_t,l)=fixture();let(g,mut c)=mock_grammar(&req,&l,false,"whole_scene");c["interpretation"]["tokens"][3]["selected_lexical_reading"]["lemma"]=json!("tower");reseal_mock(&mut c);assert!(make_candidate(&req,&c,&g,&l,&sha(&l).unwrap()).is_err());
  let(g,mut c)=mock_grammar(&req,&l,false,"whole_scene");c["interpretation"]["tokens"][3]["span"]["surface"]=json!("cubex");reseal_mock(&mut c);assert!(make_candidate(&req,&c,&g,&l,&sha(&l).unwrap()).is_err());
  let(g,mut c)=mock_grammar(&req,&l,false,"whole_scene");c["interpretation"]["tokens"][3]["selected_lexical_reading"]["evidence"]["source_attested_exact_form"]=true.into();reseal_mock(&mut c);assert!(make_candidate(&req,&c,&g,&l,&sha(&l).unwrap()).is_err());
  let mut v=base(&req,&sha(&req).unwrap());v["candidates"]=json!(["x".repeat(MAX_RECEIPT_BYTES)]);let r=finish(v).unwrap();assert_eq!(r["status"],"abstain_acquired_question_composition_budget");assert_eq!(r["candidate_count"],0);assert_eq!(r["candidates"],json!([]));assert_eq!(r["selected_candidate"],Value::Null);
  let mut x=serde_json::to_value(req).unwrap();x["truth"]=true.into();assert!(serde_json::from_value::<Request>(x).is_err());
 }
}
