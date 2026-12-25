//! A9k deterministic allocation of the existing window-local reader budget.
//! Categorical learned operational utility, never answer selection or proof.
//! Raw training input and independent annotations are transient; only bounded
//! categorical measured evidence and digests enter the immutable Store.
use super::{Book,Res,Store,rec,sha,valid_id};
use super::a9_reader_windows::{Window,plan,window_id,text_sha,map_local,encoded_len};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::time::{Duration,Instant};

const SCHEMA:&str="idea-a9k-window-attention-features-v1";
const POLICY_SCHEMA:&str="idea-a9k-window-attention-policy-v1";
const ATTEST:&str="independently_reviewed_authored_window_annotations_v1";
const MAX_DOC:usize=256*1024;
const MAX_QUESTION:usize=2048;
const MAX_CALLS:usize=32;
const MAX_LABELS:usize=120;
const MAX_TRAIN_WINDOWS:usize=4096;
const MAX_BUCKETS:usize=128;
const MAX_QUERY_TOKENS:usize=256;
const MAX_FEATURE_STEPS:usize=1_000_000;
const MAX_META:usize=96*1024;
const MAX_TRAIN_BYTES:usize=4*1024*1024;
const MAX_ELAPSED:Duration=Duration::from_secs(30);
const AUX:&[&str]=&["do","does","did","is","are","was","were","has","have","had","can","could","will","would"];
const EXCLUDE:&[&str]=&["who","what","which","where","when","why","how","do","does","did","is","are","was","were","the","a","an","to","of","in","on","by"];
const NEG:&[&str]=&["not","never","no"];
const REPORT:&[&str]=&["said","told","reported","planned"];

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct Bucket{
    leading:String,auxiliary:bool,overlap_band:u8,fragment:String,shared_order:String,
    negative_marker:bool,report_marker:bool,byte_band:u8,period_band:u8
}
#[derive(Clone,Debug)]
struct Features{bucket:Bucket,overlap:usize}
struct Budget<'a>{steps:usize,begin:&'a Instant}
impl<'a> Budget<'a>{
    fn tick(&mut self,n:usize)->Result<(),&'static str>{
        self.steps=self.steps.checked_add(n).ok_or("attention_feature_budget")?;
        if self.steps>MAX_FEATURE_STEPS||self.begin.elapsed()>=MAX_ELAPSED{
            return Err("attention_feature_budget")
        }
        Ok(())
    }
}
struct Question{leading:String,auxiliary:bool,words:BTreeMap<String,usize>}
fn tokens(s:&str,b:&mut Budget<'_>,max_word:usize,mut token:impl FnMut(&str,bool)->Result<(),&'static str>,mut period:impl FnMut())->Result<(),&'static str>{
    // Buffer only one token, bounded by the maximum query token/marker
    // length. A longer token cannot equal any query token or fixed marker.
    let mut w=String::new();let mut over=false;
    fn flush(w:&mut String,over:&mut bool,token:&mut impl FnMut(&str,bool)->Result<(),&'static str>)->Result<(),&'static str>{
        if !w.is_empty()||*over{token(w,*over)?;}
        w.clear();*over=false;Ok(())
    }
    for c in s.chars(){
        b.tick(1)?;
        if c.is_alphanumeric(){
            if !over{
                for l in c.to_lowercase(){
                    if w.len()+l.len_utf8()>max_word{over=true;w.clear();break}
                    w.push(l);
                }
            }
        }else{
            flush(&mut w,&mut over,&mut token)?;
            if c=='.'{period();}
        }
    }
    flush(&mut w,&mut over,&mut token)?;
    Ok(())
}
fn query(q:&str,b:&mut Budget<'_>)->Result<Question,&'static str>{
    let mut leading=None;let mut aux=false;let mut words=BTreeMap::new();let mut distinct=BTreeSet::new();
    tokens(q,b,MAX_QUESTION*3,|w,over|{
        if over{return Err("attention_query_token_budget")}
        distinct.insert(w.to_owned());if distinct.len()>MAX_QUERY_TOKENS{return Err("attention_query_token_budget")}
        if leading.is_none(){
            leading=Some(if matches!(w,"who"|"what"|"which"|"where"|"when"){w.to_owned()}else{"other".to_owned()});
        }
        aux|=AUX.contains(&w);
        if !EXCLUDE.contains(&w)&&!words.contains_key(w){
            let i=words.len();if i>=MAX_QUERY_TOKENS{return Err("attention_query_token_budget")}
            words.insert(w.to_owned(),i);
        }
        Ok(())
    },||{})?;
    Ok(Question{leading:leading.unwrap_or_else(||"other".into()),auxiliary:aux,words})
}
fn features(s:&str,periods:usize,q:&Question,b:&mut Budget<'_>)->Result<Features,&'static str>{
    use std::cell::RefCell;
    let mut seen=BTreeSet::new();let mut order=Vec::new();let mut neg=false;let mut report=false;
    // RefCell only for shared state between token and raw-period callbacks.
    let fragment=RefCell::new((BTreeSet::<usize>::new(),false));
    let max_word=q.words.keys().map(String::len).max().unwrap_or(0).max(16);
    tokens(s,b,max_word,|w,over|{
        if over{return Ok(())}
        neg|=NEG.contains(&w);report|=REPORT.contains(&w);
        if let Some(&i)=q.words.get(w){
            if seen.insert(i){order.push(i);}
            let mut f=fragment.borrow_mut();f.0.insert(i);
            if !q.words.is_empty()&&f.0.len()==q.words.len(){f.1=true;}
        }
        Ok(())
    },||{fragment.borrow_mut().0.clear();})?;
    let overlap=seen.len();
    let shared_order=if order.len()<2{"unavailable"}else if order.windows(2).all(|p|p[0]<p[1]){"aligned"}else if order.windows(2).all(|p|p[0]>p[1]){"reversed"}else{"mixed"};
    let frag=if fragment.borrow().1{"all"}else if overlap>0{"some"}else{"none"};
    Ok(Features{overlap,bucket:Bucket{
        leading:q.leading.clone(),auxiliary:q.auxiliary,overlap_band:overlap.min(3) as u8,
        fragment:frag.into(),shared_order:shared_order.into(),negative_marker:neg,report_marker:report,
        byte_band:if s.len()<=256{0}else if s.len()<=2048{1}else{2},
        period_band:match periods{0=>0,1=>1,2..=8=>2,_=>3}
    }})
}
fn valid_bucket(x:&Bucket)->bool{
    matches!(x.leading.as_str(),"who"|"what"|"which"|"where"|"when"|"other")&&x.overlap_band<=3&&
    matches!(x.fragment.as_str(),"none"|"some"|"all")&&matches!(x.shared_order.as_str(),"unavailable"|"aligned"|"reversed"|"mixed")&&
    x.byte_band<=2&&x.period_band<=3&&
    ((x.overlap_band==0)==(x.fragment=="none"))&&
    (x.overlap_band>=2||x.shared_order=="unavailable")
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
enum Label{Useful,NotUseful,Unknown}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Observation{
    source_sha256:String,question_sha256:String,document_id_sha256:String,template_family_sha256:String,
    window_id_sha256:String,window_index:usize,bucket:Bucket,annotation_sha256:String,
    local_receipt_sha256:Option<String>,measurement_sha256:String,label:Label,
    actual_positive_candidates:usize,matched_witnesses:usize,wrong_witnesses:usize
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Cell{
    bucket:Bucket,useful:usize,not_useful:usize,unknown:usize,
    resolved_documents:usize,resolved_template_families:usize,priority:String
}
fn hash_ok(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn seal_observation(o:&Observation)->Res<String>{
    let mut v=serde_json::to_value(o)?;v.as_object_mut().ok_or("observation object")?.remove("measurement_sha256");sha(&v)
}
fn compile_table(obs:&[Observation])->Res<Vec<Cell>>{
    if obs.is_empty()||obs.len()>MAX_LABELS{return Err("attention label budget".into())}
    let mut by:BTreeMap<Bucket,Vec<&Observation>>=BTreeMap::new();
    let mut unique=BTreeSet::new();
    let mut document_sources=BTreeMap::new();
    let mut source_families=BTreeMap::new();
    for o in obs{
        if !valid_bucket(&o.bucket)||![
            &o.source_sha256,&o.question_sha256,&o.document_id_sha256,&o.template_family_sha256,&o.window_id_sha256,&o.annotation_sha256
        ].iter().all(|s|hash_ok(s))||o.local_receipt_sha256.as_ref().is_some_and(|s|!hash_ok(s))||
            o.measurement_sha256!=seal_observation(o)?{
            return Err("attention observation integrity mismatch".into())
        }
        if !unique.insert((o.source_sha256.clone(),o.question_sha256.clone(),o.window_index)){
            return Err("duplicate attention measurement".into())
        }
        if document_sources.insert(&o.document_id_sha256,&o.source_sha256).is_some_and(|x|x!=&o.source_sha256)||
            source_families.insert(&o.source_sha256,&o.template_family_sha256).is_some_and(|x|x!=&o.template_family_sha256){
            return Err("inconsistent authored document or template identity".into())
        }
        match o.label{
            Label::Useful if o.matched_witnesses==0||o.actual_positive_candidates==0||o.local_receipt_sha256.is_none()=>return Err("invalid positive measurement".into()),
            Label::NotUseful if o.matched_witnesses!=0||o.actual_positive_candidates==0||o.wrong_witnesses==0||o.local_receipt_sha256.is_none()=>return Err("invalid negative measurement".into()),
            Label::Unknown if o.matched_witnesses!=0||o.wrong_witnesses!=0=>return Err("unknown attention measurement cannot assert correctness".into()),
            _=>{}
        }
        by.entry(o.bucket.clone()).or_default().push(o);
    }
    if by.len()>MAX_BUCKETS{return Err("attention bucket budget".into())}
    Ok(by.into_iter().map(|(bucket,rs)|{
        let useful=rs.iter().filter(|o|o.label==Label::Useful).count();
        let not_useful=rs.iter().filter(|o|o.label==Label::NotUseful).count();
        let unknown=rs.len()-useful-not_useful;
        let docs:BTreeSet<_>=rs.iter().filter(|o|o.label!=Label::Unknown).map(|o|&o.source_sha256).collect();
        let families:BTreeSet<_>=rs.iter().filter(|o|o.label!=Label::Unknown).map(|o|&o.template_family_sha256).collect();
        let priority=if useful>0&&not_useful>0{"mixed_neutral"}else if docs.len()>=3&&families.len()>=2{
            if useful>0{"supported_useful"}else if not_useful>0{"supported_not_useful"}else{"neutral"}
        }else{"neutral"};
        Cell{bucket,useful,not_useful,unknown,resolved_documents:docs.len(),resolved_template_families:families.len(),priority:priority.into()}
    }).collect())
}
fn source_pin(store:&Store)->Res<String>{
    let sources:BTreeMap<_,_>=store.book.iter().filter(|(k,_)|k.starts_with("source:")).map(|(k,v)|(k,v)).collect();
    let code=[include_str!("a9_reader_windows.rs"),include_str!("a9_evidence_reader.rs"),
        include_str!("a7b_decoder.rs"),include_str!("chart.rs"),include_str!("question_compiler.rs"),
        include_str!("discourse_adapter.rs"),include_str!("discourse_inference.rs"),include_str!("a9_window_attention.rs")];
    let code:Vec<_>=code.iter().map(|s|text_sha(s)).collect();
    sha(&json!({"schema":SCHEMA,"policy_schema":POLICY_SCHEMA,"source_records":sources,"reader_source_digests":code,
        "max_calls":MAX_CALLS,"local_reader_schema":"idea-a9-evidence-reader-v1"}))
}
fn policy_key(id:&str)->String{format!("window-attention-policy:{id}")}
fn read_policy(store:&Store,id:&str)->Res<Option<(Value,Vec<Cell>)>>{
    valid_id(id)?;
    let Some(r)=store.book.get(&policy_key(id))else{return Ok(None)};
    let v=&r.value;
    if r.kind!="IdeaWindowAttentionPolicy"||v["schema"]!=POLICY_SCHEMA||v["feature_schema"]!=SCHEMA||v["id"]!=id||v["attestation"]!=ATTEST||v["world_commitment"]!=false||v["raw_text_persisted"]!=false{
        return Err("attention policy record integrity mismatch".into())
    }
    let obs:Vec<Observation>=serde_json::from_value(v["observations"].clone())?;
    let table=compile_table(&obs)?;
    if v["table"]!=serde_json::to_value(&table)?||v["table_sha256"]!=sha(&table)?||v["observations_sha256"]!=sha(&obs)?{
        return Err("attention policy replay mismatch".into())
    }
    Ok(Some((v.clone(),table)))
}
fn challenged(store:&Store,id:&str)->bool{
    let prefix=format!("window-attention-challenge:{id}:");store.book.keys().any(|k|k.starts_with(&prefix))
}
fn current_table(store:&Store,id:&str)->Result<(Vec<Cell>,String),&'static str>{
    let Some((v,t))=read_policy(store,id).map_err(|_|"invalid_attention_policy")?else{return Err("attention_policy_not_found")};
    if challenged(store,id)||v["source_pin"]!=source_pin(store).map_err(|_|"invalid_attention_source_pin")?{
        return Err("stale_or_challenged_attention_policy")
    }
    Ok((t,v["table_sha256"].as_str().ok_or("invalid_attention_policy")?.to_owned()))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request{mode:String,#[serde(default)]attention_policy_id:Option<String>,#[serde(default)]call_budget:Option<usize>}
pub(super) struct Schedule{pub(super) order:Vec<usize>,pub(super) windows:Vec<Value>,pub(super) metadata:Value,pub(super) call_budget:usize}
fn permutation(order:&[usize],n:usize)->bool{
    order.len()==n&&order.iter().copied().collect::<BTreeSet<_>>()==(0..n).collect()
}
fn fallback(n:usize,budget:usize,reason:&str,requested:&str,steps:usize)->Schedule{
    Schedule{order:(0..n).collect(),windows:(0..n).map(|_|json!({"schedule_reason":reason,
        "attention_features":Value::Null,"attention_priority":"neutral"})).collect(),
        metadata:json!({"schema":SCHEMA,"requested_mode":requested,"applied_mode":"document","fallback_reason":reason,
            "call_budget":budget,"feature_steps":steps,"attention_policy_id":Value::Null,
            "permutation_verified":true,"ranking_is_not_proof":true,"raw_text_persisted":false}),
        call_budget:budget}
}
pub(super) fn schedule(store:&Store,passage:&str,question:&str,windows:&[Window],request:&Value,begin:&Instant)->Schedule{
    let req:Request=match serde_json::from_value(request.clone()){
        Ok(r)=>r,Err(_)=>return fallback(windows.len(),MAX_CALLS,"invalid_attention_request","invalid",0)
    };
    let requested=if matches!(req.mode.as_str(),"document"|"lexical"|"learned"){req.mode.as_str()}else{"invalid"};
    let budget=req.call_budget.unwrap_or(MAX_CALLS);
    if budget==0||budget>MAX_CALLS{return fallback(windows.len(),MAX_CALLS,"invalid_attention_call_budget",requested,0)}
    if requested=="invalid"||((requested=="learned")!=req.attention_policy_id.is_some()){
        return fallback(windows.len(),budget,"invalid_attention_mode_or_policy",requested,0)
    }
    let mut b=Budget{steps:0,begin};
    let q=match query(question,&mut b){Ok(q)=>q,Err(e)=>return fallback(windows.len(),budget,e,requested,b.steps)};
    let mut fs=Vec::new();
    for (i,w) in windows.iter().enumerate(){
        if w.index!=i{return fallback(windows.len(),budget,"invalid_attention_window_permutation",requested,b.steps)}
        let Some(s)=passage.get(w.range.clone())else{return fallback(windows.len(),budget,"invalid_attention_window_range",requested,b.steps)};
        match features(s,w.periods,&q,&mut b){Ok(f)=>fs.push(f),Err(e)=>return fallback(windows.len(),budget,e,requested,b.steps)}
    }
    let mut table=BTreeMap::new();let mut table_digest=None;
    if let Some(id)=&req.attention_policy_id{
        match current_table(store,id){
            Ok((cells,d))=>{table.extend(cells.into_iter().map(|c|(c.bucket,c.priority)));table_digest=Some(d);}
            Err(e)=>return fallback(windows.len(),budget,e,requested,b.steps)
        }
    }
    if begin.elapsed()>=MAX_ELAPSED{return fallback(windows.len(),budget,"attention_feature_budget",requested,b.steps)}
    let priority:Vec<_>=fs.iter().map(|f|table.get(&f.bucket).map(String::as_str).unwrap_or("neutral")).collect();
    let rank=|s:&str|match s{"supported_useful"=>2,"supported_not_useful"=>0,_=>1};
    let mut order:Vec<_>=(0..windows.len()).collect();
    if requested=="lexical"{order.sort_by_key(|&i|(std::cmp::Reverse(fs[i].overlap),i));}
    if requested=="learned"{order.sort_by_key(|&i|(std::cmp::Reverse(rank(priority[i])),std::cmp::Reverse(fs[i].overlap),i));}
    if !permutation(&order,windows.len()){return fallback(windows.len(),budget,"invalid_attention_window_permutation",requested,b.steps)}
    let rows:Vec<_>=fs.iter().enumerate().map(|(i,f)|json!({
        "schedule_reason":match requested{"document"=>"document_order","lexical"=>"literal_overlap","learned"=>"reviewed_bucket_then_literal_overlap",_=>"document_order"},
        "attention_features":{"bucket":f.bucket,"distinct_content_overlap":f.overlap},
        "attention_priority":priority[i]})).collect();
    if encoded_len(&json!(rows),MAX_META).is_none(){
        return fallback(windows.len(),budget,"attention_metadata_budget",requested,b.steps)
    }
    Schedule{order,windows:rows,metadata:json!({"schema":SCHEMA,"requested_mode":requested,"applied_mode":requested,
        "fallback_reason":Value::Null,"attention_policy_id":req.attention_policy_id,"policy_table_sha256":table_digest,
        "call_budget":budget,"feature_steps":b.steps,"scheduler_elapsed_micros":begin.elapsed().as_micros().min(u64::MAX as u128) as u64,
        "permutation_verified":true,"ranking_is_not_proof":true,"raw_text_persisted":false}),call_budget:budget}
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpanInput{start_byte:usize,end_byte:usize,text:String}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WitnessInput{answer_span:SpanInput,support_span:SpanInput,predicate:String,role:String}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Annotation{status:String,witnesses:Vec<WitnessInput>}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case{document_id:String,template_family:String,passage:String,question:String,window_index:usize,annotation:Annotation}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TrainSpec{attestation:String,cases:Vec<Case>}
fn checked_span(p:&str,w:&Window,s:&SpanInput)->Res<Value>{
    if s.start_byte>=s.end_byte||s.start_byte<w.range.start||s.end_byte>w.range.end||p.get(s.start_byte..s.end_byte)!=Some(s.text.as_str()){
        return Err("annotation span does not match exact original window bytes".into())
    }
    Ok(json!({"start_byte":s.start_byte,"end_byte":s.end_byte,"text":s.text}))
}
fn validate_annotation(p:&str,w:&Window,a:&Annotation)->Res<Vec<Value>>{
    if !matches!(a.status.as_str(),"complete"|"unknown")||a.witnesses.len()>32||(a.status=="unknown"&&!a.witnesses.is_empty()){
        return Err("unsupported independent annotation status or budget".into())
    }
    let mut out=Vec::new();let mut unique=BTreeSet::new();
    for x in &a.witnesses{
        if !matches!(x.role.as_str(),"agent"|"theme"|"recipient")||x.predicate.is_empty()||x.predicate.len()>128||
            x.answer_span.start_byte<x.support_span.start_byte||x.answer_span.end_byte>x.support_span.end_byte{
            return Err("invalid independently annotated role/support".into())
        }
        let v=json!({"answer_span":checked_span(p,w,&x.answer_span)?,"support_span":checked_span(p,w,&x.support_span)?,
            "predicate":x.predicate,"role":x.role});
        if !unique.insert(sha(&v)?){return Err("duplicate annotation witness".into())}
        out.push(v);
    }
    Ok(out)
}
fn measure(store:&Store,case:&Case,w:&Window,f:Features,gold:&[Value])->Res<Observation>{
    let id=window_id(&text_sha(&case.passage),w);
    let source=case.passage.get(w.range.clone()).ok_or("training window range")?;
    let mut o=Observation{source_sha256:text_sha(&case.passage),question_sha256:text_sha(&case.question),
        document_id_sha256:text_sha(&case.document_id),template_family_sha256:text_sha(&case.template_family),
        window_id_sha256:text_sha(&id),window_index:w.index,bucket:f.bucket,
        annotation_sha256:sha(&json!({"status":case.annotation.status,"witnesses":gold}))?,
        local_receipt_sha256:None,measurement_sha256:String::new(),label:Label::Unknown,
        actual_positive_candidates:0,matched_witnesses:0,wrong_witnesses:0};
    // A caller's annotation never enters inference, only post-call measurement.
    // The local reader is unchanged; map_local is precisely the production
    // window remapper/validator. Receipt cap identical to production.
    if let Ok(local)=store.a9_read_evidence(source,&case.question){
        if encoded_len(&local,512*1024).is_some(){
            if let Ok((mapped,admitted,rejected,n,unresolved))=map_local(&case.passage,&case.question,w,&local,&id){
                // Match production per-window envelope and candidate cap.
                // A conservative 2 KiB reserve covers optional feature and
                // schedule metadata; never reward an output withheld by size.
                let envelope=json!({"window_id":id,"window_index":w.index,
                    "original_range":{"start_byte":w.range.start,"end_byte":w.range.end},"block_indices":w.blocks,
                    "raw_periods":w.periods,"status":local["status"],"unresolved":unresolved,
                    "local_candidate_count":mapped.len(),"complete_answer_verified":false,
                    "original_admitted_fragment_spans":admitted,"original_rejected_block_spans":rejected,
                    "local_receipt_sha256":sha(&local)?,"local_receipt_coordinate_system":
                    "local reader original spans are window-relative; joined execution is local internal coordinates",
                    "local_receipt":local});
                let export_ok=encoded_len(&envelope,512*1024).zip(encoded_len(&json!(mapped),512*1024))
                    .is_some_and(|(a,b)|a+b+2048<=512*1024);
                if mapped.len()<=256&&n<=512&&export_ok{
                    o.local_receipt_sha256=Some(sha(&local)?);
                    o.actual_positive_candidates=mapped.len();
                    if case.annotation.status=="complete"&&local["status"]=="supported_by_passage_candidates"&&!mapped.is_empty(){
                        let role=local["question_compiler"]["wh_role"].as_str().ok_or("missing measured wh role")?;
                        for candidate in &mapped{
                            let entity=&candidate["local_entity_key"];
                            for wit in candidate["witnesses"].as_array().ok_or("missing mapped witnesses")?{
                                let mention=&wit["roles"][role]["mention"];
                                if wit["roles"][role]["local_entity_key"]!=*entity||
                                    !candidate["answer_spans"].as_array().ok_or("missing mapped answer spans")?.contains(mention){
                                    return Err("mapped witness answer role mismatch".into())
                                }
                                let matched=gold.iter().any(|g|g["role"]==role&&g["predicate"]==wit["predicate"]&&
                                    g["answer_span"]==*mention&&g["support_span"]==wit["whole"]);
                                if matched{o.matched_witnesses+=1;}else{o.wrong_witnesses+=1;}
                            }
                        }
                        if o.matched_witnesses>0{o.label=Label::Useful}
                        else if o.wrong_witnesses>0{o.label=Label::NotUseful}
                    }
                }
            }
        }
    }
    o.measurement_sha256=seal_observation(&o)?;
    Ok(o)
}
fn train_cases(store:&Store,spec:&Value,remaining:usize)->Res<Vec<Observation>>{
    if encoded_len(spec,MAX_TRAIN_BYTES).is_none(){return Err("attention training byte budget".into())}
    let s:TrainSpec=serde_json::from_value(spec.clone())?;
    if s.attestation!=ATTEST||s.cases.is_empty()||s.cases.len()>remaining{return Err("attention training label budget or attestation".into())}
    // Preflight every annotation and feature before any reader call; no partial
    // policy writes. Compute features independent of the labels and outcomes.
    let mut staged=Vec::new();let mut total_windows=0usize;
    for c in &s.cases{
        valid_id(&c.document_id)?;valid_id(&c.template_family)?;
        if c.passage.is_empty()||c.passage.len()>MAX_DOC||c.question.is_empty()||c.question.len()>MAX_QUESTION{return Err("training source input bound".into())}
        let p=plan(&c.passage)?;total_windows+=p.windows.len();
        if total_windows>MAX_TRAIN_WINDOWS{return Err("attention planned training window budget".into())}
        let w=p.windows.get(c.window_index).ok_or("training observation is not a planned complete window")?.clone();
        let begin=Instant::now();let mut b=Budget{steps:0,begin:&begin};
        let q=query(&c.question,&mut b)?;
        let f=features(c.passage.get(w.range.clone()).ok_or("training range")?,w.periods,&q,&mut b)?;
        let gold=validate_annotation(&c.passage,&w,&c.annotation)?;
        staged.push((w,f,gold));
    }
    let mut out=Vec::new();
    for (c,(w,f,gold)) in s.cases.iter().zip(staged){out.push(measure(store,c,&w,f,&gold)?);}
    Ok(out)
}
fn policy_value(store:&Store,id:&str,spec:&Value,observations:&[Observation],parent:Option<&str>)->Res<Value>{
    let table=compile_table(observations)?;
    Ok(json!({"schema":POLICY_SCHEMA,"feature_schema":SCHEMA,"id":id,"attestation":ATTEST,
        "source_pin":source_pin(store)?,"base_graph_sha256":sha(&store.book)?,
        "training_spec_sha256":sha(spec)?,"parent_policy_id":parent,
        "observations":observations,"observations_sha256":sha(&observations)?,
        "table":table,"table_sha256":sha(&table)?,"world_commitment":false,"raw_text_persisted":false,
        "semantics_verified":false,"utility_scope":"caller-attested authored annotations compared with actual window-local receipt; no general semantic or world truth"}))
}
impl Store{
    /// Explicit authored-only training with actual existing local reader;
    /// no raw text or annotation content is appended.
    pub fn a9_attention_train(&mut self,id:&str,spec:Value)->Res<Value>{
        valid_id(id)?;
        if self.book.contains_key(&policy_key(id)){return Err("immutable attention policy already exists".into())}
        let obs=train_cases(self,&spec,MAX_LABELS)?;
        let p=policy_value(self,id,&spec,&obs,None)?;
        let mut b=Book::new();b.insert(policy_key(id),rec("IdeaWindowAttentionPolicy",p.clone(),&[]));
        let n=self.append(b)?;
        Ok(json!({"status":"attention_policy_registered","records_appended":n,"policy":p,"world_commitment":false,"raw_text_persisted":false}))
    }
    /// Explicit append-only challenge and new reviewed version. Old policy
    /// withdraws from scheduling. Contradictions remain mixed, not averaged.
    pub fn a9_attention_challenge(&mut self,id:&str,new_id:&str,spec:Value)->Res<Value>{
        valid_id(id)?;valid_id(new_id)?;
        if self.book.contains_key(&policy_key(new_id)){return Err("immutable attention version exists".into())}
        let Some((old,_))=read_policy(self,id)?else{return Err("unknown attention policy".into())};
        current_table(self,id)?;
        let mut obs:Vec<Observation>=serde_json::from_value(old["observations"].clone())?;
        let more=train_cases(self,&spec,MAX_LABELS-obs.len())?;obs.extend(more);
        let p=policy_value(self,new_id,&spec,&obs,Some(id))?;
        let old_key=policy_key(id);let new_key=policy_key(new_id);
        let mut b=Book::new();
        b.insert(new_key.clone(),rec("IdeaWindowAttentionPolicy",p.clone(),&[("SUPERSEDES",&old_key)]));
        b.insert(format!("window-attention-challenge:{id}:{new_id}"),rec("IdeaWindowAttentionChallenge",
            json!({"prior_policy":id,"new_policy":new_id,"prior_withdrawn":true,"new_table_sha256":p["table_sha256"],"world_commitment":false}),
            &[("WITHDRAWS",&old_key),("VERSION",&new_key)]));
        let n=self.append(b)?;
        Ok(json!({"status":"attention_policy_challenged","records_appended":n,"prior_withdrawn":true,"policy":p,"world_commitment":false,"raw_text_persisted":false}))
    }
    pub fn a9_attention_status(&self,id:&str)->Res<Value>{
        let Some((p,_))=read_policy(self,id)?else{return Ok(json!({"status":"attention_policy_not_found","world_commitment":false}))};
        let valid=current_table(self,id).is_ok();
        Ok(json!({"status":if valid{"attention_policy_valid"}else{"attention_policy_stale_or_challenged"},"policy":p,
            "table_replay_verified":true,"current_source_pin":source_pin(self)?,"world_commitment":false,"raw_text_persisted":false}))
    }
    /// Feature-only preflight plan for authored training and actual
    /// prospective comparison; no local reader calls.
    pub fn a9_attention_plan(&self,passage:&str,question:&str,request:Value)->Res<Value>{
        if passage.is_empty()||passage.len()>MAX_DOC||question.is_empty()||question.len()>MAX_QUESTION{
            return Ok(json!({"status":"unknown_resource_limit","reason":"document_or_question_budget","world_commitment":false}))
        }
        let p=match plan(passage){Ok(x)=>x,Err(_)=>return Ok(json!({"status":"unknown_resource_limit","reason":"explicit_block_budget","world_commitment":false}))};
        let begin=Instant::now();let s=schedule(self,passage,question,&p.windows,&request,&begin);let source=text_sha(passage);
        Ok(json!({"schema":"idea-a9k-attention-plan-v1","status":"planned_windows","source_sha256":source,"question_sha256":text_sha(question),
            "attention":s.metadata,"evaluation_order":s.order,"planned_window_count":p.windows.len(),"explicit_block_count":p.blocks,
            "windows":p.windows.iter().map(|w|json!({"window_id":window_id(&source,w),"window_index":w.index,
                "original_range":{"start_byte":w.range.start,"end_byte":w.range.end},"block_indices":w.blocks,"raw_periods":w.periods,
                "attention_features":s.windows[w.index]["attention_features"],"attention_priority":s.windows[w.index]["attention_priority"],
                "schedule_reason":s.windows[w.index]["schedule_reason"]})).collect::<Vec<_>>(),
            "withheld_blocks":p.withheld.iter().map(|x|json!({"block_index":x.block.index,"original_range":{"start_byte":x.block.range.start,"end_byte":x.block.range.end},
                "raw_periods":x.block.periods,"reason":x.reason,"unresolved":true})).collect::<Vec<_>>(),
            "reader_calls":0,"world_commitment":false,"raw_text_persisted":false}))
    }
}

const MAX_ACTIVE_COMPARISONS:usize=10_000_000;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PoolWindow{window_id_sha256:String,window_index:usize,bucket:Bucket,distinct_content_overlap:usize}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PoolDocument{source_sha256:String,question_sha256:String,template_family_sha256:String,windows:Vec<PoolWindow>}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PoolSpec{attestation:String,#[serde(default)]attention_policy_id:Option<String>,call_budget:usize,documents:Vec<PoolDocument>}
fn active_top<'a>(doc:&'a PoolDocument,table:&BTreeMap<Bucket,String>,target:&Bucket,hyp:u8,k:usize,comparisons:&mut usize)->Result<BTreeSet<&'a str>,()>{
    let mut top:Vec<&PoolWindow>=Vec::new();
    let priority=|w:&PoolWindow|if &w.bucket==target{hyp}else{
        match table.get(&w.bucket).map(String::as_str){Some("supported_useful")=>2,Some("supported_not_useful")=>0,_=>1}
    };
    let key=|w:&PoolWindow|(priority(w),w.distinct_content_overlap,std::cmp::Reverse(w.window_index));
    for w in &doc.windows{
        let mut at=top.len();
        for (i,p) in top.iter().enumerate(){
            *comparisons+=1;if *comparisons>MAX_ACTIVE_COMPARISONS{return Err(())}
            if key(w)>key(p){at=i;break}
        }
        if at<k{top.insert(at,w);top.truncate(k);}
    }
    Ok(top.into_iter().map(|w|w.window_id_sha256.as_str()).collect())
}
impl Store{
    /// Feature-only attention request; the caller/custodian attests a complete
    /// frozen training pool built from actual planner features. No labels or
    /// passage bytes accepted here; never queries the local reader.
    pub fn a9_attention_next(&self,spec:Value)->Res<Value>{
        if encoded_len(&spec,MAX_TRAIN_BYTES).is_none(){return Err("attention active pool byte budget".into())}
        let s:PoolSpec=serde_json::from_value(spec)?;
        if s.attestation!="complete_planned_training_feature_pool_v1"||s.call_budget==0||s.call_budget>MAX_CALLS||s.documents.is_empty(){
            return Err("invalid active training pool attestation or budget".into())
        }
        let mut measured=BTreeSet::new();let mut known_docs=BTreeSet::new();let mut known_families=BTreeSet::new();
        let mut table=BTreeMap::new();let mut support=BTreeMap::new();
        if let Some(id)=&s.attention_policy_id{
            current_table(self,id)?;
            let (p,cells)=read_policy(self,id)?.ok_or("unknown attention policy")?;
            let os:Vec<Observation>=serde_json::from_value(p["observations"].clone())?;
            if os.len()>=MAX_LABELS{return Ok(json!({"status":"active_attention_stopped","reason":"label_budget","reader_calls":0,"world_commitment":false}))}
            for o in os{
                measured.insert((o.source_sha256.clone(),o.question_sha256.clone(),o.window_id_sha256.clone()));
                if o.label!=Label::Unknown{known_docs.insert(o.source_sha256);known_families.insert(o.template_family_sha256);}
            }
            for c in cells{support.insert(c.bucket.clone(),c.resolved_documents);table.insert(c.bucket,c.priority);}
        }
        let mut count=0usize;let mut buckets=BTreeSet::new();let mut doc_ids=BTreeSet::new();
        let mut candidates:BTreeMap<Bucket,Vec<(&PoolDocument,&PoolWindow)>>=BTreeMap::new();
        for d in &s.documents{
            if ![&d.source_sha256,&d.question_sha256,&d.template_family_sha256].iter().all(|x|hash_ok(x))||
                !doc_ids.insert((&d.source_sha256,&d.question_sha256)){
                return Err("active pool document identity mismatch".into())
            }
            let mut ids=BTreeSet::new();
            for(i,w)in d.windows.iter().enumerate(){
                count+=1;
                if count>MAX_TRAIN_WINDOWS{return Ok(json!({"status":"active_attention_stopped","reason":"pool_window_budget","reader_calls":0,"world_commitment":false}))}
                if w.window_index!=i||!hash_ok(&w.window_id_sha256)||!ids.insert(&w.window_id_sha256)||!valid_bucket(&w.bucket)||
                    w.distinct_content_overlap>MAX_QUERY_TOKENS||w.bucket.overlap_band!=w.distinct_content_overlap.min(3) as u8{
                    return Err("active pool window feature/identity mismatch".into())
                }
                buckets.insert(w.bucket.clone());
                let prior=table.get(&w.bucket).map(String::as_str).unwrap_or("neutral");
                if prior=="neutral"&&!measured.contains(&(d.source_sha256.clone(),d.question_sha256.clone(),w.window_id_sha256.clone())){
                    candidates.entry(w.bucket.clone()).or_default().push((d,w));
                }
            }
        }
        if buckets.len()>MAX_BUCKETS{return Ok(json!({"status":"active_attention_stopped","reason":"pool_bucket_budget","reader_calls":0,"world_commitment":false}))}
        if candidates.is_empty(){return Ok(json!({"status":"active_attention_stopped","reason":"pool_exhausted_or_conflicted","reader_calls":0,"world_commitment":false}))}
        let mut comparisons=0;let mut best=None::<(usize,usize,Bucket)>;
        for target in candidates.keys(){
            let mut changes=0usize;
            for d in &s.documents{
                let Ok(yes)=active_top(d,&table,target,2,s.call_budget,&mut comparisons)else{
                    return Ok(json!({"status":"active_attention_stopped","reason":"comparison_budget","comparisons":comparisons,"reader_calls":0,"world_commitment":false}))
                };
                let Ok(no)=active_top(d,&table,target,0,s.call_budget,&mut comparisons)else{
                    return Ok(json!({"status":"active_attention_stopped","reason":"comparison_budget","comparisons":comparisons,"reader_calls":0,"world_commitment":false}))
                };
                changes+=yes.symmetric_difference(&no).count();
            }
            let n=support.get(target).copied().unwrap_or(0);
            if best.as_ref().is_none_or(|(c,prior,b)|changes>*c||(changes==*c&&(n<*prior||(n==*prior&&target<b)))){
                best=Some((changes,n,target.clone()));
            }
        }
        let (impact,n,bucket)=best.expect("nonempty candidate buckets");
        if impact==0{return Ok(json!({"status":"active_attention_stopped","reason":"zero_decision_impact","comparisons":comparisons,"reader_calls":0,"world_commitment":false}))}
        let (d,w)=candidates[&bucket].iter().copied().min_by_key(|(d,w)|(
            known_families.contains(&d.template_family_sha256),known_docs.contains(&d.source_sha256),
            &d.source_sha256,&d.question_sha256,&w.window_id_sha256)).expect("nonempty measured candidates");
        Ok(json!({"status":"attention_measurement_requested","source_sha256":d.source_sha256,"question_sha256":d.question_sha256,
            "template_family_sha256":d.template_family_sha256,"window_id_sha256":w.window_id_sha256,
            "window_index":w.window_index,"bucket":bucket,"top_k_membership_symmetric_difference":impact,
            "prior_resolved_document_support":n,"comparisons":comparisons,"reader_calls":0,
            "label_requested_from_independent_custodian":true,"raw_text_persisted":false,"world_commitment":false}))
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    fn f(q:&str,text:&str)->Features{
        let t=Instant::now();let mut b=Budget{steps:0,begin:&t};
        let q=query(q,&mut b).unwrap();features(text,text.bytes().filter(|x|*x==b'.').count(),&q,&mut b).unwrap()
    }
    #[test]fn deterministic_literal_feature_bands_and_fragments(){
        let a=f("Who helped a dog?","Néva helped a dog.");
        assert_eq!(a.overlap,2);assert_eq!(a.bucket.fragment,"all");assert_eq!(a.bucket.shared_order,"aligned");
        let b=f("Who helped a dog?","A dog helped Néva.");
        assert_eq!(b.bucket.shared_order,"reversed");
        let c=f("Who helped a dog?","Néva helped. A dog left.");
        assert_eq!(c.bucket.fragment,"some");assert_eq!(c.bucket.shared_order,"aligned");
        let d=f("Who helped a dog?","She said that he did not help a dog.");
        assert!(d.bucket.negative_marker&&d.bucket.report_marker);
        assert_eq!(f("Who saw Émi?","ÉMI saw a cat.").overlap,2);
        assert_eq!(f("Who helped a dog?","Néva helped a dog.").bucket,a.bucket);
    }
    fn fake_observation(i:u8,source:u8,family:u8,bucket:&Bucket,label:Label)->Observation{
        let mut o=Observation{source_sha256:text_sha(&format!("authored-doc-{source}")),
            question_sha256:text_sha("authored-question"),document_id_sha256:text_sha(&format!("authored-id-{i}")),
            template_family_sha256:text_sha(&format!("authored-family-{family}")),window_id_sha256:text_sha(&format!("authored-window-{i}")),
            window_index:0,bucket:bucket.clone(),annotation_sha256:text_sha("authored-annotation"),
            local_receipt_sha256:Some(text_sha("authored-fake-receipt")),measurement_sha256:String::new(),
            actual_positive_candidates:if label==Label::Unknown{0}else{1},
            matched_witnesses:usize::from(label==Label::Useful),wrong_witnesses:usize::from(label==Label::NotUseful),label};
        o.measurement_sha256=seal_observation(&o).unwrap();o
    }
    #[test]fn discrete_support_distinct_documents_unknown_and_conflict(){
        let b=f("Who helped a dog?","Néva helped a dog.").bucket;
        let mut obs=vec![fake_observation(0,0,0,&b,Label::Useful),fake_observation(1,1,1,&b,Label::Useful)];
        assert_eq!(compile_table(&obs).unwrap()[0].priority,"neutral");
        obs.push(fake_observation(2,2,1,&b,Label::Useful));
        assert_eq!(compile_table(&obs).unwrap()[0].priority,"supported_useful");
        obs.push(fake_observation(3,3,2,&b,Label::Unknown));
        assert_eq!(compile_table(&obs).unwrap()[0].priority,"supported_useful");
        obs.push(fake_observation(4,4,2,&b,Label::NotUseful));
        assert_eq!(compile_table(&obs).unwrap()[0].priority,"mixed_neutral");
        let mut bad=obs.clone();bad[0].matched_witnesses=0;
        assert!(compile_table(&bad).is_err());
        let duplicate=vec![obs[0].clone(),obs[0].clone()];
        assert!(compile_table(&duplicate).is_err());
        let one_family=vec![fake_observation(5,5,0,&b,Label::Useful),fake_observation(6,6,0,&b,Label::Useful),fake_observation(7,7,0,&b,Label::Useful)];
        assert_eq!(compile_table(&one_family).unwrap()[0].priority,"neutral");
    }
    fn case(name:&str,id:&str,family:&str,unknown:bool)->Value{
        let passage=format!("{name} helped a dog.");
        json!({"document_id":id,"template_family":family,"passage":passage,"question":"Who helped a dog?",
            "window_index":0,"annotation":{"status":if unknown{"unknown"}else{"complete"},"witnesses":if unknown{vec![]}else{vec![json!({
                "answer_span":{"start_byte":0,"end_byte":name.len(),"text":name},"support_span":{"start_byte":0,"end_byte":passage.len(),"text":passage},
                "predicate":"help","role":"agent"})]}}})
    }
    #[test]fn actual_reviewed_training_reorders_same_local_reader_and_cold_challenge(){
        let Some(p)=std::env::var_os("IDEA_A9K_ATTENTION_SMOKE_DB")else{
            eprintln!("no disposable registered development DB; A9k actual smoke not run");return;
        };
        let path=std::path::PathBuf::from(p);
        let mut store=Store::open(&path).unwrap();
        let spec=json!({"attestation":ATTEST,"cases":[
            case("Néva","a9k-authored-doc-neva","a9k-family-one",false),
            case("Télin","a9k-authored-doc-telin","a9k-family-one",false),
            case("Mivaro","a9k-authored-doc-mivaro","a9k-family-two",false)]});
        let trained=store.a9_attention_train("a9k-development-policy",spec).unwrap();
        let policy=&trained["policy"];
        assert_eq!(policy["table"][0]["priority"],"supported_useful","{trained}");
        assert_eq!(policy["table"][0]["useful"],3);
        assert_eq!(policy["table"][0]["resolved_documents"],3);
        assert_eq!(policy["table"][0]["resolved_template_families"],2);
        let before=store.book.clone();
        let passage=format!("She said that he helped a dog.\n\n{}.\n\nOril helped a dog.","z".repeat(16_385));
        let q="Who helped a dog?";
        let doc=json!({"mode":"document","call_budget":1});
        let lex=json!({"mode":"lexical","call_budget":1});
        let learned=json!({"mode":"learned","attention_policy_id":"a9k-development-policy","call_budget":1});
        let p=store.a9_attention_plan(&passage,q,learned.clone()).unwrap();
        assert_eq!(p["evaluation_order"],json!([1,0]),"{p}");
        assert_eq!(p["reader_calls"],0);assert_eq!(p["withheld_blocks"].as_array().unwrap().len(),1);
        let a=store.a9_read_evidence_windows_attention(&passage,q,doc).unwrap();
        let l=store.a9_read_evidence_windows_attention(&passage,q,lex).unwrap();
        let b=store.a9_read_evidence_windows_attention(&passage,q,learned.clone()).unwrap();
        assert_eq!(a["evaluation_order"],json!([0,1]));assert_eq!(l["evaluation_order"],json!([0,1]));
        assert_eq!(b["evaluation_order"],json!([1,0]));assert_eq!(b["scheduled_local_calls"],1);
        assert!(a["local_evidence_candidates"].as_array().unwrap().is_empty(),"{a}");
        assert!(l["local_evidence_candidates"].as_array().unwrap().is_empty(),"{l}");
        assert_eq!(b["local_evidence_candidates"].as_array().unwrap().len(),1,"{b}");
        assert_eq!(b["local_evidence_candidates"][0]["answer_spans"][0]["text"],"Oril");
        assert_eq!(b["verified_answers"],json!([]));assert_eq!(b["globally_verified"],false);
        assert_eq!(b["windows"][0]["attempted"],false);assert!(b["windows"][0]["attempt_sequence"].is_null());
        assert_eq!(b["windows"][1]["attempted"],true);assert_eq!(b["windows"][1]["attempt_sequence"],1);
        let w=&b["windows"][1]["original_range"];
        let local=&passage[w["start_byte"].as_u64().unwrap()as usize..w["end_byte"].as_u64().unwrap()as usize];
        let direct=store.a9_read_evidence(local,q).unwrap();
        assert_eq!(b["windows"][1]["local_receipt"],direct);
        assert_eq!(b["windows"][1]["local_receipt_sha256"],sha(&direct).unwrap());
        // Equal two-call opportunity, rank changes only scheduling, not
        // source-coordinate candidates or the exact local proof receipt.
        let two_doc=store.a9_read_evidence_windows_attention(&passage,q,json!({"mode":"document","call_budget":2})).unwrap();
        let two_learned=store.a9_read_evidence_windows_attention(&passage,q,json!({"mode":"learned","attention_policy_id":"a9k-development-policy","call_budget":2})).unwrap();
        assert_eq!(two_doc["local_evidence_candidates"],two_learned["local_evidence_candidates"]);
        for (x,y) in two_doc["windows"].as_array().unwrap().iter().zip(two_learned["windows"].as_array().unwrap()){
            assert_eq!(x["window_id"],y["window_id"]);assert_eq!(x["local_receipt"],y["local_receipt"]);
        }
        let fallback=store.a9_attention_plan(&passage,q,json!({"mode":"learned","attention_policy_id":"missing-attention","call_budget":1})).unwrap();
        assert_eq!(fallback["evaluation_order"],json!([0,1]));
        assert_eq!(fallback["attention"]["fallback_reason"],"attention_policy_not_found");
        let pool_windows:Vec<_>=p["windows"].as_array().unwrap().iter().map(|w|json!({
            "window_id_sha256":text_sha(w["window_id"].as_str().unwrap()),"window_index":w["window_index"],
            "bucket":w["attention_features"]["bucket"],"distinct_content_overlap":w["attention_features"]["distinct_content_overlap"]})).collect();
        let next=store.a9_attention_next(json!({"attestation":"complete_planned_training_feature_pool_v1","call_budget":1,
            "documents":[{"source_sha256":p["source_sha256"],"question_sha256":p["question_sha256"],
            "template_family_sha256":text_sha("a9k-active-family"),"windows":pool_windows}]})).unwrap();
        assert_eq!(next["status"],"attention_measurement_requested","{next}");
        assert_eq!(next["reader_calls"],0);assert_eq!(next["top_k_membership_symmetric_difference"],2);
        assert_eq!(store.book,before,"read-only scheduling changed graph");
        let challenge=json!({"attestation":ATTEST,"cases":[case("Oril","a9k-authored-doc-oril","a9k-family-two",true)]});
        let new=store.a9_attention_challenge("a9k-development-policy","a9k-development-policy-v2",challenge).unwrap();
        assert_eq!(new["policy"]["table"][0]["unknown"],1);
        assert_eq!(new["policy"]["table"][0]["priority"],"supported_useful");
        assert_eq!(store.a9_attention_status("a9k-development-policy").unwrap()["status"],"attention_policy_stale_or_challenged");
        let stale=store.a9_attention_plan(&passage,q,learned).unwrap();
        assert_eq!(stale["attention"]["fallback_reason"],"stale_or_challenged_attention_policy");
        store.close().unwrap();
        let reopened=Store::open(&path).unwrap();
        assert_eq!(reopened.a9_attention_status("a9k-development-policy-v2").unwrap()["status"],"attention_policy_valid");
        reopened.close().unwrap();
    }
}
