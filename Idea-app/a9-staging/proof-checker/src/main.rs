//! Independent witness checker for IDEA's bounded positive conjunctive queries.
//! It does not import the query compiler or deduction implementation. It checks
//! each presented proof against a cold-verified persisted document snapshot.
//! It cannot establish completeness, external truth, or raw-English meaning.
use research_engine::idea::{Res,Store};
use serde_json::{Value,json};
use sha2::{Sha256,Digest};
use std::collections::{BTreeMap,BTreeSet};
use std::{fs,path::Path};
fn str_field<'a>(v:&'a Value,k:&str)->Res<&'a str>{v[k].as_str().ok_or_else(||format!("missing text {k}").into())}
fn arr<'a>(v:&'a Value,k:&str)->Res<&'a Vec<Value>>{v[k].as_array().ok_or_else(||format!("missing array {k}").into())}
fn num(v:&Value,k:&str)->Res<u64>{v[k].as_u64().ok_or_else(||format!("missing number {k}").into())}
fn digest(v:&Value)->Res<String>{Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(v)?)))}
fn key(id:&str,typ:&str,n:u64)->String{format!("discourse:{id}:{typ}:{n}")}
fn checked_span(source:&str,id:&str,s:&Value)->Res<Value>{
    let lo:usize=num(s,"start_byte")?.try_into()?;let hi:usize=num(s,"end_byte")?.try_into()?;
    if s["source"]!=id||lo>=hi{return Err("invalid source or empty span".into())}
    let text=source.get(lo..hi).ok_or("span not an exact UTF-8 byte slice")?;
    Ok(json!({"source":id,"start_byte":lo,"end_byte":hi,"text":text}))
}
fn validate_query(query:&Value)->Res<(&Vec<Value>,BTreeSet<String>,Vec<String>,bool)>{
    let q=query.as_object().ok_or("query object required")?;
    if q.keys().any(|k|!matches!(k.as_str(),"clauses"|"select"|"distinct_claims")){return Err("unexpected query field".into())}
    let cs=arr(query,"clauses")?;
    if cs.is_empty()||cs.len()>8{return Err("clause budget".into())}
    let mut vars=BTreeSet::new();
    for c in cs{
        let ob=c.as_object().ok_or("clause object")?;
        if ob.keys().any(|k|!matches!(k.as_str(),"predicate"|"agent"|"theme"|"recipient")){return Err("unexpected clause field".into())}
        let p=str_field(c,"predicate")?;
        if p.is_empty()||p.len()>128||p.chars().any(|x|x.is_control()||x.is_whitespace()){return Err("invalid predicate".into())}
        for role in ["agent","theme","recipient"]{
            let term=&c[role];if term.is_null(){continue}
            let t=term.as_object().ok_or("term object expected")?;
            if t.len()!=1{return Err("term must be one variable or entity".into())}
            if let Some(v)=t.get("var"){
                let v=v.as_str().ok_or("var string")?;
                if v.is_empty()||v.len()>64||!v.as_bytes()[0].is_ascii_alphabetic()||!v.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return Err("invalid var".into())}
                vars.insert(v.into());
            }else if !t.get("entity").is_some_and(Value::is_string){return Err("invalid exact entity".into())}
        }
    }
    if vars.len()>16{return Err("variable budget".into())}
    let select:Vec<String>=if q.contains_key("select"){serde_json::from_value(query["select"].clone())?}else{vec![]};
    if select.iter().any(|v|!vars.contains(v))||select.iter().collect::<BTreeSet<_>>().len()!=select.len(){return Err("invalid projection".into())}
    let distinct=if q.contains_key("distinct_claims"){query["distinct_claims"].as_bool().ok_or("distinct_claims bool")?}else{false};
    Ok((cs,vars,select,distinct))
}
fn check(snapshot:&Value,id:&str,query:&Value,result:&Value)->Res<Value>{
    let (clauses,vars,select,distinct)=validate_query(query)?;
    if snapshot["source"]["id"]!=id||snapshot["world_commitment"]!=false||result["world_commitment"]!=false||result["query_kind"]!="typed_positive_conjunctive_deduction_not_raw_english"{return Err("scope or result schema mismatch".into())}
    let text=str_field(&snapshot["source"],"text")?;
    let mut entities=BTreeSet::new();
    for e in arr(snapshot,"entities")?{
        if e["introduced"]["source"]!=id||!entities.insert(key(id,"entity",num(e,"entity_id")?)){return Err("nonlocal or duplicate entity".into())}
        checked_span(text,id,&e["introduced"])?;
    }
    let mut claims=BTreeMap::new();
    for c in arr(snapshot,"claims")?{
        if claims.insert(key(id,"claim",num(c,"claim_id")?),c).is_some(){return Err("duplicate claim".into())}
    }
    let answers=arr(result,"answers")?;
    let status=str_field(result,"status")?;
    if !matches!(status,"supported_by_passage"|"unknown"|"ambiguous_reference"|"unknown_resource_limit"){return Err("unsupported result status".into())}
    if (status=="supported_by_passage")!=(!answers.is_empty()) || answers.len()>1024{return Err("unsupported positive result or answer budget".into())}
    for answer in answers{
        let evidence=arr(answer,"evidence")?;
        if evidence.len()!=clauses.len(){return Err("missing or extra clause evidence".into())}
        let mut bound=BTreeMap::<String,String>::new();
        let mut used=BTreeSet::new();
        for (i,(clause,w)) in clauses.iter().zip(evidence).enumerate(){
            if num(w,"clause")?!=i as u64{return Err("misordered clause receipt".into())}
            let cid=str_field(w,"claim_id")?;
            if distinct&&!used.insert(cid){return Err("same claim reused where distinct required".into())}
            let c=*claims.get(cid).ok_or("receipt claim absent from cold graph")?;
            if c["predicate"]!=clause["predicate"]||w["predicate"]!=c["predicate"]||
                c["commitment"]!="passage_claim_only"||c["polarity"]!="positive"||c["modality"]!="occurrence"||
                !arr(c,"scope")?.is_empty()||w["commitment"]!="passage_claim_only"||w["polarity"]!="positive"||
                w["scope_depth"]!=0||w["world_commitment"]!=false{return Err("predicate, modal, scope or polarity mismatch".into())}
            for k in ["whole_evidence","predicate_evidence"]{if w[k]!=checked_span(text,id,&c[k])?{return Err("witness byte span mismatch".into())}}
            let mut observed=BTreeMap::new();
            for role in ["agent","theme","recipient"]{
                let r=&c[role];let term=&clause[role];
                if r.is_null(){if !term.is_null(){return Err("required role absent".into())}continue}
                let e=key(id,"entity",num(r,"resolved")?);
                let choices=arr(r,"candidates")?;
                if r["exhaustive"]!=true||choices.len()!=1||choices[0].as_u64()!=r["resolved"].as_u64()||!entities.contains(&e){return Err("unresolved or nonlocal reference receipt".into())}
                let grounds=arr(r,"grounds")?.iter().map(|g|checked_span(text,id,g)).collect::<Res<Vec<_>>>()?;
                observed.insert(role,json!({"entity":e,"mention":checked_span(text,id,&r["mention"])?,"grounds":grounds}));
                if let Some(v)=term["var"].as_str(){
                    if bound.insert(v.into(),e.clone()).is_some_and(|x|x!=e){return Err("inconsistent variable join".into())}
                }else if !term.is_null()&&term["entity"]!=e{return Err("exact query entity mismatched".into())}
            }
            if w["roles"]!=serde_json::to_value(observed)?{return Err("role or source evidence receipt mismatch".into())}
        }
        if bound.keys().cloned().collect::<BTreeSet<_>>()!=vars||answer["bindings"]!=serde_json::to_value(&bound)?{return Err("binding certificate mismatch".into())}
        let projected:BTreeMap<_,_>=select.iter().map(|v|(v,bound.get(v).expect("validated bound variable"))).collect();
        if answer["selected"]!=serde_json::to_value(projected)?{return Err("projection mismatch".into())}
    }
    Ok(json!({"verified_positive_witnesses":answers.len(),"source_snapshot_sha256":digest(snapshot)?,"query_sha256":digest(query)?,"result_sha256":digest(result)?,"verification":"positive proof soundness against exact cold document graph only","completeness_verified":false,"world_truth_verified":false,"abstention_verified_as_correct":false}))
}
fn read(p:&str)->Res<Value>{Ok(serde_json::from_slice(&fs::read(p)?)?)}
fn main()->Res<()>{
    let a:Vec<_>=std::env::args().skip(1).collect();
    if a.len()!=4{return Err("usage: idea-deduction-proof-checker DB DOC_ID QUERY_JSON RESULT_JSON".into())}
    let store=Store::open(Path::new(&a[0]))?;
    let snapshot=store.discourse_view(&a[1])?;
    let report=check(&snapshot,&a[1],&read(&a[2])?,&read(&a[3])?)?;
    store.close()?;println!("{}",serde_json::to_string_pretty(&report)?);Ok(())
}
