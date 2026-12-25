//! A7c: dynamic discourse proposals above the typed discourse core.
//! This layer consumes proposed lexical/type/scope evidence, not raw-English
//! parses. It makes no global identity decisions and never learns absence of
//! a claim as negation. Candidate diagnostics are suitable for Grafeo records.
use super::discourse::{Claim, ClaimId, Commitment, Discourse, EntityId, Modality, Outcome, Polarity, Query, Reference, Span, TimeId};
use serde_json::{Value,json};
use std::collections::{BTreeMap,BTreeSet};

pub type Checked<T>=std::result::Result<T,String>;
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum MentionStyle {
    NamedAlias(String), Definite, Pronoun, Demonstrative,
}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct FeatureRequirement {
    /// A typed feature label, not a string test against a person's name.
    pub feature:String,
    pub positive:bool,
    pub evidence:Span,
}
/// A closed local domain must be explicitly supplied by a semantic producer.
/// A matching noun, a previously mentioned entity, or an exact name does not
/// establish closure. `members` is a *domain declaration proposal*, not proof
/// that unrestricted English was interpreted correctly.
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum EntityDomain {
    Open,
    ExplicitEnumeration {members:BTreeSet<EntityId>, evidence:Span},
}
/// Pointing/identity evidence is explicitly typed. The reasoner never derives
/// this from recency, spelling, a gender stereotype, or a lexical prior.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct IdentityLink {pub target:EntityId,pub evidence:Span,pub grounds:Vec<Span>}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct EntityProposal {
    pub mention:Span,
    pub style:MentionStyle,
    pub requirements:Vec<FeatureRequirement>,
    pub domain:EntityDomain,
    pub explicit_identity:Option<IdentityLink>,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct CandidateEvidence {
    pub entity:EntityId,
    pub introduced:Span,
    pub alias_matches:Vec<Span>,
    pub matching:Vec<String>,
    pub opposing:Vec<String>,
    pub unknown:Vec<String>,
    pub conflicting:Vec<String>,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ReferenceDecision {
    ResolvedLocal, OpenCandidates, AmbiguousLocal, NoSupportedCandidate,
    ConflictingEvidence, InvalidDomain,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct EntityResolution {
    pub decision:ReferenceDecision,
    pub reference:Reference<EntityId>,
    pub candidates:Vec<CandidateEvidence>,
    pub excluded:Vec<CandidateEvidence>,
    pub note:String,
}
fn local_prior(s:&Span,m:&Span)->bool{s.source==m.source&&s.end<=m.start}
fn local_evidence(d:&Discourse,s:&Span,m:&Span)->Checked<()> {
    d.surface(s)?;
    if s.source!=m.source||s.end>m.end{return Err("reference evidence is outside the local discourse prefix".into())}Ok(())
}
fn polarity_label(f:&FeatureRequirement)->String{if f.positive{f.feature.clone()}else{format!("!{}",f.feature)}}
fn examine_features(features:&BTreeSet<String>,requirements:&[FeatureRequirement],out:&mut CandidateEvidence){
    for r in requirements {
        let neg=format!("!{}",r.feature);let pos=features.contains(&r.feature);let neg=features.contains(&neg);let label=polarity_label(r);
        if pos&&neg{out.conflicting.push(label)}else if !pos&&!neg{out.unknown.push(label)}else if pos==r.positive{out.matching.push(label)}else{out.opposing.push(label)}
    }
}
fn span_json(s:&Span)->Value{json!({"source":s.source,"start_byte":s.start,"end_byte":s.end})}
fn candidate_json(c:&CandidateEvidence)->Value{json!({"entity":c.entity.0,"introduced":span_json(&c.introduced),"alias_matches":c.alias_matches.iter().map(span_json).collect::<Vec<_>>(),"matching":c.matching,"opposing":c.opposing,"unknown":c.unknown,"conflicting":c.conflicting})}
impl EntityResolution {
    pub fn to_json(&self)->Value{json!({"decision":format!("{:?}",self.decision),"reference":{"mention":span_json(&self.reference.mention),"candidates":self.reference.candidates.iter().map(|x|x.0).collect::<Vec<_>>(),"exhaustive":self.reference.exhaustive,"resolved":self.reference.resolved().map(|x|x.0),"grounds":self.reference.grounds.iter().map(span_json).collect::<Vec<_>>()},"candidates":self.candidates.iter().map(candidate_json).collect::<Vec<_>>(),"excluded":self.excluded.iter().map(candidate_json).collect::<Vec<_>>(),"note":self.note})}
}
/// Enumerate prior local witnesses. A feature absent from a partial inventory
/// is unknown, not false. Both positive and negative evidence for a feature
/// is a conflict, not a reason to choose one. Cross-document entities and
/// future mentions are excluded before any lexical comparison.
pub fn resolve_entity(d:&Discourse,p:&EntityProposal)->Checked<EntityResolution>{
    let surface=d.surface(&p.mention)?;
    if let MentionStyle::NamedAlias(n)=&p.style {if n!=surface||n.is_empty(){return Err("named alias proposal does not match mention text".into())}}
    let mut grounds=Vec::new();let mut required=BTreeMap::new();let mut contradictory_requirements=false;
    for r in &p.requirements {
        if r.feature.is_empty()||r.feature.starts_with('!'){return Err("invalid requirement feature label".into())}
        local_evidence(d,&r.evidence,&p.mention)?;grounds.push(r.evidence.clone());
        if required.insert(r.feature.clone(),r.positive).is_some_and(|old|old!=r.positive){contradictory_requirements=true;}
    }
    let prior:BTreeSet<_>=d.entities().filter(|e|local_prior(&e.introduced,&p.mention)).map(|e|e.id).collect();
    let (domain,closed)=match &p.domain {
        EntityDomain::Open=>(prior.clone(),false),
        EntityDomain::ExplicitEnumeration{members,evidence}=>{
            local_evidence(d,evidence,&p.mention)?;grounds.push(evidence.clone());
            if !members.is_subset(&prior){return Err("explicit entity domain contains nonlocal or non-antecedent identity".into())}
            (members.clone(),true)
        }
    };
    let identity=if let Some(link)=&p.explicit_identity {
        local_evidence(d,&link.evidence,&p.mention)?;
        if link.grounds.is_empty(){return Err("explicit identity link lacks independent grounds".into())}
        for g in &link.grounds {local_evidence(d,g,&p.mention)?;grounds.push(g.clone());}
        if !domain.contains(&link.target){return Err("explicit identity target not in local antecedent domain".into())}
        let target=d.entities().find(|e|e.id==link.target).ok_or("unknown explicit identity target")?;
        if !link.grounds.iter().any(|g|local_prior(g,&p.mention)&&(g==&target.introduced||target.aliases.iter().any(|a|g==&a.evidence))){return Err("explicit identity link lacks target-specific antecedent evidence".into())}
        grounds.push(link.evidence.clone());Some(link.target)
    }else{None};
    let mut accepted=Vec::new();let mut excluded=Vec::new();
    for e in d.entities().filter(|e|domain.contains(&e.id)) {
        let alias_matches=match &p.style{MentionStyle::NamedAlias(n)=>e.aliases.iter().filter(|a|a.text==*n&&local_prior(&a.evidence,&p.mention)).map(|a|a.evidence.clone()).collect(),_=>vec![]};
        let mut c=CandidateEvidence{entity:e.id,introduced:e.introduced.clone(),alias_matches,matching:vec![],opposing:vec![],unknown:vec![],conflicting:vec![]};
        examine_features(&e.features,&p.requirements,&mut c);
        let alias_mismatch=matches!(p.style,MentionStyle::NamedAlias(_))&&c.alias_matches.is_empty();
        // Explicit identity may legitimately link a new name to a previous
        // entity, but ordinary alias comparisons cannot establish identity.
        let explicit=identity==Some(e.id);
        let disqualified=identity.is_some_and(|id|id!=e.id)||(!explicit&&(alias_mismatch||(!c.opposing.is_empty()&&c.conflicting.is_empty())));
        if disqualified{excluded.push(c)}else{grounds.push(c.introduced.clone());grounds.extend(c.alias_matches.clone());accepted.push(c)}
    }
    grounds.sort();grounds.dedup();
    let ids:BTreeSet<_>=accepted.iter().map(|c|c.entity).collect();
    let conflict=contradictory_requirements||accepted.iter().any(|c|!c.conflicting.is_empty()||!c.opposing.is_empty());
    let unknown=accepted.iter().any(|c|!c.unknown.is_empty());
    // An explicit semantic identity link resolves its local target, but
    // conflicting type evidence still blocks an unqualified reference.
    // A name match alone never closes the domain, even if an enumeration of
    // known antecedents was provided: the name may denote a new entity.
    let exhausts=(identity.is_some()&&!conflict)|| (closed && !matches!(p.style,MentionStyle::NamedAlias(_))&&!conflict&&!unknown);
    let reference=d.entity_reference(ids,exhausts,p.mention.clone(),grounds)?;
    let decision=if conflict{ReferenceDecision::ConflictingEvidence}else if reference.resolved().is_some(){ReferenceDecision::ResolvedLocal}else if reference.candidates.is_empty(){ReferenceDecision::NoSupportedCandidate}else if reference.candidates.len()>1{ReferenceDecision::AmbiguousLocal}else{ReferenceDecision::OpenCandidates};
    let note=match decision{ReferenceDecision::ResolvedLocal=>"Resolved only under explicit local identity/domain evidence; not a world identity.",ReferenceDecision::ConflictingEvidence=>"Incompatible positive/negative feature or identity evidence; no forced reference.",ReferenceDecision::NoSupportedCandidate=>"No supported antecedent in this discourse; not proof of nonexistence.",_=>"Candidate reference only; unresolved alternatives or a new referent remain possible."}.into();
    Ok(EntityResolution{decision,reference,candidates:accepted,excluded,note})
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub enum TemporalStyle {ExactLabel(String),Anaphor,Demonstrative}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct TimeProposal {pub mention:Span,pub style:TemporalStyle,pub explicit_identity:Option<(TimeId,Vec<Span>)>,pub local_domain:Option<(BTreeSet<TimeId>,Span)>}
/// Identical day labels are not dates. Without explicit local closure or an
/// evidenced link, even a singleton label match is an open candidate.
pub fn resolve_time(d:&Discourse,p:&TimeProposal)->Checked<Reference<TimeId>>{
    let mention=d.surface(&p.mention)?;
    if let TemporalStyle::ExactLabel(n)=&p.style{if n!=mention||n.is_empty(){return Err("time label mismatch".into())}}
    let prior:BTreeSet<_>=d.times().filter(|t|local_prior(&t.introduced,&p.mention)).map(|t|t.id).collect();
    let mut grounds=Vec::new();
    let (domain,closed)=if let Some((ids,span))=&p.local_domain{local_evidence(d,span,&p.mention)?;grounds.push(span.clone());if !ids.is_subset(&prior){return Err("nonlocal time domain".into())}(ids.clone(),true)}else{(prior,false)};
    let explicit=if let Some((id,basis))=&p.explicit_identity{if basis.is_empty()||!domain.contains(id){return Err("unresolved or nonlocal explicit time link".into())}for g in basis{local_evidence(d,g,&p.mention)?;grounds.push(g.clone());}let t=d.times().find(|t|t.id==*id).ok_or("unknown explicit time target")?;if !basis.contains(&t.introduced){return Err("time link lacks target-specific antecedent evidence".into())}Some(*id)}else{None};
    let mut candidates=BTreeSet::new();
    for t in d.times().filter(|t|domain.contains(&t.id)){
        if explicit.is_some_and(|id|id!=t.id){continue}
        if explicit.is_none()&&matches!(&p.style,TemporalStyle::ExactLabel(n) if n!=&t.label){continue}
        candidates.insert(t.id);grounds.push(t.introduced.clone());
    }
    grounds.sort();grounds.dedup();
    d.time_reference(candidates,explicit.is_some()||(closed&&!matches!(p.style,TemporalStyle::ExactLabel(_))),p.mention.clone(),grounds)
}

/// The producer explicitly describes possible scopes for each negative cue.
/// This does not claim the decoder correctly analyzed raw English. Alternatives
/// remain immutable diagnostics until independently supported evidence resolves
/// them; no missing observation is treated as a negative cue.
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum NegativeTarget {
    /// Negate exactly the typed proposition (including its current modality
    /// and nesting depth); never lift it to the outer actual world.
    ClaimContent {modality:Modality,scope_depth:usize},
    AttitudeOccurrence {scope_depth:usize},
    ParticipantExistence, QuantifierScope, OtherOrUnknown,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct NegativeCue {pub marker:Span,pub basis:Vec<Span>,pub alternatives:BTreeSet<NegativeTarget>,pub scope_exhaustive:bool}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum PolarityProposal {Positive {evidence:Span},Negative {cues:Vec<NegativeCue>},Uncertain {evidence:Vec<Span>}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ClaimDecision {RecordedPassageCandidate,UnresolvedNegationScope,UnsupportedPolarity,InvalidEvidence}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ClaimProposalResult {pub decision:ClaimDecision,pub claim_id:Option<ClaimId>,pub negative_cues:Vec<NegativeCue>,pub polarity_evidence:Vec<Span>,pub note:String}
impl ClaimProposalResult {
    pub fn to_json(&self)->Value{json!({"decision":format!("{:?}",self.decision),"claim_id":self.claim_id.map(|x|x.0),"polarity_evidence":self.polarity_evidence.iter().map(span_json).collect::<Vec<_>>(),"negative_cues":self.negative_cues.iter().map(|c|json!({"marker":span_json(&c.marker),"basis":c.basis.iter().map(span_json).collect::<Vec<_>>(),"alternatives":c.alternatives.iter().map(|a|format!("{:?}",a)).collect::<Vec<_>>(),"scope_exhaustive":c.scope_exhaustive})).collect::<Vec<_>>(),"note":self.note,"asserted_world_fact":false})}
}
fn claim_evidence(d:&Discourse,c:&Claim,s:&Span)->Checked<()> {
    d.surface(s)?;if s.source!=c.whole_evidence.source||s.start<c.whole_evidence.start||s.end>c.whole_evidence.end{return Err("polarity evidence outside claim span".into())}Ok(())
}
/// Accept only one explicit negative cue with an exhaustive singleton scope
/// pointing to exactly the typed claim content. More complex negation (scope
/// alternatives, double negation, quantifiers, negated reporting) is retained
/// diagnostically and NOT entered in the discourse claim register.
pub fn record_claim_proposal(d:&mut Discourse,claim:Claim,p:PolarityProposal)->Checked<ClaimProposalResult>{
    d.surface(&claim.whole_evidence)?;
    if claim.commitment!=Commitment::PassageClaimOnly{return Err("A7c accepts passage claims only; observations remain separate".into())}
    let mut cues=Vec::new();let mut evidence=Vec::new();
    let (decision,note)=match p {
        PolarityProposal::Positive{evidence:s}=>{
            claim_evidence(d,&claim,&s)?;evidence.push(s);
            if claim.polarity!=Polarity::Positive{(ClaimDecision::UnsupportedPolarity,"Positive proposal conflicts with typed claim polarity.")}else{(ClaimDecision::RecordedPassageCandidate,"Positive typed claim candidate; no world truth assertion.")}
        }
        PolarityProposal::Uncertain{evidence:spans}=>{
            for s in spans{claim_evidence(d,&claim,&s)?;evidence.push(s);}
            (ClaimDecision::UnsupportedPolarity,"Uncertain polarity is not a recorded positive or negative claim.")
        }
        PolarityProposal::Negative{cues:negative}=>{
            for c in &negative {claim_evidence(d,&claim,&c.marker)?;evidence.push(c.marker.clone());for s in &c.basis{claim_evidence(d,&claim,s)?;evidence.push(s.clone());}}
            let expected=NegativeTarget::ClaimContent{modality:claim.modality,scope_depth:claim.scope.len()};
            let exact=negative.len()==1&&negative[0].scope_exhaustive&&negative[0].basis.iter().any(|b|b!=&negative[0].marker)&&negative[0].alternatives==BTreeSet::from([expected]);
            cues=negative;
            if !exact{(ClaimDecision::UnresolvedNegationScope,"Negative cue retained but scope is not a unique supported current proposition; no negation asserted.")}
            else if claim.polarity!=Polarity::Negative{(ClaimDecision::UnsupportedPolarity,"Negative proposal conflicts with typed claim polarity.")}
            else{(ClaimDecision::RecordedPassageCandidate,"Explicit scoped negative passage candidate; not absence of evidence.")}
        }
    };
    evidence.sort();evidence.dedup();
    let claim_id=if decision==ClaimDecision::RecordedPassageCandidate{Some(d.record_claim(claim)?)}else{None};
    Ok(ClaimProposalResult{decision,claim_id,negative_cues:cues,polarity_evidence:evidence,note:note.into()})
}
/// Only accepted typed claims enter ordinary query reasoning. An unresolved
/// polarity proposal never changes missing evidence into a contradiction.
pub fn query_with_proposals(d:&Discourse,q:&Query,pending:&[ClaimProposalResult])->Value{
    let answer=d.query(q);
    json!({"outcome":format!("{:?}",answer.outcome),"contradiction_from_explicit_recorded_claim":answer.outcome==Outcome::ContradictedByClaim||answer.outcome==Outcome::ConflictingClaims,"supported_claim_ids":answer.supported.iter().map(|e|e.claim.0).collect::<Vec<_>>(),"contradicted_claim_ids":answer.contradicted.iter().map(|e|e.claim.0).collect::<Vec<_>>(),"unresolved_reference_claim_ids":answer.unresolved.iter().map(|e|e.claim.0).collect::<Vec<_>>(),"unrecorded_proposals":pending.iter().filter(|r|r.claim_id.is_none()).map(ClaimProposalResult::to_json).collect::<Vec<_>>(),"note":"Pending uncertain proposals are diagnostic only. No closed-world negation."})
}

/// Authored A7c exposure ledger: all text-bearing examples in these tests.
/// These are development smoke cases, not held-out evaluation data.
pub const AUTHORED_EXAMPLES:&[&str]=&[
    "Nora met Nora. Nora waved.",
    "Nora waved.",
    "A robot met a painter. That one waved. She smiled.",
    "A robot was identified. That robot waved.",
    "Monday was noted. Monday was noted. That day passed.",
    "Mara met a robot on Monday. Mara did not inspect the robot on Monday.",
    "Mara met a robot on Monday. Mara did not say she inspected the robot on Monday.",
    "Mara helped a robot.",
    "That robot waved.",
];
#[cfg(test)]
mod tests {
    use super::*;
    use super::super::discourse::{Commitment,SourceKind,Slot,TimeSlot};
    fn span(source:&str,text:&str,needle:&str,n:usize)->Span{let(start,_)=text.match_indices(needle).nth(n).unwrap();Span{source:source.into(),start,end:start+needle.len()}}
    fn f(xs:&[&str])->BTreeSet<String>{xs.iter().map(|x|(*x).into()).collect()}
    fn prop(mention:Span,style:MentionStyle)->EntityProposal{EntityProposal{mention,style,requirements:vec![],domain:EntityDomain::Open,explicit_identity:None}}
    #[test]fn same_name_ambiguity_and_cross_document_isolation(){
        let p=AUTHORED_EXAMPLES[0];let q=AUTHORED_EXAMPLES[1];let mut d=Discourse::default();d.add_source("p",p,SourceKind::Passage).unwrap();d.add_source("q",q,SourceKind::Passage).unwrap();
        let a=d.introduce_entity("Nora",f(&["person"]),span("p",p,"Nora",0)).unwrap();let b=d.introduce_entity("Nora",f(&["person"]),span("p",p,"Nora",1)).unwrap();let c=d.introduce_entity("Nora",f(&["person"]),span("q",q,"Nora",0)).unwrap();
        let mut proposal=prop(span("p",p,"Nora",2),MentionStyle::NamedAlias("Nora".into()));
        let r=resolve_entity(&d,&proposal).unwrap();assert_eq!(r.decision,ReferenceDecision::AmbiguousLocal);assert_eq!(r.reference.candidates,BTreeSet::from([a,b]));assert!(!r.reference.candidates.contains(&c));assert_eq!(r.reference.resolved(),None);
        proposal.domain=EntityDomain::ExplicitEnumeration{members:BTreeSet::from([a]),evidence:span("p",p,"Nora met Nora",0)};
        let r=resolve_entity(&d,&proposal).unwrap();assert_eq!(r.reference.resolved(),None);assert_eq!(r.decision,ReferenceDecision::OpenCandidates);
        proposal.explicit_identity=Some(IdentityLink{target:c,evidence:proposal.mention.clone(),grounds:vec![span("p",p,"Nora met Nora",0)]});assert!(resolve_entity(&d,&proposal).is_err());
    }
    #[test]fn demonstrative_and_pronoun_require_evidence_not_recency(){
        let p=AUTHORED_EXAMPLES[2];let mut d=Discourse::default();d.add_source("p",p,SourceKind::Passage).unwrap();
        let a=d.introduce_entity("A robot",f(&["object","!person"]),span("p",p,"A robot",0)).unwrap();let b=d.introduce_entity("a painter",f(&["person"]),span("p",p,"a painter",0)).unwrap();
        let mut proposal=prop(span("p",p,"That one",0),MentionStyle::Demonstrative);
        assert_eq!(resolve_entity(&d,&proposal).unwrap().reference.candidates,BTreeSet::from([a,b]));
        proposal.requirements.push(FeatureRequirement{feature:"person".into(),positive:true,evidence:proposal.mention.clone()});
        let r=resolve_entity(&d,&proposal).unwrap();assert_eq!(r.reference.candidates,BTreeSet::from([b]));assert_eq!(r.reference.resolved(),None);assert_eq!(r.excluded[0].entity,a);
        proposal.explicit_identity=Some(IdentityLink{target:b,evidence:proposal.mention.clone(),grounds:vec![span("p",p,"a painter",0)]});
        assert_eq!(resolve_entity(&d,&proposal).unwrap().decision,ReferenceDecision::ResolvedLocal);
        let mut pronoun=prop(span("p",p,"She",0),MentionStyle::Pronoun);pronoun.requirements.push(FeatureRequirement{feature:"female".into(),positive:true,evidence:pronoun.mention.clone()});
        assert_eq!(resolve_entity(&d,&pronoun).unwrap().reference.candidates,BTreeSet::from([a,b])); // no typed gender evidence; name/species stereotypes forbidden
    }
    #[test]fn explicit_closed_domain_can_resolve_definite_but_conflict_blocks(){
        let p=AUTHORED_EXAMPLES[3];let mut d=Discourse::default();d.add_source("p",p,SourceKind::Passage).unwrap();
        let a=d.introduce_entity("A robot",f(&["robot"]),span("p",p,"A robot",0)).unwrap();let mut proposal=prop(span("p",p,"That robot",0),MentionStyle::Definite);
        proposal.requirements.push(FeatureRequirement{feature:"robot".into(),positive:true,evidence:proposal.mention.clone()});
        assert_eq!(resolve_entity(&d,&proposal).unwrap().decision,ReferenceDecision::OpenCandidates);
        proposal.domain=EntityDomain::ExplicitEnumeration{members:BTreeSet::from([a]),evidence:span("p",p,"A robot was identified",0)};
        assert_eq!(resolve_entity(&d,&proposal).unwrap().reference.resolved(),Some(a));
        proposal.requirements.push(FeatureRequirement{feature:"robot".into(),positive:false,evidence:proposal.mention.clone()});
        let r=resolve_entity(&d,&proposal).unwrap();assert_eq!(r.decision,ReferenceDecision::ConflictingEvidence);assert_eq!(r.reference.resolved(),None);
    }
    #[test]fn two_day_labels_are_distinct_and_time_anaphora_not_guessed(){
        let p=AUTHORED_EXAMPLES[4];let mut d=Discourse::default();d.add_source("p",p,SourceKind::Passage).unwrap();let a=d.introduce_time("Monday",None,span("p",p,"Monday",0)).unwrap();let b=d.introduce_time("Monday",None,span("p",p,"Monday",1)).unwrap();let mention=span("p",p,"That day",0);
        let mut proposal=TimeProposal{mention:mention.clone(),style:TemporalStyle::Anaphor,explicit_identity:None,local_domain:None};assert_eq!(resolve_time(&d,&proposal).unwrap().candidates,BTreeSet::from([a,b]));assert_eq!(resolve_time(&d,&proposal).unwrap().resolved(),None);
        proposal.explicit_identity=Some((a,vec![span("p",p,"Monday",0)]));assert_eq!(resolve_time(&d,&proposal).unwrap().resolved(),Some(a));
    }
    fn negative_fixture(p:&str,said:bool)->(Discourse,Claim,Query,Span){
        let mut d=Discourse::default();d.add_source("p",p,SourceKind::Passage).unwrap();let a=d.introduce_entity("Mara",f(&["person"]),span("p",p,"Mara",0)).unwrap();let b=d.introduce_entity("a robot",f(&["robot"]),span("p",p,"a robot",0)).unwrap();let t=d.introduce_time("Monday",None,span("p",p,"Monday",0)).unwrap();
        let start=p.find(". ").unwrap()+2;let whole=Span{source:"p".into(),start,end:p.len()};let marker=span("p",p,"not",0);
        let agent=d.entity_reference(BTreeSet::from([a]),true,span("p",p,if said{"she"}else{"Mara"},if said{0}else{1}),vec![span("p",p,"Mara",0)]).unwrap();
        let theme=d.entity_reference(BTreeSet::from([b]),true,span("p",p,"the robot",0),vec![span("p",p,"a robot",0)]).unwrap();let time=d.time_reference(BTreeSet::from([t]),true,span("p",p,"Monday",1),vec![span("p",p,"Monday",0)]).unwrap();
        let claim=Claim{predicate:"inspect".into(),agent:Some(agent),theme:Some(theme),recipient:None,event_time:Some(time),planned_for:None,polarity:Polarity::Negative,modality:Modality::Occurrence,scope:vec![],predicate_evidence:span("p",p,if said{"inspected"}else{"inspect"},0),whole_evidence:whole,commitment:Commitment::PassageClaimOnly};
        let q=Query{predicate:"inspect".into(),agent:Slot::Exact(a),theme:Slot::Exact(b),recipient:Slot::Any,time:TimeSlot::Event(Slot::Exact(t)),polarity:Polarity::Positive,modality:Modality::Occurrence,scope:vec![],source:Some("p".into())};
        (d,claim,q,marker)
    }
    #[test]fn explicit_scoped_negation_contradicts_but_missing_is_unknown(){
        let (mut d,c,q,marker)=negative_fixture(AUTHORED_EXAMPLES[5],false);
        assert_eq!(d.query(&q).outcome,Outcome::MissingEvidence);
        let cue=NegativeCue{marker,basis:vec![c.whole_evidence.clone()],alternatives:BTreeSet::from([NegativeTarget::ClaimContent{modality:Modality::Occurrence,scope_depth:0}]),scope_exhaustive:true};
        let r=record_claim_proposal(&mut d,c,PolarityProposal::Negative{cues:vec![cue]}).unwrap();assert_eq!(r.decision,ClaimDecision::RecordedPassageCandidate);assert_eq!(d.query(&q).outcome,Outcome::ContradictedByClaim);
        assert_eq!(query_with_proposals(&d,&q,&[r])["contradiction_from_explicit_recorded_claim"],true);
    }
    #[test]fn negated_saying_never_negates_inspection_and_unknown_scope_stays_unknown(){
        let (mut d,c,q,marker)=negative_fixture(AUTHORED_EXAMPLES[6],true);
        let cue=NegativeCue{marker,basis:vec![c.whole_evidence.clone()],alternatives:BTreeSet::from([NegativeTarget::AttitudeOccurrence{scope_depth:0},NegativeTarget::ClaimContent{modality:Modality::Occurrence,scope_depth:0}]),scope_exhaustive:true};
        let r=record_claim_proposal(&mut d,c.clone(),PolarityProposal::Negative{cues:vec![cue]}).unwrap();assert_eq!(r.decision,ClaimDecision::UnresolvedNegationScope);assert_eq!(r.claim_id,None);assert_eq!(d.query(&q).outcome,Outcome::MissingEvidence);
        let cue=NegativeCue{marker:span("p",AUTHORED_EXAMPLES[6],"not",0),basis:vec![c.whole_evidence.clone()],alternatives:BTreeSet::from([NegativeTarget::AttitudeOccurrence{scope_depth:0}]),scope_exhaustive:true};
        assert_eq!(record_claim_proposal(&mut d,c,PolarityProposal::Negative{cues:vec![cue]}).unwrap().decision,ClaimDecision::UnresolvedNegationScope);
        assert_eq!(query_with_proposals(&d,&q,&[r])["unrecorded_proposals"].as_array().unwrap().len(),1);
    }
    #[test]fn actual_adapter_entities_feed_local_reference_layer(){
        use super::super::discourse_adapter::build_discourse;
        let text=AUTHORED_EXAMPLES[7];let parts=["Mara","helped","a","robot","."];let mut offset=0;
        let token_spans:Vec<_>=parts.iter().enumerate().map(|(i,s)|{let start=offset+text[offset..].find(s).unwrap();offset=start+s.len();json!({"index":i,"surface":s,"start_byte":start,"end_byte":offset})}).collect();
        let chart=json!({"input":text,"chart_input":parts.join(" "),"token_spans":token_spans,"status":"candidate","root":{"Var":1},"meaning_graph":[{"def":false,"p":"help","suffix":". agent","args":[{"Var":1},{"Name":"Mara"}]},{"def":false,"p":"help","suffix":". theme","args":[{"Var":1},{"Var":3}]},{"def":false,"p":"robot","suffix":"","args":[{"Var":3}]}],"extensional_projection":"authored schema probe","provenance":{"registered":true,"asserted_world_fact":false,"source":"source:phase33-chart"}});
        let next=AUTHORED_EXAMPLES[8];let built=build_discourse("p",&[text.into(),next.into()],&[chart,json!({"status":"abstain"})]).unwrap();assert_eq!(built.snapshot["accepted_sentences"],1);assert_eq!(built.discourse.entities().count(),2);
        let whole=format!("{text}\n{next}");let mention=span("p",&whole,"That robot",0);let mut p=prop(mention.clone(),MentionStyle::Demonstrative);p.requirements.push(FeatureRequirement{feature:"robot".into(),positive:true,evidence:mention.clone()});let robot=built.discourse.entities().find(|e|e.features.contains("robot")).unwrap();let unresolved=resolve_entity(&built.discourse,&p).unwrap();assert!(unresolved.reference.candidates.contains(&robot.id));assert_eq!(unresolved.reference.resolved(),None);p.explicit_identity=Some(IdentityLink{target:robot.id,evidence:mention,grounds:vec![robot.introduced.clone()]});assert_eq!(resolve_entity(&built.discourse,&p).unwrap().reference.resolved(),Some(robot.id));
        let wire=json!({"kind":"entity","mention":span_json(&p.mention),"style":{"kind":"demonstrative"},"requirements":[{"feature":"robot","positive":true,"evidence":span_json(&p.mention)}]});
        let response=resolve_snapshot(&built.snapshot,"p",&wire).unwrap();assert_eq!(response["conditional_on_typed_proposal"],true);assert_eq!(response["reference"]["resolved"],Value::Null);assert_eq!(response["claim_recorded"],false);
        let mut bad=wire.clone();bad["mention"]["source"]=json!("other");assert!(resolve_snapshot(&built.snapshot,"p",&bad).is_err());let mut bad_snapshot=built.snapshot.clone();bad_snapshot["entities"][0]["entity_id"]=json!(99);assert!(resolve_snapshot(&bad_snapshot,"p",&wire).is_err());
    }
}

// Read-only protocol view. Proposal input does not establish an externally
// verified identity or scope; the result remains conditional on its typed
// evidence. Reconstruct the document from cold-verified source observations
// and require an exact canonical snapshot match before resolving anything.
fn wire_span(v:&Value,id:&str)->Checked<Span>{
    let source=v["source"].as_str().ok_or("span source")?;if source!=id{return Err("span source differs from discourse identity".into())}
    let start=v["start_byte"].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("span start")?;let end=v["end_byte"].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("span end")?;
    Ok(Span{source:source.into(),start,end})
}
fn wire_array<'a>(v:&'a Value,max:usize)->Checked<&'a [Value]>{let a=v.as_array().ok_or("expected proposal array")?;if a.len()>max{return Err("proposal array too large".into())}Ok(a)}
fn wire_spans(v:&Value,id:&str)->Checked<Vec<Span>>{wire_array(v,64)?.iter().map(|x|wire_span(x,id)).collect()}
fn wire_ids(v:&Value)->Checked<BTreeSet<u64>>{wire_array(v,256)?.iter().map(|x|x.as_u64().ok_or_else(||"invalid proposal identity".into())).collect()}
fn wire_string(v:&Value)->Checked<String>{let s=v.as_str().ok_or("expected proposal string")?;if s.is_empty()||s.len()>256{return Err("invalid proposal string length".into())}Ok(s.into())}
fn wire_entity(v:&Value,id:&str)->Checked<EntityProposal>{
    let mention=wire_span(&v["mention"],id)?;
    let style=match v["style"]["kind"].as_str(){Some("named_alias")=>MentionStyle::NamedAlias(wire_string(&v["style"]["name"])?),Some("definite")=>MentionStyle::Definite,Some("pronoun")=>MentionStyle::Pronoun,Some("demonstrative")=>MentionStyle::Demonstrative,_=>return Err("invalid entity mention style".into())};
    let requirements=if v["requirements"].is_null(){vec![]}else{wire_array(&v["requirements"],64)?.iter().map(|x|Ok(FeatureRequirement{feature:wire_string(&x["feature"])?,positive:x["positive"].as_bool().ok_or("feature polarity")?,evidence:wire_span(&x["evidence"],id)?})).collect::<Checked<_>>()?};
    let domain=if v["domain"].is_null()||v["domain"]["kind"]=="open"{EntityDomain::Open}else if v["domain"]["kind"]=="explicit_enumeration"{EntityDomain::ExplicitEnumeration{members:wire_ids(&v["domain"]["members"])?.into_iter().map(EntityId).collect(),evidence:wire_span(&v["domain"]["evidence"],id)?}}else{return Err("invalid entity domain proposal".into())};
    let explicit_identity=if v["explicit_identity"].is_null(){None}else{let x=&v["explicit_identity"];Some(IdentityLink{target:EntityId(x["target"].as_u64().ok_or("identity target")?),evidence:wire_span(&x["evidence"],id)?,grounds:wire_spans(&x["grounds"],id)?})};
    Ok(EntityProposal{mention,style,requirements,domain,explicit_identity})
}
fn wire_time(v:&Value,id:&str)->Checked<TimeProposal>{
    let mention=wire_span(&v["mention"],id)?;
    let style=match v["style"]["kind"].as_str(){Some("exact_label")=>TemporalStyle::ExactLabel(wire_string(&v["style"]["label"])?),Some("anaphor")=>TemporalStyle::Anaphor,Some("demonstrative")=>TemporalStyle::Demonstrative,_=>return Err("invalid temporal mention style".into())};
    let explicit_identity=if v["explicit_identity"].is_null(){None}else{let x=&v["explicit_identity"];Some((TimeId(x["target"].as_u64().ok_or("time identity target")?),wire_spans(&x["grounds"],id)?))};
    let local_domain=if v["domain"].is_null()||v["domain"]["kind"]=="open"{None}else if v["domain"]["kind"]=="explicit_enumeration"{Some((wire_ids(&v["domain"]["members"])?.into_iter().map(TimeId).collect(),wire_span(&v["domain"]["evidence"],id)?))}else{return Err("invalid time domain proposal".into())};
    Ok(TimeProposal{mention,style,explicit_identity,local_domain})
}
fn wire_modality(v:&Value)->Checked<Modality>{match v.as_str(){Some("occurrence")=>Ok(Modality::Occurrence),Some("planned")=>Ok(Modality::Planned),Some("possible")=>Ok(Modality::Possible),Some("hypothetical")=>Ok(Modality::Hypothetical),_=>Err("invalid proposed modality".into())}}
fn wire_depth(v:&Value)->Checked<usize>{let depth=v.as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("invalid scope depth")?;if depth>32{return Err("scope depth exceeds bound".into())}Ok(depth)}
fn wire_target(v:&Value)->Checked<NegativeTarget>{match v["kind"].as_str(){
    Some("claim_content")=>Ok(NegativeTarget::ClaimContent{modality:wire_modality(&v["modality"])?,scope_depth:wire_depth(&v["scope_depth"])?}),
    Some("attitude_occurrence")=>Ok(NegativeTarget::AttitudeOccurrence{scope_depth:wire_depth(&v["scope_depth"])?}),
    Some("participant_existence")=>Ok(NegativeTarget::ParticipantExistence),Some("quantifier_scope")=>Ok(NegativeTarget::QuantifierScope),Some("other_or_unknown")=>Ok(NegativeTarget::OtherOrUnknown),_=>Err("invalid negative target".into())}}
fn wire_cues(v:&Value,id:&str)->Checked<Vec<NegativeCue>>{wire_array(v,16)?.iter().map(|c|Ok(NegativeCue{marker:wire_span(&c["marker"],id)?,basis:wire_spans(&c["basis"],id)?,alternatives:wire_array(&c["alternatives"],32)?.iter().map(wire_target).collect::<Checked<_>>()?,scope_exhaustive:c["scope_exhaustive"].as_bool().ok_or("missing scope closure flag")?})).collect()}
fn negative_scope_diagnostic(d:&Discourse,v:&Value,id:&str)->Checked<Value>{
    let whole=wire_span(&v["whole_evidence"],id)?;d.surface(&whole)?;let expected=wire_target(&v["expected"])?;
    if !matches!(expected,NegativeTarget::ClaimContent{..}){return Err("expected negative target must be typed claim content".into())}
    let cues=wire_cues(&v["cues"],id)?;
    for c in &cues {for s in std::iter::once(&c.marker).chain(c.basis.iter()){d.surface(s)?;if s.start<whole.start||s.end>whole.end{return Err("negative scope evidence outside proposed claim".into())}}}
    let exact=cues.len()==1&&cues[0].scope_exhaustive&&cues[0].basis.iter().any(|b|b!=&cues[0].marker)&&cues[0].alternatives==BTreeSet::from([expected.clone()]);
    Ok(json!({"decision":if exact{"conditional_scope_match"}else{"unresolved_negation_scope"},"whole_evidence":span_json(&whole),"expected":format!("{:?}",expected),"negative_cues":ClaimProposalResult{decision:ClaimDecision::UnresolvedNegationScope,claim_id:None,negative_cues:cues,polarity_evidence:vec![],note:"Read-only typed scope diagnostic".into()}.to_json()["negative_cues"],"claim_recorded":false,"world_commitment":false,"note":"A matching caller-supplied scope is only a typed conditional proposal. It is not a negative claim or raw-English interpretation."}))
}
/// Read-only, deterministic revalidation of a stored discourse snapshot.
/// JSON wire format: kind=`entity`, `time`, or `negation_scope`; all spans
/// have source/start_byte/end_byte and are document-absolute UTF-8 bytes.
/// Entity/time styles, domain and explicit links have typed `kind` objects.
/// The result explicitly identifies caller-supplied hypotheses as conditional.
pub fn resolve_snapshot(snapshot:&Value,id:&str,request:&Value)->Checked<Value>{
    if snapshot["source"]["id"]!=id||snapshot["source"]["kind"]!="passage"{return Err("snapshot identity mismatch".into())}
    let text=snapshot["source"]["text"].as_str().ok_or("snapshot source text")?;
    let observations=wire_array(&snapshot["observations"],256)?;let mut sentences=Vec::new();let mut charts=Vec::new();
    for (i,o) in observations.iter().enumerate(){if o["sentence_index"].as_u64()!=Some(i as u64){return Err("snapshot sentence index mismatch".into())}let span=wire_span(&o["sentence"],id)?;let sentence=text.get(span.start..span.end).ok_or("snapshot sentence span")?;sentences.push(sentence.to_owned());charts.push(o["chart_candidate"].clone());}
    let built=super::discourse_adapter::build_discourse(id,&sentences,&charts)?;
    if built.snapshot!=*snapshot{return Err("snapshot replay mismatch".into())}
    resolve_typed(&built.discourse,id,request)
}
fn resolve_typed(d:&Discourse,id:&str,request:&Value)->Checked<Value>{
    let mut result=match request["kind"].as_str(){
        Some("entity")=>resolve_entity(d,&wire_entity(request,id)?)?.to_json(),
        Some("time")=>{let r=resolve_time(d,&wire_time(request,id)?)?;json!({"decision":if r.resolved().is_some(){"resolved_local"}else if r.candidates.is_empty(){"no_supported_candidate"}else{"unresolved_time_reference"},"reference":{"mention":span_json(&r.mention),"candidates":r.candidates.iter().map(|x|x.0).collect::<Vec<_>>(),"exhaustive":r.exhaustive,"resolved":r.resolved().map(|x|x.0),"grounds":r.grounds.iter().map(span_json).collect::<Vec<_>>()}})},
        Some("negation_scope")=>negative_scope_diagnostic(d,request,id)?,
        _=>return Err("unknown typed discourse proposal kind".into()),
    };
    result["document"]=json!(id);result["proposal_kind"]=request["kind"].clone();result["conditional_on_typed_proposal"]=json!(true);result["world_commitment"]=json!(false);result["claim_recorded"]=json!(false);Ok(result)
}
impl super::Store {
    pub fn discourse_resolve_proposals(&self,id:&str,request:Value)->super::Res<Value>{
        let built=self.discourse_cold(id)?;Ok(resolve_typed(&built.discourse,id,&request)?)
    }
}
