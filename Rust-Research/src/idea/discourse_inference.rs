//! A9 bounded positive conjunctive execution over discourse claims.
//! No lexical identity, no global facts, and no raw-English query parsing.
//! Only resolved document-local references may participate in a proof.
use super::{Res,Store};
use super::discourse::{ClaimRecord,Commitment,Discourse,EntityId,Modality,Polarity,Reference,Span};
use serde::Deserialize;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

const MAX_CLAUSES:usize=8;
const MAX_VARS:usize=16;
const MAX_PROOFS:usize=1024;
const MAX_STEPS:usize=100_000;

#[derive(Clone,Debug,Deserialize)]
#[serde(deny_unknown_fields)]
struct Term {
    #[serde(default)] var:Option<String>,
    #[serde(default)] entity:Option<String>,
}
#[derive(Clone,Debug,Deserialize)]
#[serde(deny_unknown_fields)]
struct Pattern {
    predicate:String,
    #[serde(default)] agent:Option<Term>,
    #[serde(default)] theme:Option<Term>,
    #[serde(default)] recipient:Option<Term>,
}
#[derive(Debug,Deserialize)]
#[serde(deny_unknown_fields)]
struct RawQuery {
    clauses:Vec<Pattern>,
    #[serde(default)] select:Vec<String>,
    #[serde(default)] distinct_claims:bool,
}
#[derive(Clone,Debug)]
enum Slot { Var(String), Exact(EntityId) }
#[derive(Clone,Debug)]
struct Clause {
    predicate:String,
    slots:[Option<Slot>;3],
}
#[derive(Debug)]
struct Plan {
    clauses:Vec<Clause>,
    select:Vec<String>,
    distinct_claims:bool,
}
type Bindings=BTreeMap<String,EntityId>;
#[derive(Clone,Debug)]
struct Candidate {
    binding:Bindings,
    claim:usize,
}
#[derive(Clone,Debug)]
struct Proof {
    binding:Bindings,
    claims:Vec<usize>,
}
#[derive(Default)]
struct Relation {
    rows:Vec<Candidate>,
    unresolved:Vec<usize>,
    unsupported:Vec<usize>,
}
fn var_name(v:&str)->bool {
    !v.is_empty()&&v.len()<=64&&v.as_bytes()[0].is_ascii_alphabetic()&&v.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')
}
fn entity_key(id:&str,e:EntityId)->String{format!("discourse:{id}:entity:{}",e.0)}
fn claim_key(id:&str,c:&ClaimRecord)->String{format!("discourse:{id}:claim:{}",c.id.0)}
fn compile(d:&Discourse,id:&str,q:Value)->Res<Plan>{
    let raw:RawQuery=serde_json::from_value(q)?;
    if raw.clauses.is_empty()||raw.clauses.len()>MAX_CLAUSES {return Err("deduction requires 1..8 clauses".into())}
    let mut vars=BTreeSet::<String>::new();
    let known:BTreeMap<_,_>=d.entities().filter(|e|e.introduced.source==id)
        .map(|e|(entity_key(id,e.id),e.id)).collect();
    let mut convert=|t:Option<Term>|->Res<Option<Slot>> {
        match t {
            None=>Ok(None),
            Some(Term{var:Some(v),entity:None}) if var_name(&v)=>{
                vars.insert(v.clone());Ok(Some(Slot::Var(v)))
            }
            Some(Term{var:None,entity:Some(e)})=>{
                let id=*known.get(&e).ok_or("unknown or nonlocal entity key")?;
                Ok(Some(Slot::Exact(id)))
            }
            _=>Err("term requires exactly one valid var or full document-local entity key".into()),
        }
    };
    let mut clauses=Vec::new();
    for p in raw.clauses {
        if p.predicate.is_empty()||p.predicate.len()>128||p.predicate.chars().any(|c|c.is_control()||c.is_whitespace()) {
            return Err("invalid typed predicate".into())
        }
        clauses.push(Clause{predicate:p.predicate,slots:[convert(p.agent)?,convert(p.theme)?,convert(p.recipient)?]});
    }
    if vars.len()>MAX_VARS {return Err("too many typed query variables".into())}
    let select:BTreeSet<_>=raw.select.iter().collect();
    if select.len()!=raw.select.len()||raw.select.iter().any(|v|!vars.contains(v)) {
        return Err("select variables must be distinct and bound in positive clauses".into())
    }
    Ok(Plan{clauses,select:raw.select,distinct_claims:raw.distinct_claims})
}
fn refs(r:&ClaimRecord)->[Option<&Reference<EntityId>>;3]{
    [r.claim.agent.as_ref(),r.claim.theme.as_ref(),r.claim.recipient.as_ref()]
}
// If an explicit exhausted candidate set cannot possibly satisfy the requested
// entity, it is not even an unresolved match. An open candidate list cannot
// eliminate a target merely because it was not enumerated.
fn possible(slot:&Slot,r:Option<&Reference<EntityId>>)->bool{
    let Some(r)=r else{return false};
    match slot {
        Slot::Var(_)=>!r.exhaustive||!r.candidates.is_empty(),
        Slot::Exact(e)=>!r.exhaustive||r.candidates.contains(e),
    }
}
fn local_references(d:&Discourse,id:&str,r:&ClaimRecord)->bool {
    let entities:BTreeSet<_>=d.entities().filter(|e|e.introduced.source==id).map(|e|e.id).collect();
    refs(r).into_iter().flatten().all(|r|{
        r.mention.source==id&&r.grounds.iter().all(|s|s.source==id)&&r.candidates.is_subset(&entities)
    })
}
fn relation(d:&Discourse,id:&str,clause:&Clause,claims:&[&ClaimRecord])->Relation {
    let mut out=Relation::default();
    for (i,c) in claims.iter().enumerate(){
        let x=&c.claim;
        if x.predicate!=clause.predicate||x.whole_evidence.source!=id {continue}
        let rs=refs(c);
        // Reject structurally incompatible constraints before classifying a
        // relevant unresolved or unsupported candidate.
        if clause.slots.iter().zip(rs.iter()).any(|(s,r)|s.as_ref().is_some_and(|s|!possible(s,*r))) {continue}
        // No nonfactive, modal, negative, observation, or inferred claim
        // contributes to this positive passage-only relation.
        if !x.scope.is_empty()||x.modality!=Modality::Occurrence||x.polarity!=Polarity::Positive||
            x.commitment!=Commitment::PassageClaimOnly||!local_references(d,id,c) {
            out.unsupported.push(i);continue
        }
        let mut b=Bindings::new();
        let mut no=false;
        for (slot,r) in clause.slots.iter().zip(rs.iter()) {
            if let Some(Slot::Var(v))=slot {
                if let Some(e)=r.and_then(|r|r.resolved()) {
                    if b.insert(v.clone(),e).is_some_and(|old|old!=e){no=true;break;}
                }
            }
        }
        if no {continue}
        // Conservative: require all represented participants resolved, not
        // only selected roles. Open references never become proof bindings.
        if rs.iter().flatten().any(|r|r.resolved().is_none()) {out.unresolved.push(i);continue}
        out.rows.push(Candidate{binding:b,claim:i});
    }
    out
}
fn merge(a:&Bindings,b:&Bindings)->Option<Bindings>{
    let mut out=a.clone();
    for (v,e) in b {
        if out.get(v).is_some_and(|old|old!=e){return None}
        out.insert(v.clone(),*e);
    }
    Some(out)
}
fn span(d:&Discourse,id:&str,s:&Span)->Res<Value>{
    if s.source!=id{return Err("nonlocal proof evidence".into())}
    Ok(json!({"source":s.source,"start_byte":s.start,"end_byte":s.end,"text":d.surface(s)?}))
}
fn witness(d:&Discourse,id:&str,c:&ClaimRecord)->Res<Value>{
    let x=&c.claim;
    let mut roles=serde_json::Map::new();
    for (role,r) in ["agent","theme","recipient"].into_iter().zip(refs(c)) {
        if let Some(r)=r {
            let grounds=r.grounds.iter().map(|s|span(d,id,s)).collect::<Res<Vec<_>>>()?;
            roles.insert(role.into(),json!({
                "entity":r.resolved().map(|e|entity_key(id,e)),
                "mention":span(d,id,&r.mention)?,"grounds":grounds,
            }));
        }
    }
    Ok(json!({"claim_id":claim_key(id,c),"predicate":x.predicate,
        "predicate_evidence":span(d,id,&x.predicate_evidence)?,
        "whole_evidence":span(d,id,&x.whole_evidence)?,
        "roles":roles,"commitment":"passage_claim_only","polarity":"positive",
        "scope_depth":0,"world_commitment":false}))
}
pub(super) fn deduction(d:&Discourse,id:&str,q:Value,source_rejections:usize)->Res<Value>{
    let plan=compile(d,id,q)?;
    let claims:Vec<_>=d.claims().collect();
    let relations:Vec<_>=plan.clauses.iter().map(|p|relation(d,id,p,&claims)).collect();
    let diagnostics:Vec<_>=relations.iter().enumerate().map(|(i,r)|json!({
        "clause":i,"predicate":plan.clauses[i].predicate,"resolved_matches":r.rows.len(),
        "open_reference_candidates":r.unresolved.iter().map(|j|claim_key(id,claims[*j])).collect::<Vec<_>>(),
        "excluded_scope_polarity_modality_or_nonlocal_candidates":r.unsupported.iter().map(|j|claim_key(id,claims[*j])).collect::<Vec<_>>()
    })).collect();
    let unresolved=relations.iter().any(|r|!r.unresolved.is_empty());
    let unsupported=relations.iter().any(|r|!r.unsupported.is_empty());
    let potentially_each=relations.iter().all(|r|!r.rows.is_empty()||!r.unresolved.is_empty()||!r.unsupported.is_empty());
    let incomplete=unresolved||unsupported||source_rejections>0;
    let mut proofs=vec![Proof{binding:Bindings::new(),claims:vec![]}];
    let mut steps=0usize;
    let mut budget=false;
    for relation in &relations {
        let mut next=Vec::new();
        'outer: for a in &proofs {
            for b in &relation.rows {
                steps+=1;
                if steps>MAX_STEPS {budget=true;break 'outer}
                if plan.distinct_claims&&a.claims.contains(&b.claim){continue}
                if let Some(binding)=merge(&a.binding,&b.binding) {
                    let mut cs=a.claims.clone();cs.push(b.claim);
                    next.push(Proof{binding,claims:cs});
                    if next.len()>MAX_PROOFS{budget=true;break 'outer}
                }
            }
        }
        if budget {break}
        proofs=next;
        if proofs.is_empty(){break}
    }
    let status=if budget{"unknown_resource_limit"}else if !proofs.is_empty(){"supported_by_passage"}
        else if unresolved&&potentially_each{"ambiguous_reference"}else{"unknown"};
    // No incomplete proof is emitted when a resource budget was exceeded.
    let mut answers=Vec::new();
    if !budget {
        for p in &proofs {
            let selected:BTreeMap<_,_>=plan.select.iter().map(|v|(v.clone(),entity_key(id,p.binding[v]))).collect();
            let bindings:BTreeMap<_,_>=p.binding.iter().map(|(v,e)|(v.clone(),entity_key(id,*e))).collect();
            let evidence=p.claims.iter().enumerate().map(|(i,j)|{
                let mut e=witness(d,id,claims[*j])?;e["clause"]=json!(i);Ok(e)
            }).collect::<Res<Vec<_>>>()?;
            answers.push(json!({"selected":selected,"bindings":bindings,"evidence":evidence}));
        }
    }
    Ok(json!({"status":status,"query_kind":"typed_positive_conjunctive_deduction_not_raw_english",
              "answers":answers,"diagnostics":diagnostics,"source_rejections":source_rejections,
              "complete_relative_to_parsed_positive_graph":!incomplete&&!budget,
              "distinct_claims_required":plan.distinct_claims,"join_steps":steps,
              "world_commitment":false,
              "note":"Conjunction only; each proof binds explicit resolved document-local participant IDs. No temporal, causal, transitive, negative or global identity inference. Unknown never entails contradiction. Multiple proofs are alternatives, not singular witnesses."}))
}
impl Store {
    pub fn discourse_deduce(&self,id:&str,query:Value)->Res<Value>{
        let built=self.discourse_cold(id)?;
        let rejected=built.snapshot["rejections"].as_array().ok_or("invalid discourse rejection list")?.len();
        deduction(&built.discourse,id,query,rejected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::discourse::{Claim,SourceKind};
    use std::path::PathBuf;
    fn s(text:&str,source:&str,needle:&str,start:usize)->Span {
        let a=start+text[start..].find(needle).unwrap();
        Span{source:source.into(),start:a,end:a+needle.len()}
    }
    fn claim(pred:&str,agent:Reference<EntityId>,theme:Reference<EntityId>,predicate:Span,whole:Span)->Claim{
        Claim{predicate:pred.into(),agent:Some(agent),theme:Some(theme),recipient:None,event_time:None,planned_for:None,
            polarity:Polarity::Positive,modality:Modality::Occurrence,scope:vec![],predicate_evidence:predicate,
            whole_evidence:whole,commitment:Commitment::PassageClaimOnly}
    }
    // This is a deliberately supplied TYPE/REFERENCE fixture, not raw-English
    // parsing and not independent language data.
    fn typed_chain()->Discourse {
        let t="Mira sees Léna. Léna visits Otto.";
        let mut d=Discourse::default();d.add_source("doc",t,SourceKind::Passage).unwrap();
        let m=s(t,"doc","Mira",0);let l=s(t,"doc","Léna",0);
        let l2=s(t,"doc","Léna",l.end);let o=s(t,"doc","Otto",l2.end);
        let mi=d.introduce_entity("Mira",BTreeSet::new(),m.clone()).unwrap();
        let le=d.introduce_entity("Léna",BTreeSet::new(),l.clone()).unwrap();
        let ot=d.introduce_entity("Otto",BTreeSet::new(),o.clone()).unwrap();
        let r=|d:&Discourse,e,mention:Span,ground:Span|d.entity_reference(BTreeSet::from([e]),true,mention,vec![ground]).unwrap();
        let first=claim("see",r(&d,mi,m.clone(),m.clone()),r(&d,le,l.clone(),l.clone()),s(t,"doc","sees",0),Span{source:"doc".into(),start:0,end:l.end+1});
        d.record_claim(first).unwrap();
        let second=claim("visit",r(&d,le,l2.clone(),l),r(&d,ot,o.clone(),o),s(t,"doc","visits",l2.end),Span{source:"doc".into(),start:l2.start,end:t.len()});
        d.record_claim(second).unwrap();
        d
    }
    fn chain_query()->Value{json!({"clauses":[{"predicate":"see","agent":{"var":"a"},"theme":{"var":"b"}},
        {"predicate":"visit","agent":{"var":"b"},"theme":{"var":"c"}}],"select":["a","c"],"distinct_claims":true})}
    #[test]fn typed_chain_join_and_evidence(){
        let d=typed_chain();let a=deduction(&d,"doc",chain_query(),0).unwrap();
        assert_eq!(a["status"],"supported_by_passage");
        assert_eq!(a["answers"].as_array().unwrap().len(),1);
        assert_eq!(a["answers"][0]["selected"]["a"],"discourse:doc:entity:0");
        assert_eq!(a["answers"][0]["selected"]["c"],"discourse:doc:entity:2");
        assert_eq!(a["answers"][0]["evidence"][1]["roles"]["agent"]["mention"]["text"],"Léna");
        assert_eq!(a["world_commitment"],false);
    }
    #[test]fn exact_keys_and_failed_join(){
        let d=typed_chain();let bad=json!({"clauses":[{"predicate":"see","agent":{"entity":"discourse:other:entity:0"}}]});
        assert!(deduction(&d,"doc",bad,0).is_err());
        let reversed=json!({"clauses":[{"predicate":"see","agent":{"var":"a"}},{"predicate":"visit","agent":{"var":"a"}}],"select":["a"]});
        assert_eq!(deduction(&d,"doc",reversed,0).unwrap()["status"],"unknown");
    }
    #[test]fn no_unbound_projection_or_repeat_claim(){
        let d=typed_chain();
        assert!(deduction(&d,"doc",json!({"clauses":[{"predicate":"see"}],"select":["x"]}),0).is_err());
        assert_eq!(deduction(&d,"doc",json!({"clauses":[{"predicate":"see"},{"predicate":"see"}],"distinct_claims":true}),0).unwrap()["status"],"unknown");
    }
    #[test]fn negative_scoped_and_open_references_never_prove_positive_conjunction(){
        use super::super::discourse::{Attitude,ScopeFrame};
        let t="Mira did not see Léna. Mira said Léna visited Otto. Léna helped them.";
        let mut d=Discourse::default();d.add_source("doc",t,SourceKind::Passage).unwrap();
        let m=s(t,"doc","Mira",0);let l=s(t,"doc","Léna",0);
        let m2=s(t,"doc","Mira",l.end);let l2=s(t,"doc","Léna",m2.end);
        let o=s(t,"doc","Otto",l2.end);let l3=s(t,"doc","Léna",o.end);let them=s(t,"doc","them",l3.end);
        let mi=d.introduce_entity("Mira",BTreeSet::new(),m.clone()).unwrap();
        let le=d.introduce_entity("Léna",BTreeSet::new(),l.clone()).unwrap();
        let ot=d.introduce_entity("Otto",BTreeSet::new(),o.clone()).unwrap();
        let r=|d:&Discourse,e,mention:Span,ground:Span|d.entity_reference(BTreeSet::from([e]),true,mention,vec![ground]).unwrap();
        let mut negative=claim("see",r(&d,mi,m.clone(),m.clone()),r(&d,le,l.clone(),l.clone()),
            s(t,"doc","see",0),Span{source:"doc".into(),start:0,end:l.end+1});
        negative.polarity=Polarity::Negative;d.record_claim(negative).unwrap();
        let mut attributed=claim("visit",r(&d,le,l2.clone(),l.clone()),r(&d,ot,o.clone(),o.clone()),
            s(t,"doc","visited",l2.end),Span{source:"doc".into(),start:m2.start,end:o.end+1});
        attributed.scope.push(ScopeFrame{attitude:Attitude::Said,speaker:Some(r(&d,mi,m2.clone(),m.clone())),
            utterance_time:None,evidence:s(t,"doc","said",m2.end)});
        d.record_claim(attributed).unwrap();
        let open=d.entity_reference(BTreeSet::from([mi,ot]),false,them.clone(),vec![m,o]).unwrap();
        let help=claim("help",r(&d,le,l3.clone(),l),open,s(t,"doc","helped",l3.end),
            Span{source:"doc".into(),start:l3.start,end:t.len()});
        d.record_claim(help).unwrap();
        for p in ["see","visit"]{
            let a=deduction(&d,"doc",json!({"clauses":[{"predicate":p,"theme":{"var":"x"}}],"select":["x"]}),0).unwrap();
            assert_eq!(a["status"],"unknown");assert!(a["answers"].as_array().unwrap().is_empty());
        }
        let a=deduction(&d,"doc",json!({"clauses":[{"predicate":"help","theme":{"var":"x"}}],"select":["x"]}),0).unwrap();
        assert_eq!(a["status"],"ambiguous_reference");assert!(a["answers"].as_array().unwrap().is_empty());
    }
    #[test]fn actual_persisted_grafeo_replay_development(){
        // Real test runs only on a CLOSED disposable copy with all existing
        // priors registered. Never open production or a held-out evaluation DB.
        let Some(p)=std::env::var_os("IDEA_A9_DEDUCTION_SMOKE_DB")else{
            eprintln!("disposable registered development DB not supplied; persisted smoke not run");return
        };
        let path=PathBuf::from(p);
        let mut store=Store::open(&path).unwrap();
        store.discourse_observe_a7b("a9-authored-disjoint",vec!["Néva helped Oril.".into(),"Télin helped Mivaro.".into()]).unwrap();
        store.discourse_observe_a7b("a9-authored-open",vec!["Néva helped Oril.".into(),"Oril helped Mivaro.".into()]).unwrap();
        let q=json!({"clauses":[{"predicate":"help","agent":{"entity":"discourse:a9-authored-disjoint:entity:0"},"theme":{"var":"x"}},
            {"predicate":"help","agent":{"entity":"discourse:a9-authored-disjoint:entity:2"},"theme":{"var":"y"}}],
            "select":["x","y"],"distinct_claims":true});
        let a=store.discourse_deduce("a9-authored-disjoint",q.clone()).unwrap();
        assert_eq!(a["status"],"supported_by_passage","{}",a);
        assert_eq!(a["answers"].as_array().unwrap().len(),1);
        let bad=json!({"clauses":[{"predicate":"help","theme":{"var":"x"}},{"predicate":"help","agent":{"var":"x"}}],"distinct_claims":true});
        let u=store.discourse_deduce("a9-authored-open",bad.clone()).unwrap();
        assert!(matches!(u["status"].as_str(),Some("ambiguous_reference"|"unknown")),"{}",u);
        assert_eq!(u["answers"].as_array().unwrap().len(),0);
        store.close().unwrap();
        let store=Store::open(&path).unwrap();
        assert_eq!(a,store.discourse_deduce("a9-authored-disjoint",q).unwrap());
        assert_eq!(u,store.discourse_deduce("a9-authored-open",bad).unwrap());
        store.close().unwrap();
    }
}
