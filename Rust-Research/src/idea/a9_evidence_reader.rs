//! A9 passage reader: bounded, ephemeral, learned positive event questions.
//! No passage writes, no answer from lexical overlap, no implicit identity.
use super::{Res,Store,sha};
use super::discourse_adapter::{BuiltDiscourse,build_discourse};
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
        let mut out=base(passage,question)?;
        if passage.is_empty()||passage.len()>MAX_BYTES||question.is_empty()||question.len()>2048{
            out["status"]=json!("unknown_resource_limit");out["reason"]=json!("input_budget");return Ok(out)
        }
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
            let probe=build_discourse(&id,&ss,&cc)?;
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
        let built=build_discourse(&id,&sentences,&charts)?;
        out["source_snapshot_sha256"]=json!(sha(&built.snapshot)?);
        out["source_id"]=json!(id);
        out["raw_source_text_persisted"]=json!(false);
        out["joined_coordinate_note"]=json!("Internal evidence receipts refer to an ephemeral newline-joined candidate snapshot; original-coordinate answer spans independently checked against supplied passage.");
        let chart=self.chart_parse(question)?;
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
