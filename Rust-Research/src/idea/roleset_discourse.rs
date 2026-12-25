//! Durable A7f candidate graphs. A role mention in a sentence is not an
//! identified entity, and a PropBank roleset label is not a universal role.
//! Every compatible raw-decoder mapping stays a separate candidate node.
use super::{Book,Res,Store,rec,sha,valid_id};
use serde::Deserialize;
use serde_json::{Value,json};
use std::collections::{BTreeMap,BTreeSet};

const SCHEMA:&str="idea-a7f-role-document-v1";
const SOURCES:[(&str,&str);3]=[
    ("ROLE_FRAME_SOURCE","source:propbank-ewt-role-a7d"),
    ("GRAMMAR_SOURCE","source:ewt-syntax-a7"),
    ("LEXICAL_SOURCE","source:ewt-lexicon-a7b"),
];
fn n(v:&Value,k:&str)->Res<usize>{Ok(v[k].as_u64().ok_or("missing byte offset")?.try_into()?)}
fn s<'a>(v:&'a Value,k:&str)->Res<&'a str>{v[k].as_str().ok_or_else(||format!("missing text {k}").into())}
fn absolute_span(id:&str,sentence:&str,offset:usize,v:&Value)->Res<Value>{
    let lo=n(v,"start_byte")?;let hi=n(v,"end_byte")?;
    if lo>=hi||sentence.get(lo..hi)!=v["surface"].as_str(){return Err("span is not an exact source UTF-8 byte slice".into())}
    Ok(json!({"source":id,"start_byte":offset.checked_add(lo).ok_or("offset overflow")?,
        "end_byte":offset.checked_add(hi).ok_or("offset overflow")?,"surface":v["surface"]}))
}
fn build(id:&str,sentences:&[String],decoders:&[Value])->Res<(Book,Value)>{
    if sentences.len()!=decoders.len()||sentences.is_empty()||sentences.len()>64||sentences.iter().any(|x|x.is_empty()||x.len()>8192){
        return Err("invalid roleset document input".into())
    }
    let key=format!("role-document:{id}");let text=sentences.join("\n");
    let mut b=Book::new();let mut metadata_used=false;let mut offset=0usize;let mut observations=vec![];let mut events=vec![];let mut mentions=BTreeMap::new();
    for (i,(sentence,r)) in sentences.iter().zip(decoders).enumerate(){
        if r["input"]!=sentence.as_str()||r["world_commitment"]!=false||r["selected_roleset"].is_null()==false||r["selected_role_mapping"].is_null()==false{
            return Err("invalid or asserted role decoder result".into())
        }
        if r["metadata_source"]=="source:propbank-frames-v3.1-metadata-a7f"{metadata_used=true;}
        let status=s(r,"status")?;
        if !matches!(status,"candidate"|"ambiguous_role_candidates"|"under_supported_role_candidate"|"abstain"){return Err("unsupported decoder status".into())}
        let cs=r["candidates"].as_array().ok_or("role candidates array")?;
        if cs.len()>512||r["candidate_count"].as_u64()!=Some(cs.len() as u64)||
            (status=="abstain")!=cs.is_empty()||
            (status=="candidate"&&(cs.len()!=1||cs[0]["evidence"]["support_documents"].as_u64().is_none_or(|x|x<2)))||
            (status=="ambiguous_role_candidates"&&cs.len()<2)||
            (status=="under_supported_role_candidate"&&(cs.len()!=1||cs[0]["evidence"]["support_documents"].as_u64()!=Some(1))){
            return Err("role decoder candidate status inconsistent".into())
        }
        let sk=format!("{key}:sentence:{i}");
        let span=json!({"source":id,"start_byte":offset,"end_byte":offset+sentence.len(),"surface":sentence});
        observations.push(json!({"sentence_index":i,"status":status,"candidate_count":cs.len(),"sentence":span,"reason":r["reason"]}));
        b.insert(sk.clone(),rec("IdeaRoleDocumentSentence",json!({"sentence_index":i,"source_span":span,"decoder":r}),&[("PASSAGE",&key)]));
        for (j,c) in cs.iter().enumerate(){
            if c["world_commitment"]!=false||c["semantic_role_meanings_resolved"]!=false{return Err("role graph cannot assert world/role meaning".into())}
            let roleset=s(c,"roleset")?;if roleset.is_empty()||roleset.len()>128{return Err("invalid roleset".into())}
            let voice=s(c,"voice")?;if !matches!(voice,"passive_syntax"|"nonpassive_syntax"){return Err("invalid voice".into())}
            let lemma=s(&c["predicate"],"lemma")?;let pred=absolute_span(id,sentence,offset,&c["predicate"]["span"])?;
            let ck=format!("{sk}:candidate:{j}");
            let mut roles=vec![];let mut links=vec![("PASSAGE".to_owned(),key.clone()),("SENTENCE".into(),sk.clone()),("ROLE_FRAME_SOURCE".into(),"source:propbank-ewt-role-a7d".into())];
            if r["metadata_source"]=="source:propbank-frames-v3.1-metadata-a7f"{links.push(("ROLE_METADATA_SOURCE".into(),"source:propbank-frames-v3.1-metadata-a7f".into()));}
            let args=c["arguments"].as_array().ok_or("role arguments")?;
            if args.is_empty()||args.len()>5{return Err("unexpected role argument count".into())}
            let mut seen=BTreeSet::new();
            for (a,arg) in args.iter().enumerate(){
                let role=s(arg,"role")?;let qualified=s(arg,"qualified_role")?;
                if !matches!(role,"ARG0"|"ARG1"|"ARG2"|"ARG3"|"ARG4"|"ARG5"|"ARGA")||
                    !seen.insert(role)||qualified!=format!("{roleset}:{role}")||arg["roleset"]!=roleset{return Err("roleset role ID mismatch".into())}
                let m=&arg["mention"];
                if m["identity_resolved"]!=false||m["same_spelling_implies_identity"]!=false||m["global_named_entity_fact"]!=false{return Err("unearned entity identity in role candidate".into())}
                let phrase=absolute_span(id,sentence,offset,m)?;
                let head=absolute_span(id,sentence,offset,&m["head"])?;
                if n(&head,"start_byte")?<n(&phrase,"start_byte")?||n(&head,"end_byte")?>n(&phrase,"end_byte")?{return Err("head outside argument phrase".into())}
                let mk=format!("{sk}:mention:{}:{}:{}:{}",n(&phrase,"start_byte")?,n(&phrase,"end_byte")?,n(&head,"start_byte")?,n(&head,"end_byte")?);
                let node=json!({"id":mk,"sentence_index":i,"phrase":phrase,"head":head,
                    "identity_resolved":false,"same_spelling_implies_identity":false,"world_commitment":false});
                if let Some(old)=mentions.insert(mk.clone(),node.clone()){if old!=node{return Err("same span key has different source geometry".into())}}
                links.push((format!("ARGUMENT_{a}"),mk.clone()));
                roles.push(json!({"qualified_role":qualified,"role":role,"mention":mk,"nominal_upos":m["nominal_upos"],"syntactic_relation":arg["syntactic_relation"],"side":arg["side"],"case_lemmas":arg["case_lemmas"],"phrase":phrase,"head":head,"role_description_candidates":arg["role_description_candidates"],"thematic_link_candidates":arg["thematic_link_candidates"],"thematic_labels":arg["thematic_labels"],"thematic_role_selected":null}));
            }
            let event=json!({"id":ck,"sentence_index":i,"decoder_status":status,"roleset":roleset,"predicate":lemma,"predicate_span":pred,"voice":voice,"arguments":roles,
                "candidate_digest":sha(c)?,"evidence_source":"source:propbank-ewt-role-a7d","support_documents":c["evidence"]["support_documents"],
                "roleset_metadata":c["roleset_metadata"],"semantic_role_meanings_resolved":false,"identity_resolved":false,"world_commitment":false});
            let refs=links.iter().map(|(r,t)|(r.as_str(),t.as_str())).collect::<Vec<_>>();
            b.insert(ck,rec("IdeaRoleEventCandidate",event.clone(),&refs));events.push(event);
        }
        offset+=sentence.len()+1;
    }
    for (k,v) in &mentions{
        let i=n(v,"sentence_index")?;let sk=format!("{key}:sentence:{i}");
        b.insert(k.clone(),rec("IdeaRoleMentionCandidate",v.clone(),&[("PASSAGE",&key),("SENTENCE",&sk)]));
    }
    let snapshot=json!({"schema":SCHEMA,"document":id,"source":{"kind":"passage","text":text,"sentence_join":"newline"},"sentences":observations,
        "mentions":mentions.into_values().collect::<Vec<_>>(),"events":events,"semantic_role_meanings_resolved":false,"world_commitment":false});
    if serde_json::to_vec(&snapshot)?.len()>8*1024*1024{return Err("role document snapshot budget exceeded".into())}
    let mut links=SOURCES.to_vec();if metadata_used{links.push(("ROLE_METADATA_SOURCE","source:propbank-frames-v3.1-metadata-a7f"));}
    b.insert(key,rec("IdeaRoleDocument",json!({"schema":SCHEMA,"sentences":sentences,"source":snapshot["source"],"snapshot_digest":sha(&snapshot)?,"world_commitment":false}),&links));
    Ok((b,snapshot))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Probe{roleset:String,role:String,#[serde(default)]lemma:Option<String>}
impl Store{
    pub fn role_document_observe(&mut self,id:&str,sentences:Vec<String>)->Res<Value>{
        valid_id(id)?;
        if SOURCES.iter().any(|(_,t)|!self.book.contains_key(*t)){return Err("role document requires all three registered source priors".into())}
        if sentences.is_empty()||sentences.len()>64||sentences.iter().any(|x|x.is_empty()||x.len()>8192){return Err("invalid document sentence input".into())}
        let charts=sentences.iter().map(|s|self.a7f_semantics(s)).collect::<Res<Vec<_>>>()?;
        let (records,snapshot)=build(id,&sentences,&charts)?;
        if sha(&records)?.len()!=64{return Err("invalid role graph digest".into())}
        if records.values().map(|r|serde_json::to_vec(r).map(|v|v.len())).collect::<Result<Vec<_>,_>>()?.iter().sum::<usize>()>32*1024*1024{return Err("role document evidence budget exceeded".into())}
        let n=self.append(records)?;
        Ok(json!({"records_appended":n,"snapshot":snapshot,"world_commitment":false}))
    }
    pub fn role_document_view(&self,id:&str)->Res<Value>{
        valid_id(id)?;let key=format!("role-document:{id}");
        let root=self.book.get(&key).ok_or("unknown role document")?;
        if root.kind!="IdeaRoleDocument"||root.value["schema"]!=SCHEMA{return Err("role document schema mismatch".into())}
        if self.role_prior_summary()?["status"]!="registered_role_prior"||self.ewt_lexicon_summary()?["status"]!="registered_lexical_prior"||
            self.syntax_summary()?["status"]!="registered_syntax_prior"{return Err("role document source prior unavailable".into())}
        if root.links.contains_key("ROLE_METADATA_SOURCE")&&self.roleset_metadata_summary()?["status"]!="registered_roleset_metadata_prior"{
            return Err("role document metadata prior unavailable".into())
        }

        let sentences:Vec<String>=serde_json::from_value(root.value["sentences"].clone())?;
        let mut decoders=vec![];
        for i in 0..sentences.len(){
            let r=self.book.get(&format!("{key}:sentence:{i}")).ok_or("missing role document sentence")?;
            if r.kind!="IdeaRoleDocumentSentence"||n(&r.value,"sentence_index")?!=i{return Err("role sentence correspondence mismatch".into())}
            decoders.push(r.value["decoder"].clone());
        }
        let (expected,snapshot)=build(id,&sentences,&decoders)?;
        let prefix=format!("{key}:");let actual:Book=self.book.iter().filter(|(k,_)|**k==key||k.starts_with(&prefix)).map(|(k,v)|(k.clone(),v.clone())).collect();
        if expected!=actual{return Err("cold role document graph mismatch".into())}
        Ok(snapshot)
    }
    pub fn role_document_probe(&self,id:&str,request:Value)->Res<Value>{
        let q:Probe=serde_json::from_value(request)?;
        if q.roleset.is_empty()||q.roleset.len()>128||!matches!(q.role.as_str(),"ARG0"|"ARG1"|"ARG2"|"ARG3"|"ARG4"|"ARG5"|"ARGA"){return Err("invalid roleset-specific query".into())}
        let snap=self.role_document_view(id)?;let mut matches=vec![];
        for e in snap["events"].as_array().ok_or("role events")?{
            if e["roleset"].as_str()!=Some(q.roleset.as_str())||q.lemma.as_ref().is_some_and(|l|e["predicate"].as_str()!=Some(l.as_str())){continue}
            for a in e["arguments"].as_array().ok_or("role arguments")?{
                if a["role"].as_str()==Some(q.role.as_str()){
                    matches.push(json!({"event":e["id"],"sentence_index":e["sentence_index"],"roleset":e["roleset"],"predicate":e["predicate"],"predicate_span":e["predicate_span"],"argument":a,"candidate_status":e["decoder_status"],"candidate_digest":e["candidate_digest"],"support_documents":e["support_documents"],"identity_resolved":false,"world_commitment":false}))
                }
            }
        }
        Ok(json!({"status":if matches.is_empty(){"missing_candidate"}else{"passage_role_candidates"},"matches":matches,"query_kind":"roleset_specific_candidate_probe","selected":null,"world_commitment":false,"note":"A mention with an observed role candidate is not an identified person or grounded truth. Competing readings remain visible."}))
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn exact_source_and_local_mentions_preserve_ambiguity(){
        // Authored schema fixture checks actual adapter, not parser accuracy.
        let text="Néva helped Néva.";
        let mention=|a:usize,b:usize|json!({"start_byte":a,"end_byte":b,"surface":"Néva","head":{"start_byte":a,"end_byte":b,"surface":"Néva"},"nominal_upos":"PROPN","identity_resolved":false,"same_spelling_implies_identity":false,"global_named_entity_fact":false});
        let make=|roleset:&str|json!({"roleset":roleset,"voice":"nonpassive_syntax","predicate":{"lemma":"help","span":{"start_byte":6,"end_byte":12,"surface":"helped"}},
            "arguments":[{"roleset":roleset,"role":"ARG0","qualified_role":format!("{roleset}:ARG0"),"syntactic_relation":"nsubj","side":"before","case_lemmas":[],"mention":mention(0,5)},
                {"roleset":roleset,"role":"ARG1","qualified_role":format!("{roleset}:ARG1"),"syntactic_relation":"obj","side":"after","case_lemmas":[],"mention":mention(13,18)}],
            "evidence":{"support_documents":2},"world_commitment":false,"semantic_role_meanings_resolved":false});
        let r=json!({"input":text,"status":"ambiguous_role_candidates","candidate_count":2,"candidates":[make("help.01"),make("help.02")],"selected_roleset":null,"selected_role_mapping":null,"world_commitment":false});
        let (_,v)=build("dev",&[text.into(),text.into()],&[r.clone(),r.clone()]).unwrap();
        assert_eq!(v["events"].as_array().unwrap().len(),4);
        assert_eq!(v["mentions"].as_array().unwrap().len(),4);
        assert!(v["mentions"].as_array().unwrap().iter().all(|m|m["identity_resolved"]==false));
        let mut bad=r;bad["candidates"][0]["arguments"][0]["mention"]["identity_resolved"]=json!(true);
        assert!(build("dev",&[text.into()],&[bad]).is_err());
    }
}
