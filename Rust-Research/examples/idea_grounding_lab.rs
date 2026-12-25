//! Controlled A8 development diagnostic: a finite deterministic lift simulator.
//! It computes selected outcomes from state transitions, not a label table.
//! The real A3 Store learner sees pre-run attributes and chosen feedback only.
//! The A8 evidence store retains exact simulator traces and source attestations.
use research_engine::idea::{Res,Store};
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{collections::BTreeMap,fs,path::Path};

const LABEL:&str="reaches platform";
const LEDGER:&str="lift-simulator";
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Rig { drive:i64, switch_on:bool, brake_free:bool, color:String }
#[derive(Clone,Copy,Debug,Serialize,Deserialize)]
struct Environment { opposing_force:i64, platform_height:i64, ticks:u32 }
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Tick { tick:u32, force:i64, acceleration:i64, velocity:i64, height:i64 }
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Measurement { config:Environment, rig:Rig, trace:Vec<Tick>, reached:bool }
struct World { id:String, config:Environment, rigs:BTreeMap<String,Rig> }
impl World {
    fn new(id:&str,config:Environment,drives: &[i64],colors:&[&str])->Self {
        let mut rigs=BTreeMap::new();let mut i=0;
        for sw in [false,true] {for free in [false,true] {for drive in drives {for color in colors {
            rigs.insert(format!("{id}-rig-{i:03}"),Rig{drive:*drive,switch_on:sw,brake_free:free,color:(*color).into()});
            i+=1;
        }}}}
        Self{id:id.into(),config,rigs}
    }
    fn observe(&self,s:&mut Store)->Res<()>{
        let objects:BTreeMap<_,_>=self.rigs.iter().map(|(id,r)|(id,json!({
            "drive":r.drive.to_string(),"switch":if r.switch_on{"on"}else{"off"},
            "brake":if r.brake_free{"free"}else{"locked"},"color":r.color
        }))).collect();
        // Configuration remains in the simulator, not in the learner's
        // observable candidate attributes. A change tests contextual validity.
        s.observe_json(&self.id,json!({"objects":objects,"complete_objects":true}))?;
        s.evidence_apply(LEDGER,json!({"op":"source","source":{
            "id":self.id,"world":self.id,"attestation":"authored deterministic lift simulator; synthetic, not a real physical sensor"
        }}))?;
        Ok(())
    }
    fn measure(&self,entity:&str)->Res<Measurement>{
        let r=self.rigs.get(entity).ok_or("simulator unknown rig")?;
        // Discrete motion model: initial velocity and height zero; motor
        // delivers force when switched on; gravity/load opposes motion; brake
        // locks the rig. The platform and floor act as stops. No truth label
        // or class definition is supplied to the simulation.
        let mut h=0i64;let mut v=0i64;let mut reached=false;let mut trace=vec![];
        for tick in 1..=self.config.ticks {
            let force=if r.switch_on {r.drive}else{0};
            let acceleration=if r.brake_free{force-self.config.opposing_force}else{0};
            if r.brake_free {
                v+=acceleration;
                let proposed=h+v;
                if proposed<=0 {h=0;v=0;}
                else if proposed>=self.config.platform_height {h=self.config.platform_height;v=0;reached=true;}
                else {h=proposed;}
            } else {v=0;}
            trace.push(Tick{tick,force,acceleration,velocity:v,height:h});
        }
        Ok(Measurement{config:self.config,rig:r.clone(),trace,reached})
    }
    fn event(&self,entity:&str)->Value{
        json!({"world":self.id,"predicate":"reaches-platform","agent":entity,
            "theme":"platform","time":format!("ticks-0-through-{}",self.config.ticks),"recipient":null})
    }
    fn record(&self,s:&mut Store,entity:&str,measurement:&Measurement,purpose:&str,inquiry:Option<&str>,log:&mut Vec<Value>)->Res<()>{
        // The exact artifact includes conditions, trajectory and finite
        // horizon. The observation label is computed by the simulator first.
        let feedback_key=inquiry.map(|i|format!("concept-inquiry:{i}:feedback:{}:{entity}",self.id));
        let artifact=json!({"schema":"lift-simulation-trace-v1","world":self.id,"entity":entity,
             "measurement":measurement,"purpose":purpose,"concept_feedback_key":feedback_key});
        let payload=serde_json::to_string(&artifact)?;
        let digest=format!("{:x}",Sha256::digest(payload.as_bytes()));
        let truth=if measurement.reached{"Positive"}else{"Negative"};
        let extent=if measurement.reached{"WitnessedOccurrence"}else{"FullNegativeCoverage"};
        let outcome=s.evidence_apply(LEDGER,json!({"op":"observe",
            "observation":{"source":self.id,"artifact":format!("lift-simulation-{digest}"),"artifact_digest":digest,
            "evidence_locator":"/measurement/trace","event":self.event(entity),"truth":truth,"extent":extent},
            "artifact":{"payload":payload,"digest":digest}
        }))?;
        if let Some(key)=&feedback_key {
            let r=s.explain(key)?;
            if r["record"]["value"]["answer"]!=measurement.reached || r["record"]["value"]["world"]!=self.id || r["record"]["value"]["entity"]!=entity {
                return Err("concept feedback does not match simulator evidence".into());
            }
        }
        let assessment=s.evidence_assess(LEDGER,self.event(entity))?;
        if assessment["assessment"]["status"]!=if measurement.reached{"Supported"}else{"Refuted"}{
            return Err("world observation mismatch".into());
        }
        log.push(json!({"world":self.id,"entity":entity,"purpose":purpose,"inquiry":inquiry,
             "truth":measurement.reached,"artifact_digest":digest,"evidence_revision":outcome["revision"],
             "feedback_key":feedback_key}));
        Ok(())
    }
}
fn teach(s:&mut Store,w:&World,inquiry:&str,active:bool,log:&mut Vec<Value>)->Res<Value>{
    let mut step=s.concept_start(inquiry,LABEL,&w.id)?;
    if !active{step=s.concept_next(inquiry,false)?;}
    let initial=step["initial_candidates"].clone();
    let mut iterations=0;
    while step["status"]=="ask" {
        let e=&step["experiment"];
        if e["world"]!=w.id{return Err("learner requested another world".into())}
        let entity=e["entity"].as_str().ok_or("missing selected experiment")?.to_owned();
        let m=w.measure(&entity)?;
        // Actual label comes exclusively from executing the physical model.
        step=s.concept_feedback(inquiry,&w.id,&entity,m.reached,active)?;
        w.record(s,&entity,&m,"acquisition",Some(inquiry),log)?;
        iterations+=1;
        if iterations>w.rigs.len(){return Err("experiment budget exceeded".into())}
    }
    if step["status"]!="learned"{return Err(format!("unresolved controlled lesson {inquiry}: {step}").into())}
    assert_eq!(step["feedback_count"].as_u64(),Some(iterations as u64));
    assert_eq!(step["initial_candidates"],initial);
    Ok(step)
}
// Separate generated diagnostic world. Read predictions from the actual
// activated program; execute each simulation separately without giving
// diagnostic labels to the learner. Report only scoped finite-domain evidence.
fn diagnostic(s:&mut Store,w:&World,log:&mut Vec<Value>)->Res<Value>{
    let mut correct=0;let mut failures=vec![];
    for entity in w.rigs.keys() {
        let predicted=s.concept_member(&w.id,entity,LABEL)?;
        let m=w.measure(entity)?;
        if predicted["answer"].as_bool()==Some(m.reached){correct+=1}
        else {failures.push(json!({"entity":entity,"expected":m.reached,"actual":predicted}))}
        w.record(s,entity,&m,"diagnostic-not-training",None,log)?;
    }
    Ok(json!({"world":w.id,"n":w.rigs.len(),"correct":correct,"failures":failures}))
}
// Independent arithmetic checker, invoked on stored artifacts only after
// learning and graph reopen; this formula is never a feedback oracle.
fn validate_artifact(s:&Store,exposure:&Value)->Res<()>{
    let digest=exposure["artifact_digest"].as_str().ok_or("exposure digest")?;
    let key=format!("evidence:{LEDGER}:artifact:{digest}");
    let record=s.explain(&key)?;
    let payload=record["record"]["value"]["payload"].as_str().ok_or("missing artifact payload")?;
    if format!("{:x}",Sha256::digest(payload.as_bytes()))!=digest{return Err("artifact replay digest mismatch".into())}
    let artifact:Value=serde_json::from_str(payload)?;
    let m:Measurement=serde_json::from_value(artifact["measurement"].clone())?;
    if artifact["world"]!=exposure["world"]||artifact["entity"]!=exposure["entity"]||m.trace.len()!=m.config.ticks as usize||m.reached!=exposure["truth"]{
        return Err("artifact exposure correspondence mismatch".into())
    }
    let net=if m.rig.switch_on&&m.rig.brake_free{(m.rig.drive-m.config.opposing_force).max(0)}else{0};
    for (i,t) in m.trace.iter().enumerate(){
        let n=(i+1) as i64;
        let expected=(net*n*(n+1)/2).min(m.config.platform_height);
        if t.tick as i64!=n||t.height!=expected{return Err("independent closed-form trajectory mismatch".into())}
    }
    let n=m.config.ticks as i64;
    let expected=net*n*(n+1)/2>=m.config.platform_height;
    if m.reached!=expected{return Err("independent finite horizon outcome mismatch".into())}
    if let Some(key)=exposure["feedback_key"].as_str(){
        let feedback=s.explain(key)?;
        if feedback["record"]["value"]["answer"]!=expected{return Err("persisted feedback differs from independent trajectory check".into())}
    }
    Ok(())
}
fn main()->Res<()>{
    let args:Vec<_>=std::env::args().skip(1).collect();
    let db=Path::new(args.first().ok_or("fresh database path required")?);
    let output=Path::new(args.get(1).ok_or("private JSON report path required")?);
    if args.len()!=2 || db.exists() || output.exists(){return Err("require exactly two fresh disposable paths".into())}
    let mut s=Store::open(db)?;
    s.evidence_init(LEDGER)?;
    let mut exposures=vec![];
    let config=Environment{opposing_force:2,platform_height:6,ticks:3};
    // Explicit independent experimental dimensions; finite candidate language
    // remains the original A3 conjunction/threshold grammar.
    let old=World::new("lift-r1-train",config,&[0,1,2,3,4,5,6,7],&["red","blue"]);
    old.observe(&mut s)?;
    let a=teach(&mut s,&old,"lift-r1-active",true,&mut exposures)?;
    let p=teach(&mut s,&old,"lift-r1-passive",false,&mut exposures)?;
    if a["definition"]!=p["definition"]{return Err("active/passive disagree".into())}
    let activated=s.concept_activate("lift-r1-active")?;
    let old_key=activated["activated"].as_str().ok_or("active key")?.to_owned();
    let old_record=s.explain(&old_key)?;
    let held=World::new("lift-r1-check",config,&[-1,2,3,8],&["green"]);
    held.observe(&mut s)?;
    let old_diag=diagnostic(&mut s,&held,&mut exposures)?;
    if old_diag["correct"]!=old_diag["n"]{return Err(format!("r1 diagnostic failure {old_diag}").into())}
    // Unknown-to-learner environment change: extra opposing force. Same
    // observable dimensions; a prior successful rule may no longer hold.
    let changed_config=Environment{opposing_force:4,..config};
    let changed=World::new("lift-r2-train",changed_config,&[0,1,2,3,4,5,6,7],&["red","blue"]);
    changed.observe(&mut s)?;
    let mut challenge=None;
    // Search only prior positive predictions, ordered by explicit observed
    // drive (least drive first). Each checked rig executes once; stop at
    // first actual counterexample, not a hardcoded truth-table entry.
    let mut candidates:Vec<_>=changed.rigs.iter().collect();
    candidates.sort_by_key(|(id,r)|(r.drive,*id));
    for (entity,_) in candidates {
        let before=s.concept_member(&changed.id,entity,LABEL)?;
        if before["answer"]!=true{continue}
        let m=changed.measure(entity)?;
        if !m.reached{
            s.concept_feedback("lift-r1-active",&changed.id,entity,m.reached,true)?;
            changed.record(&mut s,entity,&m,"counterexample",Some("lift-r1-active"),&mut exposures)?;
            let suspended=s.concept_member(&changed.id,entity,LABEL)?;
            if suspended["status"]!="concept_challenged"||!suspended["answer"].is_null(){return Err("contradicted program still active".into())}
            challenge=Some(json!({"entity":entity,"prior":before,"measurement":m,"suspended":suspended}));
            break;
        }
        changed.record(&mut s,entity,&m,"challenge-search",None,&mut exposures)?;
    }
    let challenge=challenge.ok_or("no measured counterexample")?;
    // The challenged lesson cannot be rewritten: start a new acquisition on
    // the changed world's observations. No old diagnostic label is reused.
    let revision=teach(&mut s,&changed,"lift-r2-active",true,&mut exposures)?;
    let new_activation=s.concept_activate("lift-r2-active")?;
    let new_key=new_activation["activated"].as_str().ok_or("new key")?.to_owned();
    if new_activation["definition"]==activated["definition"]{return Err("no changed learned procedure".into())}
    let new_record=s.explain(&new_key)?;
    if new_record["record"]["links"]["SUPERSEDES"]!=old_key {return Err("missing revision link".into())}
    if s.explain(&old_key)?["record"]!=old_record["record"]{return Err("history overwritten".into())}
    let held2=World::new("lift-r2-check",changed_config,&[-1,4,5,9],&["gold"]);
    held2.observe(&mut s)?;
    let new_diag=diagnostic(&mut s,&held2,&mut exposures)?;
    if new_diag["correct"]!=new_diag["n"]{return Err(format!("r2 diagnostic failure {new_diag}").into())}
    // A3 activates one latest definition per label, not a context-indexed
    // law. Recheck previous saved observations under the new version without
    // requesting new labels, and report (rather than hide) lost transfer.
    let mut cross_context_correct=0;let mut cross_context_failures=vec![];
    for entity in held.rigs.keys() {
        let prior=s.evidence_assess(LEDGER,held.event(entity))?;
        let expected=match prior["assessment"]["status"].as_str(){
            Some("Supported")=>true,Some("Refuted")=>false,_=>return Err("missing previous diagnostic evidence".into())
        };
        let current=s.concept_member(&held.id,entity,LABEL)?;
        if current["answer"].as_bool()==Some(expected){cross_context_correct+=1;}
        else{cross_context_failures.push(json!({"entity":entity,"prior_observed":expected,"current":current}));}
    }
    let cross_context=json!({"correct":cross_context_correct,"n":held.rigs.len(),"failures":cross_context_failures,
        "limitation":"latest A3 definition is not indexed by environment/configuration"});
    let final_view=s.evidence_view(LEDGER)?;
    let challenge_entity=challenge["entity"].as_str().unwrap();
    let challenge_assessment=s.evidence_assess(LEDGER,changed.event(challenge_entity))?;
    let final_member=s.concept_member(&changed.id,challenge_entity,LABEL)?;
    if final_member["answer"]!=false{return Err("revised model failed counterexample".into())}
    s.close()?;
    // Cold restore verifies immutable graph physical links, evidence artifact
    // and revision records plus re-evaluation of the learned concept.
    let s=Store::open(db)?;
    assert_eq!(s.evidence_view(LEDGER)?,final_view);
    assert_eq!(s.explain(&old_key)?["record"],old_record["record"]);
    assert_eq!(s.explain(&new_key)?["record"],new_record["record"]);
    assert_eq!(s.concept_member(&changed.id,challenge_entity,LABEL)?,final_member);
    assert_eq!(s.evidence_assess(LEDGER,changed.event(challenge_entity))?,challenge_assessment);
    for exposure in &exposures{validate_artifact(&s,exposure)?;}
    s.close()?;
    let report=json!({
        "classification":"authored controlled development diagnostic; no held-out benchmark or general physical grounding claim",
        "acquisition":{"active":a,"passive":p,"activation":activated,"diagnostic":old_diag},
        "revision":{"counterexample":challenge,"new_learning":revision,"activation":new_activation,"diagnostic":new_diag,
                    "counterexample_assessment":challenge_assessment,"revised_member":final_member,"old_context_recheck":cross_context},
        "old_record":old_record,"new_record":new_record,
        "ledger_revision":final_view["revision"],"ledger_digest":final_view["revision_digest"],"cold_recovered":true,
        "independent_closed_form_artifacts_checked":exposures.len(),
        "exposures":exposures
    });
    fs::write(output,serde_json::to_vec_pretty(&report)?)?;
    println!("{}",json!({"r1_active":report["acquisition"]["active"]["feedback_count"],"r1_passive":report["acquisition"]["passive"]["feedback_count"],
      "r1_diagnostic":old_diag,"r2_active":report["revision"]["new_learning"]["feedback_count"],"r2_diagnostic":new_diag,"old_context_recheck":report["revision"]["old_context_recheck"],
      "ledger_revision":report["ledger_revision"],"independent_closed_form_artifacts_checked":report["independent_closed_form_artifacts_checked"],"cold_recovered":true}));
    Ok(())
}
