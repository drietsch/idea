#[path="../a7-staging/discourse.rs"] mod discourse;
mod evidence;
mod a7_adapter;
use evidence::*;
use std::collections::BTreeMap;

fn key(agent:&str,theme:&str,day:&str)->Event {
    Event {world:World("fixture-world".into()), predicate:"inspect".into(),agent:Entity(agent.into()),theme:Entity(theme.into()),time:Time(day.into()),recipient:None}
}
fn source(ledger:&mut Ledger,id:&str) {
    ledger.source(ObservationSource{id:id.into(),world:World("fixture-world".into()),attestation:"authored independently labeled fixture, not actual sensor".into()}).unwrap();
}
fn obs(event:Event, id:&str, truth:Truth, digest:char)->Observation {
    Observation{source:id.into(),artifact:format!("fixture-artifact-{digest}"),artifact_digest:digest.to_string().repeat(64),evidence_locator:"row-0".into(),event,truth,extent:match truth {Truth::Positive=>Extent::WitnessedOccurrence,Truth::Negative=>Extent::FullNegativeCoverage}}
}
#[test]
fn passage_is_not_world_fact_and_negative_requires_coverage() {
    let mut l=Ledger::default();
    let w=key("lena","cabin","wednesday");
    let text="On Wednesday, Lena inspected the cabin.";
    let p=l.passage(ClaimLink{document:"p".into(),claim:0,span:Span{source:"p".into(),start:0,end:text.len()},projected:Some(w.clone()),projection_basis:Some("authored map".into()),polarity:Truth::Positive},text).unwrap();
    l.lexical("wordnet".into(),"cabin hypernym house".into()).unwrap();
    let a=l.assess(&w);
    assert_eq!(a.status,Status::Unknown);
    assert_eq!(a.linked_claims,vec![p]);
    source(&mut l,"camera");
    let mut invalid=obs(w.clone(),"camera",Truth::Negative,'a'); invalid.extent=Extent::WitnessedOccurrence;
    assert!(l.observe(invalid).is_err());
    let a=l.observe(obs(w.clone(),"camera",Truth::Negative,'a')).unwrap();
    let result=l.assess(&w);
    assert_eq!(result.status,Status::Refuted);
    assert_eq!(result.negative,vec![a]);
    assert_eq!(result.linked_claims,vec![p]);
    assert_eq!(l.assess(&key("lena","office","wednesday")).status,Status::Unknown);
    assert_eq!(l.assess(&key("lena","cabin","friday")).status,Status::Unknown);
    assert_eq!(l.assess(&key("mira","cabin","wednesday")).status,Status::Unknown);
    assert_eq!(l.records()[p.0],Record::Passage(ClaimLink{document:"p".into(),claim:0,span:Span{source:"p".into(),start:0,end:text.len()},projected:Some(w),projection_basis:Some("authored map".into()),polarity:Truth::Positive}));
}
#[test]
fn conflicts_and_explicit_revisions_preserve_old_records() {
    let mut l=Ledger::default(); source(&mut l,"a"); source(&mut l,"b");
    let w=key("mira","cabin","tuesday");
    let old=l.observe(obs(w.clone(),"a",Truth::Positive,'a')).unwrap();
    let other=l.observe(obs(w.clone(),"b",Truth::Negative,'b')).unwrap();
    let saved=l.records()[old.0].clone();
    assert_eq!(l.assess(&w).status,Status::Conflict);
    assert!(l.correct(old,obs(w.clone(),"b",Truth::Negative,'c'),"bad source".into()).is_err());
    assert!(l.correct(old,obs(w.clone(),"a",Truth::Negative,'a'),"same artifact".into()).is_err());
    let replacement=l.correct(old,obs(w.clone(),"a",Truth::Negative,'c'),"camera clock correction".into()).unwrap();
    assert_eq!(l.assess(&w).negative,vec![other,replacement]);
    assert_eq!(l.assess(&w).status,Status::Refuted);
    assert_eq!(l.records()[old.0],saved);
    assert!(matches!(l.records().last(),Some(Record::Supersession { old:o, replacement:r,.. }) if *o==old && *r==replacement));
}
#[test]
fn deterministic_discrimination_and_counterexamples() {
    let mut l=Ledger::default(); source(&mut l,"teacher");
    let t=key("mira","cabin","tuesday");let w=key("lena","cabin","wednesday");
    let f=key("mira","cabin","friday");
    let h=|id:&str, p:Vec<(Event,Truth)>| Hypothesis{id:id.into(),predictions:p.into_iter().collect::<BTreeMap<_,_>>()};
    let hypotheses=vec![
        h("1",vec![(t.clone(),Truth::Positive),(w.clone(),Truth::Positive)]),
        h("2",vec![(t.clone(),Truth::Negative),(w.clone(),Truth::Positive)]),
        h("3",vec![(t.clone(),Truth::Negative),(w.clone(),Truth::Negative)]),
        h("4",vec![(t.clone(),Truth::Positive)]),
    ];
    let experiments=vec![Experiment{id:"z".into(),event:f},Experiment{id:"b".into(),event:w.clone()},Experiment{id:"a".into(),event:t.clone()}];
    let choice=next_experiment(&l,&hypotheses,&experiments).unwrap().unwrap();
    assert_eq!(choice.experiment.id,"a");assert_eq!(choice.guaranteed_elimination,2);
    l.observe(obs(t.clone(),"teacher",Truth::Negative,'a')).unwrap();
    assert_eq!(hypotheses[0].assess(&l).counterexamples,vec![t.clone()]);
    assert_eq!(hypotheses[3].assess(&l).counterexamples,vec![t]);
    assert_eq!(next_experiment(&l,&hypotheses,&experiments).unwrap().unwrap().experiment.id,"b");
    l.observe(obs(w.clone(),"teacher",Truth::Positive,'b')).unwrap();
    assert!(next_experiment(&l,&hypotheses,&experiments).unwrap().is_none());
    assert_eq!(hypotheses[1].assess(&l).supported.len(),2);
    // A surviving hypothesis isn't a universal proof or an assertion on a new scope.
    assert_eq!(l.assess(&key("mira","cabin","saturday")).status,Status::Unknown);
}
#[test]
fn uncertain_identity_modality_and_embedded_report_do_not_project() {
    use discourse as d;
    use std::collections::BTreeSet;
    let mut d=d::Discourse::default();
    let text="Wednesday Lena said she inspected cabin";
    d.add_source("doc",text,d::SourceKind::Passage).unwrap();
    let sp=|word:&str| {let a=text.find(word).unwrap(); d::Span{source:"doc".into(),start:a,end:a+word.len()}};
    let lena=d.introduce_entity("Lena",BTreeSet::new(),sp("Lena")).unwrap();
    let cabin=d.introduce_entity("cabin",BTreeSet::new(),sp("cabin")).unwrap();
    let day=d.introduce_time("Wednesday",None,sp("Wednesday")).unwrap();
    let a=d.entity_reference(BTreeSet::from([lena]),true,sp("she"),vec![sp("Lena")]).unwrap();
    let b=d.entity_reference(BTreeSet::from([cabin]),true,sp("cabin"),vec![sp("cabin")]).unwrap();
    let t=d.time_reference(BTreeSet::from([day]),true,sp("Wednesday"),vec![sp("Wednesday")]).unwrap();
    let mut claim=d::Claim{predicate:"inspect".into(),agent:Some(a),theme:Some(b),recipient:None,event_time:Some(t),planned_for:None,polarity:d::Polarity::Positive,modality:d::Modality::Occurrence,scope:vec![],predicate_evidence:sp("inspected"),whole_evidence:d::Span{source:"doc".into(),start:0,end:text.len()},commitment:d::Commitment::PassageClaimOnly};
    // This typed variant represents externally resolved direct occurrence;
    // not a claim that the raw report itself licenses that interpretation.
    let bindings=a7_adapter::ResolvedBindings{document:"doc".into(),world:Some(World("fixture-world".into())),evidence_artifact:Some("authored map".into()),entities:BTreeMap::from([(lena,Entity("lena".into())),(cabin,Entity("cabin".into()))]),times:BTreeMap::from([(day,Time("wednesday".into()))])};
    let record = |discourse:&mut d::Discourse,c:d::Claim| -> d::ClaimRecord {
        let id=discourse.record_claim(c).unwrap();
        discourse.claims().find(|r|r.id==id).unwrap().clone()
    };
    let direct=record(&mut d,claim.clone());
    assert!(a7_adapter::passage_link(&d,&direct,&bindings).unwrap().projected.is_some());
    let mut ambiguous=claim.clone(); ambiguous.agent.as_mut().unwrap().exhaustive=false;
    let ambiguous=record(&mut d,ambiguous);
    assert!(a7_adapter::passage_link(&d,&ambiguous,&bindings).unwrap().projected.is_none());
    claim.scope.push(d::ScopeFrame{attitude:d::Attitude::Said,speaker:None,utterance_time:claim.event_time.take(),evidence:sp("said")});
    let reported=record(&mut d,claim.clone());
    assert!(a7_adapter::passage_link(&d,&reported,&bindings).unwrap().projected.is_none());
    let mut plan=claim;plan.scope.clear();plan.modality=d::Modality::Planned;
    let plan=record(&mut d,plan);
    assert!(a7_adapter::passage_link(&d,&plan,&bindings).unwrap().projected.is_none());
    let mut forged=direct; forged.claim.predicate="fabricated".into();
    assert!(a7_adapter::passage_link(&d,&forged,&bindings).is_err());
}
