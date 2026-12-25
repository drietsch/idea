//! Immutable A7d aligned human semantic-role evidence. PropBank role names are
//! roleset-specific, not synonymous with universal agent/theme or world facts.
use super::{Book,Res,Store,rec,sha};
use grafeo::{GrafeoDB,Value as V};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},fs,path::{Path,PathBuf}};
const KEY:&str="source:propbank-ewt-role-a7d";
const ARTIFACT:&str="379d44c1cdee24062551a759193ce1d36926442baf885fd854a4fa5a681295d2";
const LIC:&str="9348ddfd44da5a127c59141981954746a860ec8e03e0412cf3af7134af0f97e2";
const PB:&str="4abade0b53ce4a181e1d98b3518101c1a44d395a";
const PB_MANIFEST:&str="47338bccb507d7ca578f5408db647d34027e7dc2be32d1cba33518c77796474c";
const UD:&str="d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143";
const FAMILIES:[(&str,usize);2]=[("frames",4796),("partial_roles",6828)];
fn file_sha(p:&Path)->Res<String>{Ok(format!("{:x}",Sha256::digest(fs::read(p)?)))}
fn check_source(v:&Value)->Res<()>{
    if v["schema"]!="idea-a7d-pb-ud-role-prior-v1"||v["source"]!="propbank/propbank-release"||v["commit"]!=PB||v["split"]!="train"||v["pb_manifest_sha256"]!=PB_MANIFEST||v["ud_train_sha256"]!=UD||v["license_sha256"]!=LIC{return Err("role source provenance mismatch".into())}
    Ok(())
}
fn family_check(rows:&[Value],family:&str,n:usize)->Res<Value>{
    if rows.len()!=n{return Err("role evidence count mismatch".into())}
    let mut keys=BTreeSet::new();let mut lemmas=BTreeSet::new();let mut rolesets=BTreeSet::new();let mut multi=0usize;
    for r in rows{
        if r.as_array().is_none_or(|x|x.len()!=2){return Err("invalid role evidence pair".into())}
        let k=&r[0];let s=&r[1];let lemma=k["lemma"].as_str().ok_or("role lemma")?;let rs=k["roleset"].as_str().ok_or("roleset")?;
        if lemma.is_empty()||rs.is_empty()||!matches!(k["voice"].as_str(),Some("passive_syntax"|"nonpassive_syntax"))||!keys.insert(sha(k)?){return Err("invalid or duplicate role key".into())}
        if (family=="frames"&&!k["slots"].is_array())||(family=="partial_roles"&&!k["slot"].is_object()){return Err("role frame shape mismatch".into())}
        let occurrences=s["occurrences"].as_u64().ok_or("role occurrences")?;
        let docs=s["documents"].as_array().ok_or("role document IDs")?;
        let sent=s["sentences"].as_array().ok_or("role sentence IDs")?;
        let pred=s["predicate_ids"].as_array().ok_or("role predicate IDs")?;
        let check=|ids:&Vec<Value>|ids.iter().all(|v|v.as_str().is_some_and(|x|x.len()==64&&x.bytes().all(|c|c.is_ascii_hexdigit())))&&ids.windows(2).all(|p|p[0].as_str()<p[1].as_str());
        if docs.is_empty()||docs.len()>sent.len()||sent.len()>pred.len()||pred.len() as u64>occurrences||!check(docs)||!check(sent)||!check(pred){return Err("role source support malformed".into())}
        if docs.len()>=2{multi+=1}lemmas.insert(lemma);rolesets.insert(rs);
    }
    Ok(json!({"records":n,"distinct_lemmas":lemmas.len(),"rolesets":rolesets.len(),"multi_document":multi,"digest":sha(&rows)?}))
}
fn parse_artifact(p:&Path)->Res<(Value,BTreeMap<String,Vec<Value>>)>{
    if file_sha(p)?!=ARTIFACT{return Err("role memory artifact fingerprint mismatch".into())}
    let mut root:Value=serde_json::from_slice(&fs::read(p)?)?;check_source(&root)?;
    let fields=root.as_object_mut().ok_or("role memory root")?;
    let mut families=BTreeMap::new();let mut rows=BTreeMap::new();
    for (f,n) in FAMILIES{
        let r=fields.remove(f).ok_or("missing role memory family")?;
        let r=r.as_array().ok_or("role memory family array")?.clone();
        families.insert(f,family_check(&r,f,n)?);rows.insert(f.to_owned(),r);
    }
    root["family_inventory"]=json!(families);root["artifact_sha256"]=json!(ARTIFACT);
    root["asserted_world_facts"]=json!(0);root["role_semantics"]=json!("PropBank roleset-specific arguments, not universal agent/theme mapping");
    Ok((root,rows))
}
fn cold(path:&Path)->Res<(GrafeoDB,Value)>{
    if file_sha(&path.join("PB-LICENSE.txt"))?!=LIC{return Err("role annotation license mismatch".into())}
    let db=GrafeoDB::open_read_only(path.join("roles.grafeo"))?;
    let root={
        let s=db.session();let roots=s.execute("MATCH (n:A7RoleSource) RETURN n.payload")?.into_rows();
        if roots.len()!=1{return Err("role source count".into())}
        let root:Value=serde_json::from_str(roots[0][0].as_str().ok_or("role source payload")?)?;check_source(&root)?;
        if root["artifact_sha256"]!=ARTIFACT{return Err("role canonical artifact mismatch".into())}
        let mut records:BTreeMap<String,BTreeMap<usize,Value>>=BTreeMap::new();
        for r in s.execute("MATCH (n:A7RoleSource)-[:HAS_ROLE_EVIDENCE]->(p:A7RoleRecord) RETURN p.family,p.ordinal,p.lemma,p.payload")?.into_rows(){
            let family=r[0].as_str().ok_or("role family")?;
            if !FAMILIES.iter().any(|(f,_)|*f==family){return Err("unexpected role family".into())}
            let i:usize=r[1].as_int64().ok_or("role ordinal")?.try_into()?;
            let v:Value=serde_json::from_str(r[3].as_str().ok_or("role record")?)?;
            let lemma=v[0]["lemma"].as_str().ok_or("role lemma")?.to_lowercase();
            if r[2].as_str()!=Some(lemma.as_str())||records.entry(family.into()).or_default().insert(i,v).is_some(){return Err("role graph index mismatch".into())}
        }
        let count=s.execute("MATCH (p:A7RoleRecord) RETURN count(p)")?.into_rows();
        if count[0][0].as_int64()!=Some(11624){return Err("unlinked or missing role evidence".into())}
        for (f,n) in FAMILIES{
            let r=records.remove(f).ok_or("missing family")?;
            if r.len()!=n||r.keys().copied().ne(0..n){return Err("role graph ordinal mismatch".into())}
            let v:Vec<_>=r.into_values().collect();
            if family_check(&v,f,n)?!=root["family_inventory"][f]{return Err("role evidence digest mismatch".into())}
        }
        root
    };Ok((db,root))
}
pub(super) struct RolePriorCache{metadata:Value,rows:BTreeMap<String,Vec<Value>>,file:(u64,std::time::SystemTime)}
fn signature(p:&Path)->Res<(u64,std::time::SystemTime)>{let m=fs::metadata(p)?;Ok((m.len(),m.modified()?))}
impl Store{
    fn role_prior_dir(&self)->PathBuf{let mut p=self.db_path.as_os_str().to_os_string();p.push(".propbank-ewt-roles");PathBuf::from(p)}
    pub fn role_prior_register(&mut self,artifact:&Path,license:&Path)->Res<Value>{
        if file_sha(license)?!=LIC{return Err("role annotation license mismatch".into())}
        let (root,rows)=parse_artifact(artifact)?;let dest=self.role_prior_dir();
        if !dest.exists(){
            let tmp=dest.with_extension(format!("role-build-{}",std::process::id()));fs::create_dir(&tmp)?;
            let build=(||->Res<()>{
                fs::copy(license,tmp.join("PB-LICENSE.txt"))?;
                let db=GrafeoDB::open(tmp.join("roles.grafeo"))?;
                let p=serde_json::to_string(&root)?;
                let sid=db.create_node_with_props(&["A7RoleSource"],[("payload",V::from(p.as_str()))])?;
                for (family,items) in &rows{for (i,r) in items.iter().enumerate(){
                    let row=serde_json::to_string(r)?;let lemma=r[0]["lemma"].as_str().ok_or("role lemma")?.to_lowercase();
                    let n=db.create_node_with_props(&["A7RoleRecord"],[("family",V::from(family.as_str())),("ordinal",V::from(i as i64)),("lemma",V::from(lemma.as_str())),("payload",V::from(row.as_str()))])?;
                    db.create_edge(sid,n,"HAS_ROLE_EVIDENCE")?;
                }}
                db.close()?;let (read,actual)=cold(&tmp)?;drop(read);
                if actual!=root{return Err("cold role prior mismatch".into())}
                fs::rename(&tmp,&dest)?;Ok(())
            })();
            if build.is_err(){let _=fs::remove_dir_all(&tmp);}build?;
        }
        let (db,actual)=cold(&dest)?;drop(db);
        if root!=actual{return Err("existing role graph different artifact".into())}
        let metadata=json!({"prior":root,"physical_sha256":file_sha(&dest.join("roles.grafeo"))?,"license_sha256":LIC,"world_commitment":false});
        let mut b=Book::new();b.insert(KEY.into(),rec("IdeaRoleSourcePrior",metadata.clone(),&[]));
        let n=self.append(b)?;Ok(json!({"inserted":n,"verified":true,"metadata":metadata}))
    }
    fn role_prior_graph(&self)->Res<Option<(GrafeoDB,Value)>>{
        let Some(r)=self.book.get(KEY)else{return Ok(None)};let p=self.role_prior_dir();
        if r.kind!="IdeaRoleSourcePrior"||r.value["license_sha256"]!=LIC||r.value["physical_sha256"]!=file_sha(&p.join("roles.grafeo"))?{return Err("role registered fingerprint mismatch".into())}
        let (db,root)=cold(&p)?;if root!=r.value["prior"]{return Err("role registered metadata mismatch".into())}
        Ok(Some((db,root)))
    }
    fn role_prior_memory(&self)->Res<Option<&RolePriorCache>>{
        if !self.book.contains_key(KEY){return Ok(None)}
        let graph=self.role_prior_dir().join("roles.grafeo");
        if self.role_prior_cache.get().is_none(){
            let Some((db,metadata))=self.role_prior_graph()? else{return Ok(None)};
            let mut rows=BTreeMap::<String,Vec<Value>>::new();
            for row in db.session().execute("MATCH (n:A7RoleSource)-[:HAS_ROLE_EVIDENCE]->(p:A7RoleRecord) RETURN p.family,p.ordinal,p.lemma,p.payload")?.into_rows(){
                let family=row[0].as_str().ok_or("role family")?;
                let ordinal=row[1].as_int64().ok_or("role ordinal")?;
                let lemma=row[2].as_str().ok_or("role lemma")?;
                let p:Value=serde_json::from_str(row[3].as_str().ok_or("role payload")?)?;
                rows.entry(lemma.into()).or_default().push(json!({"family":family,"ordinal":ordinal,"record":p[0],"support":p[1]}));
            }
            if rows.values().map(Vec::len).sum::<usize>()!=11624{return Err("role cache record count mismatch".into())}
            for v in rows.values_mut(){v.sort_by(|a,b|a["family"].as_str().cmp(&b["family"].as_str()).then(a["ordinal"].as_i64().cmp(&b["ordinal"].as_i64())))}
            drop(db);
            let _=self.role_prior_cache.set(RolePriorCache{metadata,rows,file:signature(&graph)?});
        }
        let c=self.role_prior_cache.get().ok_or("role cache missing")?;
        if c.file!=signature(&graph)?{return Err("role prior graph changed during open Store".into())}
        Ok(Some(c))
    }
    /// Full evidence is for internal constrained frame decoding only. Public
    /// probes below expose compact counts/fingerprints without raw source IDs.
    pub(super) fn role_prior_records_for(&self,lemmas:&BTreeSet<String>)->Res<Vec<Value>>{
        let Some(c)=self.role_prior_memory()?else{return Ok(vec![])};
        if lemmas.len()>128{return Err("role lemma budget".into())}
        let mut out=vec![];
        let lower:BTreeSet<_>=lemmas.iter().map(|x|x.to_lowercase()).collect();
        for l in lower{if let Some(r)=c.rows.get(&l){out.extend(r.clone())}}
        Ok(out)
    }
    pub fn role_prior_summary(&self)->Res<Value>{Ok(match self.role_prior_memory()?{Some(c)=>json!({"status":"registered_role_prior","metadata":c.metadata,"world_commitment":false}),None=>json!({"status":"not_registered","world_commitment":false})})}
    pub fn role_prior_probe(&self,lemma:&str)->Res<Value>{
        if lemma.is_empty()||lemma.len()>128{return Err("invalid lemma".into())}
        let Some(c)=self.role_prior_memory()?else{return Ok(json!({"status":"not_registered","world_commitment":false}))};
        let lower=lemma.to_lowercase();let mut fam=BTreeMap::<String,Vec<(i64,Value)>>::new();
        if let Some(rows)=c.rows.get(&lower){for row in rows{
            let family=row["family"].as_str().ok_or("role family")?;let ordinal=row["ordinal"].as_i64().ok_or("role ordinal")?;
            let support=&row["support"];
            fam.entry(family.into()).or_default().push((ordinal,json!({"ordinal":ordinal,"record":row["record"],"occurrences":support["occurrences"],"support_documents":support["documents"].as_array().map(Vec::len),"support_sentences":support["sentences"].as_array().map(Vec::len),"source":KEY,"evidence_digest":sha(support)?})));
        }}
        let rows=fam.into_iter().map(|(f,mut v)|{v.sort_by_key(|x|x.0);(f,v.into_iter().map(|x|x.1).collect::<Vec<_>>())}).collect::<BTreeMap<_,_>>();
        Ok(json!({"status":"role_candidates","lemma":lemma,"families":rows,"selected_roleset":null,"selected_role_mapping":null,"world_commitment":false,"note":"All complete frame and partial role candidates remain separate; no generic agent/theme mapping is inferred."}))
    }
}
