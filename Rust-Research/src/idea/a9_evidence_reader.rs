//! A9 passage reader: bounded, ephemeral, learned positive event questions.
//! No passage writes, no answer from lexical overlap, no implicit identity.
use super::{Res,Store,sha};
use super::discourse_adapter::{BuiltDiscourse,build_discourse,build_discourse_reference_candidates};
use super::discourse_inference::deduction;
use super::question_compiler::{compile,proof_validation};
use serde_json::{json,Value};
use std::collections::BTreeMap;
use std::ops::Range;
use sha2::{Digest,Sha256};
fn text_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}

const MAX_BYTES:usize=16_384;
const MAX_SENTENCES:usize=32;
const MAX_SENTENCE_BYTES:usize=512;
const MAX_REFERENCE_ALTERNATIVES:usize=8;
const MAX_OUTPUT_WITNESSES:usize=128;

#[derive(Clone,Debug)]
struct Segment {
    block:usize,
    original:Range<usize>,
}
#[derive(Clone,Debug)]
struct Mapping {
    original:Range<usize>,
    joined:Range<usize>,
}
fn trim_range(text:&str,r:Range<usize>)->Range<usize>{
    let s=&text[r.clone()];
    let a=s.len()-s.trim_start().len();
    let b=s.trim_end().len();
    let start=r.start+a;
    start..(r.start+b).max(start)
}
fn raw_span(text:&str,r:Range<usize>)->Value{
    json!({"start_byte":r.start,"end_byte":r.end,"text":&text[r]})
}
// Blank lines delimit explicit blocks; line wraps are preserved. Within a block only
// terminal periods followed by whitespace + uppercase are considered split
// hypotheses. An ambiguous internal period / quote / non-simple separator
// rejects the entire block, never cherry-picks a suffix as independent fact.
// Full learned parse of every split segment is required to admit a block.
fn segment(text:&str)->(Vec<Vec<Segment>>,Vec<Value>){
    let mut groups=Vec::new();
    let mut rejected=Vec::new();
    let mut offset=0;
    let mut start=None;
    let mut blocks=Vec::new();
    for line in text.split_inclusive('\n') {
        if line.trim().is_empty() {
            if let Some(a)=start.take(){blocks.push(a..offset);}
        }else if start.is_none(){start=Some(offset);}
        offset+=line.len();
    }
    if let Some(a)=start{blocks.push(a..text.len());}
    for (block,bounds) in blocks.into_iter().enumerate(){
        let r=trim_range(text,bounds);
        if r.is_empty(){continue}
        let s=&text[r.clone()];
        let mut spans=Vec::new();
        let mut start=0;
        let mut bad=None;
        // Narrow punctuation safety boundary, not a learned sentence detector.
        if s.chars().any(|c|matches!(c,'?'|'!'|':'|';'|'"'|'“'|'”'|'‘'|'’'|'(' | ')' | '[' | ']' | '{' | '}' | '/' | '\\'|'—'|'–')||(c.is_control()&&!c.is_whitespace())){
            bad=Some("unsupported_block_punctuation");
        }else if !s.ends_with('.') {
            bad=Some("explicit_terminal_period_required");
        }else{
            for (i,c) in s.char_indices(){
                if c!='.' {continue}
                let end=i+1;
                let following=&s[end..];
                // Avoid treating decimal points, abbreviations, dot runs or
                // adjacent punctuation as independent clause endings.
                let last=s[start..i].split_whitespace().last().unwrap_or("");
                if last.chars().filter(|c|c.is_alphabetic()).count()<2||!last.chars().all(|c|c.is_alphabetic()||c=='-'||c=='\''){
                    bad=Some("ambiguous_period_boundary");break
                }
                if !following.is_empty()&&(!following.starts_with(char::is_whitespace)||
                         !following.trim_start().chars().next().is_some_and(char::is_uppercase)){
                    bad=Some("ambiguous_period_boundary");break
                }
                let x=trim_range(text,(r.start+start)..(r.start+end));
                if x.len()>MAX_SENTENCE_BYTES||x.is_empty(){bad=Some("sentence_budget");break}
                spans.push(Segment{block,original:x});
                start=end;
            }
        }
        if let Some(reason)=bad{
            rejected.push(json!({"block":block,"reason":reason,"original_span":raw_span(text,r)}));
        }else if !spans.is_empty(){
            groups.push(spans)
        }
    }
    (groups,rejected)
}
fn span_range(v:&Value)->Res<Range<usize>>{
    let a:usize=v["start_byte"].as_u64().ok_or("missing evidence start")?.try_into()?;
    let b:usize=v["end_byte"].as_u64().ok_or("missing evidence end")?.try_into()?;
    if a>=b{return Err("empty or inverted evidence span".into())}
    Ok(a..b)
}
fn remap(text:&str,joined:&str,id:&str,maps:&[Mapping],v:&Value)->Res<Value>{
    if v["source"]!=id{return Err("nonlocal evidence source".into())}
    let r=span_range(v)?;
    let surface=joined.get(r.clone()).ok_or("joined UTF8 evidence span invalid")?;
    if v["text"].as_str()!=Some(surface){return Err("joined evidence surface mismatch".into())}
    let m=maps.iter().find(|m|m.joined.start<=r.start&&r.end<=m.joined.end)
        .ok_or("evidence crosses sentence boundary")?;
    let original=(m.original.start+r.start-m.joined.start)..(m.original.start+r.end-m.joined.start);
    if original.end>m.original.end||text.get(original.clone())!=Some(surface){return Err("original evidence remap mismatch".into())}
    Ok(raw_span(text,original))
}
fn mapped_answers(text:&str,joined:&str,id:&str,maps:&[Mapping],result:&Value,role:&str)->Res<Vec<Value>>{
    let mut out=Vec::new();
    for a in result["answers"].as_array().ok_or("missing deduction answers")? {
        let entity=a["selected"]["answer"].as_str().ok_or("missing selected answer")?;
        let mut witnesses=Vec::new();
        let mut selected=Vec::new();
        for w in a["evidence"].as_array().ok_or("missing evidence")? {
            let mut roles=BTreeMap::new();
            for (k,v) in w["roles"].as_object().ok_or("missing role witnesses")? {
                let mention=remap(text,joined,id,maps,&v["mention"])?;
                let grounds=v["grounds"].as_array().ok_or("missing mention grounds")?.iter()
                    .map(|s|remap(text,joined,id,maps,s)).collect::<Res<Vec<_>>>()?;
                if k==role && v["entity"].as_str()==Some(entity){selected.push(mention.clone());}
                roles.insert(k.clone(),json!({"entity":v["entity"],"mention":mention,"grounds":grounds}));
            }
            witnesses.push(json!({"claim_id":w["claim_id"],"predicate":w["predicate"],
                "whole":remap(text,joined,id,maps,&w["whole_evidence"])?,
                "predicate_span":remap(text,joined,id,maps,&w["predicate_evidence"])?,"roles":roles}));
        }
        if selected.is_empty(){return Err("no source anchor for selected wh role".into())}
        out.push(json!({"entity":entity,"answer_spans":selected,"witnesses":witnesses}));
    }
    Ok(out)
}
fn run_query(text:&str,id:&str,maps:&[Mapping],built:&BuiltDiscourse,query:Value,role:&str,class:Option<(&str,&str,&Value)>)->Res<Value>{
    let class_receipt=if let Some((r,c,v))=class {
        Some(proof_validation::check_class(&built.snapshot,id,r,c,v,&query)?)
    }else{None};
    let rejected=built.snapshot["rejections"].as_array().ok_or("missing snapshot rejections")?.len();
    let execution=deduction(&built.discourse,id,query.clone(),rejected)?;
    let receipt=proof_validation::check(&built.snapshot,id,&query,&execution)?;
    let joined=built.snapshot["source"]["text"].as_str().ok_or("missing joined source")?;
    let answers=mapped_answers(text,joined,id,maps,&execution,role)?;
    Ok(json!({"typed_query":query,"joined_coordinate_execution":execution,
        "proof_verification":receipt,"class_constraint_verification":class_receipt,
        "original_coordinate_answers":answers}))
}
fn execute(text:&str,id:&str,maps:&[Mapping],built:&BuiltDiscourse,compiled:&Value)->Res<Vec<Value>>{
    if !matches!(compiled["status"].as_str(),Some("typed_query_candidate"|"typed_class_query_candidates")){return Ok(Vec::new())}
    let role=compiled["wh_role"].as_str().ok_or("missing wh role")?;
    if !matches!(role,"agent"|"theme"|"recipient"){return Err("unsupported wh role".into())}
    let mut executions=Vec::new();
    match compiled["status"].as_str(){
        Some("typed_query_candidate")=>executions.push(run_query(text,id,maps,built,compiled["query"].clone(),role,None)?),
        Some("typed_class_query_candidates")=>{
            let r=compiled["class_grounding"]["role"].as_str().ok_or("missing class role")?;
            let c=compiled["class_grounding"]["class"].as_str().ok_or("missing class lemma")?;
            for v in compiled["query_candidates"].as_array().ok_or("missing class candidates")? {
                executions.push(run_query(text,id,maps,built,v["query"].clone(),role,Some((r,c,&v["class_candidate"])))?);
            }
        }
        _=>{}
    }
    Ok(executions)
}
// Independent, source-coordinate receipt for an open definite reference.
// This verifier uses emitted JSON rather than the typed candidate enumerator.
// It checks the full local candidate census, including unknown class members;
// it never verifies completeness of the real referent domain or any identity.
fn remap_snapshot_span(text:&str,joined:&str,id:&str,maps:&[Mapping],v:&Value)->Res<Value>{
    let r=span_range(v)?;
    let mut span=v.clone();
    span["text"]=json!(joined.get(r).ok_or("invalid snapshot UTF8 span")?);
    remap(text,joined,id,maps,&span)
}
fn open_definite_receipts(text:&str,id:&str,maps:&[Mapping],snapshot:&Value)->Res<Option<Vec<Value>>>{
    let joined=snapshot["source"]["text"].as_str().ok_or("missing joined source")?;
    if snapshot["source"]["id"]!=id || snapshot["world_commitment"]!=false || snapshot["schema"]!="idea-a7-discourse-reference-candidates-v1"{return Err("invalid reference snapshot scope".into())}
    let mut receipts=Vec::new();
    let mut work=0usize;
    let claims=snapshot["claims"].as_array().ok_or("missing reference claims")?;
    let mut admitted_claim_ids=std::collections::BTreeSet::new();
    for observation in snapshot["observations"].as_array().ok_or("missing reference observations")? {
        let claim=&observation["claim"];
        let status=observation["status"].as_str().ok_or("missing observation status")?;
        if status=="abstain" {
            if !claim.is_null(){return Err("abstained observation hides a claim".into())}
            continue
        }
        if !matches!(status,"typed_passage_candidate"|"conditional_reference_candidate"){return Err("unknown admission status".into())}
        let claim_id=claim["claim_id"].as_u64().ok_or("missing admitted claim ID")?;
        if !admitted_claim_ids.insert(claim_id) || claims.iter().filter(|c|c["claim_id"]==claim["claim_id"]).count()!=1 || !claims.iter().any(|c|c==claim){return Err("admitted claim snapshot mismatch".into())}
        let diagnostics=observation["reference_diagnostics"].as_array().ok_or("missing reference diagnostics")?;
        let definite_atoms=observation["chart_candidate"]["meaning_graph"].as_array().ok_or("missing admitted chart atoms")?.iter()
            .filter(|a|a["def"]==true&&a["suffix"]=="").count();
        let any_open=["agent","theme","recipient"].iter().any(|role|!claim[*role].is_null()&&
            (claim[*role]["exhaustive"]!=true||claim[*role]["resolved"].is_null()));
        if status=="typed_passage_candidate" {
            if definite_atoms!=0 || !diagnostics.is_empty() || any_open{return Err("typed admission hides open reference".into())}
            continue
        }
        if !any_open||diagnostics.is_empty()||definite_atoms!=diagnostics.iter().filter(|d|d["reason"]=="definite_identity_open").count(){return Err("incomplete definite diagnostics".into())}
        let mut mentions=std::collections::BTreeSet::new();
        for diag in diagnostics {
            if diag["reason"]!="definite_identity_open"{continue}
            if diag["exhaustive"]!=false || observation["world_commitment"]!=false || claim["commitment"]!="passage_claim_only"{return Err("invalid open definite diagnostic".into())}
            let mention=remap_snapshot_span(text,joined,id,maps,&diag["mention"])?;
            if mention["text"]!=diag["surface"]{return Err("reference surface mismatch".into())}
            let mention_bounds=span_range(&diag["mention"])?;
            if !mentions.insert((mention_bounds.start,mention_bounds.end)){return Err("duplicate definite diagnostic mention".into())}
            let mention_start=mention_bounds.start;
            let classes=diag["required_class_features"].as_array().ok_or("missing definite class")?;
            if classes.len()!=1{return Err("one exact nominal feature expected".into())}
            let class=classes[0].as_str().ok_or("invalid definite class")?;
            // Tie the class back to the same chart atom and exact definite
            // token pair, independently of the emitted diagnostic's wording.
            let sentence=span_range(&observation["sentence"])?;
            let mention_range=span_range(&diag["mention"])?;
            if observation["sentence"]!=claim["whole_evidence"] || mention_range.start<sentence.start || mention_range.end>sentence.end {return Err("reference outside sentence evidence".into())}
            let chart=&observation["chart_candidate"];
            if chart["input"].as_str()!=joined.get(sentence.clone()) || chart["status"]!="candidate"{return Err("reference chart mismatch".into())}
            let tokens=chart["token_spans"].as_array().ok_or("missing reference token spans")?;
            let start=mention_range.start-sentence.start;let end=mention_range.end-sentence.start;
            let heads=tokens.windows(2).filter_map(|pair|{
                let det=&pair[0];let head=&pair[1];
                if det["start_byte"].as_u64()!=Some(start as u64) || head["end_byte"].as_u64()!=Some(end as u64) ||
                    !det["surface"].as_str().is_some_and(|x|x.eq_ignore_ascii_case("the")){return None}
                head["index"].as_u64()
            }).collect::<Vec<_>>();
            if heads.len()!=1 || chart["meaning_graph"].as_array().ok_or("missing definite chart atoms")?.iter().filter(|a|
                a["def"]==true && a["suffix"]=="" && a["p"]==class && a["args"]==json!([{"Var":heads[0]}])).count()!=1{return Err("definite chart atom mismatch".into())}
            let deny=format!("!{class}");
            let mut candidates=Vec::new();let mut candidate_ids=Vec::new();let mut ground_spans=Vec::new();
            for e in snapshot["entities"].as_array().ok_or("missing reference entities")? {
                let intro=&e["introduced"];
                if intro["source"]!=id{return Err("nonlocal candidate introduction".into())}
                if span_range(intro)?.end>mention_start{continue}
                let fs=e["features"].as_array().ok_or("missing candidate features")?;
                if !fs.iter().all(Value::is_string){return Err("invalid entity feature".into())}
                if fs.iter().any(|f|f.as_str()==Some(deny.as_str())){continue}
                let key=e["entity_id"].as_u64().ok_or("missing candidate ID")?;
                candidate_ids.push(key);ground_spans.push(intro.clone());
                candidates.push(json!({"entity":format!("discourse:{id}:entity:{key}"),
                    "introduction":remap_snapshot_span(text,joined,id,maps,intro)?,
                    "class_evidence":if fs.iter().any(|f|f.as_str()==Some(class)){"positive_class_feature"}else{"unknown_class"}}));
                work+=1;if work>MAX_OUTPUT_WITNESSES{return Ok(None)}
            }
            if diag["candidate_ids"]!=json!(candidate_ids){return Err("open candidate census mismatch".into())}
            let mut roles=Vec::new();
            for role in ["agent","theme","recipient"] {
                let r=&claim[role];if r["mention"]!=diag["mention"]{continue}
                if r["exhaustive"]!=false || !r["resolved"].is_null() || r["candidates"]!=diag["candidate_ids"] || r["grounds"]!=json!(ground_spans){return Err("open claim reference mismatch".into())}
                roles.push(role);
            }
            if roles.is_empty(){return Err("definite diagnostic lacks claim role".into())}
            work+=1;if work>MAX_OUTPUT_WITNESSES{return Ok(None)}
            receipts.push(json!({"claim_id":claim["claim_id"],"roles":roles,"mention":mention,
                "required_class":class,"candidates":candidates,"candidate_census_verified":true,
                "antecedent_domain_closed":false,"identity_confirmed":false,
                "conditional_not_answer":true}));
        }
    }
    if admitted_claim_ids.len()!=claims.len(){return Err("missing admitted observation for claim".into())}
    Ok(Some(receipts))
}
// Preserve the independent A13 report (and its receipt digest) byte-for-byte.
// This separate view maps only already-verified hypothetical proof evidence
// and class source anchors to original UTF-8 bytes; no answer promotion.
fn a13_original_coordinates(text:&str,id:&str,maps:&[Mapping],built:&BuiltDiscourse,report:&Value)->Res<Value>{
    let joined=built.snapshot["source"]["text"].as_str().ok_or("missing joined source")?;
    let mut rows=Vec::new();let mut count=0usize;
    for (i,row) in report["retained_candidates"].as_array().ok_or("missing A13 retained candidates")?.iter().enumerate(){
        let executions=row["executions"].as_array().ok_or("missing A13 conditional executions")?;
        if executions.is_empty(){continue}
        let role=row["compiler"]["wh_role"].as_str().ok_or("missing A13 wh role")?;
        if !matches!(role,"agent"|"theme"|"recipient"){return Err("unsupported A13 wh role".into())}
        for (j,execution) in executions.iter().enumerate(){
            if execution["conditional_not_answer"]!=true{return Err("A13 witness is not explicitly conditional".into())}
            let answers=mapped_answers(text,joined,id,maps,&execution["execution"],role)?;
            let classes=execution["class_constraints"].as_array().ok_or("missing A13 class constraints")?.iter().map(|c|{
                Ok(json!({"role":c["role"],"class":c["class"],
                    "original_class_span":remap(text,joined,id,maps,&c["candidate"]["class_evidence"])?}))
            }).collect::<Res<Vec<_>>>()?;
            count+=answers.len()+classes.len();
            if count>MAX_OUTPUT_WITNESSES{return Ok(json!({"status":"unknown_resource_limit","reason":"A13_original_coordinate_output_budget","rows":[],"conditional_not_answer":true}))}
            rows.push(json!({"retained_candidate_index":i,"execution_index":j,"wh_role":role,
                "original_coordinate_answers":answers,"original_class_evidence":classes,"conditional_not_answer":true}));
        }
    }
    Ok(json!({"status":"mapped","rows":rows,"conditional_not_answer":true,"complete_answer_verified":false}))
}
// A13b is a new reader scope: the semantic receipt remains byte-identical;
// this view only remaps all local alias/class/proof evidence to the exact raw
// passage. An alias hypothesis is retained even without a positive witness.
// A remap budget refusal discards every mapped row and hypothesis.
fn a13b_map_refusal()->Value{
    json!({"status":"unknown_resource_limit","reason":"A13b_original_coordinate_output_budget",
        "rows":[],"reference_hypotheses":[],"conditional_not_answer":true,"complete_answer_verified":false})
}
fn a13b_charge(count:&mut usize,n:usize,limit:usize)->Res<bool>{
    *count=count.checked_add(n).ok_or("A13b remap work overflow")?;Ok(*count<=limit)
}
// Pure remap geometry: every joined byte belongs to exactly one ordered
// sentence or the one inserted newline separator. Raw admitted ranges must be
// increasing and disjoint, even if two original sentence texts are identical.
fn a13b_validate_mapping(text:&str,joined:&str,id:&str,maps:&[Mapping],snapshot:&Value)->Res<()>{
    let observations=snapshot["observations"].as_array().ok_or("missing A13b sentence census")?;
    if maps.len()!=observations.len()||maps.is_empty(){return Err("A13b mapping/sentence census mismatch".into())}
    let mut orig_end=0usize;let mut joined_end=0usize;
    for (i,(m,o)) in maps.iter().zip(observations).enumerate(){
        let expected=if i==0{0}else{
            let end=joined_end.checked_add(1).ok_or("A13b separator overflow")?;
            if joined.get(joined_end..end)!=Some("\n"){return Err("A13b joined separator mismatch".into())}
            end
        };
        let sentence=&o["sentence"];
        if m.original.start<orig_end||m.original.start>=m.original.end||m.joined.start!=expected||m.joined.start>=m.joined.end||
            sentence["source"]!=id||span_range(sentence)?!=m.joined||o["sentence_index"].as_u64()!=Some(i as u64){return Err("A13b nonmonotone or mismatched sentence mapping".into())}
        let raw=text.get(m.original.clone()).ok_or("invalid raw sentence UTF8 mapping")?;
        if joined.get(m.joined.clone())!=Some(raw){return Err("A13b mapped sentence bytes differ".into())}
        orig_end=m.original.end;joined_end=m.joined.end;
    }
    if joined_end!=joined.len(){return Err("A13b joined mapping leaves bytes unaccounted".into())}
    Ok(())
}
/// Independently enumerate the ordered expected execution plan from the retained
/// compiler, including zero-witness plans. Named census digests use exactly
/// the compiler's ordered direct query or single-class candidate/query rows.
fn a13b_expected_plans(compiler:&Value,executions:&[Value])->Res<(Vec<Value>,Vec<Value>)>{
    let mut expected=Vec::new();let mut digest_rows=Vec::new();let mut class_census=Vec::new();
    match compiler["status"].as_str(){
        Some("typed_query_candidate")=>{
            if !compiler["query"].is_object()||!compiler["query_candidates"].is_null(){return Err("A13b malformed direct plan".into())}
            digest_rows.push(compiler["query"].clone());expected.push(json!({"query":compiler["query"],"class_constraints":[]}));
        }
        Some("typed_class_query_candidates")=>{
            let g=&compiler["class_grounding"];let candidates=g["candidates"].as_array().ok_or("missing A13b class plan census")?;
            let qs=compiler["query_candidates"].as_array().ok_or("missing A13b class query plans")?;
            if candidates.is_empty()||candidates.len()!=qs.len()||g["inventory_closed"]!=false{return Err("A13b class/query plan census mismatch".into())}
            class_census=candidates.clone();
            for (c,q) in candidates.iter().zip(qs){
                if q["class_candidate"]!=*c||!q["query"].is_object()||c["class"]!=g["class"]{return Err("A13b ordered class query mismatch".into())}
                digest_rows.push(q.clone());
                expected.push(json!({"query":q["query"],"class_constraints":[{"role":g["role"],"class":g["class"],"candidate":c}]}));
            }
        }
        Some("typed_multi_class_query_candidates")=>{
            let gs=compiler["class_groundings"].as_array().ok_or("missing A13b class groups")?;
            let qs=compiler["query_candidates"].as_array().ok_or("missing A13b product plans")?;
            if gs.len()!=2||gs[0]["role"]==gs[1]["role"]||gs.iter().any(|g|g["inventory_closed"]!=false){return Err("A13b class group scope mismatch".into())}
            let a=gs[0]["candidates"].as_array().ok_or("missing first A13b class census")?;let b=gs[1]["candidates"].as_array().ok_or("missing second A13b class census")?;
            if a.is_empty()||b.is_empty()||a.len().checked_mul(b.len())!=Some(qs.len()){return Err("A13b ordered class product census mismatch".into())}
            for ((x,y),q) in a.iter().flat_map(|x|b.iter().map(move|y|(x,y))).zip(qs){
                let constraints=json!([{"role":gs[0]["role"],"class":gs[0]["class"],"candidate":x},{"role":gs[1]["role"],"class":gs[1]["class"],"candidate":y}]);
                if q["class_constraints"]!=constraints||!q["query"].is_object(){return Err("A13b ordered class product plan mismatch".into())}
                digest_rows.push(q.clone());expected.push(json!({"query":q["query"],"class_constraints":constraints}));
            }
        }
        Some("unknown_class_membership")=>{
            if !compiler["query"].is_null()||compiler["query_candidates"].as_array().is_some_and(|x|!x.is_empty()){return Err("A13b unknown class emitted executable plan".into())}
            if let Some(cs)=compiler["class_grounding"]["candidates"].as_array(){
                if !cs.is_empty(){return Err("A13b single class falsely marked unknown".into())}
            }
        }
        Some("unsupported_question"|"missing_reference"|"reference_confirmation_required")=>{},
        _=>return Err("A13b unexpected non-refusal compiler status".into())
    }
    if expected.len()!=executions.len(){return Err("A13b complete execution plan census mismatch".into())}
    for (p,e) in expected.iter().zip(executions){
        if p["query"]!=e["query"]||p["class_constraints"]!=e["class_constraints"]{return Err("A13b ordered execution plan/constraints mismatch".into())}
    }
    Ok((digest_rows,class_census))
}
fn a13b_map_executions(text:&str,joined:&str,id:&str,maps:&[Mapping],snapshot_sha:&str,
                        compiler:&Value,executions:&[Value],graph:usize,alias:Option<usize>,
                        count:&mut usize,limit:usize)->Res<Option<Vec<Value>>>{
    let mut rows=Vec::new();
    if executions.is_empty(){return Ok(Some(rows))}
    let role=compiler["wh_role"].as_str().ok_or("missing A13b wh role")?;
    if !matches!(role,"agent"|"theme"|"recipient"){return Err("unsupported A13b wh role".into())}
    for (j,e) in executions.iter().enumerate(){
        let proof=&e["proof_verification"];
        let query_sha=sha(&e["query"])?;
        if e["conditional_not_answer"]!=true||proof["source_snapshot_sha256"]!=snapshot_sha||
            proof["query_sha256"]!=query_sha||proof["result_sha256"]!=sha(&e["execution"])?||
            proof["world_truth_verified"]!=false||proof["completeness_verified"]!=false{
            return Err("A13b proof receipt scope mismatch".into())
        }
        let answers=mapped_answers(text,joined,id,maps,&e["execution"],role)?;
        if proof["verified_positive_witnesses"].as_u64()!=Some(answers.len() as u64){return Err("A13b witness count mismatch".into())}
        let constraints=e["class_constraints"].as_array().ok_or("missing A13b class constraints")?;
        let checks=e["class_constraint_verifications"].as_array().ok_or("missing A13b class verifications")?;
        if constraints.len()!=checks.len(){return Err("A13b class receipt census mismatch".into())}
        let classes=constraints.iter().zip(checks).map(|(c,v)|{
            if v["class_constraint_verified"]!=true||v["source_snapshot_sha256"]!=snapshot_sha||
                v["query_sha256"]!=query_sha||v["candidate_sha256"]!=sha(&c["candidate"])?||
                v["role"]!=c["role"]||v["class"]!=c["class"]||v["entity"]!=c["candidate"]["entity"]||
                v["world_truth_verified"]!=false||v["inventory_closed"]!=false{
                return Err("A13b class receipt scope mismatch".into())
            }
            Ok(json!({"role":c["role"],"class":c["class"],"entity":c["candidate"]["entity"],
                "original_class_span":remap(text,joined,id,maps,&c["candidate"]["class_evidence"])?}))
        }).collect::<Res<Vec<_>>>()?;
        if !a13b_charge(count,1+answers.len()+classes.len(),limit)?{return Ok(None)}
        rows.push(json!({"retained_candidate_index":graph,"hypothetical_reference_index":alias,
            "execution_index":j,"wh_role":role,"original_coordinate_answers":answers,
            "original_class_evidence":classes,"conditional_not_answer":true}));
    }
    Ok(Some(rows))
}
fn a13b_original_coordinates(text:&str,id:&str,maps:&[Mapping],built:&BuiltDiscourse,report:&Value,limit:usize)->Res<Value>{
    let snapshot_sha=sha(&built.snapshot)?;
    let joined=built.snapshot["source"]["text"].as_str().ok_or("missing joined source")?;
    if built.snapshot["source"]["id"]!=id||built.snapshot["world_commitment"]!=false||
        report["schema"]!="idea-a13b-named-conditional-question-v1"||report["source_snapshot_sha256"]!=snapshot_sha||
        report["world_commitment"]!=false||report["asserted_world_fact"]!=false||report["uses_candidate_scores_for_semantic_choice"]!=false||report["identity_confirmed"]!=false||
        report["referent_census_exhaustive"]!=false||report["complete_candidate_census"]!=false||
        report["complete_answer_verified"]!=false||report["final_answer_verified"]!=false{
        return Err("A13b reader receipt scope mismatch".into())
    }
    let mut payload=report.clone();let receipt=payload.as_object_mut().ok_or("A13b receipt object")?.remove("receipt_sha256").ok_or("missing A13b receipt hash")?;
    if receipt!=sha(&payload)?{return Err("A13b receipt digest mismatch".into())}
    let graphs=report["retained_candidates"].as_array().ok_or("A13b retained graph census")?;
    a13b_validate_mapping(text,joined,id,maps,&built.snapshot)?;
    if report["status"]=="unknown_resource_limit" {
        // Native planning may have emitted a partial hypothesis inventory before
        // refusing. It must not emit executions, and no prefix is remapped.
        for g in graphs {
            if g["executions"]!=json!([])||g["hypothetical_references"].as_array().ok_or("missing refused hypotheses")?.iter().any(|h|h["executions"]!=json!([])){
                return Err("A13b budget refusal exposed executions".into())
            }
        }
        if report["positive_witnesses_emitted"]!=0{return Err("A13b budget refusal exposed witnesses".into())}
        let mut refusal=a13b_map_refusal();
        refusal["reason"]=report["reason"].as_str().map(|x|json!(x)).unwrap_or_else(||json!("A13b_semantic_budget"));
        return Ok(refusal)
    }
    if !matches!(report["status"].as_str(),Some("conditional_candidates_only"|"unsupported_question")){return Err("unknown A13b receipt status".into())}
    let question=report["question"].as_str().ok_or("missing A13b question")?;
    let mut rows=Vec::new();let mut hypotheses=Vec::new();let mut count=0usize;let mut named_count=0usize;let mut witness_count=0usize;let mut typed_plan_count=0usize;
    for (i,g) in graphs.iter().enumerate(){
        if g["retained_index"].as_u64()!=Some(i as u64)||g["conditional_on_graph"]!=true{return Err("A13b retained graph scope mismatch".into())}
        let comp=&g["compiler"];
        let direct=g["executions"].as_array().ok_or("missing A13b direct executions")?;
        let hs=g["hypothetical_references"].as_array().ok_or("missing A13b alias hypotheses")?;
        if matches!(comp["status"].as_str(),Some("reference_confirmation_required"|"missing_reference")){
            let gc=&comp["grounding"];let census=&g["named_reference_census_verification"];
            let candidates=gc["candidates"].as_array().ok_or("missing A13b candidate census")?;
            if !direct.is_empty()||gc["exhaustive"]!=false||gc["requires_explicit_confirmation"]!=true||
                (comp["status"]=="missing_reference")!=candidates.is_empty()||hs.len()!=candidates.len()||
                census["known_local_alias_census_verified"]!=true||census["known_local_candidates"].as_u64()!=Some(candidates.len() as u64)||
                census["candidate_census_sha256"]!=sha(candidates)?||census["source_snapshot_sha256"]!=snapshot_sha||
                census["question_sha256"]!=sha(&question)?||census["identity_confirmed"]!=false||census["referent_census_exhaustive"]!=false{
                return Err("A13b alias census receipt mismatch".into())
            }
            let mention=&gc["question_mention"];
            let surface=question.get(span_range(mention)?).ok_or("invalid named question span")?;
            if mention["surface"]!=surface||census["question_mention"]!=*mention||census["named_role"]!=gc["role"]{
                return Err("A13b question mention receipt mismatch".into())
            }
            named_count=named_count.checked_add(candidates.len()).ok_or("A13b alias count overflow")?;
            for (h_idx,(h,c)) in hs.iter().zip(candidates).enumerate(){
                let key=c["entity"].as_str().ok_or("missing A13b alias entity")?;
                if h["hypothetical_reference"]!=*c||h["identity_confirmed"]!=false||h["referent_census_exhaustive"]!=false||h["conditional_not_answer"]!=true||
                    c["identity_resolved_by_question"]!=false||h["compiler"]["grounding"]["hypothetical_local_choice"]!=key||
                    h["compiler"]["grounding"]["identity_confirmed"]!=false||h["compiler"]["grounding"].get("explicit_caller_choice").is_some(){
                    return Err("A13b alias identity scope mismatch".into())
                }
                let grounds=c["grounds"].as_array().ok_or("missing A13b alias grounds")?;
                if grounds.is_empty()||grounds.iter().any(|s|s["text"]!=surface){return Err("missing A13b exact alias anchors".into())}
                let original=grounds.iter().map(|s|remap(text,joined,id,maps,s)).collect::<Res<Vec<_>>>()?;
                if !a13b_charge(&mut count,1+original.len(),limit)?{return Ok(a13b_map_refusal())}
                hypotheses.push(json!({"retained_candidate_index":i,"hypothetical_reference_index":h_idx,"entity":key,
                    "named_role":gc["role"],"question_mention":mention,"original_reference_grounds":original,
                    "identity_confirmed":false,"referent_census_exhaustive":false,"conditional_not_answer":true}));
                let es=h["executions"].as_array().ok_or("missing A13b alias executions")?;
                let (expected,classes)=a13b_expected_plans(&h["compiler"],es)?;
                if h["compiler"]["status"]=="typed_multi_class_query_candidates"{return Err("unexpected A13b named multi-class plan".into())}
                typed_plan_count=typed_plan_count.checked_add(expected.len()).ok_or("A13b typed plan count overflow")?;
                let plans=&h["exact_named_plan_census_verification"];
                if plans["known_local_positive_plan_census_verified"]!=true||plans["typed_plans"].as_u64()!=Some(expected.len() as u64)||
                    plans["exact_plan_census_sha256"]!=sha(&expected)?||plans["known_positive_class_candidates"].as_u64()!=Some(classes.len() as u64)||
                    plans["known_positive_class_census_sha256"]!=sha(&classes)?||
                    plans["candidate_sha256"]!=sha(c)?||plans["source_snapshot_sha256"]!=snapshot_sha||
                    plans["class_inventory_closed"]!=false||plans["identity_confirmed"]!=false||plans["world_commitment"]!=false{
                    return Err("A13b named plan census receipt mismatch".into())
                }
                let bindings=h["exact_binding_verifications"].as_array().ok_or("missing A13b binding verifications")?;
                if bindings.len()!=es.len(){return Err("A13b binding receipt census mismatch".into())}
                for (b,e) in bindings.iter().zip(es){
                    if b["exact_hypothetical_binding_verified"]!=true||b["identity_confirmed"]!=false||
                        b["world_commitment"]!=false||b["entity"]!=key||b["named_role"]!=gc["role"]||
                        b["candidate_sha256"]!=sha(c)?||b["query_sha256"]!=sha(&e["query"])?{
                        return Err("A13b binding receipt mismatch".into())
                    }
                }
                let Some(mut mapped)=a13b_map_executions(text,joined,id,maps,&snapshot_sha,&h["compiler"],es,i,Some(h_idx),&mut count,limit)? else{return Ok(a13b_map_refusal())};
                witness_count+=answer_count(&mapped);rows.append(&mut mapped);
            }
        }else{
            if !hs.is_empty()||g.get("named_reference_census_verification").is_some(){return Err("A13b unexpected alias hypotheses".into())}
            let (expected,_)=a13b_expected_plans(comp,direct)?;
            typed_plan_count=typed_plan_count.checked_add(expected.len()).ok_or("A13b typed plan count overflow")?;
            let Some(mut mapped)=a13b_map_executions(text,joined,id,maps,&snapshot_sha,comp,direct,i,None,&mut count,limit)? else{return Ok(a13b_map_refusal())};
            witness_count+=answer_count(&mapped);rows.append(&mut mapped);
        }
    }
    if report["known_local_named_alternatives"].as_u64()!=Some(named_count as u64)||report["positive_witnesses_emitted"].as_u64()!=Some(witness_count as u64)||
        report["typed_plans_counted"].as_u64()!=Some(typed_plan_count as u64){return Err("A13b aggregate remap census mismatch".into())}
    Ok(json!({"status":"mapped","rows":rows,"reference_hypotheses":hypotheses,
        "conditional_not_answer":true,"complete_answer_verified":false}))
}
fn answer_count(v:&[Value])->usize{
    v.iter().map(|r|r["original_coordinate_answers"].as_array().map_or(0,Vec::len)).sum()
}
fn base(passage:&str,question:&str)->Res<Value>{
    Ok(json!({"schema":"idea-a9-evidence-reader-v1","status":"unknown",
        "source_sha256":text_sha(passage),"question_sha256":text_sha(question),
        "verified_answers":[],"conditional_alternatives":[],"world_commitment":false,
        "asserted_world_fact":false,"raw_text_persisted":false,"complete_answer_verified":false,
        "unknown_means_no_proved_answer_not_false":true,
        "proof_scope":"positive witness soundness relative to actual learned passage candidates, not truth or full English meaning"}))
}
impl Store{
    /// Ephemeral read of bounded literal positive passage blocks, using actual
    /// registered A7b/A9c priors and typed proof execution. Input is not stored.
    pub fn a9_read_evidence(&self,passage:&str,question:&str)->Res<Value>{
        self.a9_read_evidence_mode(passage,question,false,false)
    }
    /// Retain exact chart-admitted definite references as open, unproved
    /// discourse hypotheses; do not reject a whole block solely for them.
    /// The positive proof checker still requires ALL roles to resolve.
    pub fn a9_read_evidence_references(&self,passage:&str,question:&str)->Res<Value>{
        let mut out=self.a9_read_evidence_mode(passage,question,true,false)?;
        let legacy=out["status"].clone();
        let selected=std::mem::replace(&mut out["verified_answers"],json!([]));
        let has_selected=selected.as_array().is_some_and(|x|!x.is_empty());
        let a13_has_mapped_positive=out["a13_conditional_original_coordinates"]["status"]=="mapped" &&
            out["a13_conditional_original_coordinates"]["rows"].as_array().is_some_and(|rows|rows.iter().any(|r|
                r["original_coordinate_answers"].as_array().is_some_and(|a|!a.is_empty())));
        out["legacy_selected_graph_status"]=legacy.clone();
        out["legacy_selected_graph_witnesses"]=selected;
        out["legacy_selected_graph_witness_scope"]=json!("Conditionally verified relative to a legacy selected learned chart graph; not a score-independent resolution, complete answer, or world fact.");
        if let Some(es)=out.as_object_mut().ok_or("reader object required")?.remove("executions"){
            out["legacy_selected_graph_executions"]=es;
        }
        let a13_budget_refused=out["a13_conditional_execution"]["status"]=="unknown_resource_limit"||
            out["a13_conditional_original_coordinates"]["status"]=="unknown_resource_limit";
        if a13_budget_refused{out["status"]=json!("unknown_resource_limit");out["reason"]=json!("A13_conditional_budget");}
        else if !matches!(legacy.as_str(),Some("unknown_resource_limit"|"reference_confirmation_required"|"missing_reference"|"ambiguous_reference")){
            if a13_has_mapped_positive{out["status"]=json!("conditional_a13_witnesses");}
            else if has_selected{out["status"]=json!("conditional_selected_graph_witnesses");}
        }
        Ok(out)
    }
    /// Distinct opt-in A13b route; no caller-provided identity, no final answer.
    /// A13a/legacy routes retain their exact prior behavior. The actual shared
    /// segmentation/decoder/reference construction runs only once.
    pub fn a9_read_evidence_named_hypotheses(&self,passage:&str,question:&str)->Res<Value>{
        self.a9_read_evidence_mode(passage,question,true,true)
    }
    fn a9_read_evidence_mode(&self,passage:&str,question:&str,open_definites:bool,named_hypotheses:bool)->Res<Value>{
        let mut out=base(passage,question)?;
        let build=if open_definites{build_discourse_reference_candidates}else{build_discourse};
        if open_definites {
            out["schema"]=json!("idea-a13-evidence-reader-reference-candidates-v1");
            out["open_passage_references"]=json!([]);
            out["reference_scope"]=json!("open document-local definite antecedent hypotheses; no identity or closed-world claims");
            out["passage_accounting"]=self.a13_passage_segments(passage)?;
        }
        if named_hypotheses {
            out["schema"]=json!("idea-a13b-evidence-reader-named-hypotheses-v1");
            out["final_answer_verified"]=json!(false);
            out["identity_confirmed"]=json!(false);
            out["referent_census_exhaustive"]=json!(false);
            out["question_syntax_hypotheses_executed"]=json!(false);
            out["reference_scope"]=json!("open local definite and exact-spelling named hypotheses over introduced featureless names in admitted paragraphs, not all raw named occurrences; no identity or closed-world claims");
            out["proof_scope"]=json!("positive witnesses conditional on individual retained learned charts, admitted paragraph candidates and hypothetical local aliases; rejected paragraphs are outside proof scope, no full-source answer or world truth");
        }
        if passage.is_empty()||passage.len()>MAX_BYTES||question.is_empty()||question.len()>2048{
            out["status"]=json!("unknown_resource_limit");out["reason"]=json!("input_budget");return Ok(out)
        }
        // The newer verified syntax inventory is a separate diagnostic, never a
        // license to admit a passage claim or select a semantic interpretation.
        if open_definites&&!named_hypotheses {out["question_syntax_hypotheses"]=self.a9u_reader_syntax_evidence(question)?;}
        let (groups,mut rejections)=segment(passage);
        if groups.iter().map(Vec::len).sum::<usize>()>MAX_SENTENCES{
            out["status"]=json!("unknown_resource_limit");out["reason"]=json!("sentence_count_budget");return Ok(out)
        }
        // Content-local opaque identity, no global key lookup and no Store append.
        let id=format!("a9-reader-{}",text_sha(passage));
        let mut sentences=Vec::new();
        let mut charts=Vec::new();
        let mut maps=Vec::new();
        let mut diagnostics=Vec::new();
        let mut joined_offset=0;
        for group in groups {
            let ss:Vec<String>=group.iter().map(|s|passage[s.original.clone()].to_owned()).collect();
            let cc=ss.iter().map(|s|self.a7b_decode(s)).collect::<Res<Vec<_>>>()?;
            let probe=build(&id,&ss,&cc)?;
            // Reject an entire block if any split fragment fails interpretation;
            // otherwise the split could have removed a governing clause.
            if !probe.snapshot["rejections"].as_array().ok_or("bad block graph")?.is_empty(){
                rejections.push(json!({"block":group[0].block,"reason":"one_or_more_fragments_not_admitted",
                    "original_span":raw_span(passage,group[0].original.start..group.last().unwrap().original.end),
                    "fragment_diagnostics":probe.snapshot["rejections"]}));
                continue
            }
            for ((s,c),segment) in ss.into_iter().zip(cc).zip(group){
                let j=joined_offset..joined_offset+s.len();
                joined_offset=j.end+1;
                diagnostics.push(json!({"block":segment.block,"original_span":raw_span(passage,segment.original.clone()),
                    "joined_start_byte":j.start,"joined_end_byte":j.end,"decoder_status":c["status"],"provenance":c["provenance"]}));
                maps.push(Mapping{original:segment.original,joined:j});
                sentences.push(s);charts.push(c);
            }
        }
        out["admitted_fragments"]=json!(diagnostics);
        out["rejected_blocks"]=json!(rejections);
        if sentences.is_empty(){out["status"]=json!("unsupported_passage");return Ok(out)}
        let built=build(&id,&sentences,&charts)?;
        out["source_snapshot_sha256"]=json!(sha(&built.snapshot)?);
        if open_definites {
            let Some(references)=open_definite_receipts(passage,&id,&maps,&built.snapshot)? else {
                out["status"]=json!("unknown_resource_limit");out["reason"]=json!("open_reference_receipt_budget");return Ok(out)
            };
            out["open_passage_references"]=json!(references);
        }
        out["source_id"]=json!(id);
        out["raw_source_text_persisted"]=json!(false);
        out["joined_coordinate_note"]=json!("Internal evidence receipts refer to an ephemeral newline-joined candidate snapshot; original-coordinate answer spans independently checked against supplied passage.");
        let chart=self.chart_parse(question)?;
        if named_hypotheses {
            let a13b=super::question_compiler::run_a13b(&built,&id,question,&chart)?;
            let mapped=a13b_original_coordinates(passage,&id,&maps,&built,&a13b,MAX_OUTPUT_WITNESSES)?;
            out["status"]=if mapped["status"]=="unknown_resource_limit"{json!("unknown_resource_limit")}
                else if mapped["rows"].as_array().is_some_and(|rows|answer_count(rows)>0){json!("conditional_a13b_witnesses")}
                else{a13b["status"].clone()};
            if mapped["status"]=="unknown_resource_limit"{out["reason"]=mapped["reason"].clone();}
            // No raw proof prefix escapes a local remap budget refusal. The
            // semantic report itself may be attached only intact, or withheld.
            if mapped["status"]=="unknown_resource_limit"&&a13b["status"]!="unknown_resource_limit"{
                out["a13b_conditional_execution_withheld"]=json!(true);
                out["a13b_conditional_execution_receipt_sha256"]=a13b["receipt_sha256"].clone();
            }else{out["a13b_conditional_execution"]=a13b;}
            out["a13b_conditional_original_coordinates"]=mapped;
            out["question_chart_provenance"]=chart["provenance"].clone();
            return Ok(out)
        }
        if open_definites {
            let a13=super::question_compiler::run_a13(&built,&id,question,&chart,None)?;
            out["a13_conditional_original_coordinates"]=a13_original_coordinates(passage,&id,&maps,&built,&a13)?;
            out["a13_conditional_execution"]=a13;
        }
        let compiled=compile(question,&id,&chart,&built.snapshot,None)?;
        out["question_compiler"]=compiled.clone();
        out["question_chart_provenance"]=chart["provenance"].clone();
        out["question_meaning_graph"]=chart["meaning_graph"].clone();
        let status=compiled["status"].as_str().unwrap_or("unsupported_question");
        if status=="reference_confirmation_required"{
            let candidates=compiled["grounding"]["candidates"].as_array().ok_or("missing reference alternatives")?;
            if candidates.len()>MAX_REFERENCE_ALTERNATIVES{
                out["status"]=json!("unknown_resource_limit");out["reason"]=json!("reference_alternative_budget");return Ok(out)
            }
            let mut hypotheses=Vec::new();
            let joined=built.snapshot["source"]["text"].as_str().ok_or("missing source")?;
            for c in candidates {
                let key=c["entity"].as_str().ok_or("missing local candidate ID")?;
                let local=compile(question,&id,&chart,&built.snapshot,Some(key))?;
                let executions=execute(passage,&id,&maps,&built,&local)?;
                let grounds=c["grounds"].as_array().ok_or("missing alias candidate grounds")?.iter()
                    .map(|g|remap(passage,joined,&id,&maps,g)).collect::<Res<Vec<_>>>()?;
                hypotheses.push(json!({"hypothetical_reference":key,"original_reference_grounds":grounds,
                    "identity_confirmed":false,"compiler_candidate_status":local["status"],"executions":executions,
                    "conditional_not_answer":true}));
            }
            let count:usize=hypotheses.iter().map(|h|h["executions"].as_array().map_or(0,|x|answer_count(x))).sum();
            if count>MAX_OUTPUT_WITNESSES{out["status"]=json!("unknown_resource_limit");out["reason"]=json!("witness_output_budget");return Ok(out)}
            out["status"]=json!("reference_confirmation_required");
            out["conditional_alternatives"]=json!(hypotheses);
        }else if matches!(status,"typed_query_candidate"|"typed_class_query_candidates"){
            let executions=execute(passage,&id,&maps,&built,&compiled)?;
            if answer_count(&executions)>MAX_OUTPUT_WITNESSES{
                out["status"]=json!("unknown_resource_limit");out["reason"]=json!("witness_output_budget");return Ok(out)
            }
            let answers:Vec<_>=executions.iter().flat_map(|x|x["original_coordinate_answers"].as_array().into_iter().flatten().cloned()).collect();
            out["status"]=json!(if !answers.is_empty(){"supported_by_passage_candidates"}
                else if executions.iter().any(|x|x["joined_coordinate_execution"]["status"]=="unknown_resource_limit"){"unknown_resource_limit"}
                else if executions.iter().any(|x|x["joined_coordinate_execution"]["status"]=="ambiguous_reference"){"ambiguous_reference"}
                else{"unknown"});
            out["verified_answers"]=json!(answers);
            out["executions"]=json!(executions);
        }else{
            out["status"]=json!(status);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn exact_original_segments_and_failed_scope_fragments(){
        let p="  Néva helped Oril.  Télin helped a dog.\n\n  Dr. Mivaro helped a cat.\n\nShe said that\nOril helped Néva.  ";
        let (g,_)=segment(p);
        assert_eq!(g.len(),3);
        assert_eq!(&p[g[0][0].original.clone()],"Néva helped Oril.");
        assert_eq!(&p[g[0][1].original.clone()],"Télin helped a dog.");
        // Abbreviation is only a split hypothesis; later full-block semantic
        // admission must reject the isolated title.
        assert_eq!(&p[g[1][0].original.clone()],"Dr.");
        assert_eq!(&p[g[2][0].original.clone()],"She said that\nOril helped Néva.");
        assert_eq!(segment("Néva helped Oril. and Télin helped a dog.").1.len(),1);
        assert_eq!(segment("She said: Néva helped Oril.").1.len(),1);
    }
    #[test]
    fn remap_checks_unicode_and_rejects_stale_or_cross_sentence_evidence(){
        let p="  Éla arrived.  \n\n Oril left. ";
        let joined="Éla arrived.\nOril left.";
        let a=p.find("Éla").unwrap();let b=p.find("Oril").unwrap();
        let k="Éla arrived.".len();
        let maps=vec![Mapping{original:a..a+k,joined:0..k},Mapping{original:b..b+"Oril left.".len(),joined:k+1..joined.len()}];
        let good=json!({"source":"local","start_byte":0,"end_byte":"Éla".len(),"text":"Éla"});
        assert_eq!(remap(p,joined,"local",&maps,&good).unwrap()["start_byte"],a);
        let mut bad=good.clone();bad["source"]=json!("other");
        assert!(remap(p,joined,"local",&maps,&bad).is_err());
        bad=good.clone();bad["end_byte"]=json!(1);
        assert!(remap(p,joined,"local",&maps,&bad).is_err());
        bad=good.clone();bad["text"]=json!("stale");
        assert!(remap(p,joined,"local",&maps,&bad).is_err());
        let cross=json!({"source":"local","start_byte":0,"end_byte":joined.len(),"text":joined});
        assert!(remap(p,joined,"local",&maps,&cross).is_err());
    }
    fn authored_named_chart(text:&str,name:&str,det:&str,noun:&str)->Value{
        let parts=[name,"helped",det,noun,"."];let mut offset=0;
        let tokens=parts.iter().enumerate().map(|(i,p)|{let start=offset+text[offset..].find(*p).unwrap();offset=start+p.len();json!({"index":i,"surface":p,"start_byte":start,"end_byte":offset})}).collect::<Vec<_>>();
        json!({"input":text,"chart_input":parts.join(" "),"token_spans":tokens,"status":"candidate","root":{"Var":1},
            "meaning_graph":[{"p":"help","suffix":". agent","args":[{"Var":1},{"Name":name}],"def":false},
                {"p":"help","suffix":". theme","args":[{"Var":1},{"Var":3}],"def":false},
                {"p":noun,"suffix":"","args":[{"Var":3}],"def":det=="the"}],"extensional_projection":"candidate extensional proposition",
            "provenance":{"registered":true,"asserted_world_fact":false,"source":"source:phase33-chart","grammar_digest":"authored-schema-probe"}})
    }
    #[test]
    fn definite_receipt_checks_exact_utf8_census_and_rejects_tampering(){
        let s=["Néva helped a dog.".to_owned(),"Oril helped the dog.".to_owned()];
        let text=format!("  {}   {}  ",s[0],s[1]);
        let maps=vec![Mapping{original:2..2+s[0].len(),joined:0..s[0].len()},
            Mapping{original:5+s[0].len()..5+s[0].len()+s[1].len(),joined:s[0].len()+1..s[0].len()+1+s[1].len()}];
        let charts=[authored_named_chart(&s[0],"Néva","a","dog"),authored_named_chart(&s[1],"Oril","the","dog")];
        let built=build_discourse_reference_candidates("p",&s,&charts).unwrap();
        let receipts=open_definite_receipts(&text,"p",&maps,&built.snapshot).unwrap().unwrap();
        assert_eq!(receipts.len(),1);let r=&receipts[0];assert_eq!(r["mention"]["text"],"the dog");assert_eq!(r["candidates"].as_array().unwrap().len(),3);
        assert_eq!(r["candidates"][0]["introduction"]["text"],"Néva");
        assert_eq!(r["candidates"][0]["class_evidence"],"unknown_class");
        assert_eq!(r["candidates"][1]["class_evidence"],"positive_class_feature");
        assert_eq!(r["identity_confirmed"],false);assert_eq!(r["antecedent_domain_closed"],false);
        for (path,new) in [
            ("/observations/1/status",json!("typed_passage_candidate")),
            ("/observations/1/status",json!("abstain")),
            ("/observations/1/status",json!("unknown_status")),
            ("/observations",json!([built.snapshot["observations"][0].clone()])),
            ("/observations/1/reference_diagnostics",json!([])),
            ("/observations/1/reference_diagnostics/0/candidate_ids",json!([1])),
            ("/observations/1/reference_diagnostics/0/required_class_features",json!(["cat"])),
            ("/observations/1/reference_diagnostics/0/mention/start_byte",json!(0)),
            ("/observations/1/claim/theme/exhaustive",json!(true)),
            ("/observations/1/claim/theme/resolved",json!(1)),
            ("/observations/1/claim/theme/grounds",json!([])),
            ("/observations/1/chart_candidate/meaning_graph/2/p",json!("cat")),
            ("/entities/1/introduced/source",json!("other")),
        ] {let mut changed=built.snapshot.clone();*changed.pointer_mut(path).unwrap()=new;
            assert!(open_definite_receipts(&text,"p",&maps,&changed).is_err(),"accepted tamper: {path}");}
    }
    #[test]
    fn definite_receipt_budget_refuses_large_candidate_census(){
        let mut ss=Vec::new();let mut charts=Vec::new();
        for i in 0..22 {
            let name=format!("Name{i}");let det=if i<12{"a"}else{"the"};let sentence=format!("{name} helped {det} dog.");
            charts.push(authored_named_chart(&sentence,&name,det,"dog"));ss.push(sentence);
        }
        let text=ss.join("\n");let mut offset=0;
        let maps=ss.iter().map(|s|{let span=offset..offset+s.len();offset=span.end+1;Mapping{original:span.clone(),joined:span}}).collect::<Vec<_>>();
        let built=build_discourse_reference_candidates("p",&ss,&charts).unwrap();
        assert_eq!(built.snapshot["conditional_sentences"],10);
        assert!(open_definite_receipts(&text,"p",&maps,&built.snapshot).unwrap().is_none());
    }
    #[test]
    fn actual_open_definite_reader_preserves_neighbor_without_identity(){
        let Some(p)=std::env::var_os("IDEA_A9_READER_SMOKE_DB")else{return};
        let store=Store::open(&std::path::PathBuf::from(p)).unwrap();let before=store.book.clone();
        let text="  Néva helped a dog.   Oril helped the dog.  ";let q="Who helped a dog?";
        let old=store.a9_read_evidence(text,q).unwrap();
        assert_eq!(old["status"],"unsupported_passage","{old}");
        let r=store.a9_read_evidence_references(text,q).unwrap();
        assert!(matches!(r["status"].as_str(),Some("conditional_a13_witnesses"|"conditional_selected_graph_witnesses")),"{r}");
        assert_eq!(r["verified_answers"],json!([]),"{r}");
        assert_eq!(r["legacy_selected_graph_witnesses"].as_array().unwrap().len(),1,"{r}");
        assert_eq!(r["legacy_selected_graph_witnesses"][0]["answer_spans"][0]["text"],"Néva");
        assert_eq!(r["open_passage_references"][0]["mention"]["text"],"the dog");
        assert_eq!(r["open_passage_references"][0]["identity_confirmed"],false);
        assert_eq!(r["complete_answer_verified"],false);assert_eq!(r["world_commitment"],false);
        let blocked=store.a9_read_evidence_references("Néva helped a dog. Oril did not help a dog.",q).unwrap();
        assert_eq!(blocked["status"],"unsupported_passage","{blocked}");assert_eq!(blocked["verified_answers"],json!([]));
        let same=store.a9_read_evidence_references(text,q).unwrap();assert_eq!(r,same);
        assert_eq!(store.book,before,"reader writes are prohibited");
    }
    fn a13b_authored_chart(text:&str,root:usize,atoms:Vec<Value>,q:bool)->Value{
        let graph=json!({"root":{"Var":root},"root_lemma":"give","meaning_graph":atoms,"evidence_score":1,"role_transfers":0,
            "extensional_projection":if q{Value::Null}else{json!("authored extensional projection")},
            "definite_presupposition_anchors":if q{Value::Null}else{json!([])}});
        let mut c=graph.clone();let ts=super::super::chart::token_spans(text);
        c["input"]=json!(text);c["token_spans"]=ts.clone();c["chart_input"]=json!(ts.as_array().unwrap().iter().map(|t|t["surface"].as_str().unwrap()).collect::<Vec<_>>().join(" "));
        c["status"]=json!("candidate");c["candidates"]=json!([graph]);
        c["provenance"]=json!({"registered":true,"source":"source:phase33-chart","asserted_world_fact":false,"grammar_digest":"authored-schema-probe"});c
    }
    fn a13b_atom(p:&str,s:&str,args:Vec<Value>)->Value{json!({"p":p,"suffix":s,"args":args,"def":false})}
    fn a13b_give(name:&str,theme:&str,recipient:&str)->(String,Value){
        let s=format!("{name} gave a {theme} to a {recipient}.");let v=|i|json!({"Var":i});let n=|s:&str|json!({"Name":s});
        let c=a13b_authored_chart(&s,1,vec![a13b_atom(theme,"",vec![v(3)]),a13b_atom(recipient,"",vec![v(6)]),
            a13b_atom("give",". agent",vec![v(1),n(name)]),a13b_atom("give",". theme",vec![v(1),v(3)]),a13b_atom("give",". recipient",vec![v(1),v(6)])],false);(s,c)
    }
    fn a13b_give_question(name:&str,class:&str)->(String,Value){
        let q=format!("What did {name} give to a {class}?");let v=|i|json!({"Var":i});let n=|s:&str|json!({"Name":s});
        let c=a13b_authored_chart(&q,3,vec![a13b_atom(class,"",vec![v(6)]),a13b_atom("give",". agent",vec![v(3),n(name)]),
            a13b_atom("give",". theme",vec![v(3),n("?")]),a13b_atom("give",". recipient",vec![v(3),v(6)])],true);(q,c)
    }
    fn a13b_remap_fixture()->(String,Vec<Mapping>,BuiltDiscourse){
        let (ss,cc):(Vec<_>,Vec<_>)=[a13b_give("Amélie","ring","girl"),a13b_give("Léna","coin","girl")].into_iter().unzip();
        let text=format!("  {}   \n\n {}  ",ss[0],ss[1]);
        let a=text.find(&ss[0]).unwrap();let b=text.find(&ss[1]).unwrap();
        let maps=vec![Mapping{original:a..a+ss[0].len(),joined:0..ss[0].len()},Mapping{original:b..b+ss[1].len(),joined:ss[0].len()+1..ss[0].len()+1+ss[1].len()}];
        let built=build_discourse_reference_candidates("a13b-fixture",&ss,&cc).unwrap();(text,maps,built)
    }
    fn a13b_reseal(report:&mut Value){report.as_object_mut().unwrap().remove("receipt_sha256");report["receipt_sha256"]=json!(sha(report).unwrap());}
    #[test]
    fn a13b_maps_exact_alias_class_and_answer_with_no_identity_or_union(){
        let (text,maps,built)=a13b_remap_fixture();let (q,chart)=a13b_give_question("Amélie","girl");
        let report=super::super::question_compiler::run_a13b(&built,"a13b-fixture",&q,&chart).unwrap();let before=report.clone();
        let mapped=a13b_original_coordinates(&text,"a13b-fixture",&maps,&built,&report,MAX_OUTPUT_WITNESSES).unwrap();
        assert_eq!(report,before);assert_eq!(mapped["status"],"mapped");assert_eq!(mapped["conditional_not_answer"],true);
        let h=&mapped["reference_hypotheses"][0];assert_eq!(h["identity_confirmed"],false);assert_eq!(h["referent_census_exhaustive"],false);
        assert_eq!(h["original_reference_grounds"][0]["text"],"Amélie");assert_eq!(h["original_reference_grounds"][0]["start_byte"],2);
        let rows=mapped["rows"].as_array().unwrap();assert_eq!(rows.len(),2);
        assert!(rows.iter().all(|r|r["retained_candidate_index"]==0&&r["hypothetical_reference_index"]==0&&r["conditional_not_answer"]==true));
        let mut answer_spans=rows.iter().flat_map(|r|r["original_coordinate_answers"].as_array().unwrap()).flat_map(|a|a["answer_spans"].as_array().unwrap());
        let ans=answer_spans.next().unwrap();assert_eq!(ans["text"],"a ring");assert_eq!(&text[span_range(ans).unwrap()],"a ring");assert!(answer_spans.next().is_none());
        for row in rows{let c=&row["original_class_evidence"][0]["original_class_span"];assert_eq!(&text[span_range(c).unwrap()],"a girl");}
        // Missing class still preserves a known local alias hypothesis, not a proof.
        let (q,chart)=a13b_give_question("Amélie","boy");let report=super::super::question_compiler::run_a13b(&built,"a13b-fixture",&q,&chart).unwrap();
        let mapped=a13b_original_coordinates(&text,"a13b-fixture",&maps,&built,&report,MAX_OUTPUT_WITNESSES).unwrap();
        assert_eq!(mapped["reference_hypotheses"].as_array().unwrap().len(),1);assert_eq!(mapped["rows"],json!([]));
    }
    #[test]
    fn a13b_remaps_each_retained_graph_independently(){
        let (text,maps,built)=a13b_remap_fixture();let (q,mut chart)=a13b_give_question("Amélie","girl");
        let mut other=chart["candidates"][0].clone();
        other["meaning_graph"][1]["args"][1]=json!({"Name":"?"});
        other["meaning_graph"][2]["args"][1]=json!({"Name":"Amélie"});
        other["evidence_score"]=json!(0);chart["candidates"].as_array_mut().unwrap().push(other);
        let report=super::super::question_compiler::run_a13b(&built,"a13b-fixture",&q,&chart).unwrap();
        let mapped=a13b_original_coordinates(&text,"a13b-fixture",&maps,&built,&report,MAX_OUTPUT_WITNESSES).unwrap();
        let hs=mapped["reference_hypotheses"].as_array().unwrap();assert_eq!(hs.len(),2);
        assert_eq!(hs[0]["retained_candidate_index"],0);assert_eq!(hs[1]["retained_candidate_index"],1);
        assert_eq!(hs[0]["hypothetical_reference_index"],0);assert_eq!(hs[1]["hypothetical_reference_index"],0);
        assert_eq!(hs[0]["named_role"],"agent");assert_eq!(hs[1]["named_role"],"theme");
        let rows=mapped["rows"].as_array().unwrap();assert_eq!(rows.len(),4);
        assert_eq!(rows.iter().filter(|r|r["retained_candidate_index"]==0).count(),2);
        assert!(rows.iter().filter(|r|r["retained_candidate_index"]==1).all(|r|r["original_coordinate_answers"]==json!([])));
        assert_eq!(answer_count(rows),1);
    }
    #[test]
    fn a13b_remap_rejects_resealed_scope_and_coordinate_tampering_and_discards_budget_prefix(){
        let (text,maps,built)=a13b_remap_fixture();let (q,chart)=a13b_give_question("Amélie","girl");
        let report=super::super::question_compiler::run_a13b(&built,"a13b-fixture",&q,&chart).unwrap();
        for (path,new) in [
            ("/identity_confirmed",json!(true)),
            ("/retained_candidates/0/hypothetical_references/0/identity_confirmed",json!(true)),
            ("/retained_candidates/0/hypothetical_references/0/hypothetical_reference/grounds/0/start_byte",json!(1)),
            ("/retained_candidates/0/hypothetical_references/0/exact_named_plan_census_verification/typed_plans",json!(1)),
            ("/retained_candidates/0/hypothetical_references/0/executions/0/proof_verification/result_sha256",json!("bad")),
            ("/retained_candidates/0/hypothetical_references/0/executions/0/class_constraints/0/candidate/class_evidence/source",json!("other")),
            ("/retained_candidates/0/hypothetical_references",json!([])),
        ]{let mut bad=report.clone();*bad.pointer_mut(path).unwrap()=new;a13b_reseal(&mut bad);
            assert!(a13b_original_coordinates(&text,"a13b-fixture",&maps,&built,&bad,MAX_OUTPUT_WITNESSES).is_err(),"accepted {path}");}
        let small=a13b_original_coordinates(&text,"a13b-fixture",&maps,&built,&report,3).unwrap();
        assert_eq!(small["status"],"unknown_resource_limit");assert_eq!(small["rows"],json!([]));assert_eq!(small["reference_hypotheses"],json!([]));
        // Simulate native refusal after hypotheses were planned: no mapped prefix.
        let mut refused=report.clone();refused["status"]=json!("unknown_resource_limit");refused["positive_witnesses_emitted"]=json!(0);a13b_reseal(&mut refused);
        assert!(a13b_original_coordinates(&text,"a13b-fixture",&maps,&built,&refused,MAX_OUTPUT_WITNESSES).is_err(),"refusal leaked executions");
        refused["retained_candidates"][0]["hypothetical_references"][0]["executions"]=json!([]);a13b_reseal(&mut refused);
        let mapped=a13b_original_coordinates(&text,"a13b-fixture",&maps,&built,&refused,MAX_OUTPUT_WITNESSES).unwrap();
        assert_eq!(mapped["status"],"unknown_resource_limit");assert_eq!(mapped["rows"],json!([]));assert_eq!(mapped["reference_hypotheses"],json!([]));
    }
    #[test]
    fn a13b_rejects_jointly_omitted_named_and_direct_zero_witness_plans(){
        let (text,maps,built)=a13b_remap_fixture();let (q,chart)=a13b_give_question("Amélie","girl");
        let named=super::super::question_compiler::run_a13b(&built,"a13b-fixture",&q,&chart).unwrap();
        let mut bad=named.clone();let h=&mut bad["retained_candidates"][0]["hypothetical_references"][0];
        assert_eq!(h["executions"].as_array().unwrap().len(),2);
        assert_eq!(h["executions"][1]["execution"]["answers"],json!([]));
        h["executions"].as_array_mut().unwrap().pop();h["exact_binding_verifications"].as_array_mut().unwrap().pop();
        h["exact_named_plan_census_verification"]["typed_plans"]=json!(1);bad["typed_plans_counted"]=json!(1);a13b_reseal(&mut bad);
        assert!(a13b_original_coordinates(&text,"a13b-fixture",&maps,&built,&bad,MAX_OUTPUT_WITNESSES).is_err());
        for (path,new) in [
            ("/retained_candidates/0/hypothetical_references/0/exact_named_plan_census_verification/exact_plan_census_sha256",json!("bad")),
            ("/retained_candidates/0/hypothetical_references/0/exact_named_plan_census_verification/known_positive_class_census_sha256",json!("bad")),
            ("/retained_candidates/0/hypothetical_references/0/exact_binding_verifications/0/candidate_sha256",json!("bad")),
            ("/typed_plans_counted",json!(1)),("/asserted_world_fact",json!(true)),("/uses_candidate_scores_for_semantic_choice",json!(true)),
        ]{let mut bad=named.clone();*bad.pointer_mut(path).unwrap()=new;a13b_reseal(&mut bad);
            assert!(a13b_original_coordinates(&text,"a13b-fixture",&maps,&built,&bad,MAX_OUTPUT_WITNESSES).is_err(),"accepted {path}");}
        let q="Who gave a girl?";let v=|i|json!({"Var":i});let n=|s:&str|json!({"Name":s});
        let chart=a13b_authored_chart(q,1,vec![a13b_atom("girl","",vec![v(3)]),a13b_atom("give",". agent",vec![v(1),n("?")]),a13b_atom("give",". theme",vec![v(1),v(3)])],true);
        let direct=super::super::question_compiler::run_a13b(&built,"a13b-fixture",q,&chart).unwrap();
        let es=direct["retained_candidates"][0]["executions"].as_array().unwrap();assert_eq!(es.len(),2);assert!(es.iter().all(|e|e["execution"]["answers"]==json!([])));
        let mapped=a13b_original_coordinates(&text,"a13b-fixture",&maps,&built,&direct,MAX_OUTPUT_WITNESSES).unwrap();assert_eq!(mapped["rows"].as_array().unwrap().len(),2);
        let mut bad=direct.clone();bad["retained_candidates"][0]["executions"].as_array_mut().unwrap().pop();a13b_reseal(&mut bad);
        assert!(a13b_original_coordinates(&text,"a13b-fixture",&maps,&built,&bad,MAX_OUTPUT_WITNESSES).is_err());
        bad["typed_plans_counted"]=json!(1);a13b_reseal(&mut bad);
        assert!(a13b_original_coordinates(&text,"a13b-fixture",&maps,&built,&bad,MAX_OUTPUT_WITNESSES).is_err());
    }
    #[test]
    fn a13b_rejects_swapped_identical_raw_sentence_occurrences(){
        let (s,c)=a13b_give("Amélie","ring","girl");let ss=[s.clone(),s.clone()];let cc=[c.clone(),c];
        let text=format!("  {s}   \n\n {s}  ");let a=text.find(&s).unwrap();let b=text.rfind(&s).unwrap();
        let maps=vec![Mapping{original:a..a+s.len(),joined:0..s.len()},Mapping{original:b..b+s.len(),joined:s.len()+1..2*s.len()+1}];
        let built=build_discourse_reference_candidates("a13b-fixture",&ss,&cc).unwrap();let (q,chart)=a13b_give_question("Amélie","girl");
        let report=super::super::question_compiler::run_a13b(&built,"a13b-fixture",&q,&chart).unwrap();
        assert!(a13b_original_coordinates(&text,"a13b-fixture",&maps,&built,&report,MAX_OUTPUT_WITNESSES).is_ok());
        let mut swapped=maps.clone();swapped[0].original=maps[1].original.clone();swapped[1].original=maps[0].original.clone();
        assert!(a13b_original_coordinates(&text,"a13b-fixture",&swapped,&built,&report,MAX_OUTPUT_WITNESSES).is_err());
        let mut dup=maps.clone();dup[1].original=maps[0].original.clone();
        assert!(a13b_original_coordinates(&text,"a13b-fixture",&dup,&built,&report,MAX_OUTPUT_WITNESSES).is_err());
    }
    #[test]
    fn actual_a13b_named_reader_remains_conditional_and_rejects_unsupported_scope(){
        let Some(p)=std::env::var_os("IDEA_A9_READER_SMOKE_DB")else{return};
        let store=Store::open(&std::path::PathBuf::from(p)).unwrap();let before=store.book.clone();
        let text="   Emma gave a book to a boy.  ";let q="What did Emma give to a boy?";
        let got=store.a9_read_evidence_named_hypotheses(text,q).unwrap();
        assert_eq!(got["status"],"conditional_a13b_witnesses","{got}");assert_eq!(got["verified_answers"],json!([]));
        assert_eq!(got["identity_confirmed"],false);assert_eq!(got["final_answer_verified"],false);assert_eq!(got["world_commitment"],false);
        let mapped=&got["a13b_conditional_original_coordinates"];
        let r=&mapped["reference_hypotheses"][0]["original_reference_grounds"][0];assert_eq!(r["text"],"Emma");assert_eq!(r["start_byte"],3);
        assert!(mapped["rows"].as_array().unwrap().iter().flat_map(|r|r["original_coordinate_answers"].as_array().unwrap()).any(|a|a["answer_spans"][0]["text"]=="a book"));
        assert_eq!(got,store.a9_read_evidence_named_hypotheses(text,q).unwrap());
        let blocked=store.a9_read_evidence_named_hypotheses("Emma gave a book to a boy. Emma did not give a coin to a boy.",q).unwrap();
        assert_eq!(blocked["status"],"unsupported_passage","{blocked}");assert_eq!(blocked["verified_answers"],json!([]));assert!(blocked.get("a13b_conditional_execution").is_none());
        assert_eq!(store.book,before,"A13b raw reader must not write graph records");
    }
    #[test]
    fn actual_registered_priors_ephemeral_reader(){
        let Some(p)=std::env::var_os("IDEA_A9_READER_SMOKE_DB")else{
            eprintln!("no disposable registered development DB; A9 reader actual smoke not run");return;
        };
        let path=std::path::PathBuf::from(p);
        let store=Store::open(&path).unwrap();
        let before=store.book.clone();
        let passage="  Néva helped a dog.   Télin helped a cat.\n\nMivaro did not help a dog.\n\nOril helped a dog. ";
        let q="Who helped a dog?";
        let v=store.a9_read_evidence(passage,q).unwrap();
        assert_eq!(v["status"],"supported_by_passage_candidates","{v}");
        assert_eq!(v["verified_answers"].as_array().unwrap().len(),2,"{v}");
        let mut names=Vec::new();
        for a in v["verified_answers"].as_array().unwrap(){
            for s in a["answer_spans"].as_array().unwrap(){
                let r=span_range(s).unwrap();assert_eq!(&passage[r],s["text"].as_str().unwrap());
                names.push(s["text"].as_str().unwrap());
            }
        }
        names.sort();assert_eq!(names,["Néva","Oril"]);
        assert_eq!(v["rejected_blocks"].as_array().unwrap().len(),1);
        assert_eq!(v["world_commitment"],false);
        let conditional=store.a9_read_evidence("  Néva helped Oril. ", "Who helped Oril?").unwrap();
        assert_eq!(conditional["status"],"reference_confirmation_required","{conditional}");
        assert_eq!(conditional["verified_answers"],json!([]));
        assert_eq!(conditional["conditional_alternatives"][0]["identity_confirmed"],false);
        assert_eq!(conditional["conditional_alternatives"][0]["executions"][0]["original_coordinate_answers"][0]["answer_spans"][0]["text"],"Néva");
        let absent=store.a9_read_evidence("Télin helped Mivaro.","Who helped Oril?").unwrap();
        assert_eq!(absent["status"],"missing_reference","{absent}");
        assert_eq!(absent["verified_answers"],json!([]));
        let unsupported=store.a9_read_evidence("Dr. Néva helped a dog.","Who helped a dog?").unwrap();
        assert_eq!(unsupported["status"],"unsupported_passage","{unsupported}");
        assert_eq!(unsupported["verified_answers"],json!([]));
        let wrap=store.a9_read_evidence("She said that\nNéva helped a dog.","Who helped a dog?").unwrap();
        assert_eq!(wrap["status"],"unsupported_passage","{wrap}");
        let repeat=store.a9_read_evidence(passage,q).unwrap();
        assert_eq!(v,repeat,"reader must not depend on prior request");
        assert_eq!(store.book,before,"reader appended or modified records");
    }
}
