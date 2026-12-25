//! A7 explicit human-annotated syntax prior. Syntax is evidence about
//! constructions, never semantic roles, grounded polarity, or entity identity.
use super::{Book,Res,Store,rec,sha};
use grafeo::{GrafeoDB,Value as V};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},fs,path::{Path,PathBuf}};

const KEY:&str="source:ewt-syntax-a7";
const ARTIFACT:&str="2065276ffed1710174a61fc002bd4b6039a353e00698a0509b8441715942acb2";
const LICENSE:&str="b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7";
const TRAIN:&str="d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143";
const COMMIT:&str="b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c";
fn file_sha(p:&Path)->Res<String>{Ok(format!("{:x}",Sha256::digest(fs::read(p)?)))}
fn str_prop<'a>(v:&'a Value,k:&str)->Res<&'a str>{v[k].as_str().ok_or_else(||format!("invalid syntax prior {k}").into())}
fn number(v:&Value,k:&str)->Res<usize>{Ok(v[k].as_u64().ok_or("invalid syntax count")?.try_into()?)}
fn validate(m:&Value)->Res<(Value,Vec<Value>)>{
    if m["schema"]!="idea-a7-ud-syntax-prior-v1"||m["source"]!="UniversalDependencies/UD_English-EWT"||
       m["commit"]!=COMMIT||m["split"]!="train"||m["source_sha256"]!=TRAIN||m["license_sha256"]!=LICENSE{
        return Err("unrecognized syntax prior provenance".into());
    }
    let patterns=m["patterns"].as_array().ok_or("missing syntax patterns")?;
    if patterns.len()!=31870{return Err("unexpected pattern count".into())}
    let mut families=BTreeMap::<String,[usize;4]>::new();
    let mut unique=BTreeSet::new();
    for r in patterns{
        let p=&r["pattern"];let e=&r["support"];
        let family=str_prop(p,"family")?;
        if !matches!(family,"argument_shape"|"complement_or_subordinate_shape"|"name_shape"|"negative_attachment_candidate"|"nominal_shape"|"pronoun_attachment"|"pronoun_morphology"){return Err("unknown syntax family".into())}
        let occurrences=number(e,"occurrences")?;
        let ids=e["sentence_ids"].as_array().ok_or("missing sentence evidence")?;
        let docs=e["document_ids"].as_array().ok_or("missing document evidence")?;
        let check=|ids:&Vec<Value>|->bool{ids.iter().all(|v|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())))&&ids.windows(2).all(|p|p[0].as_str()<p[1].as_str())};
        if ids.is_empty()||docs.is_empty()||occurrences<ids.len()||ids.len()<docs.len()||!check(ids)||!check(docs)||!unique.insert(sha(p)?){return Err("malformed syntax evidence".into())}
        let v=families.entry(family.into()).or_default();v[0]+=1;v[1]+=occurrences;if docs.len()>=2{v[2]+=1;v[3]+=occurrences;}
    }
    let families:BTreeMap<_,_>=families.into_iter().map(|(k,v)|(k,json!({"patterns":v[0],"occurrences":v[1],"reusable_patterns":v[2],"reusable_occurrences":v[3]}))).collect();
    let mut root=m.clone();root.as_object_mut().ok_or("syntax prior object")?.remove("patterns");
    root["pattern_count"]=json!(patterns.len());root["families"]=json!(families);root["asserted_world_facts"]=json!(0);root["artifact_sha256"]=json!(ARTIFACT);root["patterns_digest"]=json!(sha(&patterns)?);
    Ok((root,patterns.clone()))
}
pub(super) struct SyntaxCache { patterns:Vec<Value>,file:(u64,std::time::SystemTime) }
fn signature(p:&Path)->Res<(u64,std::time::SystemTime)>{let m=fs::metadata(p)?;Ok((m.len(),m.modified()?))}
impl Store{
    fn syntax_dir(&self)->PathBuf{let mut p=self.db_path.as_os_str().to_os_string();p.push(".ewt-syntax");PathBuf::from(p)}
    pub fn syntax_register(&mut self,artifact:&Path,license:&Path)->Res<Value>{
        if file_sha(artifact)?!=ARTIFACT||file_sha(license)?!=LICENSE{return Err("EWT artifact or license mismatch".into())}
        let m:Value=serde_json::from_slice(&fs::read(artifact)?)?;let (root,patterns)=validate(&m)?;
        let dest=self.syntax_dir();
        if !dest.exists(){
            let tmp=dest.with_extension(format!("ewt-build-{}",std::process::id()));fs::create_dir(&tmp)?;
            let build=(||->Res<()>{
                fs::copy(license,tmp.join("EWT-LICENSE.txt"))?;
                let db=GrafeoDB::open(tmp.join("syntax.grafeo"))?;
                let root_payload=serde_json::to_string(&root)?;
                let sid=db.create_node_with_props(&["A7SyntaxSource"],[("payload",V::from(root_payload.as_str()))])?;
                for (i,p) in patterns.iter().enumerate(){
                    let payload=serde_json::to_string(p)?;
                    let surface=p["pattern"]["surface"].as_str().unwrap_or("");
                    let family=str_prop(&p["pattern"],"family")?;
                    let n=db.create_node_with_props(&["A7SyntaxPattern"],[("ordinal",V::from(i as i64)),("family",V::from(family)),("surface",V::from(surface)),("payload",V::from(payload.as_str()))])?;
                    db.create_edge(sid,n,"HAS_PATTERN")?;
                }
                db.close()?;
                let (_db,actual)=cold_graph(&tmp)?;
                if actual!=root{return Err("cold EWT source root mismatch".into())}
                drop(_db);fs::rename(&tmp,&dest)?;Ok(())
            })();
            if build.is_err(){let _=fs::remove_dir_all(&tmp);}build?;
        }
        let (db,actual)=cold_graph(&dest)?;drop(db);
        if root!=actual{return Err("existing EWT graph not same artifact".into())}
        let metadata=json!({"prior":root,"physical_sha256":file_sha(&dest.join("syntax.grafeo"))?,"license_sha256":LICENSE,"world_commitment":false});
        let mut b=Book::new();b.insert(KEY.into(),rec("IdeaSyntaxSourcePrior",metadata.clone(),&[]));
        let n=self.append(b)?;Ok(json!({"inserted":n,"verified":true,"metadata":metadata}))
    }
    fn syntax_graph(&self)->Res<Option<(GrafeoDB,Value)>>{
        let Some(r)=self.book.get(KEY)else{return Ok(None)};
        let p=self.syntax_dir();
        if r.kind!="IdeaSyntaxSourcePrior"||r.value["license_sha256"]!=LICENSE||r.value["physical_sha256"]!=file_sha(&p.join("syntax.grafeo"))?{return Err("EWT registered source fingerprint mismatch".into())}
        let (db,root)=cold_graph(&p)?;
        if root!=r.value["prior"]{return Err("EWT registered source mismatch".into())}
        Ok(Some((db,root)))
    }
    pub fn syntax_summary(&self)->Res<Value>{
        Ok(match self.syntax_graph()?{Some((_db,root))=>json!({"status":"registered_syntax_prior","metadata":root,"world_commitment":false}),None=>json!({"status":"not_registered","world_commitment":false})})
    }
    pub(super) fn syntax_cache_integrity(&self)->Res<()>{
        let cache=self.ewt_syntax_cache.get().ok_or("syntax cache missing")?;
        if cache.file!=signature(&self.syntax_dir().join("syntax.grafeo"))?{return Err("syntax graph changed during open Store".into())}
        Ok(())
    }
    pub(super) fn syntax_patterns(&self)->Res<Vec<Value>>{
        if self.ewt_syntax_cache.get().is_none(){
            let Some((db,_))=self.syntax_graph()? else{return Ok(vec![])};
            let mut rows=BTreeMap::new();
            for r in db.session().execute("MATCH (n:A7SyntaxSource)-[:HAS_PATTERN]->(p:A7SyntaxPattern) RETURN p.ordinal,p.payload")?.into_rows(){
                let id=r[0].as_int64().ok_or("syntax ordinal")?;
                let v:Value=serde_json::from_str(r[1].as_str().ok_or("syntax payload")?)?;
                if rows.insert(id,v).is_some(){return Err("duplicate syntax ordinal".into())}
            }
            let _=self.ewt_syntax_cache.set(SyntaxCache{patterns:rows.into_values().collect(),file:signature(&self.syntax_dir().join("syntax.grafeo"))?});
        }
        let cache=self.ewt_syntax_cache.get().ok_or("syntax cache missing")?;
        if cache.file!=signature(&self.syntax_dir().join("syntax.grafeo"))?{return Err("syntax graph changed during open Store".into())}
        Ok(cache.patterns.clone())
    }
    pub fn syntax_probe(&self,sentence:&str)->Res<Value>{
        if sentence.len()>8192{return Err("syntax input too long".into())}
        let Some((db,root))=self.syntax_graph()?else{return Ok(json!({"status":"not_registered","world_commitment":false}))};
        let tokens=super::chart::token_spans(sentence);
        let session=db.session();let mut probes=Vec::new();
        for token in tokens.as_array().ok_or("tokenizer array")?{
            let surface=str_prop(token,"surface")?.to_lowercase();
            let params=std::collections::HashMap::from([("surface".into(),V::from(surface.as_str()))]);
            let rows=session.execute_with_params("MATCH (p:A7SyntaxPattern {surface:$surface}) RETURN p.ordinal,p.payload",params)?.into_rows();
            let mut candidates=Vec::new();
            for row in rows{
                let p:Value=serde_json::from_str(row[1].as_str().ok_or("syntax payload")?)?;
                let docs=p["support"]["document_ids"].as_array().ok_or("document evidence")?;
                let ids=p["support"]["sentence_ids"].as_array().ok_or("sentence evidence")?;
                let n=number(&p["support"],"occurrences")?;
                candidates.push((docs.len(),n,row[0].as_int64().ok_or("ordinal")?,json!({"ordinal":row[0].as_int64(),"pattern":p["pattern"],"occurrences":n,"support_documents":docs.len(),"support_sentences":ids.len(),"example_document_ids":docs.iter().take(3).collect::<Vec<_>>(),"reusable_syntax":docs.len()>=2})));
            }
            candidates.sort_by(|a,b|b.0.cmp(&a.0).then(b.1.cmp(&a.1)).then(a.2.cmp(&b.2)));
            if !candidates.is_empty(){probes.push(json!({"token":token,"uncertainty":"syntax_only_no_grounding","total_candidates":candidates.len(),"candidates":candidates.into_iter().take(12).map(|c|c.3).collect::<Vec<_>>()}));}
        }
        Ok(json!({"status":"syntax_proposals","sentence":sentence,"tokens":tokens,"probes":probes,"source":KEY,"source_sha256":root["source_sha256"],"world_commitment":false,"note":"Observed syntax and morphology only. No grammatical parse, semantic role, polarity scope, coreference, or world fact is inferred here."}))
    }
}
fn cold_graph(path:&Path)->Res<(GrafeoDB,Value)>{
    if file_sha(&path.join("EWT-LICENSE.txt"))?!=LICENSE{return Err("EWT license mismatch".into())}
    let db=GrafeoDB::open_read_only(path.join("syntax.grafeo"))?;
    let root={
        let s=db.session();
        let rows=s.execute("MATCH (n:A7SyntaxSource) RETURN n.payload")?.into_rows();
        if rows.len()!=1{return Err("syntax source count mismatch".into())}
        let root:Value=serde_json::from_str(rows[0][0].as_str().ok_or("syntax source")?)?;
        let mut records=BTreeMap::new();
        for row in s.execute("MATCH (n:A7SyntaxSource)-[:HAS_PATTERN]->(p:A7SyntaxPattern) RETURN p.ordinal,p.family,p.surface,p.payload")?.into_rows(){
            let idx:usize=row[0].as_int64().ok_or("invalid pattern ordinal")?.try_into()?;
            let payload:Value=serde_json::from_str(row[3].as_str().ok_or("missing pattern payload")?)?;
            if row[1].as_str()!=payload["pattern"]["family"].as_str()||row[2].as_str()!=Some(payload["pattern"]["surface"].as_str().unwrap_or(""))||records.insert(idx,payload).is_some(){return Err("syntax record mismatch".into())}
        }
        if records.len()!=31870||records.keys().copied().ne(0..31870){return Err("syntax record count mismatch".into())}
        let all:Vec<_>=records.into_values().collect();if root["patterns_digest"]!=sha(&all)?{return Err("syntax pattern digest mismatch".into())}
        let all_count=s.execute("MATCH (p:A7SyntaxPattern) RETURN count(p)")?.into_rows();
        if all_count[0][0].as_int64()!=Some(31870){return Err("unlinked syntax pattern".into())}
        if root["artifact_sha256"]!=ARTIFACT||root["source_sha256"]!=TRAIN||root["split"]!="train"||root["commit"]!=COMMIT{return Err("EWT provenance mismatch".into())}
        root
    };Ok((db,root))
}
