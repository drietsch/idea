//! Release preparation: audit logical committed records before public export.
//! This is an offline operator tool, never exposed in the browser or protocol.
use super::{Book,Res,Store,sha};
use serde_json::{Value,json};
use std::{collections::BTreeMap,path::Path};
impl Store{
    pub fn snapshot_audit(&self)->Res<Value>{
        let mut groups=BTreeMap::<String,Value>::new();
        let mut kinds=BTreeMap::<String,usize>::new();
        for (k,r) in &self.book{
            *kinds.entry(r.kind.clone()).or_default()+=1;
            let fields:Vec<_>=r.value.as_object().map(|o|o.keys().cloned().collect()).unwrap_or_default();
            let prefix=k.split(':').next().unwrap_or(k);
            let key=format!("{}:{}",prefix,r.kind);
            let g=groups.entry(key).or_insert(json!({"count":0,"example_key":k,"fields":fields,"links":{}}));
            g["count"]=json!(g["count"].as_u64().unwrap_or(0)+1);
            let links=g["links"].as_object_mut().ok_or("links map")?;
            for (typ,t) in &r.links{
                let target=t.split(':').next().unwrap_or(t);
                let label=format!("{typ}→{target}");
                let old=links.get(&label).and_then(|v|v.as_u64()).unwrap_or(0);
                links.insert(label,json!(old+1));
            }
        }
        let sources:Vec<_>=self.book.iter().filter(|(k,_)|k.starts_with("source:")).map(|(k,r)|json!({"key":k,"kind":r.kind})).collect();
        let worlds:Vec<_>=self.book.iter().filter(|(_,r)|r.kind=="IdeaWorld").map(|(k,r)|json!({"key":k,"id":r.value["id"]})).collect();
        let docs:Vec<_>=self.book.iter().filter(|(_,r)|matches!(r.kind.as_str(),"IdeaDiscourseSource"|"IdeaDocument")).map(|(k,r)|json!({"key":k,"kind":r.kind})).collect();
        Ok(json!({"logical_sha256":sha(&self.book)?,"records":self.book.len(),"kinds":kinds,"groups":groups,"sources":sources,"worlds":worlds,"documents":docs}))
    }
    /// Rebuild the reviewed public seed from committed records, not by
    /// deleting nodes from an existing database (which might retain old pages).
    /// Destination must already contain the registered public-filtered lexical
    /// companion, and must have no other records. All other companion files
    /// are copied separately and their original physical fingerprints retained.
    pub fn snapshot_export_public_seed(&self,destination:&Path,expected_logical_sha:&str)->Res<Value>{
        let digest=sha(&self.book)?;
        if digest!=expected_logical_sha{return Err("reviewed private graph digest differs; audit again".into())}
        let mut dest=Store::open(destination)?;
        let key="source:ewt-lexicon-a7b";
        let lexical=dest.book.get(key).ok_or("register public lexical graph in destination first")?;
        if dest.book.len()!=1||lexical.kind!="IdeaLexicalSourcePrior"||lexical.value["prior"]["schema"]!="idea-a7-ewt-lexical-public-v1"{
            return Err("public export requires a fresh destination with only its public-filtered lexical prior".into())
        }
        let source_keys=["source:coordination","source:grounded","source:wordnet3.0","source:wordnet3.0-full",
            "source:phase33-chart","source:ewt-syntax-a7","source:propbank-ewt-role-a7d"];
        let world_ids=["world:a3-training","world:a3-unavailable","world:novel-split"];
        let docs=["document:a6-lexical","document:a6-relative","document:a6-smoke","discourse:a7-demo","discourse:a7-name-demo","evidence:a8-demo"];
        let belongs=|k:&str,r:&str|k==r||k.strip_prefix(r).is_some_and(|x|x.starts_with(':'));
        let mut selected=Book::new();let mut excluded=BTreeMap::<String,usize>::new();
        for (k,r) in &self.book{
            // Exact source registration keys or reviewed development-world
            // namespaces; generic learned procedures/category labels retained.
            // Raw GQA scene/question/gold evidence and evaluation worlds are
            // deliberately not exported. The A7b demonstration is replayed
            // separately under the filtered lexical graph.
            let keep=source_keys.contains(&k.as_str())||
                world_ids.iter().any(|id|belongs(k,id))||
                docs.iter().any(|id|belongs(k,id))||
                (k.starts_with("coord-evidence:")&&r.kind=="IdeaEvidence")||
                (k.starts_with("operator:")&&r.kind=="IdeaProgram")||
                (k.starts_with("traversal:")&&r.kind=="IdeaTraversal")||
                (k=="lexicon:grounded"&&r.kind=="IdeaLexicon")||
                (k.starts_with("concept:")&&r.kind=="IdeaConcept")||
                (k.starts_with("membership:")&&r.kind=="IdeaCategoryProposal")||
                (k.starts_with("concept-inquiry:a3-")&&matches!(r.kind.as_str(),"IdeaConceptInquiry"|"IdeaConceptFeedback"))||
                (k.starts_with("concept-program:")&&r.kind=="IdeaConceptProgram")||
                (k.starts_with("concept-implication:")&&r.kind=="IdeaConceptImplication")||
                (k.starts_with("scope-inquiry:scope-")&&matches!(r.kind.as_str(),"IdeaScopeInquiry"|"IdeaScopeExperiment"|"IdeaScopeFeedback"))||
                (k.starts_with("scope-program:")&&r.kind=="IdeaScopeProgram")||
                (matches!(k.as_str(),"reading:span-v1"|"reading:span-v2"|"reading:span-v3")&&r.kind=="IdeaReadingPolicy");
            if keep{selected.insert(k.clone(),r.clone());}
            else{*excluded.entry(k.split(':').next().unwrap_or(k).to_owned()).or_default()+=1;}
        }
        for r in selected.values(){
            for t in r.links.values(){if !selected.contains_key(t)&&!dest.book.contains_key(t){return Err("export would leave a dangling evidence link; review selection".into())}}
        }
        let selected_digest=sha(&selected)?;
        let exported=dest.append(selected.clone())?;
        let expected=dest.book.clone();let result_digest=sha(&expected)?;
        dest.close()?;
        let reopened=Store::open(destination)?;
        if reopened.book!=expected{return Err("cold public logical graph mismatch".into())}
        reopened.close()?;
        Ok(json!({"source_logical_sha256":digest,"exported_record_count":exported,"selected_digest":selected_digest,"public_logical_sha256":result_digest,"public_record_count":expected.len(),"excluded_by_prefix":excluded,"freshly_rebuilt":true,"cold_verified":true,"note":"Raw GQA evidence and evaluation worlds withheld; learned abstract data retained. Public-filtered lexical source registered separately."}))
    }
}
