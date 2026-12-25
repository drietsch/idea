//! A7f raw lexical + acquired EWT/PropBank role candidate decoder.
//! Complete syntactic projections come from the EWT source prior. Ordered
//! roleset-specific ARGn mappings come only from complete observed PropBank
//! frames, never a subject->agent or ARG0->agent convention.
//! Partial role evidence is kept separately and cannot synthesize a frame.
use super::{Res,Store};
use super::a7b_decoder::{self as syn,A7bSyntaxIndex,Class,Shape,Support,Token,Lex,NominalMatch,Binding};
use serde::Serialize;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

const MAX_TOKENS:usize=24;
const MAX_NOMINAL_ALTERNATIVES:usize=256;
const MAX_PATHS:usize=256;
const MAX_CANDIDATES:usize=512;
const MAX_SYNTAX_MATCHES:usize=2048;
const ROLE_SOURCE:&str="source:propbank-ewt-role-a7d";
const LEX_SOURCE:&str="source:ewt-lexicon-a7b";
const SYNTAX_SOURCE:&str="source:ewt-syntax-a7";
const ROLE_ARTIFACT:&str="379d44c1cdee24062551a759193ce1d36926442baf885fd854a4fa5a681295d2";
const LEX_ARTIFACT:&str="e0609918743f9bfa7ef50a0e45afa95cd59290fa74d6ea9ec34df8b98cd4d199";
const SYNTAX_ARTIFACT:&str="2065276ffed1710174a61fc002bd4b6039a353e00698a0509b8441715942acb2";
const PROJECTION:&str="Observed ordered UD relation+side+case lemma+voice preserved; nominal UPOS generalized only within an independently licensed EWT nominal argument; VerbForm and auxiliary dependencies retained in EWT syntax; lexical lemma exact.";

#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct ArgSlot{side:String,relation:String,case_lemmas:Vec<String>}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct FrameKey{lemma:String,voice:String,slots:Vec<ArgSlot>}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct MappingKey{roleset:String,roles:Vec<String>}
#[derive(Clone)]
struct FrameSource{ordinal:usize,uposes:Vec<String>,record:Value,support:Value}
#[derive(Default)]
struct FrameIndex{
    groups:BTreeMap<FrameKey,BTreeMap<MappingKey,Vec<FrameSource>>>,
    partial:Vec<Value>,
    unsupported_complete:usize,
    total_complete:usize,
}
fn usize_field(v:&Value,k:&str)->Res<usize>{Ok(v[k].as_u64().ok_or("role ordinal/count")?.try_into()?)}
fn str_field<'a>(v:&'a Value,k:&str)->Res<&'a str>{v[k].as_str().ok_or_else(||format!("role field {k}").into())}
fn nominal_upos(s:&str)->bool{matches!(s,"NOUN"|"PROPN"|"PRON")}
fn core_role(s:&str)->bool{matches!(s,"ARG0"|"ARG1"|"ARG2"|"ARG3"|"ARG4"|"ARG5"|"ARGA")}
fn observed_voice(s:&Shape)->String{
    // Voice is a grammatical label, not a semantic role. These are explicit
    // dependency subtypes read from the actual EWT projected construction.
    if s.children.iter().any(|a|matches!(a.relation.as_str(),"aux:pass"|"nsubj:pass"|"csubj:pass"|"obl:agent")){
        "passive_syntax".into()
    }else{"nonpassive_syntax".into()}
}
fn slot(v:&Value)->Res<ArgSlot>{
    let side=str_field(v,"side")?;
    if !matches!(side,"before"|"after"){return Err("invalid role slot side".into())}
    let case_lemmas=v["case_lemmas"].as_array().ok_or("role case markers")?.iter()
        .map(|x|x.as_str().map(str::to_owned).ok_or("role case lemma")).collect::<Result<Vec<_>,_>>()?;
    Ok(ArgSlot{side:side.into(),relation:str_field(v,"relation")?.into(),case_lemmas})
}
fn support_compact(s:&Value)->Value{
    json!({"occurrences":s["occurrences"],"support_documents":s["documents"].as_array().map(Vec::len),
        "support_sentences":s["sentences"].as_array().map(Vec::len),
        "support_predicates":s["predicate_ids"].as_array().map(Vec::len),
        "example_document_ids":s["documents"].as_array().map(|x|x.iter().take(3).collect::<Vec<_>>())})
}
impl FrameIndex{
    fn new(rows:&[Value])->Res<Self>{
        let mut out=Self::default();
        for r in rows{
            let family=str_field(r,"family")?;
            let ordinal=usize_field(r,"ordinal")?;
            let f=&r["record"];let support=&r["support"];
            let lemma=str_field(f,"lemma")?;
            let voice=str_field(f,"voice")?;
            let roleset=str_field(f,"roleset")?;
            if !matches!(voice,"passive_syntax"|"nonpassive_syntax"){return Err("invalid role voice".into())}
            if family=="partial_roles"{
                out.partial.push(json!({"source":ROLE_SOURCE,"ordinal":ordinal,"record":f,
                    "support":support_compact(support),"used_to_synthesize_complete_frame":false}));
                continue;
            }
            if family!="frames"{return Err("unexpected role evidence family".into())}
            out.total_complete+=1;
            let source_slots=f["slots"].as_array().ok_or("complete role slots")?;
            let mut slots=vec![];let mut roles=vec![];let mut uposes=vec![];
            let mut usable=!source_slots.is_empty()&&source_slots.len()<=5;
            for x in source_slots{
                let s=slot(x)?;let role=str_field(x,"role")?;let upos=str_field(x,"upos")?;
                // This slice binds local nominal participants only. The
                // original observed clausal and nonlocal roles remain in
                // the source prior; no approximation as nominal participants.
                if !syn::event_argument(&s.relation)||!nominal_upos(upos)||!core_role(role){
                    usable=false;
                }
                slots.push(s);roles.push(role.to_owned());uposes.push(upos.to_owned());
            }
            if slots.windows(2).any(|p|p[0].side=="after"&&p[1].side=="before")||
                roles.iter().collect::<BTreeSet<_>>().len()!=roles.len(){usable=false}
            if !usable{out.unsupported_complete+=1;continue}
            let key=FrameKey{lemma:lemma.to_owned(),voice:voice.to_owned(),slots};
            let map=MappingKey{roleset:roleset.to_owned(),roles};
            out.groups.entry(key).or_default().entry(map).or_default().push(FrameSource{
                ordinal,uposes,record:f.clone(),support:support.clone()});
        }
        Ok(out)
    }
}

/// A source-supported nominal phrase with all syntactic alternatives that have
/// this exact extent/head/category and match case-marker evidence. Grouping
/// these alternatives changes no role assignment or mention boundary.
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,Serialize)]
struct MentionKey{start:usize,end:usize,head:usize,upos:String}
#[derive(Clone)]
struct Mention{
    key:MentionKey,
    variants:Vec<NominalMatch>,
}
fn case_matches(n:&NominalMatch,cases:&[String])->bool{
    let mut markers:Vec<_>=n.bindings.iter().filter(|b|syn::base(&b.relation)=="case").collect();
    markers.sort_by_key(|b|b.token);
    // Exact ordered case lemma sequence from the observed PropBank/UD role
    // frame. Lexical alternatives can support a marker; no synonyms/substitution.
    markers.len()==cases.len()&&markers.iter().zip(cases).all(|(m,l)|
        m.lexical_options.iter().any(|x|x.lemma==*l))
}
fn mention_matches(index:&A7bSyntaxIndex,ts:&[Token],start:usize,slot:&ArgSlot)->Res<Vec<Mention>>{
    let mut grouped=BTreeMap::<MentionKey,Vec<NominalMatch>>::new();
    for upos in ["NOUN","PROPN","PRON"]{
        let class=Class{upos:upos.into(),verb_form:None};
        for n in syn::nominal_matches(index,ts,start,&class,&slot.relation){
            if !case_matches(&n,&slot.case_lemmas){continue}
            let key=MentionKey{start,end:n.end,head:n.head,upos:upos.into()};
            let alternatives=grouped.entry(key).or_default();
            if alternatives.len()>=MAX_NOMINAL_ALTERNATIVES{return Err("nominal alternative budget".into())}
            alternatives.push(n);
        }
    }
    Ok(grouped.into_iter().map(|(key,variants)|Mention{key,variants}).collect())
}
#[derive(Clone,Default)]
struct Path{
    at:usize,
    predicate:Option<usize>,
    predicate_readings:Vec<Lex>,
    arguments:Vec<Mention>,
    auxiliary_bindings:Vec<Binding>,
}
fn shape_matches(s:&Shape,key:&FrameKey)->bool{
    if observed_voice(s)!=key.voice{return false}
    let slots:Vec<_>=s.children.iter().filter(|x|x.class.upos=="NOMINAL").collect();
    slots.len()==key.slots.len()&&slots.iter().zip(&key.slots).all(|(a,b)|a.side==b.side&&a.relation==b.relation)
}
fn parse_shape(index:&A7bSyntaxIndex,s:&Shape,key:&FrameKey,ts:&[Token])->Res<Vec<Path>>{
    if !shape_matches(s,key)||s.children.len()+1>ts.len(){return Ok(vec![])}
    let before=s.children.iter().filter(|x|x.side=="before").count();
    let mut seq:Vec<Option<&syn::Slot>>=s.children.iter().map(Some).collect();
    seq.insert(before,None);
    let mut paths=vec![Path::default()];
    let mut arg_index=0;
    for part in seq{
        let mut next=vec![];
        for mut p in paths{
            if p.at>=ts.len(){continue}
            match part{
                None=>{
                    let t=&ts[p.at];
                    let readings=syn::options(t,&s.head,false).into_iter().filter(|l|l.lemma==key.lemma).collect::<Vec<_>>();
                    if readings.is_empty(){continue}
                    p.predicate=Some(t.index);p.predicate_readings=readings;p.at+=1;next.push(p);
                }
                Some(slot) if slot.class.upos=="NOMINAL"=>{
                    let arg=&key.slots[arg_index];
                    for n in mention_matches(index,ts,p.at,arg)?{
                        let mut q=p.clone();q.at=n.key.end;q.arguments.push(n);next.push(q);
                        if next.len()>MAX_PATHS{return Err("event path budget".into())}
                    }
                }
                Some(slot)=>{
                    let t=&ts[p.at];let readings=syn::options(t,&slot.class,false);
                    if readings.is_empty(){continue}
                    p.auxiliary_bindings.push(Binding{token:t.index,class:slot.class.clone(),
                        relation:slot.relation.clone(),lexical_options:readings,nominal_head:false});
                    p.at+=1;next.push(p);
                }
            }
        }
        if part.is_some_and(|s|s.class.upos=="NOMINAL"){arg_index+=1}
        if next.len()>MAX_PATHS{return Err("event path budget".into())}
        paths=next;
        if paths.is_empty(){break}
    }
    Ok(paths.into_iter().filter(|p|p.at==ts.len()&&p.predicate.is_some()&&p.arguments.len()==key.slots.len()).collect())
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct EventKey{
    predicate:usize,lemma:String,roleset:String,voice:String,
    args:Vec<(String,ArgSlot,MentionKey)>,
}
#[derive(Default)]
struct Candidate{
    frame_sources:BTreeMap<usize,Value>,
    documents:BTreeSet<String>,sentences:BTreeSet<String>,predicates:BTreeSet<String>,
    exact_documents:BTreeSet<String>,
    occurrences:u64,
    predicate_readings:BTreeMap<String,Value>,
    syntax_proofs:BTreeMap<String,Value>,
    mention_proofs:Vec<BTreeMap<String,Value>>,
}
fn append_set(s:&mut BTreeSet<String>,a:&Value)->Res<()>{
    for x in a.as_array().ok_or("role support IDs")?{s.insert(x.as_str().ok_or("role support ID")?.into());}
    Ok(())
}
fn add_sources(c:&mut Candidate,sources:&[FrameSource],p:&Path)->Res<()>{
    for f in sources{
        // All source slots are directly observed core arguments with
        // nominal UPOS. Compatibility is exact or a licensed nominal
        // projection, not a role label or lexical-lemma transfer.
        let exact=f.uposes.iter().zip(&p.arguments).all(|(u,n)|u==&n.key.upos);
        if exact{append_set(&mut c.exact_documents,&f.support["documents"])?;}
        if !c.frame_sources.contains_key(&f.ordinal){
            c.occurrences=c.occurrences.checked_add(f.support["occurrences"].as_u64().ok_or("role occurrences")?).ok_or("role evidence overflow")?;
            append_set(&mut c.documents,&f.support["documents"])?;
            append_set(&mut c.sentences,&f.support["sentences"])?;
            append_set(&mut c.predicates,&f.support["predicate_ids"])?;
            c.frame_sources.insert(f.ordinal,json!({"source":ROLE_SOURCE,"ordinal":f.ordinal,
                "observed_nominal_uposes":f.uposes,"observed_frame":f.record,"nominal_compatibility":if exact{"exact_upos"}else{"licensed_nominal_projection"},
                "support":support_compact(&f.support),"support_digest":super::sha(&f.support)?}));
        }
    }
    Ok(())
}
fn insert_json(m:&mut BTreeMap<String,Value>,v:Value)->Res<()>{
    m.insert(serde_json::to_string(&v)?,v);
    Ok(())
}
fn add_path(c:&mut Candidate,s:&Shape,e:&Support,p:&Path)->Res<()>{
    for r in &p.predicate_readings{insert_json(&mut c.predicate_readings,serde_json::to_value(r)?)?;}
    insert_json(&mut c.syntax_proofs,json!({"source":SYNTAX_SOURCE,"projection":"nominal argument generic UPOS; ordered UD relation/side and verb/aux form retained",
        "shape":s,"support":e.value(),"auxiliary_bindings":p.auxiliary_bindings}))?;
    if c.mention_proofs.is_empty(){c.mention_proofs.resize_with(p.arguments.len(),BTreeMap::new)}
    if c.mention_proofs.len()!=p.arguments.len(){return Err("candidate mention count mismatch".into())}
    for (proof,n) in c.mention_proofs.iter_mut().zip(&p.arguments){
        for v in &n.variants{
            insert_json(proof,json!({"shape":v.shape,"support":v.evidence,"bindings":v.bindings}))?;
            if proof.len()>MAX_NOMINAL_ALTERNATIVES{return Err("candidate mention proof budget".into())}
        }
    }
    if c.syntax_proofs.len()>MAX_SYNTAX_MATCHES{return Err("candidate syntax proof budget".into())}
    Ok(())
}
fn token_span(t:&Token)->Value{json!({"token_index":t.index,"start_byte":t.start,"end_byte":t.end,"surface":t.surface})}
fn mention_value(s:&str,ts:&[Token],k:&MentionKey,proof:&BTreeMap<String,Value>)->Res<Value>{
    let head=ts.iter().find(|t|t.index==k.head).ok_or("mention head missing")?;
    let first=ts.get(k.start).ok_or("mention start missing")?;
    let last=ts.get(k.end.checked_sub(1).ok_or("empty mention")?).ok_or("mention end missing")?;
    let surface=s.get(first.start..last.end).ok_or("mention is not a UTF-8 byte span")?;
    let lexical:Vec<_>=head.lex.iter().filter(|r|r.upos==k.upos).collect();
    Ok(json!({"id":format!("sentence-mention-{}-{}-head{}",first.start,last.end,head.index),
        "scope":"sentence_local_mention_hypothesis","surface":surface,"start_byte":first.start,"end_byte":last.end,
        "head":token_span(head),"nominal_upos":k.upos,"head_lexical_readings":lexical,
        "unseen_orthographic_name_hypothesis":k.upos=="PROPN"&&lexical.iter().any(|r|r.unseen_name),
        "identity_resolved":false,"same_spelling_implies_identity":false,"global_named_entity_fact":false,
        "syntactic_alternatives":proof.values().cloned().collect::<Vec<_>>() }))
}
fn candidate_value(key:&EventKey,c:&Candidate,sentence:&str,ts:&[Token])->Res<Value>{
    let pred=ts.iter().find(|t|t.index==key.predicate).ok_or("predicate token missing")?;
    let mut args=vec![];
    for (i,(role,slot,m)) in key.args.iter().enumerate(){
        args.push(json!({"role":role,"roleset":key.roleset,"qualified_role":format!("{}:{}",key.roleset,role),
            "syntactic_relation":slot.relation,"side":slot.side,"case_lemmas":slot.case_lemmas,
            "mention":mention_value(sentence,ts,m,&c.mention_proofs[i])?}));
    }
    Ok(json!({"predicate":{"lemma":key.lemma,"span":token_span(pred),
        "lexical_readings":c.predicate_readings.values().cloned().collect::<Vec<_>>() },
        "roleset":key.roleset,"voice":key.voice,"arguments":args,
        "evidence":{"source":ROLE_SOURCE,"projection":PROJECTION,"complete_frame_records":c.frame_sources.values().cloned().collect::<Vec<_>>(),
            "occurrences":c.occurrences,"support_documents":c.documents.len(),"support_sentences":c.sentences.len(),
            "support_predicates":c.predicates.len(),"exact_upos_support_documents":c.exact_documents.len(),
            "example_document_ids":c.documents.iter().take(5).collect::<Vec<_>>(),
            "support_status":if c.documents.len()>=2{"multi_document_observed_mapping"}else{"single_document_observed_mapping"},
            "syntax_proofs":c.syntax_proofs.values().cloned().collect::<Vec<_>>()},
        "world_commitment":false,"semantic_role_meanings_resolved":false,
        "logical_polarity_scope_resolved":false}))
}
fn envelope(sentence:&str,status:&str,reason:&str,candidates:Vec<Value>,partial:Vec<Value>,detail:Value)->Value{
    let unique=candidates.len()==1&&candidates[0]["evidence"]["support_documents"].as_u64().is_some_and(|n|n>=2);
    json!({"status":status,"reason":reason,"input":sentence,"token_spans":super::chart::token_spans(sentence),
        "candidates":candidates,"candidate_count":candidates.len(),"selected_roleset":null,"selected_role_mapping":null,
        "unique_multi_document_candidate":unique,"partial_role_evidence":partial,"world_commitment":false,"semantic_role_meanings_resolved":false,"identity_resolved":false,"logical_polarity_scope_resolved":false,
        "partial_evidence_used_to_synthesize_complete_frame":false,"diagnostics":detail,
        "provenance":{"lexical_source":LEX_SOURCE,"syntax_source":SYNTAX_SOURCE,"semantic_source":ROLE_SOURCE,
            "lexical_artifact_sha256":LEX_ARTIFACT,"syntax_artifact_sha256":SYNTAX_ARTIFACT,"semantic_artifact_sha256":ROLE_ARTIFACT,
            "registered_source_priors":!reason.ends_with("_not_registered"),"asserted_world_fact":false,"support_is_probability":false},
        "note":"Bounded local event candidates. Exact roleset-specific numbered arguments only, no universal agent/theme interpretation, resolved identity, scope or world assertion."})
}
fn negation_possible(lattice:&Value)->bool{
    lattice["span_lattice"].as_array().is_some_and(|spans|spans.iter().any(|s|{
        ["exact_readings","case_variant_readings"].iter().any(|k|
            s[*k].as_array().is_some_and(|r|r.iter().any(|e|e["reading"]["feats"]["Polarity"]=="Neg")))||
        s["observed_wrapper_paths"].as_array().is_some_and(|r|r.iter().any(|w|
            w["components"].as_array().is_some_and(|cs|cs.iter().any(|c|c["reading"]["feats"]["Polarity"]=="Neg"))))
    }))
}
pub(super) fn decode_with(index:&A7bSyntaxIndex,sentence:&str,lattice:&Value,rows:&[Value])->Res<Value>{
    if lattice["text"].as_str()!=Some(sentence)||lattice["source_key"]!=LEX_SOURCE||lattice["world_commitment"]!=false{
        return Err("unverified lexical lattice or input mismatch".into())
    }
    let mut ts=syn::lexical_tokens(sentence,lattice)?;
    if ts.last().is_some_and(|t|t.surface=="."){ts.pop();}
    if ts.is_empty()||ts.len()>MAX_TOKENS{return Ok(envelope(sentence,"abstain","unsupported_token_budget",vec![],vec![],Value::Null))}
    // A possible observed negative cue, including a wrapper component, may
    // not be silently deleted or asserted positive by this local decoder.
    if negation_possible(lattice){return Ok(envelope(sentence,"abstain","possible_negative_scope_unsupported",vec![],vec![],Value::Null))}
    let verbs:BTreeSet<_>=ts.iter().flat_map(|t|t.lex.iter().filter(|l|l.upos=="VERB"&&!l.unseen_name).map(|l|l.lemma.clone())).collect();
    let frames=FrameIndex::new(rows)?;
    let detail=||json!({"lexical_verb_lemmas":verbs,"complete_frame_records_considered":frames.total_complete,
        "unsupported_nonlocal_complete_records":frames.unsupported_complete,
        "eligible_projected_frame_signatures":frames.groups.len(),"generic_ewt_event_shapes":index.generic_events.len()});
    if verbs.is_empty(){return Ok(envelope(sentence,"abstain","no_evidenced_verb_lemma",vec![],frames.partial.clone(),detail()))}
    if frames.groups.is_empty(){return Ok(envelope(sentence,"abstain","no_eligible_complete_observed_role_frame",vec![],frames.partial.clone(),detail()))}
    let mut candidates=BTreeMap::<EventKey,Candidate>::new();
    let mut matches=0usize;
    for (key,mappings) in &frames.groups{
        if !verbs.contains(&key.lemma){continue}
        for (shape,evidence) in &index.generic_events{
            if !shape_matches(shape,key){continue}
            let paths=match parse_shape(index,shape,key,&ts){
                Ok(p)=>p,Err(e)=>return Ok(envelope(sentence,"abstain","candidate_search_budget_exhausted",vec![],frames.partial.clone(),json!({"detail":e.to_string(),"inventory":detail()})))
            };
            for p in paths{
                matches+=1;
                if matches>MAX_SYNTAX_MATCHES{return Ok(envelope(sentence,"abstain","candidate_search_budget_exhausted",vec![],frames.partial.clone(),detail()))}
                let root=p.predicate.ok_or("complete syntax path missing predicate")?;
                for (m,sources) in mappings{
                    let event=EventKey{predicate:root,lemma:key.lemma.clone(),roleset:m.roleset.clone(),voice:key.voice.clone(),
                        args:m.roles.iter().cloned().zip(key.slots.iter().cloned()).zip(p.arguments.iter().map(|n|n.key.clone())).map(|((r,s),n)|(r,s,n)).collect()};
                    let c=candidates.entry(event).or_default();
                    add_sources(c,sources,&p)?;
                    if let Err(e)=add_path(c,shape,evidence,&p){
                        return Ok(envelope(sentence,"abstain","candidate_search_budget_exhausted",vec![],frames.partial.clone(),json!({"detail":e.to_string(),"inventory":detail()})))
                    }
                    if candidates.len()>MAX_CANDIDATES{return Ok(envelope(sentence,"abstain","candidate_search_budget_exhausted",vec![],frames.partial.clone(),detail()))}
                }
            }
        }
    }
    let results=candidates.iter().map(|(k,c)|candidate_value(k,c,sentence,&ts)).collect::<Res<Vec<_>>>()?;
    let (status,reason)=if results.is_empty(){("abstain","no_compatible_complete_observed_role_frame")}
        else if results.len()>1{("ambiguous_role_candidates","competing_roleset_or_mapping_or_mention_candidates")}
        else if results[0]["evidence"]["support_documents"].as_u64().is_some_and(|n|n>=2){("candidate","unique_multi_document_observed_mapping")}
        else{("under_supported_role_candidate","single_document_observed_mapping")};
    let mut diagnostics=detail();diagnostics["matched_syntax_paths"]=json!(matches);
    Ok(envelope(sentence,status,reason,results,frames.partial,diagnostics))
}
impl Store{
    pub fn a7f_decode(&self,sentence:&str)->Res<Value>{
        if self.a7b_syntax_cache.get().is_none(){
            let patterns=self.syntax_patterns()?;
            if patterns.is_empty(){return Ok(envelope(sentence,"abstain","ewt_syntax_not_registered",vec![],vec![],Value::Null))}
            let _=self.a7b_syntax_cache.set(A7bSyntaxIndex::from_patterns(&patterns)?);
        }
        self.syntax_cache_integrity()?;
        let index=self.a7b_syntax_cache.get().ok_or("A7f syntax cache missing")?;
        let lattice=self.ewt_lexicon_lookup(sentence)?;
        if !lattice["span_lattice"].is_array(){return Ok(envelope(sentence,"abstain","ewt_lexicon_not_registered",vec![],vec![],Value::Null))}
        let ts=syn::lexical_tokens(sentence,&lattice)?;
        let lemmas:BTreeSet<_>=ts.iter().flat_map(|t|t.lex.iter().filter(|l|l.upos=="VERB"&&!l.unseen_name).map(|l|l.lemma.clone())).collect();
        let rows=self.role_prior_records_for(&lemmas)?;
        if rows.is_empty()&&self.role_prior_summary()?["status"]=="not_registered"{
            return Ok(envelope(sentence,"abstain","semantic_role_prior_not_registered",vec![],vec![],Value::Null))
        }
        let mut result=decode_with(index,sentence,&lattice,&rows)?;
        // Report the actually registered lexical variant (private original or
        // reviewed public filtered seed), never claim the other digest.
        result["provenance"]["lexical_artifact_sha256"]=lattice["source_artifact_sha256"].clone();
        Ok(result)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    fn candidate<'a>(r:&'a Value,roleset:&str,voice:&str,roles:&[(&str,&str)])->Option<&'a Value>{
        r["candidates"].as_array()?.iter().find(|c|{
            c["roleset"]==roleset&&c["voice"]==voice&&
            c["arguments"].as_array().is_some_and(|a|a.len()==roles.len()&&a.iter().zip(roles).all(|(x,(role,head))|
                x["role"]==*role&&x["mention"]["head"]["surface"]==*head))
        })
    }
    fn check_spans(r:&Value,text:&str){
        for t in r["token_spans"].as_array().unwrap(){
            let a=usize_field(t,"start_byte").unwrap();let b=usize_field(t,"end_byte").unwrap();
            assert_eq!(text.get(a..b),t["surface"].as_str());
        }
        for c in r["candidates"].as_array().unwrap(){
            let p=&c["predicate"]["span"];
            assert_eq!(text.get(usize_field(p,"start_byte").unwrap()..usize_field(p,"end_byte").unwrap()),p["surface"].as_str());
            for a in c["arguments"].as_array().unwrap(){
                let m=&a["mention"];let h=&m["head"];
                assert_eq!(text.get(usize_field(m,"start_byte").unwrap()..usize_field(m,"end_byte").unwrap()),m["surface"].as_str());
                assert_eq!(text.get(usize_field(h,"start_byte").unwrap()..usize_field(h,"end_byte").unwrap()),h["surface"].as_str());
                assert_eq!(m["identity_resolved"],false);
            }
            assert_eq!(c["world_commitment"],false);
            assert_eq!(c["semantic_role_meanings_resolved"],false);
            assert!(c["evidence"]["complete_frame_records"].as_array().unwrap().iter().all(|e|{
                e["observed_frame"]["roleset"]==c["roleset"]&&e["observed_frame"]["lemma"]==c["predicate"]["lemma"]&&
                e["support_digest"].as_str().is_some_and(|d|d.len()==64)
            }));
        }
        assert_eq!(r["partial_evidence_used_to_synthesize_complete_frame"],false);
        assert!(r["selected_roleset"].is_null()&&r["selected_role_mapping"].is_null());
    }
    #[test]fn real_registered_a7f_development_smoke(){
        // Authored, explicitly exposed probes chosen from actual TRAIN role
        // frame inventory, not from any frozen or prospective held-out gate.
        let Some(p)=std::env::var_os("IDEA_A7F_DECODER_SMOKE_DB")else{
            eprintln!("disposable registered v7d development DB not supplied; integration smoke not run");return
        };
        let store=Store::open(std::path::Path::new(&p)).unwrap();
        let text="Mávren arrived.";
        let r=store.a7f_decode(text).unwrap();check_spans(&r,text);
        assert!(candidate(&r,"arrive.01","nonpassive_syntax",&[("ARG1","Mávren")]).is_some(),"{text}: {r}");
        // Intransitive nsubj is acquired ARG1 here, not ARG0/Agent.
        let text="Mávren wrote a letter.";
        let r=store.a7f_decode(text).unwrap();check_spans(&r,text);
        let c=candidate(&r,"write.01","nonpassive_syntax",&[("ARG0","Mávren"),("ARG1","letter")]).unwrap_or_else(||panic!("{text}: {r}"));
        assert_eq!(c["arguments"][1]["mention"]["surface"],"a letter");
        let text="Mávren followed Tolvi.";
        let r=store.a7f_decode(text).unwrap();check_spans(&r,text);
        assert_eq!(r["status"],"ambiguous_role_candidates","{text}: {r}");
        assert!(candidate(&r,"follow.01","nonpassive_syntax",&[("ARG1","Mávren"),("ARG2","Tolvi")]).is_some(),"{text}: {r}");
        assert!(candidate(&r,"follow.02","nonpassive_syntax",&[("ARG0","Mávren"),("ARG1","Tolvi")]).is_some(),"{text}: {r}");
        let text="Mávren was surrounded by Tolvi.";
        let r=store.a7f_decode(text).unwrap();check_spans(&r,text);
        let c=candidate(&r,"surround.01","passive_syntax",&[("ARG2","Mávren"),("ARG1","Tolvi")]).unwrap_or_else(||panic!("{text}: {r}"));
        assert_eq!(c["arguments"][1]["case_lemmas"],json!(["by"]));
        // Same spelling within a sentence is not an identity assertion.
        let text="Mávren followed Mávren.";
        let r=store.a7f_decode(text).unwrap();check_spans(&r,text);
        let c=candidate(&r,"follow.02","nonpassive_syntax",&[("ARG0","Mávren"),("ARG1","Mávren")]).unwrap_or_else(||panic!("{text}: {r}"));
        assert_ne!(c["arguments"][0]["mention"]["id"],c["arguments"][1]["mention"]["id"]);
        for text in ["Mávren flarbed Tolvi.","Mávren did not follow Tolvi.","Mávren followed Tolvi?","Mávren was surrounded toward Tolvi."]{
            let r=store.a7f_decode(text).unwrap();check_spans(&r,text);
            assert_eq!(r["status"],"abstain","{text}: {r}");
        }
        // Keep A7b regressions exact by running its preexisting independent
        // authored smoke function in the separate library test filter.
        store.close().unwrap();
    }
}
