//! A8c prospective controlled context boundary search.
//! Real IDEA Store, A8 evidence and scoped A3 concept programs; development
//! fixture only. Retained candidates are explicit predicates, not weights.
use research_engine::idea::{Res,Store};
use serde::{Serialize,Deserialize};
use serde_json::{Value,json};
use sha2::{Sha256,Digest};
use std::{collections::{BTreeMap,BTreeSet}, fs, path::Path};

const LEDGER:&str="context-discovery";
const LABEL:&str="reaches platform";
const LIGHT:&str="seed-light";
const HEAVY:&str="seed-heavy";
const LOADS:[i64;2]=[2,4]; // allowed discrete intervention domain, no interpolation
const MARKERS:[&str;2]=["amber","blue"];
const DRIVES:[i64;8]=[0,1,2,3,4,5,6,7];
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Config {load:i64,marker:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Trace {config:Config,drive:i64,heights:Vec<i64>,velocities:Vec<i64>,accelerations:Vec<i64>,reached:bool}
fn measure(c:&Config,d:i64)->Trace{
    // Same discrete force/height transition as the A8 lift example, fixed
    // switch on, brake free, height=6, ticks=3. Marker has no physical effect.
    let mut h=0;let mut v=0;let acceleration=d-c.load;let mut reached=false;
    let mut heights=vec![];let mut velocities=vec![];let mut accelerations=vec![];
    for _ in 0..3{
        v+=acceleration;let next=h+v;
        if next<=0{h=0;v=0}else if next>=6{h=6;v=0;reached=true}else{h=next}
        heights.push(h);velocities.push(v);accelerations.push(acceleration);
    }
    Trace{config:c.clone(),drive:d,heights,velocities,accelerations,reached}
}
fn check_trace(t:&Trace)->bool{
    let net=(t.drive-t.config.load).max(0);
    t.heights.iter().enumerate().all(|(i,h)|{let n=i as i64+1;*h==(net*n*(n+1)/2).min(6)})
        && t.heights.len()==3 && t.reached==(net*6>=6)
}
fn target()->Value{json!({"predicate":"reaches-platform","theme":"platform","time":"ticks-0-through-3","recipient":null})}
fn event(w:&str,e:&str)->Value{json!({"world":w,"agent":e,"predicate":"reaches-platform","theme":"platform","time":"ticks-0-through-3","recipient":null})}
fn rig(d:i64)->String{format!("rig-{d}")}
fn observe_world(s:&mut Store,w:&str,c:&Config)->Res<usize>{
    let objects:BTreeMap<_,_>=DRIVES.iter().map(|d|(rig(*d),json!({"drive":d.to_string()}))).collect();
    s.observe_json(w,json!({"objects":objects,"complete_objects":true}))?;
    // Context feature readings are independently supplied from the simulation
    // configuration, not hidden weights and not a supplied context ID.
    let r=s.evidence_apply(LEDGER,json!({"op":"source","source":{"id":w,"world":w,
        "attestation":format!("synthetic measured configuration {}",serde_json::to_string(c)?)}}))?;
    Ok(r["revision"].as_u64().unwrap() as usize-1)
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Exposure {world:String,entity:String,phase:String,observation:usize,artifact_digest:String,truth:bool}
fn observe(s:&mut Store,w:&str,c:&Config,d:i64,phase:&str,exposure:&mut Vec<Exposure>)->Res<(bool,usize)>{
    let trace=measure(c,d);
    let entity=rig(d);
    let payload=serde_json::to_string(&json!({"schema":"context-simulator-trace-v1","world":w,"entity":entity,"phase":phase,"trace":trace}))?;
    let hash=format!("{:x}",Sha256::digest(payload.as_bytes()));
    let result=s.evidence_apply(LEDGER,json!({"op":"observe",
        "observation":{"source":w,"artifact":format!("synthetic-{hash}"),"artifact_digest":hash,"evidence_locator":"/trace",
            "event":event(w,&entity),"truth":if trace.reached{"Positive"}else{"Negative"},
            "extent":if trace.reached{"WitnessedOccurrence"}else{"FullNegativeCoverage"}},
        "artifact":{"payload":payload,"digest":hash}}))?;
    let index=result["revision"].as_u64().unwrap() as usize-1;
    exposure.push(Exposure{world:w.into(),entity,phase:phase.into(),observation:index,artifact_digest:hash,truth:trace.reached});
    Ok((trace.reached,index))
}
fn train(s:&mut Store,w:&str,c:&Config,context:&str,id:&str,exposure:&mut Vec<Exposure>)->Res<Value>{
    let source=observe_world(s,w,c)?;
    s.context_register(context,json!({"seed_configuration":c,"horizon":3,"height":6}))?;
    s.context_bind(w,context,LEDGER,source,"authored reference environment only")?;
    let mut step=s.context_start(id,LABEL,w,context,target())?;
    while step["status"]=="ask"{
        let d=step["experiment"]["entity"].as_str().ok_or("experiment entity")?.strip_prefix("rig-").ok_or("rig name")?.parse()?;
        let (_,index)=observe(s,w,c,d,"seed-program-acquisition",exposure)?;
        step=s.context_feedback(id,w,&rig(d),LEDGER,index,true)?;
    }
    if step["status"]!="learned"{return Err(format!("seed procedure not learned: {step}").into())}
    s.context_activate(id)
}
fn prediction(s:&Store,context:&str,world:&str,d:i64)->Res<bool>{
    s.context_member(context,world,&rig(d),LABEL,target())?["answer"].as_bool().ok_or_else(||"unknown seed program prediction".into())
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
enum Boundary {LoadGreater{i:i64,heavy_when_true:bool},MarkerEquals{value:String,heavy_when_true:bool}}
impl Boundary{
    fn heavy(&self,c:&Config)->bool{
        match self {Self::LoadGreater{i,heavy_when_true}=>(c.load>*i)==*heavy_when_true,
            Self::MarkerEquals{value,heavy_when_true}=>(c.marker==*value)==*heavy_when_true}
    }
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Case {config:Config,drive:i64,observed:bool,light:bool,heavy:bool,observation:usize}
impl Case{
    fn predicts(&self,b:&Boundary)->bool{if b.heavy(&self.config){self.heavy}else{self.light}}
}
fn infer(boundaries:&[Boundary],c:&Config)->Option<bool>{
    if !LOADS.contains(&c.load)||!MARKERS.contains(&c.marker.as_str()) {return None}
    let first=boundaries.first()?.heavy(c);
    boundaries.iter().all(|b|b.heavy(c)==first).then_some(first)
}
fn possible_boundaries(cases:&[Case])->Vec<Boundary>{
    // Generate context conditions from measured fields, not from seed labels.
    let loads:BTreeSet<_>=cases.iter().map(|c|c.config.load).collect();
    let markers:BTreeSet<_>=cases.iter().map(|c|c.config.marker.clone()).collect();
    let mut candidates=vec![];
    for i in loads.iter().take(loads.len().saturating_sub(1)){
        for heavy_when_true in [false,true] {candidates.push(Boundary::LoadGreater{i:*i,heavy_when_true})}
    }
    // Binary nominal split has complementary duplicate expressions: pick one
    // canonical category with both orientations, preserving distinct meanings.
    if markers.len()==2{for heavy_when_true in [false,true] {candidates.push(Boundary::MarkerEquals{value:markers.first().unwrap().clone(),heavy_when_true})}}
    candidates.into_iter().filter(|b|cases.iter().all(|c|c.predicts(b)==c.observed)).collect()
}
fn choose(boundaries:&[Boundary],configs:&[Config],predictions:&[(i64,bool,bool)])->Option<(Config,i64,usize)>{
    let mut best=None;
    // Lexicographic tie break on sorted config & drive; choose only an
    // intervention that distinguishes at least two surviving predictions.
    for c in configs{
        for (drive,light,heavy) in predictions{
            let yes=boundaries.iter().filter(|b|if b.heavy(c){*heavy}else{*light}).count();
            let score=yes.min(boundaries.len()-yes);
            if score>0&&best.as_ref().is_none_or(|(_,_,b)|score>*b){best=Some((c.clone(),*drive,score))}
        }
    }
    best
}
fn validate_trace_artifacts(s:&Store,exposures:&[Exposure])->Res<()>{
    for e in exposures{
        let key=format!("evidence:{LEDGER}:artifact:{}",e.artifact_digest);
        let r=s.explain(&key)?;
        let payload=r["record"]["value"]["payload"].as_str().ok_or("artifact payload")?;
        if format!("{:x}",Sha256::digest(payload.as_bytes()))!=e.artifact_digest{return Err("artifact digest mismatch".into())}
        let a:Value=serde_json::from_str(payload)?;
        let t:Trace=serde_json::from_value(a["trace"].clone())?;
        if !check_trace(&t)||t.reached!=e.truth||a["world"]!=e.world||a["entity"]!=e.entity{return Err("independent trace check failed".into())}
    }Ok(())
}
fn main()->Res<()>{
    let args:Vec<_>=std::env::args().skip(1).collect();
    let db=Path::new(args.first().ok_or("new disposable database")?);
    let report=Path::new(args.get(1).ok_or("private report")?);
    if args.len()!=2||db.exists()||report.exists(){return Err("two fresh disposable paths required".into())}
    let mut s=Store::open(db)?;s.evidence_init(LEDGER)?;
    let mut exposures=vec![];
    let old=Config{load:2,marker:"amber".into()};let new=Config{load:4,marker:"blue".into()};
    let light=train(&mut s,"old-seed",&old,LIGHT,"seed-lesson-light",&mut exposures)?;
    let heavy=train(&mut s,"new-seed",&new,HEAVY,"seed-lesson-heavy",&mut exposures)?;
    let pred:Vec<_>=DRIVES.iter().map(|d|Ok((*d,prediction(&s,LIGHT,"old-seed",*d)?,prediction(&s,HEAVY,"new-seed",*d)?))).collect::<Res<_>>()?;
    let probe=pred.iter().find(|(_,a,b)|a!=b).copied().ok_or("seed procedures do not differ")?;
    // Measure both observed seed configurations at one differentiating rig.
    let mut cases=vec![];
    for (w,c) in [("old-seed",&old),("new-seed",&new)]{
        let (observed,observation)=observe(&mut s,w,c,probe.0,"boundary-seed",&mut exposures)?;
        cases.push(Case{config:c.clone(),drive:probe.0,observed,light:probe.1,heavy:probe.2,observation});
    }
    let initial=possible_boundaries(&cases);
    assert_eq!(initial.len(),2,"correlated features must retain two hypotheses");
    let crossed=vec![Config{load:2,marker:"blue".into()},Config{load:4,marker:"amber".into()}];
    assert!(infer(&initial,&crossed[0]).is_none());
    assert!(choose(&initial,&[old.clone(),new.clone()],&pred).is_none());
    let (selected,drive,score)=choose(&initial,&crossed,&pred).ok_or("no available distinguishing experiment")?;
    let source=observe_world(&mut s,"intervention",&selected)?;
    let (observed,observation)=observe(&mut s,"intervention",&selected,drive,"boundary-intervention",&mut exposures)?;
    let (_,lp,hp)=pred.iter().find(|(d,_,_)|*d==drive).copied().unwrap();
    let intervention=Case{config:selected.clone(),drive,observed,light:lp,heavy:hp,observation};
    // Counterexample filters hypothesis programs by measured outcome, never
    // by a supplied context ID. Keep removed boundary and evidence in report.
    let remaining:Vec<_>=initial.iter().filter(|b|intervention.predicts(b)==observed).cloned().collect();
    assert_eq!(remaining.len(),1);
    let inferred=infer(&remaining,&selected).ok_or("context still unidentified")?;
    assert!(infer(&remaining,&Config{load:3,marker:"amber".into()}).is_none(),"unsupported intermediate load must abstain");
    let proposed_context=if inferred{HEAVY}else{LIGHT};
    let mut validation=vec![];
    // Before creating a context binding, independently measure every allowed
    // rig in the proposed new configuration against its seed program.
    for (d,lp,hp) in &pred{
        let expected=if inferred{*hp}else{*lp};
        let (actual,index)=observe(&mut s,"intervention",&selected,*d,"applicability-validation",&mut exposures)?;
        validation.push(json!({"drive":d,"expected":expected,"actual":actual,"observation":index}));
        if actual!=expected{return Err("boundary proposal fails program applicability; do not bind".into())}
    }
    let binding=s.context_bind("intervention",proposed_context,LEDGER,source,&format!("derived context candidate after independent intervention and finite applicability checks: {}",serde_json::to_string(&remaining)?))?;
    let mut scoped=vec![];
    for (d,lp,hp) in &pred{
        let answer=prediction(&s,proposed_context,"intervention",*d)?;
        assert_eq!(answer,if inferred{*hp}else{*lp});scoped.push(json!({"drive":d,"answer":answer}));
    }
    // A distinct crossed configuration was not used for boundary selection.
    // Evaluate the frozen surviving boundary, then validate full bounded rig
    // applicability before creating another explicit binding. No retuning.
    let other=crossed.iter().find(|c|**c!=selected).unwrap();
    let other_heavy=infer(&remaining,other).ok_or("boundary does not identify second configuration")?;
    let other_context=if other_heavy{HEAVY}else{LIGHT};
    let other_source=observe_world(&mut s,"crossed-diagnostic",other)?;
    let mut other_validation=vec![];
    for (d,lp,hp) in &pred{
        let expected=if other_heavy{*hp}else{*lp};
        let (actual,index)=observe(&mut s,"crossed-diagnostic",other,*d,"frozen-boundary-development-diagnostic",&mut exposures)?;
        other_validation.push(json!({"drive":d,"expected":expected,"actual":actual,"observation":index}));
        if actual!=expected{return Err("frozen boundary diagnostic fails; do not bind".into())}
    }
    s.context_bind("crossed-diagnostic",other_context,LEDGER,other_source,
        "frozen discovered boundary plus independently measured finite rig applicability")?;
    let view=s.evidence_view(LEDGER)?;
    s.close()?;
    let s=Store::open(db)?;
    assert_eq!(s.evidence_view(LEDGER)?,view);
    validate_trace_artifacts(&s,&exposures)?;
    for (d,lp,hp) in &pred{
        assert_eq!(prediction(&s,LIGHT,"old-seed",*d)?,*lp);
        assert_eq!(prediction(&s,HEAVY,"new-seed",*d)?,*hp);
        assert_eq!(prediction(&s,proposed_context,"intervention",*d)?,if inferred{*hp}else{*lp});
        assert_eq!(prediction(&s,other_context,"crossed-diagnostic",*d)?,if other_heavy{*hp}else{*lp});
    }
    assert!(s.context_member(if inferred{LIGHT}else{HEAVY},"intervention",&rig(probe.0),LABEL,target()).is_err());
    s.close()?;
    let r=json!({"classification":"authored bounded development fixture; no independent corpus",
      "seed_programs":{"light":light,"heavy":heavy},"seed_cases":cases,"initial_candidates":initial,
      "before_intervention":"ambiguous_for_crossed_config_and_no_correlated_only_experiment",
      "chosen_intervention":{"case":intervention,"guaranteed_elimination":score},
      "remaining":remaining,"unsupported_load_3":"abstain","proposed_context":proposed_context,
      "binding":binding,"applicability":validation,"scoped":scoped,"cold_recovered":true,
      "distinct_crossed_development_diagnostic":{"configuration":other,"context":other_context,"validated":other_validation},
      "exposures":exposures,"ledger_revision":view["revision"],"ledger_digest":view["revision_digest"]});
    fs::write(report,serde_json::to_vec_pretty(&r)?)?;
    println!("{}",json!({"initial_candidates":r["initial_candidates"],"remaining":r["remaining"],"chosen_intervention":r["chosen_intervention"],
      "applicability_checked":validation.len(),"distinct_crossed_development_diagnostic_checked":other_validation.len(),"verified_artifacts":exposures.len(),"cold_recovered":true,"interpolation":"abstain"}));
    Ok(())
}
