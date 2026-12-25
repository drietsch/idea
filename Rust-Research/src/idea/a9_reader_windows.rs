//! Conservative window-local passage evidence. Windows consist only of whole
//! explicitly delimited blocks, are disjoint, and never imply document-global
//! reference, truth, answer completeness or inference. No Store writes.
use super::{Res,Store,sha};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::BTreeMap;
use std::io::{self,Write};
use std::ops::Range;
use std::time::{Duration,Instant};

const MAX_PASSAGE_BYTES:usize=256*1024;
const MAX_QUESTION_BYTES:usize=2048;
const MAX_BLOCKS:usize=512;
// These conservative bounds are no greater than the existing A9 local reader.
const MAX_WINDOW_BYTES:usize=16_384;
const MAX_WINDOW_PERIODS:usize=32;
const MAX_LOCAL_CALLS:usize=32;
const MAX_EXPORTED_CANDIDATES:usize=256;
const MAX_EXPORTED_WITNESSES:usize=512;
const MAX_WINDOW_OUTPUT_BYTES:usize=512*1024;
const MAX_OUTPUT_BYTES:usize=2*1024*1024;
const METADATA_RESERVE:usize=256*1024;
// Cooperative limit: do not schedule another synchronous already-bounded local
// reader after this elapsed time. It does NOT interrupt an in-progress call.
const MAX_SCHEDULE_ELAPSED:Duration=Duration::from_secs(30);

pub(super) fn text_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn span_meta(r:&Range<usize>)->Value{json!({"start_byte":r.start,"end_byte":r.end})}
fn range(v:&Value)->Res<Range<usize>>{
    let a:usize=v["start_byte"].as_u64().ok_or("missing source span start")?.try_into()?;
    let b:usize=v["end_byte"].as_u64().ok_or("missing source span end")?.try_into()?;
    if a>=b{return Err("empty or inverted source span".into())}
    Ok(a..b)
}
fn local_id_ok(id:&str,source:&str,kind:&str)->bool{
    let prefix=format!("discourse:{source}:{kind}:");
    id.strip_prefix(&prefix).is_some_and(|tail|!tail.is_empty()&&tail.bytes().all(|c|c.is_ascii_digit()))
}
fn str_field<'a>(v:&'a Value,k:&str)->Res<&'a str>{
    v[k].as_str().ok_or_else(||format!("missing local string {k}").into())
}
fn array<'a>(v:&'a Value,k:&str)->Res<&'a Vec<Value>>{
    v[k].as_array().ok_or_else(||format!("missing local array {k}").into())
}

#[derive(Clone,Debug)]
pub(super) struct Block{pub(super) index:usize,pub(super) range:Range<usize>,pub(super) periods:usize}
#[derive(Clone,Debug)]
pub(super) struct Window{pub(super) index:usize,pub(super) range:Range<usize>,pub(super) blocks:Vec<usize>,pub(super) periods:usize}
#[derive(Clone,Debug)]
pub(super) struct Withheld{pub(super) block:Block,pub(super) reason:&'static str}
#[derive(Debug)]
pub(super) struct Plan{pub(super) blocks:usize,pub(super) windows:Vec<Window>,pub(super) withheld:Vec<Withheld>}

fn blocks(p:&str)->Res<Vec<Block>>{
    let mut out=Vec::new();
    let mut offset=0usize;
    let mut start=None;
    // Exactly the same explicit blank-line boundary convention as the local
    // reader. Never interpret a soft line wrap as a document block boundary.
    for line in p.split_inclusive('\n'){
        if line.trim().is_empty(){
            if let Some(a)=start.take(){
                let r=a..offset;
                let periods=p[r.clone()].bytes().filter(|c|*c==b'.').count();
                out.push(Block{index:out.len(),range:r,periods});
                if out.len()>MAX_BLOCKS{return Err("explicit block budget exceeded".into())}
            }
        }else if start.is_none(){start=Some(offset)}
        offset+=line.len();
    }
    if let Some(a)=start{
        let r=a..p.len();
        let periods=p[r.clone()].bytes().filter(|c|*c==b'.').count();
        out.push(Block{index:out.len(),range:r,periods});
    }
    if out.len()>MAX_BLOCKS{return Err("explicit block budget exceeded".into())}
    Ok(out)
}

pub(super) fn plan(p:&str)->Res<Plan>{
    let blocks=blocks(p)?;
    let mut windows:Vec<Window>=Vec::new();
    let mut withheld=Vec::new();
    let mut current:Option<Window>=None;
    let finish=|windows:&mut Vec<Window>,current:&mut Option<Window>|{
        if let Some(mut w)=current.take(){w.index=windows.len();windows.push(w);}
    };
    for block in blocks.iter().cloned(){
        let reason=if block.range.len()>MAX_WINDOW_BYTES{Some("whole_block_byte_budget")}
            else if block.periods>MAX_WINDOW_PERIODS{Some("whole_block_period_budget")}else{None};
        if let Some(reason)=reason{
            // A withheld block is a barrier: never stitch discontiguous blocks
            // together or infer a new adjacency across it.
            finish(&mut windows,&mut current);
            withheld.push(Withheld{block,reason});
            continue
        }
        let fits=current.as_ref().is_some_and(|w|
            block.range.end-w.range.start<=MAX_WINDOW_BYTES&&w.periods+block.periods<=MAX_WINDOW_PERIODS);
        if fits{
            let w=current.as_mut().expect("checked window");
            w.range.end=block.range.end;w.periods+=block.periods;w.blocks.push(block.index);
        }else{
            finish(&mut windows,&mut current);
            current=Some(Window{index:0,range:block.range,blocks:vec![block.index],periods:block.periods});
        }
    }
    finish(&mut windows,&mut current);
    Ok(Plan{blocks:blocks.len(),windows,withheld})
}

pub(super) fn window_id(source_sha:&str,w:&Window)->String{
    format!("a9-window-{source_sha}-{}-{}-{}",w.index,w.range.start,w.range.end)
}
fn map_span(passage:&str,w:&Window,v:&Value)->Res<Value>{
    let local=passage.get(w.range.clone()).ok_or("invalid UTF8 window bounds")?;
    let r=range(v)?;
    let surface=local.get(r.clone()).ok_or("window-local span outside exact UTF8 source")?;
    if v["text"].as_str()!=Some(surface){return Err("window-local span text mismatch".into())}
    let start=w.range.start.checked_add(r.start).ok_or("original span overflow")?;
    let end=w.range.start.checked_add(r.end).ok_or("original span overflow")?;
    if end>w.range.end||passage.get(start..end)!=Some(surface){return Err("original span remap mismatch".into())}
    Ok(json!({"start_byte":start,"end_byte":end,"text":surface}))
}
fn within(a:&Value,b:&Value)->Res<bool>{
    let a=range(a)?;let b=range(b)?;
    Ok(b.start<=a.start&&a.end<=b.end)
}
fn no_world(v:&Value)->bool{
    ["world_commitment","asserted_world_fact","raw_text_persisted","complete_answer_verified"]
        .iter().all(|k|v[*k]==false)
}

/// Validate exact source hashes, local receipt envelope and all translated
/// original-coordinate spans. The local joined-coordinate proof remains
/// immutable in its own receipt. It is not translated into a global proof.
pub(super) fn map_local(passage:&str,question:&str,w:&Window,local:&Value,id:&str)->Res<(Vec<Value>,Vec<Value>,Vec<Value>,usize,bool)>{
    let text=passage.get(w.range.clone()).ok_or("invalid local source window")?;
    let local_sha=text_sha(text);
    if local["schema"]!="idea-a9-evidence-reader-v1"||local["source_sha256"]!=local_sha
        ||local["question_sha256"]!=text_sha(question)||!no_world(local)
        ||local["unknown_means_no_proved_answer_not_false"]!=true{
        return Err("local reader envelope/source mismatch".into())
    }
    if local.get("raw_source_text_persisted").is_some_and(|x|x!=false){
        return Err("local reader persistence commitment mismatch".into())
    }
    let status=str_field(local,"status")?;
    let verified=array(local,"verified_answers")?;
    let conditional=array(local,"conditional_alternatives")?;
    if status!="supported_by_passage_candidates"&&!verified.is_empty(){
        return Err("positive answers outside local supported status".into())
    }
    if status=="supported_by_passage_candidates"&&(verified.is_empty()||!conditional.is_empty()){
        return Err("local positive answer status/alternatives mismatch".into())
    }
    if !conditional.is_empty()&&status!="reference_confirmation_required"{
        return Err("conditional local result in wrong status".into())
    }
    for alt in conditional{
        if alt["identity_confirmed"]!=false||alt["conditional_not_answer"]!=true{
            return Err("unconfirmed reference promoted locally".into())
        }
        // Check the source coordinates of diagnostic alias grounds without
        // exporting a conditional answer as root evidence.
        for g in array(alt,"original_reference_grounds")?{map_span(passage,w,g)?;}
    }
    let mut admitted=Vec::new();
    let mut rejected=Vec::new();
    if let Some(xs)=local.get("admitted_fragments"){
        for x in xs.as_array().ok_or("malformed local fragments")?{
            admitted.push(map_span(passage,w,&x["original_span"])?);
        }
    }
    if let Some(xs)=local.get("rejected_blocks"){
        for x in xs.as_array().ok_or("malformed local rejections")?{
            rejected.push(json!({"reason":x["reason"],"original_span":map_span(passage,w,&x["original_span"])?}));
        }
    }
    if status!="supported_by_passage_candidates"{return Ok((Vec::new(),admitted,rejected,0,true))}
    let source=format!("a9-reader-{local_sha}");
    if local["source_id"]!=source{return Err("local content namespace mismatch".into())}
    let snap=str_field(local,"source_snapshot_sha256")?;
    if snap.len()!=64||!snap.bytes().all(|c|c.is_ascii_hexdigit()){
        return Err("invalid local snapshot digest".into())
    }
    let mut expected=Vec::new();
    let mut unresolved=!rejected.is_empty();
    for x in array(local,"executions")?{
        let proof=&x["proof_verification"];
        let answers=array(x,"original_coordinate_answers")?;
        if proof["source_snapshot_sha256"]!=snap
            ||proof["verified_positive_witnesses"].as_u64()!=Some(answers.len() as u64)
            ||proof["completeness_verified"]!=false||proof["world_truth_verified"]!=false
            ||proof["abstention_verified_as_correct"]!=false
            ||x["joined_coordinate_execution"]["world_commitment"]!=false{
            return Err("invalid local positive witness receipt".into())
        }
        let execution_status=str_field(&x["joined_coordinate_execution"],"status")?;
        if execution_status!="supported_by_passage"{unresolved=true;}
        if (execution_status=="supported_by_passage")!=(!answers.is_empty()){
            return Err("local execution status/answer mismatch".into())
        }
        expected.extend(answers.iter().cloned());
    }
    if expected!=*verified{return Err("local root answers not exact execution projection".into())}
    let role=str_field(&local["question_compiler"],"wh_role")?;
    if !matches!(role,"agent"|"theme"|"recipient"){return Err("invalid local answer role".into())}
    let mut out=Vec::new();let mut witness_count=0usize;
    for (i,a) in verified.iter().enumerate(){
        let entity=str_field(a,"entity")?;
        if !local_id_ok(entity,&source,"entity"){return Err("nonlocal answer entity".into())}
        let mut answer_spans=Vec::new();
        for s in array(a,"answer_spans")?{answer_spans.push(map_span(passage,w,s)?);}
        if answer_spans.is_empty(){return Err("empty local positive span set".into())}
        let mut witnesses=Vec::new();let mut selected=Vec::new();
        for x in array(a,"witnesses")?{
            let claim=str_field(x,"claim_id")?;
            if !local_id_ok(claim,&source,"claim"){return Err("nonlocal witness claim".into())}
            let whole=map_span(passage,w,&x["whole"])?;
            let pred=map_span(passage,w,&x["predicate_span"])?;
            if !within(&pred,&whole)?{return Err("predicate outside whole witness".into())}
            let mut roles=BTreeMap::new();
            for (r,value) in x["roles"].as_object().ok_or("missing local witness roles")?{
                if !matches!(r.as_str(),"agent"|"theme"|"recipient"){return Err("unsupported local witness role".into())}
                let key=str_field(value,"entity")?;
                if !local_id_ok(key,&source,"entity"){return Err("nonlocal witness role entity".into())}
                let mention=map_span(passage,w,&value["mention"])?;
                if !within(&mention,&whole)?{return Err("role mention outside whole witness".into())}
                let grounds=array(value,"grounds")?.iter().map(|g|map_span(passage,w,g)).collect::<Res<Vec<_>>>()?;
                if r==role&&key==entity{selected.push(mention.clone());}
                roles.insert(r.clone(),json!({"local_entity_key":key,"mention":mention,"grounds":grounds}));
            }
            witnesses.push(json!({"local_claim_id":claim,"predicate":str_field(x,"predicate")?,
                "whole":whole,"predicate_span":pred,"roles":roles}));
            witness_count+=1;
        }
        if witnesses.is_empty()||selected!=answer_spans{return Err("local answer not selected witness projection".into())}
        // Same local entity key in two content-identical windows is NOT the
        // same document-level identity. Window ID is required for every use.
        out.push(json!({"window_id":id,"local_candidate_index":i,"local_entity_key":entity,
            "answer_spans":answer_spans,"witnesses":witnesses,
            "window_local_candidate":true,"globally_verified":false,"complete_answer_verified":false,
            "world_commitment":false}));
    }
    Ok((out,admitted,rejected,witness_count,unresolved))
}

struct BudgetWriter{n:usize,max:usize}
impl Write for BudgetWriter{
    fn write(&mut self,buf:&[u8])->io::Result<usize>{
        if self.n.checked_add(buf.len()).is_none_or(|x|x>self.max){
            return Err(io::Error::other("serialized output budget"))
        }
        self.n+=buf.len();Ok(buf.len())
    }
    fn flush(&mut self)->io::Result<()>{Ok(())}
}
pub(super) fn encoded_len(v:&Value,max:usize)->Option<usize>{
    let mut w=BudgetWriter{n:0,max};
    serde_json::to_writer(&mut w,v).ok().map(|_|w.n)
}
fn base(passage:&str,question:&str)->Value{
    json!({"schema":"idea-a9-evidence-windows-v1","status":"unresolved",
        "source_sha256":text_sha(passage),"question_sha256":text_sha(question),
        "local_evidence_candidates":[],"verified_answers":[],"windows":[],"withheld_blocks":[],
        "world_commitment":false,"asserted_world_fact":false,"raw_text_persisted":false,
        "globally_verified":false,"complete_answer_verified":false,
        "cross_window_identity_resolved":false,"cross_window_inference":false,
        "closed_world":false,"unknown_means_no_proved_answer_not_false":true,
        "proof_scope":"window-local candidate graph only; no document-global proof, identity, truth or answer completeness",
        "limits":{"passage_bytes":MAX_PASSAGE_BYTES,"question_bytes":MAX_QUESTION_BYTES,
            "explicit_blocks":MAX_BLOCKS,"window_bytes":MAX_WINDOW_BYTES,"window_raw_periods":MAX_WINDOW_PERIODS,
            "scheduled_local_calls":MAX_LOCAL_CALLS,"exported_candidates":MAX_EXPORTED_CANDIDATES,
            "exported_witnesses":MAX_EXPORTED_WITNESSES,"window_output_bytes":MAX_WINDOW_OUTPUT_BYTES,
            "serialized_output_bytes":MAX_OUTPUT_BYTES,"cooperative_schedule_seconds":MAX_SCHEDULE_ELAPSED.as_secs()}})
}

fn unresolved_window(w:&Window,id:&str,reason:&str)->Value{
    json!({"window_id":id,"window_index":w.index,"original_range":span_meta(&w.range),
        "block_indices":w.blocks,"raw_periods":w.periods,"status":reason,"unresolved":true,
        "local_receipt":Value::Null,"local_candidate_count":0,"complete_answer_verified":false})
}
impl Store{
    /// Read long documents as independent windows of complete explicit blocks.
    /// No raw source persisted, no cross-window equality or deduction.
    pub fn a9_read_evidence_windows(&self,passage:&str,question:&str)->Res<Value>{
        self.a9_read_evidence_windows_inner(passage,question,None)
    }
    /// Opt-in scheduling only; the same planner, local reader and remapper.
    pub fn a9_read_evidence_windows_attention(&self,passage:&str,question:&str,request:Value)->Res<Value>{
        self.a9_read_evidence_windows_inner(passage,question,Some(&request))
    }
    fn a9_read_evidence_windows_inner(&self,passage:&str,question:&str,request:Option<&Value>)->Res<Value>{
        let mut root=base(passage,question);
        if passage.is_empty()||passage.len()>MAX_PASSAGE_BYTES||question.is_empty()||question.len()>MAX_QUESTION_BYTES{
            root["status"]=json!("unknown_resource_limit");root["reason"]=json!("document_or_question_budget");
            return Ok(root)
        }
        let p=match plan(passage){
            Ok(p)=>p,
            Err(_)=>{root["status"]=json!("unknown_resource_limit");root["reason"]=json!("explicit_block_budget");return Ok(root)}
        };
        root["explicit_block_count"]=json!(p.blocks);
        root["planned_window_count"]=json!(p.windows.len());
        root["withheld_blocks"]=json!(p.withheld.iter().map(|x|json!({
            "block_index":x.block.index,"original_range":span_meta(&x.block.range),
            "raw_periods":x.block.periods,"reason":x.reason,"unresolved":true})).collect::<Vec<_>>());
        let source_sha=text_sha(passage);
        let mut windows=Vec::new();let mut candidates=Vec::new();
        let mut n_calls=0usize;let mut n_witnesses=0usize;let mut used=METADATA_RESERVE;
        let mut resource_limited=!p.withheld.is_empty();
        let begin=Instant::now();
        let schedule=request.map(|r|super::a9_window_attention::schedule(self,passage,question,&p.windows,r,&begin));
        let order:Vec<usize>=schedule.as_ref().map_or_else(||(0..p.windows.len()).collect(),|s|s.order.clone());
        let call_budget=schedule.as_ref().map_or(MAX_LOCAL_CALLS,|s|s.call_budget);
        if let Some(s)=&schedule{
            root["attention"]=s.metadata.clone();root["evaluation_order"]=json!(order);
        }
        let annotate=|mut row:Value,index:usize,attempt:Option<usize>|{
            if let Some(s)=&schedule{
                row["attempted"]=json!(attempt.is_some());row["attempt_sequence"]=json!(attempt);
                row["schedule_reason"]=s.windows[index]["schedule_reason"].clone();
                row["attention_features"]=s.windows[index]["attention_features"].clone();
                row["attention_priority"]=s.windows[index]["attention_priority"].clone();
            }
            row
        };
        for &i in &order{
            let w=&p.windows[i];
            let id=window_id(&source_sha,w);
            let stop=if n_calls>=call_budget{Some("unresolved_window_count_budget")}
                else if begin.elapsed()>=MAX_SCHEDULE_ELAPSED{Some("unresolved_cooperative_time_budget")}
                else if used>=MAX_OUTPUT_BYTES{Some("unresolved_output_budget")}else{None};
            if let Some(reason)=stop{resource_limited=true;windows.push(annotate(unresolved_window(w,&id,reason),i,None));continue}
            n_calls+=1;
            let source=passage.get(w.range.clone()).ok_or("planned window invalid UTF8 range")?;
            let local=match self.a9_read_evidence(source,question){
                Ok(x)=>x,
                Err(_)=>{windows.push(annotate(unresolved_window(w,&id,"unresolved_local_reader_error"),i,Some(n_calls)));continue}
            };
            // Prevent duplicated local receipt/mapped candidate construction
            // from growing without bound; the core call's own return is already
            // materialized, so this is not a hard in-call memory interruption.
            if encoded_len(&local,MAX_WINDOW_OUTPUT_BYTES).is_none(){
                resource_limited=true;windows.push(annotate(unresolved_window(w,&id,"unresolved_output_budget"),i,Some(n_calls)));continue
            }
            let (mapped,admitted,rejected,n,unresolved)=match map_local(passage,question,w,&local,&id){
                Ok(x)=>x,
                Err(_)=>{windows.push(annotate(unresolved_window(w,&id,"unresolved_local_receipt_or_span"),i,Some(n_calls)));continue}
            };
            if local["status"]=="unknown_resource_limit"{resource_limited=true;}
            if candidates.len()+mapped.len()>MAX_EXPORTED_CANDIDATES||n_witnesses+n>MAX_EXPORTED_WITNESSES{
                resource_limited=true;windows.push(annotate(unresolved_window(w,&id,"unresolved_witness_budget"),i,Some(n_calls)));continue
            }
            let local_status=str_field(&local,"status")?.to_owned();
            let local_digest=sha(&local)?;
            let row=json!({"window_id":id,"window_index":w.index,"original_range":span_meta(&w.range),
                "block_indices":w.blocks,"raw_periods":w.periods,"status":local_status,
                "unresolved":unresolved,"local_candidate_count":mapped.len(),"complete_answer_verified":false,
                "original_admitted_fragment_spans":admitted,"original_rejected_block_spans":rejected,
                "local_receipt_sha256":local_digest,"local_receipt_coordinate_system":
                    "local reader original spans are window-relative; joined execution is local internal coordinates",
                "local_receipt":local});
            let row=annotate(row,i,Some(n_calls));
            let m=Value::Array(mapped);
            let row_bytes=encoded_len(&row,MAX_WINDOW_OUTPUT_BYTES);
            let candidate_bytes=encoded_len(&m,MAX_WINDOW_OUTPUT_BYTES);
            if row_bytes.zip(candidate_bytes).is_none_or(|(a,b)|a+b>MAX_WINDOW_OUTPUT_BYTES||used+a+b+16>MAX_OUTPUT_BYTES){
                resource_limited=true;windows.push(annotate(unresolved_window(w,&id,"unresolved_output_budget"),i,Some(n_calls)));continue
            }
            used+=row_bytes.unwrap()+candidate_bytes.unwrap()+16;
            n_witnesses+=n;
            candidates.extend(m.as_array().expect("mapped candidates").iter().cloned());
            windows.push(row);
        }
        if schedule.is_some(){
            windows.sort_by_key(|w|w["window_index"].as_u64().unwrap_or(u64::MAX));
            let idx:BTreeMap<_,_>=windows.iter().filter_map(|w|Some((w["window_id"].as_str()?.to_owned(),w["window_index"].as_u64()?))).collect();
            candidates.sort_by_key(|c|(idx.get(c["window_id"].as_str().unwrap_or("")).copied().unwrap_or(u64::MAX),c["local_candidate_index"].as_u64().unwrap_or(u64::MAX)));
        }
        let unresolved_windows=windows.iter().filter(|w|w["unresolved"]==true).count();
        root["status"]=json!(if !candidates.is_empty(){"local_evidence_candidates"}
            else if resource_limited{"unknown_resource_limit"}else{"unresolved"});
        root["scheduled_local_calls"]=json!(n_calls);root["unresolved_window_count"]=json!(unresolved_windows);
        root["withheld_block_count"]=json!(p.withheld.len());root["local_evidence_candidate_count"]=json!(candidates.len());
        root["local_witness_count"]=json!(n_witnesses);root["resource_limited"]=json!(resource_limited);
        root["windows"]=json!(windows);root["local_evidence_candidates"]=json!(candidates);
        if encoded_len(&root,MAX_OUTPUT_BYTES).is_none(){
            // Fail closed rather than return a partially truncated proof object.
            let mut limited=base(passage,question);
            limited["status"]=json!("unknown_resource_limit");
            limited["reason"]=json!("final_serialized_output_budget");
            limited["explicit_block_count"]=json!(p.blocks);
            limited["planned_window_count"]=json!(p.windows.len());
            if let Some(s)=&schedule{
                limited["attention"]=s.metadata.clone();limited["evaluation_order"]=json!(s.order);
                limited["scheduled_local_calls"]=json!(n_calls);
                limited["reason"]=json!("final_serialized_output_budget");
                // All evidence withheld, not a truncated answer. Recover all
                // source window offsets and attempt flags in compact metadata.
                limited["windows"]=json!(p.windows.iter().map(|w|{
                    let old=root["windows"].as_array().and_then(|v|v.get(w.index));
                    annotate(unresolved_window(w,&window_id(&source_sha,w),"unresolved_final_output_budget"),w.index,
                        old.and_then(|v|v["attempt_sequence"].as_u64()).map(|x|x as usize))
                }).collect::<Vec<_>>());
                limited["withheld_blocks"]=root["withheld_blocks"].clone();
                limited["resource_limited"]=json!(true);
                // Compact metadata remains bounded: at most 512 windows,
                // bounded feature payload, no local receipts or raw source.
                if encoded_len(&limited,MAX_OUTPUT_BYTES).is_none(){
                    limited["windows"]=json!(p.windows.iter().map(|w|{
                        let old=root["windows"].as_array().and_then(|v|v.get(w.index));
                        let mut row=unresolved_window(w,&window_id(&source_sha,w),"unresolved_final_output_budget");
                        row["attempted"]=old.map_or(json!(false),|v|v["attempted"].clone());
                        row["attempt_sequence"]=old.map_or(Value::Null,|v|v["attempt_sequence"].clone());
                        row["schedule_reason"]=json!("final_output_budget");
                        row
                    }).collect::<Vec<_>>());
                }
            }
            return Ok(limited)
        }
        Ok(root)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn exact_blocks_preserve_wrapped_lines_and_disjoint_boundaries(){
        let text="  Ézu walked.\r\nwrapped continuation.\r\n  \r\n  Róni left.\n\nLast block. ";
        let b=blocks(text).unwrap();
        assert_eq!(b.len(),3);
        assert_eq!(&text[b[0].range.clone()],"  Ézu walked.\r\nwrapped continuation.\r\n");
        assert_eq!(&text[b[1].range.clone()],"  Róni left.\n");
        let p=plan(text).unwrap();
        assert_eq!(p.windows.len(),1);
        assert_eq!(&text[p.windows[0].range.clone()],text);
        assert_eq!(p.windows[0].blocks,vec![0,1,2]);
        assert_eq!(p.windows[0].periods,4);
    }
    #[test]
    fn more_than_32_periods_split_only_between_whole_blocks(){
        let text=(0..41).map(|_|"Záki left.\n").collect::<Vec<_>>().join("\n");
        let p=plan(&text).unwrap();
        assert_eq!(p.blocks,41);assert_eq!(p.windows.len(),2);
        assert_eq!((p.windows[0].periods,p.windows[1].periods),(32,9));
        assert_eq!(p.windows[0].blocks,(0..32).collect::<Vec<_>>());
        assert_eq!(p.windows[1].blocks,(32..41).collect::<Vec<_>>());
        assert!(p.windows[0].range.end<p.windows[1].range.start);
        assert!(p.withheld.is_empty());
        // Exactly the same period count inside one explicit block is withheld,
        // never divided into a fact-like prefix/suffix.
        let dense=format!("Ézu walked.\n\n{}\n\nRóni left.", "Dávi left. ".repeat(33));
        let p=plan(&dense).unwrap();
        assert_eq!(p.blocks,3);assert_eq!(p.windows.len(),2);
        assert_eq!(p.withheld.len(),1);
        assert_eq!(p.withheld[0].reason,"whole_block_period_budget");
        assert_eq!(p.windows[0].blocks,vec![0]);assert_eq!(p.windows[1].blocks,vec![2]);
        assert!(p.windows[0].range.end<=p.withheld[0].block.range.start);
        assert!(p.withheld[0].block.range.end<=p.windows[1].range.start);
    }
    #[test]
    fn oversized_block_is_barrier_and_identical_windows_have_distinct_ids(){
        let block="  Néva helped a dog.  \n";
        let text=format!("{block}\n{}.\n\n{block}","z".repeat(MAX_WINDOW_BYTES+1));
        assert!(text.len()>MAX_WINDOW_BYTES);
        let p=plan(&text).unwrap();
        assert_eq!(p.windows.len(),2);assert_eq!(p.withheld.len(),1);
        assert_eq!(p.withheld[0].reason,"whole_block_byte_budget");
        assert_eq!(&text[p.windows[0].range.clone()],block);
        assert_eq!(&text[p.windows[1].range.clone()],block);
        assert_ne!(window_id(&text_sha(&text),&p.windows[0]),window_id(&text_sha(&text),&p.windows[1]));
        assert!(p.windows[0].range.end<=p.withheld[0].block.range.start);
        assert!(p.withheld[0].block.range.end<=p.windows[1].range.start);
    }
    #[test]
    fn remap_checks_utf8_exact_text_and_stale_or_out_of_range_offsets(){
        let text="Ignored.\n\n  Ézu walked.\n\nEnd.";
        let b=blocks(text).unwrap();let w=Window{index:1,range:b[1].range.clone(),blocks:vec![1],periods:1};
        let good=json!({"start_byte":2,"end_byte":6,"text":"Ézu"});
        let mapped=map_span(text,&w,&good).unwrap();
        assert_eq!(&text[range(&mapped).unwrap()],"Ézu");
        assert_eq!(mapped["start_byte"],w.range.start+2);
        for bad in [
            json!({"start_byte":3,"end_byte":6,"text":"Ézu"}),
            json!({"start_byte":2,"end_byte":6,"text":"stale"}),
            json!({"start_byte":2,"end_byte":999,"text":"Ézu"}),
            json!({"start_byte":4,"end_byte":3,"text":""}),
            json!({"start_byte":2,"end_byte":2,"text":""}),
        ]{assert!(map_span(text,&w,&bad).is_err(),"{bad}");}
        let mut wrong=w.clone();wrong.range=3..4;
        assert!(map_span(text,&wrong,&good).is_err());
    }
    #[test]
    fn local_diagnostics_fail_closed_on_stale_span_and_source_digest(){
        let text="Ignored.\n\nÉzu walked.";
        let b=blocks(text).unwrap();let w=Window{index:1,range:b[1].range.clone(),blocks:vec![1],periods:1};
        let local=&text[w.range.clone()];let q="Who walked?";
        let mut v=json!({"schema":"idea-a9-evidence-reader-v1","status":"unsupported_passage",
            "source_sha256":text_sha(local),"question_sha256":text_sha(q),
            "verified_answers":[],"conditional_alternatives":[],"world_commitment":false,
            "asserted_world_fact":false,"raw_text_persisted":false,"complete_answer_verified":false,
            "unknown_means_no_proved_answer_not_false":true,
            "admitted_fragments":[],"rejected_blocks":[{"reason":"unsupported",
                "original_span":{"start_byte":0,"end_byte":local.len(),"text":local}}]});
        let (a,_,rejected,n,unresolved)=map_local(text,q,&w,&v,"authored-window").unwrap();
        assert!(a.is_empty()&&unresolved&&n==0);
        assert_eq!(&text[range(&rejected[0]["original_span"]).unwrap()],local);
        v["rejected_blocks"][0]["original_span"]["text"]=json!("tampered");
        assert!(map_local(text,q,&w,&v,"authored-window").is_err());
        v["rejected_blocks"][0]["original_span"]["text"]=json!(local);
        v["source_sha256"]=json!("bad");
        assert!(map_local(text,q,&w,&v,"authored-window").is_err());
    }
    #[test]
    fn bounded_serialization_counts_exact_bytes(){
        let x=json!({"text":"Ézu\n"});
        let n=serde_json::to_vec(&x).unwrap().len();
        assert_eq!(encoded_len(&x,n),Some(n));
        assert_eq!(encoded_len(&x,n-1),None);
    }
    #[test]
    fn actual_long_document_local_receipts_are_distinct_and_read_only(){
        let Some(p)=std::env::var_os("IDEA_A9_WINDOWS_SMOKE_DB")else{
            eprintln!("no disposable registered development DB; A9 windows actual smoke not run");return
        };
        let store=Store::open(&std::path::PathBuf::from(p)).unwrap();
        let before=store.book.clone();
        let block="  Néva helped a dog.  \n";
        let passage=format!("{block}\n{}.\n\n{block}","z".repeat(MAX_WINDOW_BYTES+1));
        let q="Who helped a dog?";
        let out=store.a9_read_evidence_windows(&passage,q).unwrap();
        assert_eq!(out["status"],"local_evidence_candidates","{out}");
        assert_eq!(out["withheld_block_count"],1);
        assert_eq!(out["scheduled_local_calls"],2);
        assert_eq!(out["verified_answers"],json!([]));
        assert_eq!(out["globally_verified"],false);
        assert_eq!(out["complete_answer_verified"],false);
        assert_eq!(out["cross_window_identity_resolved"],false);
        let rows=array(&out,"local_evidence_candidates").unwrap();
        assert_eq!(rows.len(),2,"{out}");
        assert_ne!(rows[0]["window_id"],rows[1]["window_id"]);
        // Identical local content gives the same local ID. Wrapper must never
        // collapse these windows into a global answer or global entity.
        assert_eq!(rows[0]["local_entity_key"],rows[1]["local_entity_key"]);
        for r in rows{
            assert_eq!(r["globally_verified"],false);
            for s in array(r,"answer_spans").unwrap(){
                assert_eq!(&passage[range(s).unwrap()],"Néva");
            }
        }
        let x=&rows[0]["answer_spans"][0];let y=&rows[1]["answer_spans"][0];
        assert!(range(x).unwrap().end<range(y).unwrap().start);
        for w in array(&out,"windows").unwrap(){
            assert_eq!(w["local_receipt"]["schema"],"idea-a9-evidence-reader-v1");
            assert_eq!(w["local_receipt_sha256"],sha(&w["local_receipt"]).unwrap());
        }
        let names=store.a9_read_evidence_windows(&passage,"Who helped Néva?").unwrap();
        assert!(array(&names,"local_evidence_candidates").unwrap().is_empty());
        assert!(array(&names,"windows").unwrap().iter().all(|w|w["unresolved"]==true));
        assert_eq!(store.book,before,"window reader appended or modified records");
        store.close().unwrap();
    }
}
