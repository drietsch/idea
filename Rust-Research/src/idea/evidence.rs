//! A8 prospective typed evidence ledger for A7-A9. Pure Rust, no I/O.
//! An adapter must verify the observation's independent origin and scope.
//! The policy checks provenance structure, not the authenticity of a sensor.
use std::collections::{BTreeMap, BTreeSet};
use serde::{Serialize,Deserialize};

pub type Result<T> = std::result::Result<T, String>;
#[derive(Serialize,Deserialize,Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct World(pub String);
#[derive(Serialize,Deserialize,Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Entity(pub String);
#[derive(Serialize,Deserialize,Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Time(pub String);
#[derive(Serialize,Deserialize,Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Event {
    pub world: World,
    pub predicate: String,
    pub agent: Entity,
    pub theme: Entity,
    pub time: Time,
    pub recipient: Option<Entity>,
}
// This proposition means exists at least one such occurrence in this
// explicitly identified time scope. A negative requires observation coverage
// of that entire scope, not failure to see one occurrence.
impl Event {
    pub(super) fn valid(&self) -> bool {
        !self.world.0.is_empty() && !self.predicate.is_empty()
            && !self.agent.0.is_empty() && !self.theme.0.is_empty()
            && !self.time.0.is_empty()
            && self.recipient.as_ref().is_none_or(|x| !x.0.is_empty())
    }
}
#[derive(Serialize,Deserialize,Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct RecordId(pub usize);
#[derive(Serialize,Deserialize,Clone, Copy, Debug, Eq, PartialEq)]
pub enum Truth { Positive, Negative }
#[derive(Serialize,Deserialize,Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status { Unknown, Supported, Refuted, Conflict }
#[derive(Serialize,Deserialize,Clone, Debug, Eq, PartialEq)]
pub struct Span {
    pub source: String, pub start: usize, pub end: usize,
}
#[derive(Serialize,Deserialize,Clone, Debug, Eq, PartialEq)]
pub struct ClaimLink {
    pub document: String,
    pub claim: u64,
    pub span: Span,
    // Optional only after full, evidence-backed identity/time/role mapping.
    // Embedded report and planned claim must remain unprojected here.
    pub projected: Option<Event>,
    // Identifies the independently validated entity/time-binding artifact.
    pub projection_basis: Option<String>,
    pub polarity: Truth,
}
// Only independent, explicit evidence sources are accepted for observations.
// Sources are registered by trusted integration layer, not by reading names
// such as "sensor" or "teacher" in a passage.
#[derive(Serialize,Deserialize,Clone, Debug, Eq, PartialEq)]
pub struct ObservationSource {
    pub id: String,
    pub world: World,
    pub attestation: String,
}
#[derive(Serialize,Deserialize,Clone, Debug, Eq, PartialEq)]
pub enum Extent { WitnessedOccurrence, FullNegativeCoverage }
#[derive(Serialize,Deserialize,Clone, Debug, Eq, PartialEq)]
pub struct Observation {
    pub source: String,
    pub artifact: String,
    pub artifact_digest: String,
    pub evidence_locator: String,
    pub event: Event,
    pub truth: Truth,
    pub extent: Extent,
}
#[derive(Serialize,Deserialize,Clone, Debug, Eq, PartialEq)]
pub enum Record {
    Passage(ClaimLink),
    LexicalPrior { source: String, suggestion: String },
    Source(ObservationSource),
    Observed(Observation),
    Supersession { old: RecordId, replacement: RecordId, reason: String },
}
#[derive(Serialize,Deserialize,Clone, Debug, Eq, PartialEq)]
pub struct Assessment {
    pub status: Status,
    pub positive: Vec<RecordId>,
    pub negative: Vec<RecordId>,
    pub linked_claims: Vec<RecordId>,
    /// Immutable ledger-prefix length used for this assessment.
    pub revision: usize,
}
#[derive(Default, Clone, Debug)]
pub struct Ledger {
    records: Vec<Record>,
    sources: BTreeMap<String, ObservationSource>,
    superseded: BTreeSet<RecordId>,
}
impl Ledger {
    fn append(&mut self, r: Record) -> RecordId {
        let id = RecordId(self.records.len()); self.records.push(r); id
    }
    pub fn records(&self) -> &[Record] { &self.records }
    pub fn source(&mut self, source: ObservationSource) -> Result<RecordId> {
        if source.id.is_empty() || source.world.0.is_empty() || source.attestation.is_empty()
            || self.sources.contains_key(&source.id) { return Err("invalid or duplicate observation source".into()); }
        self.sources.insert(source.id.clone(), source.clone());
        Ok(self.append(Record::Source(source)))
    }
    pub fn passage(&mut self, claim: ClaimLink, text: &str) -> Result<RecordId> {
        if claim.document.is_empty() || claim.span.source != claim.document
            || claim.span.start >= claim.span.end
            || text.get(claim.span.start..claim.span.end).is_none()
            || claim.projected.as_ref().is_some_and(|e| !e.valid())
            || claim.projected.is_some() != claim.projection_basis.as_ref().is_some_and(|x| !x.is_empty())
            || self.records.iter().any(|r| matches!(r, Record::Passage(c) if c.document == claim.document && c.claim == claim.claim))
        { return Err("invalid or duplicate claim link".into()); }
        Ok(self.append(Record::Passage(claim)))
    }
    pub fn lexical(&mut self, source: String, suggestion: String) -> Result<RecordId> {
        if source.is_empty() || suggestion.is_empty() { return Err("empty lexical evidence".into()); }
        Ok(self.append(Record::LexicalPrior { source, suggestion }))
    }
    fn validate_observation(&self, observation: &Observation) -> Result<()> {
        let source = self.sources.get(&observation.source).ok_or("unregistered independent source")?;
        if source.world != observation.event.world || !observation.event.valid()
            || observation.artifact.is_empty() || observation.evidence_locator.is_empty()
            || observation.artifact_digest.len() != 64
            || !observation.artifact_digest.bytes().all(|b| b.is_ascii_hexdigit())
            || !matches!((observation.truth, &observation.extent),
                (Truth::Positive, Extent::WitnessedOccurrence) | (Truth::Negative, Extent::FullNegativeCoverage))
        {return Err("observation lacks appropriate scope, coverage, or provenance".into())}
        // Same immutable artifact/locator must not acquire contradictory labels.
        if self.records.iter().any(|r| matches!(r, Record::Observed(o) if
            o.source == observation.source && o.artifact_digest == observation.artifact_digest
            && o.evidence_locator == observation.evidence_locator && o.event == observation.event))
        {return Err("duplicate evidence; a correction needs distinct provenance".into())}
        Ok(())
    }
    pub fn observe(&mut self, observation: Observation) -> Result<RecordId> {
        self.validate_observation(&observation)?;
        Ok(self.append(Record::Observed(observation)))
    }
    // A counter-observation normally adds conflict. A supersession is an
    // explicit correction of a known prior measurement, not latest-wins.
    // Same registered measurement source, same event; new artifact required.
    pub fn correct(&mut self, old: RecordId, replacement: Observation, reason: String) -> Result<RecordId> {
        let Some(Record::Observed(prior)) = self.records.get(old.0) else {return Err("only observations can be corrected".into())};
        if self.superseded.contains(&old) || prior.source != replacement.source
            || prior.event != replacement.event || prior.artifact_digest == replacement.artifact_digest
            || reason.trim().is_empty() {return Err("correction must identify the active same-source measurement and reason".into())}
        self.validate_observation(&replacement)?;
        let replacement = self.append(Record::Observed(replacement));
        self.append(Record::Supersession { old, replacement, reason });
        self.superseded.insert(old);
        Ok(replacement)
    }
    pub fn assess(&self, event: &Event) -> Assessment {
        let mut positive = vec![]; let mut negative = vec![]; let mut linked_claims = vec![];
        for (i, r) in self.records.iter().enumerate() {
            let id = RecordId(i);
            match r {
                Record::Passage(c) if c.projected.as_ref() == Some(event) => linked_claims.push(id),
                Record::Observed(o) if &o.event == event && !self.superseded.contains(&id) =>
                    match o.truth { Truth::Positive => positive.push(id), Truth::Negative => negative.push(id) },
                _ => {}
            }
        }
        let status = match (positive.is_empty(), negative.is_empty()) {
            (true,true)=>Status::Unknown, (false,true)=>Status::Supported,
            (true,false)=>Status::Refuted, (false,false)=>Status::Conflict,
        };
        Assessment { status, positive, negative, linked_claims, revision:self.records.len() }
    }
}
/// Finite prospective program hypotheses. Inputs are explicit predictions
/// supplied by a program adapter; absence is unknown, not false.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hypothesis {
    pub id: String,
    pub predictions: BTreeMap<Event, Truth>,
}
#[derive(Serialize,Deserialize,Clone, Debug, Eq, PartialEq)]
pub struct AssessmentOfHypothesis {
    pub id: String, pub revision: usize, pub counterexamples: Vec<Event>, pub conflicts: Vec<Event>,
    pub supported: Vec<Event>, pub missing: Vec<Event>,
}
impl Hypothesis {
    pub fn assess(&self, ledger: &Ledger) -> AssessmentOfHypothesis {
        let mut a = AssessmentOfHypothesis {id:self.id.clone(), revision:ledger.records.len(), counterexamples:vec![], conflicts:vec![], supported:vec![], missing:vec![]};
        for (event, prediction) in &self.predictions {
            match (ledger.assess(event).status, prediction) {
                (Status::Supported,Truth::Negative)|(Status::Refuted,Truth::Positive)=>a.counterexamples.push(event.clone()),
                (Status::Supported,Truth::Positive)|(Status::Refuted,Truth::Negative)=>a.supported.push(event.clone()),
                (Status::Conflict,_)=>a.conflicts.push(event.clone()),
                (Status::Unknown,_)=>a.missing.push(event.clone()),
            }
        }
        a
    }
}
#[derive(Serialize,Deserialize,Clone, Debug, Eq, PartialEq)]
pub struct Experiment {
    pub id: String,
    pub event: Event,
}
#[derive(Serialize,Deserialize,Clone, Debug, Eq, PartialEq)]
pub struct Choice {
    pub experiment: Experiment,
    pub positive: usize, pub negative: usize, pub unknown: usize,
    /// Worst-case number of eliminated hypotheses; no arbitrary reward.
    pub guaranteed_elimination: usize,
}
/// Same worst-case split / known-prediction rule as concept_next in A3.
/// The caller supplies permitted unperformed experiments; this returns
/// a question only, never dispatches it or manufactures its answer.
/// Conflicting observations are reported for explicit source reconciliation,
/// not scored as new truth or counted as a definitive counterexample.
pub fn next_experiment(ledger: &Ledger, hypotheses: &[Hypothesis], experiments: &[Experiment]) -> Result<Option<Choice>> {
    let mut ids = BTreeSet::new();
    if hypotheses.iter().any(|h| h.id.is_empty() || !ids.insert(&h.id) || h.predictions.keys().any(|e| !e.valid())) {
        return Err("invalid or duplicate hypothesis".into());
    }
    let mut ids = BTreeSet::new();
    if experiments.iter().any(|e| e.id.is_empty() || !e.event.valid() || !ids.insert(&e.id)) {
        return Err("invalid or duplicate experiment".into());
    }
    let surviving: Vec<_> = hypotheses.iter().filter(|h| h.assess(ledger).counterexamples.is_empty()).collect();
    let mut choices=vec![];
    for e in experiments {
        if ledger.assess(&e.event).status != Status::Unknown {continue}
        let mut yes=0; let mut no=0; let mut unknown=0;
        for h in &surviving {
            match h.predictions.get(&e.event) {Some(Truth::Positive)=>yes+=1,Some(Truth::Negative)=>no+=1,None=>unknown+=1}
        }
        let guaranteed_elimination = std::cmp::min(yes,no);
        if guaranteed_elimination>0 {choices.push(Choice{experiment:e.clone(),positive:yes,negative:no,unknown,guaranteed_elimination})}
    }
    choices.sort_by(|a,b| b.guaranteed_elimination.cmp(&a.guaranteed_elimination)
        .then_with(|| (b.positive+b.negative).cmp(&(a.positive+a.negative)))
        .then_with(|| a.experiment.id.cmp(&b.experiment.id)));
    Ok(choices.into_iter().next())
}
