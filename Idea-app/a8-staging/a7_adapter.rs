//! Translate A7 claim records into links; never promote them to observations.
//! Entity/time mapping is a separately validated integration artifact. Local
//! A7 IDs and equal names are not sufficient to establish global identity.
use super::{discourse as d, evidence as e};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct ResolvedBindings {
    pub document: String,
    pub world: Option<e::World>,
    pub evidence_artifact: Option<String>,
    pub entities: BTreeMap<d::EntityId,e::Entity>,
    pub times: BTreeMap<d::TimeId,e::Time>,
}

pub fn passage_link(discourse:&d::Discourse, record:&d::ClaimRecord, bindings:&ResolvedBindings) -> e::Result<e::ClaimLink> {
    if !discourse.claims().any(|r| r == record) {return Err("unregistered or altered A7 claim record".into())}
    let claim=&record.claim;
    if claim.commitment!=d::Commitment::PassageClaimOnly {return Err("only source passage claims enter this adapter".into())}
    if bindings.document!=claim.whole_evidence.source {return Err("document-local identities cannot cross sources".into())}
    discourse.surface(&claim.whole_evidence)?;
    // Even if the projected interpretation is correct, this is only an
    // attributed passage link. Report/plan/ambiguous referents do not project.
    let project=|| -> Option<e::Event> {
        if bindings.evidence_artifact.as_ref().is_none_or(|a| a.is_empty()) {return None}
        if claim.modality!=d::Modality::Occurrence || !claim.scope.is_empty() || claim.planned_for.is_some() {return None}
        let recipient=match &claim.recipient {None=>None,Some(r)=>Some(bindings.entities.get(&r.resolved()?)?.clone())};
        Some(e::Event {
            world:bindings.world.clone()?,
            predicate:claim.predicate.clone(),
            agent:bindings.entities.get(&claim.agent.as_ref()?.resolved()?)?.clone(),
            theme:bindings.entities.get(&claim.theme.as_ref()?.resolved()?)?.clone(),
            time:bindings.times.get(&claim.event_time.as_ref()?.resolved()?)?.clone(),
            recipient,
        })
    };
    let projected=project();
    let projection_basis=if projected.is_some(){bindings.evidence_artifact.clone()}else{None};
    Ok(e::ClaimLink {
        document:bindings.document.clone(),claim:record.id.0,
        span:e::Span {source:claim.whole_evidence.source.clone(),start:claim.whole_evidence.start,end:claim.whole_evidence.end},
        projected, projection_basis,
        polarity:match claim.polarity {d::Polarity::Positive=>e::Truth::Positive,d::Polarity::Negative=>e::Truth::Negative},
    })
}
