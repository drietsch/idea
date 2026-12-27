//! Bounded bridge from real registered Phase33 chart JSON into the typed A7
//! discourse core. Not unrestricted English, not lexical sense disambiguation.
//! No fixture-special cases. Unsupported or lossy interpretations abstain.
use super::discourse::{Alias, Claim, ClaimId, Commitment, Discourse, DomainClosure, Entity, EntityId, MentionKind, Modality, Polarity, Reference, Span};
use serde_json::{Value,json};
use std::collections::{BTreeMap,BTreeSet};

#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
enum Arg { Var(usize), Name(String) }
#[derive(Clone,Debug)]
struct Atom {def:bool,p:String,suffix:String,args:Vec<Arg>}
#[derive(Clone,Debug)]
struct Token {index:usize,surface:String,span:Span}
#[derive(Clone,Debug)]
struct Nominal {arg:Arg,alias:String,features:BTreeSet<String>,span:Span,kind:NominalKind}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum NominalKind { Named, Indefinite, Definite }
#[derive(Clone,Debug)]
struct Plan { predicate:String,predicate_span:Span,roles:BTreeMap<String,Arg>,nominals:BTreeMap<Arg,Nominal> }
#[derive(Clone,Debug)]
struct Failure {reason:&'static str,diagnostics:Value}
impl Failure {
    fn new(reason:&'static str)->Self{Self{reason,diagnostics:Value::Null}}
    fn with(reason:&'static str,diagnostics:Value)->Self{Self{reason,diagnostics}}
}
type Checked<T>=std::result::Result<T,Failure>;
fn uint(v:&Value)->Option<usize>{v.as_u64().and_then(|i|usize::try_from(i).ok())}
fn arg(v:&Value)->Option<Arg>{
    let m=v.as_object()?;if m.len()!=1{return None}
    if let Some(i)=m.get("Var"){return Some(Arg::Var(uint(i)?))}
    let name=m.get("Name")?.as_str()?;
    if name.is_empty() || matches!(name,"?"|"__EXTERNAL_GAP__") {return None}
    Some(Arg::Name(name.into()))
}
fn atom(v:&Value)->Option<Atom>{
    let p=v["p"].as_str()?;if p.is_empty(){return None}
    Some(Atom{def:v["def"].as_bool()?,p:p.into(),suffix:v["suffix"].as_str()?.into(),args:v["args"].as_array()?.iter().map(arg).collect::<Option<_>>()?})
}
fn span_json(s:&Span)->Value{json!({"source":s.source,"start_byte":s.start,"end_byte":s.end})}
fn tokens(d:&Discourse,sentence:&Span,chart:&Value)->Checked<Vec<Token>> {
    let text=d.surface(sentence).map_err(|e|Failure::with("invalid_sentence_span",json!(e)))?;
    if chart["input"].as_str()!=Some(text){return Err(Failure::new("chart_input_mismatch"))}
    let raw=chart["token_spans"].as_array().ok_or(Failure::new("missing_token_spans"))?;
    if raw.is_empty() || raw.len()>80{return Err(Failure::new("unsupported_token_count"))}
    let mut out=Vec::new();let mut end=0;
    for (index,t) in raw.iter().enumerate(){
        let declared=uint(&t["index"]).ok_or(Failure::new("invalid_token_index"))?;
        let start=uint(&t["start_byte"]).ok_or(Failure::new("invalid_token_start"))?;
        let stop=uint(&t["end_byte"]).ok_or(Failure::new("invalid_token_end"))?;
        let surface=t["surface"].as_str().ok_or(Failure::new("invalid_token_surface"))?;
        if declared!=index || start<end || start>=stop || surface.chars().any(char::is_whitespace) || text.get(start..stop)!=Some(surface) || !text.get(end..start).is_some_and(|s|s.chars().all(char::is_whitespace)) {return Err(Failure::new("inconsistent_token_spans"))}
        let span=Span{source:sentence.source.clone(),start:sentence.start.checked_add(start).ok_or(Failure::new("span_overflow"))?,end:sentence.start.checked_add(stop).ok_or(Failure::new("span_overflow"))?};
        if d.surface(&span).ok()!=Some(surface){return Err(Failure::new("invalid_absolute_token_span"))}
        out.push(Token{index,surface:surface.into(),span});end=stop;
    }
    if !text.get(end..).is_some_and(|s|s.chars().all(char::is_whitespace)) {return Err(Failure::new("uncovered_source_text"))}
    let reconstructed=out.iter().map(|t|t.surface.as_str()).collect::<Vec<_>>().join(" ");
    if chart["chart_input"].as_str()!=Some(reconstructed.as_str()){return Err(Failure::new("chart_tokens_mismatch"))}
    Ok(out)
}
fn token(ts:&[Token],i:usize)->Checked<&Token>{ts.get(i).ok_or(Failure::new("graph_anchor_outside_tokens"))}
fn occupy(used:&mut BTreeSet<usize>,i:usize)->Checked<()> {if !used.insert(i){return Err(Failure::new("overlapping_graph_anchors"))}Ok(())}
fn plan(d:&Discourse,sentence:&Span,chart:&Value)->Checked<Plan>{
    if chart["status"]!="candidate"{return Err(Failure::with("chart_abstained",chart["reason"].clone()))}
    if chart["lexical_bridge"].is_object(){return Err(Failure::with("unresolved_lexical_hypotheses",chart["lexical_bridge"].clone()))}
    if chart["provenance"]["registered"]!=true || chart["provenance"]["asserted_world_fact"]!=false || chart["provenance"]["source"].as_str().is_none(){return Err(Failure::new("unverified_chart_provenance"))}
    if chart.get("polarity").is_some_and(|v|v!="positive") || chart["extensional_projection"].as_str().is_none(){return Err(Failure::new("unsupported_scope_or_polarity"))}
    let ts=tokens(d,sentence,chart)?;
    let root=arg(&chart["root"]).ok_or(Failure::new("invalid_event_root"))?;
    let Arg::Var(event_index)=root else{return Err(Failure::new("not_an_event_root"))};
    let predicate_token=token(&ts,event_index)?;
    let mut predicate:Option<String>=None;
    let mut roles=BTreeMap::<String,Arg>::new();
    let mut nouns=BTreeMap::<Arg,(String,bool)>::new();
    let atoms=chart["meaning_graph"].as_array().ok_or(Failure::new("missing_meaning_graph"))?;
    if atoms.is_empty()||atoms.len()>32{return Err(Failure::new("empty_or_oversized_meaning_graph"))}
    for a in atoms {
        let a=atom(a).ok_or(Failure::new("malformed_meaning_atom"))?;
        match a.suffix.as_str(){
            ". agent"|". theme"|". recipient"=>{
                if a.def || a.args.len()!=2 || a.args[0]!=root || a.args[1]==root{return Err(Failure::new("nonlocal_or_malformed_role"))}
                if predicate.as_ref().is_some_and(|p|p!=&a.p){return Err(Failure::new("multiple_event_predicates"))}
                predicate=Some(a.p);
                if roles.insert(a.suffix[2..].into(),a.args[1].clone()).is_some(){return Err(Failure::new("ambiguous_or_duplicate_role"))}
            }
            "" if a.args.len()==1 && matches!(a.args[0],Arg::Var(_)) && a.args[0]!=root=>{
                if nouns.insert(a.args[0].clone(),(a.p,a.def)).is_some(){return Err(Failure::new("multiple_nominal_meanings"))}
            }
            _=>return Err(Failure::with("unsupported_nonlocal_or_nonextensional_atom",json!(a.suffix))),
        }
    }
    let predicate=predicate.ok_or(Failure::new("not_an_event"))?;
    if roles.is_empty(){return Err(Failure::new("no_explicit_roles"))}
    let mut used=BTreeSet::from([event_index]);
    let mut nominals=BTreeMap::new();
    let participants:BTreeSet<_>=roles.values().cloned().collect();
    for a in &participants {
        let nominal=match a {
            Arg::Var(i)=>{
                let (noun,def)=nouns.remove(a).ok_or(Failure::new("untyped_role_participant"))?;
                let head=token(&ts,*i)?;
                let det=token(&ts,i.checked_sub(1).ok_or(Failure::new("noun_without_determiner_anchor"))?)?;
                let kind=match (def,det.surface.to_lowercase().as_str()){
                    (false,"a"|"an")=>NominalKind::Indefinite,
                    (true,"the")=>NominalKind::Definite,
                    _=>return Err(Failure::new("unsupported_determiner_scope")),
                };
                occupy(&mut used,head.index)?;occupy(&mut used,det.index)?;
                let span=Span{source:sentence.source.clone(),start:det.span.start,end:head.span.end};
                let alias=d.surface(&span).map_err(|_|Failure::new("invalid_nominal_span"))?.to_owned();
                Nominal{arg:a.clone(),alias,features:BTreeSet::from([noun]),span,kind}
            }
            Arg::Name(name)=>{
                let matches:Vec<_>=ts.iter().filter(|t|t.surface==*name).collect();
                if matches.len()!=1{return Err(Failure::with("ambiguous_name_token_anchor",json!({"name":name,"token_matches":matches.len()})))}
                let t=matches[0];occupy(&mut used,t.index)?;
                Nominal{arg:a.clone(),alias:name.clone(),features:BTreeSet::new(),span:t.span.clone(),kind:NominalKind::Named}
            }
        };
        nominals.insert(a.clone(),nominal);
    }
    if !nouns.is_empty(){return Err(Failure::new("unlinked_nominal_atoms"))}
    // These are only structural tokens of the bounded positive chart subset;
    // every content token must be anchored by the actual graph. No extra
    // negations, quantifiers, modals, pronouns or temporal modifiers are dropped.
    for t in &ts {
        if used.contains(&t.index){continue}
        let allowed=match t.surface.to_lowercase().as_str(){"."=>t.index+1==ts.len(),"was"|"were"|"is"|"are"|"by"|"to"=>true,_=>false};
        if !allowed{return Err(Failure::with("unsupported_unanchored_token",json!({"index":t.index,"surface":t.surface})))}
    }
    // Additional surface guard even if a learned lexical category were to
    // treat these markers as names or nominals unexpectedly.
    if ts.iter().any(|t|matches!(t.surface.to_lowercase().as_str(),"not"|"never"|"no"|"cannot"|"must"|"might"|"may"|"could"|"would"|"should"|"can"|"if"|"all"|"every"|"any"|"either"|"neither"|"or"|"some"|"he"|"she"|"it"|"they"|"him"|"her"|"them"|"we"|"us"|"i"|"you"|"me"|"?" ) || t.surface.to_lowercase().ends_with("n't")||t.surface.to_lowercase().ends_with("n’t")) {return Err(Failure::new("unsupported_surface_scope"))}
    Ok(Plan{predicate,predicate_span:predicate_token.span.clone(),roles,nominals})
}
pub(super) fn entity_json(e:&Entity)->Value{json!({"entity_id":e.id.0,"features":e.features,"introduced":span_json(&e.introduced),"aliases":e.aliases.iter().map(alias_json).collect::<Vec<_>>()})}
fn alias_json(a:&Alias)->Value{json!({"text":a.text,"evidence":span_json(&a.evidence),"identity_basis":a.identity_basis.as_ref().map(ref_json)})}
fn ref_json(r:&Reference<EntityId>)->Value{json!({"candidates":r.candidates.iter().map(|i|i.0).collect::<Vec<_>>(),"exhaustive":r.exhaustive,"resolved":r.resolved().map(|i|i.0),"mention":span_json(&r.mention),"grounds":r.grounds.iter().map(span_json).collect::<Vec<_>>()})}
pub(super) fn claim_json(id:ClaimId,c:&Claim)->Value{json!({"claim_id":id.0,"predicate":c.predicate,"agent":c.agent.as_ref().map(ref_json),"theme":c.theme.as_ref().map(ref_json),"recipient":c.recipient.as_ref().map(ref_json),"predicate_evidence":span_json(&c.predicate_evidence),"whole_evidence":span_json(&c.whole_evidence),"polarity":"positive","modality":"occurrence","scope":[],"event_time":Value::Null,"planned_for":Value::Null,"commitment":"passage_claim_only"})}
fn earlier(s:&Span,mention:&Span)->bool{s.source==mention.source && s.end<=mention.start}
fn definite_diagnostic(d:&Discourse,n:&Nominal)->Value{
    let possible=d.entities().filter(|e|earlier(&e.introduced,&n.span)&&n.features.is_subset(&e.features)).map(|e|json!({"entity_id":e.id.0,"introduced":span_json(&e.introduced)})).collect::<Vec<_>>();
    json!({"mention":span_json(&n.span),"surface":n.alias,"compatible_prior_mentions":possible,"exhaustive":false,"note":"A definite cannot be resolved from matching class alone."})
}
fn fail(sentence:&Span,chart:&Value,e:Failure)->Value{json!({"status":"abstain","reason":e.reason,"diagnostics":e.diagnostics,"sentence":span_json(sentence),"chart_provenance":chart["provenance"],"claim":Value::Null,"introduced_entities":[],"world_commitment":false})}

/// Ingest a registered chart result for one exact byte span of a previously
/// registered passage source. Clone/commit transaction avoids leaking any
/// entities if a later role or evidence validation rejects the sentence.
/// Returned structured JSON and typed Discourse records share stable IDs.
/// Root integration should persist the source, this envelope, and typed IDs
/// atomically in Grafeo; re-use the same Discourse for all document sentences.
pub fn ingest_chart_sentence(d:&mut Discourse,sentence:Span,chart:&Value)->Value{
    ingest_chart_sentence_mode(d,sentence,chart,false)
}
fn ingest_chart_sentence_mode(d:&mut Discourse,sentence:Span,chart:&Value,open_definites:bool)->Value{
    let p=match plan(d,&sentence,chart){Ok(p)=>p,Err(e)=>return fail(&sentence,chart,e)};
    if !open_definites {
        for n in p.nominals.values(){if n.kind==NominalKind::Definite{return fail(&sentence,chart,Failure::with("unresolved_definite_reference",definite_diagnostic(d,n)))}}
    }
    let mut draft=d.clone();
    let mut introduced=Vec::new();let mut refs=BTreeMap::<Arg,Reference<EntityId>>::new();let mut unresolved=Vec::new();
    // Process mentions in textual order; within the same graph identities are
    // exactly the parser's local Args, never inferred from matching features.
    let mut nominals:Vec<_>=p.nominals.values().collect();nominals.sort_by_key(|n|n.span.start);
    for n in nominals {
        let existing:Vec<_>=if n.kind==NominalKind::Named{draft.entities().flat_map(|e|e.aliases.iter().filter(|a|a.text==n.alias&&earlier(&a.evidence,&n.span)).map(move|a|(e.id,a.evidence.clone()))).collect()}else{vec![]};
        let reference=if n.kind==NominalKind::Definite {
            // Every earlier local entity remains possible unless explicitly
            // incompatible. A missing class feature is not a negative fact.
            // An empty or singleton set is still OPEN: the passage may omit
            // the actual antecedent (deixis, bridging, unseen entities).
            let grounds=draft.entities().filter(|e|earlier(&e.introduced,&n.span)&&
                !n.features.iter().any(|f|e.features.contains(&format!("!{f}"))))
                .map(|e|e.introduced.clone()).collect::<Vec<_>>();
            let r=match draft.mention_candidates(MentionKind::Definite(n.features.clone()),n.span.clone(),DomainClosure::Open,grounds){
                Ok(r)=>r,Err(e)=>return fail(&sentence,chart,Failure::with("reference_validation_failed",json!(e)))
            };
            unresolved.push(json!({"reason":"definite_identity_open","mention":span_json(&n.span),
                "surface":n.alias,"required_class_features":n.features,
                "candidate_ids":r.candidates.iter().map(|i|i.0).collect::<Vec<_>>(),
                "exhaustive":false,"note":"A definite nominal is a local reference hypothesis only; positive class evidence is not identity."}));
            Ok(r)
        }else if !existing.is_empty(){
            // A repeated alias permits precise candidates but does not certify
            // identity: a new person may have the same name. Open singleton
            // references remain unresolved, as do multiple prior matches.
            let candidates=existing.iter().map(|(i,_)|*i).collect();let grounds=existing.iter().map(|(_,s)|s.clone()).collect();
            unresolved.push(json!({"reason":"repeated_alias_identity_unresolved","mention":span_json(&n.span),"surface":n.alias,"candidate_ids":existing.iter().map(|(i,_)|i.0).collect::<BTreeSet<_>>(),"exhaustive":false}));
            draft.entity_reference(candidates,false,n.span.clone(),grounds)
        }else{
            let id=match draft.introduce_entity(&n.alias,n.features.clone(),n.span.clone()){Ok(id)=>id,Err(e)=>return fail(&sentence,chart,Failure::with("entity_validation_failed",json!(e)))};
            introduced.push(id);draft.entity_reference(BTreeSet::from([id]),true,n.span.clone(),vec![n.span.clone()])
        };
        let reference=match reference{Ok(r)=>r,Err(e)=>return fail(&sentence,chart,Failure::with("reference_validation_failed",json!(e)))};
        refs.insert(n.arg.clone(),reference);
    }
    let role=|r:&str|p.roles.get(r).and_then(|a|refs.get(a)).cloned();
    let claim=Claim{predicate:p.predicate,agent:role("agent"),theme:role("theme"),recipient:role("recipient"),event_time:None,planned_for:None,polarity:Polarity::Positive,modality:Modality::Occurrence,scope:vec![],predicate_evidence:p.predicate_span,whole_evidence:sentence.clone(),commitment:Commitment::PassageClaimOnly};
    let id=match draft.record_claim(claim.clone()){Ok(id)=>id,Err(e)=>return fail(&sentence,chart,Failure::with("claim_validation_failed",json!(e)))};
    let entities:Vec<_>=draft.entities().filter(|e|introduced.contains(&e.id)).map(entity_json).collect();
    *d=draft;
    json!({"status":if unresolved.is_empty(){"typed_passage_candidate"}else{"conditional_reference_candidate"},"sentence":span_json(&sentence),"claim":claim_json(id,&claim),"introduced_entities":entities,"reference_diagnostics":unresolved,"chart_provenance":chart["provenance"],"world_commitment":false,"note":"Strict learned chart roles retained as passage candidates; no grounded truth, lexical sense uniqueness, negation, time inference, or forced co-reference."})
}

pub struct BuiltDiscourse { pub discourse:Discourse, pub snapshot:Value }
/// A deterministic source document with newline-separated input sentences.
/// Offsets are document-absolute UTF-8 bytes; the exact text is retained.
/// Re-running on identical ordered sentences and chart values deterministically
/// reproduces all accepted IDs, rejected diagnostics and provenance records.
pub fn build_discourse(source_id:&str,sentences:&[String],charts:&[Value])->std::result::Result<BuiltDiscourse,String>{
    build_discourse_mode(source_id,sentences,charts,false)
}
/// Versioned, ephemeral extension. Do NOT use for legacy persisted discourse
/// replay: accepting a new conditional claim changes historical record IDs.
pub(super) fn build_discourse_reference_candidates(source_id:&str,sentences:&[String],charts:&[Value])->std::result::Result<BuiltDiscourse,String>{
    build_discourse_mode(source_id,sentences,charts,true)
}
fn build_discourse_mode(source_id:&str,sentences:&[String],charts:&[Value],open_definites:bool)->std::result::Result<BuiltDiscourse,String>{
    if sentences.len()!=charts.len()||sentences.is_empty()||sentences.len()>256||sentences.iter().any(|s|s.is_empty()||s.len()>8192){return Err("invalid discourse input lengths".into())}
    let source=sentences.join("\n");
    let mut discourse=Discourse::default();discourse.add_source(source_id,&source,super::discourse::SourceKind::Passage)?;
    let mut offset=0usize;let mut observations=Vec::new();let mut accepted=0usize;let mut conditional=0usize;
    for (index,(sentence,chart)) in sentences.iter().zip(charts).enumerate(){
        let span=Span{source:source_id.into(),start:offset,end:offset+sentence.len()};
        offset=span.end+1;
        let mut result=if open_definites{ingest_chart_sentence_mode(&mut discourse,span,chart,true)}else{ingest_chart_sentence(&mut discourse,span,chart)};
        result["sentence_index"]=json!(index);
        result["chart_candidate"]=chart.clone();
        if result["status"]=="typed_passage_candidate"{accepted+=1;}
        if result["status"]=="conditional_reference_candidate"{conditional+=1;}
        observations.push(result);
    }
    let entities:Vec<_>=discourse.entities().map(entity_json).collect();
    let claims:Vec<_>=discourse.claims().map(|r|claim_json(r.id,&r.claim)).collect();
    let rejected:Vec<_>=observations.iter().filter(|v|v["status"]=="abstain").map(|v|json!({"sentence_index":v["sentence_index"],"reason":v["reason"],"diagnostics":v["diagnostics"],"sentence":v["sentence"]})).collect();
    let snapshot=json!({"schema":if open_definites{"idea-a7-discourse-reference-candidates-v1"}else{"idea-a7-discourse-chart-v1"},"source":{"id":source_id,"kind":"passage","text":source,"sentence_join":"newline"},"entities":entities,"claims":claims,"observations":observations,"rejections":rejected,"accepted_sentences":accepted,"conditional_sentences":conditional,"abstained_sentences":rejected.len(),"world_commitment":false});
    Ok(BuiltDiscourse{discourse,snapshot})
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::discourse::{Outcome,Query,Slot,TimeSlot,Witness,SourceKind};
    // Authored representative Phase33 output; it exercises the actual
    // published JSON schema, not a held-out benchmark or copied gold graph.
    fn tokens_for(input:&str,parts:&[&str])->Vec<Value>{let mut offset=0;parts.iter().enumerate().map(|(i,p)|{let start=offset+input[offset..].find(p).unwrap();offset=start+p.len();json!({"index":i,"surface":p,"start_byte":start,"end_byte":offset})}).collect()}
    fn chart(input:&str,parts:&[&str],root:usize,atoms:Vec<Value>)->Value{json!({"input":input,"chart_input":parts.join(" "),"token_spans":tokens_for(input,parts),"status":"candidate","root":{"Var":root},"meaning_graph":atoms,"extensional_projection":"candidate extensional proposition","provenance":{"registered":true,"asserted_world_fact":false,"source":"source:phase33-chart","grammar_digest":"authored-schema-probe"}})}
    fn a(p:&str,suffix:&str,args:Vec<Value>,def:bool)->Value{json!({"p":p,"suffix":suffix,"args":args,"def":def})}
    fn v(i:usize)->Value{json!({"Var":i})} fn n(s:&str)->Value{json!({"Name":s})}
    fn named(input:&str,name:&str,verb:&str,noun:&str,def:bool)->Value{
        let det=if def{"the"}else{"a"};chart(input,&[name,verb,det,noun,"."],1,vec![a("help",". agent",vec![v(1),n(name)],false),a("help",". theme",vec![v(1),v(3)],false),a(noun,"",vec![v(3)],def)])
    }
    #[test]fn positive_graph_is_typed_with_exact_utf8_spans_and_stable_ids(){
        let text="Amélie helped a rabbit.";
        let raw=named(text,"Amélie","helped","rabbit",false);
        let result=build_discourse("p",&[text.into()],&[raw.clone()]).unwrap();
        assert_eq!(result.snapshot["accepted_sentences"],1);
        assert_eq!(result.snapshot["claims"][0]["predicate"],"help");
        let c=result.discourse.claims().next().unwrap();
        let agent=c.claim.agent.as_ref().unwrap();let theme=c.claim.theme.as_ref().unwrap();
        assert_eq!(result.discourse.surface(&agent.mention).unwrap(),"Amélie");
        assert_eq!(result.discourse.surface(&theme.mention).unwrap(),"a rabbit");
        assert_eq!(result.discourse.surface(&c.claim.predicate_evidence).unwrap(),"helped");
        assert_eq!(c.claim.commitment,Commitment::PassageClaimOnly);
        let q=Query{predicate:"help".into(),agent:Slot::Bind,theme:Slot::Exact(theme.resolved().unwrap()),recipient:Slot::Any,time:TimeSlot::Event(Slot::Any),polarity:Polarity::Positive,modality:Modality::Occurrence,scope:vec![],source:Some("p".into())};
        let answer=result.discourse.query(&q);assert_eq!(answer.outcome,Outcome::SupportedClaim);assert_eq!(answer.witness,Some(Witness::Agent(agent.resolved().unwrap())));
        assert_eq!(result.snapshot,build_discourse("p",&[text.into()],&[raw]).unwrap().snapshot);
    }
    #[test]fn repeated_names_not_merged_definites_not_invented(){
        let s:[String;3]=["Amélie helped a rabbit.".into(),"Amélie helped a dog.".into(),"Amélie helped the rabbit.".into()];
        let raw=[named(&s[0],"Amélie","helped","rabbit",false),named(&s[1],"Amélie","helped","dog",false),named(&s[2],"Amélie","helped","rabbit",true)];
        let result=build_discourse("p",&s,&raw).unwrap();assert_eq!(result.snapshot["accepted_sentences"],1);assert_eq!(result.snapshot["conditional_sentences"],1);assert_eq!(result.snapshot["abstained_sentences"],1);
        let records:Vec<_>=result.discourse.claims().collect();assert_eq!(records.len(),2);
        let agent=records[1].claim.agent.as_ref().unwrap();assert_eq!(agent.resolved(),None);assert_eq!(agent.candidates.len(),1);assert!(!agent.exhaustive);assert_eq!(agent.mention.start,s[0].len()+1);
        assert_eq!(result.snapshot["rejections"][0]["reason"],"unresolved_definite_reference");assert_eq!(result.snapshot["rejections"][0]["diagnostics"]["compatible_prior_mentions"].as_array().unwrap().len(),1);
    }
    #[test]fn open_definite_mode_preserves_full_prior_candidates_without_resolution(){
        let s:[String;3]=["Amélie helped a rabbit.".into(),"Oril helped a dog.".into(),"Éla helped the rabbit.".into()];
        let raw=[named(&s[0],"Amélie","helped","rabbit",false),named(&s[1],"Oril","helped","dog",false),named(&s[2],"Éla","helped","rabbit",true)];
        let legacy=build_discourse("p",&s,&raw).unwrap();
        let r=build_discourse_reference_candidates("p",&s,&raw).unwrap();
        assert_eq!(legacy.snapshot["abstained_sentences"],1);
        assert_eq!(r.snapshot["accepted_sentences"],2);assert_eq!(r.snapshot["conditional_sentences"],1);assert_eq!(r.snapshot["abstained_sentences"],0);
        assert_eq!(r.discourse.entities().count(),5,"a definite must not invent an entity");
        let c=&r.discourse.claims().last().unwrap().claim;
        let theme=c.theme.as_ref().unwrap();
        assert_eq!(theme.candidates,BTreeSet::from([EntityId(0),EntityId(1),EntityId(2),EntityId(3),EntityId(4)]));
        assert_eq!(theme.grounds.len(),5);assert!(!theme.exhaustive);assert_eq!(theme.resolved(),None);
        assert_eq!(r.discourse.surface(&theme.mention).unwrap(),"the rabbit");
        assert_eq!(r.snapshot,build_discourse_reference_candidates("p",&s,&raw).unwrap().snapshot);
        assert_eq!(legacy.snapshot,build_discourse("p",&s,&raw).unwrap().snapshot,"legacy cold replay unchanged");
    }
    #[test]fn empty_and_singleton_definite_domains_never_close(){
        let s:[String;2]=["A rabbit ran.".into(),"The rabbit ran.".into()];
        let raw=[chart(&s[0],&["A","rabbit","ran","."],2,vec![a("run",". agent",vec![v(2),v(1)],false),a("rabbit","",vec![v(1)],false)]),
            chart(&s[1],&["The","rabbit","ran","."],2,vec![a("run",". agent",vec![v(2),v(1)],false),a("rabbit","",vec![v(1)],true)])];
        for (sentences,charts,n) in [(&s[1..],&raw[1..],0),(&s[..],&raw[..],1)]{
            let r=build_discourse_reference_candidates("p",sentences,charts).unwrap();
            let claim=&r.discourse.claims().last().unwrap().claim;
            let role=claim.agent.as_ref().unwrap();assert_eq!(role.candidates.len(),n);assert_eq!(role.resolved(),None);assert!(!role.exhaustive);
            assert_eq!(r.snapshot["conditional_sentences"],1);assert_eq!(r.snapshot["abstained_sentences"],0);
        }
    }
    #[test]fn open_definite_mode_keeps_other_scope_rejections(){
        let input="He helped the rabbit.";
        let raw=named(input,"He","helped","rabbit",true);
        let r=build_discourse_reference_candidates("p",&[input.into()],&[raw]).unwrap();
        assert_eq!(r.snapshot["abstained_sentences"],1);assert_eq!(r.discourse.claims().count(),0);assert_eq!(r.discourse.entities().count(),0);
    }
    #[test]fn malformed_spans_lexical_expansion_complements_and_negation_abstain_transactionally(){
        let s="Amélie helped a rabbit.";let mut d=Discourse::default();d.add_source("p",s,SourceKind::Passage).unwrap();let span=Span{source:"p".into(),start:0,end:s.len()};
        let mut raw=named(s,"Amélie","helped","rabbit",false);raw["token_spans"][0]["end_byte"]=json!(2);assert_eq!(ingest_chart_sentence(&mut d,span.clone(),&raw)["status"],"abstain");
        raw=named(s,"Amélie","helped","rabbit",false);raw["lexical_bridge"]=json!({"lexical_hypotheses":[]});assert_eq!(ingest_chart_sentence(&mut d,span.clone(),&raw)["reason"],"unresolved_lexical_hypotheses");
        raw=named(s,"Amélie","helped","rabbit",false);raw["meaning_graph"].as_array_mut().unwrap().push(a("say",". ccomp",vec![v(1),v(3)],false));assert_eq!(ingest_chart_sentence(&mut d,span,&raw)["status"],"abstain");
        let s="Amélie did not help a rabbit.";d.add_source("n",s,SourceKind::Passage).unwrap();let span=Span{source:"n".into(),start:0,end:s.len()};raw=chart(s,&["Amélie","did","not","help","a","rabbit","."],3,vec![a("help",". agent",vec![v(3),n("Amélie")],false),a("help",". theme",vec![v(3),v(5)],false),a("rabbit","",vec![v(5)],false)]);assert_eq!(ingest_chart_sentence(&mut d,span,&raw)["status"],"abstain");
        assert_eq!(d.entities().count(),0);assert_eq!(d.claims().count(),0);
    }
    #[test]fn passive_role_order_uses_graph_not_surface_position(){
        let s="A rabbit was helped by Amélie.";
        let raw=chart(s,&["A","rabbit","was","helped","by","Amélie","."],3,vec![a("help",". theme",vec![v(3),v(1)],false),a("rabbit","",vec![v(1)],false),a("help",". agent",vec![v(3),n("Amélie")],false)]);
        let result=build_discourse("p",&[s.into()],&[raw]).unwrap();assert_eq!(result.snapshot["accepted_sentences"],1);
        let c=&result.discourse.claims().next().unwrap().claim;assert_eq!(result.discourse.surface(&c.agent.as_ref().unwrap().mention).unwrap(),"Amélie");assert_eq!(result.discourse.surface(&c.theme.as_ref().unwrap().mention).unwrap(),"A rabbit");
    }
}
