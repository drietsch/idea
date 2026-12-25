//! A7f official PropBank frames v3.1 lexical metadata companion.
//! Roleset-local ARG labels and descriptions are not global thematic roles.
//! Only explicit original role links are stored, including ambiguous,
//! duplicated and incomplete source evidence. No example sentences, corpus
//! annotation rows, semantic role assignments, or world facts are introduced.
use super::{Book,Res,Store,rec,sha};
use grafeo::{GrafeoDB,Value as V};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},fs,path::{Path,PathBuf}};
const KEY:&str="source:propbank-frames-v3.1-metadata-a7f";
const SCHEMA:&str="idea-a7f-propbank-frames-v3.1-metadata-v1";
const SOURCE:&str="propbank/propbank-frames";
const COMMIT:&str="ccafedadc65bbb73e8b0dfff47ade8bf4ae7db3e";
const ARCHIVE:&str="2d48f102061e6c270632763bf6b9660f8c15f4e3fa0422966e5fe084bfa13198";
const LIC:&str="9348ddfd44da5a127c59141981954746a860ec8e03e0412cf3af7134af0f97e2";
// Canonical artifact SHA is pinned to the Rust importer of the official tag.
const ARTIFACT:&str="bb541d530bf1caccc8f996ab21668b7232b9a85b74a8497bb08e560368aec2f7";
const EXPECTED:[usize;5]=[7311,10687,27084,15575,13554];
fn file_sha(p:&Path)->Res<String>{Ok(format!("{:x}",Sha256::digest(fs::read(p)?)))}
fn signature(p:&Path)->Res<(u64,std::time::SystemTime)>{let m=fs::metadata(p)?;Ok((m.len(),m.modified()?))}
fn str_prop<'a>(v:&'a Value,k:&str)->Res<&'a str>{v[k].as_str().ok_or_else(||format!("roleset metadata missing {k}").into())}
fn arr<'a>(v:&'a Value,k:&str)->Res<&'a Vec<Value>>{v[k].as_array().ok_or_else(||format!("roleset metadata missing {k} array").into())}
fn num(v:&Value,k:&str)->Res<usize>{Ok(v[k].as_u64().ok_or("metadata ordinal")?.try_into()?)}
fn remove(v:&mut Value,k:&str)->Res<Value>{v.as_object_mut().ok_or("metadata payload object")?.remove(k).ok_or_else(||format!("metadata payload missing {k}").into())}
fn digest(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn metadata_summary(m:&Value)->Res<Value>{
    if m["schema"]!=SCHEMA||m["source"]!=SOURCE||m["tag"]!="v3.1"||m["commit"]!=COMMIT||m["archive_sha256"]!=ARCHIVE||m["license_sha256"]!=LIC||m["license"]!="CC-BY-SA-4.0"{return Err("roleset metadata source provenance mismatch".into())}
    let documents=arr(m,"documents")?;let frames=arr(m,"rolesets")?;
    if sha(documents)?!=m["source_manifest_sha256"].as_str().ok_or("source manifest digest")?{return Err("roleset metadata manifest mismatch".into())}
    let mut files=BTreeMap::<String,String>::new();let mut previous=None;
    for d in documents{let path=str_prop(d,"path")?;let hash=str_prop(d,"sha256")?;if !path.starts_with("frames/")||!path.ends_with(".xml")||path[7..].contains('/')||!digest(hash)||previous.is_some_and(|p:&str|p>=path)||files.insert(path.into(),hash.into()).is_some(){return Err("invalid document metadata".into())}previous=Some(path);}
    let mut roles=0;let mut aliases=0;let mut mappings=0;let mut incomplete=0;let mut ambiguity=0;let mut prev=None;
    for frame in frames{
        let id=str_prop(frame,"roleset_id")?;if id.is_empty()||prev.is_some_and(|x:&str|x>=id)||str_prop(frame,"predicate_lemma")?.is_empty()||str_prop(frame,"name")?.is_empty(){return Err("roleset ordering or identity mismatch".into())}prev=Some(id);
        let source=&frame["source_document"];let path=str_prop(source,"path")?;let hash=str_prop(source,"sha256")?;if files.get(path).map(String::as_str)!=Some(hash){return Err("roleset source document mismatch".into())}
        if !arr(frame,"lexlinks")?.is_empty(){return Err("unexpected v3.1 lexlink record".into())}
        for (i,a) in arr(frame,"aliases")?.iter().enumerate(){if num(a,"ordinal")?!=i||str_prop(a,"lemma")?.is_empty()||str_prop(a,"pos")?.is_empty()||!a["source_attrs"].is_object(){return Err("invalid alias metadata".into())}aliases+=1;}
        let mut unique=BTreeSet::new();
        for (i,r) in arr(frame,"roles")?.iter().enumerate(){let rid=str_prop(r,"id")?;if num(r,"ordinal")?!=i||rid.is_empty()||!unique.insert(rid)||str_prop(r,"description")?.is_empty()||!r["source_attrs"].is_object(){return Err("invalid role identity".into())}roles+=1;
            let links=arr(r,"links")?;let mut labels=BTreeSet::new();let mut complete=0;
            for(j,l)in links.iter().enumerate(){let class=str_prop(l,"class")?;let role=str_prop(l,"role")?;let raw=&l["source_attrs"];
                if num(l,"ordinal")?!=j||l["resource"]!="VerbNet"||l["source_element"]!="vnrole"||!l["version"].is_null()||raw["vncls"].as_str()!=Some(class)||raw["vntheta"].as_str()!=Some(role){return Err("unexpected v3.1 mapping provenance".into())}
                let valid=!class.trim().is_empty()&&!role.trim().is_empty();if l["mapping_complete"].as_bool()!=Some(valid){return Err("mapping completeness mismatch".into())}
                if valid{complete+=1;labels.insert(role.to_lowercase());}else{incomplete+=1}mappings+=1;
            }
            let status=if links.is_empty(){"unmapped"}else if complete!=links.len(){"incomplete_mapping_evidence"}else if labels.len()>1{ambiguity+=1;"multiple_thematic_label_candidates"}else if links.len()>1{"multiple_explicit_links"}else{"one_explicit_link"};if r["mapping_status"]!=status{return Err("role mapping status mismatch".into())}
        }
    }
    let counts=[documents.len(),frames.len(),roles,aliases,mappings];if counts!=EXPECTED||incomplete!=1{return Err(format!("metadata inventory mismatch {counts:?}, incomplete={incomplete}").into())}
    let artifact=sha(m)?;if artifact!=ARTIFACT{return Err("canonical roleset artifact mismatch".into())}
    Ok(json!({"schema":SCHEMA,"source":SOURCE,"tag":"v3.1","commit":COMMIT,"archive_sha256":ARCHIVE,"license_sha256":LIC,"license":"CC-BY-SA-4.0","source_manifest_sha256":m["source_manifest_sha256"],"artifact_sha256":artifact,"documents":counts[0],"rolesets":counts[1],"roles":roles,"aliases":aliases,"external_role_links":mappings,"incomplete_role_links":incomplete,"roles_with_multiple_thematic_label_candidates":ambiguity,"examples_retained":0,"asserted_world_facts":0,"world_commitment":false,"note":"Roleset-local ARG labels and explicit original vnrole links only; unresolved external mapping version and ambiguity preserved."}))
}
fn read_artifact(p:&Path)->Res<(Value,Value)>{let bytes=fs::read(p)?;if format!("{:x}",Sha256::digest(&bytes))!=ARTIFACT{return Err("roleset metadata artifact fingerprint mismatch".into())}let m:Value=serde_json::from_slice(&bytes)?;if serde_json::to_vec(&m)?!=bytes{return Err("noncanonical roleset metadata serialization".into())}let summary=metadata_summary(&m)?;Ok((m,summary))}
fn node_count(s:&grafeo::Session,label:&str)->Res<usize>{let q=format!("MATCH (n:{label}) RETURN count(n)");let r=s.execute(&q)?.into_rows();Ok(r.first().and_then(|row|row[0].as_int64()).ok_or("metadata graph node count")?.try_into()?)}
fn ordered(m:BTreeMap<usize,Value>,what:&str)->Res<Vec<Value>>{if m.keys().copied().ne(0..m.len()){return Err(format!("{what} ordinal mismatch").into())}Ok(m.into_values().collect())}
fn cold(dir:&Path)->Res<(Value,Value)>{
    if file_sha(&dir.join("PB-FRAMES-LICENSE.txt"))?!=LIC{return Err("roleset metadata license fingerprint mismatch".into())}
    let db=GrafeoDB::open_read_only(dir.join("metadata.grafeo"))?;
    let (artifact,summary)={
        let s=db.session();let roots=s.execute("MATCH (n:A7MetadataSource) RETURN n.payload")?.into_rows();if roots.len()!=1{return Err("roleset metadata root count".into())}
        let root:Value=serde_json::from_str(roots[0][0].as_str().ok_or("metadata root payload")?)?;let mut header=root["header"].clone();
        let mut documents=BTreeMap::<usize,Value>::new();let mut doc_path=BTreeMap::<String,Value>::new();
        for row in s.execute("MATCH (n:A7MetadataSource)-[:HAS_DOCUMENT]->(d:A7MetadataDocument) RETURN d.ordinal,d.path,d.payload")?.into_rows(){let i:usize=row[0].as_int64().ok_or("document ordinal")?.try_into()?;let path=row[1].as_str().ok_or("document path")?;let d:Value=serde_json::from_str(row[2].as_str().ok_or("document payload")?)?;if d["path"].as_str()!=Some(path)||doc_path.insert(path.into(),d.clone()).is_some()||documents.insert(i,d).is_some(){return Err("duplicate/mismatched document node".into())}}
        let mut frames=BTreeMap::<usize,Value>::new();let mut frame_owner=BTreeMap::<String,usize>::new();
        for row in s.execute("MATCH (d:A7MetadataDocument)-[:HAS_ROLESET]->(f:A7MetadataFrame) RETURN d.path,f.ordinal,f.roleset_id,f.payload")?.into_rows(){let path=row[0].as_str().ok_or("frame source path")?;let i:usize=row[1].as_int64().ok_or("frame ordinal")?.try_into()?;let id=row[2].as_str().ok_or("roleset ID")?;let f:Value=serde_json::from_str(row[3].as_str().ok_or("frame payload")?)?;if f["roleset_id"].as_str()!=Some(id)||doc_path.get(path)!=Some(&f["source_document"])||frame_owner.insert(id.into(),i).is_some()||frames.insert(i,f).is_some(){return Err("duplicate/mismatched roleset node".into())}}
        let mut roles=BTreeMap::<String,BTreeMap<usize,Value>>::new();let mut roles_count=0;
        for row in s.execute("MATCH (f:A7MetadataFrame)-[:HAS_ROLE]->(r:A7MetadataRole) RETURN f.roleset_id,r.roleset_id,r.ordinal,r.role_id,r.payload")?.into_rows(){let owner=row[0].as_str().ok_or("role owner")?;if row[1].as_str()!=Some(owner)||!frame_owner.contains_key(owner){return Err("role owner mismatch".into())}let i:usize=row[2].as_int64().ok_or("role ordinal")?.try_into()?;let id=row[3].as_str().ok_or("role id")?;let r:Value=serde_json::from_str(row[4].as_str().ok_or("role payload")?)?;if r["id"].as_str()!=Some(id)||num(&r,"ordinal")?!=i||roles.entry(owner.into()).or_default().insert(i,r).is_some(){return Err("role graph identity mismatch".into())}roles_count+=1;}
        let mut aliases=BTreeMap::<String,BTreeMap<usize,Value>>::new();let mut aliases_count=0;
        for row in s.execute("MATCH (f:A7MetadataFrame)-[:HAS_ALIAS]->(a:A7MetadataAlias) RETURN f.roleset_id,a.roleset_id,a.ordinal,a.lemma,a.payload")?.into_rows(){let owner=row[0].as_str().ok_or("alias owner")?;if row[1].as_str()!=Some(owner)||!frame_owner.contains_key(owner){return Err("alias owner mismatch".into())}let i:usize=row[2].as_int64().ok_or("alias ordinal")?.try_into()?;let lemma=row[3].as_str().ok_or("alias lemma")?;let a:Value=serde_json::from_str(row[4].as_str().ok_or("alias payload")?)?;if a["lemma"].as_str()!=Some(lemma)||num(&a,"ordinal")?!=i||aliases.entry(owner.into()).or_default().insert(i,a).is_some(){return Err("alias graph identity mismatch".into())}aliases_count+=1;}
        let mut mappings=BTreeMap::<(String,usize),BTreeMap<usize,Value>>::new();let mut mappings_count=0;
        for row in s.execute("MATCH (r:A7MetadataRole)-[:HAS_MAPPING]->(l:A7MetadataMapping) RETURN r.roleset_id,r.ordinal,l.roleset_id,l.role_ordinal,l.ordinal,l.payload")?.into_rows(){let owner=row[0].as_str().ok_or("mapping owner")?;let ri:usize=row[1].as_int64().ok_or("mapping role ordinal")?.try_into()?;if row[2].as_str()!=Some(owner)||row[3].as_int64()!=Some(ri as i64)||roles.get(owner).is_none_or(|v|!v.contains_key(&ri)){return Err("mapping role owner mismatch".into())}let i:usize=row[4].as_int64().ok_or("mapping ordinal")?.try_into()?;let l:Value=serde_json::from_str(row[5].as_str().ok_or("mapping payload")?)?;if num(&l,"ordinal")?!=i||mappings.entry((owner.into(),ri)).or_default().insert(i,l).is_some(){return Err("mapping graph identity mismatch".into())}mappings_count+=1;}
        let counts=[documents.len(),frames.len(),roles_count,aliases_count,mappings_count];
        for (label,count) in ["A7MetadataDocument","A7MetadataFrame","A7MetadataRole","A7MetadataAlias","A7MetadataMapping"].into_iter().zip(counts){if node_count(&s,label)?!=count{return Err("unlinked/duplicate metadata graph node".into())}}
        if counts!=EXPECTED{return Err("cold metadata node inventory mismatch".into())}
        for (id,ordinal) in frame_owner{let f=frames.get_mut(&ordinal).ok_or("missing frame ordinal")?;let mut rs=roles.remove(&id).unwrap_or_default();for(i,r)in &mut rs{r["links"]=json!(ordered(mappings.remove(&(id.clone(),*i)).unwrap_or_default(),"mapping")?);}f["roles"]=json!(ordered(rs,"role")?);f["aliases"]=json!(ordered(aliases.remove(&id).unwrap_or_default(),"alias")?);}
        if !roles.is_empty()||!aliases.is_empty()||!mappings.is_empty(){return Err("unlinked roleset metadata child".into())}
        header["documents"]=json!(ordered(documents,"document")?);header["rolesets"]=json!(ordered(frames,"frame")?);
        let summary=metadata_summary(&header)?;if summary!=root["summary"]{return Err("cold metadata summary mismatch".into())}(header,summary)
    };
    drop(db);Ok((artifact,summary))
}
fn build_companion(dest:&Path,license:&Path,artifact:&Value,summary:&Value)->Res<()> {
    fs::copy(license,dest.join("PB-FRAMES-LICENSE.txt"))?;
    let db=GrafeoDB::open(dest.join("metadata.grafeo"))?;
    let mut header=artifact.clone();let documents=remove(&mut header,"documents")?;let rolesets=remove(&mut header,"rolesets")?;
    let root=serde_json::to_string(&json!({"header":header,"summary":summary}))?;let source=db.create_node_with_props(&["A7MetadataSource"],[("payload",V::from(root.as_str()))])?;
    let mut docs=BTreeMap::new();
    for(i,d)in documents.as_array().ok_or("document rows")?.iter().enumerate(){let path=str_prop(d,"path")?;let p=serde_json::to_string(d)?;let n=db.create_node_with_props(&["A7MetadataDocument"],[("ordinal",V::from(i as i64)),("path",V::from(path)),("payload",V::from(p.as_str()))])?;db.create_edge(source,n,"HAS_DOCUMENT")?;docs.insert(path.to_owned(),n);}
    for (i,f) in rolesets.as_array().ok_or("roleset rows")?.iter().enumerate(){let id=str_prop(f,"roleset_id")?;let path=str_prop(&f["source_document"],"path")?;let mut f=f.clone();let roles=remove(&mut f,"roles")?;let aliases=remove(&mut f,"aliases")?;let p=serde_json::to_string(&f)?;
        let frame=db.create_node_with_props(&["A7MetadataFrame"],[("ordinal",V::from(i as i64)),("roleset_id",V::from(id)),("payload",V::from(p.as_str()))])?;db.create_edge(*docs.get(path).ok_or("frame source document missing")?,frame,"HAS_ROLESET")?;
        for (j,a) in aliases.as_array().ok_or("alias rows")?.iter().enumerate(){let lemma=str_prop(a,"lemma")?;let p=serde_json::to_string(a)?;let n=db.create_node_with_props(&["A7MetadataAlias"],[("roleset_id",V::from(id)),("ordinal",V::from(j as i64)),("lemma",V::from(lemma)),("payload",V::from(p.as_str()))])?;db.create_edge(frame,n,"HAS_ALIAS")?;}
        for (j,r) in roles.as_array().ok_or("role rows")?.iter().enumerate(){let rid=str_prop(r,"id")?;let mut r=r.clone();let links=remove(&mut r,"links")?;let p=serde_json::to_string(&r)?;let role=db.create_node_with_props(&["A7MetadataRole"],[("roleset_id",V::from(id)),("ordinal",V::from(j as i64)),("role_id",V::from(rid)),("payload",V::from(p.as_str()))])?;db.create_edge(frame,role,"HAS_ROLE")?;
            for(k,l)in links.as_array().ok_or("mapping rows")?.iter().enumerate(){let p=serde_json::to_string(l)?;let n=db.create_node_with_props(&["A7MetadataMapping"],[("roleset_id",V::from(id)),("role_ordinal",V::from(j as i64)),("ordinal",V::from(k as i64)),("payload",V::from(p.as_str()))])?;db.create_edge(role,n,"HAS_MAPPING")?;}
        }
    }
    db.close()?;Ok(())
}
pub(super) struct RolesetMetadataCache{metadata:Value,frames:BTreeMap<String,Value>,by_lemma:BTreeMap<String,BTreeSet<String>>,file:(u64,std::time::SystemTime)}
impl Store {
    fn roleset_metadata_dir(&self)->PathBuf{let mut p=self.db_path.as_os_str().to_os_string();p.push(".propbank-frames-v3.1");PathBuf::from(p)}
    pub fn roleset_metadata_register(&mut self,artifact:&Path,license:&Path)->Res<Value>{
        if file_sha(license)?!=LIC{return Err("PropBank frames license fingerprint mismatch".into())}let(m,summary)=read_artifact(artifact)?;let dest=self.roleset_metadata_dir();
        if !dest.exists(){let tmp=dest.with_extension(format!("roleset-metadata-build-{}",std::process::id()));fs::create_dir(&tmp)?;
            let build=(||->Res<()>{build_companion(&tmp,license,&m,&summary)?;let (replay,actual)=cold(&tmp)?;if replay!=m||actual!=summary{return Err("cold rebuilt roleset metadata differs".into())}fs::rename(&tmp,&dest)?;Ok(())})();if build.is_err(){let _=fs::remove_dir_all(&tmp);}build?;}
        let (actual,ss)=cold(&dest)?;if actual!=m||ss!=summary{return Err("existing roleset metadata graph differs from approved artifact".into())}
        let metadata=json!({"prior":summary,"physical_sha256":file_sha(&dest.join("metadata.grafeo"))?,"license_sha256":LIC,"world_commitment":false});
        let mut b=Book::new();b.insert(KEY.into(),rec("IdeaRolesetMetadataSourcePrior",metadata.clone(),&[]));let n=self.append(b)?;
        Ok(json!({"inserted":n,"verified":true,"metadata":metadata}))
    }
    fn roleset_metadata_memory(&self)->Res<Option<&RolesetMetadataCache>>{
        let Some(record)=self.book.get(KEY)else{return Ok(None)};let dir=self.roleset_metadata_dir();let graph=dir.join("metadata.grafeo");
        if self.roleset_metadata_cache.get().is_none(){
            if record.kind!="IdeaRolesetMetadataSourcePrior"||record.value["license_sha256"]!=LIC||record.value["physical_sha256"]!=file_sha(&graph)?{return Err("registered PropBank metadata fingerprint mismatch".into())}
            let (m,metadata)=cold(&dir)?;if metadata!=record.value["prior"]{return Err("registered roleset metadata summary mismatch".into())}
            let mut frames=BTreeMap::new();let mut by_lemma=BTreeMap::<String,BTreeSet<String>>::new();
            for f in arr(&m,"rolesets")?{let id=str_prop(f,"roleset_id")?.to_owned();by_lemma.entry(str_prop(f,"predicate_lemma")?.to_lowercase()).or_default().insert(id.clone());for a in arr(f,"aliases")?{by_lemma.entry(str_prop(a,"lemma")?.to_lowercase()).or_default().insert(id.clone());}if frames.insert(id,f.clone()).is_some(){return Err("duplicate cached roleset".into())}}
            let _=self.roleset_metadata_cache.set(RolesetMetadataCache{metadata,frames,by_lemma,file:signature(&graph)?});
        }
        let c=self.roleset_metadata_cache.get().ok_or("roleset metadata cache missing")?;
        if c.file!=signature(&graph)?{return Err("roleset metadata changed during open Store".into())}Ok(Some(c))
    }
    pub fn roleset_metadata_summary(&self)->Res<Value>{Ok(match self.roleset_metadata_memory()?{Some(c)=>json!({"status":"registered_roleset_metadata_prior","metadata":c.metadata,"world_commitment":false}),None=>json!({"status":"not_registered","world_commitment":false})})}
    pub fn roleset_metadata_lookup(&self,lemma:&str)->Res<Value>{
        if lemma.trim().is_empty()||lemma.len()>256{return Err("invalid roleset lexical query".into())}
        let Some(c)=self.roleset_metadata_memory()?else{return Ok(json!({"status":"not_registered","world_commitment":false}))};
        let ids=c.by_lemma.get(&lemma.to_lowercase());let frames:Vec<_>=ids.into_iter().flatten().filter_map(|id|c.frames.get(id)).collect();
        Ok(json!({"status":"roleset_metadata_candidates","query":lemma,"source":KEY,"source_artifact_sha256":ARTIFACT,"frames":frames,"world_commitment":false,"sense_resolved":false,"note":"All exact lemma/alias candidates; roles and links are source-local metadata, not assigned roles or grounded truth."}))
    }
    pub fn roleset_metadata_by_id(&self,id:&str)->Res<Value>{
        if id.is_empty()||id.len()>256{return Err("invalid roleset ID".into())}let Some(c)=self.roleset_metadata_memory()?else{return Ok(json!({"status":"not_registered","world_commitment":false}))};
        Ok(json!({"status":if c.frames.contains_key(id){"roleset_metadata_candidate"}else{"unknown_roleset"},"query":id,"source":KEY,"source_artifact_sha256":ARTIFACT,"frame":c.frames.get(id),"world_commitment":false,"sense_resolved":false}))
    }
    pub(super) fn roleset_metadata_records_for(&self,roleset_ids:&BTreeSet<String>)->Res<Vec<Value>>{
        if roleset_ids.len()>256||roleset_ids.iter().any(|id|id.is_empty()||id.len()>256){return Err("roleset metadata lookup budget".into())}let Some(c)=self.roleset_metadata_memory()?else{return Ok(vec![])};Ok(roleset_ids.iter().filter_map(|id|c.frames.get(id).cloned()).collect())
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn official_metadata_companion_opt_in_cold_roundtrip(){
        let Some(artifact)=std::env::var_os("IDEA_A7F_METADATA_SMOKE_ARTIFACT")else{eprintln!("official metadata companion smoke not requested");return};
        let license=std::env::var_os("IDEA_A7F_METADATA_SMOKE_LICENSE").expect("metadata license path");
        let dir=std::env::temp_dir().join(format!("idea-a7f-metadata-smoke-{}",std::process::id()));fs::create_dir(&dir).unwrap();let path=dir.join("idea.grafeo");
        let mut store=Store::open(&path).unwrap();let registered=store.roleset_metadata_register(Path::new(&artifact),Path::new(&license)).unwrap();assert_eq!(registered["verified"],true);assert_eq!(registered["inserted"],1);
        let summary=store.roleset_metadata_summary().unwrap();assert_eq!(summary["metadata"]["rolesets"],10687);assert_eq!(summary["metadata"]["roles"],27084);assert_eq!(summary["metadata"]["external_role_links"],13554);assert_eq!(summary["metadata"]["roles_with_multiple_thematic_label_candidates"],870);
        let chart=store.roleset_metadata_by_id("chart.01").unwrap();let roles=chart["frame"]["roles"].as_array().unwrap();assert!(roles.iter().any(|r|r["id"]=="ARG0"&&r["links"].as_array().unwrap().iter().any(|l|l["role"]=="agent"&&l["version"].is_null())));assert!(roles.iter().any(|r|r["id"]=="ARG1"&&r["links"].as_array().unwrap().iter().any(|l|l["role"]=="theme")));
        let open=store.roleset_metadata_by_id("open.02").unwrap();let roles=open["frame"]["roles"].as_array().unwrap();assert!(roles.iter().any(|r|r["id"]=="ARGM-MNR"&&r["n"]=="m"));assert!(roles.iter().any(|r|r["id"]=="ARGM-EXT"&&r["n"]=="m"));
        let incomplete=store.roleset_metadata_by_id("profess.01").unwrap();assert!(incomplete["frame"]["roles"].as_array().unwrap().iter().any(|r|r["links"].as_array().unwrap().iter().any(|l|l["mapping_complete"]==false&&l["class"]=="")));
        let query=store.roleset_metadata_lookup("chart").unwrap();assert_eq!(query["sense_resolved"],false);assert!(query["frames"].as_array().unwrap().iter().any(|f|f["roleset_id"]=="chart.01"));
        assert_eq!(store.roleset_metadata_by_id("not-a-roleset.9999").unwrap()["status"],"unknown_roleset");
        store.close().unwrap();let store=Store::open(&path).unwrap();assert_eq!(store.roleset_metadata_summary().unwrap(),summary);assert_eq!(store.roleset_metadata_lookup("chart").unwrap(),query);let ids=BTreeSet::from(["chart.01".into(),"open.02".into()]);assert_eq!(store.roleset_metadata_records_for(&ids).unwrap().len(),2);store.close().unwrap();
        eprintln!("Verified private metadata companion: {}",dir.display());
        fs::remove_dir_all(&dir).unwrap();
    }
}
