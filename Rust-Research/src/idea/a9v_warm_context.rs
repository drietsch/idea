//! Strict-current A9u contextual composer service. Its cached objects are
//! validated evidence catalogues, never question results or syntax decisions.
//! The existing A9t complete dependency capture is shared unchanged.
use super::{Res,Store,sha,a9r_catalog::FragmentCatalog,a9t_wrapper::WrapperCatalog,a9t_star::StarCatalog,
    a9u_application::a9u_compose_loaded,a9t_warm_catalog::{capture,require,Pins}};
use serde_json::{Value,json};
use std::{fs,path::{Path,PathBuf}};
#[cfg(unix)]use std::os::unix::fs::MetadataExt;

const MAX_APP_RECEIPT_BYTES:usize=3*1024*1024;
fn seal(mut value:Value)->Res<Value>{value["receipt_sha256"]=json!(sha(&value)?);Ok(value)}
fn lock_path(path:&Path)->PathBuf{let mut p=path.as_os_str().to_os_string();p.push(".idea.lock");p.into()}
fn lock_matches(store:&Store,pins:&Pins,path:&Path)->Res<bool>{
    #[cfg(unix)]{
        let meta=store._write_lock.metadata()?;
        Ok(pins.get(&lock_path(path)).is_some_and(|p|p.identity.dev==meta.dev()&&p.identity.ino==meta.ino()))
    }
    #[cfg(not(unix))]{let _=(store,pins,path);Ok(false)}
}

/// Owns the cooperative read-only Store lock and validated A9u catalogue set.
pub struct A9vWarmContext{
    store:Store,catalog:FragmentCatalog,index_integrity:Value,wrapper:WrapperCatalog,stars:StarCatalog,
    pins:Pins,generation:String,manifest_sha:String,invalidated:bool,
}
impl A9vWarmContext{
    pub fn open(path:&Path)->Res<Self>{
        require(cfg!(unix),"A9v strict-current descriptor checks unavailable")?;
        require(fs::symlink_metadata(path)?.file_type().is_file(),"A9v database must already be a regular file")?;
        let path=fs::canonicalize(path)?;
        let lock=lock_path(&path);
        let mut before=capture(&path)?;
        let store=Store::open_read_only_locked(&path)?;
        let mut after=capture(&path)?;
        require(lock_matches(&store,&after,&path)?,"A9v lock descriptor changed")?;
        if !before.contains_key(&lock){after.remove(&lock);}
        require(before==after,"A9v Store open altered dependency generation")?;
        before=capture(&path)?;
        let (catalog,index_integrity)=store.a9s_catalog_load_with_evidence()?.ok_or("A9v requires registered validated A9s index")?;
        let wrapper=store.a9t_wrapper_load()?.ok_or("A9v requires registered validated wrapper catalogue")?;
        let stars=store.a9t_star_load()?.ok_or("A9v requires registered validated contextual star catalogue")?;
        require(store.ewt_lexicon_summary()?["status"]=="registered_lexical_prior","A9v lexical source not registered")?;
        require(store.lexical_db()?.is_some(),"A9v WordNet source not registered")?;
        let current=capture(&path)?;
        require(current==before&&lock_matches(&store,&current,&path)?,"A9v generation changed during validation")?;
        let mut entropy=[0u8;32];getrandom::fill(&mut entropy).map_err(|e|format!("A9v generation entropy: {e}"))?;
        let manifest_sha=sha(&before)?;
        let generation=sha(&("idea-a9v-context-generation-v1",&manifest_sha,&index_integrity,&wrapper,&stars.catalog_sha256,entropy))?;
        Ok(Self{store,catalog,index_integrity,wrapper,stars,pins:before,generation,manifest_sha,invalidated:false})
    }

    fn check(&mut self)->Res<()>{
        if self.invalidated{return Err("A9v invalidated generation; restart explicitly".into())}
        let path=&self.store.db_path;
        let current=capture(path).and_then(|p|Ok(p==self.pins&&lock_matches(&self.store,&p,path)?));
        if matches!(current,Ok(true)){return Ok(())}
        self.invalidated=true;
        Err("A9v current dependency bytes, mode, identity or inventory changed; generation invalidated".into())
    }

    fn evidence(&self)->Value{
        json!({"schema":"idea-a9v-context-serving-evidence-v1","generation_sha256":self.generation,
            "dependency_manifest_sha256":self.manifest_sha,"mode":"strict-current",
            "current_dependency_byte_hashes_verified_before_and_after":true,
            "current_source_byte_hashes_verified_this_request":true,
            "continuous_disk_authentication_claimed":false,"protected_immutability_claimed":false,
            "typed_index_integrity_replayed_at_generation_creation":true,
            "typed_index_integrity_replayed_this_request":false,
            "wrapper_and_star_catalogue_validated_at_generation_creation":true,
            "wrapper_and_star_catalogue_replayed_this_request":false,
            "historical_full_source_reaggregation_receipt_bound":true,
            "full_source_witness_reaggregation_performed_this_load":false,
            "source_registry_bound":true,"graph_identity_bound":true,
            "lexical_prior_and_wordnet_verified_at_generation_creation":true,
            "contextual_star_catalogue_sha256":self.stars.catalog_sha256,
            "contextual_star_body_count":self.stars.entries.len(),
            "private_dependency_count":self.pins.values().filter(|p|p.kind=="file").count(),
            "query_outcome_cache_used":false,"human_semantics_acquired":false,"world_commitment":false})
    }

    /// The status path checks the same byte inventory as each proposal.
    pub fn status(&mut self)->Res<Value>{
        self.check()?;self.check()?;
        seal(json!({"schema":"idea-a9v-context-status-v1","status":"ready_strict_current",
            "catalogue_generation_validation":self.index_integrity,"serving_evidence":self.evidence()}))
    }

    fn receipt(&self,text:&str)->Res<Value>{
        let core=a9u_compose_loaded(&self.store,text,&self.catalog,&self.index_integrity,&self.wrapper,&self.stars)?;
        let v=json!({"schema":"idea-a9v-context-generation-receipt-v1","serving_evidence":self.evidence(),
            "core_proof_sha256":sha(&core)?,"core":core,
            "core_provenance":"A9u_exact_core_with_generation_creation_catalogue_validation",
            "independent_checker_executed_this_request":true,"human_semantics_acquired":false,"world_commitment":false});
        let sealed=seal(v)?;
        // An oversized envelope refuses rather than dropping fields from an
        // exact cold receipt, or permitting an incomplete semantic claim.
        require(serde_json::to_vec(&sealed)?.len()<=MAX_APP_RECEIPT_BYTES,"A9v context serving receipt byte limit")?;
        Ok(sealed)
    }

    pub fn propose(&mut self,text:&str)->Res<Value>{
        self.check()?;
        let result=self.receipt(text);
        // Even a failed parser response requires end-of-request byte checks.
        self.check()?;
        result
    }

    pub fn replay(&mut self,text:&str,receipt:Value)->Res<Value>{
        self.check()?;
        let result=(||->Res<Value>{
            require(receipt["serving_evidence"]["generation_sha256"]==self.generation,"A9v receipt belongs to a different generation")?;
            let current=self.receipt(text)?;
            require(current==receipt,"A9v exact contextual serving receipt mismatch")?;
            Ok(json!({"schema":"idea-a9v-context-replay-v1","status":"verified_exact_current_generation_receipt",
                "receipt_sha256":current["receipt_sha256"],"serving_evidence":self.evidence(),
                "independent_checker_executed_this_request":true,
                "human_semantics_acquired":false,"world_commitment":false}))
        })();
        // Stale or tampered replay requests are checked before and after too.
        self.check()?;
        result
    }

    pub fn close(self)->Res<()>{self.store.close()}
}
