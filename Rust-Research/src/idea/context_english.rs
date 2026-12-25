//! A8e bounded explicit English grammar for versioned A8d context programs.
//! This is an auditable supplied syntax, not acquired unrestricted language.
//! A question never creates an observation or binds a hypothetical world.
use super::{Res,Store,valid_id};
use serde::Serialize;
use serde_json::{Value,json};
use std::collections::BTreeSet;

type PResult<T> = Result<T,&'static str>;
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
struct Token {text:String,start_byte:usize,end_byte:usize}
impl Token{fn is_word(&self)->bool{self.text.chars().any(char::is_alphanumeric)}}
fn tokenize(s:&str)->PResult<Vec<Token>>{
    if s.is_empty()||s.len()>2048{return Err("empty or oversized question")}
    let mut out=vec![];let mut it=s.char_indices().peekable();
    while let Some((start,c))=it.next(){
        if c.is_whitespace(){continue}
        let mut end=start+c.len_utf8();
        if c.is_alphanumeric()||matches!(c,'-'|'_'){
            while let Some(&(i,ch))=it.peek(){
                if !(ch.is_alphanumeric()||matches!(ch,'-'|'_')){break}
                it.next();end=i+ch.len_utf8();
            }
        }else if !matches!(c,','|'?'|'='){return Err("unsupported punctuation or unit expression")}
        out.push(Token{text:s[start..end].into(),start_byte:start,end_byte:end});
        if out.len()>80{return Err("oversized question token sequence")}
    }Ok(out)
}
#[derive(Clone,Debug,Serialize)]
struct Constraint {feature:Token,value:Token}
#[derive(Clone,Debug,Serialize)]
#[serde(tag="intent",rename_all="snake_case")]
enum Query{
    ContextCandidate,
    Applicability{entity:Token},
    Occurrence{entity:Token,predicate:Token,theme:Token,time:Token,recipient:Option<Token>},
}
#[derive(Clone,Debug,Serialize)]
struct Parsed {world:Token,marker:Option<Token>,constraints:Vec<Constraint>,query:Query}
struct Parser {tokens:Vec<Token>,i:usize}
impl Parser{
    fn peek(&self,k:&str)->bool{self.tokens.get(self.i).is_some_and(|t|t.text.eq_ignore_ascii_case(k))}
    fn take(&mut self)->PResult<Token>{let t=self.tokens.get(self.i).ok_or("incomplete question")?.clone();self.i+=1;Ok(t)}
    fn eat(&mut self,k:&str)->bool{if self.peek(k){self.i+=1;true}else{false}}
    fn expect(&mut self,k:&str)->PResult<()>{if self.eat(k){Ok(())}else{Err("unsupported or incomplete English construction")}}
    fn word(&mut self)->PResult<Token>{
        let t=self.take()?;if !t.is_word(){return Err("expected explicit identifier or value")}Ok(t)
    }
    fn qualifier(&self)->bool{["with","under","given","if"].iter().any(|k|self.peek(k))}
    fn constraints(&mut self)->PResult<Vec<Constraint>>{
        let mut out=vec![];let mut seen=BTreeSet::new();
        loop{
            let feature=self.word()?;
            if !seen.insert(feature.text.clone()){return Err("duplicate or contradictory context feature")}
            if !self.eat("is"){self.eat("=");}
            let value=self.word()?;
            out.push(Constraint{feature,value});
            if !self.eat("and"){break}
        }
        Ok(out)
    }
    fn query(&mut self)->PResult<Query>{
        if self.eat("which"){
            self.expect("context")?;self.expect("applies")?;
            return Ok(Query::ContextCandidate)
        }
        self.expect("does")?;
        if self.eat("the"){
            self.eat("selected");self.expect("rule")?;self.expect("apply")?;self.expect("to")?;
            return Ok(Query::Applicability{entity:self.word()?})
        }
        let entity=self.word()?;
        let predicate=self.word()?;
        let theme=self.word()?;
        self.expect("during")?;let time=self.word()?;
        let recipient=if self.eat("for"){Some(self.word()?)}else{None};
        Ok(Query::Occurrence{entity,predicate,theme,time,recipient})
    }
}
fn parse(s:&str)->PResult<Parsed>{
    let mut p=Parser{tokens:tokenize(s)?,i:0};
    // Both forms require an explicit observed world. A bare hypothetical
    // "if X, ..." cannot silently designate or create one.
    let (world,marker,constraints)=if p.eat("in"){
        p.expect("world")?;let world=p.word()?;
        let comma=p.eat(",");
        if p.qualifier(){
            let marker=p.take()?;let constraints=p.constraints()?;p.expect(",")?;
            (world,Some(marker),constraints)
        }else{
            if !comma{return Err("expected comma before question or explicit context qualifier")}
            (world,None,vec![])
        }
    }else if p.peek("given")||p.peek("under")||p.peek("with")||p.peek("if"){
        let marker=p.take()?;let constraints=p.constraints()?;
        p.expect("in")?;p.expect("world")?;let world=p.word()?;p.expect(",")?;
        (world,Some(marker),constraints)
    }else{return Err("explicit observed world and bounded context construction required")};
    let query=p.query()?;p.expect("?")?;
    if p.i!=p.tokens.len(){return Err("multiple or trailing propositions unsupported")}
    Ok(Parsed{world,marker,constraints,query})
}
fn abstain(reason:&str,text:&str,parsed:Option<&Parsed>,detail:Value)->Value{
    json!({"status":"abstain","reason":reason,"question":text,"reading":parsed,
        "detail":detail,"answer":Value::Null,"world_commitment":false,
        "grammar":"a8e_supplied_explicit_context_grammar_v1"})
}
fn material_value(raw:&str,domain:&Value)->Option<Value>{
    let value=match domain["kind"].as_str()?{
        "integer"=>json!(raw.parse::<i64>().ok()?),
        "category"=>json!(raw),
        _=>return None,
    };
    domain["values"].as_array()?.contains(&value).then_some(value)
}
impl Store{
    /// Query only an explicitly selected versioned boundary. Text is compiled
    /// into a restricted typed query; the existing A8d APIs execute it and
    /// recheck evidence. This operation is read-only.
    pub fn boundary_ask_english(&self,id:&str,text:&str)->Res<Value>{
        valid_id(id)?;
        let parsed=match parse(text){Ok(p)=>p,Err(e)=>return Ok(abstain("unsupported_english_shape",text,None,json!(e)))};
        if valid_id(&parsed.world.text).is_err(){return Ok(abstain("invalid_world_identifier",text,Some(&parsed),Value::Null))}
        let b=format!("context-boundary:{id}");
        let query_id=self.explain(&b)?;
        let root=&query_id["record"];
        if root["kind"]!="IdeaContextBoundaryInquiry"{return Err("wrong boundary inquiry record kind".into())}
        let spec=&root["value"]["spec"];
        let target=&spec["target"];
        // Occurrence meaning must explicitly match the exact target event.
        // No guessed synonym, implicit time/recipient, or other target.
        let entity=match &parsed.query{
            Query::Occurrence{entity,predicate,theme,time,recipient}=>{
                let t=json!({"predicate":predicate.text,"theme":theme.text,"time":time.text,
                    "recipient":recipient.as_ref().map(|r|&r.text)});
                if t!=*target{return Ok(abstain("exact_target_mismatch",text,Some(&parsed),json!({"requested":t,"program_target":target})))}
                Some(entity)
            }
            Query::Applicability{entity}=>Some(entity),
            Query::ContextCandidate=>None,
        };
        // Use the physical record key only to distinguish unknown world from
        // internal integrity errors. boundary_infer performs actual A8d cold
        // scope/provenance checks; logical corruption is not hidden.
        let world_key=format!("{b}:world:{}",parsed.world.text);
        if !self.book.contains_key(&world_key){
            return Ok(abstain("no_measured_world_context",text,Some(&parsed),json!({"world":parsed.world.text})))
        }
        let inference=self.boundary_infer(id,&parsed.world.text)?;
        let receipt=self.explain(&world_key)?;
        let features=&receipt["record"]["value"]["features"];
        let domains=&spec["domains"];
        let mut grounded=vec![];
        for c in &parsed.constraints{
            let Some(domain)=domains.get(&c.feature.text)else{return Ok(abstain("unknown_context_feature",text,Some(&parsed),json!(c.feature.text)))};
            let Some(v)=material_value(&c.value.text,domain)else{return Ok(abstain("unsupported_feature_value",text,Some(&parsed),json!(c.value.text)))};
            let actual=&features[&c.feature.text];
            if *actual!=v{
                return Ok(abstain("stated_condition_not_observed",text,Some(&parsed),json!({"feature":c.feature.text,
                    "stated":v,"measured":actual,"meaning":"counterfactual_or_inconsistent_condition_not_a_false_occurrence"})))
            }
            grounded.push(json!({"feature":c.feature,"value":c.value,"typed_value":v,"world_receipt":world_key}));
        }
        let source_key=receipt["record"]["links"]["FEATURE_SOURCE"].as_str().ok_or("missing feature source receipt")?;
        let mut provenance=json!({"inquiry":b,"world_receipt":world_key,"feature_source":source_key,
            "explicit_conditions_matched":grounded,"other_measured_features":features,
            "reference_program":inference["reference_program"],"feature_source_authenticity":"caller_attested_not_proven"});
        let status=inference["status"].as_str().ok_or("missing boundary result status")?;
        if matches!(status,"ambiguous_context"|"unsupported_feature_domain"|"boundary_challenged"|"contradicted"){
            return Ok(abstain(status,text,Some(&parsed),json!({"inference":inference,"provenance":provenance})))
        }
        if matches!(&parsed.query,Query::ContextCandidate){
            if !matches!(status,"derived_context_candidate"|"unactivated_context_candidate"){
                return Ok(abstain("context_inference_unsupported",text,Some(&parsed),inference))
            }
            if status=="derived_context_candidate"{provenance["boundary_program"]=json!(format!("{b}:program"));}
            return Ok(json!({"status":"context_candidate","answer":inference["context"],"question":text,"reading":parsed,
                "inference":inference,"binding_established_by_question":false,"provenance":provenance,
                "world_commitment":false,"grammar":"a8e_supplied_explicit_context_grammar_v1"}))
        }
        if status!="derived_context_candidate"{
            return Ok(abstain("boundary_not_activated",text,Some(&parsed),json!({"inference":inference,"provenance":provenance})))
        }
        let entity=entity.ok_or("missing entity")?;
        if valid_id(&entity.text).is_err()||!self.book.contains_key(&format!("world:{}:entity:{}",parsed.world.text,entity.text)){
            return Ok(abstain("unknown_observed_entity",text,Some(&parsed),json!(entity.text)))
        }
        let entity_prefix=format!("world:{}:entity:{}:attribute:",parsed.world.text,entity.text);
        let attributes:Vec<_>=self.book.iter().filter(|(k,_)|k.starts_with(&entity_prefix)).map(|(_,r)|r).collect();
        if attributes.is_empty()||attributes.iter().any(|r|r.kind!="IdeaFact"||r.value["value"].is_null()){
            return Ok(abstain("incomplete_observed_entity_attributes",text,Some(&parsed),json!(entity.text)))
        }
        let member=self.boundary_member(id,&parsed.world.text,&entity.text)?;
        let Some(outcome)=member["answer"].as_bool()else{
            let reason=member["status"].as_str().unwrap_or("unsupported_applicability");
            return Ok(abstain(reason,text,Some(&parsed),json!({"member":member,"provenance":provenance})))
        };
        if member["status"]!="answered_with_derived_context"{return Err("unexpected successful A8d member status".into())}
        let binding_key=format!("{b}:binding:{}",parsed.world.text);
        let binding=self.explain(&binding_key)?;
        provenance["boundary_program"]=member["boundary_program"].clone();
        provenance["reference_program"]=member["reference_program"].clone();
        provenance["derived_binding"]=json!(binding_key);
        // Return each physical case link and actual independent observation
        // key. These license scoped applicability; not all are witnesses of
        // occurrence for the questioned entity.
        let links=binding["record"]["links"].as_object().ok_or("missing binding provenance links")?;
        let mut cases=vec![];
        for (role,k) in links{
            if role.starts_with("APPLICABILITY_"){
                let key=k.as_str().ok_or("invalid applicability link")?;
                let row=self.explain(key)?;
                let observation=row["record"]["links"]["MEASUREMENT"].as_str().ok_or("missing case observation link")?;
                cases.push(json!({"case":key,"observation":observation}));
            }
        }
        provenance["applicability_evidence"]=json!(cases);
        let event=json!({"world":parsed.world.text,"agent":entity.text,"predicate":target["predicate"],
            "theme":target["theme"],"time":target["time"],"recipient":target["recipient"]});
        let ledger=receipt["record"]["value"]["ledger"].as_str().ok_or("missing world evidence ledger")?;
        // Distinguish the independently measured event from the learned
        // program's conditional prediction, including cases with no direct
        // measurement of this particular observed entity.
        let observation=self.evidence_assess(ledger,event)?;
        let observed_status=observation["assessment"]["status"].as_str().ok_or("missing independent observation status")?;
        if observed_status=="Conflict"||(observed_status=="Supported"&&!outcome)||(observed_status=="Refuted"&&outcome){
            return Ok(abstain("program_observation_disagreement",text,Some(&parsed),
                json!({"program_outcome":outcome,"independent_observation":observation,"provenance":provenance})))
        }
        let (kind,answer)=match &parsed.query{
            Query::Applicability{..}=>("rule_applicability",true),
            Query::Occurrence{..}=>("conditional_program_outcome",outcome),
            Query::ContextCandidate=>unreachable!(),
        };
        Ok(json!({"status":kind,"answer":answer,"program_outcome":outcome,"question":text,"reading":parsed,
            "context":member["context"],"conditional":true,"world_commitment":false,
            "meaning":"derived finite-domain program result, not an unconditional world assertion",
            "independent_observation":observation,"provenance":provenance,
            "grammar":"a8e_supplied_explicit_context_grammar_v1"}))
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use sha2::{Sha256,Digest};
    use std::{collections::BTreeMap,path::PathBuf};
    const POS:&str="In world crossed-light, with load 2 and marker blue, does rig-3 lift platform during three-ticks?";
    const NEG:&str="Given marker amber and load is 4 in world crossed-heavy, does rig-3 lift platform during three-ticks?";
    const APPLICABLE:&str="In world crossed-heavy under load = 4, does the selected rule apply to rig-3?";
    const CANDIDATE:&str="Under load 2 and marker blue in world crossed-light, which context applies?";
    const OBSERVATION_CONFLICT:&str="In world crossed-light, does rig-3-copy lift platform during three-ticks?";
    const BAD:[(&str,&str);12]=[
        ("If load is 2, does rig-3 lift platform during three-ticks?","unsupported_english_shape"),
        ("In world crossed-light, if load is 4, does rig-3 lift platform during three-ticks?","stated_condition_not_observed"),
        ("In world crossed-light, with load 3, does rig-3 lift platform during three-ticks?","unsupported_feature_value"),
        ("In world crossed-light, with color blue, which context applies?","unknown_context_feature"),
        ("In world crossed-light, with marker blue and marker amber, which context applies?","unsupported_english_shape"),
        ("In world crossed-light, does rig-3 lift platform?","unsupported_english_shape"),
        ("In world crossed-light, does rig-3 lift platform during tomorrow?","exact_target_mismatch"),
        ("In world crossed-light, does rig-3 lift office during three-ticks?","exact_target_mismatch"),
        ("In world unknown, which context applies?","no_measured_world_context"),
        ("In world crossed-light, does rig-999 lift platform during three-ticks?","unknown_observed_entity"),
        ("In world unsupported, which context applies?","unsupported_feature_domain"),
        ("In world crossed-light, does rig-3 not lift platform during three-ticks?","unsupported_english_shape"),
    ];
    struct Temp(PathBuf);
    impl Temp{fn new()->Self{let mut b=[0u8;12];getrandom::fill(&mut b).unwrap();let p=std::env::temp_dir().join(format!("idea-context-english-{:02x?}",b).replace(['[',']',',',' '],""));std::fs::create_dir(&p).unwrap();Self(p)}}
    impl Drop for Temp{fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
    fn target()->Value{json!({"predicate":"lift","theme":"platform","time":"three-ticks","recipient":null})}
    fn rig(d:i64)->String{format!("rig-{d}")}
    fn make_world(s:&mut Store,w:&str,load:i64,marker:&str)->usize{
        let mut objects:BTreeMap<_,_>=(0..8).map(|d|(rig(d),json!({"drive":d.to_string()}))).collect();
        if w=="crossed-light"{objects.insert("rig-3-copy".into(),json!({"drive":"3"}));}
        s.observe_json(w,json!({"objects":objects,"complete_objects":true})).unwrap();
        let packet=json!({"schema":"context-boundary-features-v1","features":{"load":load,"marker":marker}});
        let v=s.evidence_apply("l",json!({"op":"source","source":{"id":w,"world":w,"attestation":packet.to_string()}})).unwrap();
        v["revision"].as_u64().unwrap() as usize-1
    }
    fn observe(s:&mut Store,w:&str,load:i64,d:i64,entity:&str,purpose:&str,correction:Option<usize>,contradict:bool)->usize{
        let mut h=0i64;let mut v=0i64;let mut reached=false;let mut heights=vec![];
        for _ in 0..3{v+=d-load;let next=h+v;if next<=0{h=0;v=0}else if next>=6{h=6;v=0;reached=true}else{h=next}heights.push(h);}
        // An explicitly authored disagreement probes the consumer's honest
        // response to contradictory source evidence, not simulator accuracy.
        let truth=if contradict{!reached}else{reached};
        let payload=json!({"schema":"authored-lift-trace-v1","world":w,"entity":entity,"load":load,"drive":d,
            "heights":heights,"simulated_outcome":reached,"reported_outcome":truth,"purpose":purpose,"authored_disagreement":contradict}).to_string();
        let hash=format!("{:x}",Sha256::digest(payload.as_bytes()));
        let o=json!({"source":w,"artifact":format!("artifact-{hash}"),"artifact_digest":hash,"evidence_locator":"/heights",
            "event":{"world":w,"agent":entity,"predicate":"lift","theme":"platform","time":"three-ticks","recipient":null},
            "truth":if truth{"Positive"}else{"Negative"},"extent":if truth{"WitnessedOccurrence"}else{"FullNegativeCoverage"}});
        let a=json!({"payload":payload,"digest":hash});
        let v=s.evidence_apply("l",match correction{None=>json!({"op":"observe","observation":o,"artifact":a}),
            Some(old)=>json!({"op":"correct","old":old,"replacement":o,"artifact":a,"reason":"authored source receipt correction"})}).unwrap();
        v["revision"].as_u64().unwrap() as usize-if correction.is_some(){2}else{1}
    }
    fn seed(s:&mut Store,w:&str,c:&str,load:i64,marker:&str)->usize{
        let source=make_world(s,w,load,marker);s.context_register(c,json!({"load":load,"marker":marker})).unwrap();
        s.context_bind(w,c,"l",source,"authored seed fixture").unwrap();
        let inquiry=format!("seed-{c}");
        let mut step=s.context_start(&inquiry,"lift reaches platform",w,c,target()).unwrap();
        while step["status"]=="ask"{
            let e=step["experiment"]["entity"].as_str().unwrap().to_owned();
            let d=e.strip_prefix("rig-").unwrap().parse().unwrap();
            let i=observe(s,w,load,d,&e,"seed-acquisition",None,false);
            step=s.context_feedback(&inquiry,w,&e,"l",i,true).unwrap();
        }
        assert_eq!(step["status"],"learned");s.context_activate(&inquiry).unwrap();source
    }
    fn measure(s:&mut Store,id:&str,w:&str,load:i64,d:i64,purpose:&str,experiment:Option<&str>)->usize{
        let entity=rig(d);let i=observe(s,w,load,d,&entity,id,None,false);
        s.boundary_measure("b",json!({"id":id,"world":w,"entity":entity,"probe":entity,
            "observation":i,"purpose":purpose,"experiment":experiment})).unwrap();i
    }
    fn verify_spans(value:&Value,text:&str){
        // Independent recursive check of every serialized query token span.
        if let Some(o)=value.as_object(){
            if let (Some(a),Some(b),Some(t))=(o.get("start_byte").and_then(Value::as_u64),
                o.get("end_byte").and_then(Value::as_u64),o.get("text").and_then(Value::as_str)){
                assert!(a<b);
                assert_eq!(text.get(a as usize..b as usize),Some(t));
            }
            for v in o.values(){verify_spans(v,text)}
        }else if let Some(a)=value.as_array(){for v in a{verify_spans(v,text)}}
    }
    fn verify_receipts(s:&Store,answer:&Value,text:&str){
        verify_spans(&answer["reading"],text);
        let p=&answer["provenance"];
        let receipt=s.explain(p["world_receipt"].as_str().unwrap()).unwrap();
        assert_eq!(receipt["record"]["links"]["FEATURE_SOURCE"],p["feature_source"]);
        let source=s.explain(p["feature_source"].as_str().unwrap()).unwrap();
        assert_eq!(source["record"]["kind"],"IdeaEvidenceSource");
        for condition in p["explicit_conditions_matched"].as_array().unwrap(){
            verify_spans(condition,text);
            assert_eq!(receipt["record"]["value"]["features"][condition["feature"]["text"].as_str().unwrap()],condition["typed_value"]);
        }
        let binding=s.explain(p["derived_binding"].as_str().unwrap()).unwrap();
        assert_eq!(binding["record"]["links"]["BOUNDARY_PROGRAM"],p["boundary_program"]);
        assert_eq!(binding["record"]["links"]["SELECTED_PROGRAM"],p["reference_program"]);
        let mut linked=0;
        for (role,k) in binding["record"]["links"].as_object().unwrap(){
            if !role.starts_with("APPLICABILITY_"){continue}
            let case=s.explain(k.as_str().unwrap()).unwrap();
            let observation=case["record"]["links"]["MEASUREMENT"].as_str().unwrap();
            assert!(p["applicability_evidence"].as_array().unwrap().iter().any(|e|e["case"]==*k&&e["observation"]==observation));
            assert_eq!(s.explain(observation).unwrap()["record"]["kind"],"IdeaEvidenceObservation");
            linked+=1;
        }
        assert_eq!(linked,p["applicability_evidence"].as_array().unwrap().len());
    }
    #[test]
    fn actual_a8d_english_context_questions_receipts_abstentions_and_cold_replay(){
        let t=Temp::new();let path=t.0.join("idea.grafeo");let mut s=Store::open(&path).unwrap();s.evidence_init("l").unwrap();
        let old=seed(&mut s,"old-seed","light",2,"amber");
        let new=seed(&mut s,"new-seed","heavy",4,"blue");
        let cross=make_world(&mut s,"crossed-light",2,"blue");
        let other=make_world(&mut s,"crossed-heavy",4,"amber");
        let absent=make_world(&mut s,"unsupported",3,"amber");
        s.boundary_start("b",json!({"label":"lift reaches platform","target":target(),
            "domains":{"load":{"kind":"integer","values":[2,4]},"marker":{"kind":"category","values":["amber","blue"]}},
            "references":[{"context":"light","world":"old-seed"},{"context":"heavy","world":"new-seed"}],
            "probes":[{"id":"rig-3","entities":["rig-3","rig-3"]},{"id":"rig-5","entities":["rig-5","rig-5"]}]})).unwrap();
        for (w,i) in [("old-seed",old),("new-seed",new),("crossed-light",cross),("crossed-heavy",other),("unsupported",absent)]{
            s.boundary_world("b",w,"l",i).unwrap();
        }
        measure(&mut s,"seed-old-case","old-seed",2,3,"boundary",None);
        measure(&mut s,"seed-new-case","new-seed",4,3,"boundary",None);
        assert_eq!(s.boundary_ask_english("b",CANDIDATE).unwrap()["reason"],"ambiguous_context");
        s.boundary_experiment("b",json!({"id":"cross-probe","features":{"load":2,"marker":"blue"},"probe":"rig-3"})).unwrap();
        assert_eq!(s.boundary_next("b").unwrap()["choice"]["experiment"]["id"],"cross-probe");
        measure(&mut s,"cross-boundary-case","crossed-light",2,3,"boundary",Some("cross-probe"));
        let proposed=s.boundary_ask_english("b",CANDIDATE).unwrap();
        assert_eq!(proposed["status"],"context_candidate");
        assert_eq!(proposed["inference"]["status"],"unactivated_context_candidate");
        assert_eq!(s.boundary_ask_english("b",POS).unwrap()["reason"],"boundary_not_activated");
        s.boundary_activate("b").unwrap();
        assert_eq!(s.boundary_ask_english("b",POS).unwrap()["reason"],"missing_derived_binding");
        let corrected_index=measure(&mut s,"cross-check-3","crossed-light",2,3,"applicability",None);
        measure(&mut s,"cross-check-5","crossed-light",2,5,"applicability",None);
        measure(&mut s,"other-check-3","crossed-heavy",4,3,"applicability",None);
        measure(&mut s,"other-check-5","crossed-heavy",4,5,"applicability",None);
        for w in ["crossed-light","crossed-heavy"]{s.boundary_bind("b",w).unwrap();}
        let yes=s.boundary_ask_english("b",POS).unwrap();let no=s.boundary_ask_english("b",NEG).unwrap();
        let applies=s.boundary_ask_english("b",APPLICABLE).unwrap();
        assert_eq!(yes["status"],"conditional_program_outcome");assert_eq!(yes["answer"],true);
        assert_eq!(no["status"],"conditional_program_outcome");assert_eq!(no["answer"],false);
        assert_eq!(applies["status"],"rule_applicability");assert_eq!(applies["answer"],true);assert_eq!(applies["program_outcome"],false);
        for (text,result) in [(POS,&yes),(NEG,&no),(APPLICABLE,&applies)]{verify_receipts(&s,result,text);assert_eq!(result["world_commitment"],false);}
        for (text,reason) in BAD{
            let r=s.boundary_ask_english("b",text).unwrap();
            assert_eq!(r["reason"],reason,"{text}: {r}");
            assert!(r["answer"].is_null());
        }
        // Same probe attributes but distinct entity: model result conditional,
        // no direct occurrence observation should be manufactured.
        let inferred=s.boundary_ask_english("b",OBSERVATION_CONFLICT).unwrap();
        assert_eq!(inferred["answer"],true);
        assert_eq!(inferred["independent_observation"]["assessment"]["status"],"Unknown");
        // New contradictory source report for the separate copy challenges
        // that answer, without changing original applicability records.
        observe(&mut s,"crossed-light",2,3,"rig-3-copy","authored-conflicting-report",None,true);
        let disagree=s.boundary_ask_english("b",OBSERVATION_CONFLICT).unwrap();
        assert_eq!(disagree["reason"],"program_observation_disagreement");
        assert!(disagree["answer"].is_null());
        // The global evidence revision changes when the copy observation
        // arrives. Capture each current receipt before closing; do not
        // pretend that the earlier ledger digest is still current.
        let current_yes=s.boundary_ask_english("b",POS).unwrap();
        let current_no=s.boundary_ask_english("b",NEG).unwrap();
        let current_applies=s.boundary_ask_english("b",APPLICABLE).unwrap();
        s.close().unwrap();let mut s=Store::open(&path).unwrap();
        assert_eq!(s.boundary_ask_english("b",POS).unwrap(),current_yes);
        assert_eq!(s.boundary_ask_english("b",NEG).unwrap(),current_no);
        assert_eq!(s.boundary_ask_english("b",APPLICABLE).unwrap(),current_applies);
        observe(&mut s,"crossed-light",2,3,"rig-3","authored-correction",Some(corrected_index),false);
        assert_eq!(s.boundary_ask_english("b",POS).unwrap()["reason"],"binding_evidence_challenged");
        let unaffected=s.boundary_ask_english("b",NEG).unwrap();
        assert_eq!(unaffected["answer"],false);
        assert_eq!(unaffected["status"],"conditional_program_outcome");
        assert_eq!(unaffected["provenance"],current_no["provenance"]);
        s.close().unwrap();
    }
    #[test]
    fn exact_spans_and_no_hypothetical_guessing(){
        let text="In world été, given load 2, does rig-3 lift platform during three-ticks?";
        let parsed=parse(text).unwrap();
        verify_spans(&json!(parsed),text);
        assert!(parse("Under load 2, does rig-3 lift platform during three-ticks?").is_err());
        assert!(parse("In world x, does the selected rule apply to rig-3? Does it?").is_err());
    }
}
