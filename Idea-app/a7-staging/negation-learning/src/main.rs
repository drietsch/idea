//! A7e prospective toy semantic-scope acquisition. No raw English parser,
//! no neural weights, no EWT/benchmark data, and no new canonical app edits.
//! Inspired by `idea/scope.rs` version-space minimax and `idea/evidence.rs`
//! immutable counterexample ledger. The oracle operates on closed simulated
//! logs and counted populations, independently of the learner's formula IR.
use std::collections::{BTreeMap,BTreeSet};

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
enum Family { Report, Plan, Every, Some }
const FAMILIES:[Family;4]=[Family::Report,Family::Plan,Family::Every,Family::Some];
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
enum Boundary { Matrix, Embedded, Unknown }
const BOUNDARIES:[Boundary;2]=[Boundary::Matrix,Boundary::Embedded];
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct Frame {family:Family,boundary:Boundary}
// All frames carry the same negative morphology/attachment class. `Boundary`
// is an explicitly supplied structural/semantic proposal, not inferred from
// token order, lexical identity, or a negative cue. Unknown stays unsupported.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
enum Placement { Outside, Inside, FlattenActual }
const PLACEMENTS:[Placement;3]=[Placement::Outside,Placement::Inside,Placement::FlattenActual];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Content { Positive, Negative }
#[derive(Clone,Debug,PartialEq,Eq)]
enum Formula { Actual(Content), Report(Content), Plan(Content), Every(Content), Some(Content), Not(Box<Formula>) }

/// Supplied executable primitives: report and plan contents are records, not
/// truth in the actual world. Quantification ranges over a finite domain.
/// Negation's site is *not* supplied as a rule by these primitives.
fn base(f:Family,c:Content)->Formula{match f{Family::Report=>Formula::Report(c),Family::Plan=>Formula::Plan(c),Family::Every=>Formula::Every(c),Family::Some=>Formula::Some(c)}}
fn compile(frame:Frame,p:Placement)->Formula{match p{Placement::Outside=>Formula::Not(Box::new(base(frame.family,Content::Positive))),Placement::Inside=>base(frame.family,Content::Negative),Placement::FlattenActual=>Formula::Actual(Content::Negative)}}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct World { actual:bool, report_positive:bool,report_negative:bool,plan_positive:bool,plan_negative:bool,population:Vec<bool> }
fn pos(c:Content,b:bool)->bool{match c{Content::Positive=>b,Content::Negative=>!b}}
fn evaluate(f:&Formula,w:&World)->bool{match f{
    Formula::Actual(c)=>pos(*c,w.actual),
    Formula::Report(c)=>match c{Content::Positive=>w.report_positive,Content::Negative=>w.report_negative},
    Formula::Plan(c)=>match c{Content::Positive=>w.plan_positive,Content::Negative=>w.plan_negative},
    Formula::Every(c)=>w.population.iter().all(|b|pos(*c,*b)),
    Formula::Some(c)=>w.population.iter().any(|b|pos(*c,*b)),
    Formula::Not(x)=>!evaluate(x,w),
}}

/// Independent simulation/teacher implementation. It does NOT call compile,
/// evaluate, Placement, the version space, or the learner's formula IR.
/// The independent operational instruction channels are supplied as toy
/// contrast environments, not learned English meanings or natural-language
/// gold from a benchmark. These are closed worlds: absence of a log entry is
/// observed absence in the complete simulated log, never open-world silence.
mod oracle {
    use super::{Boundary,Family,Frame,World};
    pub fn observe(frame:Frame,w:&World)->Option<bool>{
        let count=w.population.iter().filter(|x|**x).count();
        match (frame.family,frame.boundary){
            (Family::Report,Boundary::Matrix)=>Some(!w.report_positive),
            (Family::Report,Boundary::Embedded)=>Some(w.report_negative),
            (Family::Plan,Boundary::Matrix)=>Some(!w.plan_positive),
            (Family::Plan,Boundary::Embedded)=>Some(w.plan_negative),
            (Family::Every,Boundary::Matrix)=>Some(count<w.population.len()),
            (Family::Every,Boundary::Embedded)=>Some(count==0),
            (Family::Some,Boundary::Matrix)=>Some(count==0),
            (Family::Some,Boundary::Embedded)=>Some(count<w.population.len()),
            (_,Boundary::Unknown)=>None,
        }
    }
}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct Experiment {id:String,frame:Frame,world:World}
#[derive(Clone,Debug,PartialEq,Eq)]
struct Observation {id:String,experiment:Experiment,truth:bool}
#[derive(Clone,Debug,Default)]
struct Ledger {observations:Vec<Observation>}
impl Ledger {
    fn append(&mut self,obs:Observation)->Result<(),String>{
        if obs.id.is_empty()||self.observations.iter().any(|o|o.id==obs.id){return Err("duplicate or empty immutable observation identity".into())}
        if obs.experiment.frame.boundary==Boundary::Unknown{return Err("unknown boundary has no operational observation channel".into())}
        if self.observations.iter().any(|o|o.experiment.id==obs.experiment.id&&o.experiment!=obs.experiment){return Err("experiment ID does not identify a stable input".into())}
        self.observations.push(obs);Ok(())
    }
    fn groups(&self)->BTreeMap<Experiment,BTreeSet<bool>>{let mut result=BTreeMap::<Experiment,BTreeSet<bool>>::new();for o in &self.observations{result.entry(o.experiment.clone()).or_default().insert(o.truth);}result}
}
#[derive(Clone,Debug)]
struct VersionSpace {cells:BTreeMap<Frame,BTreeSet<Placement>>,conflicts:Vec<Experiment>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Prediction {True,False,AbstainUnknownBoundary,AbstainAmbiguous,AbstainConflict,AbstainContradicted}
impl VersionSpace {
    fn new()->Self{Self{cells:FAMILIES.into_iter().flat_map(|family|BOUNDARIES.into_iter().map(move|boundary|(Frame{family,boundary},PLACEMENTS.into_iter().collect()))).collect(),conflicts:vec![]}}
    /// Equivalent to enumerating the Cartesian product of 3^8 candidate
    /// programs; this compact representation makes active split exact.
    fn survivor_count(&self)->usize{self.cells.values().map(BTreeSet::len).product()}
    fn replay(ledger:&Ledger)->Self{
        let mut v=Self::new();for (e,outcomes) in ledger.groups(){
            if outcomes.len()!=1{v.conflicts.push(e);continue}
            let observed=*outcomes.iter().next().unwrap();if let Some(c)=v.cells.get_mut(&e.frame){c.retain(|p|evaluate(&compile(e.frame,*p),&e.world)==observed);}
        }v
    }
    fn predict(&self,frame:Frame,w:&World)->Prediction{
        if frame.boundary==Boundary::Unknown{return Prediction::AbstainUnknownBoundary}
        if !self.conflicts.is_empty(){return Prediction::AbstainConflict}
        if self.survivor_count()==0{return Prediction::AbstainContradicted}
        let answers:BTreeSet<_>=self.cells[&frame].iter().map(|p|evaluate(&compile(frame,*p),w)).collect();
        if answers.len()!=1{Prediction::AbstainAmbiguous}else if answers.contains(&true){Prediction::True}else{Prediction::False}
    }
    /// Program induction by factoring equal, uniquely established cells.
    /// Unlike selecting by simplicity alone, this does not assert a reusable
    /// rule until all supplied operator families agree under each boundary.
    fn factor(&self)->Option<Rule>{
        if !self.conflicts.is_empty()||self.cells.values().any(|c|c.len()!=1){return None}
        let get=|b|{let v:BTreeSet<_>=FAMILIES.iter().filter_map(|f|self.cells[&Frame{family:*f,boundary:b}].iter().next().copied()).collect();(v.len()==1).then(||*v.iter().next().unwrap())};
        Some(Rule{matrix:get(Boundary::Matrix)?,embedded:get(Boundary::Embedded)?})
    }
    fn next<'a>(&self,ledger:&Ledger,pool:&'a[Experiment])->Option<(&'a Experiment,usize)>{
        if !self.conflicts.is_empty()||self.survivor_count()==0{return None}
        let seen:BTreeSet<_>=ledger.observations.iter().map(|x|x.experiment.id.as_str()).collect();let mut best=None;
        for e in pool.iter().filter(|e|!seen.contains(e.id.as_str())){
            let Some(c)=self.cells.get(&e.frame)else{continue};if c.len()<2{continue}
            let yes=c.iter().filter(|p|evaluate(&compile(e.frame,**p),&e.world)).count();let no=c.len()-yes;
            // Same minimax objective as the prior scope learner: worst-case
            // eliminations across the Cartesian product; no arbitrary reward.
            let eliminated=yes.min(no)*(self.survivor_count()/c.len());
            if eliminated>0&&best.is_none_or(|(_,score)|eliminated>score){best=Some((e,eliminated));}
        }best
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Rule{matrix:Placement,embedded:Placement}
impl Rule {
    fn execute(self,f:Frame,w:&World)->Option<bool>{let p=match f.boundary{Boundary::Matrix=>self.matrix,Boundary::Embedded=>self.embedded,Boundary::Unknown=>return None};Some(evaluate(&compile(f,p),w))}
}
fn worlds(domain_size:usize)->Vec<World>{(0..(1usize<<(5+domain_size))).map(|mask|{let bit=|i:usize|mask&(1usize<<i)!=0;World{actual:bit(0),report_positive:bit(1),report_negative:bit(2),plan_positive:bit(3),plan_negative:bit(4),population:(0..domain_size).map(|i|bit(i+5)).collect()}}).collect()}
/// Training pool contains two-entity worlds only. Each family has both
/// boundaries. Holdout uses three/four-entity worlds; no exact world overlap.
fn pool(families:&[Family])->Vec<Experiment>{let mut out=Vec::new();for f in families{for b in BOUNDARIES{for(i,w)in worlds(2).into_iter().enumerate(){out.push(Experiment{id:format!("train:{f:?}:{b:?}:{i}"),frame:Frame{family:*f,boundary:b},world:w})}}}out}
#[derive(Debug)]struct Step{id:String,frame:Frame,answer:bool,elimination_guarantee:usize,remaining:usize}
fn learn(ledger:&mut Ledger,experiments:&[Experiment])->Vec<Step>{
    let mut trace=Vec::new();loop{let v=VersionSpace::replay(ledger);let Some((e,score))=v.next(ledger,experiments)else{break};let truth=oracle::observe(e.frame,&e.world).expect("operational teacher channel");
        ledger.append(Observation{id:format!("observation:{}",ledger.observations.len()),experiment:e.clone(),truth}).unwrap();let next=VersionSpace::replay(ledger);trace.push(Step{id:e.id.clone(),frame:e.frame,answer:truth,elimination_guarantee:score,remaining:next.survivor_count()});}
    trace
}
/// Ablation: all utterances have the same supplied cue/attachment class;
/// a cue-only rule can choose one placement but cannot condition on boundary.
fn attachment_only_survivors(ledger:&Ledger)->Vec<Placement>{PLACEMENTS.into_iter().filter(|p|ledger.observations.iter().all(|o|evaluate(&compile(o.experiment.frame,*p),&o.experiment.world)==o.truth)).collect()}
fn heldout(rule:Rule)->(usize,usize){let mut pass=0;let mut total=0;for f in FAMILIES{for b in BOUNDARIES{for n in [3,4]{for w in worlds(n){let frame=Frame{family:f,boundary:b};total+=1;pass+=usize::from(rule.execute(frame,&w)==oracle::observe(frame,&w));}}}}(pass,total)}
fn main(){
    let mut ledger=Ledger::default();let initial=VersionSpace::replay(&ledger).survivor_count();let first=learn(&mut ledger,&pool(&[Family::Report,Family::Every]));let partial=VersionSpace::replay(&ledger);assert!(partial.factor().is_none());
    let second=learn(&mut ledger,&pool(&FAMILIES));let final_space=VersionSpace::replay(&ledger);let rule=final_space.factor().expect("scope rule identified by observations");let (pass,total)=heldout(rule);
    println!("candidate_programs_initial={initial} partial_remaining={} final_remaining={} feedback={} learned_rule={rule:?} holdout={pass}/{total} attachment_only_survivors={}",partial.survivor_count(),final_space.survivor_count(),ledger.observations.len(),attachment_only_survivors(&ledger).len());
    for step in first.iter().chain(&second){println!("{} {:?} truth={} guaranteed_eliminations={} remaining={}",step.id,step.frame,step.answer,step.elimination_guarantee,step.remaining);}
    println!("unknown_boundary={:?}; pending real-language scope acquisition; toy teacher truth only",final_space.predict(Frame{family:Family::Report,boundary:Boundary::Unknown},&worlds(2)[0]));
}

#[cfg(test)]mod tests{
    use super::*;
    fn world(actual:bool,rp:bool,rn:bool,pp:bool,pn:bool,population:Vec<bool>)->World{World{actual,report_positive:rp,report_negative:rn,plan_positive:pp,plan_negative:pn,population}}
    #[test]fn active_learning_identifies_reusable_rule_without_seeded_scope_labels(){let mut l=Ledger::default();assert_eq!(VersionSpace::replay(&l).survivor_count(),6561);let steps=learn(&mut l,&pool(&FAMILIES));let v=VersionSpace::replay(&l);assert_eq!(v.survivor_count(),1);let rule=v.factor().unwrap();assert_eq!(rule,Rule{matrix:Placement::Outside,embedded:Placement::Inside});assert!(steps.len()<pool(&FAMILIES).len());let(pass,total)=heldout(rule);assert_eq!(pass,total);assert_eq!(total,6144);assert!(attachment_only_survivors(&l).is_empty());}
    #[test]fn underdetermined_operator_or_boundary_abstains(){let mut l=Ledger::default();learn(&mut l,&pool(&[Family::Report,Family::Every]));let v=VersionSpace::replay(&l);let w=world(true,true,false,true,true,vec![true,false]);assert!(v.factor().is_none());assert_eq!(v.predict(Frame{family:Family::Plan,boundary:Boundary::Matrix},&w),Prediction::AbstainAmbiguous);assert_eq!(v.predict(Frame{family:Family::Report,boundary:Boundary::Unknown},&w),Prediction::AbstainUnknownBoundary);}
    #[test]fn report_and_plan_do_not_flatten_actual_truth(){let mut l=Ledger::default();learn(&mut l,&pool(&FAMILIES));let r=VersionSpace::replay(&l).factor().unwrap();let w=world(true,false,false,true,true,vec![true,false]);assert_eq!(r.execute(Frame{family:Family::Report,boundary:Boundary::Matrix},&w),Some(true));assert_eq!(r.execute(Frame{family:Family::Report,boundary:Boundary::Embedded},&w),Some(false));assert_eq!(r.execute(Frame{family:Family::Plan,boundary:Boundary::Matrix},&w),Some(false));assert_eq!(r.execute(Frame{family:Family::Plan,boundary:Boundary::Embedded},&w),Some(true));}
    #[test]fn quantifier_scopes_differ_on_mixed_population(){let mut l=Ledger::default();learn(&mut l,&pool(&FAMILIES));let r=VersionSpace::replay(&l).factor().unwrap();let w=world(true,false,false,false,false,vec![true,false,true]);assert_eq!(r.execute(Frame{family:Family::Every,boundary:Boundary::Matrix},&w),Some(true));assert_eq!(r.execute(Frame{family:Family::Every,boundary:Boundary::Embedded},&w),Some(false));assert_eq!(r.execute(Frame{family:Family::Some,boundary:Boundary::Matrix},&w),Some(false));assert_eq!(r.execute(Frame{family:Family::Some,boundary:Boundary::Embedded},&w),Some(true));}
    #[test]fn conflict_remains_visible_and_blocks_activation(){let mut l=Ledger::default();learn(&mut l,&pool(&FAMILIES));let old=l.observations[0].clone();l.append(Observation{id:"conflicting-independent-observation".into(),experiment:old.experiment.clone(),truth:!old.truth}).unwrap();let v=VersionSpace::replay(&l);assert_eq!(v.conflicts.len(),1);assert!(v.factor().is_none());assert_eq!(v.predict(old.experiment.frame,&old.experiment.world),Prediction::AbstainConflict);assert_eq!(l.observations[0],old);}
    #[test]fn impossible_consistent_labels_reject_all_programs(){let mut l=Ledger::default();let f=Frame{family:Family::Report,boundary:Boundary::Matrix};let w=world(true,true,false,false,false,vec![false,false]);let e=Experiment{id:"adversarial-observation".into(),frame:f,world:w.clone()}; // every candidate false
        l.append(Observation{id:"counterexample".into(),experiment:e,truth:true}).unwrap();let v=VersionSpace::replay(&l);assert_eq!(v.survivor_count(),0);assert_eq!(v.predict(f,&w),Prediction::AbstainContradicted);assert!(v.next(&l,&pool(&FAMILIES)).is_none());}
}
