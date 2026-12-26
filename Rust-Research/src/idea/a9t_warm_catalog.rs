//! Strict-current local read-only generation. No protected-mode claims. All
//! source/index/lexical/graph bytes are hashed both before and after each
//! request. In-memory catalogue validated by unchanged A9s at generation
//! creation; the A9s composer and independent checker run for each proposal.
use super::{Res,Store,sha,a9r_catalog::FragmentCatalog,a9s_compose::{compose_finite,ComposeLimits},a9s_verify::verify_finite};
use serde::Serialize;
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{collections::BTreeMap,fs::{self,File},io::Read,path::{Path,PathBuf}};
#[cfg(unix)]use std::os::unix::fs::MetadataExt;

const MAX_FILE_BYTES:u64=512*1024*1024;
const MAX_TOTAL_BYTES:u64=1024*1024*1024;
const MAX_FILES:usize=256;
const MAX_DEPTH:usize=4;
const MAX_APP_RECEIPT_BYTES:usize=3*1024*1024;
pub(super) fn require(c:bool,e:&str)->Res<()>{if c{Ok(())}else{Err(e.into())}}
fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn seal(mut value:Value)->Res<Value>{value["receipt_sha256"]=json!(sha(&value)?);Ok(value)}
fn base(text:&str,status:&str)->Value{json!({"schema":"idea-a9s-app-syntax-receipt-v1","status":status,"source_sha256":raw_sha(text),"syntax_candidate_admitted":false,"human_parse_attested":false,"human_semantics_acquired":false,"scope_verified":false,"world_commitment":false,"measurement_written":false,"classic_weights":false,"lexical_semantic_equivalence_claimed":false,"cached_index_full_source_witness_reaggregation_this_load":false})}

#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
pub(super) struct Identity{pub(super) dev:u64,pub(super) ino:u64,mode:u32,uid:u32,gid:u32,pub(super) len:u64,mtime:i64,mtime_ns:i64,ctime:i64,ctime_ns:i64}
#[cfg(unix)]
fn identity(m:&fs::Metadata)->Identity{Identity{dev:m.dev(),ino:m.ino(),mode:m.mode(),uid:m.uid(),gid:m.gid(),len:m.len(),mtime:m.mtime(),mtime_ns:m.mtime_nsec(),ctime:m.ctime(),ctime_ns:m.ctime_nsec()}}
#[cfg(not(unix))]
fn identity(_m:&fs::Metadata)->Identity{unreachable!("strict-current service requires Unix descriptor identity")}
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
pub(super) struct Pin{pub(super) identity:Identity,pub(super) kind:&'static str,sha256:Option<String>}
pub(super) type Pins=BTreeMap<PathBuf,Pin>;
fn file_pin(path:&Path,meta:&fs::Metadata,total:&mut u64)->Res<Pin>{
    let id=identity(meta);
    require(meta.file_type().is_file()&&meta.len()<=MAX_FILE_BYTES,"A9t nonregular or oversized dependency")?;
    *total=total.checked_add(meta.len()).ok_or("A9t dependency size overflow")?;
    require(*total<=MAX_TOTAL_BYTES,"A9t dependency byte budget")?;
    let mut f=File::open(path)?;
    require(f.metadata()?.file_type().is_file()&&identity(&f.metadata()?)==id,"A9t dependency descriptor mismatch")?;
    let mut h=Sha256::new();let mut b=vec![0u8;1024*1024];let mut n=0u64;
    loop{let k=f.read(&mut b)?;if k==0{break}n+=k as u64;require(n<=id.len,"A9t file grew during hash")?;h.update(&b[..k]);}
    require(n==id.len&&identity(&f.metadata()?)==id&&identity(&fs::symlink_metadata(path)?)==id,"A9t dependency changed during hash")?;
    Ok(Pin{identity:id,kind:"file",sha256:Some(format!("{:x}",h.finalize()))})
}
fn walk(path:&Path,pins:&mut Pins,total:&mut u64,depth:usize,private:bool)->Res<()>{
    require(depth<=MAX_DEPTH&&pins.len()<MAX_FILES,"A9t dependency inventory budget")?;
    let m=fs::symlink_metadata(path)?;
    require(!m.file_type().is_symlink(),"A9t symlink dependency refused")?;
    let id=identity(&m);
    require(!private||id.mode&0o077==0,"A9t private companion mode changed")?;
    if m.is_dir(){
        let mut children=fs::read_dir(path)?.map(|e|Ok(e?.path())).collect::<std::io::Result<Vec<_>>>()?;
        children.sort();require(children.len()<=MAX_FILES,"A9t directory inventory budget")?;
        pins.insert(path.to_owned(),Pin{identity:id.clone(),kind:"directory",sha256:None});
        for p in children{walk(&p,pins,total,depth+1,private)?;}
        require(identity(&fs::symlink_metadata(path)?)==id,"A9t directory changed while hashing")?;
    }else{pins.insert(path.to_owned(),file_pin(path,&m,total)?);}
    Ok(())
}
fn dependency_paths(db:&Path)->Res<Vec<PathBuf>>{
    let parent=db.parent().ok_or("A9t database parent missing")?;
    let name=db.file_name().and_then(|n|n.to_str()).ok_or("A9t database name not UTF8")?;
    let wordnet=db.with_extension("wordnet.grafeo");
    let license=wordnet.with_extension("LICENSE.txt");
    let prefix=format!("{name}.");
    // Conservative closure: main graph and every database-prefixed sibling
    // (including source/index/lock), plus WordNet graph, license and siblings.
    // These are the only filesystem locations reached by the A9s lattice
    // path: EWT prior and A9q WordNet morphology. Extra matching siblings
    // become bound dependency inventory, never ignored.
    let wn_prefix=format!("{}.",wordnet.file_name().and_then(|n|n.to_str()).ok_or("A9t WordNet name")?);
    let mut paths=Vec::new();
    for e in fs::read_dir(parent)?{
        let p=e?.path();let Some(n)=p.file_name().and_then(|s|s.to_str()) else{continue};
        if p==db||p==wordnet||p==license||n.starts_with(&prefix)||n.starts_with(&wn_prefix){paths.push(p);}
    }
    paths.sort();require(paths.contains(&db.to_owned()),"A9t database absent")?;
    Ok(paths)
}
pub(super) fn capture(db:&Path)->Res<Pins>{
    let mut pins=Pins::new();let mut total=0;
    let paths=dependency_paths(db)?;
    let parent=db.parent().ok_or("A9t database parent missing")?;
    let parent_before=fs::symlink_metadata(parent)?;
    require(parent_before.is_dir()&&!parent_before.file_type().is_symlink(),"A9t parent not physical directory")?;
    let mut parent_id=identity(&parent_before);
    // Parent siblings unrelated to graph are outside this closed inventory.
    // Pin parent inode/ownership/mode, not unrelated directory timestamps.
    parent_id.len=0;parent_id.mtime=0;parent_id.mtime_ns=0;parent_id.ctime=0;parent_id.ctime_ns=0;
    pins.insert(parent.to_owned(),Pin{identity:parent_id.clone(),kind:"parent_directory",sha256:None});
    for p in &paths{
        let n=p.file_name().and_then(|n|n.to_str()).ok_or("A9t dependency name")?;
        walk(p,&mut pins,&mut total,0,n.ends_with(".a9r-fragments-private")||n.ends_with(".a9s-fragment-index-private")||n.ends_with(".a9t-wrapper-private")||n.ends_with(".a9t-star-private"))?;
    }
    require(dependency_paths(db)?==paths,"A9t dependency inventory changed during hash")?;
    let mut after=identity(&fs::symlink_metadata(parent)?);
    after.len=0;after.mtime=0;after.mtime_ns=0;after.ctime=0;after.ctime_ns=0;
    require(parent_id==after,"A9t parent identity changed")?;
    // Check stamps again after every stream completes, including directory
    // identities; this is not a continuous-proof claim against transient ABA.
    for(p,pin)in &pins{if pin.kind!="parent_directory"{require(identity(&fs::symlink_metadata(p)?)==pin.identity,"A9t dependency changed across hash interval")?;}}
    Ok(pins)
}

/// Owns the sole cooperative Store lock and immutable typed catalogue.
pub struct A9tGeneration{
    store:Store,catalog:FragmentCatalog,index_integrity:Value,pins:Pins,
    generation:String,manifest_sha:String,invalidated:bool,
}
impl A9tGeneration{
    pub fn open(path:&Path)->Res<Self>{
        require(cfg!(unix),"A9t strict-current descriptor checks unavailable")?;
        require(fs::symlink_metadata(path)?.file_type().is_file(),"A9t database must already be a regular file")?;
        let path=fs::canonicalize(path)?;
        let mut lock=path.as_os_str().to_os_string();lock.push(".idea.lock");let lock=PathBuf::from(lock);
        // Pin original graph bytes before opening. Allow only new cooperative
        // lock creation by Store::open, never graph or companion mutations.
        let mut before=capture(&path)?;
        let store=Store::open_read_only_locked(&path)?;
        let mut after=capture(&path)?;
        #[cfg(unix)]require(after.get(&lock).is_some_and(|p|p.identity.dev==store._write_lock.metadata().map(|m|m.dev()).unwrap_or(u64::MAX)&&p.identity.ino==store._write_lock.metadata().map(|m|m.ino()).unwrap_or(u64::MAX)),"A9t lock descriptor changed")?;
        if !before.contains_key(&lock){after.remove(&lock);}
        require(before==after,"A9t Store open altered dependency generation")?;
        before=capture(&path)?;
        let (catalog,index_integrity)=store.a9s_catalog_load_with_evidence()?.ok_or("A9t requires registered validated A9s catalogue")?;
        // Strict lexical companion verification even at status-only startup.
        require(store.ewt_lexicon_summary()?["status"]=="registered_lexical_prior","A9t lexical source not registered")?;
        require(store.lexical_db()?.is_some(),"A9t WordNet source not registered")?;
        require(capture(&path)?==before,"A9t generation changed during validation")?;
        let mut entropy=[0u8;32];getrandom::fill(&mut entropy).map_err(|e|format!("A9t generation entropy: {e}"))?;
        let manifest_sha=sha(&before)?;let generation=sha(&("idea-a9t-validated-generation-v1",&manifest_sha,&index_integrity,entropy))?;
        Ok(Self{store,catalog,index_integrity,pins:before,generation,manifest_sha,invalidated:false})
    }
    fn check(&mut self)->Res<()>{
        if self.invalidated{return Err("A9t invalidated generation; restart explicitly".into())}
        match capture(&self.store.db_path){
            Ok(p)if p==self.pins=>Ok(()),
            _=>{self.invalidated=true;Err("A9t current dependency bytes, mode, identity or inventory changed; generation invalidated".into())}
        }
    }
    fn evidence(&self)->Value{
        json!({"schema":"idea-a9t-serving-evidence-v1","generation_sha256":self.generation,"dependency_manifest_sha256":self.manifest_sha,
            "mode":"strict-current","current_dependency_byte_hashes_verified_before_and_after":true,
            "current_source_byte_hashes_verified_this_request":true,"continuous_disk_authentication_claimed":false,
            "typed_index_integrity_replayed_at_generation_creation":true,
            "typed_index_integrity_replayed_this_request":false,"full_source_witness_reaggregation_performed_this_load":false,
            "historical_full_source_reaggregation_receipt_bound":true,"source_registry_bound":true,
            "graph_identity_bound":true,"protected_immutability_claimed":false,
            "a9t_wrapper_and_star_catalogue_validated":false,"private_dependency_count":self.pins.values().filter(|p|p.kind=="file").count(),
            "private_dependency_bytes":self.pins.values().filter(|p|p.kind=="file").map(|p|p.identity.len).sum::<u64>(),
            "human_semantics_acquired":false,"world_commitment":false})
    }
    pub fn status(&mut self)->Res<Value>{
        self.check()?;self.check()?;
        seal(json!({"schema":"idea-a9t-catalog-status-v1","status":"ready_strict_current",
            "catalogue_generation_validation":self.index_integrity,"serving_evidence":self.evidence()}))
    }
    fn core(&self,text:&str)->Res<Value>{
        // Match exact A9s core with historical creation evidence; outer
        // A9t receipt explicitly distinguishes it from current typed replay.
        let lattice=self.store.a9s_lexical_lattice(text)?;
        let partition=super::a9s_lattice::a9s_verify_partition(text,&lattice)?;
        let result=compose_finite(&self.catalog,&lattice,text,&ComposeLimits::default())?;
        let independent=verify_finite(&self.catalog,&lattice.source_lattice,&lattice,text,&result)?;
        let parser=serde_json::to_value(&result)?;
        let unique=parser["status"]=="syntax_candidate_requires_independent_verification"&&parser["complete_search"]==true&&parser["candidates"].as_array().is_some_and(|x|x.len()==1)&&
            independent["status"]=="verified_complete_candidate_set"&&independent["candidate_soundness_and_completeness_verified"]==true&&independent["uniqueness_verified_within_bounded_catalogue"]==true&&independent["verified_candidate_count"]==1;
        let status=if unique{"syntax_candidate_requires_attestation"}else if independent["status"]=="verification_resource_abstention"{"abstain_independent_verification_resource_limit"}else if parser["status"]=="syntax_candidate_requires_independent_verification"{"abstain_independent_verification_incomplete"}else{parser["status"].as_str().unwrap_or("abstain_unverified_syntax")};
        let mut v=base(text,status);v["syntax_candidate_admitted"]=json!(unique);v["catalogue_index_integrity"]=self.index_integrity.clone();v["class_partition_verification"]=partition;v["lexical_class_lattice_sha256"]=json!(sha(&lattice)?);v["lexical_class_lattice"]=serde_json::to_value(&lattice)?;v["parser"]=parser;v["independent_verification"]=independent;
        let size=serde_json::to_vec(&v)?.len();
        if size>MAX_APP_RECEIPT_BYTES{let mut b=base(text,"abstain_application_receipt_limit");b["receipt_byte_limit"]=json!(MAX_APP_RECEIPT_BYTES);b["unsealed_receipt_bytes"]=json!(size);return seal(b)}
        seal(v)
    }
    pub fn propose(&mut self,text:&str)->Res<Value>{
        self.check()?;
        let core=self.core(text);
        // Even a failed parser request may have raced a file mutation.
        self.check()?;
        let core=core?;
        let mut v=json!({"schema":"idea-a9t-validated-generation-receipt-v1","serving_evidence":self.evidence(),
            "core_proof_sha256":sha(&core)?,"core":core,"core_provenance":"A9s_exact_core_with_generation_creation_catalogue_validation",
            "independent_checker_executed_this_request":true,"human_semantics_acquired":false,"world_commitment":false});
        if serde_json::to_vec(&v)?.len()>MAX_APP_RECEIPT_BYTES{
            v=json!({"schema":"idea-a9t-validated-generation-receipt-v1","serving_evidence":self.evidence(),
                "status":"abstain_serving_receipt_limit","source_sha256":raw_sha(text),"syntax_candidate_admitted":false,"human_semantics_acquired":false,"world_commitment":false});
        }
        seal(v)
    }
    pub fn replay(&mut self,text:&str,receipt:Value)->Res<Value>{
        if receipt["serving_evidence"]["generation_sha256"]!=self.generation{return Err("A9t receipt belongs to a different generation".into())}
        let current=self.propose(text)?;
        require(current==receipt,"A9t exact serving receipt mismatch")?;
        Ok(json!({"schema":"idea-a9t-serving-replay-v1","status":"verified_exact_current_generation_receipt",
            "receipt_sha256":current["receipt_sha256"],"serving_evidence":self.evidence(),"human_semantics_acquired":false,"world_commitment":false}))
    }
    pub fn close(self)->Res<()>{self.store.close()}
}
#[cfg(all(test,unix))]
mod tests{
    use super::*;
    fn tmp()->PathBuf{let mut e=[0u8;12];getrandom::fill(&mut e).unwrap();let p=std::env::temp_dir().join(format!("idea-a9t-{}",sha(&e).unwrap()));fs::create_dir(&p).unwrap();p}
    #[test]fn read_only_locked_store_replays_without_graph_writes(){
        let p=tmp();let db=p.join("idea.grafeo");
        let s=Store::open(&db).unwrap();s.close().unwrap();
        let before=capture(&db).unwrap();
        let s=Store::open_read_only_locked(&db).unwrap();
        assert!(Store::open(&db).is_err());
        assert_eq!(before,capture(&db).unwrap());
        s.close().unwrap();
        assert_eq!(before,capture(&db).unwrap());fs::remove_dir_all(p).unwrap();
    }
    #[test]fn exact_bytes_and_membership(){
        let p=tmp();let db=p.join("idea.grafeo");fs::write(&db,b"0000").unwrap();
        let a=capture(&db).unwrap();assert_eq!(a,capture(&db).unwrap());
        fs::write(&db,b"1111").unwrap();assert_ne!(a,capture(&db).unwrap());
        fs::write(p.join("idea.grafeo.extra"),b"x").unwrap();assert_ne!(a,capture(&db).unwrap());
        fs::remove_dir_all(p).unwrap();
    }
    #[test]fn symlink_refused(){
        let p=tmp();let db=p.join("idea.grafeo");fs::write(&db,b"0000").unwrap();
        std::os::unix::fs::symlink(&db,p.join("idea.grafeo.extra")).unwrap();
        assert!(capture(&db).is_err());fs::remove_dir_all(p).unwrap();
    }
    #[test]fn mode_and_inode_refused(){
        use std::os::unix::fs::PermissionsExt;
        let p=tmp();let db=p.join("idea.grafeo");fs::write(&db,b"0000").unwrap();
        let dir=p.join("idea.grafeo.a9s-fragment-index-private");fs::create_dir(&dir).unwrap();fs::set_permissions(&dir,fs::Permissions::from_mode(0o700)).unwrap();
        let f=dir.join("index");fs::write(&f,b"1111").unwrap();fs::set_permissions(&f,fs::Permissions::from_mode(0o600)).unwrap();
        let a=capture(&db).unwrap();fs::set_permissions(&f,fs::Permissions::from_mode(0o644)).unwrap();assert!(capture(&db).is_err());
        fs::remove_file(&f).unwrap();fs::write(&f,b"1111").unwrap();fs::set_permissions(&f,fs::Permissions::from_mode(0o600)).unwrap();
        assert_ne!(a,capture(&db).unwrap());fs::remove_dir_all(p).unwrap();
    }
}
