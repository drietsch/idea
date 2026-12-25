//! A9j grounded-language evidence bridge. This module deliberately does not
//! infer a quantifier family from its spelling or consume supplied formulas.
//! It captures exact source-backed syntactic alternatives and separately
//! caller-attested finite-world linguistic judgments. No human meaning or
//! truth is established merely by a persisted judgment or exact replay.
use super::{Book, Record, Res, Store, rec, sha};
use serde::{Deserialize, Serialize};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const SCHEMA:&str="idea-grounded-operator-evidence-v1";
const SYNTAX_SOURCE:&str="source:ewt-syntax-a7";
const LEX_SOURCE:&str="source:ewt-lexicon-a7b";
const NAMESPACE:&str="grounded-operator:";
const MAX_EVIDENCE:usize=512;
const MAX_INPUT:usize=1024;
fn hash(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn valid_id(x:&str)->Res<()>{
    if x.is_empty()||x.len()>80||!x.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'-'|b'_'|b'.')){
        return Err("expected 1–80 ASCII alphanumeric/dot/dash/underscore ID".into())
    }Ok(())
}
fn digest_id(x:&str,prefix:&str)->bool{
    x.strip_prefix(prefix).is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)))
}
fn root_key(id:&str)->String{format!("{NAMESPACE}{id}")}
fn event_key(id:&str,measurement:&str)->String{format!("{}:evidence:{measurement}",root_key(id))}
fn span_ok(text:&str,s:&Value)->bool{
    let (Some(a),Some(b),Some(t))=(s["start_byte"].as_u64(),s["end_byte"].as_u64(),s["surface"].as_str())else{return false};
    let (Ok(a),Ok(b))=(usize::try_from(a),usize::try_from(b))else{return false};
    a<b&&text.get(a..b)==Some(t)
}
fn reading_at<'a>(lex:&'a[Value],span:&Value)->Res<&'a Value>{
    let mut i=lex.iter().filter(|x|x["span"]==*span);
    let r=i.next().ok_or("missing exact lexical evidence")?;
    if i.next().is_some()||r["source"]!=LEX_SOURCE||r["sense_resolved"]!=false||
        r["support"]["document_count"].as_u64().unwrap_or(0)<2{
        return Err("non-unique or unverified lexical evidence projection".into())
    }Ok(r)
}
fn shape(r:&Value)->Res<Value>{
    let upos=r["syntax_class"]["upos"].as_str().ok_or("missing syntax class")?;
    if r["syntax_class"]["morph"].as_object().is_none(){return Err("missing morphology".into())}
    Ok(json!({"upos":upos,"morph":r["syntax_class"]["morph"]}))
}
fn lemma(r:&Value)->Res<&str>{r["reading"]["lemma"].as_str().ok_or("missing lexical lemma".into())}
fn has_edge(sp:&Value,child:&Value,head:&Value,rel:&str)->bool{
    sp["dependency_candidates"].as_array().is_some_and(|xs|xs.iter().any(|e|e["child"]==*child&&e["head"]==*head&&e["dependency"]==rel))
}
/// Extract only acquired-source projections from the existing deliberately
/// narrow A9e layout. In particular canonical_formula, symbol_readings and
/// operator_contract are never read by this function or used as a reward.
fn extract(text:&str,c:&Value,pins:&Value)->Res<Value>{
    if c["all_lexical_readings_reusable"]!=true||c["sense_resolved"]!=false||
        c["semantic_correctness_verified"]!=false||c["world_commitment"]!=false||
        c["syntax_evidence"]["syntax_only"]!=true||c["syntax_evidence"]["joint_dependency_instance_verified"]!=false||
        c["syntax_evidence"]["compositional_pattern_proposal"]!=true{
        return Err("non-admitted syntax projection".into())
    }
    let sp=&c["span_map"];
    for field in ["operator","restrictor_head","restrictor_phrase","copula","predicate_head","predicate_phrase"]{
        if !span_ok(text,&sp[field]){return Err(format!("invalid exact source span {field}").into())}
    }
    for field in ["negative_cue","terminal_punctuation"]{
        if !sp[field].is_null()&&!span_ok(text,&sp[field]){return Err(format!("invalid optional source span {field}").into())}
    }
    let lex=c["lexical_evidence"].as_array().ok_or("missing lexical evidence")?;
    if lex.is_empty()||lex.iter().any(|r|!span_ok(text,&r["span"])||r["source"]!=LEX_SOURCE||
        r["support"]["document_count"].as_u64().unwrap_or(0)<2||r["sense_resolved"]!=false){
        return Err("unreusable or invalid lexical span evidence".into())
    }
    let op=reading_at(lex,&sp["operator"])?;
    let rh=reading_at(lex,&sp["restrictor_head"])?;
    let cop=reading_at(lex,&sp["copula"])?;
    let ph=reading_at(lex,&sp["predicate_head"])?;
    if op["reading"]["upos"]!="DET"||rh["reading"]["upos"]!="NOUN"||cop["reading"]["upos"]!="AUX"||ph["reading"]["upos"]!="NOUN"||
        !has_edge(sp,&sp["operator"],&sp["restrictor_head"],"det")||
        !has_edge(sp,&sp["restrictor_head"],&sp["predicate_head"],"nsubj")||
        !has_edge(sp,&sp["copula"],&sp["predicate_head"],"cop"){
        return Err("unsupported syntactic argument projection".into())
    }
    let neg=if sp["negative_cue"].is_null(){Value::Null}else{
        let r=reading_at(lex,&sp["negative_cue"])?;
        if !has_edge(sp,&sp["negative_cue"],&sp["predicate_head"],"advmod"){return Err("missing projected negative attachment".into())}
        json!({"lemma":lemma(r)?,"shape":shape(r)?,"attachment":"predicate_advmod"})
    };
    let det:Vec<_>=sp["dependency_candidates"].as_array().ok_or("missing exact dependency candidates")?.iter()
        .filter(|e|e["dependency"]=="det"&&e["head"]==sp["predicate_head"]).collect();
    if det.len()>1{return Err("ambiguous complement determiner".into())}
    let article=if let Some(e)=det.first(){
        let r=reading_at(lex,&e["child"])?;
        json!({"lemma":lemma(r)?,"shape":shape(r)?})
    }else{Value::Null};
    // The construction is scoped to the syntactic/morphological shape and
    // operator lexical form. Noun lemmas and raw source text are not in the
    // construction key. This is not a resolved sense or general grammar.
    let construction=json!({
        "schema":"idea-grounded-operator-construction-v1",
        "projection":"a9e_bounded_copular_syntax_only",
        "operator_lemma":lemma(op)?,"operator":shape(op)?,
        "restrictor":shape(rh)?,"copula_lemma":lemma(cop)?,"copula":shape(cop)?,
        "predicate":shape(ph)?,"predicate_determiner":article,"negative_cue":neg,
        "roles":{"restrictor":"determiner_modified_subject_noun","scope":"copular_predicate_noun_positive_membership"},
        "acquired_source_pins":pins,
        "interpretation_exhaustive":false,"semantic_contract_supplied":false
    });
    let cid=format!("gop-{}",sha(&construction)?);
    let identity=json!({"source_sha256":hash(text),"construction_id":cid,
        "span_map":sp,"lexical_evidence":lex,"syntax_evidence":c["syntax_evidence"]});
    let id=format!("goc-{}",sha(&identity)?);
    Ok(json!({
        "candidate_id":id,"construction_id":cid,"construction":construction,
        "projection":identity,"source_backed_syntax_only":true,
        "candidate_selected":false,"semantic_family":null,"world_commitment":false
    }))
}
fn proposals(text:&str,compilation:&Value)->Res<Value>{
    let mut out=json!({
        "schema":"idea-grounded-operator-proposals-v1","source_sha256":hash(text),
        "status":"abstain_unsupported_syntax","candidates":[],"candidate_count":0,
        "selected_candidate":null,"explicit_candidate_selection_required":true,
        "source_projection_origin":"A9e bounded supplied copular layout with acquired EWT lexical/dependency support; no supplied formula used",
        "semantic_family_selected":false,"human_semantics_acquired":false,
        "interpretation_exhaustive":false,"raw_text_persisted":false,"world_commitment":false
    });
    if text.is_empty()||text.len()>MAX_INPUT{
        out["status"]=json!("abstain_resource_limit");return Ok(out)
    }
    let sentences=compilation["conclusion_candidates"].as_array().ok_or("invalid compiler envelope")?;
    if sentences.len()!=1||sentences[0]["source_sha256"]!=hash(text){return Err("source projection mismatch".into())}
    let s=&sentences[0];
    out["source_diagnostic"]=json!({"status":s["status"],"reason":s["reason"]});
    // A9e's syntax envelope differs from general English and may reject many
    // constructions. Even when it admits one, all syntax alternatives survive.
    if s["status"]!="controlled_candidate"{return Ok(out)}
    let pins=&compilation["source_pins"];
    if pins["syntax"]["source"]!=SYNTAX_SOURCE||pins["lexical"]["source"]!=LEX_SOURCE{return Err("missing exact source pins".into())}
    let candidates=s["candidates"].as_array().ok_or("missing complete source projections")?;
    let mut accepted=BTreeMap::new();
    for c in candidates{
        let c=extract(text,c,pins)?;
        let id=c["candidate_id"].as_str().ok_or("missing ID")?.to_owned();
        if let Some(old)=accepted.insert(id,c.clone()) { if old!=c{return Err("candidate hash collision".into())} }
    }
    if accepted.is_empty(){return Ok(out)}
    let n=accepted.len();
    let distinct=accepted.values().filter_map(|x|x["construction_id"].as_str()).collect::<BTreeSet<_>>().len();
    out["status"]=json!("syntactic_candidates_require_attestation");
    out["candidate_count"]=json!(n);
    out["distinct_construction_count"]=json!(distinct);
    out["candidates"]=json!(accepted.into_values().collect::<Vec<_>>());
    Ok(out)
}
#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct World{universe:Vec<String>,restrictor:Vec<String>,scope:Vec<String>,complete_membership:bool}
impl World{
    fn normalize(mut self)->Res<Self>{
        if !self.complete_membership||self.universe.is_empty()||self.universe.len()>4||self.restrictor.len()>self.universe.len()||self.scope.len()>self.universe.len(){return Err("complete finite world of size 1–4 required".into())}
        for v in [&mut self.universe,&mut self.restrictor,&mut self.scope]{
            for id in v.iter(){valid_id(id)?;}v.sort();
            if v.windows(2).any(|w|w[0]==w[1]){return Err("duplicate world membership".into())}
        }
        if self.restrictor.iter().chain(&self.scope).any(|x|self.universe.binary_search(x).is_err()){return Err("membership outside universe".into())}
        Ok(self)
    }
    fn signature(&self)->[usize;4]{
        let mut a=[0;4];for x in &self.universe{
            a[2*usize::from(self.restrictor.binary_search(x).is_ok())+usize::from(self.scope.binary_search(x).is_ok())]+=1;
        }a
    }
}
#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Attestation{
    source_id:String,measurement_id:String,
    source_kind:String,
    interpretation_attested:bool,
    exact_raw_construction_attested:bool,
    restrictor_scope_membership_attested:bool,
    complete_world_attested:bool,
}
impl Attestation{
    fn validate(&self)->Res<()>{
        valid_id(&self.source_id)?;valid_id(&self.measurement_id)?;
        if !matches!(self.source_kind.as_str(),"caller_attested_human_language_judgment"|"caller_attested_grounded_language_observation"|"authored_development_control")||
            !self.interpretation_attested||!self.exact_raw_construction_attested||!self.restrictor_scope_membership_attested||!self.complete_world_attested{
            return Err("explicit raw interpretation, finite set role/world and source attestation required".into())
        }Ok(())
    }
}
#[derive(Clone,Debug,Deserialize)]
#[serde(deny_unknown_fields)]
struct Request{
    sentence:String,candidate_id:String,world:World,judgment:Option<bool>,attestation:Attestation,
    #[serde(default)] persist_attested_evidence:bool,
    #[serde(default)] supersedes_measurement_id:Option<String>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields)]
struct Evidence{
    schema:String,construction_id:String,candidate_id:String,source_sha256:String,
    projection_sha256:String,world:World,judgment:Option<bool>,attestation:Attestation,
    supersedes_measurement_id:Option<String>,
    raw_text_persisted:bool,judgment_truth_verified:bool,human_semantics_acquired:bool,
    world_commitment:bool,
}
impl Evidence{
    fn validate(&self)->Res<()>{
        if self.schema!=SCHEMA||!digest_id(&self.construction_id,"gop-")||!digest_id(&self.candidate_id,"goc-")||
            !digest_id(&self.source_sha256,"")||!digest_id(&self.projection_sha256,"")||
            self.raw_text_persisted||self.judgment_truth_verified||self.human_semantics_acquired||self.world_commitment||
            self.world.clone().normalize()?!=self.world{return Err("stored grounded evidence contract mismatch".into())}
        self.attestation.validate()?;
        if let Some(old)=&self.supersedes_measurement_id{valid_id(old)?;if old==&self.attestation.measurement_id{return Err("measurement cannot supersede itself".into())}}
        Ok(())
    }
}
fn root_record(construction:&Value)->Res<Record>{
    if construction["schema"]!="idea-grounded-operator-construction-v1"||
        construction["semantic_contract_supplied"]!=false||construction["interpretation_exhaustive"]!=false{
        return Err("invalid syntactic construction".into())
    }
    Ok(rec("IdeaGroundedOperatorConstruction",json!({
        "construction":construction,"construction_id":format!("gop-{}",sha(construction)?),
        "source_attestations_caller_declared":true,"raw_text_persisted":false,
        "human_semantics_acquired":false,"binding_activated":false,"world_commitment":false
    }),&[("GROUNDED_SYNTAX_SOURCE",SYNTAX_SOURCE),("GROUNDED_LEXICAL_SOURCE",LEX_SOURCE)]))
}
fn evidence_record(e:&Evidence)->Res<Record>{
    e.validate()?;
    let mut r=rec("IdeaGroundedOperatorEvidence",json!({
        "evidence":e,"evidence_sha256":sha(e)?,
        "raw_replay_requires_original_text":true
    }),&[("GROUNDED_CONSTRUCTION",&root_key(&e.construction_id))]);
    if let Some(old)=&e.supersedes_measurement_id{r.links.insert("SUPERSEDES_GROUNDED_MEASUREMENT".into(),event_key(&e.construction_id,old));}
    Ok(r)
}
fn preparation(req:&Request,p:&Value)->Res<(Evidence,Value)>{
    if !digest_id(&req.candidate_id,"goc-"){return Err("choose exact candidate ID".into())}
    req.attestation.validate()?;
    if p["status"]!="syntactic_candidates_require_attestation"||p["source_sha256"]!=hash(&req.sentence){return Err("no source-backed syntactic candidate".into())}
    let c=p["candidates"].as_array().ok_or("missing candidate set")?.iter().find(|c|c["candidate_id"]==req.candidate_id).ok_or("stale or foreign candidate")?;
    let cid=c["construction_id"].as_str().ok_or("missing construction ID")?.to_owned();
    let e=Evidence{schema:SCHEMA.into(),construction_id:cid,candidate_id:req.candidate_id.clone(),source_sha256:hash(&req.sentence),
        projection_sha256:sha(&c["projection"])?,world:req.world.clone().normalize()?,judgment:req.judgment,
        attestation:req.attestation.clone(),supersedes_measurement_id:req.supersedes_measurement_id.clone(),raw_text_persisted:false,judgment_truth_verified:false,human_semantics_acquired:false,world_commitment:false};
    e.validate()?;
    Ok((e,c["construction"].clone()))
}
fn parse_request(request:Value)->Res<Request>{
    if request.get("judgment").is_none(){return Err("explicit true, false or null judgment required".into())}
    Ok(serde_json::from_value(request)?)
}
fn correction_consistent(e:&Evidence,old:&Evidence)->bool{
    e.construction_id==old.construction_id&&e.source_sha256==old.source_sha256&&e.candidate_id==old.candidate_id&&
    e.projection_sha256==old.projection_sha256&&e.world==old.world&&
    e.attestation.source_id==old.attestation.source_id&&e.attestation.source_kind==old.attestation.source_kind&&
    e.supersedes_measurement_id.as_deref()==Some(old.attestation.measurement_id.as_str())
}
fn prepared_receipt(e:&Evidence,construction:&Value)->Res<Value>{
    let digest=sha(e)?;
    Ok(json!({"schema":"idea-grounded-operator-prepared-v1","status":"exact_syntax_and_attestation_prepared",
        "construction":construction,"evidence":e,"evidence_sha256":digest,
        "grounded_measurement_id":format!("ge-{digest}"),
        "caller_source_identity_independently_verified":false,"judgment_truth_verified":false,
        "human_semantics_acquired":false,"binding_activated":false,
        "raw_text_persisted":false,"world_commitment":false
    }))
}
impl Store{
    pub fn grounded_operator_propose(&self,sentence:&str)->Res<Value>{
        if sentence.is_empty()||sentence.len()>MAX_INPUT{return proposals(sentence,&Value::Null)}
        let c=self.a9e_logic_propose(sentence)?;
        // Do not infer the operational program from the supplied formula.
        proposals(sentence,&c["compilation"])
    }
    /// Keep the ordinary copular proposal unchanged. An explicitly selected
    /// structured-scene candidate may be replayed only when no copular
    /// candidate was admitted and exactly one structured reading survives.
    /// A separately verified scene receipt is required for scene provenance;
    /// this helper alone does not establish membership or empirical truth.
    pub(super) fn grounded_operator_propose_for_candidate(&self,sentence:&str,id:&str)->Res<Value>{
        let ordinary=self.grounded_operator_propose(sentence)?;
        if ordinary["candidates"].as_array().is_some_and(|xs|!xs.is_empty()) || !digest_id(id,"goc-"){return Ok(ordinary)}
        let scene=self.structured_scene_propose(sentence,"nlvr_v1")?;
        if scene["candidates"].as_array().is_some_and(|xs|xs.len()==1&&xs[0]["candidate_id"]==id){return Ok(scene)}
        Ok(ordinary)
    }
    pub fn grounded_operator_prepare(&self,request:Value)->Res<Value>{
        let r=parse_request(request)?;
        let p=self.grounded_operator_propose_for_candidate(&r.sentence,&r.candidate_id)?;
        let (e,c)=preparation(&r,&p)?;
        prepared_receipt(&e,&c)
    }
    pub fn grounded_operator_verify(&self,request:Value,receipt:Value)->Res<Value>{
        let mut expected=self.grounded_operator_prepare(request)?;
        let stored=receipt["status"]=="caller_attested_evidence_recorded";
        if stored{
            let e:Evidence=serde_json::from_value(expected["evidence"].clone())?;
            let k=event_key(&e.construction_id,&e.attestation.measurement_id);
            let r=self.book.get(&k).ok_or("missing stored evidence receipt")?;
            if *r!=evidence_record(&e)?{return Err("stored grounded evidence replay mismatch".into())}
            expected["status"]=json!("caller_attested_evidence_recorded");
            expected["stored_record_key"]=json!(k);
        }
        if expected!=receipt{return Err("grounded operator evidence exact replay mismatch".into())}
        Ok(json!({"status":"verified_exact_projection_and_attestation_replay","evidence_sha256":receipt["evidence_sha256"],
            "persisted_record_replayed":stored,
            "judgment_truth_verified":false,"human_semantics_acquired":false,"binding_activated":false,"world_commitment":false}))
    }
    pub fn grounded_operator_record(&mut self,request:Value)->Res<Value>{
        let r=parse_request(request)?;
        if !r.persist_attested_evidence{return Err("explicit persistent evidence permission required".into())}
        let p=self.grounded_operator_propose_for_candidate(&r.sentence,&r.candidate_id)?;
        let (e,c)=preparation(&r,&p)?;
        self.grounded_record_checked(e,c)
    }
    // Internal only: callers must first replay the raw syntax and explicitly
    // authorize persistence; this avoids repeating an expensive source lookup
    // within the same Store operation.
    fn grounded_record_checked(&mut self,e:Evidence,c:Value)->Res<Value>{
        let rk=root_key(&e.construction_id);
        let ek=event_key(&e.construction_id,&e.attestation.measurement_id);
        let existing=self.book.keys().filter(|k|k.starts_with(&format!("{rk}:evidence:"))).count();
        if !self.book.contains_key(&ek)&&existing>=MAX_EVIDENCE{return Err("grounding evidence budget exhausted".into())}
        if let Some(old)=self.book.get(&ek){if *old!=evidence_record(&e)?{return Err("immutable measurement ID already used".into())}}
        if let Some(old_id)=&e.supersedes_measurement_id{
            let target=self.book.get(&event_key(&e.construction_id,old_id)).ok_or("correction target does not exist")?;
            let old:Evidence=serde_json::from_value(target.value["evidence"].clone())?;
            if *target!=evidence_record(&old)?||!correction_consistent(&e,&old){return Err("correction must attest same source, raw reading and complete world".into())}
            for (k,v) in self.book.iter().filter(|(k,_)|k.starts_with(&format!("{rk}:evidence:"))&&*k!=&ek){
                if v.value["evidence"]["supersedes_measurement_id"]==*old_id{return Err(format!("measurement already superseded by {k}").into())}
            }
        }
        // Transactionally append construction and exact evidence, With no raw
        // text or noun lemma retained. Source attestation itself is not truth.
        self.append(Book::from([(rk,root_record(&c)?),(ek.clone(),evidence_record(&e)?)]))?;
        let mut out=prepared_receipt(&e,&c)?;
        out["status"]=json!("caller_attested_evidence_recorded");
        out["stored_record_key"]=json!(ek);
        Ok(out)
    }
    pub fn grounded_operator_status(&self,id:&str)->Res<Value>{
        if !digest_id(id,"gop-"){return Err("invalid construction ID".into())}
        let rk=root_key(id);
        let root=self.book.get(&rk).ok_or("unknown grounded construction")?;
        let c=&root.value["construction"];
        if *root!=root_record(c)?||root.value["construction_id"]!=id{return Err("stored construction integrity mismatch".into())}
        let prefix=format!("{rk}:evidence:");
        let mut entries=BTreeMap::<String,Evidence>::new();
        let mut superseded=BTreeMap::<String,String>::new();
        for (k,v) in self.book.iter().filter(|(k,_)|k.starts_with(&prefix)){
            let e:Evidence=serde_json::from_value(v.value["evidence"].clone())?;
            if *v!=evidence_record(&e)?||e.construction_id!=id||*k!=event_key(id,&e.attestation.measurement_id){return Err("grounding evidence record integrity mismatch".into())}
            if entries.len()>=MAX_EVIDENCE{return Err("grounding evidence budget exhausted".into())}
            if let Some(old)=&e.supersedes_measurement_id{
                if superseded.insert(old.clone(),e.attestation.measurement_id.clone()).is_some(){return Err("duplicate supersession".into())}
            }
            entries.insert(e.attestation.measurement_id.clone(),e);
        }
        for (old,new) in &superseded{
            let e=entries.get(new).ok_or("missing correction measurement")?;
            let v=entries.get(old).ok_or("missing superseded measurement")?;
            if !correction_consistent(e,v){return Err("stored correction integrity mismatch".into())}
            let mut cursor=new;let mut seen=BTreeSet::<String>::new();
            while let Some(next)=superseded.get(cursor){
                if !seen.insert(cursor.clone()){return Err("cyclic correction history".into())}
                cursor=next;
            }
        }
        let mut items=Vec::new();
        let mut signatures=BTreeMap::<[usize;4],(Vec<String>,Vec<String>,Vec<String>)>::new();
        let mut declared_sources=BTreeSet::new();
        let mut nondev=0usize;
        for (m,e) in &entries{
            let inactive=superseded.contains_key(m);
            if !inactive{
                declared_sources.insert(e.attestation.source_id.clone());
                if e.attestation.source_kind!="authored_development_control"{nondev+=1}
                let x=signatures.entry(e.world.signature()).or_default();
                match e.judgment{Some(true)=>x.0.push(m.clone()),Some(false)=>x.1.push(m.clone()),None=>x.2.push(m.clone())}
            }
            items.push(json!({"record_key":event_key(id,m),"evidence":e,"evidence_sha256":sha(e)?,
                "superseded_by":superseded.get(m),"active":!inactive}));
        }
        let conflicts:Vec<_>=signatures.into_iter().filter(|(_,x)|!x.0.is_empty()&&!x.1.is_empty()).map(|(s,x)|json!({
            "abstract_membership_counts":s,"declared_true_measurements":x.0,"declared_false_measurements":x.1,
            "unknown_measurements":x.2,"status":"potential_context_or_judgment_conflict"
        })).collect();
        Ok(json!({"schema":"idea-grounded-operator-status-v1","construction_id":id,"construction":c,
            "status":if conflicts.is_empty(){"evidence_collected_no_binding"}else{"conflicting_declared_judgments_no_binding"},
            "record_count":items.len(),"active_record_count":items.len()-superseded.len(),"declared_non_development_judgment_count":nondev,"declared_source_ids":declared_sources,
            "evidence":items,"potential_conflicts":conflicts,"stored_record_integrity_verified":true,
            "raw_replay_requires_original_text":true,"source_identity_independently_verified":false,
            "human_semantics_acquired":false,"binding_activated":false,"world_commitment":false
        }))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn world()->World{World{universe:vec!["b".into(),"a".into()],restrictor:vec!["a".into()],scope:vec!["b".into()],complete_membership:true}}
    fn attestation()->Attestation{Attestation{source_id:"authored-root".into(),measurement_id:"m1".into(),source_kind:"authored_development_control".into(),
        interpretation_attested:true,exact_raw_construction_attested:true,restrictor_scope_membership_attested:true,complete_world_attested:true}}
    #[test]fn complete_world_and_attestation_fail_closed(){
        assert_eq!(world().normalize().unwrap().universe,vec!["a","b"]);
        let mut w=world();w.scope.push("c".into());assert!(w.normalize().is_err());
        let mut w=world();w.complete_membership=false;assert!(w.normalize().is_err());
        let mut a=attestation();a.source_kind="controlled_simulator".into();assert!(a.validate().is_err());
        let mut a=attestation();a.interpretation_attested=false;assert!(a.validate().is_err());
    }
    #[test]fn membership_renaming_does_not_hide_potential_conflict(){
        let w=world().normalize().unwrap();
        let a=World{universe:vec!["new-a".into(),"new-b".into()],restrictor:vec!["new-b".into()],scope:vec!["new-a".into()],complete_membership:true};
        assert_eq!(w.signature(),a.normalize().unwrap().signature());
    }
    #[test]fn exact_source_spans_and_stale_candidates(){
        let text="é a";
        assert!(span_ok(text,&json!({"start_byte":0,"end_byte":2,"surface":"é"})));
        assert!(!span_ok(text,&json!({"start_byte":0,"end_byte":1,"surface":"é"})));
        let r=Request{sentence:text.into(),candidate_id:format!("goc-{}","a".repeat(64)),
            world:world(),judgment:Some(true),attestation:attestation(),persist_attested_evidence:false,supersedes_measurement_id:None};
        assert!(preparation(&r,&json!({"status":"syntactic_candidates_require_attestation","source_sha256":hash(text),"candidates":[]})).is_err());
    }
}

#[path = "a9_grounded_procedural.rs"]
mod procedural_bridge;
