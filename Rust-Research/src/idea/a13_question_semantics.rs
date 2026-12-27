//! A13 question execution: every *retained* Phase33 graph, not top-score truth.
//! A bounded candidate list is not a complete syntax census. All positive
//! witness receipts remain conditional; open lexical/reference/class inventories
//! and missing witnesses never establish absence, exhaustiveness or world truth.
use super::{class_options,compile_mode,fail,proof_validation,R,Res,Store};
use crate::idea::{discourse_adapter::BuiltDiscourse,discourse_inference::deduction,sha};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

const MAX_RETAINED:usize=2;
const MAX_PRODUCT:usize=32;
const MAX_TOTAL_WITNESSES:usize=128;
const MAX_JOIN_STEPS:u64=250_000;
type Roles=BTreeMap<String,Value>;
type Class=(String,String,Value,usize);

/// Exact Cartesian expansion of *positive known local* type witnesses. This is
/// existential, not a closed world; a missing class or combination is unknown.
pub(super) fn compile_two_classes(
    snapshot:&Value,id:&str,classes:&[Class],roles:&Roles,
    query_for:&impl Fn(&Roles)->Value,wh_role:&str,wh:&Value,pred:&Value,
    grounding:&Value,provenance:&Value,
)->R<Value>{
    if classes.len()!=2||classes[0].0==classes[1].0{return Err("invalid class constraint census".into())}
    let mut groups=Vec::new();
    for (role,class,mention,_) in classes {
        let candidates=class_options(snapshot,id,class)?;
        let mut unique=BTreeSet::new();
        if candidates.iter().any(|c|c["entity"].as_str().is_none_or(|e|!unique.insert(e))){
            return Err("duplicate or invalid local class witness".into())
        }
        groups.push(json!({"role":role,"class":class,"question_mention":mention,
            "candidates":candidates,"inventory_closed":false}));
    }
    let a=groups[0]["candidates"].as_array().ok_or("class census")?;
    let b=groups[1]["candidates"].as_array().ok_or("class census")?;
    let product=a.len().checked_mul(b.len()).ok_or("class combination overflow")?;
    let mut out=json!({"status":"unknown_class_membership","class_groundings":groups,
        "inventory_closed":false,"wh_role":wh_role,"wh_span":wh,"predicate_span":pred,
        "grounding":grounding,"chart_provenance":provenance,"world_commitment":false,
        "known_local_product_size":product,"query_candidates":[]});
    if product==0{return Ok(out)}
    if product>MAX_PRODUCT{
        out["status"]=json!("unknown_resource_limit");
        out["reason"]=json!("class_product_budget");return Ok(out)
    }
    let mut alternatives=Vec::with_capacity(product);
    for x in a {for y in b {
        let mut r=roles.clone();
        let mut constraints=Vec::new();
        for (c,v) in classes.iter().zip([x,y]) {
            r.insert(c.0.clone(),json!({"entity":v["entity"]}));
            constraints.push(json!({"role":c.0,"class":c.1,"candidate":v}));
        }
        alternatives.push(json!({"query":query_for(&r),"class_constraints":constraints}));
    }}
    out["status"]=json!("typed_multi_class_query_candidates");
    out["query_candidates"]=json!(alternatives);
    out["local_positive_product_enumerated"]=json!(true);
    Ok(out)
}

fn outcome(status:&str,question:&str,chart:&Value,rows:Vec<Value>)->Value{
    json!({"schema":"idea-a13-conditional-question-v1","status":status,"question":question,
        "retained_candidates":rows,"chart_status":chart["status"],"chart_reason":chart["reason"],
        "chart_provenance":chart["provenance"],
        "complete_candidate_census":false,"final_answer_verified":false,
        "complete_answer_verified":false,"world_commitment":false,
        "asserted_world_fact":false,"uses_candidate_scores_for_semantic_choice":false,
        "note":"Positive witnesses are conditional on individual retained learned chart graphs and explicit local identities; the historical ranked bounded chart does not certify a complete derivation census."})
}
fn graph_fields_equal(a:&Value,b:&Value)->bool{
    ["meaning_graph","root","root_lemma","extensional_projection","definite_presupposition_anchors"]
        .iter().all(|k|a[*k]==b[*k])
}

/// Do not reinterpret a different candidate using the selected candidate's role
/// graph. Each retained row is compiled independently, with the original input,
/// token spans and exact chart provenance; scores are diagnostics only.
pub(in crate::idea) fn compile_retained(question:&str,id:&str,chart:&Value,snapshot:&Value,
                                      confirmed:Option<&str>)->R<Value>{
    if question.is_empty()||question.len()>2048{return Err("question size".into())}
    if chart["input"].as_str()!=Some(question){return Err("chart input mismatch".into())}
    if chart["provenance"]["registered"]!=true{
        return Ok(outcome("unsupported_question",question,chart,vec![]))
    }
    if chart["provenance"]["source"]!="source:phase33-chart"||chart["provenance"]["asserted_world_fact"]!=false{
        return Err("unverified learned chart response".into())
    }
    if chart["status"]!="candidate"&&chart["reason"]!="tied_semantic_candidates"{
        return Ok(outcome("unsupported_question",question,chart,vec![]))
    }
    let graphs=chart["candidates"].as_array().ok_or("missing retained chart candidates")?;
    if graphs.is_empty(){return Err("empty retained chart candidate census".into())}
    if graphs.len()>MAX_RETAINED{return Ok(outcome("unknown_resource_limit",question,chart,vec![]))}
    if chart["status"]=="candidate"&&!graphs.iter().any(|g|graph_fields_equal(chart,g)){
        return Err("selected chart graph missing from retained census".into())
    }
    let mut rows=Vec::new();
    for (i,g) in graphs.iter().enumerate(){
        if !g.is_object(){return Err("malformed retained chart candidate".into())}
        let mut local=chart.clone();
        for k in ["meaning_graph","root","root_lemma","extensional_projection",
                  "definite_presupposition_anchors"]{
            local[k]=g.get(k).ok_or("candidate graph field absent")?.clone();
        }
        local["status"]=json!("candidate");
        // A non-event root represents no executable local role query.
        let compiled=if local["root"]["Var"].as_u64().is_none(){
            fail("non_event_root",local["root"].clone())
        }else{compile_mode(question,id,&local,snapshot,confirmed,true)?};
        rows.push(json!({"retained_index":i,"retained_graph":g,"compiler":compiled,
            "conditional_on_graph":true,"executions":[]}));
    }
    Ok(outcome("conditional_candidates_only",question,chart,rows))
}

/// Check one typed query with the unchanged A9 proof verifier; additionally
/// check each existential positive class membership against the cold snapshot.
fn execute(built:&BuiltDiscourse,id:&str,query:&Value,constraints:&[Value],
           steps:&mut u64,witnesses:&mut usize)->Res<Option<Value>>{
    let mut checked=Vec::new();
    for c in constraints {
        let role=c["role"].as_str().ok_or("class constraint role")?;
        let class=c["class"].as_str().ok_or("class constraint lemma")?;
        checked.push(proof_validation::check_class(&built.snapshot,id,role,class,
            &c["candidate"],query)?);
    }
    let rejected=built.snapshot["rejections"].as_array().ok_or("snapshot rejections")?.len();
    let result=deduction(&built.discourse,id,query.clone(),rejected)?;
    let receipt=proof_validation::check(&built.snapshot,id,query,&result)?;
    *steps=steps.checked_add(result["join_steps"].as_u64().ok_or("join work count")?)
        .ok_or("join work overflow")?;
    *witnesses=witnesses.checked_add(result["answers"].as_array().ok_or("deduction answers")?.len())
        .ok_or("witness count overflow")?;
    if *steps>MAX_JOIN_STEPS||*witnesses>MAX_TOTAL_WITNESSES||
       result["status"]=="unknown_resource_limit"{return Ok(None)}
    Ok(Some(json!({"query":query,"execution":result,"class_constraints":constraints,
        "class_constraint_verifications":checked,"proof_verification":receipt,
        "conditional_not_answer":true})))
}
fn executions(c:&Value,built:&BuiltDiscourse,id:&str,steps:&mut u64,
              witnesses:&mut usize)->Res<Option<Vec<Value>>>{
    let mut out=Vec::new();
    let mut add=|q:&Value,cs:&[Value]|->Res<bool>{
        if let Some(v)=execute(built,id,q,cs,steps,witnesses)?{out.push(v);Ok(true)}else{Ok(false)}
    };
    match c["status"].as_str(){
        Some("typed_query_candidate")=>{if !add(&c["query"],&[])?{return Ok(None)}}
        Some("typed_class_query_candidates")=>{
            for x in c["query_candidates"].as_array().ok_or("single class candidates")?{
                let cs=[json!({"role":c["class_grounding"]["role"],"class":c["class_grounding"]["class"],
                    "candidate":x["class_candidate"]})];
                if !add(&x["query"],&cs)?{return Ok(None)}
            }
        }
        Some("typed_multi_class_query_candidates")=>{
            for x in c["query_candidates"].as_array().ok_or("multiple class candidates")?{
                let cs=x["class_constraints"].as_array().ok_or("class constraints")?;
                if cs.len()!=2{return Err("incomplete conjunctive class constraints".into())}
                if !add(&x["query"],cs)?{return Ok(None)}
            }
        }
        Some("unknown_resource_limit")=>return Ok(None),
        _=>{}
    }
    Ok(Some(out))
}
pub(in crate::idea) fn run(built:&BuiltDiscourse,id:&str,question:&str,chart:&Value,confirmed:Option<&str>)->Res<Value>{
    let mut report=compile_retained(question,id,chart,&built.snapshot,confirmed)?;
    let mut steps=0;let mut witnesses=0;let mut budget=false;
    for row in report["retained_candidates"].as_array_mut().ok_or("retained candidate rows")?{
        match executions(&row["compiler"],built,id,&mut steps,&mut witnesses)?{
            Some(es)=>row["executions"]=json!(es),None=>{budget=true;break}
        }
    }
    if budget{
        // Never leak truncated proof coverage as a result.
        for r in report["retained_candidates"].as_array_mut().unwrap(){r["executions"]=json!([])}
        report["status"]=json!("unknown_resource_limit");
        report["reason"]=json!("conditional_execution_budget");
    }
    report["source_snapshot_sha256"]=json!(sha(&built.snapshot)?);
    report["chart_receipt_sha256"]=json!(sha(chart)?);
    report["join_steps"]=json!(steps);
    report["positive_witnesses_emitted"]=json!(if budget{0}else{witnesses});
    report["receipt_sha256"]=json!(sha(&report)?);
    Ok(report)
}
impl Store{
    /// Additive versioned live entrypoint; does not accept caller-supplied chart,
    /// class memberships or executions. Cold persisted source and current
    /// registered chart are authoritative only as passage/lexical candidates.
    pub fn discourse_question_a13(&self,id:&str,question:&str,confirmed:Option<&str>)->Res<Value>{
        let built=self.discourse_cold(id)?;
        let chart=self.chart_parse(question)?;
        run(&built,id,question,&chart,confirmed)
    }
}

#[path="a13b_named_question.rs"]
mod named;
pub(in crate::idea) use named::run_named;

#[cfg(test)]
mod tests{
    use super::*;
    use crate::idea::{chart,discourse_adapter::build_discourse};
    fn v(i:usize)->Value{json!({"Var":i})}
    fn q()->Value{json!({"Name":"?"})}
    fn atom(p:&str,suffix:&str,args:Vec<Value>)->Value{json!({"p":p,"suffix":suffix,"args":args,"def":false})}
    fn graph(root:usize,lemma:&str,atoms:Vec<Value>,score:i32,question:bool)->Value{
        json!({"root":v(root),"root_lemma":lemma,"meaning_graph":atoms,
            "evidence_score":score,"role_transfers":0,
            "extensional_projection":if question{Value::Null}else{json!("authored extensional projection")},
            "definite_presupposition_anchors":if question{Value::Null}else{json!([])}})
    }
    fn envelope(text:&str,gs:Vec<Value>)->Value{
        let mut c=gs[0].clone();
        let ts=chart::token_spans(text);
        c["input"]=json!(text);
        c["token_spans"]=ts.clone();
        c["chart_input"]=json!(ts.as_array().unwrap().iter().map(|t|t["surface"].as_str().unwrap()).collect::<Vec<_>>().join(" "));
        c["status"]=json!("candidate");c["candidates"]=json!(gs);
        c["provenance"]=json!({"registered":true,"source":"source:phase33-chart",
            "asserted_world_fact":false,"grammar_digest":"authored-schema-probe"});
        c
    }
    fn authored_give(agent:&str,theme:&str,recipient:&str)->(String,Value){
        let s=format!("A {agent} gave a {theme} to a {recipient}.");
        let g=graph(2,"give",vec![atom(agent,"",vec![v(1)]),atom(theme,"",vec![v(4)]),
            atom(recipient,"",vec![v(7)]),atom("give",". agent",vec![v(2),v(1)]),
            atom("give",". theme",vec![v(2),v(4)]),atom("give",". recipient",vec![v(2),v(7)])],10,false);
        let c=envelope(&s,vec![g]);(s,c)
    }
    fn built_gives(rows:&[(&str,&str,&str)])->BuiltDiscourse{
        let (s,c):(Vec<_>,Vec<_>)=rows.iter().map(|(a,t,r)|authored_give(a,t,r)).unzip();
        let b=build_discourse("a13-fixture",&s,&c).unwrap();
        assert_eq!(b.snapshot["accepted_sentences"],s.len());
        b
    }
    fn two_class_graph(score:i32,swap:bool)->Value{
        let (a,r)=if swap{(v(7),v(3))}else{(v(3),v(7))};
        graph(4,"give",vec![atom("fox","",vec![v(3)]),atom("girl","",vec![v(7)]),
            atom("give",". agent",vec![v(4),a]),atom("give",". theme",vec![v(4),q()]),
            atom("give",". recipient",vec![v(4),r])],score,true)
    }
    const Q:&str="What did a fox give to a girl?";
    fn witnesses(v:&Value,row:usize)->Vec<String>{
        v["retained_candidates"][row]["executions"].as_array().unwrap().iter()
            .flat_map(|x|x["execution"]["answers"].as_array().unwrap())
            .map(|w|w["evidence"][0]["roles"]["theme"]["mention"]["text"].as_str().unwrap().to_owned())
            .collect()
    }
    #[test]fn authored_two_classes_independent_exact_same_event(){
        let b=built_gives(&[("fox","ring","girl"),("fox","book","boy"),("dog","coin","girl")]);
        let c=envelope(Q,vec![two_class_graph(10,false)]);
        let r=run(&b,"a13-fixture",Q,&c,None).unwrap();
        let row=&r["retained_candidates"][0];
        assert_eq!(row["compiler"]["status"],"typed_multi_class_query_candidates","{r}");
        assert_eq!(row["compiler"]["known_local_product_size"],4);
        assert_eq!(row["executions"].as_array().unwrap().len(),4);
        assert!(row["executions"].as_array().unwrap().iter().all(|x|
            x["class_constraint_verifications"].as_array().unwrap().len()==2));
        // Not pooled across the other fox or girl; exact source evidence.
        assert_eq!(witnesses(&r,0),vec!["a ring"]);
        assert_eq!(r["positive_witnesses_emitted"],1);
        assert_eq!(r["complete_candidate_census"],false);
        assert_eq!(r["final_answer_verified"],false);
        assert_eq!(r["world_commitment"],false);
        assert_eq!(r,run(&b,"a13-fixture",Q,&c,None).unwrap());
        assert_eq!(super::super::compile(Q,"a13-fixture",&c,&b.snapshot,None).unwrap()["status"],"unsupported_question");
    }
    #[test]fn authored_competing_graphs_not_resolved_by_score(){
        let b=built_gives(&[("fox","ring","girl")]);
        for (f,s) in [(100,1),(1,100),(3,3)]{
            let mut c=envelope(Q,vec![two_class_graph(f,false),two_class_graph(s,true)]);
            if f==s{c["status"]=json!("abstain");c["reason"]=json!("tied_semantic_candidates")}
            let r=run(&b,"a13-fixture",Q,&c,None).unwrap();
            assert_eq!(r["retained_candidates"].as_array().unwrap().len(),2);
            assert_eq!(witnesses(&r,0),vec!["a ring"]);
            assert!(witnesses(&r,1).is_empty());
            assert_eq!(r["final_answer_verified"],false);
            assert_eq!(r["uses_candidate_scores_for_semantic_choice"],false);
        }
    }
    #[test]fn authored_open_class_and_bounded_product_never_prove_absence(){
        let c=envelope(Q,vec![two_class_graph(1,false)]);
        let b=built_gives(&[("fox","ring","boy")]);
        let r=run(&b,"a13-fixture",Q,&c,None).unwrap();
        assert_eq!(r["retained_candidates"][0]["compiler"]["status"],"unknown_class_membership");
        assert_eq!(r["positive_witnesses_emitted"],0);
        let b=built_gives(&[("fox","ring","girl");6]);
        let r=run(&b,"a13-fixture",Q,&c,None).unwrap();
        assert_eq!(r["status"],"unknown_resource_limit");
        assert_eq!(r["retained_candidates"][0]["compiler"]["known_local_product_size"],36);
        assert_eq!(r["positive_witnesses_emitted"],0);
        assert_eq!(r["retained_candidates"][0]["executions"],json!([]));
    }
    #[test]fn authored_bad_anchor_negative_unresolved_lexical_and_stale_selected_refused(){
        let b=built_gives(&[("fox","ring","girl")]);
        let c=envelope(Q,vec![two_class_graph(1,false)]);
        let mut bad=c.clone();bad["token_spans"][3]["end_byte"]=json!(2);
        assert!(run(&b,"a13-fixture",Q,&bad,None).is_err());
        let mut bad=c.clone();bad["root_lemma"]=json!("other");
        assert!(run(&b,"a13-fixture",Q,&bad,None).is_err());
        let mut bad=c.clone();bad["lexical_bridge"]=json!({"lexical_hypotheses":[{"token_index":7,
            "surface":"girl","hypotheses":[{"category":"N","sense_selected":false}]}]});
        assert_eq!(run(&b,"a13-fixture",Q,&bad,None).unwrap()["retained_candidates"][0]["compiler"]["reason"],"unverified_nominal_class_hypothesis");
        let text="What did a fox not give to a girl?";
        let g=graph(5,"give",vec![atom("fox","",vec![v(3)]),atom("girl","",vec![v(8)]),
            atom("give",". agent",vec![v(5),v(3)]),atom("give",". recipient",vec![v(5),v(8)]),
            atom("give",". theme",vec![v(5),q()])],1,true);
        let r=run(&b,"a13-fixture",text,&envelope(text,vec![g]),None).unwrap();
        assert_eq!(r["retained_candidates"][0]["compiler"]["reason"],"unsupported_surface_scope");
        assert_eq!(r["positive_witnesses_emitted"],0);
    }
    #[test]fn authored_single_open_what_and_named_grounding_not_automatic(){
        let b=built_gives(&[("fox","ring","girl"),("dog","coin","girl")]);
        let text="What did a fox give?";
        let g=graph(4,"give",vec![atom("fox","",vec![v(3)]),
            atom("give",". agent",vec![v(4),v(3)]),atom("give",". theme",vec![v(4),q()])],1,true);
        let r=run(&b,"a13-fixture",text,&envelope(text,vec![g]),None).unwrap();
        assert_eq!(witnesses(&r,0),vec!["a ring"]);
        assert_eq!(r["retained_candidates"][0]["compiler"]["status"],"typed_class_query_candidates");
        let text="What did Amélie give?";
        let g=graph(3,"give",vec![atom("give",". agent",vec![v(3),json!({"Name":"Amélie"})]),
            atom("give",". theme",vec![v(3),q()])],1,true);
        let r=run(&b,"a13-fixture",text,&envelope(text,vec![g]),None).unwrap();
        assert_eq!(r["retained_candidates"][0]["compiler"]["status"],"missing_reference");
        assert_eq!(r["positive_witnesses_emitted"],0);
    }
    #[test]fn authored_resealed_class_constraint_swap_refused(){
        let b=built_gives(&[("fox","ring","girl")]);
        let c=envelope(Q,vec![two_class_graph(1,false)]);
        let r=compile_retained(Q,"a13-fixture",&c,&b.snapshot,None).unwrap();
        let mut compiled=r["retained_candidates"][0]["compiler"].clone();
        compiled["query_candidates"][0]["class_constraints"][0]["candidate"]=
            compiled["query_candidates"][0]["class_constraints"][1]["candidate"].clone();
        assert!(executions(&compiled,&b,"a13-fixture",&mut 0,&mut 0).is_err());
    }
}
