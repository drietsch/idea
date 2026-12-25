//! Roleset metadata enriches acquired structural event candidates. The links
//! are explicit upstream lexical evidence, not a universal ARGn conversion
//! and not a selected sense or independently grounded role meaning.
use super::{Res,Store};
use serde_json::{Value,json};
use std::collections::{BTreeMap,BTreeSet};
const SOURCE:&str="source:propbank-frames-v3.1-metadata-a7f";
fn frame_matches_lemma(frame:&Value,lemma:&str)->bool{
    frame["predicate_lemma"].as_str().is_some_and(|x|x.eq_ignore_ascii_case(lemma))||
        frame["aliases"].as_array().is_some_and(|a|a.iter().any(|r|r["lemma"].as_str().is_some_and(|x|x.eq_ignore_ascii_case(lemma))&&r["pos"]=="v"))
}
fn enrich(result:&mut Value,records:&[Value],registered:bool)->Res<()>{
    if result["world_commitment"]!=false||result["selected_roleset"]!=Value::Null{return Err("role metadata cannot enrich asserted roles".into())}
    result["metadata_source"]=if registered{json!(SOURCE)}else{Value::Null};
    result["metadata_status"]=json!(if registered{"roleset_candidates_available"}else{"not_registered"});
    result["semantic_role_meanings_resolved"]=json!(false);
    let mut by_id=BTreeMap::new();
    for frame in records{
        let id=frame["roleset_id"].as_str().ok_or("roleset metadata ID")?;
        if by_id.insert(id,frame).is_some(){return Err("duplicate roleset metadata".into())}
    }
    for event in result["candidates"].as_array_mut().ok_or("semantic candidates")?{
        let rs=event["roleset"].as_str().ok_or("candidate roleset")?.to_owned();
        let lemma=event["predicate"]["lemma"].as_str().ok_or("candidate lemma")?.to_owned();
        let frame=by_id.get(rs.as_str()).copied();
        let aligned=frame.is_some_and(|f|frame_matches_lemma(f,&lemma));
        event["roleset_metadata"]=match frame{
            Some(f)=>json!({"source":SOURCE,"roleset_id":rs,"name":f["name"],"predicate_lemma":f["predicate_lemma"],"source_document":f["source_document"],
                "lexical_alignment":if aligned{"exact_predicate_or_verbal_alias"}else{"roleset_id_only_lexical_alignment_unresolved"},"sense_selected":false}),
            None=>json!({"source":if registered{json!(SOURCE)}else{Value::Null},"roleset_id":rs,"lexical_alignment":"metadata_unavailable","sense_selected":false})
        };
        let roles=frame.and_then(|f|f["roles"].as_array());
        for arg in event["arguments"].as_array_mut().ok_or("candidate arguments")?{
            let role=arg["role"].as_str().ok_or("argument role")?.to_owned();
            let defs:Vec<_>=if aligned{roles.into_iter().flatten().filter(|r|r["id"]==role).cloned().collect()}else{vec![]};
            // Each upstream role definition/link is retained with exact roleset
            // and source document. Incomplete links remain explicitly present.
            let links:Vec<_>=defs.iter().flat_map(|r|r["links"].as_array().into_iter().flatten().map(move |x|json!({
                "role_definition_ordinal":r["ordinal"],"role_definition_id":r["id"],"link":x
            }))).collect();
            let distinct:BTreeSet<_>=links.iter().filter(|x|x["link"]["mapping_complete"]==true)
                .filter_map(|x|x["link"]["role"].as_str()).collect();
            arg["role_description_candidates"]=json!(defs.iter().map(|r|json!({"id":r["id"],"ordinal":r["ordinal"],"description":r["description"],"function_tag":r["function_tag"],"mapping_status":r["mapping_status"]})).collect::<Vec<_>>());
            arg["thematic_link_candidates"]=json!(links);
            arg["thematic_labels"]=json!(distinct);
            arg["thematic_mapping_status"]=json!(if defs.is_empty(){"unavailable_or_unaligned"}else if distinct.len()>1{"competing_explicit_thematic_candidates"}else if distinct.len()==1{"one_explicit_thematic_label_candidate"}else{"description_without_complete_thematic_link"});
            arg["thematic_role_selected"]=Value::Null;
            arg["world_commitment"]=json!(false);
        }
    }
    Ok(())
}
impl Store{
    /// Role semantics enriched with official roleset metadata. This preserves
    /// the exact raw A7f candidate set and does not change its selection status.
    pub fn a7f_semantics(&self,sentence:&str)->Res<Value>{
        let mut r=self.a7f_decode(sentence)?;
        let ids:BTreeSet<_>=r["candidates"].as_array().ok_or("semantic candidate array")?.iter()
            .filter_map(|x|x["roleset"].as_str().map(str::to_owned)).collect();
        let registered=self.roleset_metadata_summary()?["status"]=="registered_roleset_metadata_prior";
        // Respect public metadata API budget without dropping structural
        // candidates. A decoding budget overrun is an explicit unavailability.
        if ids.len()>256{
            r["metadata_source"]=if registered{json!(SOURCE)}else{Value::Null};
            r["metadata_status"]=json!("roleset_metadata_lookup_budget");
            r["semantic_role_meanings_resolved"]=json!(false);
            return Ok(r)
        }
        let frames=self.roleset_metadata_records_for(&ids)?;
        enrich(&mut r,&frames,registered)?;
        Ok(r)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn no_blanket_argument_conversion_and_competing_links_preserved(){
        let mut r=json!({"world_commitment":false,"selected_roleset":null,"candidates":[{"roleset":"example.01","predicate":{"lemma":"example"},"arguments":[{"role":"ARG0"},{"role":"ARG1"}]}]});
        let frames=vec![json!({"roleset_id":"example.01","predicate_lemma":"example","roles":[
            {"id":"ARG0","ordinal":0,"description":"the affected thing","links":[{"mapping_complete":true,"role":"patient","resource":"VerbNet"}]},
            {"id":"ARG1","ordinal":1,"description":"a relation participant","links":[{"mapping_complete":true,"role":"theme","resource":"VerbNet"},{"mapping_complete":true,"role":"beneficiary","resource":"VerbNet"},{"mapping_complete":false,"role":"","resource":"VerbNet"}]}
        ]})];
        enrich(&mut r,&frames,true).unwrap();
        assert_eq!(r["candidates"][0]["arguments"][0]["thematic_labels"],json!(["patient"]));
        assert_eq!(r["candidates"][0]["arguments"][1]["thematic_labels"],json!(["beneficiary","theme"]));
        assert_eq!(r["candidates"][0]["arguments"][1]["thematic_link_candidates"].as_array().unwrap().len(),3);
        assert!(r["candidates"][0]["arguments"][0]["thematic_role_selected"].is_null());
        r["candidates"][0]["predicate"]["lemma"]=json!("unrelated");
        enrich(&mut r,&frames,true).unwrap();
        assert_eq!(r["candidates"][0]["arguments"][0]["thematic_labels"],json!([]));
    }
}
