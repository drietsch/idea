//! R2: raw UTF-8 lexical alternative lattice. No best path, sense, role or
//! world proposition is selected. Exact EWT observations, case variants,
//! weak evidence, wrapper analyses and A9q procedural derivations are kept
//! distinct. This is a read-only candidate interface, not a language model.
use super::{Res,Store};
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const SCHEMA:&str="idea-a9r-raw-lexical-lattice-v1";
const MAX_BYTES:usize=1024;
const MAX_ORTHOGRAPHIC:usize=64;
const MAX_EDGES:usize=256;
// The registered EWT lookup enumerates merged contiguous spans up to 12
// orthographic units. Reject longer contiguous runs rather than silently
// claiming this lattice enumerates all longer lexical edges.
const UPSTREAM_MAX_MERGE_UNITS:usize=12;
const MAX_ALTERNATIVES:usize=2048;
const MAX_MORPHOLOGY_SURFACES:usize=16;
// Keep every successful receipt replayable through the app’s 4 MiB
// stdio/HTTP request body cap, reserving room for text and envelope.
const MAX_RECEIPT_BYTES:usize=3*1024*1024;
const EWT:&str="UniversalDependencies/UD_English-EWT";
const COMMIT:&str="b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c";

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct A9rReading {
    pub(super) id:String,
    pub(super) start:usize,
    pub(super) end:usize,
    pub(super) surface:String,
    pub(super) lemma:String,
    pub(super) lemma_sha256:String,
    pub(super) upos:String,
    pub(super) xpos:String,
    pub(super) feats:BTreeMap<String,String>,
    pub(super) provenance:String,
    pub(super) admitted:bool,
    pub(super) source_attested_exact_form:bool,
    pub(super) evidence:Value,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct A9rToken {
    pub(super) start:usize,
    pub(super) end:usize,
    pub(super) text:String,
    pub(super) kind:String,
    pub(super) orthographic:bool,
    pub(super) readings:Vec<A9rReading>,
    pub(super) wrappers:Vec<Value>,
    pub(super) morphology:Value,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct A9rLattice {
    pub(super) schema:String,
    pub(super) status:String,
    pub(super) text_sha256:String,
    pub(super) source_artifact_sha256:Option<String>,
    pub(super) tokens:Vec<A9rToken>,
    pub(super) diagnostics:Vec<Value>,
    pub(super) receipt_id:String,
    pub(super) classic_weights:bool,
    pub(super) human_semantics_acquired:bool,
    pub(super) world_commitment:bool,
}

fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn sha(v:&Value)->Res<String>{Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(v)?)))}
fn id_without(v:&impl Serialize,field:&str,prefix:&str)->Res<String>{
    let mut v=serde_json::to_value(v)?;
    v.as_object_mut().ok_or("lattice ID requires object")?.remove(field);
    Ok(format!("{prefix}{}",sha(&v)?))
}
fn digest_ok(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
fn str_field<'a>(v:&'a Value,k:&str)->Res<&'a str>{v[k].as_str().ok_or_else(||format!("missing lexical string: {k}").into())}
fn arr<'a>(v:&'a Value,k:&str)->Res<&'a Vec<Value>>{v[k].as_array().ok_or_else(||format!("missing lexical array: {k}").into())}
fn usize_field(v:&Value,k:&str)->Res<usize>{Ok(v[k].as_u64().ok_or_else(||format!("missing lexical integer: {k}"))?.try_into()?)}
fn source_support(v:&Value)->Res<usize>{
    let d=arr(v,"document_ids")?;let s=arr(v,"sentence_ids")?;
    let valid=|a:&[Value]| a.iter().all(|x|x.as_str().is_some_and(digest_ok))&&a.windows(2).all(|p|p[0].as_str()<p[1].as_str());
    if d.is_empty()||d.len()>s.len()||s.len()>usize_field(v,"occurrences")?||!valid(d)||!valid(s){return Err("invalid exact lexical source support".into())}
    Ok(d.len())
}
fn is_punctuation(c:char)->bool{c.is_ascii_punctuation()&&!matches!(c,'$'|'+'|'='|'<'|'>'|'^'|'`'|'~'|'|'|'\\'|'@')||matches!(c,'‘'|'’'|'“'|'”'|'–'|'—'|'…'|'«'|'»'|'¡'|'¿'|'·'|'。'|'、'|'；'|'：'|'！'|'？'|'（'|'）'|'【'|'】')}
/// Classifies raw edge shape without discarding any non-whitespace byte.
pub(super) fn a9r_token_kind(s:&str)->String{
    if s.chars().any(|c|c.is_alphanumeric())&&s.chars().all(|c|c.is_alphanumeric()||matches!(c,'-'|'\''|'’')){"word"}
    else if !s.is_empty()&&s.chars().all(is_punctuation){"punctuation"}
    else if s.chars().all(|c|!c.is_alphanumeric()&&!c.is_whitespace()){"symbol"}
    else{"mixed"}.into()
}
fn span(text:&str,v:&Value)->Res<(usize,usize,String)>{
    let a=usize_field(v,"start_byte")?;let b=usize_field(v,"end_byte")?;let s=str_field(v,"surface")?;
    if a>=b||text.get(a..b)!=Some(s)||s.chars().any(char::is_whitespace){return Err("lexical span not an exact nonwhitespace UTF-8 substring".into())}
    Ok((a,b,s.into()))
}
fn validate_base(text:&str,orth:&BTreeSet<(usize,usize)>)->Res<()>{
    let mut cursor=0;
    for &(a,b) in orth{
        if a<cursor||!text.get(cursor..a).is_some_and(|s|s.chars().all(char::is_whitespace))||!text.get(a..b).is_some_and(|s|!s.is_empty()&&!s.chars().any(char::is_whitespace)){
            return Err("orthographic lexical spans do not exactly cover nonwhitespace input".into())
        }cursor=b;
    }
    if !text.get(cursor..).is_some_and(|s|s.chars().all(char::is_whitespace)){return Err("orthographic lattice omitted trailing raw input".into())}
    Ok(())
}
fn reading(start:usize,end:usize,surface:&str,r:&Value,provenance:&str,admitted:bool,source_attested_exact_form:bool,evidence:Value)->Res<A9rReading>{
    let lemma=str_field(r,"lemma")?.to_owned();
    let mut out=A9rReading{id:String::new(),start,end,surface:surface.into(),lemma_sha256:raw_sha(&lemma),lemma,
        upos:str_field(r,"upos")?.into(),xpos:str_field(r,"xpos")?.into(),feats:serde_json::from_value(r["feats"].clone())?,
        provenance:provenance.into(),admitted,source_attested_exact_form,evidence};
    out.id=id_without(&out,"id","a9r-read-")?;Ok(out)
}
fn observed(start:usize,end:usize,surface:&str,r:&Value,artifact:&str,exact:bool)->Res<A9rReading>{
    let form=str_field(r,"form")?;
    if (exact&&form!=surface)||(!exact&&(form==surface||form.to_lowercase()!=surface.to_lowercase())){return Err("lexical observed surface relation mismatch".into())}
    let support=source_support(&r["support"])?;
    reading(start,end,surface,&r["reading"],if exact{"ewt_exact_observation"}else{"ewt_case_variant_observation"},support>=2,exact,
        json!({"source":EWT,"source_commit":COMMIT,"split":"train","source_artifact_sha256":artifact,"source_record_sha256":sha(r)?,"source_record":r,"document_count":support}))
}
fn wrapper(start:usize,end:usize,surface:&str,r:&Value,artifact:&str)->Res<Value>{
    let form=str_field(r,"form")?;
    if form.to_lowercase()!=surface.to_lowercase(){return Err("wrapper case relation mismatch".into())}
    let support=source_support(&r["support"])?;
    let src=arr(r,"components")?;
    if src.len()<2{return Err("invalid lexical wrapper path".into())}
    let joined=src.iter().map(|x|str_field(x,"form")).collect::<Res<String>>()?;
    // Even exact wrapper-form evidence may contain annotation components
    // whose concatenation differs from original bytes; never invent offsets.
    let aligned=joined==surface;
    let mut cursor=start;let mut comps=Vec::new();
    for c in src{
        let form=str_field(c,"form")?;
        let lemma=str_field(&c["reading"],"lemma")?;
        let bounds=if aligned{let a=cursor;cursor+=form.len();json!({"start":a,"end":cursor,"surface":form})}else{Value::Null};
        comps.push(json!({"form":form,"reading":c["reading"],"lemma_sha256":raw_sha(lemma),"span":bounds}));
    }
    if aligned&&cursor!=end{return Err("wrapper alignment length mismatch".into())}
    let mut v=json!({"start":start,"end":end,"surface":surface,"provenance":if form==surface{"ewt_exact_wrapper_observation"}else{"ewt_case_variant_wrapper_observation"},
        "source_artifact_sha256":artifact,"source_record_sha256":sha(r)?,"support":r["support"],"source_record":r,
        "reusable":support>=2,"admitted":support>=2&&aligned,"source_attested_exact_form":form==surface,"exact_component_alignment":aligned,"components":comps});
    v["id"]=json!(id_without(&v,"id","a9r-wrapper-")?);Ok(v)
}
fn base(text:&str)->A9rLattice{A9rLattice{schema:SCHEMA.into(),status:"lexical_lattice_candidates".into(),text_sha256:raw_sha(text),source_artifact_sha256:None,tokens:vec![],diagnostics:vec![],receipt_id:String::new(),classic_weights:false,human_semantics_acquired:false,world_commitment:false}}
fn seal(mut v:A9rLattice)->Res<A9rLattice>{v.receipt_id=id_without(&v,"receipt_id","a9r-lattice-")?;Ok(v)}
fn refuse(mut v:A9rLattice,status:&str,diag:Value)->Res<A9rLattice>{v.status=status.into();v.tokens.clear();v.diagnostics=vec![diag];seal(v)}
fn limit(v:A9rLattice,reason:&str,observed:usize,bound:usize)->Res<A9rLattice>{refuse(v,"abstain_resource_limit",json!({"reason":reason,"observed":observed,"bound":bound,"complete_lattice_returned":false,"alternatives_pruned":false}))}
fn morphology_eligible(t:&A9rToken)->bool{
    // A9q itself rejects nonlowercase and nonword surfaces; a reusable
    // exact/case observation either already supplies a plural or vetoes the
    // derived procedure. Weak nonplural evidence is retained and A9q may
    // explicitly refuse it. No suffix assumption is made by this bridge.
    t.orthographic&&t.kind=="word"&&t.text.len()>=2&&t.text.len()<=40&&t.text.bytes().all(|b|b.is_ascii_lowercase())&&
        !t.readings.iter().any(|r|r.admitted)&&!t.wrappers.iter().any(|w|w["reusable"]==true)
}
fn observed_lattice(text:&str,src:&Value)->Res<A9rLattice>{
    let mut out=base(text);
    if text.len()>MAX_BYTES{return limit(out,"input_bytes",text.len(),MAX_BYTES)}
    if !text.chars().any(|c|!c.is_whitespace()){return refuse(out,"abstain_empty_input",json!({"reason":"no_nonwhitespace_input"}))}
    if src["status"]=="not_registered"{return refuse(out,"abstain_missing_lexical_prior",json!({"reason":"ewt_lexical_prior_not_registered"}))}
    if src["status"]!="lexical_proposals"||src["world_commitment"]!=false||src["text"]!=text||!src["selected_path"].is_null(){return Err("invalid EWT lexical lookup envelope".into())}
    let art=str_field(src,"source_artifact_sha256")?;
    if !digest_ok(art){return Err("invalid EWT lexical artifact SHA".into())}
    out.source_artifact_sha256=Some(art.into());
    let bases=arr(src,"orthographic_spans")?;
    if bases.len()>MAX_ORTHOGRAPHIC{return limit(out,"orthographic_edges",bases.len(),MAX_ORTHOGRAPHIC)}
    let orth=bases.iter().map(|v|span(text,v).map(|(a,b,_)|(a,b))).collect::<Res<BTreeSet<_>>>()?;
    if orth.len()!=bases.len(){return Err("duplicate orthographic span".into())}
    validate_base(text,&orth)?;
    let mut run=0usize;let mut prev=None;
    for &(a,b) in &orth{run=if prev==Some(a){run+1}else{1};prev=Some(b);if run>UPSTREAM_MAX_MERGE_UNITS{return limit(out,"upstream_contiguous_merge_units",run,UPSTREAM_MAX_MERGE_UNITS)}}
    let edges=arr(src,"span_lattice")?;
    if edges.len()>MAX_EDGES{return limit(out,"span_edges",edges.len(),MAX_EDGES)}
    let mut seen=BTreeSet::new();let mut alternatives=0usize;
    for edge in edges{
        let (a,b,s)=span(text,edge)?;
        if edge["source"]!=EWT||edge["source_commit"]!=COMMIT||edge["split"]!="train"||edge["grounded"]!=false||!edge["selected"].is_null(){return Err("invalid lexical edge source envelope".into())}
        if !seen.insert((a,b)){return Err("duplicate lexical span edge".into())}
        let is_base=orth.contains(&(a,b));
        // Merged edges must be contiguous complete orthographic spans.
        if !is_base{let mut p=a;for &(x,y) in orth.range((a,0)..=(b,0)){if x>=b{break}if x!=p||y>b{return Err("merged lexical edge crosses a gap or base span".into())}p=y;}if p!=b{return Err("merged edge does not align to base boundaries".into())}}
        let exact=arr(edge,"exact_readings")?;let variants=arr(edge,"case_variant_readings")?;let wrappers=arr(edge,"observed_wrapper_paths")?;
        alternatives=alternatives.checked_add(exact.len()+variants.len()+wrappers.len()).ok_or("lexical alternative overflow")?;
        if alternatives>MAX_ALTERNATIVES{return limit(out,"lexical_alternatives",alternatives,MAX_ALTERNATIVES)}
        let mut reads=Vec::new();
        for r in exact{reads.push(observed(a,b,&s,r,art,true)?)}
        for r in variants{reads.push(observed(a,b,&s,r,art,false)?)}
        let mut ww=Vec::new();for r in wrappers{ww.push(wrapper(a,b,&s,r,art)?)}
        reads.sort_by(|x,y|x.id.cmp(&y.id));ww.sort_by(|x,y|x["id"].as_str().cmp(&y["id"].as_str()));
        if reads.windows(2).any(|p|p[0].id==p[1].id)||ww.windows(2).any(|p|p[0]["id"]==p[1]["id"]){return Err("duplicate lexical alternative receipt".into())}
        if !is_base&&reads.is_empty()&&ww.is_empty(){return Err("merged edge has no exact source alternative".into())}
        out.tokens.push(A9rToken{start:a,end:b,text:s.clone(),kind:a9r_token_kind(&s),orthographic:is_base,readings:reads,wrappers:ww,morphology:Value::Null});
    }
    if !orth.is_subset(&seen){return Err("base lexical edge absent".into())}
    out.tokens.sort_by_key(|t|(t.start,t.end));Ok(out)
}
fn apply_morphology(t:&mut A9rToken,receipt:&Value,verify:&Value,artifact:&str)->Res<()>{
    if receipt["surface"]!=t.text||receipt["surface_sha256"]!=raw_sha(&t.text)||receipt["source_attested_exact_form"]!=false||receipt["world_commitment"]!=false||receipt["human_semantics_acquired"]!=false||
        verify["receipt_id"]!=receipt["receipt_id"]||verify["surface_sha256"]!=receipt["surface_sha256"]||verify["deterministic_source_replay_verified"]!=true||verify["source_attested_exact_form"]!=false{
        return Err("invalid derived morphology receipt verification".into())
    }
    let unique=receipt["status"]=="derived_noun_plural_candidate_requires_attestation";
    let candidates=arr(receipt,"candidates")?;
    if unique&&(candidates.len()!=1||receipt["candidate_count"]!=1||verify["status"]!="verified_exact_derived_morphology_receipt"){return Err("unique derived morphology mismatch".into())}
    if !unique&&verify["status"]!="verified_exact_morphology_refusal"{return Err("morphology refusal replay mismatch".into())}
    // All candidate/withheld alternatives kept in exact receipt, only unique
    // independently replayed derivation usable by downstream composition.
    if unique{
        let c=&candidates[0];
        if c["source_artifact_sha256"]!=artifact||c["source_attested_exact_form"]!=false||c["span"]!=json!({"start_byte":0,"end_byte":t.text.len(),"surface":t.text})||c["exact_forward_inverse_replay_verified"]!=true||c["provenance_kind"]!="derived_ewt_train_inflection_procedure"{
            return Err("derived morphology candidate pin/span mismatch".into())
        }
        t.readings.push(reading(t.start,t.end,&t.text,&c["reading"],"derived_ewt_train_inflection_procedure",true,false,
            json!({"source_artifact_sha256":artifact,"morphology_receipt_id":receipt["receipt_id"],"morphology_candidate_id":c["candidate_id"],"morphology_candidate_sha256":sha(c)?,"verified_exact_morphology_receipt":true}))?);
        t.readings.sort_by(|x,y|x.id.cmp(&y.id));
    }
    t.morphology=json!({"status":"replayed_morphology_attempt","receipt":receipt,"verification":verify});Ok(())
}
fn finish(mut v:A9rLattice)->Res<A9rLattice>{
    let mut diagnostics=Vec::new();
    let mut alternatives=0usize;
    for t in &v.tokens{
        let admitted=t.readings.iter().filter(|r|r.admitted).count();
        let wrappers=t.wrappers.iter().filter(|w|w["reusable"]==true).count();
        let weak=t.readings.len()-admitted;
        alternatives+=t.readings.len()+t.wrappers.len();
        if t.orthographic&&admitted==0{diagnostics.push(json!({"start":t.start,"end":t.end,"kind":t.kind,"reason":"no_admitted_direct_reading","observed_reading_count":t.readings.len(),"reusable_wrapper_count":wrappers}));}
        if admitted>1||weak>0||wrappers>0||!t.wrappers.is_empty(){diagnostics.push(json!({"start":t.start,"end":t.end,"reason":"lexical_alternatives_preserved","admitted_reading_count":admitted,"weak_reading_count":weak,"wrapper_count":t.wrappers.len(),"reusable_wrapper_count":wrappers}));}
    }
    if alternatives>MAX_ALTERNATIVES{return limit(v,"lexical_alternatives_after_morphology",alternatives,MAX_ALTERNATIVES)}
    v.diagnostics=diagnostics;
    let bytes=serde_json::to_vec(&v)?.len();if bytes>MAX_RECEIPT_BYTES{return limit(v,"lexical_receipt_bytes",bytes,MAX_RECEIPT_BYTES)}
    seal(v)
}
impl Store{
    pub(super) fn a9r_lexical_lattice(&self,text:&str)->Res<A9rLattice>{
        if text.len()>MAX_BYTES{return limit(base(text),"input_bytes",text.len(),MAX_BYTES)}
        if !text.chars().any(|c|!c.is_whitespace()){return refuse(base(text),"abstain_empty_input",json!({"reason":"no_nonwhitespace_input"}))}
        let source=self.ewt_lexicon_lookup(text)?;
        let mut lattice=observed_lattice(text,&source)?;
        if lattice.status!="lexical_lattice_candidates"{return Ok(lattice)}
        let eligible=lattice.tokens.iter().filter(|t|morphology_eligible(t)).map(|t|t.text.clone()).collect::<BTreeSet<_>>();
        if eligible.len()>MAX_MORPHOLOGY_SURFACES{return limit(lattice,"distinct_morphology_surfaces",eligible.len(),MAX_MORPHOLOGY_SURFACES)}
        let mut attempts=BTreeMap::new();
        for surface in eligible{
            let receipt=self.a9q_morphology_propose(&surface)?;
            if receipt["status"]=="abstain_resource_limit"{return refuse(lattice,"abstain_resource_limit",json!({"reason":"upstream_morphology_resource_limit","surface_sha256":raw_sha(&surface),"upstream_receipt_id":receipt["receipt_id"],"complete_lattice_returned":false,"alternatives_pruned":false}))}
            let verified=self.a9q_morphology_verify(&surface,receipt.clone())?;
            attempts.insert(surface,(receipt,verified));
        }
        let artifact=lattice.source_artifact_sha256.clone().ok_or("missing verified lexical artifact")?;
        for t in &mut lattice.tokens{
            if morphology_eligible(t){let (r,v)=attempts.get(&t.text).ok_or("missing exact morphology attempt")?;apply_morphology(t,r,v,&artifact)?;}
            else{t.morphology=json!({"status":"not_attempted","reason":if !t.orthographic{"merged_edge_only_observed_alternatives"}else if t.readings.iter().any(|r|r.admitted)||t.wrappers.iter().any(|w|w["reusable"]==true){"reusable_observed_reading_or_wrapper_blocks_or_replaces_derivation"}else{"outside_bounded_a9q_single_lowercase_word_domain"}});}
        }
        finish(lattice)
    }
    /// Exact source replay verifies the complete immutable typed lattice,
    /// including all weak alternatives, wrapper diagnostics and refusals.
    pub(super) fn a9r_lexical_lattice_verify(&self,text:&str,receipt:&A9rLattice)->Res<Value>{
        if self.a9r_lexical_lattice(text)?!=*receipt{return Err("A9r exact lexical lattice receipt mismatch".into())}
        Ok(json!({"status":"verified_exact_lexical_lattice_receipt","receipt_id":receipt.receipt_id,"text_sha256":receipt.text_sha256,"source_artifact_sha256":receipt.source_artifact_sha256,"exact_source_replay_verified":true,"complete_lattice":receipt.status=="lexical_lattice_candidates","world_commitment":false,"human_semantics_acquired":false}))
    }
    pub fn a9r_lexical_lattice_json(&self,text:&str)->Res<Value>{Ok(serde_json::to_value(self.a9r_lexical_lattice(text)?)?)}
    pub fn a9r_lexical_lattice_verify_json(&self,text:&str,receipt:Value)->Res<Value>{self.a9r_lexical_lattice_verify(text,&serde_json::from_value(receipt)?)}
}

#[cfg(test)]
mod tests{
    use super::*;
    // Invented mechanics-only receipts. Never registered, nor presented as
    // real EWT observations. Native tests exercise the structural adapter;
    // actual cold Store source replay is a separate integration test.
    fn support(n:usize)->Value{let ids=(0..n).map(|i|raw_sha(&format!("authored-lattice-test-group-{i}"))).collect::<BTreeSet<_>>();json!({"occurrences":n,"sentence_ids":ids,"document_ids":ids})}
    fn row(form:&str,lemma:&str,upos:&str,xpos:&str,n:usize)->Value{json!({"form":form,"reading":{"lemma":lemma,"upos":upos,"xpos":xpos,"feats":{}},"support":support(n)})}
    fn edge(a:usize,b:usize,s:&str,exact:Vec<Value>,variants:Vec<Value>,wrappers:Vec<Value>)->Value{json!({"start_byte":a,"end_byte":b,"surface":s,"exact_readings":exact,"case_variant_readings":variants,"observed_wrapper_paths":wrappers,"selected":null,"source":EWT,"source_commit":COMMIT,"split":"train","grounded":false})}
    fn envelope(text:&str,bases:&[(usize,usize)],edges:Vec<Value>)->Value{json!({"status":"lexical_proposals","text":text,"world_commitment":false,"source_artifact_sha256":raw_sha("invented-lattice-artifact-no-real-source"),"selected_path":null,"orthographic_spans":bases.iter().map(|(a,b)|json!({"start_byte":a,"end_byte":b,"surface":&text[*a..*b]})).collect::<Vec<_>>(),"span_lattice":edges})}
    #[test]fn a9r_raw_utf8_punctuation_ambiguity_and_weak(){
        let t="  Néva row?!";
        let x=envelope(t,&[(2,7),(8,11),(11,12),(12,13)],vec![
            edge(2,7,"Néva",vec![],vec![],vec![]),
            edge(8,11,"row",vec![row("row","row","NOUN","NN",2),row("row","row","VERB","VB",1)],vec![row("Row","row","VERB","VB",2)],vec![]),
            edge(11,12,"?",vec![row("?","?","PUNCT",".",2)],vec![],vec![]),
            edge(12,13,"!",vec![],vec![],vec![]),
        ]);
        let v=finish(observed_lattice(t,&x).unwrap()).unwrap();assert_eq!(v.status,"lexical_lattice_candidates");assert_eq!(v.tokens.len(),4);assert_eq!(v.tokens[0].text,"Néva");
        let r=&v.tokens[1].readings;assert_eq!(r.len(),3);assert_eq!(r.iter().filter(|x|x.admitted).count(),2);assert_eq!(r.iter().filter(|x|x.source_attested_exact_form).count(),2);
        assert_eq!(v.tokens[2].kind,"punctuation");assert_eq!(v.tokens[3].kind,"punctuation");assert!(v.tokens[3].readings.is_empty());
        assert_eq!(v.receipt_id,id_without(&v,"receipt_id","a9r-lattice-").unwrap());assert_eq!(v,finish(observed_lattice(t,&x).unwrap()).unwrap());
        for r in r{assert_eq!(r.id,id_without(r,"id","a9r-read-").unwrap());assert_eq!(r.lemma_sha256,raw_sha(&r.lemma));}
    }
    #[test]fn a9r_wrapper_and_merged_path_exact_or_unaligned(){
        let t="won't."
        ;let components=|a:&str,b:&str|vec![json!({"form":a,"reading":{"lemma":"will","upos":"AUX","xpos":"MD","feats":{}}}),json!({"form":b,"reading":{"lemma":"not","upos":"PART","xpos":"RB","feats":{}}})];
        let w=|a,b|json!({"form":"won't","components":components(a,b),"support":support(2)});
        let x=envelope(t,&[(0,5),(5,6)],vec![edge(0,5,"won't",vec![],vec![],vec![w("wo","n't"),w("will","not")]),edge(5,6,".",vec![],vec![],vec![]),edge(0,6,"won't.",vec![row("won't.","unselected","X","XX",1)],vec![],vec![])]);
        let v=finish(observed_lattice(t,&x).unwrap()).unwrap();assert_eq!(v.tokens.len(),3);assert!(v.tokens[0].orthographic);assert!(!v.tokens[1].orthographic);assert_eq!(v.tokens[0].wrappers.len(),2);
        let a=v.tokens[0].wrappers.iter().find(|w|w["admitted"]==true).unwrap();assert_eq!(a["components"][0]["span"],json!({"start":0,"end":2,"surface":"wo"}));assert_eq!(a["components"][1]["span"],json!({"start":2,"end":5,"surface":"n't"}));
        let b=v.tokens[0].wrappers.iter().find(|w|w["admitted"]==false).unwrap();assert_eq!(b["reusable"],true);assert_eq!(b["exact_component_alignment"],false);assert!(b["components"][0]["span"].is_null());
        assert_eq!(a["id"],id_without(a,"id","a9r-wrapper-").unwrap());
    }
    #[test]fn a9r_missing_span_and_forged_support_fail_closed(){
        let t="a!";let x=envelope(t,&[(0,1)],vec![edge(0,1,"a",vec![],vec![],vec![])]);assert!(observed_lattice(t,&x).is_err());
        let mut r=row("a","a","DET","DT",2);r["support"]["document_ids"]=json!(["not-a-digest"]);
        let x=envelope(t,&[(0,1),(1,2)],vec![edge(0,1,"a",vec![r],vec![],vec![]),edge(1,2,"!",vec![],vec![],vec![])]);assert!(observed_lattice(t,&x).is_err());
        let t="é";let mut x=envelope(t,&[(0,2)],vec![edge(0,2,"é",vec![],vec![],vec![])]);x["span_lattice"][0]["end_byte"]=json!(1);assert!(observed_lattice(t,&x).is_err());
    }
    #[test]fn a9r_whole_refusal_no_pruning(){
        let t="x".repeat(MAX_BYTES+1);let v=observed_lattice(&t,&Value::Null).unwrap();assert_eq!(v.status,"abstain_resource_limit");assert!(v.tokens.is_empty());assert_eq!(v.diagnostics[0]["alternatives_pruned"],false);
        let t="x";let x=envelope(t,&[(0,1)],vec![edge(0,1,"x",vec![row("x","x","X","XX",2);MAX_ALTERNATIVES+1],vec![],vec![])]);let v=observed_lattice(t,&x).unwrap();assert_eq!(v.status,"abstain_resource_limit");assert!(v.tokens.is_empty());
    }
    #[test]fn a9r_morphology_only_verified_unique_and_exact_span(){
        let t="cubes";let artifact=raw_sha("invented-lattice-artifact-no-real-source");let x=envelope(t,&[(0,5)],vec![edge(0,5,t,vec![],vec![],vec![])]);let mut v=observed_lattice(t,&x).unwrap();assert!(morphology_eligible(&v.tokens[0]));
        let receipt=json!({"surface":t,"surface_sha256":raw_sha(t),"source_attested_exact_form":false,"world_commitment":false,"human_semantics_acquired":false,"receipt_id":"authored-morph-test-only","status":"derived_noun_plural_candidate_requires_attestation","candidate_count":1,"candidates":[{"candidate_id":"authored-candidate-test-only","source_artifact_sha256":artifact,"source_attested_exact_form":false,"span":{"start_byte":0,"end_byte":5,"surface":t},"exact_forward_inverse_replay_verified":true,"provenance_kind":"derived_ewt_train_inflection_procedure","reading":{"lemma":"cube","upos":"NOUN","xpos":"NNS","feats":{"Number":"Plur"}}}],"withheld_candidates":[]});
        let verify=json!({"receipt_id":receipt["receipt_id"],"surface_sha256":receipt["surface_sha256"],"deterministic_source_replay_verified":true,"source_attested_exact_form":false,"status":"verified_exact_derived_morphology_receipt"});
        let mut broken=verify.clone();broken["deterministic_source_replay_verified"]=json!(false);assert!(apply_morphology(&mut v.tokens[0],&receipt,&broken,&artifact).is_err());assert!(v.tokens[0].readings.is_empty());
        apply_morphology(&mut v.tokens[0],&receipt,&verify,&artifact).unwrap();let r=&v.tokens[0].readings[0];assert!(r.admitted);assert!(!r.source_attested_exact_form);assert_eq!(r.lemma,"cube");assert_eq!(r.provenance,"derived_ewt_train_inflection_procedure");
    }
}
