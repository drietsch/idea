//! A9r application boundary. Syntax is never a semantic or world-state assertion.
//! Every conditional candidate requires complete independent checker confirmation.
use super::{Res,Store,sha,a9r_compose::{compose_finite,ComposeLimits},a9r_verify::verify_finite};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn seal(mut value:Value)->Res<Value>{value["receipt_sha256"]=json!(sha(&value)?);Ok(value)}
const MAX_APP_RECEIPT_BYTES:usize=3*1024*1024;
fn base(text:&str,status:&str)->Value{json!({"schema":"idea-a9r-app-syntax-receipt-v1","status":status,"source_sha256":raw_sha(text),"syntax_candidate_admitted":false,"human_parse_attested":false,"human_semantics_acquired":false,"scope_verified":false,"world_commitment":false,"measurement_written":false,"classic_weights":false})}
impl Store{
    /// Real registered source only. No caller-supplied fragment bodies, gold
    /// tree, labels, score, or proof claims are accepted by this entry point.
    pub fn a9r_compose_propose(&self,text:&str)->Res<Value>{
        let Some(catalog)=self.a9r_catalog_load()? else{return seal(base(text,"abstain_no_registered_fragment_catalog"))};
        let lattice=self.a9r_lexical_lattice(text)?;
        let lexical_verification=self.a9r_lexical_lattice_verify(text,&lattice)?;
        let result=compose_finite(catalog,&lattice,text,&ComposeLimits::default())?;
        let independent=verify_finite(catalog,&lattice,text,&result)?;
        let parser=serde_json::to_value(&result)?;
        let unique=parser["status"]=="syntax_candidate_requires_independent_verification"&&
            parser["complete_search"]==true&&parser["candidates"].as_array().is_some_and(|x|x.len()==1)&&
            independent["status"]=="verified_complete_candidate_set"&&independent["candidate_soundness_and_completeness_verified"]==true&&independent["uniqueness_verified_within_bounded_catalogue"]==true&&independent["verified_candidate_count"]==1;
        let status=if unique{"syntax_candidate_requires_attestation"}else if independent["status"]=="verification_resource_abstention"{"abstain_independent_verification_resource_limit"}else if parser["status"]=="syntax_candidate_requires_independent_verification"{"abstain_independent_verification_incomplete"}else{parser["status"].as_str().unwrap_or("abstain_unverified_syntax")};
        let mut v=base(text,status);v["syntax_candidate_admitted"]=json!(unique);v["lexical_verification"]=lexical_verification;v["lexical_lattice_sha256"]=json!(sha(&lattice)?);v["lexical_lattice"]=serde_json::to_value(&lattice)?;v["parser"]=parser;v["independent_verification"]=independent;
        let size=serde_json::to_vec(&v)?.len();
        if size>MAX_APP_RECEIPT_BYTES { let mut blocked=base(text,"abstain_application_receipt_limit");blocked["receipt_byte_limit"]=json!(MAX_APP_RECEIPT_BYTES);blocked["unsealed_receipt_bytes"]=json!(size);return seal(blocked) }
        seal(v)
    }
    /// Exact cold replay, not an asserted proof supplied by the caller.
    pub fn a9r_compose_replay(&self,text:&str,receipt:Value)->Res<Value>{
        let current=self.a9r_compose_propose(text)?;
        if current!=receipt{return Err("A9r exact current syntax receipt mismatch".into())}
        Ok(json!({"schema":"idea-a9r-app-syntax-replay-v1","status":"verified_exact_current_compositional_receipt","receipt_sha256":current["receipt_sha256"],"proposal_status":current["status"],"syntax_candidate_admitted":current["syntax_candidate_admitted"],"human_parse_attested":false,"human_semantics_acquired":false,"scope_verified":false,"world_commitment":false,"measurement_written":false}))
    }
}
