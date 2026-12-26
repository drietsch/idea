//! A9u propagated wrapper/component syntax candidate over immutable private Store evidence.
//! No caller-selected syntax, source trust flag, weights, or semantic labels.
use super::{Res,Store,sha,a9r_catalog::FragmentCatalog,a9t_wrapper::WrapperCatalog,a9t_star::StarCatalog,a9u_compose::{compose_finite,ComposeLimits},a9u_verify::verify_finite};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn seal(mut value:Value)->Res<Value>{value["receipt_sha256"]=json!(sha(&value)?);Ok(value)}
const MAX_APP_RECEIPT_BYTES:usize=3*1024*1024;
fn base(text:&str,status:&str)->Value{json!({"schema":"idea-a9u-app-syntax-receipt-v1","status":status,"source_sha256":raw_sha(text),"syntax_candidate_admitted":false,"human_parse_attested":false,"human_semantics_acquired":false,"scope_verified":false,"world_commitment":false,"measurement_written":false,"classic_weights":false,"lexical_semantic_equivalence_claimed":false})}
/// Exact cold receipt computation from already validated catalogues. The caller
/// must establish current dependency integrity. This does not cache any
/// question, lexical-lattice, producer, or independent verification result.
pub(super) fn a9u_compose_loaded(store:&Store,text:&str,catalog:&FragmentCatalog,index_integrity:&Value,wrapper:&WrapperCatalog,stars:&StarCatalog)->Res<Value>{
        let lattice=store.a9s_lexical_lattice(text)?;
        let partition=super::a9s_lattice::a9s_verify_partition(text,&lattice)?;
        let result=compose_finite(catalog,&lattice,text,wrapper,stars,&ComposeLimits::default())?;
        let independent=verify_finite(catalog,&lattice.source_lattice,&lattice,text,wrapper,stars,&result)?;
        let parser=serde_json::to_value(&result)?;
        let unique=parser["status"]=="syntax_candidate_requires_independent_verification"&&
            parser["complete_search"]==true&&parser["candidates"].as_array().is_some_and(|x|x.len()==1)&&
            independent["candidate_soundness_and_completeness_verified"]==true&&independent["complete_independent_enumeration"]==true&&
            independent["uniqueness_verified_within_bounded_catalogue"]==true&&independent["syntax_candidate_requires_attestation"]==true&&independent["propagation_trace_soundness_verified"]==true;
        let status=if unique{"syntax_candidate_requires_attestation"}else if parser["status"]=="syntax_candidate_requires_independent_verification"{"abstain_independent_verification_incomplete"}else{parser["status"].as_str().unwrap_or("abstain_unverified_syntax")};
        let mut v=base(text,status);v["syntax_candidate_admitted"]=json!(unique);v["catalogue_index_integrity"]=index_integrity.clone();v["class_partition_verification"]=partition;v["lexical_class_lattice_sha256"]=json!(sha(&lattice)?);v["lexical_class_lattice"]=serde_json::to_value(&lattice)?;v["parser"]=parser;v["independent_verification"]=independent;
        let size=serde_json::to_vec(&v)?.len();if size>MAX_APP_RECEIPT_BYTES{let mut b=base(text,"abstain_application_receipt_limit");b["receipt_byte_limit"]=json!(MAX_APP_RECEIPT_BYTES);b["unsealed_receipt_bytes"]=json!(size);return seal(b)}
        seal(v)
}
impl Store{
    pub fn a9u_compose_propose(&self,text:&str)->Res<Value>{
        let Some((catalog,index_integrity))=self.a9s_catalog_load_with_evidence()? else{return seal(base(text,"abstain_no_registered_validated_fragment_index"))};
        let Some(wrapper)=self.a9t_wrapper_load()? else{return seal(base(text,"abstain_no_registered_wrapper_catalog"))};
        let Some(stars)=self.a9t_star_load()? else{return seal(base(text,"abstain_no_registered_component_star_catalog"))};
        a9u_compose_loaded(self,text,&catalog,&index_integrity,&wrapper,&stars)
    }
    pub fn a9u_compose_replay(&self,text:&str,receipt:Value)->Res<Value>{
        let current=self.a9u_compose_propose(text)?;if current!=receipt{return Err("A9u exact current syntax receipt mismatch".into())}
        Ok(json!({"schema":"idea-a9u-app-syntax-replay-v1","status":"verified_exact_current_compositional_receipt","receipt_sha256":current["receipt_sha256"],"proposal_status":current["status"],"syntax_candidate_admitted":current["syntax_candidate_admitted"],"human_parse_attested":false,"human_semantics_acquired":false,"scope_verified":false,"world_commitment":false,"measurement_written":false,"lexical_semantic_equivalence_claimed":false}))
    }
}
