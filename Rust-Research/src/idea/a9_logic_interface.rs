//! Application boundary for read-only English-to-logic proposals.
//! A compiler candidate is not a world fact. Only a caller's explicit
//! controlled-literal contract permits a conditional formal calculation.
use super::{Res, Store};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EnglishLogicRequest {
    premises: Vec<String>,
    conclusion: String,
    #[serde(default = "default_mode")]
    mode: String,
}
fn default_mode() -> String { "propose_only".into() }

fn read_request(request: Value) -> Res<EnglishLogicRequest> {
    let v: EnglishLogicRequest = serde_json::from_value(request)?;
    if v.mode != "propose_only" && v.mode != "controlled_literal_v1" {
        return Err("unsupported logic mode; choose propose_only or controlled_literal_v1".into());
    }
    if v.premises.len() > 16 || v.conclusion.trim().is_empty() ||
       v.conclusion.len() > 2048 || v.premises.iter().any(|s| s.trim().is_empty() || s.len() > 2048) {
        return Err("invalid or resource-limited raw logic document".into());
    }
    let bytes = v.conclusion.len() + v.premises.iter().map(String::len).sum::<usize>();
    if bytes > 8192 { return Err("raw logic document exceeds byte limit".into()); }
    Ok(v)
}

fn response(mode: &str, status: &str, compile: Value, formal: Option<Value>) -> Value {
    let formal_status = formal.as_ref().and_then(|v| v["formal_status"].as_str()).map(str::to_owned);
    json!({
        "schema":"idea-a9e-english-inference-v1",
        "mode":mode,
        "status":status,
        "formal_status":formal_status,
        "compilation":compile,
        "formal_result":formal,
        "world_commitment":false,
        "asserted_world_fact":false,
        "raw_text_persisted":false,
        "complete_english_understanding":false,
        "assumption_contract":{
            "premises_are_hypothetical_assumptions":true,
            "repeated_admitted_lemma_symbols_coread_only_in_this_document":mode=="controlled_literal_v1",
            "lexical_sense_truth_not_established":true,
            "independent_proof_checks_formal_formula_only":true,
            "message":"Formal status, when present, is conditional on the supplied premises and admitted literal interpretation. It is not a real-world claim or proof that the raw English parse is correct."
        }
    })
}

impl Store {
    pub fn a9e_logic_propose(&self, sentence: &str) -> Res<Value> {
        self.a9e_logic_infer(json!({"premises":[],"conclusion":sentence,"mode":"propose_only"}))
    }
    pub fn a9e_logic_infer(&self, request: Value) -> Res<Value> {
        let v = read_request(request)?;
        let c = self.a9e_logic_compile_english(v.premises, &v.conclusion)?;
        if c["status"] != "conditional_typed_candidate" || c.get("typed_request").is_none_or(Value::is_null) {
            return Ok(response(&v.mode,"abstain",c,None));
        }
        if v.mode == "propose_only" {
            return Ok(response(&v.mode,"proposed_only",c,None));
        }
        let typed = c["typed_request"].clone();
        let formal = self.a9e_logic_check_typed(typed)?;
        // Do not turn a model-resource failure or unsupported formal input
        // into a conclusion about the original text.
        let status = match formal["formal_status"].as_str() {
            Some("entailed") => "conditional_entailed",
            Some("refuted") => "conditional_refuted",
            Some("underdetermined") => "conditional_underdetermined",
            Some("inconsistent_premises") => "conditional_inconsistent_premises",
            Some("unknown_resource_limit") => "unknown_resource_limit",
            _ => "abstain",
        };
        Ok(response(&v.mode,status,c,Some(formal)))
    }
    /// Rebuild the compiler candidate independently from the same raw source
    /// and current approved priors, then run the independent formal checker.
    /// This checks exact replay, not semantic correctness of the English.
    pub fn a9e_logic_verify_english(&self, request: Value, prior: Value) -> Res<Value> {
        let v = read_request(request)?;
        if prior["schema"] != "idea-a9e-english-inference-v1" ||
           prior["mode"] != v.mode || prior["asserted_world_fact"] != false ||
           prior["world_commitment"] != false || prior["raw_text_persisted"] != false {
            return Err("English receipt contract mismatch".into());
        }
        let compile = self.a9e_logic_compile_english(v.premises,&v.conclusion)?;
        if compile != prior["compilation"] {
            return Err("English candidate provenance replay mismatch".into());
        }
        let admitted = compile["status"] == "conditional_typed_candidate" && !compile["typed_request"].is_null();
        let mut formal = Value::Null;
        if admitted && v.mode == "controlled_literal_v1" {
            if prior["formal_result"].is_null(){return Err("missing formal receipt".into())}
            formal = self.a9e_logic_verify(compile["typed_request"].clone(),prior["formal_result"].clone())?;
            if prior["formal_result"]["proof_verification"] != formal["verification"] {
                return Err("formal proof-verification metadata mismatch".into());
            }
            let expected = match prior["formal_result"]["formal_status"].as_str() {
                Some("entailed")=>"conditional_entailed",
                Some("refuted")=>"conditional_refuted",
                Some("underdetermined")=>"conditional_underdetermined",
                Some("inconsistent_premises")=>"conditional_inconsistent_premises",
                Some("unknown_resource_limit")=>"unknown_resource_limit",
                _=>"abstain"
            };
            if prior != response(&v.mode,expected,compile.clone(),Some(prior["formal_result"].clone())){
                return Err("English wrapper status or assumption contract mismatch".into())
            }
        } else {
            if !prior["formal_result"].is_null() || !prior["formal_status"].is_null() {
                return Err("non-admitted/propose-only request cannot contain a formal result".into())
            }
            if prior != response(&v.mode,if admitted {"proposed_only"} else {"abstain"},compile.clone(),None) {
                return Err("English wrapper status or assumption contract mismatch".into())
            }
        }
        Ok(json!({
            "schema":"idea-a9e-english-verification-v1",
            "status":"verified_exact_candidate_replay",
            "compilation_replayed":true,
            "formal_verification":formal,
            "world_commitment":false,
            "semantic_correctness_proven":false,
            "raw_text_persisted":false
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raw_contract_defaults_and_rejects_malformed_modes() {
        let valid = json!({"premises":[],"conclusion":"Controlled proposition."});
        assert_eq!(read_request(valid).unwrap().mode,"propose_only");
        assert!(read_request(json!({"premises":[],"conclusion":"Controlled proposition.","mode":"automatic_truth"})).is_err());
        assert!(read_request(json!({"premises":[],"conclusion":"Controlled proposition.","assume_truth":true})).is_err());
        assert!(read_request(json!({"premises":[""],"conclusion":"Controlled proposition."})).is_err());
    }
}
