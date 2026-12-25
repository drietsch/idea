//! EWT lexical/morphology evidence in an immutable Grafeo companion.
//! It provides candidates, never a choice of meaning or an entity fact.
use super::{Book,Res,Store,rec,lexicon_model as model};
use grafeo::{GrafeoDB,Value as V};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{collections::BTreeMap,fs,path::{Path,PathBuf}};

const KEY:&str="source:ewt-lexicon-a7b";
const ARTIFACT:&str="e0609918743f9bfa7ef50a0e45afa95cd59290fa74d6ea9ec34df8b98cd4d199";
const PUBLIC_ARTIFACT:&str="560ac91b5f138ead2c4d9c1b9f872f750a12afb632fec39617b342092f9e880e";
const LICENSE:&str="b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7";
const FAMILIES:[(&str,usize);3]=[("entries",24570),("wrappers",632),("enhanced_only",31)];
const PUBLIC_FAMILIES:[(&str,usize);3]=[("entries",24066),("wrappers",632),("enhanced_only",31)];
fn variant(schema:&str)->Res<(&'static str,[(&'static str,usize);3])>{match schema{"idea-a7-ewt-lexical-prior-v1"=>Ok((ARTIFACT,FAMILIES)),model::PUBLIC_SCHEMA=>Ok((PUBLIC_ARTIFACT,PUBLIC_FAMILIES)),_=>Err("unrecognized lexical schema".into())}}
fn file_sha(p:&Path)->Res<String>{Ok(format!("{:x}",Sha256::digest(fs::read(p)?)))}
fn canonical_sha(m:&model::Memory)->Res<String>{Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(m)?)))}
fn as_parts(m:&model::Memory)->Res<(Value,BTreeMap<String,Vec<Value>>)>{
    let mut root=serde_json::to_value(m)?;
    let (digest,families)=variant(root["schema"].as_str().ok_or("lexical schema")?)?;
    if canonical_sha(m)?!=digest{return Err("lexical artifact mismatches approved variant".into())}
    let fields=root.as_object_mut().ok_or("lexical source object")?;
    let mut items=BTreeMap::new();
    for (name,n) in families {
        let v=fields.remove(name).ok_or("missing lexical evidence family")?;
        let rows=v.as_array().ok_or("lexical family array")?.clone();
        if rows.len()!=n {return Err(format!("wrong lexical inventory: {name}").into())}
        items.insert(name.to_owned(),rows);
    }
    Ok((root,items))
}
fn cold(path:&Path)->Res<(model::Memory,Value)>{
    if file_sha(&path.join("EWT-LICENSE.txt"))?!=LICENSE{return Err("EWT lexical license mismatch".into())}
    let db=GrafeoDB::open_read_only(path.join("lexicon.grafeo"))?;
    let (memory,metadata)={
        let s=db.session();
        let roots=s.execute("MATCH (n:A7LexicalSource) RETURN n.payload")?.into_rows();
        if roots.len()!=1{return Err("lexical source count mismatch".into())}
        let mut root:Value=serde_json::from_str(roots[0][0].as_str().ok_or("lexical source payload")?)?;
        let (digest,families)=variant(root["schema"].as_str().ok_or("lexical schema")?)?;
        let mut records:BTreeMap<String,BTreeMap<usize,Value>>=BTreeMap::new();
        for row in s.execute("MATCH (n:A7LexicalSource)-[:HAS_READING]->(p:A7LexicalReading) RETURN p.family,p.ordinal,p.form,p.payload")?.into_rows(){
            let family=row[0].as_str().ok_or("lexical family")?;
            if !FAMILIES.iter().any(|(f,_)|*f==family){return Err("unexpected lexical family".into())}
            let idx:usize=row[1].as_int64().ok_or("lexical ordinal")?.try_into()?;
            let payload:Value=serde_json::from_str(row[3].as_str().ok_or("lexical payload")?)?;
            if row[2].as_str()!=payload["form"].as_str()||records.entry(family.into()).or_default().insert(idx,payload).is_some(){return Err("inconsistent lexical graph record".into())}
        }
        let count=s.execute("MATCH (p:A7LexicalReading) RETURN count(p)")?.into_rows();
        if count[0][0].as_int64()!=Some(records.values().map(|x|x.len() as i64).sum()){return Err("unlinked lexical record".into())}
        for (f,n) in families{
            let r=records.remove(f).unwrap_or_default();
            if r.keys().copied().ne(0..r.len()) || r.len()!=n{return Err("lexical graph ordinal mismatch".into())}
            root[f]=json!(r.into_values().collect::<Vec<_>>());
        }
        let m:model::Memory=serde_json::from_value(root)?;
        if canonical_sha(&m)?!=digest{return Err("lexical canonical reconstruction mismatch".into())}
        if digest==PUBLIC_ARTIFACT&&model::public_filtered(&m)!=m{return Err("public lexical filter not idempotent".into())}
        let mut meta=model::summary(&m,digest);
        if digest==PUBLIC_ARTIFACT{meta["public_release_filtered"]=json!(true);meta["original_artifact_sha256"]=json!(ARTIFACT);}
        meta["source_key"]=json!(KEY);meta["world_commitment"]=json!(false);
        (m,meta)
    };
    drop(db);Ok((memory,metadata))
}
pub(super) struct LexicalCache { memory:model::Memory, metadata:Value, file:(u64,std::time::SystemTime) }
fn signature(p:&Path)->Res<(u64,std::time::SystemTime)>{let m=fs::metadata(p)?;Ok((m.len(),m.modified()?))}
impl Store{
    fn ewt_lexicon_dir(&self)->PathBuf{let mut p=self.db_path.as_os_str().to_os_string();p.push(".ewt-lexicon");PathBuf::from(p)}
    pub fn ewt_lexicon_register(&mut self,artifact:&Path,license:&Path)->Res<Value>{
        if file_sha(license)?!=LICENSE{return Err("EWT lexical license mismatch".into())}
        let digest=file_sha(artifact)?;
        if digest!=ARTIFACT&&digest!=PUBLIC_ARTIFACT{return Err("lexical prior fingerprint not an approved variant".into())}
        let (m,_)=model::cold(artifact,Some(&digest))?;
        let (root,items)=as_parts(&m)?;
        let dest=self.ewt_lexicon_dir();
        if !dest.exists(){
            let tmp=dest.with_extension(format!("ewt-lexical-build-{}",std::process::id()));fs::create_dir(&tmp)?;
            let build=(||->Res<()>{
                fs::copy(license,tmp.join("EWT-LICENSE.txt"))?;
                let db=GrafeoDB::open(tmp.join("lexicon.grafeo"))?;
                let p=serde_json::to_string(&root)?;
                let sid=db.create_node_with_props(&["A7LexicalSource"],[("payload",V::from(p.as_str()))])?;
                for (family,rows) in &items{
                    for (i,p) in rows.iter().enumerate(){
                        let payload=serde_json::to_string(p)?;
                        let form=p["form"].as_str().ok_or("lexical form")?;
                        let n=db.create_node_with_props(&["A7LexicalReading"],[("ordinal",V::from(i as i64)),("family",V::from(family.as_str())),("form",V::from(form)),("payload",V::from(payload.as_str()))])?;
                        db.create_edge(sid,n,"HAS_READING")?;
                    }
                }
                db.close()?;
                cold(&tmp)?;fs::rename(&tmp,&dest)?;Ok(())
            })();
            if build.is_err(){let _=fs::remove_dir_all(&tmp);}build?;
        }
        let (_,metadata)=cold(&dest)?;
        if metadata["canonical_sha256"]!=digest{return Err("existing lexical graph does not match requested variant".into())}
        let value=json!({"prior":metadata,"physical_sha256":file_sha(&dest.join("lexicon.grafeo"))?,"license_sha256":LICENSE,"world_commitment":false});
        let mut b=Book::new();b.insert(KEY.into(),rec("IdeaLexicalSourcePrior",value.clone(),&[]));
        let n=self.append(b)?;Ok(json!({"inserted":n,"verified":true,"metadata":value}))
    }
    fn ewt_lexicon_memory(&self)->Res<Option<&LexicalCache>>{
        let Some(r)=self.book.get(KEY)else{return Ok(None)};
        let p=self.ewt_lexicon_dir();let graph=p.join("lexicon.grafeo");
        if self.ewt_lexicon_cache.get().is_none(){
            if r.kind!="IdeaLexicalSourcePrior"||r.value["license_sha256"]!=LICENSE||r.value["physical_sha256"]!=file_sha(&graph)?{return Err("lexical prior fingerprint mismatch".into())}
            let (memory,metadata)=cold(&p)?;
            if metadata!=r.value["prior"]{return Err("lexical prior metadata mismatch".into())}
            let _=self.ewt_lexicon_cache.set(LexicalCache{memory,metadata,file:signature(&graph)?});
        }
        let cache=self.ewt_lexicon_cache.get().ok_or("lexical cache missing")?;
        if cache.file!=signature(&graph)?{return Err("lexical graph changed during open Store".into())}
        Ok(Some(cache))
    }
    pub fn ewt_lexicon_export_public_artifact(&self,out:&Path)->Res<Value>{
        let Some(cache)=self.ewt_lexicon_memory()?else{return Err("lexical prior not registered".into())};
        let m=model::public_filtered(&cache.memory);
        let b=serde_json::to_vec(&m)?;let d=canonical_sha(&m)?;
        use std::io::Write;
        let mut f=fs::OpenOptions::new().create_new(true).write(true).open(out)?;
        f.write_all(&b)?;f.sync_all()?;
        Ok(json!({"public_artifact_sha256":d,"original_metadata":cache.metadata,"public_metadata":model::summary(&m,&d),"world_commitment":false}))
    }
    pub fn ewt_lexicon_summary(&self)->Res<Value>{
        Ok(match self.ewt_lexicon_memory()?{Some(cache)=>json!({"status":"registered_lexical_prior","metadata":cache.metadata,"world_commitment":false}),None=>json!({"status":"not_registered","world_commitment":false})})
    }
    /// Exact basic plural noun records from the existing verified immutable
    /// EWT companion. This accessor adds no lexical reading or world fact.
    pub(super) fn ewt_noun_plural_evidence(&self)->Res<Option<(Value,Vec<Value>)>>{
        let Some(cache)=self.ewt_lexicon_memory()?else{return Ok(None)};
        Ok(Some((cache.metadata.clone(),model::noun_plural_evidence(&cache.memory)?)))
    }
    pub fn ewt_lexicon_lookup(&self,text:&str)->Res<Value>{
        if text.len()>8192{return Err("lexical input too long".into())}
        let Some(cache)=self.ewt_lexicon_memory()?else{return Ok(json!({"status":"not_registered","world_commitment":false}))};
        let mut result=model::lookup(&cache.memory,text);
        result["status"]=json!("lexical_proposals");result["source_key"]=json!(KEY);result["source_artifact_sha256"]=cache.metadata["canonical_sha256"].clone();result["world_commitment"]=json!(false);
        Ok(result)
    }
}
