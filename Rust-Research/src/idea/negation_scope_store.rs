//! Persistent operational scope acquisition around the actual A7e version
//! space. Typed family and boundary are supplied; raw English is not treated
//! as a confirmed logical scope or observation. Every label is immutable.
use super::{Book,Res,Store,rec,sha,valid_id};
use super::negation_model::{self as m,Boundary,Frame,Ledger,Observation,Rule,VersionSpace,World};
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use std::collections::BTreeMap;

fn root_key(id:&str)->String{format!("negation-scope:{id}")}
fn obs_key(id:&str,n:usize)->String{format!("negation-scope:{id}:obs:{n:08}")}
fn policy_key(id:&str)->String{format!("negation-scope:{id}:policy")}
fn pool()->Vec<m::Experiment>{m::pool(&m::FAMILIES)}
fn root()->Res<super::Record>{let p=pool();Ok(rec("IdeaNegationScopeInquiry",json!({
    "schema":"a7e-operational-scope-v1","pool_digest":sha(&p)?,"experiment_count":p.len(),
    "initial_candidate_programs":VersionSpace::replay(&Ledger::default()).survivor_count(),
    "supplied_primitives":["Report","Plan","Every","Some","Matrix","Embedded","Unknown"],
    "source":"closed controlled operational simulator or explicitly caller-attested feedback",
    "raw_english_scope_acquired":false,"world_commitment":false
}),&[]))}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Entry{observation:Observation,source:String,mode:String,guaranteed_elimination:Option<usize>}
fn record(id:&str,i:usize,e:&Entry)->Res<super::Record>{
    let root=root_key(id);let previous=if i>0{Some(obs_key(id,i-1))}else{None};
    let mut links=vec![("IN_SCOPE_INQUIRY",root.as_str())];
    if let Some(p)=previous.as_ref(){links.push(("PREVIOUS",p.as_str()));}
    Ok(rec("IdeaNegationScopeObservation",serde_json::to_value(e)?,&links))
}
fn verify_entry(id:&str,i:usize,e:&Entry,l:&Ledger,p:&[m::Experiment])->Res<()>{
    if e.observation.id!=obs_key(id,i){return Err("observation sequence identity mismatch".into())}
    let actual=p.iter().find(|x|x.id==e.observation.experiment.id).ok_or("experiment outside declared pool")?;
    if actual!=&e.observation.experiment{return Err("experiment evidence changed".into())}
    match e.source.as_str(){
        "controlled_operational_simulator"=>{
            if m::oracle::observe(actual.frame,&actual.world)!=Some(e.observation.truth){return Err("simulated measurement mismatch".into())}
        },
        "caller_attested"=>{},
        _=>return Err("unknown evidence source".into())
    }
    match e.mode.as_str(){
        "active"=>{
            let space=VersionSpace::replay(l);
            let (selected,guarantee)=space.next(l,p).ok_or("scope inquiry cannot choose another active experiment")?;
            if selected!=actual||e.guaranteed_elimination!=Some(guarantee){return Err("active observation does not match chosen distinguishing experiment".into())}
        },
        "challenge"=>{if e.guaranteed_elimination.is_some(){return Err("challenge is not an active choice".into())}},
        _=>return Err("invalid measurement mode".into())
    }
    Ok(())
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Policy{rule:Rule,activated_observations:usize,observation_digest:String,raw_english_scope_acquired:bool}
fn policy_record(id:&str,p:&Policy)->Res<super::Record>{
    let root=root_key(id);Ok(rec("IdeaNegationScopePolicy",serde_json::to_value(p)?,&[("LEARNED_FROM",&root)]))
}
impl Store{
    fn negation_ledger(&self,id:&str)->Res<(Ledger,Option<Policy>)>{
        valid_id(id)?;
        if self.book.get(&root_key(id))!=Some(&root()?){return Err("unknown or invalid scope inquiry".into())}
        let p=pool();let prefix=format!("{}:obs:",root_key(id));let mut l=Ledger::default();
        for (i,(k,r)) in self.book.iter().filter(|(k,_)|k.starts_with(&prefix)).enumerate(){
            let e:Entry=serde_json::from_value(r.value.clone())?;
            if *k!=obs_key(id,i)||*r!=record(id,i,&e)?{return Err("scope observation graph correspondence mismatch".into())}
            verify_entry(id,i,&e,&l,&p)?;
            l.append(e.observation.clone())?;
        }
        let policy=if let Some(r)=self.book.get(&policy_key(id)){
            let p:Policy=serde_json::from_value(r.value.clone())?;
            if *r!=policy_record(id,&p)?||p.raw_english_scope_acquired||p.activated_observations>l.observations.len(){return Err("scope policy receipt invalid".into())}
            let prior=Ledger{observations:l.observations[..p.activated_observations].to_vec()};
            if sha(&prior.observations)?!=p.observation_digest||VersionSpace::replay(&prior).factor()!=Some(p.rule){return Err("activation proof replay failed".into())}
            Some(p)
        }else{None};
        Ok((l,policy))
    }
    pub fn negation_scope_start(&mut self,id:&str)->Res<Value>{
        valid_id(id)?;self.append(Book::from([(root_key(id),root()?)]))?;self.negation_scope_status(id)
    }
    pub fn negation_scope_status(&self,id:&str)->Res<Value>{
        let (l,policy)=self.negation_ledger(id)?;let v=VersionSpace::replay(&l);let factor=v.factor();
        let state=if policy.as_ref().is_some_and(|p|factor==Some(p.rule)){"active"}else if policy.is_some(){"challenged"}else if factor.is_some(){"eligible"}else{"inquiry"};
        Ok(json!({"status":state,"observations":l.observations.len(),"observation_digest":sha(&l.observations)?,"surviving_programs":v.survivor_count(),"learned_factor":factor,"policy":policy,"raw_english_scope_acquired":false,"world_commitment":false,"note":"Finite supplied typed boundaries and operator primitives; labels are controlled simulated or caller-attested observations."}))
    }
    pub fn negation_scope_next(&self,id:&str)->Res<Value>{
        let (l,_)=self.negation_ledger(id)?;let p=pool();let v=VersionSpace::replay(&l);
        Ok(match v.next(&l,&p){Some((e,g))=>json!({"status":"ask","experiment":e,"guaranteed_elimination":g,"surviving_programs":v.survivor_count(),"world_commitment":false}),None=>json!({"status":"no_distinguishing_experiment","surviving_programs":v.survivor_count(),"world_commitment":false})})
    }
    fn negation_record(&mut self,id:&str,experiment:&str,truth:bool,source:&str,mode:&str)->Res<Value>{
        let (l,_)=self.negation_ledger(id)?;let p=pool();let e=p.iter().find(|e|e.id==experiment).ok_or("unknown experiment ID")?;
        let i=l.observations.len();
        if i>=4096{return Err("scope observation budget".into())}
        let space=VersionSpace::replay(&l);let guarantee=if mode=="active"{space.next(&l,&p).map(|(_,g)|g)}else{None};
        let entry=Entry{observation:Observation{id:obs_key(id,i),experiment:e.clone(),truth},source:source.into(),mode:mode.into(),guaranteed_elimination:guarantee};
        verify_entry(id,i,&entry,&l,&p)?;
        self.append(Book::from([(obs_key(id,i),record(id,i,&entry)?)]))?;
        self.negation_scope_status(id)
    }
    pub fn negation_scope_feedback(&mut self,id:&str,experiment:&str,truth:bool)->Res<Value>{self.negation_record(id,experiment,truth,"caller_attested","active")}
    pub fn negation_scope_challenge(&mut self,id:&str,experiment:&str,truth:bool)->Res<Value>{self.negation_record(id,experiment,truth,"caller_attested","challenge")}
    pub fn negation_scope_activate(&mut self,id:&str)->Res<Value>{
        let (l,policy)=self.negation_ledger(id)?;let rule=VersionSpace::replay(&l).factor().ok_or("scope factor not uniquely acquired")?;
        if let Some(p)=policy{if p.rule!=rule{return Err("historical activated scope challenged; use a new version inquiry".into())}return self.negation_scope_status(id)}
        let p=Policy{rule,activated_observations:l.observations.len(),observation_digest:sha(&l.observations)?,raw_english_scope_acquired:false};
        self.append(Book::from([(policy_key(id),policy_record(id,&p)?)]))?;self.negation_scope_status(id)
    }
    /// Controlled simulator only, with the actual A7e oracle independent of
    /// the learner's formula evaluator. Does not manufacture world truth.
    pub fn negation_scope_simulate(&mut self,id:&str)->Res<Value>{
        self.negation_scope_start(id)?;
        loop{
            let next=self.negation_scope_next(id)?;if next["status"]!="ask"{break}
            let e:m::Experiment=serde_json::from_value(next["experiment"].clone())?;
            let truth=m::oracle::observe(e.frame,&e.world).ok_or("missing simulator observation")?;
            self.negation_record(id,&e.id,truth,"controlled_operational_simulator","active")?;
        }
        let status=self.negation_scope_activate(id)?;
        let (l,p)=self.negation_ledger(id)?;let p=p.ok_or("policy not activated")?;
        let (ok,total)=m::heldout(p.rule);
        Ok(json!({"status":status,"previously_exposed_synthetic_regression": {"correct":ok,"total":total},"attachment_only_survivors":m::attachment_only_survivors(&l).len(),"world_commitment":false,"independent_new_evaluation":false}))
    }
    pub fn negation_scope_apply(&self,id:&str,frame:Value,world:Value)->Res<Value>{
        let f:Frame=serde_json::from_value(frame)?;let w:World=serde_json::from_value(world)?;
        if w.population.len()>64{return Err("finite population budget".into())}
        let (l,policy)=self.negation_ledger(id)?;let v=VersionSpace::replay(&l);
        if f.boundary==Boundary::Unknown{return Ok(json!({"status":"abstain_unknown_boundary","answer":null,"world_commitment":false}))}
        let Some(p)=policy else{return Ok(json!({"status":"unactivated","answer":null,"world_commitment":false}))};
        if v.factor()!=Some(p.rule){return Ok(json!({"status":"challenged","answer":null,"world_commitment":false}))}
        let placement=match f.boundary{Boundary::Matrix=>p.rule.matrix,Boundary::Embedded=>p.rule.embedded,Boundary::Unknown=>unreachable!()};
        let predicted=p.rule.execute(f,&w);
        Ok(json!({"status":"conditional_typed_prediction","answer":predicted,"formula":m::compile(f,placement),"policy":p,"observation_digest":sha(&l.observations)?,"source":"supplied typed scope and finite supplied world","world_commitment":false,"raw_english_scope_acquired":false}))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use std::{fs,path::PathBuf};
    struct Temp(PathBuf);
    impl Drop for Temp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    #[test]fn actual_persisted_negation_acquisition_observation_replay_and_challenge(){
        let mut bytes=[0u8;12];getrandom::fill(&mut bytes).unwrap();let path=std::env::temp_dir().join(format!("idea-negation-{:x?}",bytes).replace(['[',']',' ',','],""));
        fs::create_dir(&path).unwrap();let tmp=Temp(path);let db=tmp.0.join("idea.grafeo");
        let mut s=Store::open(&db).unwrap();
        let result=s.negation_scope_simulate("lab").unwrap();
        assert_eq!(result["status"]["status"],"active");assert_eq!(result["status"]["observations"],14);
        assert_eq!(result["previously_exposed_synthetic_regression"]["correct"],6144);
        let (ledger,_)=s.negation_ledger("lab").unwrap();let first=ledger.observations[0].clone();
        let frame=serde_json::to_value(first.experiment.frame).unwrap();let world=serde_json::to_value(first.experiment.world.clone()).unwrap();
        let a=s.negation_scope_apply("lab",frame.clone(),world.clone()).unwrap();
        assert_eq!(a["answer"],first.truth);assert_eq!(a["world_commitment"],false);
        let status=s.negation_scope_status("lab").unwrap();s.close().unwrap();
        let mut s=Store::open(&db).unwrap();assert_eq!(s.negation_scope_status("lab").unwrap(),status);
        let bad=s.negation_scope_challenge("lab",&first.experiment.id,!first.truth).unwrap();assert_eq!(bad["status"],"challenged");
        let blocked=s.negation_scope_apply("lab",frame,world).unwrap();assert_eq!(blocked["answer"],Value::Null);
        let old=s.explain(&obs_key("lab",0)).unwrap();assert_eq!(old["record"]["value"]["observation"]["truth"],first.truth);s.close().unwrap();
        let s=Store::open(&db).unwrap();assert_eq!(s.negation_scope_status("lab").unwrap()["status"],"challenged");s.close().unwrap();
    }
}
