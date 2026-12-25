//! Staged Rust adapter: actual learned chart Q graph -> typed document deduction.
//! No new learned weights, hand-written mapping of WH position to roles, or
//! supplied answer strings. Explicit reference confirmation required.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::io::Write;
use std::process::{Command,Stdio};

type R<T>=Result<T,String>;
fn fail(reason:&str,detail:Value)->Value {
    json!({"status":"unsupported_question","reason":reason,"detail":detail,"world_commitment":false})
}
fn call(bin:&str,db:&str,args:&[&str])->R<Value>{
    let out=Command::new(bin).arg(db).args(args).output().map_err(|e|e.to_string())?;
    if !out.status.success(){return Err(String::from_utf8_lossy(&out.stderr).into_owned())}
    serde_json::from_slice(&out.stdout).map_err(|e|e.to_string())
}
fn deduce(bin:&str,db:&str,id:&str,q:&Value)->R<Value>{
    // Actual public JSONL Store endpoint, not a local reimplementation of inference.
    let mut child=Command::new(bin).arg(db).arg("serve").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e|e.to_string())?;
    let request=json!({"op":"discourse-deduce","id":id,"query":q});
    let mut stdin=child.stdin.take().ok_or("stdin unavailable")?;
    writeln!(stdin,"{}",request).map_err(|e|e.to_string())?;drop(stdin);
    let out=child.wait_with_output().map_err(|e|e.to_string())?;
    if !out.status.success(){return Err(String::from_utf8_lossy(&out.stderr).into_owned())}
    let v:Value=serde_json::from_slice(&out.stdout).map_err(|e|e.to_string())?;
    if v["ok"]!=true{return Err(format!("deduction endpoint: {}",v["error"]))}
    Ok(v["result"].clone())
}
fn byte_surface<'a>(text:&'a str,s:&Value)->R<&'a str>{
    let a:usize=s["start_byte"].as_u64().ok_or("span start")?.try_into().map_err(|_|"span overflow")?;
    let b:usize=s["end_byte"].as_u64().ok_or("span end")?.try_into().map_err(|_|"span overflow")?;
    if a>=b{return Err("empty span".into())}
    text.get(a..b).ok_or("invalid UTF8 span".into())
}
fn token_span(question:&str,ts:&[Value],i:usize)->R<Value>{
    let t=ts.get(i).ok_or("missing token anchor")?;
    if t["index"].as_u64()!=Some(i as u64)||t["surface"].as_str()!=Some(byte_surface(question,t)?){return Err("invalid token anchor".into())}
    Ok(t.clone())
}
fn evidence_span(text:&str,id:&str,s:&Value)->R<Value>{
    if s["source"].as_str()!=Some(id){return Err("nonlocal alias evidence".into())}
    let surface=byte_surface(text,s)?;
    Ok(json!({"source":id,"start_byte":s["start_byte"],"end_byte":s["end_byte"],"text":surface}))
}
fn alias_options(snapshot:&Value,id:&str,name:&str)->R<Vec<Value>>{
    if snapshot["source"]["id"].as_str()!=Some(id){return Err("document identity mismatch".into())}
    let text=snapshot["source"]["text"].as_str().ok_or("missing exact source")?;
    let mut out=Vec::new();
    for e in snapshot["entities"].as_array().ok_or("missing entity array")? {
        // Only already persisted named mentions, never common nouns guessed to
        // be proper names. Alias spelling proposes a candidate, not identity.
        if !e["features"].as_array().is_some_and(|x|x.is_empty()){continue}
        let n=e["entity_id"].as_u64().ok_or("invalid entity ID")?;
        let mut grounds=Vec::new();
        for a in e["aliases"].as_array().ok_or("invalid alias array")?{
            if a["text"].as_str()==Some(name){
                let ev=evidence_span(text,id,&a["evidence"])?;
                if ev["text"].as_str()!=Some(name){return Err("alias evidence mismatch".into())}
                grounds.push(ev);
            }
        }
        if !grounds.is_empty(){
            out.push(json!({"entity":format!("discourse:{id}:entity:{n}"),"grounds":grounds,
                            "identity_resolved_by_question":false}));
        }
    }
    Ok(out)
}
fn compile(question:&str,id:&str,chart:&Value,snapshot:&Value,confirmed:Option<&str>)->R<Value>{
    if question.is_empty()||question.len()>2048{return Err("question size".into())}
    if chart["input"].as_str()!=Some(question)||chart["provenance"]["registered"]!=true||
        chart["provenance"]["source"]!="source:phase33-chart"||chart["provenance"]["asserted_world_fact"]!=false{
        return Err("unverified learned chart response".into())
    }
    if chart["status"]!="candidate"{
        return Ok(fail("learned_question_chart_abstained",chart["reason"].clone()))
    }
    if !chart["extensional_projection"].is_null(){return Ok(fail("not_a_question_projection",Value::Null))}
    let ts=chart["token_spans"].as_array().ok_or("token spans")?;
    if ts.len()<2||ts.len()>64{return Ok(fail("token_count",Value::Null))}
    let mut end=0;
    for i in 0..ts.len(){
        let t=token_span(question,ts,i)?;
        let a=t["start_byte"].as_u64().unwrap() as usize;
        let b=t["end_byte"].as_u64().unwrap() as usize;
        if a<end||!question.get(end..a).is_some_and(|s|s.chars().all(char::is_whitespace)){return Err("uncovered token span".into())}
        end=b;
    }
    if !question.get(end..).is_some_and(|s|s.chars().all(char::is_whitespace))||ts.last().unwrap()["surface"]!="?"{
        return Ok(fail("question_terminator_or_token_coverage",Value::Null))
    }
    // WH marker is a safety boundary, NOT a role-mapping rule. The learned
    // graph's unique '?' role determines which semantic variable is selected.
    let wh:Vec<_>=ts.iter().filter(|t|t["surface"].as_str().is_some_and(|s|matches!(s.to_lowercase().as_str(),"who"|"whom"))).collect();
    if wh.len()!=1{return Ok(fail("only_one_person_wh_marker_supported",Value::Null))}
    let root:usize=chart["root"]["Var"].as_u64().ok_or("non-event root")?.try_into().map_err(|_|"root overflow")?;
    let pred_span=token_span(question,ts,root)?;
    let mut predicate=None::<String>;
    let mut roles=BTreeMap::<String,Value>::new();
    let mut named=None::<(String,String,Value)>;
    let mut wh_role=None::<String>;
    let mut used=BTreeSet::<usize>::from([root,wh[0]["index"].as_u64().unwrap() as usize]);
    let atoms=chart["meaning_graph"].as_array().ok_or("missing graph")?;
    if atoms.is_empty()||atoms.len()>3{return Ok(fail("only_one_local_event_supported",Value::Null))}
    for a in atoms {
        let suffix=a["suffix"].as_str().unwrap_or("");
        if a["def"]!=false||!matches!(suffix,". agent"|". theme"|". recipient"){
            return Ok(fail("nonlocal_scope_or_nominal_class_not_supported",a.clone()))
        }
        let args=a["args"].as_array().ok_or("atom args")?;
        if args.len()!=2||args[0]["Var"].as_u64()!=Some(root as u64){
            return Ok(fail("nonlocal_event_role",a.clone()))
        }
        let p=a["p"].as_str().ok_or("predicate")?;
        if predicate.as_deref().is_some_and(|x|x!=p){return Ok(fail("multiple_event_predicates",Value::Null))}
        predicate=Some(p.into());
        let role=suffix[2..].to_string();
        let Some(n)=args[1]["Name"].as_str()else{return Ok(fail("nominal_class_or_reference_not_supported",a.clone()))};
        if roles.contains_key(&role){return Ok(fail("duplicate_role",Value::Null))}
        if n=="?"{
            if wh_role.replace(role.clone()).is_some(){return Ok(fail("multiple_wh_roles",Value::Null))}
            roles.insert(role,json!({"var":"answer"}));
        }else{
            // Syntactic chart may propose names through orthographic lexical
            // bridge. Exact surface match is evidence for a candidate only.
            let matches:Vec<_>=ts.iter().filter(|t|t["surface"].as_str()==Some(n)).collect();
            if matches.len()!=1||named.is_some(){return Ok(fail("multiple_or_unanchored_named_arguments",Value::Null))}
            let idx=matches[0]["index"].as_u64().unwrap() as usize;
            if !used.insert(idx){return Ok(fail("overlapping_role_anchors",Value::Null))}
            named=Some((role.clone(),n.into(),matches[0].clone()));
            roles.insert(role,json!({"unconfirmed_name":n}));
        }
    }
    let Some(wh_role)=wh_role else{return Ok(fail("no_learned_wh_role",Value::Null))};
    // Reject any unrepresented content/scope word. This whitelist only
    // admits bounded structural auxiliaries/voice markers; grammar/roles
    // have already come entirely from the registered chart.
    for t in ts{
        let i=t["index"].as_u64().unwrap() as usize;
        if !used.contains(&i)&&!matches!(t["surface"].as_str().unwrap_or("").to_lowercase().as_str(),"?"|"did"|"does"|"do"|"was"|"were"|"is"|"are"|"by"|"to"){
            return Ok(fail("unanchored_question_token",t.clone()))
        }
    }
    // Only unresolved PROPN hypotheses for the actually anchored name may
    // enter this compiler. Never silently choose WordNet lexical senses.
    if let Some(h)=chart["lexical_bridge"]["lexical_hypotheses"].as_array(){
        for e in h{
            let hs=e["hypotheses"].as_array().ok_or("lexical hypotheses")?;
            // Bridge may list an UNUSED noun hypothesis at the event root
            // (e.g. help as noun). A root event contains no nominal atom:
            // a noun-only alternative cannot be the selected verb reading.
            // Any proposed V at root remains unresolved and is rejected.
            let unused_root_noun=e["token_index"].as_u64()==Some(root as u64)&&
                !hs.is_empty()&&hs.iter().all(|x|x["category"]=="N"&&x["sense_selected"]==false);
            if unused_root_noun{continue}
            if named.as_ref().is_none_or(|(_,n,t)|e["surface"].as_str()!=Some(n)||e["token_index"]!=t["index"])||
                hs.is_empty()||!hs.iter().all(|x|x["category"]=="P"&&x["sense_selected"]==false){
                return Ok(fail("unresolved_non_name_lexical_hypothesis",e.clone()))
            }
        }
    }
    let pred=predicate.ok_or("no event predicate")?;
    if chart["root_lemma"].as_str()!=Some(pred.as_str()){return Err("event lemma mismatch".into())}
    let mut grounding=Value::Null;
    if let Some((role,name,mention))=named{
        let options=alias_options(snapshot,id,&name)?;
        // A singleton lexical match is not identity. Explicit confirmation
        // from the caller is mandatory. Multiple options are retained.
        grounding=json!({"role":role,"question_mention":mention,"candidates":options,
            "exhaustive":false,"requires_explicit_confirmation":true});
        let Some(key)=confirmed else {
            return Ok(json!({"status":if options.is_empty(){"missing_reference"}else{"reference_confirmation_required"},
                "candidate_roles":roles,"predicate":pred,"wh_role":wh_role,
                "predicate_span":pred_span,"wh_span":wh[0],"grounding":grounding,
                "chart_provenance":chart["provenance"],"world_commitment":false}))
        };
        if !options.iter().any(|e|e["entity"].as_str()==Some(key)){
            return Ok(fail("confirmed_key_not_a_local_alias_candidate",grounding))
        }
        roles.insert(role,json!({"entity":key}));
        grounding["explicit_caller_choice"]=json!(key);
    }else if confirmed.is_some(){return Ok(fail("unexpected_reference_confirmation",Value::Null))}
    let mut clause=serde_json::Map::new();clause.insert("predicate".into(),json!(pred));
    for (r,t) in roles{clause.insert(r,t);}
    Ok(json!({"status":"typed_query_candidate","query":{"clauses":[clause],"select":["answer"]},
        "wh_role":wh_role,"wh_span":wh[0],"predicate_span":pred_span,"grounding":grounding,
        "chart_provenance":chart["provenance"],"world_commitment":false,
        "note":"One learned positive event question. Caller-confirmed document-local mention; no global identity or world truth."}))
}
fn run()->R<Value>{
    let args:Vec<_>=std::env::args().skip(1).collect();
    if !(4..=5).contains(&args.len()){return Err("usage: compiler IDEA_BIN DB DOCUMENT QUESTION [CONFIRMED_ENTITY_KEY]".into())}
    let (bin,db,id,q)=(&args[0],&args[1],&args[2],&args[3]);
    let chart=call(bin,db,&["chart-parse",q])?;
    let snapshot=call(bin,db,&["discourse-view",id])?;
    let mut result=compile(q,id,&chart,&snapshot,args.get(4).map(String::as_str))?;
    if result["status"]=="typed_query_candidate"{
        result["execution"]=deduce(bin,db,id,&result["query"])?;
    }
    Ok(result)
}
fn main(){
    match run(){Ok(v)=>println!("{}",serde_json::to_string_pretty(&v).unwrap()),
        Err(e)=>{eprintln!("{e}");std::process::exit(1)}}
}
