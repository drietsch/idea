//! A13b: bounded hypothetical named-reference execution per retained graph.
//! Exact alias spelling proposes an open local identity, never confirms it.
//! No global union or final answer, no completeness beyond known local alias
//! census, and no caller-supplied chart or hypothetical entity route.
use super::{compile_retained,executions,sha,BuiltDiscourse,Res,Store};
use super::super::compile_hypothetical;
use serde_json::{json,Value};
use std::collections::BTreeSet;

const MAX_NAMED_ALTERNATIVES:usize=8;
const MAX_QUERY_PLANS:usize=64;

fn local_graph(chart:&Value,g:&Value)->Res<Value>{
    let mut local=chart.clone();
    for k in ["meaning_graph","root","root_lemma","extensional_projection","definite_presupposition_anchors"]{
        local[k]=g.get(k).ok_or("candidate graph field absent")?.clone();
    }
    local["status"]=json!("candidate");
    Ok(local)
}
fn exact<'a>(s:&'a str,v:&Value)->Res<&'a str>{
    let a:usize=v["start_byte"].as_u64().ok_or("missing alias byte start")?.try_into()?;
    let b:usize=v["end_byte"].as_u64().ok_or("missing alias byte end")?.try_into()?;
    if a>=b{return Err("invalid alias byte range".into())}
    s.get(a..b).ok_or_else(||"invalid alias UTF8 slice".into())
}
/// Verify the known local census independently rather than trusting compiler
/// candidate count or alias text. Exact source occurrence is provenance only;
/// an unobserved referent remains possible.
fn verify_census(snapshot:&Value,id:&str,question:&str,deferred:&Value)->Res<Value>{
    if snapshot["source"]["id"]!=id||snapshot["world_commitment"]!=false||
       deferred["world_commitment"]!=false||
       !matches!(deferred["status"].as_str(),Some("reference_confirmation_required"|"missing_reference")){
        return Err("named census scope mismatch".into())
    }
    let g=&deferred["grounding"];
    let role=g["role"].as_str().ok_or("missing alias role")?;
    let wh=deferred["wh_role"].as_str().ok_or("missing answer role")?;
    if !matches!(role,"agent"|"theme"|"recipient")||!matches!(wh,"agent"|"theme"|"recipient")||role==wh||
       g["exhaustive"]!=false||g["requires_explicit_confirmation"]!=true||
       g.get("explicit_caller_choice").is_some()||g.get("hypothetical_local_choice").is_some(){
        return Err("named census must be deferred and open".into())
    }
    let mention=&g["question_mention"];
    let name=exact(question,mention)?;
    if mention["surface"].as_str()!=Some(name)||deferred["candidate_roles"][role]!=json!({"unconfirmed_name":name})||
       deferred["candidate_roles"][wh]!=json!({"var":"answer"}){
        return Err("named question token/role mismatch".into())
    }
    let source=snapshot["source"]["text"].as_str().ok_or("missing named census source")?;
    let mut expected=Vec::new();let mut entity_ids=BTreeSet::new();
    for e in snapshot["entities"].as_array().ok_or("missing alias entity census")?{
        let n=e["entity_id"].as_u64().ok_or("invalid alias entity ID")?;
        if !entity_ids.insert(n){return Err("duplicate alias entity ID".into())}
        let features=e["features"].as_array().ok_or("missing nominal features")?;
        if features.iter().any(|f|!f.is_string()){return Err("malformed nominal features".into())}
        if !features.is_empty(){continue}
        let mut grounds=Vec::new();
        for a in e["aliases"].as_array().ok_or("missing alias evidence")?{
            if a["text"].as_str()!=Some(name){continue}
            let ev=&a["evidence"];
            if ev["source"]!=id||exact(source,ev)?!=name{return Err("alias evidence source or text mismatch".into())}
            grounds.push(json!({"source":id,"start_byte":ev["start_byte"],"end_byte":ev["end_byte"],"text":name}));
        }
        if !grounds.is_empty(){
            expected.push(json!({"entity":format!("discourse:{id}:entity:{n}"),"grounds":grounds,
                "identity_resolved_by_question":false}));
        }
    }
    if g["candidates"]!=json!(expected)||
       (deferred["status"]=="missing_reference")!=expected.is_empty(){
        return Err("incomplete or forged known local named census".into())
    }
    Ok(json!({"known_local_alias_census_verified":true,"known_local_candidates":expected.len(),
        "question_mention":mention,"named_role":role,"candidate_census_sha256":sha(&expected)?,
        "source_snapshot_sha256":sha(snapshot)?,"question_sha256":sha(&question)?,
        "identity_confirmed":false,"referent_census_exhaustive":false,"world_commitment":false}))
}
fn plan_queries(c:&Value)->Res<Option<Vec<&Value>>>{
    let queries=match c["status"].as_str(){
        Some("typed_query_candidate")=>vec![&c["query"]],
        Some("typed_class_query_candidates"|"typed_multi_class_query_candidates")=>
            c["query_candidates"].as_array().ok_or("query candidate census")?.iter().map(|x|&x["query"]).collect(),
        Some("unknown_resource_limit")=>return Ok(None),
        _=>vec![],
    };
    Ok(Some(queries))
}
fn verify_binding(q:&Value,deferred:&Value,compiled:&Value,candidate:&Value)->Res<Value>{
    let role=deferred["grounding"]["role"].as_str().ok_or("missing alias role")?;
    let wh=deferred["wh_role"].as_str().ok_or("missing answer role")?;
    let key=candidate["entity"].as_str().ok_or("missing hypothesis key")?;
    let g=&compiled["grounding"];
    if compiled["world_commitment"]!=false||compiled["wh_role"]!=wh||
       compiled["wh_span"]!=deferred["wh_span"]||compiled["predicate_span"]!=deferred["predicate_span"]||
       compiled["chart_provenance"]!=deferred["chart_provenance"]||g["role"]!=role||
       g["hypothetical_local_choice"]!=key||g["identity_confirmed"]!=false||
       g["conditional_not_answer"]!=true||g["exhaustive"]!=false||
       g["requires_explicit_confirmation"]!=true||g.get("explicit_caller_choice").is_some()||
       g["question_mention"]!=deferred["grounding"]["question_mention"]||
       g["candidates"]!=deferred["grounding"]["candidates"]||
       !g["candidates"].as_array().ok_or("missing alias candidates")?.contains(candidate){
        return Err("named grounding branch not exact open candidate".into())
    }
    let cs=q["clauses"].as_array().ok_or("missing named query clauses")?;
    if cs.len()!=1||cs[0]["predicate"]!=deferred["predicate"]||cs[0][role]!=json!({"entity":key})||
       cs[0][wh]!=json!({"var":"answer"})||q["select"]!=json!(["answer"]){
        return Err("named query binding or projection mismatch".into())
    }
    // Preserve all other role constraints. For class-bearing branches the old
    // A9 verifier independently checks the exact positive class substitution.
    let roles=deferred["candidate_roles"].as_object().ok_or("missing deferred candidate roles")?;
    for (r,t) in roles{
        if r==role||r==wh{continue}
        let class=t["existential_class"].as_str().ok_or("named branch has unsupported role constraint")?;
        let e=cs[0][r]["entity"].as_str().ok_or("named branch dropped a typed role constraint")?;
        let cg=&compiled["class_grounding"];
        if compiled["status"]!="typed_class_query_candidates"||cg["role"]!=r.as_str()||cg["class"]!=class||
           cg["inventory_closed"]!=false||
           !compiled["query_candidates"].as_array().ok_or("missing class query candidates")?.iter()
           .any(|x|x["query"]==*q&&x["class_candidate"]["entity"]==e&&x["class_candidate"]["class"]==class){
            return Err("named branch altered the exact class constraint".into())
        }
    }
    if cs[0].as_object().ok_or("query clause object")?.keys().any(|k|k!="predicate"&&!roles.contains_key(k)){
        return Err("named branch added an ungrounded role".into())
    }
    Ok(json!({"exact_hypothetical_binding_verified":true,"named_role":role,"entity":key,
        "candidate_sha256":sha(candidate)?,"query_sha256":sha(q)?,
        "identity_confirmed":false,"world_commitment":false}))
}
/// Independently reconstruct every eligible positive local class substitution
/// (not just the proof-bearing rows). This checks a positive known inventory,
/// not a closed class domain. A tampered omission from BOTH emitted class
/// census and query list therefore cannot silently shrink the plan partition.
fn verify_plan_census(snapshot:&Value,id:&str,deferred:&Value,compiled:&Value,candidate:&Value)->Res<Value>{
    let role=deferred["grounding"]["role"].as_str().ok_or("missing alias role")?;
    let wh=deferred["wh_role"].as_str().ok_or("missing answer role")?;
    let key=candidate["entity"].as_str().ok_or("missing hypothesis key")?;
    let g=&compiled["grounding"];
    if snapshot["source"]["id"]!=id||snapshot["world_commitment"]!=false||
       compiled["world_commitment"]!=false||compiled["wh_role"]!=wh||
       compiled["wh_span"]!=deferred["wh_span"]||compiled["predicate_span"]!=deferred["predicate_span"]||
       compiled["chart_provenance"]!=deferred["chart_provenance"]||g["role"]!=role||
       g["hypothetical_local_choice"]!=key||g["identity_confirmed"]!=false||
       g["conditional_not_answer"]!=true||g["exhaustive"]!=false||
       g["requires_explicit_confirmation"]!=true||g.get("explicit_caller_choice").is_some()||
       g["question_mention"]!=deferred["grounding"]["question_mention"]||
       g["candidates"]!=deferred["grounding"]["candidates"]||
       !g["candidates"].as_array().ok_or("missing alias candidates")?.contains(candidate){
        return Err("named plan census is not grounded in the exact open candidate".into())
    }
    let pred=deferred["predicate"].as_str().ok_or("missing deferred predicate")?;
    let roles=deferred["candidate_roles"].as_object().ok_or("missing deferred roles")?;
    if roles[role]!=json!({"unconfirmed_name":g["question_mention"]["surface"]})||
       roles[wh]!=json!({"var":"answer"}) {return Err("deferred role census mismatch".into())}
    let mut clause=serde_json::Map::new();
    clause.insert("predicate".into(),json!(pred));
    clause.insert(role.into(),json!({"entity":key}));
    clause.insert(wh.into(),json!({"var":"answer"}));
    let extras=roles.iter().filter(|(r,_)|r.as_str()!=role&&r.as_str()!=wh).collect::<Vec<_>>();
    if extras.len()>1{return Err("named plan has unsupported extra role census".into())}
    let mut count=0usize;
    let mut expected_queries=Vec::new();
    let mut expected_classes=Vec::new();
    if let Some((r,t))=extras.first(){
        let class=t["existential_class"].as_str().ok_or("missing deferred class")?;
        if class.is_empty()||!matches!(r.as_str(),"agent"|"theme"|"recipient"){return Err("invalid deferred class scope".into())}
        let source=snapshot["source"]["text"].as_str().ok_or("missing exact class source")?;
        let negative=format!("!{class}");
        let mut unique=BTreeSet::new();
        for e in snapshot["entities"].as_array().ok_or("missing class entity census")?{
            let n=e["entity_id"].as_u64().ok_or("invalid class entity id")?;
            if !unique.insert(n){return Err("duplicate class entity id".into())}
            let fs=e["features"].as_array().ok_or("missing class features")?;
            if fs.iter().any(|f|!f.is_string()){return Err("malformed class features".into())}
            if !fs.iter().any(|f|f.as_str()==Some(class))||fs.iter().any(|f|f.as_str()==Some(negative.as_str())){continue}
            let ev=&e["introduced"];
            if ev["source"]!=id{return Err("nonlocal positive class evidence".into())}
            let surface=exact(source,ev)?;
            expected_classes.push(json!({"entity":format!("discourse:{id}:entity:{n}"),"class":class,
                "class_evidence":{"source":id,"start_byte":ev["start_byte"],"end_byte":ev["end_byte"],"text":surface},
                "feature_source":"persisted_passage_candidate","world_commitment":false}));
        }
        let cg=&compiled["class_grounding"];
        if cg["role"]!=r.as_str()||cg["class"]!=class||cg["inventory_closed"]!=false||
           cg["source"]!="positive typed features from the persisted passage graph"||
           cg["candidates"]!=json!(expected_classes){return Err("incomplete or forged positive class substitution census".into())}
        count=expected_classes.len();
        // Existing A9 single-class compiler bound, unchanged.
        let expected_status=if count==0{"unknown_class_membership"}else if count>32{"unknown_resource_limit"}else{"typed_class_query_candidates"};
        if compiled["status"]!=expected_status{return Err("class plan status/census mismatch".into())}
        if count==0||count>32{
            if !compiled["query_candidates"].is_null()||!compiled["query"].is_null(){return Err("non-executable class census emitted a query".into())}
        }else{
            for class_candidate in &expected_classes{
                let mut c=clause.clone();c.insert(r.to_string(),json!({"entity":class_candidate["entity"]}));
                expected_queries.push(json!({"class_candidate":class_candidate,
                   "query":{"clauses":[c],"select":["answer"]}}));
            }
            if compiled["query_candidates"]!=json!(expected_queries)||!compiled["query"].is_null(){
                return Err("incomplete, duplicate or forged class query plan census".into())
            }
        }
    }else{
        let q=json!({"clauses":[clause],"select":["answer"]});
        if compiled["status"]!="typed_query_candidate"||compiled["query"]!=q||
           !compiled["query_candidates"].is_null()||!compiled["class_grounding"].is_null(){
            return Err("named direct query plan census mismatch".into())
        }
        expected_queries.push(q);
    }
    Ok(json!({"known_local_positive_plan_census_verified":true,"known_positive_class_candidates":count,
        "typed_plans":expected_queries.len(),"candidate_sha256":sha(candidate)?,
        "known_positive_class_census_sha256":sha(&expected_classes)?,"exact_plan_census_sha256":sha(&expected_queries)?,
        "source_snapshot_sha256":sha(snapshot)?,"class_inventory_closed":false,"identity_confirmed":false,"world_commitment":false}))
}
/// Same immutable chart/discourse scope as A13. Plan all retained named
/// branches before performing any typed execution; caps never expose a prefix
/// of successful proofs as an answer. Missing candidates preserve abstention.
pub(in crate::idea) fn run_named(built:&BuiltDiscourse,id:&str,question:&str,chart:&Value)->Res<Value>{
    let mut report=compile_retained(question,id,chart,&built.snapshot,None)?;
    report["schema"]=json!("idea-a13b-named-conditional-question-v1");
    report["note"]=json!("All witnesses remain conditional on individual retained learned chart graphs and explicit hypothetical local alias choices. A known local census is not a closed referent domain or identity confirmation.");
    report["identity_confirmed"]=json!(false);
    report["referent_census_exhaustive"]=json!(false);
    let mut named_count=0usize;let mut plans=0usize;let mut budget=false;
    for row in report["retained_candidates"].as_array_mut().ok_or("retained candidate rows")?{
        row["hypothetical_references"]=json!([]);
        if matches!(row["compiler"]["status"].as_str(),Some("reference_confirmation_required"|"missing_reference")){
            let census=verify_census(&built.snapshot,id,question,&row["compiler"])?;
            let n:usize=census["known_local_candidates"].as_u64().ok_or("named count")?.try_into()?;
            named_count=named_count.checked_add(n).ok_or("named count overflow")?;
            row["named_reference_census_verification"]=census;
        }else{
            match plan_queries(&row["compiler"])?{
                Some(qs)=>plans=plans.checked_add(qs.len()).ok_or("plan overflow")?,
                None=>budget=true,
            }
        }
    }
    budget|=named_count>MAX_NAMED_ALTERNATIVES||plans>MAX_QUERY_PLANS;
    // Do not create any hypotheses for an excessive name census.
    if !budget{
        for row in report["retained_candidates"].as_array_mut().unwrap(){
            let deferred=&row["compiler"];
            if deferred["status"]!="reference_confirmation_required"{continue}
            let local=local_graph(chart,&row["retained_graph"])?;
            let mut hypotheses=Vec::new();
            for candidate in deferred["grounding"]["candidates"].as_array().ok_or("missing named candidates")?{
                let key=candidate["entity"].as_str().ok_or("missing named key")?;
                let compiled=compile_hypothetical(question,id,&local,&built.snapshot,key)?;
                let plan_census=verify_plan_census(&built.snapshot,id,deferred,&compiled,candidate)?;
                let mut binding_receipts=Vec::new();
                match plan_queries(&compiled)?{
                    Some(qs)=>{
                        plans=plans.checked_add(qs.len()).ok_or("plan overflow")?;
                        for q in qs{binding_receipts.push(verify_binding(q,deferred,&compiled,candidate)?);}
                    }
                    None=>budget=true,
                }
                hypotheses.push(json!({"hypothetical_reference":candidate,"compiler":compiled,
                    "identity_confirmed":false,"referent_census_exhaustive":false,
                    "conditional_not_answer":true,"exact_binding_verifications":binding_receipts,
                    "exact_named_plan_census_verification":plan_census,"executions":[]}));
            }
            row["hypothetical_references"]=json!(hypotheses);
        }
    }
    budget|=plans>MAX_QUERY_PLANS;
    let mut steps=0;let mut witnesses=0;
    if !budget{
        'graphs:for row in report["retained_candidates"].as_array_mut().unwrap(){
            match executions(&row["compiler"],built,id,&mut steps,&mut witnesses)?{
                Some(es)=>row["executions"]=json!(es),None=>{budget=true;break}
            }
            for h in row["hypothetical_references"].as_array_mut().unwrap(){
                match executions(&h["compiler"],built,id,&mut steps,&mut witnesses)?{
                    Some(es)=>h["executions"]=json!(es),None=>{budget=true;break 'graphs}
                }
            }
        }
    }
    if budget{
        for row in report["retained_candidates"].as_array_mut().unwrap(){
            row["executions"]=json!([]);
            for h in row["hypothetical_references"].as_array_mut().unwrap(){h["executions"]=json!([]);}
        }
        report["status"]=json!("unknown_resource_limit");
        report["reason"]=json!("named_conditional_execution_budget");
    }
    report["known_local_named_alternatives"]=json!(named_count);
    report["typed_plans_counted"]=json!(plans);
    report["named_hypotheses_planned_without_resource_refusal"]=json!(!budget&&report["status"]=="conditional_candidates_only");
    report["source_snapshot_sha256"]=json!(sha(&built.snapshot)?);
    report["chart_receipt_sha256"]=json!(sha(chart)?);
    report["join_steps"]=json!(steps);
    report["positive_witnesses_emitted"]=json!(if budget{0}else{witnesses});
    report["receipt_sha256"]=json!(sha(&report)?);
    Ok(report)
}
impl Store{
    /// A13b is additive: the existing confirmed-choice A13 command and its
    /// receipts remain unchanged. Caller supplies only local document ID/text.
    pub fn discourse_question_a13b(&self,id:&str,question:&str)->Res<Value>{
        let built=self.discourse_cold(id)?;
        let chart=self.chart_parse(question)?;
        run_named(&built,id,question,&chart)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::idea::{chart,discourse::Span,discourse_adapter::build_discourse};
    fn v(i:usize)->Value{json!({"Var":i})}
    fn n(s:&str)->Value{json!({"Name":s})}
    fn atom(p:&str,suffix:&str,args:Vec<Value>)->Value{json!({"p":p,"suffix":suffix,"args":args,"def":false})}
    fn graph(root:usize,atoms:Vec<Value>,score:i32,question:bool)->Value{
        json!({"root":v(root),"root_lemma":"give","meaning_graph":atoms,
            "evidence_score":score,"role_transfers":0,
            "extensional_projection":if question{Value::Null}else{json!("authored extensional projection")},
            "definite_presupposition_anchors":if question{Value::Null}else{json!([])}})
    }
    fn envelope(text:&str,gs:Vec<Value>)->Value{
        let mut c=gs[0].clone();
        let ts=chart::token_spans(text);
        c["input"]=json!(text);c["token_spans"]=ts.clone();
        c["chart_input"]=json!(ts.as_array().unwrap().iter().map(|t|t["surface"].as_str().unwrap()).collect::<Vec<_>>().join(" "));
        c["status"]=json!("candidate");c["candidates"]=json!(gs);
        c["provenance"]=json!({"registered":true,"source":"source:phase33-chart",
            "asserted_world_fact":false,"grammar_digest":"authored-schema-probe"});
        c
    }
    fn named_statement(name:&str,theme:&str,recipient:&str)->(String,Value){
        let s=format!("{name} gave a {theme} to a {recipient}.");
        let g=graph(1,vec![atom(theme,"",vec![v(3)]),atom(recipient,"",vec![v(6)]),
            atom("give",". agent",vec![v(1),n(name)]),atom("give",". theme",vec![v(1),v(3)]),
            atom("give",". recipient",vec![v(1),v(6)])],1,false);
        let c=envelope(&s,vec![g]);(s,c)
    }
    fn fixture(rows:&[(&str,&str,&str)])->BuiltDiscourse{
        let (s,c):(Vec<_>,Vec<_>)=rows.iter().map(|(a,t,r)|named_statement(a,t,r)).unzip();
        build_discourse("a13b-fixture",&s,&c).unwrap()
    }
    fn extra_typed_alias(b:&mut BuiltDiscourse,name:&str){
        // Explicit typed fixture: distinct local entities with the exact same
        // spelling can exist. This is not a raw parser identity claim.
        let text=b.snapshot["source"]["text"].as_str().unwrap();
        let at=text.rfind(name).unwrap();
        let s=Span{source:"a13b-fixture".into(),start:at,end:at+name.len()};
        let e=b.discourse.introduce_entity(name,BTreeSet::new(),s.clone()).unwrap();
        let ev=json!({"source":s.source,"start_byte":s.start,"end_byte":s.end});
        b.snapshot["entities"].as_array_mut().unwrap().push(json!({"entity_id":e.0,
            "features":[],"introduced":ev,"aliases":[{"text":name,"evidence":ev,"identity_basis":null}]}));
    }
    const Q:&str="What did Amélie give?";
    fn named_query(score:i32,swapped:bool)->Value{
        let (agent,theme)=if swapped{(n("?"),n("Amélie"))}else{(n("Amélie"),n("?"))};
        graph(3,vec![atom("give",". agent",vec![v(3),agent]),
            atom("give",". theme",vec![v(3),theme])],score,true)
    }
    fn named_class_query()->Value{
        graph(3,vec![atom("girl","",vec![v(6)]),atom("give",". agent",vec![v(3),n("Amélie")]),
            atom("give",". theme",vec![v(3),n("?")]),atom("give",". recipient",vec![v(3),v(6)])],1,true)
    }
    fn witnesses(v:&Value,row:usize,h:usize)->Vec<String>{
        v["retained_candidates"][row]["hypothetical_references"][h]["executions"].as_array().unwrap().iter()
            .flat_map(|x|x["execution"]["answers"].as_array().unwrap())
            .map(|w|w["evidence"][0]["roles"]["theme"]["mention"]["text"].as_str().unwrap().to_owned())
            .collect()
    }
    #[test]fn authored_single_open_alias_with_positive_conditional_witness_and_stale_a13_unchanged(){
        let b=fixture(&[("Amélie","ring","girl"),("Amélie","book","boy")]);
        let c=envelope(Q,vec![named_query(1,false)]);
        let old=super::super::run(&b,"a13b-fixture",Q,&c,None).unwrap();
        assert_eq!(old["retained_candidates"][0]["compiler"]["status"],"reference_confirmation_required");
        assert_eq!(old["retained_candidates"][0]["executions"],json!([]));
        let r=run_named(&b,"a13b-fixture",Q,&c).unwrap();
        let row=&r["retained_candidates"][0];
        let h=&row["hypothetical_references"][0];
        assert_eq!(row["compiler"],old["retained_candidates"][0]["compiler"]);
        assert_eq!(row["executions"],json!([]));
        assert_eq!(row["named_reference_census_verification"]["known_local_candidates"],1);
        assert_eq!(h["compiler"]["grounding"]["identity_confirmed"],false);
        assert!(h["compiler"]["grounding"].get("explicit_caller_choice").is_none());
        assert_eq!(h["exact_binding_verifications"][0]["exact_hypothetical_binding_verified"],true);
        assert_eq!(witnesses(&r,0,0),vec!["a ring"]);
        // The repeated name sentence is still unresolved, not a second proof.
        assert_eq!(h["executions"][0]["execution"]["diagnostics"][0]["open_reference_candidates"].as_array().unwrap().len(),1);
        assert_eq!(r["final_answer_verified"],false);
        assert_eq!(r["referent_census_exhaustive"],false);
        assert_eq!(r["world_commitment"],false);
        assert_eq!(r,run_named(&b,"a13b-fixture",Q,&c).unwrap());
    }
    #[test]fn authored_ambiguous_distinct_local_aliases_and_graphs_kept_separate(){
        let mut b=fixture(&[("Amélie","ring","girl"),("Amélie","book","boy")]);
        extra_typed_alias(&mut b,"Amélie");
        for (f,s) in [(7,1),(1,7),(3,3)]{
            let mut c=envelope(Q,vec![named_query(f,false),named_query(s,true)]);
            if f==s{c["status"]=json!("abstain");c["reason"]=json!("tied_semantic_candidates")}
            let r=run_named(&b,"a13b-fixture",Q,&c).unwrap();
            assert_eq!(r["known_local_named_alternatives"],4);
            for row in r["retained_candidates"].as_array().unwrap(){
                assert_eq!(row["hypothetical_references"].as_array().unwrap().len(),2);
                assert_ne!(row["hypothetical_references"][0]["hypothetical_reference"]["entity"],
                           row["hypothetical_references"][1]["hypothetical_reference"]["entity"]);
                assert_eq!(row["compiler"]["grounding"]["exhaustive"],false);
            }
            assert_eq!(witnesses(&r,0,0),vec!["a ring"]);
            assert!(witnesses(&r,0,1).is_empty()&&witnesses(&r,1,0).is_empty()&&witnesses(&r,1,1).is_empty());
            assert_eq!(r["final_answer_verified"],false);
            assert_eq!(r["complete_candidate_census"],false);
        }
    }
    #[test]fn authored_missing_alias_and_wrong_class_never_prove_absence(){
        let b=fixture(&[("Léna","ring","girl")]);
        let c=envelope(Q,vec![named_query(1,false)]);
        let r=run_named(&b,"a13b-fixture",Q,&c).unwrap();
        assert_eq!(r["retained_candidates"][0]["compiler"]["status"],"missing_reference");
        assert_eq!(r["retained_candidates"][0]["hypothetical_references"],json!([]));
        assert_eq!(r["positive_witnesses_emitted"],0);
        let b=fixture(&[("Amélie","ring","boy")]);
        let text="What did Amélie give to a girl?";
        let r=run_named(&b,"a13b-fixture",text,&envelope(text,vec![named_class_query()])).unwrap();
        assert_eq!(r["retained_candidates"][0]["hypothetical_references"][0]["compiler"]["status"],"unknown_class_membership");
        assert_eq!(r["positive_witnesses_emitted"],0);
    }
    #[test]fn authored_name_and_class_joint_exact_witness(){
        let b=fixture(&[("Amélie","ring","girl"),("Léna","coin","girl")]);
        let text="What did Amélie give to a girl?";
        let r=run_named(&b,"a13b-fixture",text,&envelope(text,vec![named_class_query()])).unwrap();
        let h=&r["retained_candidates"][0]["hypothetical_references"][0];
        assert_eq!(h["compiler"]["status"],"typed_class_query_candidates");
        assert_eq!(h["executions"].as_array().unwrap().len(),2);
        assert!(h["executions"].as_array().unwrap().iter().all(|e|e["class_constraint_verifications"].as_array().unwrap().len()==1));
        assert_eq!(witnesses(&r,0,0),vec!["a ring"]);
        assert_eq!(r["final_answer_verified"],false);
    }
    #[test]fn authored_total_named_and_query_plan_caps_clear_all_proofs(){
        let mut b=fixture(&[("Amélie","ring","girl")]);
        for _ in 0..8{extra_typed_alias(&mut b,"Amélie");}
        let r=run_named(&b,"a13b-fixture",Q,&envelope(Q,vec![named_query(1,false)])).unwrap();
        assert_eq!(r["known_local_named_alternatives"],9);
        assert_eq!(r["status"],"unknown_resource_limit");
        assert_eq!(r["retained_candidates"][0]["hypothetical_references"],json!([]));
        assert_eq!(r["positive_witnesses_emitted"],0);
        let mut b=fixture(&[("Amélie","ring","girl");9]);
        for _ in 0..7{extra_typed_alias(&mut b,"Amélie");}
        let text="What did Amélie give to a girl?";
        let r=run_named(&b,"a13b-fixture",text,&envelope(text,vec![named_class_query()])).unwrap();
        assert_eq!(r["known_local_named_alternatives"],8);
        assert_eq!(r["typed_plans_counted"],72);
        assert_eq!(r["status"],"unknown_resource_limit");
        assert_eq!(r["positive_witnesses_emitted"],0);
        assert_eq!(r["join_steps"],0);
        assert!(r["retained_candidates"][0]["hypothetical_references"].as_array().unwrap().iter().all(|h|h["executions"]==json!([])));
        let b=fixture(&[("Amélie","ring","girl");33]);
        let r=run_named(&b,"a13b-fixture",text,&envelope(text,vec![named_class_query()])).unwrap();
        let h=&r["retained_candidates"][0]["hypothetical_references"][0];
        assert_eq!(r["status"],"unknown_resource_limit");
        assert_eq!(h["compiler"]["status"],"unknown_resource_limit");
        assert_eq!(h["compiler"]["reason"],"class_candidate_budget");
        assert_eq!(h["exact_named_plan_census_verification"]["known_positive_class_candidates"],33);
        assert_eq!(h["executions"],json!([]));
        assert_eq!(r["join_steps"],0);
        assert_eq!(r["positive_witnesses_emitted"],0);
    }
    #[test]fn authored_independent_class_plan_census_refuses_joint_omission(){
        let mut b=fixture(&[("Amélie","ring","girl"),("Léna","coin","girl")]);
        let text="What did Amélie give to a girl?";
        let c=envelope(text,vec![named_class_query()]);
        let r=run_named(&b,"a13b-fixture",text,&c).unwrap();
        let row=&r["retained_candidates"][0];let d=&row["compiler"];
        let h=&row["hypothetical_references"][0];let candidate=&h["hypothetical_reference"];
        let comp=&h["compiler"];
        assert_eq!(h["exact_named_plan_census_verification"]["known_positive_class_candidates"],2);
        assert_eq!(h["exact_named_plan_census_verification"]["typed_plans"],2);
        let mut omitted=comp.clone();
        omitted["query_candidates"].as_array_mut().unwrap().pop();
        omitted["class_grounding"]["candidates"].as_array_mut().unwrap().pop();
        assert!(verify_plan_census(&b.snapshot,"a13b-fixture",d,&omitted,candidate).is_err());
        let mut duplicated=comp.clone();
        duplicated["query_candidates"][1]=duplicated["query_candidates"][0].clone();
        assert!(verify_plan_census(&b.snapshot,"a13b-fixture",d,&duplicated,candidate).is_err());
        let mut wrong=comp.clone();
        wrong["status"]=json!("unknown_class_membership");
        wrong["query_candidates"]=Value::Null;
        assert!(verify_plan_census(&b.snapshot,"a13b-fixture",d,&wrong,candidate).is_err());
        let pos=b.snapshot["entities"].as_array().unwrap().iter().position(|e|e["features"]==json!(["girl"])).unwrap();
        b.snapshot["entities"][pos]["introduced"]["source"]=json!("other");
        assert!(verify_plan_census(&b.snapshot,"a13b-fixture",d,comp,candidate).is_err());
        let mut b=fixture(&[("Amélie","ring","girl"),("Léna","coin","girl")]);
        let pos=b.snapshot["entities"].as_array().unwrap().iter().position(|e|e["features"]==json!(["girl"])).unwrap();
        b.snapshot["entities"][pos]["features"]=json!(["girl","!girl"]);
        let base=compile_retained(text,"a13b-fixture",&c,&b.snapshot,None).unwrap();
        let d=&base["retained_candidates"][0]["compiler"];
        let candidate=&d["grounding"]["candidates"][0];
        let compiled=compile_hypothetical(text,"a13b-fixture",&c,&b.snapshot,candidate["entity"].as_str().unwrap()).unwrap();
        let verified=verify_plan_census(&b.snapshot,"a13b-fixture",d,&compiled,candidate).unwrap();
        assert_eq!(verified["known_positive_class_candidates"],1);
    }
    #[test]fn authored_tamper_missing_census_forged_alias_or_query_and_caller_confirmation_refused(){
        let mut b=fixture(&[("Amélie","ring","girl"),("Amélie","book","boy")]);
        extra_typed_alias(&mut b,"Amélie");
        let text="What did Amélie give to a girl?";
        let c=envelope(text,vec![named_class_query()]);
        let base=compile_retained(text,"a13b-fixture",&c,&b.snapshot,None).unwrap();
        let d=&base["retained_candidates"][0]["compiler"];
        for v in [0,1,2,3]{
            let mut bad=d.clone();
            match v {
                0=>{bad["grounding"]["candidates"].as_array_mut().unwrap().pop();}
                1=>{bad["grounding"]["candidates"][0]["grounds"][0]["end_byte"]=json!(2);}
                2=>{bad["grounding"]["exhaustive"]=json!(true);}
                _=>{bad["grounding"]["question_mention"]["start_byte"]=json!(1);}
            }
            assert!(verify_census(&b.snapshot,"a13b-fixture",text,&bad).is_err());
        }
        let r=run_named(&b,"a13b-fixture",text,&c).unwrap();
        let h=&r["retained_candidates"][0]["hypothetical_references"][0];
        let comp=&h["compiler"];let cand=&h["hypothetical_reference"];let q=&comp["query_candidates"][0]["query"];
        let mut bad=q.clone();bad["clauses"][0]["agent"]["entity"]=json!("discourse:other:entity:0");
        assert!(verify_binding(&bad,d,comp,cand).is_err());
        let mut bad=q.clone();bad["clauses"][0].as_object_mut().unwrap().remove("recipient");
        assert!(verify_binding(&bad,d,comp,cand).is_err());
        let mut bad=comp.clone();bad["grounding"]["explicit_caller_choice"]=cand["entity"].clone();
        assert!(verify_binding(q,d,&bad,cand).is_err());
        let mut bad=comp.clone();bad["class_grounding"]["class"]=json!("boy");
        assert!(verify_binding(q,d,&bad,cand).is_err());
    }
}
