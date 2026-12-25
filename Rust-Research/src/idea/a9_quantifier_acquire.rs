//! A9h: persistent acquisition of a finite operational quantifier program.
//! The hypothesis domain, typed set primitives, and source attestation are
//! explicit supplied assumptions; reduction is by observed truth only. No
//! operator spelling is interpreted, no neural weight, raw-English mapping,
//! global entity identity, or world fact is inferred.
use super::{Book,Res,Store,rec,sha,valid_id};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

const SPEC_SCHEMA:&str="idea-a9h-quantifier-spec-v1";
const DOMAIN:&str="finite_complete_set_world_v1";
const FAMILIES_VERSION:&str="a9h-six-set-programs-v1";
const MAX_EVENTS:usize=512;
const MAX_ENTITIES:usize=64;
const POOL_MAX_UNIVERSE:usize=3;

fn strict_id(s:&str)->Res<()>{
    valid_id(s)?;
    if s.len()>80||!s.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'_'|b'-'|b'.')){
        return Err("quantifier identifiers must be 1..80 ASCII alphanumeric/dot/dash/underscore bytes".into())
    }Ok(())
}
fn root_key(id:&str)->String{format!("quantifier-program:{id}")}
fn obs_key(id:&str,i:usize)->String{format!("{}:obs:{i:08}",root_key(id))}
fn policy_key(id:&str,i:usize)->String{format!("{}:policy:{i:08}",root_key(id))}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Spec{
    schema:String,
    operator_symbol:String,
    closed_hypothesis_domain_attested:bool,
    operational_domain:String,
}
impl Spec{
    fn validate(&self)->Res<()>{
        strict_id(&self.operator_symbol)?;
        if self.schema!=SPEC_SCHEMA||self.operational_domain!=DOMAIN||!self.closed_hypothesis_domain_attested{
            return Err("explicit closed finite operational hypothesis-domain attestation required".into())
        }Ok(())
    }
}

/// IDs are local to one supplied finite world. Membership vectors are exact
/// sets only when complete_membership is explicitly attested by the caller.
/// Canonical sorting does not create identity across worlds or inquiries.
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct World{
    universe:Vec<String>,
    restrictor:Vec<String>,
    scope:Vec<String>,
    complete_membership:bool,
}
impl World{
    fn normalize(mut self)->Res<Self>{
        if self.universe.is_empty()||self.universe.len()>MAX_ENTITIES||
            self.restrictor.len()>self.universe.len()||self.scope.len()>self.universe.len(){
            return Err("nonempty finite universe and membership budget required".into())
        }
        for xs in [&mut self.universe,&mut self.restrictor,&mut self.scope]{
            for x in xs.iter(){strict_id(x)?}
            xs.sort();
            if xs.windows(2).any(|p|p[0]==p[1]){return Err("duplicate element in finite set".into())}
        }
        if self.restrictor.iter().chain(&self.scope).any(|x|self.universe.binary_search(x).is_err()){
            return Err("set membership outside supplied universe".into())
        }Ok(self)
    }
    fn decode(v:&Value)->Res<Self>{serde_json::from_value::<Self>(v.clone())?.normalize()}
}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="snake_case")]
enum Family{
    ForallRestrictorImpliesScope,
    ExistsRestrictorAndScope,
    NoIntersection,
    ExistsRestrictorAndNotScope,
    NonemptyForall,
    ExactlyOneIntersection,
}
const FAMILIES:[Family;6]=[
    Family::ForallRestrictorImpliesScope,Family::ExistsRestrictorAndScope,Family::NoIntersection,
    Family::ExistsRestrictorAndNotScope,Family::NonemptyForall,Family::ExactlyOneIntersection
];
impl Family{
    /// Learner's operational candidate evaluator: set operations only.
    fn predict(self,w:&World)->bool{
        let r:BTreeSet<_>=w.restrictor.iter().collect();
        let s:BTreeSet<_>=w.scope.iter().collect();
        match self{
            Self::ForallRestrictorImpliesScope=>r.is_subset(&s),
            Self::ExistsRestrictorAndScope=>!r.is_disjoint(&s),
            Self::NoIntersection=>r.is_disjoint(&s),
            Self::ExistsRestrictorAndNotScope=>r.difference(&s).next().is_some(),
            Self::NonemptyForall=>!r.is_empty()&&r.is_subset(&s),
            Self::ExactlyOneIntersection=>r.intersection(&s).count()==1,
        }
    }
    fn definition(self)->Value{
        let expr=match self{
            Self::ForallRestrictorImpliesScope=>json!({"op":"empty","arg":{"op":"difference","left":"R","right":"S"}}),
            Self::ExistsRestrictorAndScope=>json!({"op":"nonempty","arg":{"op":"intersection","left":"R","right":"S"}}),
            Self::NoIntersection=>json!({"op":"empty","arg":{"op":"intersection","left":"R","right":"S"}}),
            Self::ExistsRestrictorAndNotScope=>json!({"op":"nonempty","arg":{"op":"difference","left":"R","right":"S"}}),
            Self::NonemptyForall=>json!({"op":"and","items":[{"op":"nonempty","arg":"R"},{"op":"empty","arg":{"op":"difference","left":"R","right":"S"}}]}),
            Self::ExactlyOneIntersection=>json!({"op":"cardinality_equals","arg":{"op":"intersection","left":"R","right":"S"},"value":1}),
        };
        json!({"family":self,"program":expr,"program_domain":DOMAIN,"symbolic_not_neural":true})
    }
}
/// Separate receipt checker: direct traversal over the supplied universe,
/// rather than the learner's set operations or candidate expression tree.
/// This checks operational calculations, not human language truth.
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Calculation{
    universe_size:usize,
    restrictor_count:usize,
    scope_count:usize,
    intersection:Vec<String>,
    restrictor_outside_scope:Vec<String>,
    answer:bool,
}
fn check_calculation(f:Family,w:&World)->Calculation{
    let mut r=0;let mut s=0;let mut inside=Vec::new();let mut outside=Vec::new();
    for x in &w.universe{
        let in_r=w.restrictor.iter().any(|e|e==x);
        let in_s=w.scope.iter().any(|e|e==x);
        if in_s{s+=1}
        if in_r{r+=1;if in_s{inside.push(x.clone())}else{outside.push(x.clone())}}
    }
    let a=inside.len();let b=outside.len();
    let answer=match f{
        Family::ForallRestrictorImpliesScope=>a==r,
        Family::ExistsRestrictorAndScope=>a>0,
        Family::NoIntersection=>a==0,
        Family::ExistsRestrictorAndNotScope=>b>0,
        Family::NonemptyForall=>r>0&&a==r,
        Family::ExactlyOneIntersection=>a==1,
    };
    Calculation{universe_size:w.universe.len(),restrictor_count:r,scope_count:s,intersection:inside,restrictor_outside_scope:outside,answer}
}
fn checked_prediction(f:Family,w:&World)->bool{check_calculation(f,w).answer}

/// The simulator is deliberately separate from both the version-space learner
/// and the receipt evaluator. Profiles represent authored operational test
/// controllers, not English words; the learner sees only their measurements.
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
enum SimulatorProfile{AllPass,AnyPass,NoOverlap,HasFailedMember,AllNonempty,ExactlyOnePass}
fn simulator(profile:SimulatorProfile,w:&World)->bool{
    let mut passed=0usize;let mut failed=0usize;
    for item in &w.restrictor{
        let sensor_passes=w.scope.contains(item);
        if sensor_passes{passed+=1}else{failed+=1}
    }
    match profile{
        SimulatorProfile::AllPass=>failed==0,
        SimulatorProfile::AnyPass=>passed!=0,
        SimulatorProfile::NoOverlap=>passed==0,
        SimulatorProfile::HasFailedMember=>failed!=0,
        SimulatorProfile::AllNonempty=>failed==0&&passed!=0,
        SimulatorProfile::ExactlyOnePass=>passed==1,
    }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum Source{
    CallerAttested{measurement_id:String,complete_world_attested:bool},
    ControlledSimulator{measurement_id:String,complete_world_attested:bool,profile:SimulatorProfile},
}
impl Source{
    fn measurement_id(&self)->&str{match self{
        Self::CallerAttested{measurement_id,..}|Self::ControlledSimulator{measurement_id,..}=>measurement_id
    }}
    fn verify(&self,w:&World,truth:Option<bool>)->Res<()>{
        strict_id(self.measurement_id())?;
        if !w.complete_membership{return Err("training requires a complete supplied membership world".into())}
        match self{
            Self::CallerAttested{complete_world_attested,..}=>{
                if !complete_world_attested{return Err("caller must explicitly attest complete membership".into())}
            },
            Self::ControlledSimulator{complete_world_attested,profile,..}=>{
                if !complete_world_attested||truth!=Some(simulator(*profile,w)){
                    return Err("controlled simulator measurement does not replay".into())
                }
            }
        }Ok(())
    }
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Experiment{id:String,world:World}
fn pool()->Res<Vec<Experiment>>{
    let mut result=Vec::new();let mut ids=BTreeSet::new();
    // Enumerate each finite universe with all four independent membership
    // states per item: neither, R only, S only, both. Size 1..3 gives 84.
    for n in 1..=POOL_MAX_UNIVERSE{
        let universe=(0..n).map(|i|format!("q{i}")).collect::<Vec<_>>();
        for code in 0..4usize.pow(n as u32){
            let mut k=code;let mut r=Vec::new();let mut s=Vec::new();
            for x in &universe{
                let bits=k%4;k/=4;
                if bits&1!=0{r.push(x.clone())}if bits&2!=0{s.push(x.clone())}
            }
            let world=World{universe:universe.clone(),restrictor:r,scope:s,complete_membership:true}.normalize()?;
            let id=format!("setworld-{}",&sha(&world)?[..32]);
            if !ids.insert(id.clone()){return Err("experiment digest collision".into())}
            result.push(Experiment{id,world});
        }
    }Ok(result)
}
fn root_record(spec:&Spec,p:&[Experiment])->Res<super::Record>{
    spec.validate()?;
    let definitions=FAMILIES.iter().map(|f|f.definition()).collect::<Vec<_>>();
    Ok(rec("IdeaQuantifierProgramInquiry",json!({
        "schema":SPEC_SCHEMA,"spec":spec,"operational_domain":DOMAIN,
        "hypothesis_domain_version":FAMILIES_VERSION,"candidate_definitions":definitions,
        "candidate_domain_sha256":sha(&definitions)?,"experiment_pool_sha256":sha(&p)?,
        "experiment_count":p.len(),"pool_max_universe":POOL_MAX_UNIVERSE,
        "supplied_primitives":["finite_nonempty_universe","complete_R_membership","complete_S_membership","set_intersection","set_difference","empty","nonempty","cardinality"],
        "source_assumption":"caller attests the operational generator is in the declared finite candidate domain; this is not a theorem about language",
        "activation_requires":["unique_surviving_family","both_truth_outcomes","confirmed_empty_restrictor","at_least_two_distinct_confirmed_worlds","no_unresolved_same_world_conflict"],
        "human_semantics_acquired":false,"raw_english_mapping_acquired":false,"world_commitment":false
    }),&[]))
}

#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
enum SelectionKind{Distinguish,ConfirmEmptyRestrictor,ConfirmBothOutcomes,ConfirmDistinctWorlds}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Selection{
    kind:SelectionKind,experiment:Experiment,
    guaranteed_elimination:usize,
    predicted_true:Vec<Family>,predicted_false:Vec<Family>,
    surviving_space_sha256:String,active_evidence_sha256:String,
}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
enum Mode{Active,Challenge}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Entry{
    key:String,mode:Mode,request:Value,request_sha256:String,
    previous_history_sha256:String,world:World,world_sha256:String,
    truth:Option<bool>,source:Source,supersedes:Option<String>,
    selection:Option<Selection>,
}
#[derive(Debug,Deserialize)]
#[serde(deny_unknown_fields)]
struct Feedback{experiment_id:String,truth:Option<bool>,source:Source}
#[derive(Debug,Deserialize)]
#[serde(deny_unknown_fields)]
struct Challenge{world:Value,truth:Option<bool>,source:Source,supersedes:Option<String>}
#[derive(Default,Clone,Debug)]
struct Bucket{positive:Vec<String>,negative:Vec<String>,unknown:Vec<String>}
impl Bucket{
    fn contradictory(&self)->bool{!self.positive.is_empty()&&!self.negative.is_empty()}
    fn confirmed(&self)->Option<bool>{
        if self.contradictory()||!self.unknown.is_empty(){None}
        else if !self.positive.is_empty(){Some(true)}else if !self.negative.is_empty(){Some(false)}else{None}
    }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct SupportSummary{
    confirmed_worlds:usize,confirmed_true_worlds:usize,confirmed_false_worlds:usize,
    confirmed_empty_restrictor_worlds:usize,unknown_worlds:usize,contradictory_worlds:usize,
}
impl SupportSummary{
    fn sufficient(&self)->bool{
        self.confirmed_worlds>=2&&self.confirmed_true_worlds>0&&self.confirmed_false_worlds>0&&
        self.confirmed_empty_restrictor_worlds>0&&self.contradictory_worlds==0
    }
}
#[derive(Clone,Debug)]
struct Analysis{
    buckets:BTreeMap<World,Bucket>,
    survivors:Vec<Family>,
    support:SupportSummary,
    active_evidence_sha256:String,
}
impl Analysis{
    fn eligible(&self)->bool{self.survivors.len()==1&&self.support.sufficient()}
}
fn active_entries(entries:&[Entry])->Vec<&Entry>{
    let superseded:BTreeSet<_>=entries.iter().filter_map(|x|x.supersedes.as_deref()).collect();
    entries.iter().filter(|x|!superseded.contains(x.key.as_str())).collect()
}
type Evaluator=fn(Family,&World)->bool;
fn analyse(entries:&[Entry],eval:Evaluator)->Res<Analysis>{
    let active=active_entries(entries);
    let mut buckets=BTreeMap::<World,Bucket>::new();
    for x in &active{
        let b=buckets.entry(x.world.clone()).or_default();
        match x.truth{Some(true)=>b.positive.push(x.key.clone()),Some(false)=>b.negative.push(x.key.clone()),None=>b.unknown.push(x.key.clone())}
    }
    let mut support=SupportSummary{confirmed_worlds:0,confirmed_true_worlds:0,confirmed_false_worlds:0,
        confirmed_empty_restrictor_worlds:0,unknown_worlds:0,contradictory_worlds:0};
    for (w,b) in &buckets{
        if b.contradictory(){support.contradictory_worlds+=1;}
        if !b.unknown.is_empty(){support.unknown_worlds+=1;}
        if let Some(t)=b.confirmed(){
            support.confirmed_worlds+=1;if t{support.confirmed_true_worlds+=1}else{support.confirmed_false_worlds+=1}
            if w.restrictor.is_empty(){support.confirmed_empty_restrictor_worlds+=1}
        }
    }
    let survivors=FAMILIES.into_iter().filter(|f|buckets.iter().all(|(w,b)|b.confirmed().is_none_or(|t|eval(*f,w)==t))).collect();
    Ok(Analysis{buckets,survivors,support,active_evidence_sha256:sha(&active)?})
}
fn verify_analysis(entries:&[Entry])->Res<Analysis>{
    let a=analyse(entries,Family::predict)?;let check=analyse(entries,checked_prediction)?;
    if a.survivors!=check.survivors||a.support!=check.support||a.active_evidence_sha256!=check.active_evidence_sha256{
        return Err("independent version-space replay disagreement".into())
    }Ok(a)
}
fn select(entries:&[Entry],p:&[Experiment],eval:Evaluator)->Res<Option<Selection>>{
    let a=analyse(entries,eval)?;
    if a.support.contradictory_worlds>0||a.survivors.is_empty()||a.eligible(){return Ok(None)}
    let kind=if a.survivors.len()>1{SelectionKind::Distinguish}
        else if a.support.confirmed_empty_restrictor_worlds==0{SelectionKind::ConfirmEmptyRestrictor}
        else if a.support.confirmed_true_worlds==0||a.support.confirmed_false_worlds==0{SelectionKind::ConfirmBothOutcomes}
        else{SelectionKind::ConfirmDistinctWorlds};
    let mut best:Option<Selection>=None;
    let space_sha=sha(&a.survivors)?;
    for e in p.iter().filter(|e|!a.buckets.contains_key(&e.world)){
        let (yes,no):(Vec<_>,Vec<_>)=a.survivors.iter().copied().partition(|f|eval(*f,&e.world));
        let g=yes.len().min(no.len());
        let useful=match kind{
            SelectionKind::Distinguish=>g>0,
            SelectionKind::ConfirmEmptyRestrictor=>e.world.restrictor.is_empty(),
            SelectionKind::ConfirmBothOutcomes=>(a.support.confirmed_true_worlds==0&&!yes.is_empty())||
                (a.support.confirmed_false_worlds==0&&!no.is_empty()),
            SelectionKind::ConfirmDistinctWorlds=>true,
        };
        if !useful{continue}
        // Deterministic maximum worst-case elimination. Pool order is a
        // stable tie-break, not a learned statistical weight or score.
        if best.as_ref().is_none_or(|old|g>old.guaranteed_elimination){
            best=Some(Selection{kind,experiment:e.clone(),guaranteed_elimination:g,
                predicted_true:yes,predicted_false:no,surviving_space_sha256:space_sha.clone(),
                active_evidence_sha256:a.active_evidence_sha256.clone()})
        }
    }Ok(best)
}
fn checked_selection(entries:&[Entry],p:&[Experiment])->Res<Option<Selection>>{
    let a=select(entries,p,Family::predict)?;let b=select(entries,p,checked_prediction)?;
    if a!=b{return Err("independent experiment split replay disagreement".into())}Ok(a)
}
fn construct_entry(id:&str,entries:&[Entry],p:&[Experiment],mode:Mode,request:Value)->Res<Entry>{
    if entries.len()>=MAX_EVENTS{return Err("quantifier observation budget".into())}
    if request.get("truth").is_none(){return Err("explicit truth true, false, or null required".into())}
    let (world,truth,source,supersedes,selection)=match mode{
        Mode::Active=>{
            let x:Feedback=serde_json::from_value(request.clone())?;
            strict_id(&x.experiment_id)?;
            let chosen=checked_selection(entries,p)?.ok_or("no current distinguishing/confirmation experiment")?;
            if x.experiment_id!=chosen.experiment.id{return Err("feedback does not match the current selected experiment".into())}
            (chosen.experiment.world.clone(),x.truth,x.source,None,Some(chosen))
        },
        Mode::Challenge=>{
            let x:Challenge=serde_json::from_value(request.clone())?;
            let world=World::decode(&x.world)?;
            if let Some(key)=x.supersedes.as_ref(){
                let prior=active_entries(entries).into_iter().find(|e|e.key==*key).ok_or("supersession must reference an active earlier observation in this inquiry")?;
                if prior.world!=world{return Err("correction must retain exact canonical membership world".into())}
            }
            (world,x.truth,x.source,x.supersedes,None)
        }
    };
    source.verify(&world,truth)?;
    if entries.iter().any(|e|e.source.measurement_id()==source.measurement_id()){
        return Err("measurement identifier previously used; correction requires new evidence".into())
    }
    Ok(Entry{key:obs_key(id,entries.len()),mode,request_sha256:sha(&request)?,request,
        previous_history_sha256:sha(&entries)?,world_sha256:sha(&world)?,world,truth,source,supersedes,selection})
}
fn observation_record(id:&str,i:usize,e:&Entry)->Res<super::Record>{
    let root=root_key(id);let previous=(i>0).then(||obs_key(id,i-1));
    let mut ls=vec![("IN_QUANTIFIER_INQUIRY",root.as_str())];
    if let Some(p)=previous.as_ref(){ls.push(("PREVIOUS_OBSERVATION",p))}
    if let Some(p)=e.supersedes.as_ref(){ls.push(("SUPERSEDES_MEASUREMENT",p))}
    Ok(rec("IdeaQuantifierProgramObservation",serde_json::to_value(e)?,&ls))
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Policy{
    version:usize,through_events:usize,history_sha256:String,active_evidence_sha256:String,
    family:Family,program:Value,program_sha256:String,support:SupportSummary,
    independent_acquisition_replay:bool,human_semantics_acquired:bool,raw_english_mapping_acquired:bool,world_commitment:bool,
}
fn build_policy(entries:&[Entry],version:usize)->Res<Policy>{
    let a=verify_analysis(entries)?;
    if !a.eligible(){return Err("unique family and independent contrast support required for activation".into())}
    let f=a.survivors.iter().copied().next().ok_or("missing unique family")?;let program=f.definition();
    Ok(Policy{version,through_events:entries.len(),history_sha256:sha(&entries)?,active_evidence_sha256:a.active_evidence_sha256,
        family:f,program_sha256:sha(&program)?,program,support:a.support,independent_acquisition_replay:true,
        human_semantics_acquired:false,raw_english_mapping_acquired:false,world_commitment:false})
}
fn policy_record(id:&str,p:&Policy)->Res<super::Record>{
    let root=root_key(id);let prior=(p.version>0).then(||policy_key(id,p.version-1));
    let last=p.through_events.checked_sub(1).map(|n|obs_key(id,n)).ok_or("activation without observation")?;
    let mut ls=vec![("ACQUIRED_FROM_INQUIRY",root.as_str()),("LAST_ACTIVATION_OBSERVATION",last.as_str())];
    if let Some(p)=prior.as_ref(){ls.push(("REPLACES_POLICY",p))}
    Ok(rec("IdeaQuantifierProgramPolicy",serde_json::to_value(p)?,&ls))
}
#[derive(Debug)]
struct Loaded{spec:Spec,entries:Vec<Entry>,policies:Vec<Policy>}
impl Loaded{
    fn current_policy(&self)->Option<&Policy>{
        self.policies.last().filter(|p|p.through_events==self.entries.len())
    }
}

impl Store{
    fn quantifier_load(&self,id:&str)->Res<Loaded>{
        strict_id(id)?;
        let key=root_key(id);let p=pool()?;
        let r=self.book.get(&key).ok_or("unknown quantifier inquiry")?;
        let spec:Spec=serde_json::from_value(r.value["spec"].clone())?;
        if *r!=root_record(&spec,&p)?{return Err("quantifier inquiry root provenance mismatch".into())}
        let obs_prefix=format!("{key}:obs:");let policy_prefix=format!("{key}:policy:");
        let mut entries=Vec::new();
        for (i,(k,r)) in self.book.iter().filter(|(k,_)|k.starts_with(&obs_prefix)).enumerate(){
            let e:Entry=serde_json::from_value(r.value.clone())?;
            if k!=&obs_key(id,i)||e!=construct_entry(id,&entries,&p,e.mode,e.request.clone())?||
                *r!=observation_record(id,i,&e)?{return Err("quantifier observation provenance/selection replay mismatch".into())}
            entries.push(e);
        }
        let mut policies:Vec<Policy>=Vec::new();
        for (i,(k,r)) in self.book.iter().filter(|(k,_)|k.starts_with(&policy_prefix)).enumerate(){
            let x:Policy=serde_json::from_value(r.value.clone())?;
            if k!=&policy_key(id,i)||x.version!=i||x.through_events>entries.len()||
                policies.last().is_some_and(|p|p.through_events>=x.through_events)||
                x!=build_policy(&entries[..x.through_events],i)?||*r!=policy_record(id,&x)?{
                return Err("quantifier activation policy replay mismatch".into())
            }
            policies.push(x);
        }
        let prefix=format!("{key}:");
        if self.book.keys().any(|k|k.starts_with(&prefix)&&!k.starts_with(&obs_prefix)&&!k.starts_with(&policy_prefix)){
            return Err("unexpected record in quantifier namespace".into())
        }
        verify_analysis(&entries)?;
        Ok(Loaded{spec,entries,policies})
    }
    pub fn quantifier_start(&mut self,id:&str,spec:Value)->Res<Value>{
        strict_id(id)?;let spec:Spec=serde_json::from_value(spec)?;
        let root=root_record(&spec,&pool()?)?;
        self.append(Book::from([(root_key(id),root)]))?;
        self.quantifier_status(id)
    }
    pub fn quantifier_status(&self,id:&str)->Res<Value>{
        let l=self.quantifier_load(id)?;let a=verify_analysis(&l.entries)?;
        let state=if a.support.contradictory_worlds>0{"contradictory_evidence"}
            else if a.survivors.is_empty(){"no_surviving_program"}
            else if l.current_policy().is_some(){"active"}
            else if !l.policies.is_empty(){"challenged"}
            else if a.eligible(){"eligible"}else{"inquiry"};
        let active=active_entries(&l.entries);
        let evidence=a.buckets.iter().filter_map(|(w,b)|(!b.unknown.is_empty()||b.contradictory()).then_some(json!({
            "world":w,"positive_measurements":b.positive,"negative_measurements":b.negative,
            "unknown_measurements":b.unknown,"truth":null,"same_world_conflict":b.contradictory()
        }))).collect::<Vec<_>>();
        Ok(json!({"schema":"idea-a9h-quantifier-status-v1","status":state,"id":id,"operator_symbol":l.spec.operator_symbol,
            "event_count":l.entries.len(),"active_measurement_count":active.len(),"history_sha256":sha(&l.entries)?,
            "active_evidence_sha256":a.active_evidence_sha256,"surviving_programs":a.survivors,
            "survivor_count":a.survivors.len(),"support":a.support,"eligible_for_activation":a.eligible(),
            "active_policy":l.current_policy(),"historical_policy_count":l.policies.len(),
            "latest_historical_policy":l.policies.last(),"unresolved_measurement_worlds":evidence,
            "independent_acquisition_replay":true,"human_semantics_acquired":false,
            "raw_english_mapping_acquired":false,"world_commitment":false}))
    }
    pub fn quantifier_next(&self,id:&str)->Res<Value>{
        let l=self.quantifier_load(id)?;let a=verify_analysis(&l.entries)?;
        let next=checked_selection(&l.entries,&pool()?)?;
        let state=if next.is_some(){"ask"}
            else if a.support.contradictory_worlds>0{"abstain_conflicting_measurements"}
            else if a.survivors.is_empty(){"abstain_no_surviving_program"}
            else if l.current_policy().is_some(){"active"}
            else if a.eligible(){"ready_for_activation"}else{"no_distinguishing_or_confirmation_experiment"};
        Ok(json!({"status":state,"selection":next,"surviving_programs":a.survivors,"support":a.support,
            "independent_selection_replay":true,"human_semantics_acquired":false,"world_commitment":false}))
    }
    fn quantifier_append_observation(&mut self,id:&str,mode:Mode,request:Value)->Res<Value>{
        let l=self.quantifier_load(id)?;
        let e=construct_entry(id,&l.entries,&pool()?,mode,request)?;
        let i=l.entries.len();
        self.append(Book::from([(e.key.clone(),observation_record(id,i,&e)?)]))?;
        self.quantifier_status(id)
    }
    pub fn quantifier_feedback(&mut self,id:&str,feedback:Value)->Res<Value>{
        self.quantifier_append_observation(id,Mode::Active,feedback)
    }
    pub fn quantifier_challenge(&mut self,id:&str,feedback:Value)->Res<Value>{
        // Contradictions and corrections are immutable evidence. Any appended
        // event makes the exact old activation snapshot stale, even if its
        // inferred family would happen to remain the same.
        self.quantifier_append_observation(id,Mode::Challenge,feedback)
    }
    pub fn quantifier_activate(&mut self,id:&str)->Res<Value>{
        let l=self.quantifier_load(id)?;
        if l.current_policy().is_some(){return self.quantifier_status(id)}
        let p=build_policy(&l.entries,l.policies.len())?;
        self.append(Book::from([(policy_key(id,p.version),policy_record(id,&p)?)]))?;
        self.quantifier_status(id)
    }
    pub fn quantifier_simulate(&mut self,id:&str,spec:Value,profile:&str)->Res<Value>{
        let profile:SimulatorProfile=serde_json::from_value(json!(profile))?;
        self.quantifier_start(id,spec)?;
        if !self.quantifier_load(id)?.entries.is_empty(){return Err("simulator requires a fresh measurement inquiry".into())}
        loop{
            let l=self.quantifier_load(id)?;
            let Some(s)=checked_selection(&l.entries,&pool()?)? else{break};
            let t=simulator(profile,&s.experiment.world);
            let source=Source::ControlledSimulator{measurement_id:format!("sim-{:08}",l.entries.len()),
                complete_world_attested:true,profile};
            self.quantifier_feedback(id,json!({"experiment_id":s.experiment.id,"truth":t,"source":source}))?;
        }
        let status=self.quantifier_activate(id)?;
        Ok(json!({"status":status,"controlled_simulator_profile":profile,
            "label_origin":"independent authored operational simulator, not human language semantics",
            "new_independent_evaluation":false,"human_semantics_acquired":false,"world_commitment":false}))
    }
}

fn apply_status(l:&Loaded,a:&Analysis,w:&World)->&'static str{
    if !w.complete_membership{"abstain_incomplete_membership"}
    else if a.support.contradictory_worlds>0{"abstain_conflicting_measurements"}
    else if a.survivors.is_empty(){"abstain_no_surviving_program"}
    else if a.buckets.get(w).is_some_and(|b|!b.unknown.is_empty()){"abstain_unknown_measurement"}
    else if l.policies.is_empty(){"unactivated"}
    else if l.current_policy().is_none(){"challenged"}
    else{"conditional_operational_prediction"}
}
fn receipt(l:&Loaded,a:&Analysis,w:&World,request:&Value,id:&str,calculation:Option<Calculation>)->Res<Value>{
    let status=apply_status(l,a,w);
    if (status=="conditional_operational_prediction")!=calculation.is_some(){return Err("apply receipt state/calculation mismatch".into())}
    let policy=l.current_policy();
    Ok(json!({"schema":"idea-a9h-quantifier-apply-v1","status":status,"id":id,"operator_symbol":l.spec.operator_symbol,
        "answer":calculation.as_ref().map(|x|x.answer),"calculation":calculation,
        "request_sha256":sha(request)?,"canonical_world":w,"canonical_world_sha256":sha(w)?,
        "history_sha256":sha(&l.entries)?,"active_evidence_sha256":a.active_evidence_sha256,
        "policy_version":policy.map(|p|p.version),"program":policy.map(|p|&p.program),
        "program_sha256":policy.map(|p|&p.program_sha256),
        "independent_acquisition_replay":true,"independent_operational_calculation_checked":status=="conditional_operational_prediction",
        "complete_membership_required":true,"human_semantics_acquired":false,"raw_english_mapping_acquired":false,
        "world_commitment":false,"asserted_world_fact":false}))
}
impl Store{
    pub fn quantifier_apply(&self,id:&str,world:Value)->Res<Value>{
        let w=World::decode(&world)?;let l=self.quantifier_load(id)?;let a=verify_analysis(&l.entries)?;
        let calc=if apply_status(&l,&a,&w)=="conditional_operational_prediction"{
            let f=l.current_policy().ok_or("missing active policy")?.family;
            let c=check_calculation(f,&w);
            if c.answer!=f.predict(&w){return Err("independent operational execution mismatch".into())}
            Some(c)
        }else{None};
        receipt(&l,&a,&w,&world,id,calc)
    }
    /// Read-only current-version receipt verification: independently rebuild
    /// the program/activation history and direct finite-set calculation.
    /// An intact obsolete receipt is not accepted as a current prediction.
    pub fn quantifier_verify(&self,id:&str,request:Value,prior:Value)->Res<Value>{
        let w=World::decode(&request)?;let l=self.quantifier_load(id)?;let a=verify_analysis(&l.entries)?;
        let calc=if apply_status(&l,&a,&w)=="conditional_operational_prediction"{
            Some(check_calculation(l.current_policy().ok_or("missing active policy")?.family,&w))
        }else{None};
        let expected=receipt(&l,&a,&w,&request,id,calc)?;
        if prior!=expected{return Err("quantifier receipt, request, or current activation version mismatch".into())}
        Ok(json!({"status":"verified_exact_current_operational_receipt","verified":true,
            "prediction_checked":expected["status"]=="conditional_operational_prediction",
            "answer":expected["answer"],"history_sha256":expected["history_sha256"],
            "policy_version":expected["policy_version"],"receipt_sha256":sha(&prior)?,
            "human_semantics_acquired":false,"world_commitment":false}))
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use std::{fs,path::PathBuf};
    fn spec(symbol:&str)->Value{json!({"schema":SPEC_SCHEMA,"operator_symbol":symbol,
        "closed_hypothesis_domain_attested":true,"operational_domain":DOMAIN})}
    fn caller(id:&str)->Value{json!({"kind":"caller_attested","measurement_id":id,"complete_world_attested":true})}
    fn world()->Value{json!({"universe":["local-d","local-b","local-a","local-c"],
        "restrictor":["local-b","local-a"],"scope":["local-c","local-a","local-b"],"complete_membership":true})}
    fn other_world()->Value{json!({"universe":["local-d","local-b","local-a","local-c"],
        "restrictor":["local-b","local-a"],"scope":["local-a"],"complete_membership":true})}
    fn active_request(chosen:&Selection,truth:Option<bool>,source:Value)->Value{
        json!({"experiment_id":chosen.experiment.id,"truth":truth,"source":source})
    }
    fn request_challenge(w:Value,truth:Option<bool>,measurement:&str,supersedes:Option<String>)->Value{
        json!({"world":w,"truth":truth,"source":caller(measurement),"supersedes":supersedes})
    }
    fn learn(profile:SimulatorProfile)->Vec<Entry>{
        let p=pool().unwrap();let mut entries=Vec::new();
        while let Some(s)=checked_selection(&entries,&p).unwrap(){
            let truth=simulator(profile,&s.experiment.world);
            let source=json!({"kind":"controlled_simulator","measurement_id":format!("sim-{:08}",entries.len()),
                "complete_world_attested":true,"profile":profile});
            let prior=verify_analysis(&entries).unwrap();
            let e=construct_entry("lab",&entries,&p,Mode::Active,active_request(&s,Some(truth),source)).unwrap();
            entries.push(e);
            let next=verify_analysis(&entries).unwrap();
            if s.kind==SelectionKind::Distinguish{
                assert!(prior.survivors.len()-next.survivors.len()>=s.guaranteed_elimination);
            }
            assert!(entries.len()<=p.len());
        }entries
    }
    #[test]fn all_six_profiles_active_acquisition_and_operational_crosscheck(){
        let p=pool().unwrap();assert_eq!(p.len(),84);assert!(p.iter().any(|e|e.world.restrictor.is_empty()));
        let first=checked_selection(&[],&p).unwrap().unwrap();
        assert_eq!(first.guaranteed_elimination,3);assert_eq!(first.kind,SelectionKind::Distinguish);
        for (profile,expected) in [
            (SimulatorProfile::AllPass,Family::ForallRestrictorImpliesScope),
            (SimulatorProfile::AnyPass,Family::ExistsRestrictorAndScope),
            (SimulatorProfile::NoOverlap,Family::NoIntersection),
            (SimulatorProfile::HasFailedMember,Family::ExistsRestrictorAndNotScope),
            (SimulatorProfile::AllNonempty,Family::NonemptyForall),
            (SimulatorProfile::ExactlyOnePass,Family::ExactlyOneIntersection),
        ]{
            let entries=learn(profile);let analysis=verify_analysis(&entries).unwrap();
            assert!(analysis.eligible());assert_eq!(analysis.survivors,vec![expected]);
            assert!(analysis.support.confirmed_empty_restrictor_worlds>0);
            assert!(analysis.support.confirmed_true_worlds>0&&analysis.support.confirmed_false_worlds>0);
            let policy=build_policy(&entries,0).unwrap();
            assert_eq!(policy.family,expected);assert!(policy.independent_acquisition_replay);
            // Exhaustive regression over the declared *training pool*; not
            // an independent evaluation set. Also one larger authored world.
            for e in &p{
                let t=simulator(profile,&e.world);
                assert_eq!(policy.family.predict(&e.world),t);
                assert_eq!(check_calculation(policy.family,&e.world).answer,t);
            }
            let w=World::decode(&world()).unwrap();
            assert_eq!(policy.family.predict(&w),simulator(profile,&w));
            println!("{profile:?}: {} active/confirmation measurements; {} declared pool regressions",entries.len(),p.len());
        }
    }
    #[test]fn unknown_same_world_conflict_and_explicit_correction(){
        let p=pool().unwrap();let s=checked_selection(&[],&p).unwrap().unwrap();
        let mut es=vec![construct_entry("lab",&[],&p,Mode::Active,active_request(&s,None,caller("unknown-1"))).unwrap()];
        let initial=verify_analysis(&es).unwrap();assert_eq!(initial.survivors.len(),FAMILIES.len());
        assert_eq!(initial.support.unknown_worlds,1);assert_eq!(initial.support.confirmed_worlds,0);
        assert_ne!(checked_selection(&es,&p).unwrap().unwrap().experiment.id,s.experiment.id);
        let w=json!(s.experiment.world);
        let e=construct_entry("lab",&es,&p,Mode::Challenge,request_challenge(w.clone(),Some(true),"later-1",None)).unwrap();es.push(e);
        // A known label does not silently erase the unresolved unknown one.
        assert_eq!(verify_analysis(&es).unwrap().support.confirmed_worlds,0);
        let key=es[0].key.clone();
        let e=construct_entry("lab",&es,&p,Mode::Challenge,request_challenge(w.clone(),Some(true),"correction-1",Some(key))).unwrap();es.push(e);
        assert_eq!(verify_analysis(&es).unwrap().support.confirmed_worlds,1);
        let e=construct_entry("lab",&es,&p,Mode::Challenge,request_challenge(w.clone(),Some(false),"opposing-1",None)).unwrap();es.push(e);
        let a=verify_analysis(&es).unwrap();assert_eq!(a.support.contradictory_worlds,1);
        assert!(checked_selection(&es,&p).unwrap().is_none());assert!(!a.eligible());
        let conflict=es.last().unwrap().key.clone();
        let e=construct_entry("lab",&es,&p,Mode::Challenge,request_challenge(w,Some(true),"correction-2",Some(conflict))).unwrap();es.push(e);
        let a=verify_analysis(&es).unwrap();assert_eq!(a.support.contradictory_worlds,0);
        assert_eq!(a.support.confirmed_worlds,1);assert_eq!(es.len(),5);
        assert_eq!(es[0].truth,None);assert_eq!(es[3].truth,Some(false));
    }
    #[test]fn provenance_and_invalid_inputs_withheld(){
        let p=pool().unwrap();let s=checked_selection(&[],&p).unwrap().unwrap();
        let mut bad=active_request(&s,Some(true),caller("measurement-1"));
        bad["experiment_id"]=json!("wrong-experiment");
        assert!(construct_entry("lab",&[],&p,Mode::Active,bad).is_err());
        let mut bad=active_request(&s,Some(true),caller("measurement-1"));bad.as_object_mut().unwrap().remove("truth");
        assert!(construct_entry("lab",&[],&p,Mode::Active,bad).is_err());
        let profile=SimulatorProfile::AllPass;let wrong=!simulator(profile,&s.experiment.world);
        let bad=active_request(&s,Some(wrong),json!({"kind":"controlled_simulator","measurement_id":"bad-simulator",
            "complete_world_attested":true,"profile":profile}));
        assert!(construct_entry("lab",&[],&p,Mode::Active,bad).is_err());
        let es=vec![construct_entry("lab",&[],&p,Mode::Active,active_request(&s,Some(true),caller("measurement-1"))).unwrap()];
        let w=json!(s.experiment.world);
        assert!(construct_entry("lab",&es,&p,Mode::Challenge,request_challenge(w.clone(),Some(true),"measurement-1",None)).is_err());
        assert!(construct_entry("lab",&es,&p,Mode::Challenge,request_challenge(other_world(),Some(true),"measurement-2",Some(es[0].key.clone()))).is_err());
        assert!(construct_entry("lab",&es,&p,Mode::Challenge,request_challenge(w,Some(true),"measurement-2",Some("quantifier-program:other:obs:00000000".into()))).is_err());
        let mut bad=world();bad["restrictor"]=json!(["local-a","local-a"]);assert!(World::decode(&bad).is_err());
        let mut bad=world();bad["scope"]=json!(["not-in-universe"]);assert!(World::decode(&bad).is_err());
        let mut bad=world();bad["universe"]=json!([]);assert!(World::decode(&bad).is_err());
        let mut bad=spec("opaque-op");bad["closed_hypothesis_domain_attested"]=json!(false);
        assert!(serde_json::from_value::<Spec>(bad).unwrap().validate().is_err());
    }
    #[test]fn different_worlds_can_exhaust_declared_hypothesis_domain(){
        let p=pool().unwrap();let mut es=Vec::new();
        for (id,truth) in [("local-a",true),("local-b",false)]{
            let w=json!({"universe":[id],"restrictor":[],"scope":[],"complete_membership":true});
            let e=construct_entry("lab",&es,&p,Mode::Challenge,request_challenge(w,Some(truth),id,None)).unwrap();es.push(e);
        }
        let a=verify_analysis(&es).unwrap();assert_eq!(a.support.contradictory_worlds,0);
        assert!(a.survivors.is_empty());assert!(checked_selection(&es,&p).unwrap().is_none());
        assert!(build_policy(&es,0).is_err());
    }
    struct Temp(PathBuf);
    impl Drop for Temp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    #[test]fn persisted_acquisition_read_only_receipt_cold_restore_and_policy_versions(){
        let mut bytes=[0u8;12];getrandom::fill(&mut bytes).unwrap();
        let path=std::env::temp_dir().join(format!("idea-quantifier-{:x?}",bytes).replace(['[',']',' ',','],""));
        fs::create_dir(&path).unwrap();let tmp=Temp(path);let db=tmp.0.join("idea.grafeo");
        let mut s=Store::open(&db).unwrap();
        let acquired=s.quantifier_simulate("lab",spec("opaque-omega"),"all_pass").unwrap();
        assert_eq!(acquired["status"]["status"],"active");assert_eq!(acquired["status"]["active_policy"]["family"],"forall_restrictor_implies_scope");
        let old=s.quantifier_apply("lab",world()).unwrap();assert_eq!(old["answer"],true);assert_eq!(old["policy_version"],0);
        assert_eq!(s.quantifier_apply("lab",other_world()).unwrap()["answer"],false);
        assert_eq!(s.quantifier_verify("lab",world(),old.clone()).unwrap()["prediction_checked"],true);
        let mut forged=old.clone();forged["answer"]=json!(false);
        assert!(s.quantifier_verify("lab",world(),forged).is_err());
        assert!(s.quantifier_verify("lab",other_world(),old.clone()).is_err());
        let mut incomplete=world();incomplete["complete_membership"]=json!(false);
        let withheld=s.quantifier_apply("lab",incomplete.clone()).unwrap();
        assert_eq!(withheld["status"],"abstain_incomplete_membership");assert_eq!(withheld["answer"],Value::Null);
        assert_eq!(s.quantifier_verify("lab",incomplete,withheld).unwrap()["prediction_checked"],false);
        let before=s.quantifier_status("lab").unwrap();s.close().unwrap();
        let mut s=Store::open(&db).unwrap();assert_eq!(s.quantifier_status("lab").unwrap(),before);
        assert_eq!(s.quantifier_apply("lab",world()).unwrap(),old);
        let n=s.quantifier_load("lab").unwrap().entries.len();
        let unknown_key=obs_key("lab",n);
        s.quantifier_challenge("lab",request_challenge(world(),None,"unknown-2",None)).unwrap();
        assert_eq!(s.quantifier_apply("lab",world()).unwrap()["status"],"abstain_unknown_measurement");
        assert_eq!(s.quantifier_apply("lab",other_world()).unwrap()["status"],"challenged");
        assert!(s.quantifier_verify("lab",world(),old).is_err());
        s.quantifier_challenge("lab",request_challenge(world(),Some(true),"correct-2",Some(unknown_key.clone()))).unwrap();
        assert_eq!(s.quantifier_status("lab").unwrap()["status"],"challenged");
        assert_eq!(s.quantifier_activate("lab").unwrap()["active_policy"]["version"],1);
        let second=s.quantifier_apply("lab",world()).unwrap();assert_eq!(second["answer"],true);
        let opposing=obs_key("lab",n+2);
        let conflict=s.quantifier_challenge("lab",request_challenge(world(),Some(false),"opposing-2",None)).unwrap();
        assert_eq!(conflict["status"],"contradictory_evidence");
        assert_eq!(s.quantifier_apply("lab",other_world()).unwrap()["status"],"abstain_conflicting_measurements");
        assert!(s.quantifier_activate("lab").is_err());
        s.quantifier_challenge("lab",request_challenge(world(),Some(true),"correct-3",Some(opposing.clone()))).unwrap();
        assert_eq!(s.quantifier_activate("lab").unwrap()["active_policy"]["version"],2);
        let third=s.quantifier_apply("lab",world()).unwrap();
        assert_eq!(third["answer"],true);assert!(s.quantifier_verify("lab",world(),second).is_err());
        assert_eq!(s.quantifier_verify("lab",world(),third.clone()).unwrap()["verified"],true);
        assert_eq!(s.explain(&unknown_key).unwrap()["record"]["value"]["truth"],Value::Null);
        assert_eq!(s.explain(&opposing).unwrap()["record"]["value"]["truth"],false);
        let final_status=s.quantifier_status("lab").unwrap();s.close().unwrap();
        let s=Store::open(&db).unwrap();assert_eq!(s.quantifier_status("lab").unwrap(),final_status);
        assert_eq!(s.quantifier_apply("lab",world()).unwrap(),third);
        assert_eq!(s.quantifier_load("lab").unwrap().policies.len(),3);
        s.close().unwrap();
    }
}
