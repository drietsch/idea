//! A9c: real learned question graph -> document-local typed deduction.
//! No role assignment from word positions; no name equality identity claims.
//! Compiler preserves class constraints and explicit caller reference choices.
use super::{Res,Store};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

type R<T>=Result<T,String>;
fn fail(reason:&str,detail:Value)->Value {
    json!({"status":"unsupported_question","reason":reason,"detail":detail,"world_commitment":false})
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
fn class_options(snapshot:&Value,id:&str,class:&str)->R<Vec<Value>>{
    if snapshot["source"]["id"].as_str()!=Some(id){return Err("document identity mismatch".into())}
    let text=snapshot["source"]["text"].as_str().ok_or("missing exact source")?;
    let mut out=Vec::new();
    let negative=format!("!{class}");
    for e in snapshot["entities"].as_array().ok_or("missing entity array")? {
        let fs=e["features"].as_array().ok_or("invalid semantic feature array")?;
        if !fs.iter().all(Value::is_string){return Err("malformed type features".into())}
        // Feature membership is a positive typed claim from the persisted
        // passage graph, not real-world truth or a WordNet lexical prior.
        // Contradictory/absent type evidence is not admitted.
        if !fs.iter().any(|f|f.as_str()==Some(class))||fs.iter().any(|f|f.as_str()==Some(&negative)){continue}
        let n=e["entity_id"].as_u64().ok_or("invalid entity ID")?;
        let evidence=evidence_span(text,id,&e["introduced"])?;
        out.push(json!({"entity":format!("discourse:{id}:entity:{n}"),"class":class,
                        "class_evidence":evidence,"feature_source":"persisted_passage_candidate",
                        "world_commitment":false}));
    }
    Ok(out)
}
pub(super) fn compile(question:&str,id:&str,chart:&Value,snapshot:&Value,confirmed:Option<&str>)->R<Value>{
    compile_mode(question,id,chart,snapshot,confirmed,false)
}
fn compile_mode(question:&str,id:&str,chart:&Value,snapshot:&Value,confirmed:Option<&str>,expanded:bool)->R<Value>{
    compile_identity_mode(question,id,chart,snapshot,confirmed,expanded,false)
}
fn compile_hypothetical(question:&str,id:&str,chart:&Value,snapshot:&Value,key:&str)->R<Value>{
    compile_identity_mode(question,id,chart,snapshot,Some(key),true,true)
}
fn compile_identity_mode(question:&str,id:&str,chart:&Value,snapshot:&Value,confirmed:Option<&str>,expanded:bool,hypothetical:bool)->R<Value>{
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
    // Marker check is a narrow safety boundary, NOT role mapping. Only the
    // actual learned graph's '?' gap identifies the selected role.
    let wh:Vec<_>=ts.iter().filter(|t|t["surface"].as_str().is_some_and(|s|match s.to_lowercase().as_str(){
        "who"|"whom"=>true,"what"=>expanded,_=>false
    })).collect();
    if wh.len()!=1{return Ok(fail(if expanded{"only_one_supported_wh_marker"}else{"only_one_person_wh_marker_supported"},Value::Null))}
    if expanded&&ts.iter().any(|t|t["surface"].as_str().is_some_and(|s|{
        let w=s.to_lowercase(); matches!(w.as_str(),"not"|"never"|"no"|"cannot"|"must"|"might"|"may"|"could"|"would"|"should"|"can"|"if"|"all"|"every"|"any"|"either"|"neither"|"or"|"some"|"he"|"she"|"it"|"they"|"him"|"her"|"them"|"we"|"us"|"i"|"you"|"me")||w.ends_with("n't")||w.ends_with("n’t")
    })){return Ok(fail("unsupported_surface_scope",Value::Null))}
    let root:usize=chart["root"]["Var"].as_u64().ok_or("non-event root")?.try_into().map_err(|_|"root overflow")?;
    let pred_span=token_span(question,ts,root)?;
    if root==wh[0]["index"].as_u64().unwrap() as usize||root+1==ts.len(){
        return Ok(fail("event_root_overlaps_question_marker",Value::Null))
    }
    let mut predicate=None::<String>;
    let mut roles=BTreeMap::<String,Value>::new();
    let mut named=None::<(String,String,Value)>;
    let mut classes=Vec::<(String,String,Value,usize)>::new();
    let mut wh_role=None::<String>;
    let mut used=BTreeSet::<usize>::from([root,wh[0]["index"].as_u64().unwrap() as usize]);
    let atoms=chart["meaning_graph"].as_array().ok_or("missing graph")?;
    if atoms.is_empty()||atoms.len()>if expanded{5}else{4}{return Ok(fail("only_one_local_event_supported",Value::Null))}
    // Learned unary noun-class evidence is indexed by the exact variable
    // that the learned semantic role graph refers to. No surface role guess.
    let mut nominals=BTreeMap::<usize,String>::new();
    for a in atoms {
        let suffix=a["suffix"].as_str().ok_or("missing atom suffix")?;
        if suffix=="" {
            if a["def"]!=false{return Ok(fail("definite_or_scoped_nominal_not_supported",a.clone()))}
            let args=a["args"].as_array().ok_or("nominal atom args")?;
            if args.len()!=1{return Ok(fail("nonunary_nominal_atom",a.clone()))}
            let i:usize=args[0]["Var"].as_u64().ok_or("nominal variable")?.try_into().map_err(|_|"nominal index")?;
            let n=a["p"].as_str().ok_or("nominal class")?;
            if n.is_empty()||nominals.insert(i,n.into()).is_some(){return Ok(fail("ambiguous_nominal_class",a.clone()))}
        }
    }
    for a in atoms {
        let suffix=a["suffix"].as_str().ok_or("missing atom suffix")?;
        if suffix==""{continue}
        if a["def"]!=false||!matches!(suffix,". agent"|". theme"|". recipient"){
            return Ok(fail("nonlocal_scope_or_role_not_supported",a.clone()))
        }
        let args=a["args"].as_array().ok_or("atom args")?;
        if args.len()!=2||args[0]["Var"].as_u64()!=Some(root as u64){
            return Ok(fail("nonlocal_event_role",a.clone()))
        }
        let p=a["p"].as_str().ok_or("predicate")?;
        if predicate.as_deref().is_some_and(|x|x!=p){return Ok(fail("multiple_event_predicates",Value::Null))}
        predicate=Some(p.into());
        let role=suffix[2..].to_string();
        if roles.contains_key(&role){return Ok(fail("duplicate_role",Value::Null))}
        if let Some(n)=args[1]["Name"].as_str(){
            if n=="?"{
                if wh_role.replace(role.clone()).is_some(){return Ok(fail("multiple_wh_roles",Value::Null))}
                roles.insert(role,json!({"var":"answer"}));
            }else{
                let matches:Vec<_>=ts.iter().filter(|t|t["surface"].as_str()==Some(n)).collect();
                if matches.len()!=1||named.is_some(){return Ok(fail("multiple_or_unanchored_named_arguments",Value::Null))}
                let idx=matches[0]["index"].as_u64().unwrap() as usize;
                if !used.insert(idx){return Ok(fail("overlapping_role_anchors",Value::Null))}
                named=Some((role.clone(),n.into(),matches[0].clone()));
                roles.insert(role,json!({"unconfirmed_name":n}));
            }
        }else if let Some(i)=args[1]["Var"].as_u64(){
            let i:usize=i.try_into().map_err(|_|"nominal role index")?;
            let Some(n)=nominals.remove(&i)else{return Ok(fail("untyped_nominal_role",a.clone()))};
            if classes.len()>=if expanded{2}else{1}{return Ok(fail("multiple_class_constraints_not_supported",a.clone()))}
            let noun=token_span(question,ts,i)?;
            let det=token_span(question,ts,i.checked_sub(1).ok_or("nominal without article")?)?;
            if !matches!(det["surface"].as_str().unwrap_or("").to_lowercase().as_str(),"a"|"an"){
                return Ok(fail("only_indefinite_single_class_supported",a.clone()))
            }
            if !used.insert(i)||!used.insert(i-1){return Ok(fail("overlapping_nominal_anchors",a.clone()))}
            let nstart=det["start_byte"].as_u64().unwrap() as usize;
            let nend=noun["end_byte"].as_u64().unwrap() as usize;
            let mention=json!({"start_byte":nstart,"end_byte":nend,"surface":question.get(nstart..nend).ok_or("nominal span")?,
                               "nominal_head":noun,"determiner":det});
            classes.push((role.clone(),n.clone(),mention,i));
            roles.insert(role,json!({"existential_class":n}));
        }else{return Ok(fail("malformed_role_argument",a.clone()))}
    }
    if !nominals.is_empty(){return Ok(fail("unlinked_nominal_class",Value::Null))}
    let Some(wh_role)=wh_role else{return Ok(fail("no_learned_wh_role",Value::Null))};
    for t in ts{
        let i=t["index"].as_u64().unwrap() as usize;
        if !used.contains(&i)&&!matches!(t["surface"].as_str().unwrap_or("").to_lowercase().as_str(),"?"|"did"|"does"|"do"|"was"|"were"|"is"|"are"|"by"|"to"){
            return Ok(fail("unanchored_question_token",t.clone()))
        }
    }
    // Any selected WordNet-sense hypothesis at the class or verb position
    // is not a verified lexical type/reading. A bridge may list unused
    // noun alternatives at an otherwise learned event root, which cannot
    // stand for the selected event because the graph has no root nominal.
    if let Some(h)=chart["lexical_bridge"]["lexical_hypotheses"].as_array(){
        for e in h{
            let hs=e["hypotheses"].as_array().ok_or("lexical hypotheses")?;
            let unused_root_noun=e["token_index"].as_u64()==Some(root as u64)&&
                !hs.is_empty()&&hs.iter().all(|x|x["category"]=="N"&&x["sense_selected"]==false);
            if unused_root_noun{continue}
            // If hypotheses were supplied at a noun atom, we cannot verify
            // that its selected class was acquired rather than hypothesized.
            if classes.iter().any(|(_,_,_,i)|e["token_index"].as_u64()==Some(*i as u64)){
                return Ok(fail("unverified_nominal_class_hypothesis",e.clone()))
            }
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
        if hypothetical{
            grounding["hypothetical_local_choice"]=json!(key);
            grounding["identity_confirmed"]=json!(false);
            grounding["conditional_not_answer"]=json!(true);
        }else{grounding["explicit_caller_choice"]=json!(key);}
    }else if confirmed.is_some(){return Ok(fail("unexpected_reference_confirmation",Value::Null))}
    let query_for=|roles:&BTreeMap<String,Value>|{
        let mut clause=serde_json::Map::new();clause.insert("predicate".into(),json!(pred));
        for (r,t) in roles{clause.insert(r.clone(),t.clone());}
        json!({"clauses":[clause],"select":["answer"]})
    };
    if expanded&&classes.len()==2{
        return a13::compile_two_classes(snapshot,id,&classes,&roles,&query_for,
            &wh_role,wh[0],&pred_span,&grounding,&chart["provenance"]);
    }
    if let Some((role,n,mention,_))=classes.pop(){
        let candidates=class_options(snapshot,id,&n)?;
        // Never conflate distinct individuals of the same type. Each class
        // candidate is an explicit typed exact-key substitution and uses
        // actual deduction; unknown class members remain possible.
        const MAX_CLASS_CANDIDATES:usize=32;
        let base=json!({"role":role,"class":n,"question_mention":mention,
                         "candidates":candidates,"inventory_closed":false,
                         "source":"positive typed features from the persisted passage graph"});
        if candidates.is_empty(){
            return Ok(json!({"status":"unknown_class_membership","class_grounding":base,"wh_role":wh_role,
                 "predicate_span":pred_span,"wh_span":wh[0],"grounding":grounding,
                 "chart_provenance":chart["provenance"],"world_commitment":false}))
        }
        if candidates.len()>MAX_CLASS_CANDIDATES{
            if hypothetical {
                // A13b requires exact open branch identity and known class
                // census even on resource refusal. Historical envelopes stay
                // unchanged for both legacy and explicit-choice A13 modes.
                return Ok(json!({"status":"unknown_resource_limit","reason":"class_candidate_budget","class_grounding":base,
                    "wh_role":wh_role,"wh_span":wh[0],"predicate_span":pred_span,"grounding":grounding,
                    "chart_provenance":chart["provenance"],"world_commitment":false}))
            }
            return Ok(json!({"status":"unknown_resource_limit","reason":"class_candidate_budget","class_grounding":base,"world_commitment":false}))
        }
        let alternatives:Vec<_>=candidates.iter().map(|candidate|{
            let mut r=roles.clone();r.insert(role.clone(),json!({"entity":candidate["entity"]}));
            json!({"class_candidate":candidate,"query":query_for(&r)})
        }).collect();
        return Ok(json!({"status":"typed_class_query_candidates","query_candidates":alternatives,
            "class_grounding":base,"wh_role":wh_role,"wh_span":wh[0],"predicate_span":pred_span,
            "grounding":grounding,"chart_provenance":chart["provenance"],"world_commitment":false,
            "note":"Existential class constraint retained by enumerating only typed positive local candidates; inventory is not closed. Each candidate is independently bound by actual document-local ID."}))
    }
    Ok(json!({"status":"typed_query_candidate","query":query_for(&roles),
        "wh_role":wh_role,"wh_span":wh[0],"predicate_span":pred_span,"grounding":grounding,
        "chart_provenance":chart["provenance"],"world_commitment":false,
        "note":if hypothetical{"One learned positive event question under a hypothetical local alias choice, not confirmation; no global identity or world truth."}else{"One learned positive event question. Caller-confirmed document-local mention; no global identity or world truth."}}))
}

#[path="a13_question_semantics.rs"]
mod a13;
pub(super) use a13::run as run_a13;
pub(super) use a13::run_named as run_a13b;

// Independent receipt verifier adapted verbatim except visibility from
// Idea-app/a9-staging/proof-checker/src/main.rs. It checks full proofs against
// the cold document snapshot, not against compiler guesses.
pub(super) mod proof_validation {
use super::Res;
use serde_json::{Value,json};
use sha2::{Sha256,Digest};
use std::collections::{BTreeMap,BTreeSet};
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
pub(in crate::idea) fn check(snapshot:&Value,id:&str,query:&Value,result:&Value)->Res<Value>{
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
pub(in crate::idea) fn check_class(snapshot:&Value,id:&str,role:&str,class:&str,candidate:&Value,query:&Value)->Res<Value>{
    if snapshot["source"]["id"]!=id||snapshot["world_commitment"]!=false||
        !matches!(role,"agent"|"theme"|"recipient")||class.is_empty()||
        candidate["class"]!=class||candidate["world_commitment"]!=false||
        candidate["feature_source"]!="persisted_passage_candidate"{
        return Err("invalid class constraint receipt".into())
    }
    let entity=str_field(candidate,"entity")?;
    let clauses=arr(query,"clauses")?;
    if clauses.len()!=1||clauses[0][role]!=json!({"entity":entity}){
        return Err("class constrained role absent from exact query expansion".into())
    }
    let mut matched=None;
    for e in arr(snapshot,"entities")?{
        if key(id,"entity",num(e,"entity_id")?)==entity{
            if matched.replace(e).is_some(){return Err("duplicate class constraint entity".into())}
        }
    }
    let e=matched.ok_or("class constraint entity absent")?;
    let fs=arr(e,"features")?;
    if !fs.iter().all(Value::is_string)||!fs.iter().any(|f|f.as_str()==Some(class))||
        fs.iter().any(|f|f.as_str()==Some(format!("!{class}").as_str())){
        return Err("missing or contradictory positive passage type feature".into())
    }
    if candidate["class_evidence"]!=checked_span(str_field(&snapshot["source"],"text")?,id,&e["introduced"])?{
        return Err("class constraint source evidence mismatch".into())
    }
    Ok(json!({"class_constraint_verified":true,"entity":entity,"class":class,"role":role,
              "candidate_sha256":digest(candidate)?,"query_sha256":digest(query)?,
              "source_snapshot_sha256":digest(snapshot)?,"world_truth_verified":false,
              "inventory_closed":false}))
}
}
impl Store {
    /// Actual learned question candidate and actual typed deduction. Explicit
    /// caller confirmation is required for a named document-local reference.
    /// No source registry or document is modified.
    pub fn discourse_question(&self,id:&str,question:&str,confirmed:Option<&str>)->Res<Value>{
        let built=self.discourse_cold(id)?;
        let chart=self.chart_parse(question)?;
        let mut out=compile(question,id,&chart,&built.snapshot,confirmed)?;
        // Attach the original input and selected graph for auditable compilation
        // even on abstention. Never present it as a proved interpretation.
        out["question"]=json!(question);
        out["candidate_meaning_graph"]=chart["meaning_graph"].clone();
        out["chart_provenance"]=chart["provenance"].clone();
        if out["status"]=="typed_query_candidate" {
            let q=out["query"].clone();
            let result=self.discourse_deduce(id,q.clone())?;
            let verified=proof_validation::check(&built.snapshot,id,&q,&result)?;
            out["execution"]=result;
            out["proof_verification"]=verified;
        }else if out["status"]=="typed_class_query_candidates" {
            let candidates=out["query_candidates"].as_array().ok_or("class query candidates")?;
            let role=out["class_grounding"]["role"].as_str().ok_or("class role")?;
            let class=out["class_grounding"]["class"].as_str().ok_or("class lemma")?;
            let mut executions=Vec::new();
            let mut answers=BTreeSet::<String>::new();
            let mut ambiguity=false;
            let mut resource=false;
            for x in candidates {
                let q=x["query"].clone();
                let type_receipt=proof_validation::check_class(&built.snapshot,id,role,class,&x["class_candidate"],&q)?;
                let result=self.discourse_deduce(id,q.clone())?;
                let verified=proof_validation::check(&built.snapshot,id,&q,&result)?;
                let status=result["status"].as_str().ok_or("deduction status")?;
                ambiguity|=status=="ambiguous_reference";
                resource|=status=="unknown_resource_limit";
                for a in result["answers"].as_array().ok_or("deduction answers")? {
                    if let Some(key)=a["selected"]["answer"].as_str(){answers.insert(key.into());}
                }
                executions.push(json!({"class_candidate":x["class_candidate"],"query":q,
                    "execution":result,"proof_verification":verified,"class_constraint_verification":type_receipt}));
            }
            let status=if !answers.is_empty(){"supported_by_passage"}else if resource{"unknown_resource_limit"}else if ambiguity{"ambiguous_reference"}else{"unknown"};
            out["class_execution"]=json!({"status":status,"answer_entities":answers,"alternatives":executions,
                "complete_relative_to_parsed_graph":false,"inventory_closed":false,"world_commitment":false,
                "note":"Positive answers have verified per-candidate evidence; absent membership is unknown. No closed-class, exhaustive answer or person type claim."});
        }
        Ok(out)
    }
    /// Reusable independent receipt verification for exact typed queries.
    /// Positive witness soundness only; does not prove completeness,
    /// correctness of abstention, raw-English meaning or external truth.
    pub fn discourse_verify_witnesses(&self,id:&str,query:Value,result:Value)->Res<Value>{
        let built=self.discourse_cold(id)?;
        proof_validation::check(&built.snapshot,id,&query,&result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    /// Real published priors in a CLOSED disposable v7d Store. This is authored
    /// development data only, not a held-out evaluation.
    #[test]
    fn actual_question_execution_and_verified_witnesses_development(){
        let Some(p)=std::env::var_os("IDEA_A9C_QUESTION_SMOKE_DB")else{
            eprintln!("no disposable registered v7d development DB; A9c smoke not run");return
        };
        let path=PathBuf::from(p);
        let mut store=Store::open(&path).unwrap();
        let doc="a9c-authored-names";
        let classes="a9c-authored-classes";
        let open="a9c-authored-open";
        store.discourse_observe_a7b(doc,vec!["Néva helped Oril.".into(),"Télin helped Mivaro.".into()]).unwrap();
        store.discourse_observe_a7b(classes,vec!["Néva helped a dog.".into(),"Télin helped a cat.".into(),
            "Mivaro helped a dog.".into(),"A boy helped Oril.".into()]).unwrap();
        store.discourse_observe_a7b(open,vec!["Néva helped Oril.".into(),"Oril helped Mivaro.".into()]).unwrap();
        let key=format!("discourse:{doc}:entity:1");
        let require=store.discourse_question(doc,"Who helped Oril?",None).unwrap();
        assert_eq!(require["status"],"reference_confirmation_required","{require}");
        assert!(require["execution"].is_null());
        let a=store.discourse_question(doc,"Who helped Oril?",Some(&key)).unwrap();
        assert_eq!(a["status"],"typed_query_candidate","{a}");
        assert_eq!(a["wh_role"],"agent");
        assert_eq!(a["execution"]["status"],"supported_by_passage");
        assert_eq!(a["execution"]["answers"][0]["selected"]["answer"],format!("discourse:{doc}:entity:0"));
        assert_eq!(a["proof_verification"]["verified_positive_witnesses"],1);
        assert_eq!(a["execution"]["answers"][0]["evidence"][0]["whole_evidence"]["text"],"Néva helped Oril.");
        assert_eq!(a["world_commitment"],false);
        for q in ["Who did Néva help?","Who was helped by Néva?"] {
            let b=store.discourse_question(doc,q,Some(&format!("discourse:{doc}:entity:0"))).unwrap();
            assert_eq!(b["status"],"typed_query_candidate","{b}");
            assert_eq!(b["wh_role"],"theme");
            assert_eq!(b["execution"]["answers"][0]["selected"]["answer"],key);
            assert_eq!(b["proof_verification"]["verified_positive_witnesses"],1);
        }
        let forged=store.discourse_question(doc,"Who helped Oril?",Some("discourse:other:entity:0")).unwrap();
        assert_eq!(forged["status"],"unsupported_question");
        let absent=store.discourse_question(doc,"Who helped Záren?",None).unwrap();
        assert_eq!(absent["status"],"missing_reference","{absent}");
        let unresolved=store.discourse_question(open,"Who did Oril help?",Some(&format!("discourse:{open}:entity:1"))).unwrap();
        assert_eq!(unresolved["execution"]["status"],"ambiguous_reference","{unresolved}");
        assert_eq!(unresolved["execution"]["answers"].as_array().unwrap().len(),0);
        // Class terms are not discarded: two different dog entities enter
        // exact-key expansions while the cat and boy do not.
        let dogs=store.discourse_question(classes,"Who helped a dog?",None).unwrap();
        assert_eq!(dogs["status"],"typed_class_query_candidates","{dogs}");
        assert_eq!(dogs["query_candidates"].as_array().unwrap().len(),2,"{dogs}");
        assert_eq!(dogs["class_execution"]["status"],"supported_by_passage","{dogs}");
        let ds=dogs["class_execution"]["answer_entities"].as_array().unwrap();
        assert_eq!(ds.len(),2,"{dogs}");
        assert!(ds.iter().any(|e|*e==format!("discourse:{classes}:entity:0")));
        assert!(ds.iter().any(|e|*e==format!("discourse:{classes}:entity:4")));
        for e in dogs["class_execution"]["alternatives"].as_array().unwrap(){
            assert_eq!(e["class_constraint_verification"]["class_constraint_verified"],true);
            assert_eq!(e["proof_verification"]["verified_positive_witnesses"],1);
            assert_eq!(e["class_candidate"]["class_evidence"]["text"],"a dog");
            assert_eq!(e["execution"]["world_commitment"],false);
        }
        for q in ["Who did a boy help?","Who was helped by a boy?"] {
            let b=store.discourse_question(classes,q,None).unwrap();
            assert_eq!(b["wh_role"],"theme","{b}");
            assert_eq!(b["class_execution"]["status"],"supported_by_passage","{b}");
            assert_eq!(b["class_execution"]["answer_entities"],json!([format!("discourse:{classes}:entity:7")]));
        }
        // An unverified WordNet noun is safely unsupported, not asserted
        // as a class. A learned class absent from the source stays unknown.
        let unresolved_class=store.discourse_question(classes,"Who helped a rabbit?",None).unwrap();
        assert_eq!(unresolved_class["status"],"unsupported_question","{unresolved_class}");
        assert_eq!(unresolved_class["reason"],"unverified_nominal_class_hypothesis");
        let missing_class=store.discourse_question(classes,"Who helped a chair?",None).unwrap();
        assert_eq!(missing_class["status"],"unknown_class_membership","{missing_class}");
        let definite=store.discourse_question(classes,"Who helped the dog?",None).unwrap();
        assert_eq!(definite["status"],"unsupported_question","{definite}");
        // Independent receipt checker rejects a forged evidence span.
        let mut tampered=a["execution"].clone();
        tampered["answers"][0]["evidence"][0]["whole_evidence"]["text"]=json!("fabricated");
        assert!(store.discourse_verify_witnesses(doc,a["query"].clone(),tampered).is_err());
        let mut bad_type=dogs["class_execution"]["alternatives"][0]["class_candidate"].clone();
        bad_type["class"]=json!("cat");
        let built=store.discourse_cold(classes).unwrap();
        let q=&dogs["class_execution"]["alternatives"][0]["query"];
        assert!(proof_validation::check_class(&built.snapshot,classes,"theme","cat",&bad_type,q).is_err());
        store.close().unwrap();
        let store=Store::open(&path).unwrap();
        assert_eq!(a,store.discourse_question(doc,"Who helped Oril?",Some(&key)).unwrap());
        assert_eq!(dogs,store.discourse_question(classes,"Who helped a dog?",None).unwrap());
        store.close().unwrap();
    }
}
