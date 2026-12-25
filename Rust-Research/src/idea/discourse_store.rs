//! A7 bounded discourse persistence. Real learned chart produces candidate
//! passages; exact source offsets and actual role/reference edges are retained.
//! Typed queries are deliberately separate from unrestricted English parsing.
use super::{Book,Res,Store,rec,sha,valid_id};
use super::discourse::{EntityId,Modality,Outcome,Polarity,Query,Slot,TimeSlot,Witness,Evidence};
use super::discourse_adapter::{BuiltDiscourse,build_discourse};
use serde::Deserialize;
use serde_json::{Value,json};
use std::collections::BTreeMap;

fn row_id(v:&Value,k:&str)->Res<u64>{v[k].as_u64().ok_or_else(||format!("invalid {k}").into())}
fn records(id:&str,sentences:&[String],snapshot:&Value,chart_registered:bool)->Res<Book>{
    let key=format!("discourse:{id}");let mut b=Book::new();
    let mut source=vec![];if chart_registered{source.push(("GRAMMAR_SOURCE","source:phase33-chart"));}
    b.insert(key.clone(),rec("IdeaDiscourseSource",json!({"source":snapshot["source"],"sentences":sentences,"schema":snapshot["schema"],"snapshot_digest":sha(snapshot)?,"world_commitment":false}),&source));
    let mut claim_sentence=BTreeMap::<u64,String>::new();
    for o in snapshot["observations"].as_array().ok_or("missing discourse observations")? {
        let sk=format!("{key}:sentence:{}",row_id(o,"sentence_index")?);
        if o["claim"].is_object(){if claim_sentence.insert(row_id(&o["claim"],"claim_id")?,sk.clone()).is_some(){return Err("duplicate claim source".into())}}
        b.insert(sk,rec("IdeaDiscourseSentence",o.clone(),&[("PASSAGE",&key)]));
    }
    for e in snapshot["entities"].as_array().ok_or("missing discourse entities")? {
        b.insert(format!("{key}:entity:{}",row_id(e,"entity_id")?),rec("IdeaDiscourseEntity",e.clone(),&[("PASSAGE",&key)]));
    }
    for c in snapshot["claims"].as_array().ok_or("missing discourse claims")? {
        let cid=row_id(c,"claim_id")?;let k=format!("{key}:claim:{cid}");
        let mut refs=vec![("PASSAGE".to_owned(),key.clone()),("SENTENCE".to_owned(),claim_sentence.remove(&cid).ok_or("claim lacks source sentence")?)];
        for role in ["agent","theme","recipient"] {
            let r=&c[role];if r.is_null(){continue}
            let role_upper=role.to_uppercase();
            // The graph edge either records a resolved role, or explicitly
            // identifies a candidate, never conflating them.
            let resolved=r["resolved"].as_u64();
            let candidates=r["candidates"].as_array().ok_or("reference candidates")?;
            for candidate in candidates{
                let entity=candidate.as_u64().ok_or("entity ID")?;
                let rel=if resolved==Some(entity){role_upper.clone()}else{format!("{role_upper}_CANDIDATE_{entity}")};
                refs.push((rel,format!("{key}:entity:{entity}")));
            }
        }
        let refs:Vec<_>=refs.iter().map(|(r,t)|(r.as_str(),t.as_str())).collect();
        b.insert(k,rec("IdeaDiscourseClaim",c.clone(),&refs));
    }
    if !claim_sentence.is_empty(){return Err("unlinked discourse claim".into())}
    Ok(b)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TypedQuery { predicate:String,#[serde(default)] agent:Option<Value>,#[serde(default)] theme:Option<Value>,#[serde(default)] recipient:Option<Value> }
fn slot(v:Option<Value>)->Res<Slot<EntityId>>{
    Ok(match v{
        None|Some(Value::Null)=>Slot::Any,
        Some(Value::String(s)) if s=="any"=>Slot::Any,
        Some(Value::String(s)) if s=="bind"=>Slot::Bind,
        Some(v) if v.as_u64().is_some()=>Slot::Exact(EntityId(v.as_u64().unwrap())),
        _=>return Err("typed reference slot requires entity ID, any, or bind".into())
    })
}
fn span(s:&super::discourse::Span)->Value{json!({"source":s.source,"start_byte":s.start,"end_byte":s.end})}
fn evidence(e:&Evidence)->Value{
    json!({"claim_id":e.claim.0,"whole":span(&e.whole),"predicate":span(&e.predicate),"role_mentions":e.role_mentions.iter().map(span).collect::<Vec<_>>(),
           "scope_frames":e.scope.len(),"commitment":format!("{:?}",e.commitment),"polarity":format!("{:?}",e.polarity)})
}
impl Store{
    pub fn discourse_observe(&mut self,id:&str,sentences:Vec<String>)->Res<Value>{
        valid_id(id)?;
        if sentences.is_empty()||sentences.len()>256||sentences.iter().any(|s|s.is_empty()||s.len()>8192){return Err("discourse input size".into())}
        let charts=sentences.iter().map(|s|self.chart_parse(s)).collect::<Res<Vec<_>>>()?;
        let built=build_discourse(id,&sentences,&charts)?;
        let b=records(id,&sentences,&built.snapshot,self.book.contains_key("source:phase33-chart"))?;
        let n=self.append(b)?;
        Ok(json!({"records_appended":n,"snapshot":built.snapshot}))
    }
    fn discourse_cold(&self,id:&str)->Res<BuiltDiscourse>{
        valid_id(id)?;let key=format!("discourse:{id}");let p=self.book.get(&key).ok_or("unknown discourse document")?;
        if p.kind!="IdeaDiscourseSource"{return Err("wrong discourse source kind".into())}
        let sentences:Vec<String>=serde_json::from_value(p.value["sentences"].clone())?;
        let mut charts=Vec::new();
        for n in 0..sentences.len(){
            let r=self.book.get(&format!("{key}:sentence:{n}")).ok_or("missing source sentence")?;
            if r.kind!="IdeaDiscourseSentence"||row_id(&r.value,"sentence_index")?!=n as u64{return Err("discourse sentence mismatch".into())}
            charts.push(r.value["chart_candidate"].clone());
        }
        let built=build_discourse(id,&sentences,&charts)?;
        let expected=records(id,&sentences,&built.snapshot,p.links.contains_key("GRAMMAR_SOURCE"))?;
        let prefix=format!("{key}:");
        let actual:Book=self.book.iter().filter(|(k,_)|**k==key||k.starts_with(&prefix)).map(|(k,v)|(k.clone(),v.clone())).collect();
        if expected!=actual{return Err("cold discourse graph mismatch".into())}
        Ok(built)
    }
    pub fn discourse_view(&self,id:&str)->Res<Value>{Ok(self.discourse_cold(id)?.snapshot)}
    pub fn discourse_query(&self,id:&str,request:Value)->Res<Value>{
        let q:TypedQuery=serde_json::from_value(request)?;
        if q.predicate.is_empty()||q.predicate.len()>128{return Err("invalid query predicate".into())}
        let built=self.discourse_cold(id)?;
        let agent=slot(q.agent)?;let theme=slot(q.theme)?;let recipient=slot(q.recipient)?;
        for role in [agent,theme,recipient] {if let Slot::Exact(id)=role{if !built.discourse.entities().any(|e|e.id==id){return Err("unknown typed query entity".into())}}}
        let result=built.discourse.query(&Query{predicate:q.predicate,agent,theme,recipient,time:TimeSlot::Event(Slot::Any),polarity:Polarity::Positive,modality:Modality::Occurrence,scope:vec![],source:Some(id.into())});
        let status=match result.outcome{Outcome::SupportedClaim=>"supported_by_passage",Outcome::ContradictedByClaim=>"contradicted_by_passage",Outcome::ConflictingClaims=>"conflicting_passage_claims",Outcome::AmbiguousReference=>"ambiguous_reference",Outcome::MissingEvidence=>"missing_evidence",Outcome::UnsupportedQuery=>"unsupported_query"};
        let witness=result.witness.as_ref().map(|w|match w{Witness::Agent(i)=>json!({"role":"agent","entity_id":i.0}),Witness::Theme(i)=>json!({"role":"theme","entity_id":i.0}),Witness::Recipient(i)=>json!({"role":"recipient","entity_id":i.0}),Witness::EventTime(i)=>json!({"role":"event_time","time_id":i.0}),Witness::PlannedFor(i)=>json!({"role":"planned_for","time_id":i.0})});
        Ok(json!({"status":status,"query_kind":"typed_event_query_not_raw_english","witness":witness,"supported":result.supported.iter().map(evidence).collect::<Vec<_>>(),"contradicted":result.contradicted.iter().map(evidence).collect::<Vec<_>>(),"unresolved":result.unresolved.iter().map(evidence).collect::<Vec<_>>(),"world_commitment":false}))
    }
}
