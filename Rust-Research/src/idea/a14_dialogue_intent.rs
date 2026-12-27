//! A14 authored source-neutral symbolic date-constraint dialogue.
//! No external action, calendar state, world truth, hidden gold or data intake.
//! A small construction grammar is explicitly scaffolded; comparator meanings
//! are acquired from fixed authored contrasts over a finite typed program space.
use super::{Store,Res,sha,chart,discourse::{Discourse,Span,SourceKind,TimeId,EntityId},
    a12_finite_core,a12_finite_verify};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Sha256,Digest};
use std::collections::BTreeSet;

const MAX_REQUEST_BYTES:usize=32_768;
const MAX_TURNS:usize=16;
const MAX_TEXT:usize=1024;
const MAX_TOKENS:usize=16;
const MAX_STATES:usize=16;
const MAX_PLANS:usize=8;
const MAX_CONSTRAINTS:usize=8;
const MAX_HISTORY:usize=16;
const MAX_PROOF_CELLS:usize=128;
const MAX_RECEIPT_BYTES:usize=2*1024*1024;
type R<T>=Result<T,String>;
fn need(x:bool,e:&str)->R<()>{if x{Ok(())}else{Err(e.into())}}
fn digest(x:&impl Serialize)->R<String>{sha(x).map_err(|e|e.to_string())}
fn text_digest(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Turn{actor:Actor,text:String}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
enum Actor{User,Assistant}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Request{schema:String,prefix:Vec<Turn>,target:String}

#[derive(Clone,Debug,PartialEq,Eq,Serialize)]
struct Anchor{turn:usize,actor:Actor,start_byte:usize,end_byte:usize,text:String}
impl Anchor{
 fn span(&self)->Span{Span{source:format!("a14-turn-{}",self.turn),start:self.start_byte,end:self.end_byte}}
}
fn exact_anchor(turn:usize,src:&Turn,a:usize,b:usize)->R<Anchor>{
 let t=src.text.get(a..b).ok_or("invalid UTF8 anchor")?;
 need(a<b,"empty anchor")?;
 Ok(Anchor{turn,actor:src.actor,start_byte:a,end_byte:b,text:t.into()})
}
fn tokens(turn:usize,src:&Turn)->R<Vec<Anchor>>{
 let t=chart::token_spans(&src.text);
 let a=t.as_array().ok_or("chart tokens")?;
 need(a.len()<=MAX_TOKENS,"token budget")?;
 let mut prior=0;let mut out=Vec::new();
 for (i,x) in a.iter().enumerate(){
    let lo:usize=x["start_byte"].as_u64().ok_or("token start")?.try_into().map_err(|_|"token start overflow")?;
    let hi:usize=x["end_byte"].as_u64().ok_or("token end")?.try_into().map_err(|_|"token end overflow")?;
    need(x["index"].as_u64()==Some(i as u64)&&lo>=prior&&
         src.text.get(prior..lo).is_some_and(|s|s.chars().all(char::is_whitespace)),"token census/order")?;
    let e=exact_anchor(turn,src,lo,hi)?;
    need(x["surface"].as_str()==Some(&e.text),"token bytes mismatch")?;
    prior=hi;out.push(e);
 }
 need(src.text.get(prior..).is_some_and(|s|s.chars().all(char::is_whitespace)),"uncovered turn bytes")?;
 Ok(out)
}

#[derive(Clone,Copy,Debug,Eq,PartialEq,Ord,PartialOrd,Serialize)]
struct Date{year:u16,month:u8,day:u8}
impl Date{
 fn parse(s:&str)->Option<Self>{
    let b=s.as_bytes();if b.len()!=10||b[4]!=b'-'||b[7]!=b'-'||
        b.iter().enumerate().any(|(i,c)|i!=4&&i!=7&&!c.is_ascii_digit()){return None}
    let d=Self{year:s[..4].parse().ok()?,month:s[5..7].parse().ok()?,day:s[8..].parse().ok()?};
    (d.year>=1&&d.year<=9999&&d.month>=1&&d.month<=12&&d.day>=1&&d.day<=d.days_in_month()).then_some(d)
 }
 fn leap(self)->bool{self.year%4==0&&(self.year%100!=0||self.year%400==0)}
 fn days_in_month(self)->u8{match self.month{1|3|5|7|8|10|12=>31,4|6|9|11=>30,2 if self.leap()=>29,2=>28,_=>0}}
 fn id(self)->String{format!("{:04}-{:02}-{:02}",self.year,self.month,self.day)}
 /// Gregorian proleptic ordinal, not an instant, clock reading or timezone.
 fn ordinal(self)->i64{
    let y=i64::from(self.year)-1;
    let base=y*365+y/4-y/100+y/400;
    let mut days=0;
    for m in 1..self.month{days+=i64::from(Self{month:m,..self}.days_in_month())}
    base+days+i64::from(self.day)
 }
}
#[derive(Clone,Copy,Debug,Eq,PartialEq,Serialize)]
#[serde(rename_all="snake_case")]
enum Program{Lt,Eq,Gt,Le,Ge,Ne}
const PROGRAMS:[Program;6]=[Program::Lt,Program::Eq,Program::Gt,Program::Le,Program::Ge,Program::Ne];
impl Program{
 fn run(self,x:i64,a:i64)->bool{match self{Self::Lt=>x<a,Self::Eq=>x==a,Self::Gt=>x>a,Self::Le=>x<=a,Self::Ge=>x>=a,Self::Ne=>x!=a}}
 fn formula(self,x:&str,a:&str)->Value{
    let atom=|p:&str|json!({"op":"atom","relation":p,"args":[{"kind":"const","sort":"date","id":x},{"kind":"const","sort":"date","id":a}]});
    match self{Self::Lt=>atom("lt"),Self::Eq=>atom("eq"),Self::Gt=>atom("gt"),
        Self::Le=>json!({"op":"or","items":[atom("lt"),atom("eq")]}),
        Self::Ge=>json!({"op":"or","items":[atom("gt"),atom("eq")]}),
        Self::Ne=>json!({"op":"not","body":atom("eq")})}
 }
}
// Explicitly authored teaching contrasts, not corpus targets. The label vector
// is the intended acceptance of candidate dates 02,03,04 against anchor 03.
// No target utterance or assistant answers enter this inventory.
const LESSONS:[(&str,[bool;3]);4]=[
 ("before",[true,false,false]),("on",[false,true,false]),
 ("after",[false,false,true]),("by",[true,true,false])
];
#[derive(Clone,Debug,Serialize)]
struct Acquired{surface:String,observations:Value,alternatives:Vec<Alternative>,survivors:Vec<Program>}
#[derive(Clone,Debug,Serialize)]
struct Alternative{program:Program,predictions:[bool;3],consistent:bool}
fn learn()->Vec<Acquired>{
 let a=Date::parse("2024-03-03").unwrap().ordinal();
 let ds=["2024-03-02","2024-03-03","2024-03-04"];
 let xs=ds.map(|d|Date::parse(d).unwrap().ordinal());
 LESSONS.iter().map(|(surface,labels)|{
    let alternatives=PROGRAMS.iter().map(|p|{
        let predictions=xs.map(|x|p.run(x,a));
        Alternative{program:*p,predictions,consistent:predictions==*labels}
    }).collect::<Vec<_>>();
    let survivors=alternatives.iter().filter(|x|x.consistent).map(|x|x.program).collect();
    Acquired{surface:(*surface).into(),observations:json!({"anchor":"2024-03-03","candidate_dates":ds,
        "teacher_accepts":labels,"source":"fixed_authored_date_relation_contrasts","external_or_human_oracle":false}),alternatives,survivors}
 }).collect()
}
#[derive(Clone,Copy,Debug,Eq,PartialEq,Serialize)]
#[serde(rename_all="snake_case")]
enum Act{Plan,Also,Instead,Check}
#[derive(Clone,Debug)]
enum DateArg{Literal(Date,Anchor),Open(Anchor)}
#[derive(Clone,Debug)]
struct Parsed{act:Act,cue:Anchor,topic:Option<Anchor>,operator:Option<Anchor>,date:DateArg}
fn parse(i:usize,t:&Turn,ts:&[Anchor])->Option<Parsed>{
 // Every admitted token participates in one construction. No trimming
 // unrecognized qualifiers, modality, punctuation or negation.
 let w=|k:usize|ts.get(k).map(|a|a.text.as_str());
 if w(ts.len().checked_sub(1)?)!=Some("."){return None}
 let (act,topic,op,index)=match w(0)?{
    "Plan"|"plan" if w(1)==Some("a")||w(1)==Some("an")=>{
       let n=ts.get(2)?.clone();
       if !n.text.chars().all(char::is_alphabetic)||n.text.is_empty()||
           matches!(n.text.to_ascii_lowercase().as_str(),"not"|"no"|"never"|"all"|"each"|"every"|"any"|"it"|"them"|"that"|"those"|"this"){return None}
       (Act::Plan,Some(n),Some(ts.get(3)?.clone()),4)
    }
    "Also"|"also"=>(Act::Also,None,Some(ts.get(1)?.clone()),2),
    "Instead"|"instead"=>(Act::Instead,None,Some(ts.get(1)?.clone()),2),
    "Check"|"check"=>(Act::Check,None,None,1),
    _=>return None,
 };
 let date=if ts.len()==index+2{
    let a=ts.get(index)?.clone();DateArg::Literal(Date::parse(&a.text)?,a)
 }else if ts.len()==index+3&&w(index)==Some("that")&&w(index+1)==Some("date"){
    DateArg::Open(exact_anchor(i,t,ts[index].start_byte,ts[index+1].end_byte).ok()?)
 }else{return None};
 Some(Parsed{act,cue:ts.first()?.clone(),topic,operator:op,date})
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
struct Occurrence{id:u64,date:Date,evidence:Anchor}
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
struct Constraint{id:String,program:Program,operator:Anchor,boundary:Occurrence,boundary_mention:Anchor,boundary_reference_open:bool}
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
struct Revision{target_plan:u64,old_constraint:String,replacement:String,cue:Anchor,target_identity_open:bool}
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
struct Plan{id:u64,topic:Anchor,active:Vec<Constraint>,history:Vec<Constraint>,revisions:Vec<Revision>}
#[derive(Clone,Debug,Default,Serialize,PartialEq,Eq)]
struct State{plans:Vec<Plan>,history_assumptions:Vec<Value>}
#[derive(Clone,Debug,Serialize)]
struct Branch{state:State,intent:Value}
fn date_choices(d:&mut Discourse,occ:&mut Vec<Occurrence>,arg:&DateArg)->R<(Vec<Occurrence>,Anchor,bool,Value)>{
 match arg{
    DateArg::Literal(date,a)=>{
       let id=d.introduce_time(&a.text,Some(date.ordinal()),a.span())?;
       let r=d.time_reference(BTreeSet::from([id]),true,a.span(),vec![a.span()])?;
       need(r.resolved()==Some(id),"literal date identity mismatch")?;
       let o=Occurrence{id:id.0,date:*date,evidence:a.clone()};occ.push(o.clone());
       Ok((vec![o],a.clone(),false,json!({"mention":a,"known_candidates":[id.0],"candidate_census_exhaustive_for_literal":true,
           "referent_identity_confirmed":false,"scope":"explicit_proleptic_Gregorian_date_not_calendar_event"})))
    }
    DateArg::Open(a)=>{
       let ids=occ.iter().map(|o|TimeId(o.id)).collect();
       let grounds=occ.iter().map(|o|o.evidence.span()).collect();
       let r=d.time_reference(ids,false,a.span(),grounds)?;
       need(r.resolved().is_none(),"open date reference incorrectly resolved")?;
       Ok((occ.clone(),a.clone(),true,json!({"mention":a,"known_candidates":r.candidates.iter().map(|x|x.0).collect::<Vec<_>>(),
           "candidate_census_exhaustive_for_literal":false,"referent_identity_confirmed":false,
           "scope":"open_prior_user_date_mention_candidates"})))
    }
 }
}
fn plan_reference(d:&Discourse,s:&State,cue:&Anchor)->R<Value>{
 let ids=s.plans.iter().map(|p|EntityId(p.id)).collect();
 let grounds=s.plans.iter().map(|p|p.topic.span()).collect();
 let r=d.entity_reference(ids,false,cue.span(),grounds)?;
 need(r.resolved().is_none(),"open plan reference incorrectly resolved")?;
 Ok(json!({"mention":cue,"known_candidates":r.candidates.iter().map(|x|x.0).collect::<Vec<_>>(),
     "exhaustive":false,"identity_confirmed":false,"scope":"known_prior_symbolic_plan_paths_only"}))
}
fn constraint(turn:usize,op:&Anchor,p:Program,b:&Occurrence,mention:&Anchor,open:bool)->R<Constraint>{
 let id=digest(&json!({"turn":turn,"program":p,"boundary_id":b.id,"operator":op,"mention":mention}))?;
 Ok(Constraint{id,program:p,operator:op.clone(),boundary:b.clone(),boundary_mention:mention.clone(),boundary_reference_open:open})
}
fn proof(p:Program,x:Date,a:Date,generation:&str)->R<Value>{
 // Independently constructed primitive date relation facts use lexical tuple
 // ordering; direct executable program uses Gregorian ordinals. Existing A12
 // finite producer and separate verifier must agree before emitting a proof.
 let xi=x.id();let ai=a.id();
 let mut dates=vec![xi.clone(),ai.clone()];dates.sort();dates.dedup();
 let relations=[("lt",x<a),("eq",x==a),("gt",x>a)];
 let mut obs=Vec::new();let mut signatures=Vec::new();
 for (r,truth) in relations{
    signatures.push(json!({"id":r,"arguments":[{"position":0,"sort":"date","role":"candidate"},{"position":1,"sort":"date","role":"anchor"}]}));
    obs.push(json!({"atom":{"relation":r,"args":[xi,ai]},"truth":truth,
        "extent":if truth{"witnessed_positive"}else{"declared_complete_negative"}}));
 }
 let q=json!({"schema":"idea-a12-finite-request-v1","snapshot":{"schema":"idea-a12-authored-typed-snapshot-v1",
    "scope_contract":"caller_attested_authored_fixture_only","world_id":"a14-mathematical-date-comparison",
    "extent_id":"explicit-two-date-comparison","revision":0,"domains":{"date":{"members":dates,"complete":true}},
    "signatures":signatures,"observations":obs},"formula":p.formula(&xi,&ai)});
 let r=a12_finite_core::evaluate(&q,generation)?;
 let v=a12_finite_verify::verify(&q,generation,&r)?;
 let expected=p.run(x.ordinal(),a.ordinal());
 need(r["answer"].as_bool()==Some(expected)&&r["complete"]==true,"date procedure proof disagreement")?;
 Ok(json!({"mathematical_constraint_true":expected,"program":p,"candidate_date":x,"boundary_date":a,
    "finite_request":q,"finite_receipt":r,"independent_verification":v,
    "scope":"finite_proleptic_Gregorian_date_order_not_external_observation","world_commitment":false}))
}
/// Reconstruct exact typed path substitution independently of mutation.
fn verify_revision(before:&State,after:&State,j:usize,k:usize,new:&Constraint,rev:&Revision)->R<Value>{
 need(before.plans.len()==after.plans.len()&&before.history_assumptions==after.history_assumptions,
    "revision changed unrelated state")?;
 for (i,(a,b)) in before.plans.iter().zip(&after.plans).enumerate(){
    if i!=j{need(a==b,"revision changed other plan")?;continue}
    need(a.id==b.id&&a.topic==b.topic&&rev.target_plan==a.id&&rev.target_identity_open,
        "revision plan identity/path mismatch")?;
    let old=a.active.get(k).ok_or("revision target path absent")?;
    need(old.id==rev.old_constraint&&new.id==rev.replacement&&old.id!=new.id&&
        a.history.iter().any(|c|c==old)&&a.history.iter().all(|c|c.id!=new.id),"revision source or replacement identity")?;
    need(a.active.len()==b.active.len()&&b.active.get(k)==Some(new)&&
         a.active.iter().zip(&b.active).enumerate().all(|(m,(x,y))|m==k||x==y),"nonlocal active path modification")?;
    need(b.history.len()==a.history.len()+1&&b.history[..a.history.len()]==a.history&&b.history.last()==Some(new),
        "revision lost historical provenance")?;
    need(b.revisions.len()==a.revisions.len()+1&&b.revisions[..a.revisions.len()]==a.revisions&&b.revisions.last()==Some(rev),
        "revision lost supersession path")?;
 }
 Ok(json!({"typed_path_substitution_verified":true,"target_plan":rev.target_plan,
    "target_constraint":rev.old_constraint,"replacement_constraint":rev.replacement,
    "other_paths_preserved":true,"old_record_retained":true,"identity_confirmed":false,"world_commitment":false}))
}
/// Recheck every learned survivor/rejection against independently verified
/// finite comparator cells. The authored teacher labels constrain the
/// version space; this certifies candidate behavior, not human truth.
fn verify_library(library:&[Acquired],generation:&str)->R<Value>{
 let ds=["2024-03-02","2024-03-03","2024-03-04"];
 let a=Date::parse("2024-03-03").unwrap();
 let mut cells=Vec::new();let mut tables=Vec::new();
 for p in PROGRAMS{
    let mut predictions=[false;3];
    for (i,s) in ds.iter().enumerate(){
        let x=Date::parse(s).unwrap();let cert=proof(p,x,a,generation)?;
        predictions[i]=cert["mathematical_constraint_true"].as_bool().ok_or("acquisition proof result")?;
        cells.push(json!({"program":p,"candidate_date":x,"anchor":a,"result":predictions[i],
            "proof_cell_sha256":digest(&cert)?}));
    }
    tables.push((p,predictions));
 }
 need(library.len()==LESSONS.len(),"lesson inventory mismatch")?;
 let mut comparisons=0;
 for (l,(surface,labels)) in library.iter().zip(LESSONS){
    need(l.surface==surface&&l.alternatives.len()==PROGRAMS.len()&&
         l.observations==json!({"anchor":"2024-03-03","candidate_dates":ds,"teacher_accepts":labels,
             "source":"fixed_authored_date_relation_contrasts","external_or_human_oracle":false}),
         "operator, teacher or procedure census mismatch")?;
    let mut survivors=Vec::new();
    for (row,(p,pred)) in l.alternatives.iter().zip(&tables){
        let consistent=*pred==labels;comparisons+=3;
        need(row.program==*p&&row.predictions==*pred&&row.consistent==consistent,"acquisition candidate behavior mismatch")?;
        if consistent{survivors.push(*p);}
    }
    need(l.survivors==survivors,"acquisition survivor census mismatch")?;
 }
 Ok(json!({"independent_finite_behavior_cells":cells,"independent_finite_behavior_cell_count":cells.len(),
    "exact_authored_label_comparisons":comparisons,"operator_library_sha256":digest(&library)?,
    "finite_candidate_behavior_verified":true,"human_meaning_verified":false,"world_commitment":false}))
}
fn add_branch(out:&mut Vec<Branch>,new:Branch)->R<()>{
 need(out.len()<MAX_STATES,"state budget")?;out.push(new);Ok(())
}
fn step(states:&[State],d:&mut Discourse,occ:&mut Vec<Occurrence>,p:&Parsed,library:&[Acquired],
        turn:usize,current:bool,generation:&str,cells:&mut usize)->R<(Vec<Branch>,Value)>{
 let ops=if let Some(op)=&p.operator{
    let Some(a)=library.iter().find(|x|x.surface.eq_ignore_ascii_case(&op.text)) else{
        return Ok((vec![],json!({"reason":"unknown_date_operator","operator":op})))
    };
    if a.survivors.is_empty(){return Ok((vec![],json!({"reason":"no_surviving_operator_program","operator":op})))}
    a.survivors.clone()
 }else{vec![]};
 let (dates,mention,open,date_ref)=date_choices(d,occ,&p.date)?;
 let mut out=Vec::new();
 // Historical checks are descriptive, not target results and cannot mutate
 // the plan state. Keep every prior state reference possibility (including
 // empty lists) in the turn census, even if neither referent can be bound.
 if p.act==Act::Check&&!current{
    let refs=states.iter().enumerate().map(|(i,s)|Ok(json!({"prior_state_index":i,
        "plan_reference":plan_reference(d,s,&p.cue)?}))).collect::<R<Vec<_>>>()?;
    let missing_plan=states.iter().all(|s|s.plans.is_empty());
    let missing_date=dates.is_empty();
    let diagnostic=json!({"historical_act":"symbolic_date_check","not_executed":true,
        "referent_scope_open":true,"date_reference":date_ref,"plan_references_by_prior_state":refs,
        "known_plan_candidates_missing":missing_plan,"known_date_candidates_missing":missing_date,
        "reason":if missing_plan||missing_date{"unresolved_historical_check_scope"}else{"historical_check_not_executed"}});
    if missing_plan||missing_date{return Ok((vec![],diagnostic))}
    for s in states{add_branch(&mut out,Branch{state:s.clone(),intent:json!({"act":"historical_symbolic_check_not_executed"})})?}
    return Ok((out,diagnostic))
 }
 if dates.is_empty(){
    let refs=if p.act==Act::Plan{vec![]}else{
        states.iter().enumerate().map(|(i,s)|Ok(json!({"prior_state_index":i,
            "plan_reference":plan_reference(d,s,&p.cue)?}))).collect::<R<Vec<_>>>()?
    };
    return Ok((vec![],json!({"reason":"unresolved_date_reference","date_reference":date_ref,
        "plan_references_by_prior_state":refs})))
 }
 let new_plan_id=if p.act==Act::Plan{
    let topic=p.topic.as_ref().ok_or("missing symbolic topic")?;
    Some(d.introduce_entity(&topic.text,BTreeSet::new(),topic.span())?.0)
 }else{None};
 for s in states{
    let target_ref=if p.act==Act::Plan{Value::Null}else{plan_reference(d,s,&p.cue)?};
    for b in &dates{
        if p.act==Act::Check{
            for plan in &s.plans{
                let mut es=Vec::new();
                for c in &plan.active{
                    *cells=cells.checked_add(1).ok_or("proof cell overflow")?;
                    need(*cells<=MAX_PROOF_CELLS,"proof cell budget")?;
                    es.push(json!({"constraint_id":c.id,"comparison":proof(c.program,b.date,c.boundary.date,generation)?}));
                }
                let allowed=es.iter().all(|e|e["comparison"]["mathematical_constraint_true"]==true);
                add_branch(&mut out,Branch{state:s.clone(),intent:json!({"act":"evaluate_symbolic_date","target_plan":plan.id,
                    "plan_reference":target_ref,"date_reference":date_ref,"selected_date_occurrence":b,
                    "conditional_constraints_satisfied":allowed,"constraint_evaluations":es,"external_action":false})})?;
            }
            continue
        }
        let op=p.operator.as_ref().ok_or("missing date operator")?;
        for program in &ops{
            let c=constraint(turn,op,*program,b,&mention,open)?;
            if p.act==Act::Plan{
                need(s.plans.len()<MAX_PLANS,"plan budget")?;
                let mut n=s.clone();
                let id=new_plan_id.ok_or("missing new symbolic plan ID")?;
                let topic=p.topic.as_ref().unwrap().clone();
                n.plans.push(Plan{id,topic:topic.clone(),active:vec![c.clone()],history:vec![c.clone()],revisions:vec![]});
                let intent=json!({"act":"propose_symbolic_plan","plan_id":id,"topic":topic,"constraint":c,
                    "date_reference":date_ref,"external_action":false});
                n.history_assumptions.push(intent.clone());add_branch(&mut out,Branch{state:n,intent})?;
            }else{
                for (j,plan) in s.plans.iter().enumerate(){
                    need(plan.history.len()<MAX_HISTORY,"constraint history budget")?;
                    if p.act==Act::Also{
                        need(plan.active.len()<MAX_CONSTRAINTS,"constraint budget")?;
                        let mut n=s.clone();n.plans[j].active.push(c.clone());n.plans[j].history.push(c.clone());
                        let intent=json!({"act":"add_symbolic_constraint","target_plan":plan.id,
                            "plan_reference":target_ref,"date_reference":date_ref,"constraint":c,"external_action":false});
                        n.history_assumptions.push(intent.clone());add_branch(&mut out,Branch{state:n,intent})?;
                    }else{
                        for (k,old) in plan.active.iter().enumerate(){
                            let mut n=s.clone();let rev=Revision{target_plan:plan.id,old_constraint:old.id.clone(),
                                replacement:c.id.clone(),cue:p.cue.clone(),target_identity_open:true};
                            n.plans[j].active[k]=c.clone();n.plans[j].history.push(c.clone());n.plans[j].revisions.push(rev.clone());
                            // The old record remains in history, unaffected paths
                            // are byte-identical, and no global state is mutated.
                            let verified=verify_revision(s,&n,j,k,&c,&rev)?;
                            let intent=json!({"act":"revise_symbolic_constraint","target_plan":plan.id,
                                "plan_reference":target_ref,"date_reference":date_ref,"replacement":c,
                                "revision":rev,"revision_verification":verified,"external_action":false});
                            n.history_assumptions.push(intent.clone());add_branch(&mut out,Branch{state:n,intent})?;
                        }
                    }
                }
            }
        }
    }
 }
 let refs=if p.act==Act::Plan{vec![]}else{
    states.iter().enumerate().map(|(i,s)|Ok(json!({"prior_state_index":i,
        "plan_reference":plan_reference(d,s,&p.cue)?}))).collect::<R<Vec<_>>>()?
 };
 Ok((out,json!({"date_reference":date_ref,"plan_references_by_prior_state":refs,
    "reason":if states.iter().all(|s|s.plans.is_empty())&&p.act!=Act::Plan{json!("unresolved_plan_reference")}else{Value::Null}})))
}

fn resource_reply(req:&Value,generation:&str,reason:&str,turns:Vec<Value>)->R<Value>{
 let seen_open=turns.iter().any(|t|t["recognized_referent_scope_open"]==true);
 seal(json!({"schema":"idea-a14-dialogue-intent-receipt-v1","status":"unknown_resource_limit",
    "reason":reason,"request_sha256":digest(req)?,"generation_sha256":generation,
    "turn_census":turns,"candidates":[],"candidate_census_complete_in_scaffold":false,
    "known_local_candidates_enumerated_in_scaffold":false,
    "referent_scope_open":if seen_open{json!(true)}else{Value::Null},
    "referent_scope_status":"not_complete_resource_refusal","context_complete":false,"final_intent_verified":false,"world_commitment":false,
    "external_action":false,"observations_persisted":false,"writes":0}))
}
fn seal(mut v:Value)->R<Value>{
 v["receipt_sha256"]=json!(digest(&v)?);
 need(serde_json::to_vec(&v).map_err(|_|"receipt serialization")?.len()<=MAX_RECEIPT_BYTES,"receipt budget")?;
 Ok(v)
}
fn propose(req:&Value,generation:&str)->R<Value>{
 if serde_json::to_vec(req).map_err(|_|"request serialization")?.len()>MAX_REQUEST_BYTES{
    return resource_reply(req,generation,"request_byte_budget",vec![])
 }
 let r:Request=serde_json::from_value(req.clone()).map_err(|_|"invalid dialogue request schema")?;
 need(r.schema=="idea-a14-dialogue-intent-request-v1","wrong dialogue schema")?;
 let mut turns=r.prefix;turns.push(Turn{actor:Actor::User,text:r.target});
 let mut census=Vec::new();
 // Retain full prefix census before processing, never answer-selected trim.
 for (i,t) in turns.iter().enumerate(){
    census.push(json!({"turn":i,"actor":t.actor,"text_sha256":text_digest(&t.text),
        "byte_count":t.text.len(),"status":"unprocessed"}));
 }
 if turns.len()>MAX_TURNS||turns.iter().any(|t|t.text.is_empty()||t.text.len()>MAX_TEXT){
    return resource_reply(req,generation,"turn_count_or_byte_budget",census)
 }
 let library=learn();
 let acquisition=verify_library(&library,generation)?;
 let mut d=Discourse::default();for(i,t)in turns.iter().enumerate(){d.add_source(&format!("a14-turn-{i}"),&t.text,SourceKind::Passage)?;}
 let mut states=vec![State::default()];let mut occ=Vec::new();let mut context_complete=true;
 let mut saw_open_scope=false;
 let mut final_rows=Vec::new();let mut cells=0;
 for(i,t)in turns.iter().enumerate(){
    let current=i+1==turns.len();
    let ts=match tokens(i,t){Ok(v)=>v,Err(e)if e=="token budget"=>return resource_reply(req,generation,"token_budget",census),Err(e)=>return Err(e)};
    census[i]["tokens"]=json!(ts);
    if t.actor==Actor::Assistant{
        census[i]["status"]=json!("assistant_context_not_authority");context_complete=false;continue
    }
    let Some(p)=parse(i,t,&ts) else{
        census[i]["status"]=json!("unsupported_complete_turn");context_complete=false;continue
    };
    // Remember recognized open scope even if this turn has zero candidates,
    // a later unsupported target, or a later independent literal plan.
    saw_open_scope|=p.act!=Act::Plan||matches!(&p.date,DateArg::Open(_));
    census[i]["recognized_referent_scope_open"]=json!(p.act!=Act::Plan||matches!(&p.date,DateArg::Open(_)));
    // Unsupported/unresolved turns must not leave entity/time side state.
    let mut draft=d.clone();let mut next_occ=occ.clone();
    let (branches,diagnostic)=match step(&states,&mut draft,&mut next_occ,&p,&library,i,current,generation,&mut cells){
        Ok(x)=>x,Err(e)if ["state budget","plan budget","constraint history budget","constraint budget","proof cell budget"].contains(&e.as_str())=>
            return resource_reply(req,generation,&e,census),Err(e)=>return Err(e)
    };
    census[i]["diagnostic"]=diagnostic;
    census[i]["diagnostic"]["draft_candidate_registry_committed"]=json!(!branches.is_empty());
    if p.act==Act::Check&&!current{
        context_complete=false;
        census[i]["status"]=json!("historical_symbolic_check_not_executed");
        census[i]["candidate_count"]=json!(branches.len());
        // No plan evolution from historical checks; on a recognized,
        // sufficiently grounded literal/date reference we retain the source
        // mention for possible later reference, not the execution outcome.
        if !branches.is_empty(){d=draft;occ=next_occ;}
        continue
    }
    if branches.is_empty(){census[i]["status"]=json!("unresolved_turn");context_complete=false;continue}
    census[i]["status"]=json!("conditional_typed_turn_candidates");census[i]["candidate_count"]=json!(branches.len());
    d=draft;occ=next_occ;
    if current{final_rows=branches}else{states=branches.into_iter().map(|b|b.state).collect();}
 }
 let status=if final_rows.is_empty(){"abstain_unsupported_or_unresolved_current"}else{"conditional_intent_candidates"};
 // Even known finite list enumeration is not a closed referent domain.
 let open_scope=saw_open_scope||final_rows.iter().any(|b|b.intent["plan_reference"]["exhaustive"]==false||
    b.intent["date_reference"]["candidate_census_exhaustive_for_literal"]==false||
    b.state.history_assumptions.iter().any(|h|h["plan_reference"]["exhaustive"]==false||
        h["date_reference"]["candidate_census_exhaustive_for_literal"]==false));
 let compact_census=census.iter().map(|t|json!({"turn":t["turn"],"actor":t["actor"],
    "text_sha256":t["text_sha256"],"byte_count":t["byte_count"],"status":t["status"],
    "recognized_referent_scope_open":t["recognized_referent_scope_open"]})).collect();
 let report=json!({"schema":"idea-a14-dialogue-intent-receipt-v1","status":status,
    "request_sha256":digest(req)?,"generation_sha256":generation,"turn_census":census,
    "acquired_date_operator_library":library,"operator_acquisition_verification":acquisition,
    "library_source":"fixed_authored_contrastive_teaching_only_not_human_benchmark",
    "scaffold":"Plan a/an TOPIC OP DATE. / Also or Instead OP DATE. / Check DATE.; DATE explicit Gregorian ISO or open that date",
    "candidate_census_complete_in_scaffold":context_complete&&!open_scope&&!final_rows.is_empty(),
    "known_local_candidates_enumerated_in_scaffold":!final_rows.is_empty(),
    "referent_scope_open":open_scope,
    "referent_scope_status":if open_scope{"recognized_open_scope"}else if !context_complete{"unknown_due_to_unsupported_context"}else{"no_open_reference_in_scaffolded_turns"},
    "context_complete":context_complete,"complete_human_semantic_census":false,
    "candidates":final_rows,"proof_cells":cells,"final_intent_verified":false,
    "world_commitment":false,"external_action":false,"observations_persisted":false,"writes":0});
 match seal(report){
    Ok(v)=>Ok(v),Err(e)if e=="receipt budget"=>resource_reply(req,generation,"receipt_budget",compact_census),Err(e)=>Err(e)
 }
}
fn verify_receipt(request:&Value,receipt:&Value,generation:&str)->R<Value>{
 let exact=propose(request,generation)?;
 need(exact==*receipt,"dialogue intent receipt mismatch or stale generation")?;
 Ok(json!({"schema":"idea-a14-dialogue-intent-verified-v1","receipt_sha256":exact["receipt_sha256"],
    "generation_sha256":exact["generation_sha256"],"status":exact["status"],
    "conditional_replay_verified":true,"final_intent_verified":false,"external_action":false,"world_commitment":false,"writes":0}))
}
impl Store{
 /// Physically read-only committed generation, source-neutral raw dialogue.
 pub fn dialogue_intent_propose(&self,request:Value)->Res<Value>{
    self.question_require_readonly()?;
    let g=self.question_book_digest()?.0;
    Ok(propose(&request,&g)?)
 }
 /// Exact canonical replay against the current generation, not a caller proof.
 pub fn dialogue_intent_verify(&self,request:Value,receipt:Value)->Res<Value>{
    self.question_require_readonly()?;
    let g=self.question_book_digest()?.0;
    Ok(verify_receipt(&request,&receipt,&g)?)
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 const G:&str="aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
 fn request(prefix:&[(&str,&str)],target:&str)->Value{
    json!({"schema":"idea-a14-dialogue-intent-request-v1","prefix":prefix.iter().map(|(actor,text)|json!({"actor":actor,"text":text})).collect::<Vec<_>>(),"target":target})
 }
 #[test]fn authored_contrastive_acquisition_and_date_math(){
    let l=learn();assert_eq!(l.len(),4);
    let vr=verify_library(&l,G).unwrap();
    assert_eq!(vr["independent_finite_behavior_cell_count"],18);
    assert_eq!(vr["exact_authored_label_comparisons"],72);
    let mut omitted=l.clone();omitted[0].alternatives.pop();assert!(verify_library(&omitted,G).is_err());
    let mut bad=l.clone();bad[0].observations["teacher_accepts"][0]=json!(false);assert!(verify_library(&bad,G).is_err());
    for (a,p) in l.iter().zip([Program::Lt,Program::Eq,Program::Gt,Program::Le]){
        assert_eq!(a.alternatives.len(),6);assert_eq!(a.survivors,vec![p]);
        assert_eq!(a.alternatives.iter().filter(|x|x.consistent).count(),1);
    }
    for bad in ["0000-01-01","2023-02-29","1900-02-29","2027-13-01","2027-01-00","2027-1-01","2027-01-32","tomorrow","2027-04-31"]{assert!(Date::parse(bad).is_none())}
    let ds=["0001-01-01","1900-02-28","1900-03-01","2000-02-28","2000-02-29","2000-03-01","2024-12-31","2025-01-01","9999-12-31"];
    for (a,b) in [("1900-02-28","1900-03-01"),("2000-02-28","2000-02-29"),("2000-02-29","2000-03-01"),("2024-12-31","2025-01-01")]{
        assert_eq!(Date::parse(b).unwrap().ordinal()-Date::parse(a).unwrap().ordinal(),1);
    }
    for x in ds{for a in ds{for p in PROGRAMS{
        let x=Date::parse(x).unwrap();let a=Date::parse(a).unwrap();
        let r=proof(p,x,a,G).unwrap();
        let expected=match p{Program::Lt=>x<a,Program::Eq=>x==a,Program::Gt=>x>a,Program::Le=>x<=a,Program::Ge=>x>=a,Program::Ne=>x!=a};
        assert_eq!(r["mathematical_constraint_true"],expected);
        assert_eq!(r["world_commitment"],false);
    }}}
 }
 #[test]fn authored_symbolic_plan_check_exact_source_scope_and_finite_receipts(){
    let p=[("user","Plan a révïew before 2027-01-05.")];
    for (date,expected) in [("2027-01-04",true),("2027-01-05",false),("2027-01-06",false)]{
        let q=request(&p,&format!("Check {date}."));
        let r=propose(&q,G).unwrap();
        assert_eq!(r["status"],"conditional_intent_candidates","{r}");
        let c=&r["candidates"][0]["intent"];
        assert_eq!(c["conditional_constraints_satisfied"],expected);
        assert_eq!(c["plan_reference"]["exhaustive"],false);
        assert_eq!(c["constraint_evaluations"][0]["comparison"]["finite_receipt"]["answer"],expected);
        assert_eq!(r["candidates"][0]["state"]["plans"][0]["topic"]["text"],"révïew");
        assert_eq!(r["referent_scope_open"],true);
        assert_eq!(r["candidate_census_complete_in_scaffold"],false);
        assert_eq!(r["final_intent_verified"],false);
        assert_eq!(r["world_commitment"],false);
        assert_eq!(r["external_action"],false);
        assert_eq!(r["writes"],0);
        assert_eq!(verify_receipt(&q,&r,G).unwrap()["conditional_replay_verified"],true);
        let mut bad=r.clone();bad["candidates"][0]["intent"]["conditional_constraints_satisfied"]=json!(!expected);
        assert!(verify_receipt(&q,&bad,G).is_err());assert!(verify_receipt(&q,&r,"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").is_err());
    }
 }
 #[test]fn authored_revision_branches_preserve_unaffected_paths_and_supersession(){
    let p=[("user","Plan a review before 2027-01-05."),("user","Also after 2027-01-02.")];
    let prior=propose(&request(&p[..1],p[1].1),G).unwrap();
    let plan=&prior["candidates"][0]["state"]["plans"][0];
    assert_eq!(plan["active"].as_array().unwrap().len(),2);
    let r=propose(&request(&p,"Instead on 2027-01-04."),G).unwrap();
    assert_eq!(r["candidates"].as_array().unwrap().len(),2);
    let mut replaced=BTreeSet::new();
    for b in r["candidates"].as_array().unwrap(){
        let x=&b["state"]["plans"][0];let rev=&b["intent"]["revision"];let v=&b["intent"]["revision_verification"];
        assert_eq!(v["typed_path_substitution_verified"],true);assert_eq!(v["other_paths_preserved"],true);
        assert_eq!(v["old_record_retained"],true);assert_eq!(rev["target_identity_open"],true);
        let old=rev["old_constraint"].as_str().unwrap();replaced.insert(old);
        assert_eq!(x["history"].as_array().unwrap().len(),3);
        assert_eq!(&x["history"].as_array().unwrap()[..2],plan["history"].as_array().unwrap());
        for c in plan["active"].as_array().unwrap().iter().filter(|c|c["id"]!=old){
            assert!(x["active"].as_array().unwrap().contains(c));
        }
    }
    assert_eq!(replaced.len(),2);assert_eq!(r["final_intent_verified"],false);
 }
 #[test]fn authored_open_date_and_plan_scope_alternatives_not_auto_latest(){
    let p=[("user","Plan a review before 2027-01-05."),("user","Plan a workshop on 2027-01-08.")];
    let r=propose(&request(&p,"Also after that date."),G).unwrap();
    assert_eq!(r["candidates"].as_array().unwrap().len(),4);
    let mut combos=BTreeSet::new();
    for b in r["candidates"].as_array().unwrap(){
        let i=&b["intent"];
        combos.insert((i["target_plan"].as_u64().unwrap(),i["constraint"]["boundary"]["id"].as_u64().unwrap()));
        assert_eq!(i["plan_reference"]["identity_confirmed"],false);
        assert_eq!(i["date_reference"]["referent_identity_confirmed"],false);
        assert_eq!(i["constraint"]["boundary_reference_open"],true);
        assert_eq!(i["constraint"]["boundary_mention"]["text"],"that date");
    }
    assert_eq!(combos.len(),4);assert_eq!(r["candidate_census_complete_in_scaffold"],false);
 }
 #[test]fn authored_no_external_action_or_implicit_time_defaults_or_gold(){
    for s in ["Plan a review before tomorrow.","Plan a review before 2027-01-05, please.",
        "Plan a review not before 2027-01-05.","Actually cancel the meeting.","Find an event on 2027-01-03.",
        "Check that date.","Also after 2027-01-04."]{
        let r=propose(&request(&[],s),G).unwrap();
        assert_eq!(r["status"],"abstain_unsupported_or_unresolved_current","{s}: {r}");
        assert_eq!(r["candidates"],json!([]));assert_eq!(r["external_action"],false);
    }
    let p=[("assistant","Plan a review on 2027-01-05."),("user","Unknown prior user turn.")];
    let r=propose(&request(&p,"Plan a workshop by 2027-01-08."),G).unwrap();
    assert_eq!(r["context_complete"],false);assert_eq!(r["turn_census"][0]["status"],"assistant_context_not_authority");
    assert_eq!(r["turn_census"][1]["status"],"unsupported_complete_turn");
    assert_eq!(r["candidates"][0]["state"]["plans"].as_array().unwrap().len(),1);
    let p=[("user","Plan a review unknownoperator 2027-01-05."),("user","Also after 2027-01-06.")];
    let r=propose(&request(&p,"Plan a workshop on that date."),G).unwrap();
    assert_eq!(r["status"],"abstain_unsupported_or_unresolved_current");
    assert_eq!(r["turn_census"][2]["diagnostic"]["date_reference"]["known_candidates"],json!([]));
    let mut q=request(&[],"Plan a review on 2027-01-05.");q["gold"]=json!("plan");assert!(propose(&q,G).is_err());
    let q=json!({"schema":"idea-a14-dialogue-intent-request-v1","prefix":[{"actor":"teacher","text":"gold"}],"target":"Check 2027-01-05."});
    assert!(propose(&q,G).is_err());
 }
 #[test]fn authored_historical_unresolved_checks_and_abstention_keep_open_scope(){
    let p=[("user","Check 2027-01-03.")];
    let r=propose(&request(&p,"Plan a review on 2027-01-04."),G).unwrap();
    assert_eq!(r["turn_census"][0]["status"],"historical_symbolic_check_not_executed");
    assert_eq!(r["turn_census"][0]["diagnostic"]["known_plan_candidates_missing"],true);
    assert_eq!(r["turn_census"][0]["diagnostic"]["draft_candidate_registry_committed"],false);
    assert_eq!(r["context_complete"],false);assert_eq!(r["referent_scope_open"],true);
    assert_eq!(r["candidate_census_complete_in_scaffold"],false);
    let p=[("user","Plan a review on 2027-01-03."),("user","Check that date.")];
    let r=propose(&request(&p,"Plan a workshop on 2027-01-04."),G).unwrap();
    assert_eq!(r["turn_census"][1]["status"],"historical_symbolic_check_not_executed");
    assert_eq!(r["turn_census"][1]["diagnostic"]["date_reference"]["candidate_census_exhaustive_for_literal"],false);
    assert_eq!(r["turn_census"][1]["diagnostic"]["plan_references_by_prior_state"][0]["plan_reference"]["exhaustive"],false);
    assert_eq!(r["context_complete"],false);assert_eq!(r["referent_scope_open"],true);
    assert_eq!(r["candidate_census_complete_in_scaffold"],false);
    let r=propose(&request(&[],"Check that date."),G).unwrap();
    assert_eq!(r["candidates"],json!([]));assert_eq!(r["referent_scope_open"],true);
    assert_eq!(r["referent_scope_status"],"recognized_open_scope");
    let r=propose(&request(&p,"Unknown current utterance."),G).unwrap();
    assert_eq!(r["candidates"],json!([]));assert_eq!(r["referent_scope_open"],true);
    assert_eq!(r["turn_census"][2]["status"],"unsupported_complete_turn");
    let r=propose(&request(&[],"Unknown current utterance."),G).unwrap();
    assert_eq!(r["referent_scope_open"],false);
    assert_eq!(r["referent_scope_status"],"unknown_due_to_unsupported_context");
 }
 #[test]fn authored_resource_refusal_has_no_partial_proofs_and_retains_turn_census(){
    let p=[("user","Plan a review on 2027-01-05."),("user","Plan a workshop on 2027-01-06."),
        ("user","Plan a demo on 2027-01-07."),("user","Check 2027-01-08."),("user","Check 2027-01-09."),("user","Check 2027-01-10.")];
    let r=propose(&request(&p,"Also before that date."),G).unwrap();
    assert_eq!(r["status"],"unknown_resource_limit","{r}");
    assert_eq!(r["reason"],"state budget");assert_eq!(r["candidates"],json!([]));
    assert_eq!(r["turn_census"].as_array().unwrap().len(),7);
    assert_eq!(r["world_commitment"],false);
    let p=vec![("assistant","hi");MAX_TURNS];let r=propose(&request(&p,"Check 2027-01-03."),G).unwrap();
    assert_eq!(r["status"],"unknown_resource_limit");assert_eq!(r["turn_census"].as_array().unwrap().len(),17);
 }
}
