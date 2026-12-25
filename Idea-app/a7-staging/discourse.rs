//! A7 typed discourse core, independent of raw-English parsing.
//! No weights, hidden lexical shortcuts, or assumptions of world truth.
//! Every claim, mention candidate and explicit alias is source-evidence linked.
//! Designed to be shared with A8's observation/revision layer and A9 queries.
use std::collections::{BTreeMap, BTreeSet};

pub type Result<T> = std::result::Result<T, String>;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimeId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClaimId(pub u64);
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Span { pub source: String, pub start: usize, pub end: usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind { Passage, Observation, Inference }
#[derive(Clone, Debug)]
struct Source { text: String, kind: SourceKind }

/// The producer asserts whether candidates are exhaustive *for this mention*.
/// Incomplete singleton sets do not resolve. This flag is not confidence.
/// Retain the candidate set and evidence even after a later correction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference<T: Ord> {
    pub candidates: BTreeSet<T>,
    pub exhaustive: bool,
    pub mention: Span,
    pub grounds: Vec<Span>,
}
impl<T: Ord + Copy> Reference<T> {
    pub fn resolved(&self) -> Option<T> {
        if self.exhaustive && self.candidates.len()==1 {self.candidates.iter().next().copied()} else {None}
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alias { pub text: String, pub evidence: Span, pub identity_basis: Option<Reference<EntityId>> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entity {
    pub id: EntityId,
    pub aliases: Vec<Alias>,
    /// Explicit semantic types/features, not inferred from a name's spelling.
    pub features: BTreeSet<String>,
    pub introduced: Span,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Time {
    pub id: TimeId,
    pub label: String,
    /// Optional grounded absolute ordering; relative day labels do not invent dates.
    pub absolute_day: Option<i64>,
    pub introduced: Span,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MentionKind { NamedAlias(String), Definite(BTreeSet<String>), Pronoun(BTreeSet<String>) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DomainClosure { Open, ExplicitlyClosed }
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Polarity { Positive, Negative }
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Modality { Occurrence, Planned, Possible, Hypothetical }
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Attitude { Said, Believes, ScheduleStates, Hopes, Claims }
/// Speech/attitude time is NOT the time of the embedded event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeFrame {
    pub attitude: Attitude,
    pub speaker: Option<Reference<EntityId>>,
    pub utterance_time: Option<Reference<TimeId>>,
    pub evidence: Span,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Commitment {
    PassageClaimOnly,
    ObservationCandidate,
    InferenceCandidate,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    pub predicate: String,
    pub agent: Option<Reference<EntityId>>,
    pub theme: Option<Reference<EntityId>>,
    pub recipient: Option<Reference<EntityId>>,
    pub event_time: Option<Reference<TimeId>>,
    pub planned_for: Option<Reference<TimeId>>,
    pub polarity: Polarity,
    pub modality: Modality,
    /// Outer-to-inner scope. [] means unattributed at the passage level, not verified truth.
    pub scope: Vec<ScopeFrame>,
    pub predicate_evidence: Span,
    pub whole_evidence: Span,
    pub commitment: Commitment,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimRecord { pub id: ClaimId, pub claim: Claim }
#[derive(Default,Clone)]
pub struct Discourse {
    sources: BTreeMap<String,Source>,
    entities: BTreeMap<EntityId,Entity>,
    times: BTreeMap<TimeId,Time>,
    claims: BTreeMap<ClaimId,ClaimRecord>,
    next_entity: u64,
    next_time: u64,
    next_claim: u64,
}
impl Discourse {
    pub fn add_source(&mut self, id:&str, text:&str, kind:SourceKind)->Result<()> {
        if id.is_empty() || self.sources.contains_key(id) {return Err("duplicate or empty source identity".into())}
        self.sources.insert(id.into(), Source{text:text.into(),kind}); Ok(())
    }
    pub fn surface(&self, span:&Span)->Result<&str> {
        let source=self.sources.get(&span.source).ok_or("unknown evidence source")?;
        if span.start>=span.end {return Err("empty or reversed evidence span".into())}
        source.text.get(span.start..span.end).ok_or_else(||"invalid UTF-8 byte span".into())
    }
    pub fn entities(&self)->impl Iterator<Item=&Entity> {self.entities.values()}
    pub fn times(&self)->impl Iterator<Item=&Time> {self.times.values()}
    pub fn claims(&self)->impl Iterator<Item=&ClaimRecord> {self.claims.values()}
    pub fn introduce_entity(&mut self, alias:&str, features:BTreeSet<String>, evidence:Span)->Result<EntityId> {
        if alias.is_empty() || self.surface(&evidence)?!=alias {return Err("alias must exactly match introduction evidence".into())}
        let id=EntityId(self.next_entity); self.next_entity=self.next_entity.checked_add(1).ok_or("entity ID overflow")?;
        self.entities.insert(id,Entity{id,aliases:vec![Alias{text:alias.into(),evidence:evidence.clone(),identity_basis:None}],features,introduced:evidence}); Ok(id)
    }
    /// Aliases are added only after the caller has resolved the identity. This
    /// is an explicit typed link, not an automatic merge of equal strings.
    pub fn introduce_alias(&mut self, id:EntityId, alias:&str, evidence:Span, identity_basis:&Reference<EntityId>)->Result<()> {
        self.validate_entity_ref(identity_basis)?;
        if identity_basis.resolved()!=Some(id) {return Err("alias identity not resolved".into())}
        if alias.is_empty() || self.surface(&evidence)?!=alias {return Err("alias evidence mismatch".into())}
        let entity=self.entities.get_mut(&id).ok_or("unknown alias entity")?;
        let a=Alias{text:alias.into(),evidence,identity_basis:Some(identity_basis.clone())}; if !entity.aliases.contains(&a) {entity.aliases.push(a);}; Ok(())
    }
    pub fn introduce_time(&mut self,label:&str,absolute_day:Option<i64>,evidence:Span)->Result<TimeId> {
        if label.is_empty() || self.surface(&evidence)?!=label {return Err("time label must match evidence".into())}
        let id=TimeId(self.next_time); self.next_time=self.next_time.checked_add(1).ok_or("time ID overflow")?;
        self.times.insert(id,Time{id,label:label.into(),absolute_day,introduced:evidence}); Ok(id)
    }
    /// Candidate enumeration is mention-local and antecedent-only. A caller
    /// must explicitly supply supported feature restrictions and any closure.
    /// Unknown feature does not exclude candidates. The routine never ranks
    /// names, guesses gender, or merges equal descriptions.
    pub fn mention_candidates(&self,kind: MentionKind, mention:Span, closure:DomainClosure, grounds:Vec<Span>)->Result<Reference<EntityId>> {
        self.surface(&mention)?;
        for g in &grounds {self.surface(g)?;}
        if closure==DomainClosure::ExplicitlyClosed && grounds.is_empty() {return Err("closed mention domain requires evidence".into())}
        let prior=|s:&Span|s.source==mention.source && s.end<=mention.start;
        let mut uncertain_feature=false;
        let mut candidates=BTreeSet::new();
        for e in self.entities.values().filter(|e|prior(&e.introduced)) {
            match &kind {
                MentionKind::NamedAlias(a)=>{if e.aliases.iter().any(|b|b.text==*a && prior(&b.evidence)){candidates.insert(e.id);}},
                MentionKind::Definite(features)|MentionKind::Pronoun(features)=>{
                    // A feature absent from a partial inventory is unknown,
                    // not false. Explicit opposites are encoded as `!feature`.
                    if features.iter().any(|f|e.features.contains(&format!("!{f}"))) {continue}
                    if !features.is_subset(&e.features) {uncertain_feature=true;}
                    candidates.insert(e.id);
                }
            }
        }
        let reference=Reference{candidates,exhaustive:closure==DomainClosure::ExplicitlyClosed && !uncertain_feature,mention,grounds};
        self.validate_entity_ref(&reference)?; Ok(reference)
    }
    /// A time anaphor may refer only to explicitly supplied candidate IDs;
    /// distinct identically spelled days never collapse by label.
    pub fn time_reference(&self,candidates:BTreeSet<TimeId>,exhaustive:bool,mention:Span,grounds:Vec<Span>)->Result<Reference<TimeId>>{
        let r=Reference{candidates,exhaustive,mention,grounds}; self.validate_time_ref(&r)?; Ok(r)
    }
    pub fn entity_reference(&self,candidates:BTreeSet<EntityId>,exhaustive:bool,mention:Span,grounds:Vec<Span>)->Result<Reference<EntityId>>{
        let r=Reference{candidates,exhaustive,mention,grounds}; self.validate_entity_ref(&r)?; Ok(r)
    }
    fn validate_ref_base<T:Ord>(&self,r:&Reference<T>)->Result<()> {
        self.surface(&r.mention)?;
        if r.exhaustive && r.grounds.is_empty(){return Err("exhaustive reference requires evidential grounds".into())}
        for s in &r.grounds {self.surface(s)?;}
        Ok(())
    }
    fn validate_entity_ref(&self,r:&Reference<EntityId>)->Result<()> {
        self.validate_ref_base(r)?;
        if r.candidates.iter().any(|id|!self.entities.contains_key(id)){return Err("unknown entity candidate".into())} Ok(())
    }
    fn validate_time_ref(&self,r:&Reference<TimeId>)->Result<()> {
        self.validate_ref_base(r)?;
        if r.candidates.iter().any(|id|!self.times.contains_key(id)){return Err("unknown time candidate".into())} Ok(())
    }
    pub fn record_claim(&mut self,claim:Claim)->Result<ClaimId> {
        if claim.predicate.is_empty(){return Err("empty predicate".into())}
        self.surface(&claim.whole_evidence)?; self.surface(&claim.predicate_evidence)?;
        let contained=|s:&Span|s.source==claim.whole_evidence.source && s.start>=claim.whole_evidence.start && s.end<=claim.whole_evidence.end;
        if !contained(&claim.predicate_evidence){return Err("predicate outside claim evidence".into())}
        let kind=self.sources[&claim.whole_evidence.source].kind;
        let expected=match kind {SourceKind::Passage=>Commitment::PassageClaimOnly,SourceKind::Observation=>Commitment::ObservationCandidate,SourceKind::Inference=>Commitment::InferenceCandidate};
        if claim.commitment!=expected {return Err("claim commitment incompatible with evidence source".into())}
        if claim.modality==Modality::Occurrence && claim.planned_for.is_some() {return Err("occurrence must not inherit planned date".into())}
        if claim.modality==Modality::Planned && claim.event_time.is_some(){return Err("plan cannot assert occurrence time".into())}
        for r in [&claim.agent,&claim.theme,&claim.recipient].into_iter().flatten(){self.validate_entity_ref(r)?;if !contained(&r.mention){return Err("role mention outside claim evidence".into())}}
        for r in [&claim.event_time,&claim.planned_for].into_iter().flatten(){self.validate_time_ref(r)?;if !contained(&r.mention){return Err("time mention outside claim evidence".into())}}
        for f in &claim.scope {
            self.surface(&f.evidence)?;
            if !contained(&f.evidence){return Err("scope evidence outside claim span".into())}
            if let Some(r)=&f.speaker{self.validate_entity_ref(r)?;if !contained(&r.mention){return Err("scope speaker outside claim evidence".into())}}
            if let Some(r)=&f.utterance_time{self.validate_time_ref(r)?;if !contained(&r.mention){return Err("utterance time outside claim evidence".into())}}
        }
        let id=ClaimId(self.next_claim); self.next_claim=self.next_claim.checked_add(1).ok_or("claim ID overflow")?;
        self.claims.insert(id,ClaimRecord{id,claim}); Ok(id)
    }
}

/// `Any` existentially drops the role constraint. Exact requires a resolved
/// matching reference. Bind requests a single witness without forced merge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot<T> { Any, Exact(T), Bind }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeSlot { Event(Slot<TimeId>), PlannedFor(Slot<TimeId>) }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopePattern {pub attitude:Attitude,pub speaker:Slot<EntityId>,pub utterance_time:Slot<TimeId>}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Query {
    pub predicate:String,
    pub agent:Slot<EntityId>, pub theme:Slot<EntityId>, pub recipient:Slot<EntityId>,
    pub time:TimeSlot,
    pub polarity:Polarity,
    pub modality:Modality,
    /// Must match full outer-to-inner scope; no implicit attribution flattening.
    pub scope:Vec<ScopePattern>,
    /// None searches all claim sources but never changes commitment labels.
    pub source:Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Witness { Agent(EntityId), Theme(EntityId), Recipient(EntityId), EventTime(TimeId), PlannedFor(TimeId) }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {pub claim:ClaimId,pub whole:Span,pub predicate:Span,pub role_mentions:Vec<Span>,pub scope:Vec<ScopeFrame>,pub commitment:Commitment,pub polarity:Polarity}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { SupportedClaim, ContradictedByClaim, ConflictingClaims, AmbiguousReference, MissingEvidence, UnsupportedQuery }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {pub outcome:Outcome,pub witness:Option<Witness>,pub supported:Vec<Evidence>,pub contradicted:Vec<Evidence>,pub unresolved:Vec<Evidence>}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Match { No, Maybe, Yes }
impl Match {
    fn conjunction(self,r:Self)->Self {match(self,r){(Self::No,_)|(_,Self::No)=>Self::No,(Self::Maybe,_)|(_,Self::Maybe)=>Self::Maybe,_=>Self::Yes}}
}
fn match_slot<T:Ord+Copy>(slot:Slot<T>,r:Option<&Reference<T>>)->(Match,Option<T>) {
    match slot {
        Slot::Any=>(Match::Yes,None),
        Slot::Exact(id)=>match r {None=>(Match::No,None),Some(r) if r.resolved()==Some(id)=>(Match::Yes,None),Some(r) if (r.exhaustive && !r.candidates.contains(&id))=>(Match::No,None),Some(_)=>(Match::Maybe,None)},
        Slot::Bind=>match r {Some(r) if r.resolved().is_some()=>(Match::Yes,r.resolved()),Some(_)=>(Match::Maybe,None),None=>(Match::No,None)},
    }
}
fn evidence(c:&ClaimRecord)->Evidence {
    let x=&c.claim; let mut roles=Vec::new();
    for r in [&x.agent,&x.theme,&x.recipient].into_iter().flatten(){roles.push(r.mention.clone()); roles.extend(r.grounds.clone());}
    for r in [&x.event_time,&x.planned_for].into_iter().flatten(){roles.push(r.mention.clone());roles.extend(r.grounds.clone());}
    roles.sort();roles.dedup();
    Evidence{claim:c.id,whole:x.whole_evidence.clone(),predicate:x.predicate_evidence.clone(),role_mentions:roles,scope:x.scope.clone(),commitment:x.commitment,polarity:x.polarity}
}
impl Discourse {
    pub fn query(&self,q:&Query)->Answer {
        let mut out=Answer{outcome:Outcome::MissingEvidence,witness:None,supported:vec![],contradicted:vec![],unresolved:vec![]};
        let (ts,time_kind)=match q.time {TimeSlot::Event(s)=>(s,false),TimeSlot::PlannedFor(s)=>(s,true)};
        let binds=[matches!(q.agent,Slot::Bind),matches!(q.theme,Slot::Bind),matches!(q.recipient,Slot::Bind),matches!(ts,Slot::Bind)].into_iter().filter(|v|*v).count();
        if q.predicate.is_empty() || binds>1 || q.scope.iter().any(|f|matches!(f.speaker,Slot::Bind)||matches!(f.utterance_time,Slot::Bind)) || (time_kind && q.modality!=Modality::Planned) || (!time_kind && q.modality==Modality::Planned && !matches!(ts,Slot::Any)) {out.outcome=Outcome::UnsupportedQuery;return out}
        // Negative existential statements never yield WH witnesses.
        if binds>0 && q.polarity==Polarity::Negative {out.outcome=Outcome::UnsupportedQuery;return out}
        let mut witnesses=BTreeSet::new();
        for c in self.claims.values(){
            let x=&c.claim;
            if x.predicate!=q.predicate || x.modality!=q.modality || x.scope.len()!=q.scope.len() || q.source.as_ref().is_some_and(|s|s!=&x.whole_evidence.source){continue}
            let mut quality=Match::Yes;
            for (p,s) in q.scope.iter().zip(&x.scope){
                if p.attitude!=s.attitude{quality=Match::No;break}
                quality=quality.conjunction(match_slot(p.speaker,s.speaker.as_ref()).0).conjunction(match_slot(p.utterance_time,s.utterance_time.as_ref()).0);
            }
            let (ma,a)=match_slot(q.agent,x.agent.as_ref()); let (mt,t)=match_slot(q.theme,x.theme.as_ref()); let (mr,r)=match_slot(q.recipient,x.recipient.as_ref());
            let (md,d)=match_slot(ts,if time_kind{x.planned_for.as_ref()}else{x.event_time.as_ref()});
            quality=quality.conjunction(ma).conjunction(mt).conjunction(mr).conjunction(md);
            if quality==Match::No{continue}
            if quality==Match::Maybe {out.unresolved.push(evidence(c)); continue}
            if x.polarity!=q.polarity {
                // Opposite polarity is a contradiction only for matching
                // fully constrained participants/time/scope. Otherwise it may
                // describe another occurrence or another existential witness.
                let exact=matches!(q.agent,Slot::Exact(_)) && matches!(q.theme,Slot::Exact(_)) && matches!(ts,Slot::Exact(_)) && (x.recipient.is_none() || matches!(q.recipient,Slot::Exact(_))) && q.scope.iter().all(|f|!matches!(f.speaker,Slot::Any)&&!matches!(f.utterance_time,Slot::Any));
                if binds==0 && exact {out.contradicted.push(evidence(c));} continue
            }
            out.supported.push(evidence(c));
            if let Some(v)=a{witnesses.insert(Witness::Agent(v));}if let Some(v)=t{witnesses.insert(Witness::Theme(v));}if let Some(v)=r{witnesses.insert(Witness::Recipient(v));}if let Some(v)=d{witnesses.insert(if time_kind{Witness::PlannedFor(v)}else{Witness::EventTime(v)});}
        }
        out.outcome=if !out.supported.is_empty()&&!out.contradicted.is_empty(){Outcome::ConflictingClaims}else if !out.unresolved.is_empty() || witnesses.len()>1 {Outcome::AmbiguousReference}else if !out.contradicted.is_empty(){Outcome::ContradictedByClaim}else if !out.supported.is_empty(){Outcome::SupportedClaim}else{Outcome::MissingEvidence};
        if out.outcome==Outcome::SupportedClaim && witnesses.len()==1{out.witness=witnesses.into_iter().next();}
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const P:&str="The schedule said Mira was due to inspect the cabin on Tuesday. She did not inspect it that day. On Wednesday, Lena inspected the cabin. Quinn inspected the office next door on Monday.";
    fn span(source:&str,text:&str,needle:&str,n:usize)->Span {let (start,_)=text.match_indices(needle).nth(n).unwrap();Span{source:source.into(),start,end:start+needle.len()}}
    fn f(s:&[&str])->BTreeSet<String>{s.iter().map(|x|(*x).into()).collect()}
    fn eref(d:&Discourse,p:&str,term:&str,n:usize,id:EntityId,ground:Span)->Reference<EntityId>{d.entity_reference(BTreeSet::from([id]),true,span("p",p,term,n),vec![ground]).unwrap()}
    fn tref(d:&Discourse,p:&str,term:&str,n:usize,id:TimeId,ground:Span)->Reference<TimeId>{d.time_reference(BTreeSet::from([id]),true,span("p",p,term,n),vec![ground]).unwrap()}
    fn query(agent:Slot<EntityId>,theme:Slot<EntityId>,time:TimeSlot)->Query{Query{predicate:"inspect".into(),agent,theme,recipient:Slot::Any,time,modality:Modality::Occurrence,polarity:Polarity::Positive,scope:vec![],source:Some("p".into())}}
    #[test]
    fn shared_fixture_plan_negative_and_ascribed_source() {
        let mut d=Discourse::default();d.add_source("p",P,SourceKind::Passage).unwrap();
        let mira=d.introduce_entity("Mira",f(&["person","!object"]),span("p",P,"Mira",0)).unwrap();
        let cabin=d.introduce_entity("cabin",f(&["object","building","cabin","!person"]),span("p",P,"cabin",0)).unwrap();
        let lena=d.introduce_entity("Lena",f(&["person","!object"]),span("p",P,"Lena",0)).unwrap();
        let quinn=d.introduce_entity("Quinn",f(&["person","!object"]),span("p",P,"Quinn",0)).unwrap();
        let office=d.introduce_entity("office",f(&["object","building","office","!person"]),span("p",P,"office",0)).unwrap();
        let tue=d.introduce_time("Tuesday",None,span("p",P,"Tuesday",0)).unwrap();let wed=d.introduce_time("Wednesday",None,span("p",P,"Wednesday",0)).unwrap();let mon=d.introduce_time("Monday",None,span("p",P,"Monday",0)).unwrap();
        let m=span("p",P,"Mira",0);let c=span("p",P,"cabin",0);let t=span("p",P,"Tuesday",0);let w=span("p",P,"Wednesday",0);
        let she=d.mention_candidates(MentionKind::Pronoun(f(&["person"])),span("p",P,"She",0),DomainClosure::ExplicitlyClosed,vec![m.clone()]).unwrap();
        let it=d.mention_candidates(MentionKind::Pronoun(f(&["object"])),span("p",P,"it",0),DomainClosure::ExplicitlyClosed,vec![c.clone()]).unwrap();
        assert_eq!(she.resolved(),Some(mira));assert_eq!(it.resolved(),Some(cabin));
        let plan=Claim{predicate:"inspect".into(),agent:Some(eref(&d,P,"Mira",0,mira,m.clone())),theme:Some(eref(&d,P,"cabin",0,cabin,c.clone())),recipient:None,event_time:None,planned_for:Some(tref(&d,P,"Tuesday",0,tue,t.clone())),polarity:Polarity::Positive,modality:Modality::Planned,scope:vec![ScopeFrame{attitude:Attitude::ScheduleStates,speaker:None,utterance_time:None,evidence:span("p",P,"The schedule said",0)}],predicate_evidence:span("p",P,"inspect",0),whole_evidence:span("p",P,"The schedule said Mira was due to inspect the cabin on Tuesday.",0),commitment:Commitment::PassageClaimOnly};
        d.record_claim(plan).unwrap();
        let neg=Claim{predicate:"inspect".into(),agent:Some(she),theme:Some(it),recipient:None,event_time:Some(tref(&d,P,"that day",0,tue,t.clone())),planned_for:None,polarity:Polarity::Negative,modality:Modality::Occurrence,scope:vec![],predicate_evidence:span("p",P,"inspect",1),whole_evidence:span("p",P,"She did not inspect it that day.",0),commitment:Commitment::PassageClaimOnly};
        d.record_claim(neg).unwrap();
        let pos=Claim{predicate:"inspect".into(),agent:Some(eref(&d,P,"Lena",0,lena,span("p",P,"Lena",0))),theme:Some(eref(&d,P,"cabin",1,cabin,c.clone())),recipient:None,event_time:Some(tref(&d,P,"Wednesday",0,wed,w)),planned_for:None,polarity:Polarity::Positive,modality:Modality::Occurrence,scope:vec![],predicate_evidence:span("p",P,"inspected",0),whole_evidence:span("p",P,"On Wednesday, Lena inspected the cabin.",0),commitment:Commitment::PassageClaimOnly};
        d.record_claim(pos).unwrap();
        let office_pos=Claim{predicate:"inspect".into(),agent:Some(eref(&d,P,"Quinn",0,quinn,span("p",P,"Quinn",0))),theme:Some(eref(&d,P,"office",0,office,span("p",P,"office",0))),recipient:None,event_time:Some(tref(&d,P,"Monday",0,mon,span("p",P,"Monday",0))),planned_for:None,polarity:Polarity::Positive,modality:Modality::Occurrence,scope:vec![],predicate_evidence:span("p",P,"inspected",1),whole_evidence:span("p",P,"Quinn inspected the office next door on Monday.",0),commitment:Commitment::PassageClaimOnly};
        d.record_claim(office_pos).unwrap();
        let answer=d.query(&query(Slot::Bind,Slot::Exact(cabin),TimeSlot::Event(Slot::Exact(wed))));assert_eq!(answer.witness,Some(Witness::Agent(lena)));assert_eq!(answer.supported[0].commitment,Commitment::PassageClaimOnly);assert_eq!(d.surface(&answer.supported[0].predicate).unwrap(),"inspected");
        let mut q=query(Slot::Exact(mira),Slot::Exact(cabin),TimeSlot::PlannedFor(Slot::Bind));q.modality=Modality::Planned;q.scope=vec![ScopePattern{attitude:Attitude::ScheduleStates,speaker:Slot::Any,utterance_time:Slot::Any}];assert_eq!(d.query(&q).witness,Some(Witness::PlannedFor(tue)));
        let ans=d.query(&query(Slot::Exact(mira),Slot::Exact(cabin),TimeSlot::Event(Slot::Exact(tue))));assert_eq!(ans.outcome,Outcome::ContradictedByClaim);assert_eq!(d.surface(&ans.contradicted[0].whole).unwrap(),"She did not inspect it that day.");
        d.add_source("q","Friday",SourceKind::Passage).unwrap();let fri=d.introduce_time("Friday",None,span("q","Friday","Friday",0)).unwrap();assert_eq!(d.query(&query(Slot::Exact(mira),Slot::Exact(cabin),TimeSlot::Event(Slot::Exact(fri)))).outcome,Outcome::MissingEvidence);
        assert_eq!(d.query(&query(Slot::Bind,Slot::Exact(office),TimeSlot::Event(Slot::Any))).witness,Some(Witness::Agent(quinn)));
    }
    #[test]
    fn reported_utterance_time_is_not_occurrence_time() {
        let p="On Wednesday, Lena said she had inspected the cabin.";let mut d=Discourse::default();d.add_source("p",p,SourceKind::Passage).unwrap();
        let lena=d.introduce_entity("Lena",f(&["person"]),span("p",p,"Lena",0)).unwrap();let cabin=d.introduce_entity("cabin",f(&["building"]),span("p",p,"cabin",0)).unwrap();let wed=d.introduce_time("Wednesday",None,span("p",p,"Wednesday",0)).unwrap();
        let claim=Claim{predicate:"inspect".into(),agent:Some(eref(&d,p,"she",0,lena,span("p",p,"Lena",0))),theme:Some(eref(&d,p,"cabin",0,cabin,span("p",p,"cabin",0))),recipient:None,event_time:None,planned_for:None,modality:Modality::Occurrence,polarity:Polarity::Positive,scope:vec![ScopeFrame{attitude:Attitude::Said,speaker:Some(eref(&d,p,"Lena",0,lena,span("p",p,"Lena",0))),utterance_time:Some(tref(&d,p,"Wednesday",0,wed,span("p",p,"Wednesday",0))),evidence:span("p",p,"said",0)}],predicate_evidence:span("p",p,"inspected",0),whole_evidence:span("p",p,p,0),commitment:Commitment::PassageClaimOnly};d.record_claim(claim).unwrap();
        let mut q=query(Slot::Exact(lena),Slot::Exact(cabin),TimeSlot::Event(Slot::Exact(wed)));assert_eq!(d.query(&q).outcome,Outcome::MissingEvidence);
        q.scope=vec![ScopePattern{attitude:Attitude::Said,speaker:Slot::Exact(lena),utterance_time:Slot::Exact(wed)}];assert_eq!(d.query(&q).outcome,Outcome::MissingEvidence);
        q.time=TimeSlot::Event(Slot::Any);let a=d.query(&q);assert_eq!(a.outcome,Outcome::SupportedClaim);assert_eq!(a.supported[0].scope[0].attitude,Attitude::Said);
    }
    #[test]
    fn mention_ambiguity_open_world_and_utf8_are_not_erased() {
        let p="Míra met Lena. She laughed.";let mut d=Discourse::default();d.add_source("p",p,SourceKind::Passage).unwrap();
        let a=d.introduce_entity("Míra",f(&["person"]),span("p",p,"Míra",0)).unwrap();let b=d.introduce_entity("Lena",f(&["person"]),span("p",p,"Lena",0)).unwrap();
        assert!(d.surface(&Span{source:"p".into(),start:2,end:3}).is_err());
        let mention=span("p",p,"She",0);let ambiguous=d.mention_candidates(MentionKind::Pronoun(f(&["person"])),mention.clone(),DomainClosure::ExplicitlyClosed,vec![span("p",p,"Míra met Lena",0)]).unwrap();assert_eq!(ambiguous.candidates,BTreeSet::from([a,b]));assert_eq!(ambiguous.resolved(),None);
        let open=d.entity_reference(BTreeSet::from([a]),false,mention.clone(),vec![]).unwrap();assert_eq!(open.resolved(),None);
        assert!(d.introduce_alias(a,"She",mention.clone(),&ambiguous).is_err());
        let c=Claim{predicate:"laugh".into(),agent:Some(ambiguous),theme:None,recipient:None,event_time:None,planned_for:None,polarity:Polarity::Positive,modality:Modality::Occurrence,scope:vec![],predicate_evidence:span("p",p,"laughed",0),whole_evidence:span("p",p,"She laughed.",0),commitment:Commitment::PassageClaimOnly};d.record_claim(c).unwrap();
        let mut q=query(Slot::Bind,Slot::Any,TimeSlot::Event(Slot::Any));q.predicate="laugh".into();let answer=d.query(&q);assert_eq!(answer.outcome,Outcome::AmbiguousReference);assert_eq!(answer.witness,None);assert_eq!(answer.unresolved.len(),1);
    }
    #[test]
    fn equal_names_stay_distinct_and_passage_cannot_promote_commitment() {
        let p="Alex met Alex. Alex laughed.";let mut d=Discourse::default();d.add_source("p",p,SourceKind::Passage).unwrap();
        let a=d.introduce_entity("Alex",f(&["person"]),span("p",p,"Alex",0)).unwrap();let b=d.introduce_entity("Alex",f(&["person"]),span("p",p,"Alex",1)).unwrap();assert_ne!(a,b);
        let r=d.mention_candidates(MentionKind::NamedAlias("Alex".into()),span("p",p,"Alex",2),DomainClosure::ExplicitlyClosed,vec![span("p",p,"Alex met Alex",0)]).unwrap();assert_eq!(r.candidates.len(),2);
        let c=Claim{predicate:"laugh".into(),agent:Some(r),theme:None,recipient:None,event_time:None,planned_for:None,polarity:Polarity::Positive,modality:Modality::Occurrence,scope:vec![],predicate_evidence:span("p",p,"laughed",0),whole_evidence:span("p",p,"Alex laughed.",0),commitment:Commitment::ObservationCandidate};assert!(d.record_claim(c).is_err());
    }
}
