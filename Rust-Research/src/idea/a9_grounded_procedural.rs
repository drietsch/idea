//! A9j bridge from caller-attested raw English evidence to a complete
//! finite-domain procedural learner. The learner receives a hashed observation
//! ID, operational sets and labels, never an English meaning or target formula.
//! Every persisted measurement must match exactly one separately checked
//! linguistic evidence record. Unlinked/stale/simulated histories cannot be
//! presented as a grounded English binding.
use super::*;

fn spec(id:&str)->Value{json!({
    "schema":"idea-a9j-procedural-spec-v1","operator_symbol":id,
    "closed_grammar_domain_attested":true,
    "operational_domain":"finite_complete_set_world_1_to_4_v1",
    "grammar_version":"a9j-complete-two-literal-set-grammar-v1"
})}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Start{
    sentence:String,candidate_id:String,
    closed_grammar_domain_attested:bool,persist_construction:bool,
}
fn chosen(p:&Value,id:&str)->Res<Value>{
    if p["status"]!="syntactic_candidates_require_attestation"||!digest_id(id,"goc-"){return Err("select an admitted exact syntactic candidate".into())}
    p["candidates"].as_array().ok_or("missing syntax candidates")?.iter().find(|c|c["candidate_id"]==id).cloned().ok_or("stale or foreign syntactic candidate".into())
}
fn measurement_id(e:&Evidence)->Res<String>{Ok(format!("ge-{}",sha(e)?))}
fn history_measurements(h:&Value)->Res<&Vec<Value>>{
    if h["schema"]!="idea-a9j-procedural-history-v1"||h["independent_acquisition_replay"]!=true||h["world_commitment"]!=false{return Err("operational history was not independently replayed".into())}
    h["measurements"].as_array().ok_or("missing exact operational measurement history".into())
}
fn match_world(v:&Value,w:&World)->Res<bool>{Ok(serde_json::from_value::<World>(v.clone())?.normalize()?==*w)}
fn same_measurement(v:&Value,e:&Evidence)->Res<bool>{
    Ok(v["measurement_id"]==measurement_id(e)?&&v["source_kind"]=="caller_attested"&&
        v["truth"]==json!(e.judgment)&&match_world(&v["world"],&e.world)?)
}
fn source(e:&Evidence)->Res<Value>{Ok(json!({"kind":"caller_attested","measurement_id":measurement_id(e)?,"complete_world_attested":true}))}
fn linked_history(id:&str,stored:&Value,h:&Value)->Res<Value>{
    if h["id"]!=id||h["operator_symbol"]!=id||stored["construction_id"]!=id{return Err("construction/operational inquiry mismatch".into())}
    let mut evidence=BTreeMap::<String,(Evidence,bool)>::new();
    let mut key_by_local=BTreeMap::<String,String>::new();
    for x in stored["evidence"].as_array().ok_or("missing grounded record list")?{
        let e:Evidence=serde_json::from_value(x["evidence"].clone())?;
        let active=x["active"].as_bool().ok_or("missing grounded revision state")?;
        let m=measurement_id(&e)?;
        if x["evidence_sha256"]!=sha(&e)?||e.construction_id!=id||evidence.insert(m.clone(),(e.clone(),active)).is_some()||
            key_by_local.insert(e.attestation.measurement_id.clone(),m).is_some(){
            return Err("duplicate or misbound grounded evidence".into())
        }
    }
    let measurements=history_measurements(h)?;
    let mut observed=BTreeMap::<String,&Value>::new();
    let mut missing=Vec::new();
    let mut inconsistent=Vec::new();
    let mut sources=BTreeSet::new();
    let mut active_development=0usize;
    let mut active_non_development=0usize;
    let mut resolved_non_development=0usize;
    for m in measurements{
        let k=m["measurement_id"].as_str().ok_or("invalid operational measurement ID")?.to_owned();
        if observed.insert(k.clone(),m).is_some(){return Err("duplicate operational measurement ID".into())}
        let Some((e,active))=evidence.get(&k)else{missing.push(k);continue};
        if !same_measurement(m,e)?||m["superseded"].as_bool()!=Some(!*active){
            inconsistent.push(k);continue
        }
        if *active{
            if e.attestation.source_kind=="authored_development_control"{active_development+=1}
            else{active_non_development+=1;if e.judgment.is_some(){resolved_non_development+=1;sources.insert(e.attestation.source_id.clone());}}
        }
    }
    // A correction must point to the exact earlier observation key belonging
    // to the exact earlier grounded evidence, not merely a matching truth label.
    for (m,(e,_)) in &evidence{
        let Some(v)=observed.get(m)else{continue};
        if let Some(old)=&e.supersedes_measurement_id{
            let expected=key_by_local.get(old).and_then(|k|observed.get(k)).and_then(|x|x["observation_key"].as_str());
            if expected.is_none()||v["supersedes"].as_str()!=expected{inconsistent.push(m.clone())}
        }else if !v["supersedes"].is_null(){inconsistent.push(m.clone())}
    }
    let unattached:Vec<_>=evidence.keys().filter(|k|!observed.contains_key(*k)).cloned().collect();
    let conflicts=stored["potential_conflicts"].as_array().ok_or("missing grounded conflict list")?.len();
    let exact=missing.is_empty()&&inconsistent.is_empty()&&unattached.is_empty()&&conflicts==0;
    let active_policy=!h["active_policy"].is_null();
    let status=if !exact{"withheld_unlinked_or_conflicting_evidence"}
        else if !active_policy{"inquiry_no_active_operational_program"}
        else if active_development>0&&active_non_development==0{"conditional_development_binding_only"}
        else if active_development==0&&resolved_non_development>=2&&sources.len()>=2{"conditional_caller_attested_scoped_binding"}
        else{"withheld_insufficient_or_mixed_source_attestations"};
    Ok(json!({
        "schema":"idea-grounded-procedural-status-v1","construction_id":id,"status":status,
        "operational_history_exactly_grounded":exact,"active_operational_program":active_policy,
        "active_authored_development_judgments":active_development,"active_declared_non_development_judgments":active_non_development,
        "resolved_declared_non_development_judgments":resolved_non_development,"distinct_declared_resolved_non_development_sources":sources.len(),"source_identity_independently_verified":false,
        "unlinked_operational_measurements":missing,"unattached_grounded_evidence":unattached,"mismatched_measurements":inconsistent,
        "potential_judgment_conflicts":conflicts,
        "operational_history_sha256":h["history_sha256"],"operational_active_evidence_sha256":h["active_evidence_sha256"],
        "active_policy":h["active_policy"],"construction":stored["construction"],
        "grounded_judgments":stored["evidence"],"human_semantics_acquired":false,
        "raw_english_human_truth_proven":false,"world_commitment":false
    }))
}
impl Store{
    pub fn grounded_procedural_start(&mut self,request:Value)->Res<Value>{
        let r:Start=serde_json::from_value(request)?;
        if !r.closed_grammar_domain_attested||!r.persist_construction{return Err("explicit closed grammar and construction persistence consent required".into())}
        let p=self.grounded_operator_propose_for_candidate(&r.sentence,&r.candidate_id)?;
        let c=chosen(&p,&r.candidate_id)?;
        let id=c["construction_id"].as_str().ok_or("missing construction ID")?.to_owned();
        // Keep exact graph construction root; a partial crash can leave an
        // unbound root, but no truth is published and retry is idempotent.
        self.append(Book::from([(root_key(&id),root_record(&c["construction"])?)]))?;
        self.procedural_start(&id,spec(&id))?;
        self.grounded_procedural_status(&id)
    }
    pub fn grounded_procedural_status(&self,id:&str)->Res<Value>{
        let stored=self.grounded_operator_status(id)?;
        let h=self.procedural_measurement_history(id)?;
        let mut status=linked_history(id,&stored,&h)?;
        // Structured-world measurements must be linked to the exact original
        // scene receipt before operational use. The normal copular A9j path
        // and its existing hashes are unchanged. Historical links must also
        // survive exact replay, including explicit source-row corrections.
        if stored["construction"]["projection"]=="a9_structured_nlvr_syntax_only"{
            let mut missing=Vec::new();
            for x in stored["evidence"].as_array().ok_or("missing structured grounding history")?{
                let e:Evidence=serde_json::from_value(x["evidence"].clone())?;
                let key=event_key(id,&e.attestation.measurement_id);
                if !self.structured_scene_evidence_link_present(&key,&sha(&e)?)?{missing.push(key);}
            }
            status["structured_scene_provenance_required"]=json!(true);
            status["missing_structured_scene_links"]=json!(missing);
            if !missing.is_empty(){status["operational_history_exactly_grounded"]=json!(false);status["status"]=json!("withheld_unlinked_structured_scene_provenance");}
        }
        Ok(status)
    }
    pub fn grounded_procedural_next(&self,id:&str)->Res<Value>{
        let stored=self.grounded_operator_status(id)?;
        let current=self.grounded_procedural_status(id)?;
        let next=self.procedural_next(id)?;
        Ok(json!({
            "schema":"idea-grounded-procedural-next-v1","construction_id":id,
            "construction":stored["construction"],"binding_status":current["status"],
            "operational_next":next,
            "instruction":"Use a raw sentence with the exact selected construction. Attest the complete restrictor and positive predicate memberships and your linguistic judgment. A caller-attested source is not independently verified.",
            "world_commitment":false,"human_semantics_acquired":false
        }))
    }
    pub fn grounded_procedural_observe(&mut self,id:&str,experiment_id:&str,request:Value)->Res<Value>{
        self.grounded_operator_status(id)?;
        let r=parse_request(request.clone())?;
        if !r.persist_attested_evidence||r.supersedes_measurement_id.is_some(){return Err("active observation requires explicit persistence and no correction target".into())}
        let p=self.grounded_operator_propose_for_candidate(&r.sentence,&r.candidate_id)?;
        let (e,c)=preparation(&r,&p)?;
        if e.construction_id!=id{return Err("raw sentence belongs to a different construction".into())}
        if c["projection"]=="a9_structured_nlvr_syntax_only" && !self.structured_scene_evidence_link_present(&event_key(id,&e.attestation.measurement_id),&sha(&e)?)?{
            return Err("record and verify exact structured scene provenance before operational feedback".into())
        }
        let h=self.procedural_measurement_history(id)?;
        let mid=measurement_id(&e)?;
        for m in history_measurements(&h)?{
            if m["measurement_id"]==mid{
                if !same_measurement(m,&e)?{return Err("existing operational measurement differs".into())}
                // Idempotently complete a matching explicit source attachment
                // if a caller previously used the standalone operational API.
                self.grounded_record_checked(e.clone(),c.clone())?;
                return self.grounded_procedural_status(id)
            }
        }
        let next=self.procedural_next(id)?;
        let exp=&next["selection"]["experiment"];
        if exp["id"]!=experiment_id||!match_world(&exp["world"],&e.world)?{return Err("feedback does not match the current exact distinguishing world".into())}
        // Store grounded evidence first. If the second append is interrupted,
        // status withholds the binding until an exact idempotent retry.
        self.grounded_record_checked(e.clone(),c)?;
        self.procedural_observe(id,json!({"experiment_id":experiment_id,"truth":e.judgment,"source":source(&e)?}))?;
        self.grounded_procedural_status(id)
    }
    pub fn grounded_procedural_challenge(&mut self,id:&str,request:Value)->Res<Value>{
        let stored=self.grounded_operator_status(id)?;
        let r=parse_request(request.clone())?;
        if !r.persist_attested_evidence{return Err("challenge requires explicit evidence persistence".into())}
        let p=self.grounded_operator_propose_for_candidate(&r.sentence,&r.candidate_id)?;
        let (e,c)=preparation(&r,&p)?;
        if e.construction_id!=id{return Err("raw sentence belongs to a different construction".into())}
        if c["projection"]=="a9_structured_nlvr_syntax_only" && !self.structured_scene_evidence_link_present(&event_key(id,&e.attestation.measurement_id),&sha(&e)?)?{
            return Err("record and verify exact structured scene provenance before operational feedback".into())
        }
        let h=self.procedural_measurement_history(id)?;
        let ms=history_measurements(&h)?;
        let mid=measurement_id(&e)?;
        if let Some(m)=ms.iter().find(|m|m["measurement_id"]==mid){
            if !same_measurement(m,&e)?{return Err("existing operational challenge differs".into())}
            self.grounded_record_checked(e.clone(),c.clone())?;
            return self.grounded_procedural_status(id)
        }
        let mut feedback=json!({"world":e.world,"truth":e.judgment,"source":source(&e)?});
        if let Some(old)=&e.supersedes_measurement_id{
            let o=stored["evidence"].as_array().ok_or("missing grounding history")?.iter().find(|x|x["evidence"]["attestation"]["measurement_id"]==*old).ok_or("unknown grounded correction target")?;
            let old_e:Evidence=serde_json::from_value(o["evidence"].clone())?;
            if !correction_consistent(&e,&old_e){return Err("correction must retain source, exact raw construction and finite world".into())}
            let m=measurement_id(&old_e)?;
            let target=ms.iter().find(|x|x["measurement_id"]==m&&x["superseded"]==false).ok_or("missing or stale operational correction target")?;
            feedback["supersedes"]=target["observation_key"].clone();
        }
        self.grounded_record_checked(e.clone(),c)?;
        self.procedural_challenge(id,feedback)?;
        self.grounded_procedural_status(id)
    }
    pub fn grounded_procedural_activate(&mut self,id:&str)->Res<Value>{
        let s=self.grounded_procedural_status(id)?;
        if s["operational_history_exactly_grounded"]!=true{return Err("unlinked or conflicting evidence blocks activation".into())}
        self.procedural_activate(id)?;
        self.grounded_procedural_status(id)
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Apply{
    sentence:String,candidate_id:String,world:World,
    interpretation_attested:bool,restrictor_scope_membership_attested:bool,complete_world_attested:bool,
    mode:String,
}
impl Store{
    pub fn grounded_procedural_apply(&self,request:Value)->Res<Value>{
        let r:Apply=serde_json::from_value(request)?;
        if !r.interpretation_attested||!r.restrictor_scope_membership_attested||!r.complete_world_attested||
            !matches!(r.mode.as_str(),"caller_attested_scoped"|"controlled_development"){
            return Err("explicit scoped application assumptions required".into())
        }
        let p=self.grounded_operator_propose_for_candidate(&r.sentence,&r.candidate_id)?;
        let c=chosen(&p,&r.candidate_id)?;
        let id=c["construction_id"].as_str().ok_or("missing construction ID")?;
        let s=self.grounded_procedural_status(id)?;
        let expected=if r.mode=="caller_attested_scoped"{"conditional_caller_attested_scoped_binding"}else{"conditional_development_binding_only"};
        let world=r.world.normalize()?;
        let mut out=json!({
            "schema":"idea-grounded-procedural-application-v1","construction_id":id,"candidate_id":r.candidate_id,
            "source_sha256":hash(&r.sentence),"projection_sha256":sha(&c["projection"])?,
            "mode":r.mode,"status":"abstain_unverified_binding","binding_status":s["status"],
            "operational_history_sha256":s["operational_history_sha256"],"world":world,
            "answer":null,"operational_receipt":null,"source_identity_independently_verified":false,
            "human_semantics_acquired":false,"asserted_world_fact":false,"world_commitment":false
        });
        if s["status"]!=expected{return Ok(out)}
        let receipt=self.procedural_apply(id,json!(world))?;
        out["answer"]=receipt["answer"].clone();
        out["status"]=json!(if out["answer"].is_null(){"abstain_operational_prediction"}else if r.mode=="caller_attested_scoped"{"conditional_caller_attested_prediction"}else{"conditional_development_prediction"});
        out["operational_receipt"]=receipt;
        Ok(out)
    }
    pub fn grounded_procedural_verify(&self,request:Value,receipt:Value)->Res<Value>{
        let replay=self.grounded_procedural_apply(request)?;
        if replay!=receipt{return Err("grounded conditional application receipt replay mismatch".into())}
        let mut verified=Value::Null;
        if !receipt["operational_receipt"].is_null(){
            verified=self.procedural_verify(receipt["construction_id"].as_str().ok_or("missing construction ID")?,receipt["world"].clone(),receipt["operational_receipt"].clone())?;
        }
        Ok(json!({"status":"verified_exact_grounding_and_operational_receipt","operational_verification":verified,
            "human_semantics_acquired":false,"asserted_world_fact":false,"world_commitment":false}))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn cid()->String{format!("gop-{}","1".repeat(64))}
    fn e(m:&str,s:&str,kind:&str,truth:Option<bool>)->Evidence{
        Evidence{schema:SCHEMA.into(),construction_id:cid(),candidate_id:format!("goc-{}","2".repeat(64)),
            source_sha256:"3".repeat(64),projection_sha256:"4".repeat(64),
            world:World{universe:vec!["a".into(),"b".into()],restrictor:vec!["a".into()],scope:vec!["b".into()],complete_membership:true},
            judgment:truth,attestation:Attestation{source_id:s.into(),measurement_id:m.into(),source_kind:kind.into(),
                interpretation_attested:true,exact_raw_construction_attested:true,restrictor_scope_membership_attested:true,complete_world_attested:true},
            supersedes_measurement_id:None,raw_text_persisted:false,judgment_truth_verified:false,human_semantics_acquired:false,world_commitment:false}
    }
    fn stored(es:&[(Evidence,bool)],conflict:bool)->Value{
        json!({"construction_id":cid(),"construction":{},"potential_conflicts":if conflict{json!([{}])}else{json!([])},
            "evidence":es.iter().map(|(e,active)|json!({"evidence":e,"evidence_sha256":sha(e).unwrap(),"active":active})).collect::<Vec<_>>()})
    }
    fn history(es:&[(Evidence,bool)],active:bool)->Value{
        json!({"schema":"idea-a9j-procedural-history-v1","id":cid(),"operator_symbol":cid(),
            "independent_acquisition_replay":true,"world_commitment":false,"history_sha256":"test-history",
            "active_policy":if active{json!({"fixture":true})}else{Value::Null},
            "measurements":es.iter().map(|(e,a)|json!({"measurement_id":measurement_id(e).unwrap(),"world":e.world,"truth":e.judgment,
                "source_kind":"caller_attested","observation_key":format!("observation-{}",e.attestation.measurement_id),
                "superseded":!a,"supersedes":e.supersedes_measurement_id.as_ref().map(|x|format!("observation-{x}"))})).collect::<Vec<_>>()})
    }
    #[test]fn only_caller_attested_exact_linkage_and_resolved_sources(){
        // Pure mock policy logic. These are not human measurements.
        let kind="caller_attested_human_language_judgment";
        let a=e("m-a","source-a",kind,Some(true));
        let b=e("m-b","source-b",kind,Some(false));
        let es=vec![(a.clone(),true),(b.clone(),true)];
        let r=linked_history(&cid(),&stored(&es,false),&history(&es,true)).unwrap();
        assert_eq!(r["status"],"conditional_caller_attested_scoped_binding");
        assert_eq!(r["human_semantics_acquired"],false);
        let mut b=b;b.judgment=None;let es=vec![(a,true),(b,true)];
        assert_eq!(linked_history(&cid(),&stored(&es,false),&history(&es,true)).unwrap()["status"],"withheld_insufficient_or_mixed_source_attestations");
    }
    #[test]fn unresolved_unlinked_or_simulated_history_blocks_binding(){
        let a=e("m-a","authored-a","authored_development_control",Some(true));
        let es=vec![(a.clone(),true)];
        let s=stored(&es,false);
        assert_eq!(linked_history(&cid(),&s,&history(&es,true)).unwrap()["status"],"conditional_development_binding_only");
        assert_eq!(linked_history(&cid(),&s,&history(&es,false)).unwrap()["status"],"inquiry_no_active_operational_program");
        assert_eq!(linked_history(&cid(),&s,&history(&[],true)).unwrap()["status"],"withheld_unlinked_or_conflicting_evidence");
        let mut h=history(&es,true);h["measurements"][0]["source_kind"]=json!("controlled_simulator");
        assert_eq!(linked_history(&cid(),&s,&h).unwrap()["status"],"withheld_unlinked_or_conflicting_evidence");
        let mut h=history(&es,true);h["measurements"][0]["truth"]=json!(false);
        assert_eq!(linked_history(&cid(),&s,&h).unwrap()["status"],"withheld_unlinked_or_conflicting_evidence");
        assert_eq!(linked_history(&cid(),&stored(&es,true),&history(&es,true)).unwrap()["status"],"withheld_unlinked_or_conflicting_evidence");
    }
    #[test]fn explicit_corrections_bind_old_observation_key(){
        let a=e("m-old","authored-a","authored_development_control",Some(false));
        let mut b=e("m-new","authored-a","authored_development_control",Some(true));b.supersedes_measurement_id=Some("m-old".into());
        let es=vec![(a,false),(b,true)];
        let s=stored(&es,false);let mut h=history(&es,true);
        assert_eq!(linked_history(&cid(),&s,&h).unwrap()["status"],"conditional_development_binding_only");
        h["measurements"][1]["supersedes"]=json!("forged-observation");
        assert_eq!(linked_history(&cid(),&s,&h).unwrap()["status"],"withheld_unlinked_or_conflicting_evidence");
    }
}
