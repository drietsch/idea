//! Command-line and local JSON-lines interfaces for the reusable IDEA engine.
use research_engine::idea::{Res, Store};
#[path = "../idea/web.rs"]
mod web;
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, BufRead, Write},
    path::{Path, PathBuf},
};
fn read<T: serde::de::DeserializeOwned>(p: &str) -> Res<T> {
    Ok(serde_json::from_slice(&fs::read(p)?)?)
}
const USAGE: &str = "idea DB verbnet-prior-register ARTIFACT LICENSE AUDIT|verbnet-prior-summary|verbnet-prior-lookup ASCII_LEMMA|verbnet-prior-lookup-hash HASH|verbnet-prior-verify HASH RECEIPT_JSON|verbnet-prior-audit|a12-raw-serve|a12-role-serve|a12-finite-serve|a12-finite-eval REQUEST_JSON|a12-finite-verify REQUEST_JSON RECEIPT_JSON|dialogue-intent-propose REQUEST_JSON|dialogue-intent-verify REQUEST_JSON RECEIPT_JSON|a16-frame-store REQUEST_JSON|a16-frame-acquisition REQUEST_JSON|a16-frame-relative-propose REQUEST_JSON|a16-frame-relative-verify REQUEST_JSON RECEIPT_JSON|a15-relative-propose PASSAGE QUESTION|a15-relative-verify PASSAGE QUESTION RECEIPT_JSON|a11-table-serve|a11-table-eval TABLE_JSON QUERY_JSON|a11-table-verify TABLE_JSON QUERY_JSON RECEIPT_JSON|a10b-serve|question REQUEST_JSON|verify-question REQUEST_JSON RECEIPT_JSON|question-serve|question-inventory|question-book|init|import COORD_MEMORY GRAPH_MEMORY|observe ID WORLD_JSON|ask ID QUESTION|inspect|explain KEY|start ID CONNECTOR POOL_JSON|invent ID CONNECTOR ATTR1 ATTR2|next ID|feedback ID EXPERIMENT true/false|activate ID|scope-invent ID CONNECTOR|scope-next ID|scope-feedback ID EXPERIMENT true/false|scope-activate ID|concept-start ID LABEL WORLD|concept-next ID|concept-passive ID|concept-feedback ID WORLD ENTITY true/false|concept-activate ID|concept-member WORLD ENTITY LABEL|concept-relation CHILD PARENT|wordnet-register DIR|wordnet-preteach DIR|define WORD|wordnet-candidates DIR LEFT RIGHT|read CONTEXT QUESTION|a9-read-evidence PASSAGE QUESTION|a9-read-evidence-windows PASSAGE QUESTION|a9-read-evidence-windows-attention PASSAGE QUESTION REQUEST_JSON|a9-attention-plan PASSAGE QUESTION REQUEST_JSON|a9-attention-next SPEC_JSON|a9-attention-train ID SPEC_JSON|a9-attention-status ID|a9-attention-challenge ID NEW_ID SPEC_JSON|quantifier-start ID SPEC_JSON|quantifier-next ID|quantifier-feedback ID FEEDBACK_JSON|quantifier-challenge ID FEEDBACK_JSON|quantifier-status ID|quantifier-activate ID|quantifier-apply ID WORLD_JSON|quantifier-verify ID WORLD_JSON RECEIPT_JSON|quantifier-simulate ID SPEC_JSON PROFILE|structured-scene-propose SENTENCE SOURCE|structured-scene-project REQUEST_JSON|structured-scene-link REQUEST_JSON|structured-scene-verify-link REQUEST_JSON RECEIPT_JSON|grounded-operator-propose SENTENCE|grounded-operator-prepare REQUEST_JSON|grounded-operator-verify REQUEST_JSON RECEIPT_JSON|grounded-operator-record REQUEST_JSON|grounded-operator-status CONSTRUCTION_ID|procedural-catalog|procedural-start ID SPEC_JSON|procedural-status ID|procedural-history ID|procedural-next ID|procedural-observe ID FEEDBACK_JSON|procedural-challenge ID FEEDBACK_JSON|procedural-activate ID|procedural-apply ID WORLD_JSON|procedural-verify ID WORLD_JSON RECEIPT_JSON|procedural-counterexample LEFT RIGHT|procedural-simulate ID SPEC_JSON PROFILE|grounded-procedural-start REQUEST_JSON|grounded-procedural-status ID|grounded-procedural-next ID|grounded-procedural-observe ID EXPERIMENT REQUEST_JSON|grounded-procedural-challenge ID REQUEST_JSON|grounded-procedural-activate ID|grounded-procedural-apply REQUEST_JSON|grounded-procedural-verify REQUEST_JSON RECEIPT_JSON|a9r-catalog-register REQUEST_JSON|a9r-catalog-status|a9r-lattice-propose TEXT|a9r-lattice-replay TEXT RECEIPT_JSON|a9r-compose-propose TEXT|a9r-compose-replay TEXT RECEIPT_JSON|a9s-catalog-build|a9s-catalog-status|a9s-catalog-full-audit|a9s-compose-propose TEXT|a9s-compose-replay TEXT RECEIPT_JSON|a9s-lattice-propose TEXT|a9s-lattice-replay TEXT RECEIPT_JSON|scope-neutral-scene-project REQUEST_JSON|scope-neutral-scene-verify REQUEST_JSON RECEIPT_JSON|scope-controller-run REQUEST_JSON|scope-controller-verify REQUEST_JSON RECEIPT_JSON|a9t-serve|a9v-context-serve|a9x-serve|a9x-scene-ingest LEDGER REQUEST_JSON|a9x-scene LEDGER WORLD|a9x-procedure-inventory|a9x-event-start ID RAW LEDGER WORLD|a9x-event-status ID|a9x-event-next ID|a9x-event-observe ID REQUEST_JSON|a9x-event-challenge ID REQUEST_JSON|a9x-event-activate ID|a9x-event-apply ID LEDGER WORLD RAW|a9x-event-verify ID LEDGER WORLD RAW RECEIPT_JSON|a9x-event-batch ID WORLDS_JSON|a9y-serve|a9y-source-pin ID|a9y-start ID SOURCE_IDS_JSON RAW LEDGER WORLD|a9y-status ID|a9y-next ID|a9y-observe ID REQUEST_JSON|a9y-challenge ID REQUEST_JSON|a9y-activate ID|a9y-apply ID LEDGER WORLD RAW|a9y-verify ID LEDGER WORLD RAW RECEIPT_JSON|a9y-batch ID LEDGER WORLD RAW WORLDS_JSON|a9z-serve|a9z-source-pin ID|a9z-evidence-ingest LEDGER MUTATIONS_JSON|a9z-scene LEDGER WORLD|a9z-start ID SOURCE_ID RAW LEDGER WORLD|a9z-status ID|a9z-next ID|a9z-observe ID REQUEST_JSON|a9z-challenge ID REQUEST_JSON|a9z-activate ID|a9z-apply ID LEDGER WORLD RAW|a9z-verify ID LEDGER WORLD RAW RECEIPT_JSON|a9z-batch ID LEDGER WORLD RAW WORLDS_JSON|a9w-directory-status DIRECTORY|a9w-relevance-propose DIRECTORY TEXT|a9w-relevance-replay DIRECTORY TEXT RECEIPT_JSON|a13b-owner-closure-propose DIRECTORY TEXT|a13b-owner-closure-replay DIRECTORY TEXT RECEIPT_JSON|a13c-owner-closure-measure DIRECTORY TEXT|a13c-owner-closure-measure-replay DIRECTORY TEXT RECEIPT_JSON|a13c-owner-closure-indexed DIRECTORY TEXT|a13c-owner-closure-indexed-replay DIRECTORY TEXT RECEIPT_JSON|a9t-wrapper-register CATALOG LICENSE|a9t-wrapper-status|a9t-star-register CATALOG LICENSE|a9t-star-status|a9t-compose-propose TEXT|a9t-compose-replay TEXT RECEIPT_JSON|a9u-compose-propose TEXT|a9u-compose-replay TEXT RECEIPT_JSON|a9u-reader-syntax-evidence TEXT|a9u-reader-syntax-replay TEXT RECEIPT_JSON|a9v-owner-audit|a9v-owner-replay RECEIPT_JSON|scope-behavior-catalog MODE|scope-behavior-catalog-verify RECEIPT_JSON|scope-behavior-controller-run REQUEST_JSON|scope-behavior-controller-verify REQUEST_JSON RECEIPT_JSON|a9q-local-question-prior-register REQUEST_JSON|a9q-local-question-prior-status|a9q-local-question-prior-propose QUESTION|a9q-local-question-prior-verify QUESTION RECEIPT_JSON|question-grammar-start ID SPEC_JSON|question-grammar-observe ID OBSERVATION_JSON|question-grammar-status ID|question-grammar-propose ID SENTENCE|question-grammar-replay ID REQUEST_JSON RECEIPT_JSON|a9q-morphology-catalog|a9q-question-candidate-propose REQUEST_JSON|a9q-question-candidate-verify REQUEST_JSON RECEIPT_JSON|a9q-morphology-propose SURFACE|a9q-morphology-verify SURFACE RECEIPT_JSON|opaque-count-answer-start ID SPEC_JSON|opaque-count-answer-world ID WORLD_JSON|opaque-count-answer-prepare ID REQUEST_JSON|opaque-count-answer-observe ID REQUEST_JSON|opaque-count-answer-verify-measurement ID REQUEST_JSON RECEIPT_JSON|opaque-count-answer-status ID|opaque-count-answer-activate ID|opaque-count-answer-apply ID WORLD_JSON|opaque-count-answer-verify ID WORLD_JSON RECEIPT_JSON|nat-count-question-syntax-propose QUESTION|nat-count-question-scene-project REQUEST_JSON|nat-count-question-scene-verify REQUEST_JSON RECEIPT_JSON|nat-count-feasibility ID REQUEST_JSON|nat-count-feasibility-verify ID REQUEST_JSON RECEIPT_JSON|nat-count-intervention-generate REQUEST_JSON|nat-count-intervention-verify REQUEST_JSON RECEIPT_JSON|nat-count-syntax-propose SENTENCE|nat-count-scene-project REQUEST_JSON|nat-count-scene-verify REQUEST_JSON RECEIPT_JSON|nat-count-grounded-start ID SPEC_JSON|nat-count-grounded-observe ID REQUEST_JSON|nat-count-grounded-status ID|nat-count-grounded-verify ID REQUEST_JSON RECEIPT_JSON|nat-count-catalog MAX_COUNT|nat-count-start ID SPEC_JSON|nat-count-status ID|nat-count-next ID REQUEST_JSON|nat-count-observe ID REQUEST_JSON|nat-count-challenge ID REQUEST_JSON|nat-count-activate ID|nat-count-apply ID WORLD_JSON|nat-count-verify ID WORLD_JSON RECEIPT_JSON|procedure-inquiries|procedure-list|procedure-discover INQUIRIES_JSON|procedure-promote REQUEST_JSON|procedure-status ID|procedure-compose REQUEST_JSON|procedure-apply ID WORLD_JSON|procedure-verify ID WORLD_JSON RECEIPT_JSON|a9e-logic-propose SENTENCE|a9e-logic-infer REQUEST_JSON|a9e-logic-verify-english REQUEST_JSON RECEIPT_JSON|a9e-logic-check-typed REQUEST_JSON|a9e-logic-verify REQUEST_JSON RECEIPT_JSON|reading-train JSONL SOURCE|reading-batch JSONL|chart-register DIR|chart-parse SENTENCE|chart-compare PREMISE HYPOTHESIS|document-observe ID SENTENCES_JSON|document-query ID QUESTION|discourse-observe ID SENTENCES_JSON|discourse-view ID|discourse-query ID QUERY_JSON|syntax-register ARTIFACT LICENSE|syntax-summary|syntax-probe SENTENCE|ewt-lexicon-register ARTIFACT LICENSE|ewt-lexicon-summary|ewt-lexicon-lookup SENTENCE|evidence-init ID|evidence-apply ID JSON|evidence-view ID|evidence-assess ID EVENT_JSON|evidence-hypotheses-register ID SET SPEC_JSON|evidence-next ID SET EXPERIMENTS_JSON|a7b-decode SENTENCE|discourse-observe-a7b ID SENTENCES_JSON|discourse-role-projection ID|discourse-resolve-proposals ID PROPOSAL_JSON|role-prior-register ARTIFACT LICENSE|role-prior-summary|role-prior-probe LEMMA|roleset-metadata-register ARTIFACT LICENSE|roleset-metadata-summary|roleset-metadata-lookup LEMMA|roleset-metadata-by-id ROLESET|a7c-negation SENTENCE|a7h-scope-propose SENTENCE|a7h-scope-acquire BINDING POLICY SPEC_JSON|a7h-scope-status BINDING|a7h-scope-apply BINDING POLICY SENTENCE WORLD_JSON|discourse-deduce ID QUERY_JSON|discourse-question ID QUESTION [CONFIRMED_ENTITY_KEY]|discourse-verify-witnesses ID QUERY_JSON RESULT_JSON|negation-scope-start ID|negation-scope-next ID|negation-scope-feedback ID EXPERIMENT true/false|negation-scope-challenge ID EXPERIMENT true/false|negation-scope-activate ID|negation-scope-status ID|negation-scope-simulate ID|negation-scope-apply ID FRAME_JSON WORLD_JSON|context-register ID DESCRIPTOR_JSON|context-bind WORLD CONTEXT LEDGER SOURCE_INDEX ATTESTATION|context-start ID LABEL WORLD CONTEXT TARGET_JSON|context-next ID|context-passive ID|context-feedback ID WORLD ENTITY LEDGER OBSERVATION|context-activate ID|context-member CONTEXT WORLD ENTITY LABEL TARGET_JSON|a7f-decode SENTENCE|a7f-semantics SENTENCE|role-document-observe ID SENTENCES_JSON|role-document-view ID|role-document-probe ID QUERY_JSON|role-reference-status DOC TARGET|role-reference-next DOC TARGET|role-reference-pair DOC TARGET CANDIDATE|role-reference-feedback DOC FEEDBACK_JSON|role-reference-verify DOC WITNESS_JSON|boundary-start ID SPEC_JSON|boundary-world ID WORLD LEDGER SOURCE_INDEX|boundary-experiment ID SPEC_JSON|boundary-measure ID SPEC_JSON|boundary-status ID|boundary-next ID|boundary-activate ID|boundary-infer ID WORLD|boundary-bind ID WORLD|boundary-member ID WORLD ENTITY|boundary-ask-english ID QUESTION|a7b-gate INPUT_JSONL|a7f-eval INPUT_JSONL|snapshot-audit|ewt-lexicon-export-public OUT_JSON|snapshot-export-public-seed DEST_DB REVIEWED_SHA|a6-eval INPUT_JSONL|discourse-question-a13 ID QUESTION [CONFIRMED]|discourse-question-a13b ID QUESTION|a13-passage-segments PASSAGE|a9-read-evidence-references PASSAGE QUESTION|a9-read-evidence-named-hypotheses PASSAGE QUESTION|web [PORT]|serve";
fn dispatch(store: &mut Store, request: &Value) -> Res<Value> {
    let get = |key: &str| -> Res<&str> {
        request[key]
            .as_str()
            .ok_or_else(|| format!("missing or non-string {key}").into())
    };
    Ok(match get("op")? {
        "inspect" => store.inspect(),
        "overview" => store.workspace_view()?,
        "world" => store.observation_view(get("id")?)?,
        "explain" => store.explain(get("key")?)?,
        "observe" => store.observe_json(get("id")?, request["world"].clone())?,
        "ask" => store.ask(get("world")?, get("question")?)?,
        "start" => store.start_json(get("id")?, get("connector")?, request["pool"].clone())?,
        "invent" => store.invent(
            get("id")?,
            get("connector")?,
            get("attribute1")?,
            get("attribute2")?,
        )?,
        "next" => store.next(get("id")?)?,
        "feedback" => store.feedback(
            get("id")?,
            get("experiment")?,
            request["answer"]
                .as_bool()
                .ok_or("answer must be boolean")?,
        )?,
        "activate" => store.activate(get("id")?)?,
        "scope-invent" => store.scope_invent(get("id")?, get("connector")?)?,
        "scope-next" => store.scope_next(get("id")?)?,
        "scope-feedback" => store.scope_feedback(
            get("id")?,
            get("experiment")?,
            request["answer"]
                .as_bool()
                .ok_or("answer must be boolean")?,
        )?,
        "scope-activate" => store.scope_activate(get("id")?)?,
        "concept-start" => store.concept_start(get("id")?, get("label")?, get("world")?)?,
        "concept-next" => store.concept_next(get("id")?, true)?,
        "concept-passive" => store.concept_next(get("id")?, false)?,
        "concept-feedback" => store.concept_feedback(
            get("id")?,
            get("world")?,
            get("entity")?,
            request["answer"]
                .as_bool()
                .ok_or("answer must be boolean")?,
            request["active"].as_bool().unwrap_or(true),
        )?,
        "concept-activate" => store.concept_activate(get("id")?)?,
        "concept-member" => store.concept_member(get("world")?, get("entity")?, get("label")?)?,
        "concept-relation" => store.concept_relation(get("child")?, get("parent")?)?,
        "wordnet-register" => store.wordnet_register(Path::new(get("dir")?))?,
        "define" => store.define(get("word")?)?,
        "read" => store.read_question(get("context")?, get("question")?)?,
        "a13-passage-segments" => store.a13_passage_segments(get("passage")?)?,
        "a9-read-evidence" => store.a9_read_evidence(get("passage")?,get("question")?)?,
        "a9-read-evidence-references" => store.a9_read_evidence_references(get("passage")?,get("question")?)?,
        "a9-read-evidence-named-hypotheses" => store.a9_read_evidence_named_hypotheses(get("passage")?,get("question")?)?,
        "a9-read-evidence-windows" => store.a9_read_evidence_windows(get("passage")?,get("question")?)?,
        "a9-read-evidence-windows-attention" => store.a9_read_evidence_windows_attention(get("passage")?,get("question")?,request["request"].clone())?,
        "a9-attention-plan" => store.a9_attention_plan(get("passage")?,get("question")?,request["request"].clone())?,
        "a9-attention-next" => store.a9_attention_next(request["spec"].clone())?,
        "a9-attention-train" => store.a9_attention_train(get("id")?,request["spec"].clone())?,
        "a9-attention-status" => store.a9_attention_status(get("id")?)?,
        "a9-attention-challenge" => store.a9_attention_challenge(get("id")?,get("new_id")?,request["spec"].clone())?,
        "quantifier-start" => store.quantifier_start(get("id")?,request["spec"].clone())?,
        "quantifier-next" => store.quantifier_next(get("id")?)?,
        "quantifier-feedback" => store.quantifier_feedback(get("id")?,request["feedback"].clone())?,
        "quantifier-challenge" => store.quantifier_challenge(get("id")?,request["feedback"].clone())?,
        "quantifier-status" => store.quantifier_status(get("id")?)?,
        "quantifier-activate" => store.quantifier_activate(get("id")?)?,
        "quantifier-apply" => store.quantifier_apply(get("id")?,request["world"].clone())?,
        "quantifier-verify" => store.quantifier_verify(get("id")?,request["world"].clone(),request["receipt"].clone())?,
        "quantifier-simulate" => store.quantifier_simulate(get("id")?,request["spec"].clone(),get("profile")?)?,
        "structured-scene-propose" => store.structured_scene_propose(get("sentence")?,get("source")?)?,
        "structured-scene-project" => store.structured_scene_project(request["request"].clone())?,
        "structured-scene-link" => store.structured_scene_link(request["request"].clone())?,
        "structured-scene-verify-link" => store.structured_scene_verify_link(request["request"].clone(),request["receipt"].clone())?,
        "grounded-operator-propose" => store.grounded_operator_propose(get("sentence")?)?,
        "grounded-operator-prepare" => store.grounded_operator_prepare(request["request"].clone())?,
        "grounded-operator-verify" => store.grounded_operator_verify(request["request"].clone(),request["receipt"].clone())?,
        "grounded-operator-record" => store.grounded_operator_record(request["request"].clone())?,
        "grounded-operator-status" => store.grounded_operator_status(get("id")?)?,
        "procedural-catalog" => store.procedural_catalog_summary()?,
        "procedural-start" => store.procedural_start(get("id")?,request["spec"].clone())?,
        "procedural-status" => store.procedural_status(get("id")?)?,
        "procedural-history" => store.procedural_measurement_history(get("id")?)?,
        "procedural-next" => store.procedural_next(get("id")?)?,
        "procedural-observe" => store.procedural_observe(get("id")?,request["feedback"].clone())?,
        "procedural-challenge" => store.procedural_challenge(get("id")?,request["feedback"].clone())?,
        "procedural-activate" => store.procedural_activate(get("id")?)?,
        "procedural-apply" => store.procedural_apply(get("id")?,request["world"].clone())?,
        "procedural-verify" => store.procedural_verify(get("id")?,request["world"].clone(),request["receipt"].clone())?,
        "procedural-counterexample" => store.procedural_counterexample(get("left")?,get("right")?)?,
        "procedural-simulate" => store.procedural_simulate(get("id")?,request["spec"].clone(),get("profile")?)?,
        "grounded-procedural-start" => store.grounded_procedural_start(request["request"].clone())?,
        "grounded-procedural-status" => store.grounded_procedural_status(get("id")?)?,
        "grounded-procedural-next" => store.grounded_procedural_next(get("id")?)?,
        "grounded-procedural-observe" => store.grounded_procedural_observe(get("id")?,get("experiment_id")?,request["request"].clone())?,
        "grounded-procedural-challenge" => store.grounded_procedural_challenge(get("id")?,request["request"].clone())?,
        "grounded-procedural-activate" => store.grounded_procedural_activate(get("id")?)?,
        "grounded-procedural-apply" => store.grounded_procedural_apply(request["request"].clone())?,
        "grounded-procedural-verify" => store.grounded_procedural_verify(request["request"].clone(),request["receipt"].clone())?,
        "a9r-catalog-register" => store.a9r_catalog_register(request["request"].clone())?,
        "a9r-catalog-status" => store.a9r_catalog_status()?,
        "a9r-lattice-propose" => store.a9r_lexical_lattice_json(get("text")?)?,
        "a9r-lattice-replay" => store.a9r_lexical_lattice_verify_json(get("text")?,request["receipt"].clone())?,
        "a9r-compose-propose" => store.a9r_compose_propose(get("text")?)?,
        "a9r-compose-replay" => store.a9r_compose_replay(get("text")?,request["receipt"].clone())?,
        "a9s-catalog-build" => store.a9s_catalog_build()?,
        "a9s-catalog-status" => store.a9s_catalog_status()?,
        "a9s-catalog-full-audit" => store.a9s_catalog_full_audit()?,
        "a9s-compose-propose" => store.a9s_compose_propose(get("text")?)?,
        "a9s-compose-replay" => store.a9s_compose_replay(get("text")?,request["receipt"].clone())?,
        "a9s-lattice-propose" => store.a9s_lexical_lattice_json(get("text")?)?,
        "a9s-lattice-replay" => store.a9s_lexical_lattice_verify_json(get("text")?,request["receipt"].clone())?,
        "scope-neutral-scene-project" => store.scope_neutral_scene_project(request["request"].clone())?,
        "scope-neutral-scene-verify" => store.scope_neutral_scene_verify(request["request"].clone(),request["receipt"].clone())?,
        "scope-controller-run" => store.scope_controller_run(request["request"].clone())?,
        "scope-controller-verify" => store.scope_controller_verify(request["request"].clone(),request["receipt"].clone())?,
        "a9t-wrapper-status" => store.a9t_wrapper_status()?,
        "a9t-star-status" => store.a9t_star_status()?,
        "a9t-compose-propose" => store.a9t_compose_propose(get("text")?)?,
        "a9t-compose-replay" => store.a9t_compose_replay(get("text")?,request["receipt"].clone())?,
        "a9x-scene-ingest" => store.a9x_scene_ingest(get("ledger")?,request["request"].clone())?,
        "a9x-scene" => store.a9x_scene_view(get("ledger")?,get("world")?)?,
        "a9x-procedure-inventory" => store.a9x_procedure_inventory_report()?,
        "a9x-event-start" => store.a9x_event_start(get("id")?,get("raw")?,get("ledger")?,get("world")?)?,
        "a9x-event-status" => store.a9x_event_status(get("id")?)?,
        "a9x-event-next" => store.a9x_event_next(get("id")?)?,
        "a9x-event-observe" => store.a9x_event_observe(get("id")?,request["request"].clone())?,
        "a9x-event-challenge" => store.a9x_event_challenge(get("id")?,request["request"].clone())?,
        "a9x-event-activate" => store.a9x_event_activate(get("id")?)?,
        "a9x-event-apply" => store.a9x_event_apply(get("id")?,get("ledger")?,get("world")?,get("raw")?)?,
        "a9x-event-verify" => store.a9x_event_verify(get("id")?,get("ledger")?,get("world")?,get("raw")?,request["receipt"].clone())?,
        "a9x-event-batch" => store.a9x_event_batch(get("id")?,request["worlds"].clone())?,
        "a9y-source-pin" => store.a9y_source_pin(get("id")?)?,
        "a9y-start" => store.a9y_factor_start(get("id")?,request["source_ids"].clone(),get("raw")?,get("ledger")?,get("world")?)?,
        "a9y-status" => store.a9y_factor_status(get("id")?)?,
        "a9y-next" => store.a9y_factor_next(get("id")?)?,
        "a9y-observe" => store.a9y_factor_observe(get("id")?,request["request"].clone())?,
        "a9y-challenge" => store.a9y_factor_challenge(get("id")?,request["request"].clone())?,
        "a9y-activate" => store.a9y_factor_activate(get("id")?)?,
        "a9y-apply" => store.a9y_factor_apply(get("id")?,get("ledger")?,get("world")?,get("raw")?)?,
        "a9y-verify" => store.a9y_factor_verify(get("id")?,get("ledger")?,get("world")?,get("raw")?,request["receipt"].clone())?,
        "a9y-batch" => store.a9y_factor_batch(get("id")?,get("ledger")?,get("world")?,get("raw")?,request["worlds"].clone())?,
// STAGED insertion into dispatch match in canonical bin/idea.rs.
// Stream commands are intentionally absent; a9z_serve controls their state.
        "a9z-source-pin" => store.a9z_source_pin(get("id")?)?,
        "a9z-evidence-ingest" => store.a9z_evidence_ingest(get("ledger")?,request["mutations"].clone())?,
        "a9z-scene" => store.a9z_scene_view(get("ledger")?,get("world")?)?,
        "a9z-start" => store.a9z_start(get("id")?,get("source_id")?,get("raw")?,get("ledger")?,get("world")?)?,
        "a9z-status" => store.a9z_status(get("id")?)?,
        "a9z-next" => store.a9z_next(get("id")?)?,
        "a9z-observe" => store.a9z_observe(get("id")?,request["request"].clone())?,
        "a9z-challenge" => store.a9z_challenge(get("id")?,request["request"].clone())?,
        "a9z-activate" => store.a9z_activate(get("id")?)?,
        "a9z-apply" => store.a9z_apply(get("id")?,get("ledger")?,get("world")?,get("raw")?)?,
        "a9z-verify" => store.a9z_verify(get("id")?,get("ledger")?,get("world")?,get("raw")?,request["receipt"].clone())?,
        "a9z-batch" => store.a9z_batch(get("id")?,get("ledger")?,get("world")?,get("raw")?,request["worlds"].clone())?,
        "a9v-owner-audit" => store.a9v_legacy_owner_audit()?,
        "a9v-owner-replay" => store.a9v_legacy_owner_replay(request["receipt"].clone())?,
        "a9u-compose-propose" => store.a9u_compose_propose(get("text")?)?,
        "a9u-compose-replay" => store.a9u_compose_replay(get("text")?,request["receipt"].clone())?,
        "a9u-reader-syntax-evidence" => store.a9u_reader_syntax_evidence(get("text")?)?,
        "a9u-reader-syntax-replay" => store.a9u_reader_syntax_replay(get("text")?,request["receipt"].clone())?,
        "scope-behavior-catalog" => store.scope_behavior_catalog(get("mode")?)?,
        "scope-behavior-catalog-verify" => store.scope_behavior_catalog_verify(request["receipt"].clone())?,
        "scope-behavior-controller-run" => store.scope_behavior_controller_run(request["request"].clone())?,
        "scope-behavior-controller-verify" => store.scope_behavior_controller_verify(request["request"].clone(),request["receipt"].clone())?,
        "a9q-local-question-prior-register" => store.a9q_local_question_prior_register(request["request"].clone())?,
        "a9q-local-question-prior-status" => store.a9q_local_question_prior_status()?,
        "a9q-local-question-prior-propose" => store.a9q_local_question_prior_propose(get("question")?)?,
        "a9q-local-question-prior-verify" => store.a9q_local_question_prior_verify(get("question")?,request["receipt"].clone())?,
        "question-grammar-start" => store.question_grammar_start(get("id")?,request["spec"].clone())?,
        "question-grammar-observe" => store.question_grammar_observe(get("id")?,request["observation"].clone())?,
        "question-grammar-status" => store.question_grammar_status(get("id")?)?,
        "question-grammar-propose" => store.question_grammar_propose(get("id")?,get("sentence")?)?,
        "question-grammar-replay" => store.question_grammar_replay(get("id")?,request["request"].clone(),request["receipt"].clone())?,
        "a9q-morphology-catalog" => store.a9q_morphology_catalog()?,
        "a9q-question-candidate-propose" => store.a9q_question_candidate_propose(request["request"].clone())?,
        "a9q-question-candidate-verify" => store.a9q_question_candidate_verify(request["request"].clone(),request["receipt"].clone())?,
        "a9q-morphology-propose" => store.a9q_morphology_propose(get("surface")?)?,
        "a9q-morphology-verify" => store.a9q_morphology_verify(get("surface")?,request["receipt"].clone())?,
        "opaque-count-answer-start" => store.opaque_count_answer_start(get("id")?,request["spec"].clone())?,
        "opaque-count-answer-world" => store.opaque_count_answer_world(get("id")?,request["world"].clone())?,
        "opaque-count-answer-prepare" => store.opaque_count_answer_prepare(get("id")?,request["request"].clone())?,
        "opaque-count-answer-observe" => store.opaque_count_answer_observe(get("id")?,request["request"].clone())?,
        "opaque-count-answer-verify-measurement" => store.opaque_count_answer_verify_measurement(get("id")?,request["request"].clone(),request["receipt"].clone())?,
        "opaque-count-answer-status" => store.opaque_count_answer_status(get("id")?)?,
        "opaque-count-answer-activate" => store.opaque_count_answer_activate(get("id")?)?,
        "opaque-count-answer-apply" => store.opaque_count_answer_apply(get("id")?,request["world"].clone())?,
        "opaque-count-answer-verify" => store.opaque_count_answer_verify(get("id")?,request["world"].clone(),request["receipt"].clone())?,
        "nat-count-question-syntax-propose" => store.nat_count_question_syntax_propose(get("question")?)?,
        "nat-count-question-scene-project" => store.nat_count_question_scene_project(request["request"].clone())?,
        "nat-count-question-scene-verify" => store.nat_count_question_scene_verify(request["request"].clone(),request["receipt"].clone())?,
        "nat-count-feasibility" => store.nat_count_feasibility(get("id")?,request["request"].clone())?,
        "nat-count-feasibility-verify" => store.nat_count_feasibility_verify(get("id")?,request["request"].clone(),request["receipt"].clone())?,
        "nat-count-intervention-generate" => store.nat_count_intervention_generate(request["request"].clone())?,
        "nat-count-intervention-verify" => store.nat_count_intervention_verify(request["request"].clone(),request["receipt"].clone())?,
        "nat-count-syntax-propose" => store.nat_count_syntax_propose(get("sentence")?)?,
        "nat-count-scene-project" => store.nat_count_scene_project(request["request"].clone())?,
        "nat-count-scene-verify" => store.nat_count_scene_verify(request["request"].clone(),request["receipt"].clone())?,
        "nat-count-grounded-start" => store.nat_count_grounded_start(get("id")?,request["spec"].clone())?,
        "nat-count-grounded-observe" => store.nat_count_grounded_observe(get("id")?,request["request"].clone())?,
        "nat-count-grounded-status" => store.nat_count_grounded_status(get("id")?)?,
        "nat-count-grounded-verify" => store.nat_count_grounded_verify(get("id")?,request["request"].clone(),request["receipt"].clone())?,
        "nat-count-catalog" => store.nat_count_catalog(usize::try_from(request["max_count"].as_u64().ok_or("max_count required")?)?)?,
        "nat-count-start" => store.nat_count_start(get("id")?,request["spec"].clone())?,
        "nat-count-status" => store.nat_count_status(get("id")?)?,
        "nat-count-next" => store.nat_count_next(get("id")?,request["request"].clone())?,
        "nat-count-observe" => store.nat_count_observe(get("id")?,request["request"].clone())?,
        "nat-count-challenge" => store.nat_count_challenge(get("id")?,request["request"].clone())?,
        "nat-count-activate" => store.nat_count_activate(get("id")?)?,
        "nat-count-apply" => store.nat_count_apply(get("id")?,request["world"].clone())?,
        "nat-count-verify" => store.nat_count_verify(get("id")?,request["world"].clone(),request["receipt"].clone())?,
        "procedure-inquiries" => store.procedure_inquiries()?,
        "procedure-list" => store.procedure_list()?,
        "procedure-discover" => store.procedure_discover(serde_json::from_value(request["inquiry_ids"].clone())?)?,
        "procedure-promote" => store.procedure_promote(request["request"].clone())?,
        "procedure-status" => store.procedure_status(get("id")?)?,
        "procedure-compose" => store.procedure_compose(request["request"].clone())?,
        "procedure-apply" => store.procedure_apply(get("id")?,request["world"].clone())?,
        "procedure-verify" => store.procedure_verify(get("id")?,request["world"].clone(),request["receipt"].clone())?,
        "a9e-logic-propose" => store.a9e_logic_propose(get("sentence")?)?,
        "a9e-logic-infer" => store.a9e_logic_infer(request["request"].clone())?,
        "a9e-logic-verify-english" => store.a9e_logic_verify_english(request["request"].clone(),request["receipt"].clone())?,
        "a9e-logic-check-typed" => store.a9e_logic_check_typed(request["request"].clone())?,
        "a9e-logic-verify" => store.a9e_logic_verify(request["request"].clone(),request["receipt"].clone())?,
        "discourse-observe" => store.discourse_observe(get("id")?,serde_json::from_value(request["sentences"].clone())?)?,
        "discourse-view" => store.discourse_view(get("id")?)?,
        "discourse-observe-a7b" => store.discourse_observe_a7b(get("id")?,serde_json::from_value(request["sentences"].clone())?)?,
        "discourse-role-projection" => store.discourse_role_projection(get("id")?)?,
        "discourse-resolve-proposals" => store.discourse_resolve_proposals(get("id")?,request["proposal"].clone())?,
        "discourse-query" => store.discourse_query(get("id")?,request["query"].clone())?,
        "syntax-summary" => store.syntax_summary()?,
        "ewt-lexicon-summary" => store.ewt_lexicon_summary()?,
        "syntax-probe" => store.syntax_probe(get("sentence")?)?,
        "ewt-lexicon-lookup" => store.ewt_lexicon_lookup(get("sentence")?)?,
        "a7b-decode" => store.a7b_decode(get("sentence")?)?,
        "evidence-init" => store.evidence_init(get("id")?)?,
        "evidence-apply" => store.evidence_apply(get("id")?,request["mutation"].clone())?,
        "evidence-view" => store.evidence_view(get("id")?)?,
        "evidence-assess" => store.evidence_assess(get("id")?,request["event"].clone())?,
        "evidence-hypotheses-register" => store.evidence_hypotheses_register(get("id")?,get("set")?,request["spec"].clone())?,
        "evidence-next" => store.evidence_next(get("id")?,get("set")?,request["experiments"].clone())?,
        "a7c-negation" => store.a7c_negation(get("sentence")?)?,
        "a7h-scope-propose" => store.a7h_scope_propose(get("sentence")?)?,
        "a7h-scope-acquire" => store.a7h_scope_acquire(get("id")?,get("policy")?,request["spec"].clone())?,
        "a7h-scope-status" => store.a7h_scope_status(get("id")?)?,
        "a7h-scope-apply" => store.a7h_scope_apply(get("id")?,get("policy")?,get("sentence")?,request["world"].clone())?,
        "role-prior-summary" => store.role_prior_summary()?,
        "role-prior-probe" => store.role_prior_probe(get("lemma")?)?,
        "roleset-metadata-summary" => store.roleset_metadata_summary()?,
        "roleset-metadata-lookup" => store.roleset_metadata_lookup(get("lemma")?)?,
        "roleset-metadata-by-id" => store.roleset_metadata_by_id(get("roleset")?)?,
        "discourse-deduce" => store.discourse_deduce(get("id")?,request["query"].clone())?,
        "discourse-question" => store.discourse_question(get("id")?,get("question")?,request["confirmed"].as_str())?,
        "discourse-question-a13" => store.discourse_question_a13(get("id")?,get("question")?,request["confirmed"].as_str())?,
        "discourse-question-a13b" => store.discourse_question_a13b(get("id")?,get("question")?)?,
        "discourse-verify-witnesses" => store.discourse_verify_witnesses(get("id")?,request["query"].clone(),request["result"].clone())?,
        "negation-scope-start" => store.negation_scope_start(get("id")?)?,
        "negation-scope-next" => store.negation_scope_next(get("id")?)?,
        "negation-scope-status" => store.negation_scope_status(get("id")?)?,
        "negation-scope-feedback" => store.negation_scope_feedback(get("id")?,get("experiment")?,request["truth"].as_bool().ok_or("truth must be boolean")?)?,
        "negation-scope-challenge" => store.negation_scope_challenge(get("id")?,get("experiment")?,request["truth"].as_bool().ok_or("truth must be boolean")?)?,
        "negation-scope-activate" => store.negation_scope_activate(get("id")?)?,
        "negation-scope-simulate" => store.negation_scope_simulate(get("id")?)?,
        "negation-scope-apply" => store.negation_scope_apply(get("id")?,request["frame"].clone(),request["world"].clone())?,
        "context-register" => store.context_register(get("id")?,request["descriptor"].clone())?,
        "context-bind" => store.context_bind(get("world")?,get("context")?,get("ledger")?,request["source_index"].as_u64().ok_or("source_index must be numeric")?.try_into()?,get("attestation")?)?,
        "context-start" => store.context_start(get("id")?,get("label")?,get("world")?,get("context")?,request["target"].clone())?,
        "context-next" => store.context_next(get("id")?,true)?,
        "context-passive" => store.context_next(get("id")?,false)?,
        "context-feedback" => store.context_feedback(get("id")?,get("world")?,get("entity")?,get("ledger")?,request["observation"].as_u64().ok_or("observation must be numeric")?.try_into()?,request["active"].as_bool().unwrap_or(true))?,
        "context-activate" => store.context_activate(get("id")?)?,
        "context-member" => store.context_member(get("context")?,get("world")?,get("entity")?,get("label")?,request["target"].clone())?,
        "a7f-decode" => store.a7f_decode(get("sentence")?)?,
        "a7f-semantics" => store.a7f_semantics(get("sentence")?)?,
        "role-document-observe" => store.role_document_observe(get("id")?,serde_json::from_value(request["sentences"].clone())?)?,
        "role-document-view" => store.role_document_view(get("id")?)?,
        "role-document-probe" => store.role_document_probe(get("id")?,request["query"].clone())?,
        "role-reference-status" => store.role_reference_status(get("id")?,get("target")?)?,
        "role-reference-next" => store.role_reference_next(get("id")?,get("target")?)?,
        "role-reference-pair" => store.role_reference_pair(get("id")?,get("target")?,get("candidate")?)?,
        "role-reference-feedback" => store.role_reference_feedback(get("id")?,request["feedback"].clone())?,
        "role-reference-verify" => store.role_reference_verify(get("id")?,request["witness"].clone())?,
        "boundary-start" => store.boundary_start(get("id")?,request["spec"].clone())?,
        "boundary-world" => store.boundary_world(get("id")?,get("world")?,get("ledger")?,request["source_index"].as_u64().ok_or("source_index numeric")?.try_into()?)?,
        "boundary-experiment" => store.boundary_experiment(get("id")?,request["spec"].clone())?,
        "boundary-measure" => store.boundary_measure(get("id")?,request["spec"].clone())?,
        "boundary-status" => store.boundary_status(get("id")?)?,
        "boundary-next" => store.boundary_next(get("id")?)?,
        "boundary-activate" => store.boundary_activate(get("id")?)?,
        "boundary-infer" => store.boundary_infer(get("id")?,get("world")?)?,
        "boundary-bind" => store.boundary_bind(get("id")?,get("world")?)?,
        "boundary-member" => store.boundary_member(get("id")?,get("world")?,get("entity")?)?,
        "boundary-ask-english" => store.boundary_ask_english(get("id")?,get("question")?)?,
        "chart-parse" => store.chart_parse(get("sentence")?)?,
        "chart-compare" => store.chart_compare(get("premise")?,get("hypothesis")?)?,
        "document-observe" => store.document_observe(get("id")?,serde_json::from_value(request["sentences"].clone())?)?,
        "document-query" => store.document_query(get("id")?,get("question")?)?,
        "wordnet-candidates" => {
            store.wordnet_candidates(Path::new(get("dir")?), get("left")?, get("right")?)?
        }
        _ => return Err("unknown request operation".into()),
    })
}
/// Single-client local protocol. Each response is returned only after the
/// graph has closed successfully, and errors do not terminate the process.
/// No network listener, autonomous external access or generated execution.
fn serve(path: &Path) -> Res<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line?;
        let result = (|| -> Res<Value> {
            if line.len() > 4 * 1024 * 1024 {
                return Err("request exceeds 4 MiB".into());
            }
            let request: Value = serde_json::from_str(&line)?;
            let mut store = Store::open(path)?;
            let result = dispatch(&mut store, &request);
            store.close()?;
            result
        })();
        let reply = match result {
            Ok(v) => json!({"ok":true,"result":v}),
            Err(e) => json!({"ok":false,"error":e.to_string()}),
        };
        writeln!(stdout, "{}", serde_json::to_string(&reply)?)?;
        stdout.flush()?;
    }
    Ok(())
}
/// Serial local strict-current generation; no generic mutating dispatch.
fn a9t_serve(path:&Path)->Res<()> {
    let mut generation=research_engine::idea::A9tGeneration::open(path)?;
    let stdin=io::stdin();let mut stdout=io::stdout().lock();
    for line in stdin.lock().lines(){
        let line=line?;
        let result=(||->Res<Value>{
            if line.len()>4*1024*1024{return Err("request exceeds 4 MiB".into())}
            let request:Value=serde_json::from_str(&line)?;
            let text=||->Res<&str>{request["text"].as_str().ok_or_else(||"missing or non-string text".into())};
            match request["op"].as_str(){
                Some("a9t-catalog-status")=>generation.status(),
                Some("a9t-warm-compose-propose")=>generation.propose(text()?),
                Some("a9t-warm-compose-replay")=>generation.replay(text()?,request["receipt"].clone()),
                _=>Err("A9t read-only service operation not allowlisted".into())
            }
        })();
        let reply=match result{Ok(v)=>json!({"ok":true,"result":v}),Err(e)=>json!({"ok":false,"error":e.to_string()})};
        writeln!(stdout,"{}",serde_json::to_string(&reply)?)?;stdout.flush()?;
    }
    generation.close()
}
/// Read one line with a bounded buffer even for a rejected oversized request.
/// Drain only to the next LF, so a rejected request cannot desynchronize the
/// read-only protocol or be interpreted as a second request.
fn a9v_bounded_line<R:BufRead>(reader:&mut R,limit:usize)->io::Result<Option<Result<String,&'static str>>>{
    let mut bytes=Vec::new();
    let n=std::io::Read::take(&mut *reader,(limit+3) as u64).read_until(b'\n',&mut bytes)?;
    if n==0{return Ok(None)}
    if bytes.last()!=Some(&b'\n')&&bytes.len()>limit{
        loop{
            let buf=reader.fill_buf()?;
            if buf.is_empty(){break}
            let end=buf.iter().position(|b|*b==b'\n');
            let n=end.map_or(buf.len(),|i|i+1);
            reader.consume(n);
            if end.is_some(){break}
        }
        return Ok(Some(Err("request exceeds 4 MiB")));
    }
    if bytes.last()==Some(&b'\n'){bytes.pop();if bytes.last()==Some(&b'\r'){bytes.pop();}}
    if bytes.len()>limit{return Ok(Some(Err("request exceeds 4 MiB")))}
    Ok(Some(String::from_utf8(bytes).map_err(|_|"request is not valid UTF-8")))
}
/// Serial local strict-current generation; no generic mutating dispatch.
fn a9v_context_serve(path:&Path)->Res<()> {
    let mut generation=research_engine::idea::A9vWarmContext::open(path)?;
    let stdin=io::stdin();let mut input=stdin.lock();let mut stdout=io::stdout().lock();
    while let Some(line)=a9v_bounded_line(&mut input,4*1024*1024)?{
        let result=(||->Res<Value>{
            let line=line?;
            let request:Value=serde_json::from_str(&line)?;
            let text=||->Res<&str>{request["text"].as_str().ok_or_else(||"missing or non-string text".into())};
            match request["op"].as_str(){
                Some("a9v-context-status")=>generation.status(),
                Some("a9v-context-propose")=>generation.propose(text()?),
                Some("a9v-context-replay")=>generation.replay(text()?,request["receipt"].clone()),
                _=>Err("A9v contextual read-only service operation not allowlisted".into())
            }
        })();
        let reply=match result{Ok(v)=>json!({"ok":true,"result":v}),Err(e)=>json!({"ok":false,"error":e.to_string()})};
        writeln!(stdout,"{}",serde_json::to_string(&reply)?)?;stdout.flush()?;
    }
    generation.close()
}
#[cfg(test)]
mod a9v_request_reader_tests{
    use super::*;
    #[test]fn bounded_reader_drains_reject_and_preserves_next_request(){
        let mut r=io::BufReader::with_capacity(3,io::Cursor::new(b"1234\r\n123456789012345678\nokay\n"));
        assert_eq!(a9v_bounded_line(&mut r,4).unwrap(),Some(Ok("1234".into())));
        assert!(a9v_bounded_line(&mut r,4).unwrap().unwrap().is_err());
        assert_eq!(a9v_bounded_line(&mut r,4).unwrap(),Some(Ok("okay".into())));
        assert_eq!(a9v_bounded_line(&mut r,4).unwrap(),None);
    }
    #[test]fn bounded_reader_handles_eof_and_invalid_utf8(){
        let mut r=io::Cursor::new(b"\xff\n1234");
        assert!(a9v_bounded_line(&mut r,4).unwrap().unwrap().is_err());
        assert_eq!(a9v_bounded_line(&mut r,4).unwrap(),Some(Ok("1234".into())));
        let mut r=io::Cursor::new(b"123456789");
        assert!(a9v_bounded_line(&mut r,4).unwrap().unwrap().is_err());
        assert_eq!(a9v_bounded_line(&mut r,4).unwrap(),None);
    }
}
// The A9w replay contract must bound the caller's receipt before JSON parsing.
fn a9w_read_receipt(path:&Path)->Res<Value>{
    use std::io::Read;
    const MAX:u64=3*1024*1024;
    let m=fs::symlink_metadata(path)?;
    if !m.file_type().is_file()||m.len()>MAX{return Err("A9w replay receipt file type/byte limit".into())}
    let mut bytes=Vec::new();fs::File::open(path)?.take(MAX+1).read_to_end(&mut bytes)?;
    if bytes.len() as u64>MAX{return Err("A9w replay receipt byte limit".into())}
    Ok(serde_json::from_slice(&bytes)?)
}
/// Bounded local A9x protocol; every request closes the actual Store before
/// response and no unrelated mutating route is allowed.
fn a9x_serve(path:&Path)->Res<()> {
 let stdin=io::stdin();let mut input=stdin.lock();let mut stdout=io::stdout().lock();
 while let Some(line)=a9v_bounded_line(&mut input,4*1024*1024)?{
  let result=(||->Res<Value>{
   let line=line?;let request:Value=serde_json::from_str(&line)?;
   let op=request["op"].as_str().ok_or("missing operation")?;
   if !op.starts_with("a9x-")&&op!="evidence-apply"{return Err("A9x operation not allowlisted".into())}
   let mut store=Store::open(path)?;
   let result=dispatch(&mut store,&request);store.close()?;result
  })();
  let reply=match result{Ok(v)=>json!({"ok":true,"result":v}),Err(e)=>json!({"ok":false,"error":e.to_string()})};
  writeln!(stdout,"{}",serde_json::to_string(&reply)?)?;stdout.flush()?;
 }
 Ok(())
}
fn a9y_serve(path:&Path)->Res<()> {
 let stdin=io::stdin();let mut input=stdin.lock();let mut stdout=io::stdout().lock();
 while let Some(line)=a9v_bounded_line(&mut input,4*1024*1024)?{
  let result=(||->Res<Value>{
   let line=line?;let request:Value=serde_json::from_str(&line)?;
   let op=request["op"].as_str().ok_or("missing operation")?;
   if !matches!(op,"a9y-source-pin"|"a9y-start"|"a9y-status"|"a9y-next"|"a9y-observe"|"a9y-challenge"|"a9y-activate"|"a9y-apply"|"a9y-verify"|"a9y-batch"|"a9x-procedure-inventory"|"a9x-scene-ingest"|"a9x-scene"|"a9x-event-start"|"a9x-event-status"|"a9x-event-next"|"a9x-event-observe"|"a9x-event-challenge"|"a9x-event-activate"|"evidence-apply"){return Err("A9y operation not allowlisted".into())}
   let mut store=Store::open(path)?;
   let result=dispatch(&mut store,&request);store.close()?;result
  })();
  let reply=match result{Ok(v)=>json!({"ok":true,"result":v}),Err(e)=>json!({"ok":false,"error":e.to_string()})};
  writeln!(stdout,"{}",serde_json::to_string(&reply)?)?;stdout.flush()?;
 }
 Ok(())
}
// STAGED PATCH for canonical bin/idea.rs. Existing imports Store, Res,
// serde_json::{Value,json}, std::{io::{self,BufRead,Write},path::Path} apply.
// This separate service deliberately cannot call generic dispatch while an
// A9zReadBatch immutable borrow holds the actual Store's cooperative lock.
fn a9z_reply<W:Write>(output:&mut W,result:Res<Value>)->Res<()>{
 let reply=match result{Ok(v)=>json!({"ok":true,"result":v}),Err(e)=>json!({"ok":false,"error":e.to_string()})};
 writeln!(output,"{}",serde_json::to_string(&reply)?)?;output.flush()?;Ok(())
}
fn a9z_request_field<'a>(request:&'a Value,key:&str)->Res<&'a str>{request[key].as_str().ok_or_else(||format!("A9z missing or non-string {key}").into())}
fn a9z_exact_fields(request:&Value,fields:&[&str])->Res<()> {
 let m=request.as_object().ok_or("A9z request must be object")?;
 if m.len()!=fields.len()||fields.iter().any(|k|!m.contains_key(*k)){return Err("A9z malformed or extra stream request fields".into())}Ok(())
}
// Returns Some(close/error response) only after guard's immutable borrow is
// dropped, so caller can close actual Store before acknowledging completion.
// EOF during stream returns None, never a successful denominator receipt.
// Wrong stream ID and incomplete close refuse without advancing or dropping the stream.
fn a9z_stream_session<R:BufRead,W:Write>(store:&Store,open:&Value,input:&mut R,output:&mut W)->Res<Option<Res<Value>>>{
 let made=(||->Res<_>{
  a9z_exact_fields(open,&["op","id","ledger","world","raw"])?;
  store.a9z_batch_open(a9z_request_field(open,"id")?,a9z_request_field(open,"ledger")?,a9z_request_field(open,"world")?,a9z_request_field(open,"raw")?)
 })();
 let mut stream=match made{Ok(s)=>s,Err(e)=>return Ok(Some(Err(e)))};
 a9z_reply(output,Ok(stream.manifest()))?;
 while let Some(line)=a9v_bounded_line(input,4*1024*1024)?{
  let parsed=(||->Res<Value>{Ok(serde_json::from_str(&line?)?)})();
  let request=match parsed{Ok(r)=>r,Err(e)=>{a9z_reply(output,Err(e))?;continue}};
  match request["op"].as_str(){
   Some("a9z-stream-batch")=>{
    let result=(||->Res<Value>{
     a9z_exact_fields(&request,&["op","stream_id","offset","worlds"])?;
     let stream_id=a9z_request_field(&request,"stream_id")?;
     let offset:usize=request["offset"].as_u64().ok_or("A9z invalid stream offset")?.try_into()?;
     stream.evaluate_chunk(stream_id,offset,request["worlds"].clone())
    })();
    a9z_reply(output,result)?;
   }
   Some("a9z-stream-close")=>{
    let validated=(||->Res<&str>{a9z_exact_fields(&request,&["op","stream_id"])?;a9z_request_field(&request,"stream_id")})();
    match validated {
     Ok(id)=>match stream.ready_to_finish(id){Ok(())=>return Ok(Some(stream.finish(id))),Err(e)=>a9z_reply(output,Err(e))?},
     Err(e)=>a9z_reply(output,Err(e))?,
    }
   }
   // Includes another open, every evidence mutation/source correction, every
   // standalone query and every unrecognized op. No second Store::open here.
   _=>a9z_reply(output,Err("A9z pinned read-only stream permits only exact stream-batch/close requests".into()))?,
  }
 }
 // Dropping `stream` aborts incomplete evaluation and releases immutable loan.
 Ok(None)
}
fn a9z_serve(path:&Path)->Res<()> {
 let stdin=io::stdin();let mut input=stdin.lock();let mut stdout=io::stdout().lock();
 while let Some(line)=a9v_bounded_line(&mut input,4*1024*1024)?{
  let parsed=(||->Res<Value>{Ok(serde_json::from_str(&line?)?)})();
  let request=match parsed{Ok(r)=>r,Err(e)=>{a9z_reply(&mut stdout,Err(e))?;continue}};
  let op=match a9z_request_field(&request,"op"){Ok(o)=>o,Err(e)=>{a9z_reply(&mut stdout,Err(e))?;continue}};
  if op=="a9z-stream-open"{
   let store=match Store::a9z_open_read_only_locked(path){Ok(s)=>s,Err(e)=>{a9z_reply(&mut stdout,Err(e))?;continue}};
   let outcome=a9z_stream_session(&store,&request,&mut input,&mut stdout);store.close()?;
   match outcome?{Some(result)=>a9z_reply(&mut stdout,result)?,None=>return Ok(())}
   continue
  }
  let result=(||->Res<Value>{
   // Exact allowlist for pilot operations and designated adversarial controls.
   if !matches!(op,"a9z-source-pin"|"a9z-evidence-ingest"|"a9z-scene"|"a9z-start"|"a9z-status"|"a9z-next"|"a9z-observe"|"a9z-challenge"|"a9z-activate"|"a9z-apply"|"a9z-verify"|"a9z-batch"|"evidence-apply"|"evidence-view"|"a9y-apply"|"a9y-status"|"a9y-challenge"|"a9y-activate"|"a9x-scene"|"a9x-event-apply"|"a9x-event-status"|"a9x-event-challenge"|"a9x-event-activate"|"a9x-procedure-inventory"|"procedural-challenge"|"procedural-activate"){
    return Err("A9z operation not allowlisted outside a stream".into())
   }
   let mut store=Store::open(path)?;let result=dispatch(&mut store,&request);store.close()?;result
  })();
  a9z_reply(&mut stdout,result)?;
 }
 Ok(())
}
fn a10_question_dispatch(path:&Path,request:&Value)->Res<Value>{
 let op=request["op"].as_str().ok_or("A10 operation missing")?;
 let obj=request.as_object().ok_or("A10 request not object")?;
 let fields:&[&str]=match op{"question"=>&["op","request"],"verify-question"=>&["op","request","receipt"],"question-inventory"=>&["op"],_=>return Err("A10 operation not allowlisted".into())};
 if obj.len()!=fields.len()||fields.iter().any(|k|!obj.contains_key(*k)){return Err("A10 operation exact fields required".into())}
 let store=Store::question_open_read_only_locked(path)?;
 let result=match op{"question"=>store.question(request["request"].clone()),"verify-question"=>store.verify_question(request["request"].clone(),request["receipt"].clone()),"question-inventory"=>store.question_inventory(),_=>unreachable!()};store.close()?;result
}
fn a10_question_serve(path:&Path)->Res<()>{
 let stdin=io::stdin();let mut input=stdin.lock();let mut stdout=io::stdout().lock();
 while let Some(line)=a9v_bounded_line(&mut input,4*1024*1024)?{
  let result=(||->Res<Value>{let line=line?;let request=Store::question_parse_strict(line.as_bytes())?;a10_question_dispatch(path,&request)})();
  a9z_reply(&mut stdout,result)?;
 }
 Ok(())
}
// Dedicated local trusted issuance service. This does not alter ordinary
// question-serve or legacy dispatch; every request opens read-only and closes.
fn a10b_serve(path:&Path)->Res<()> {
 use research_engine::idea::A10bSession;
 let stdin=io::stdin();let mut input=stdin.lock();let mut stdout=io::stdout().lock();let mut session=A10bSession::default();
 while let Some(line)=a9v_bounded_line(&mut input,4*1024*1024)?{
  let result=(||->Res<Value>{
   let line=line?;let request=Store::question_parse_strict(line.as_bytes())?;
   let op=request["op"].as_str().ok_or("A10b operation missing")?;
   let obj=request.as_object().ok_or("A10b request not object")?;
   let fields:&[&str]=match op{
    "clarify-question"=>&["op","request"],
    "select-question"=>&["op","issuance_id","option_handle"],
    "verify-selected-question"=>&["op","request","selected_extent","receipt"],
    "question"|"verify-question"|"question-inventory"=>return a10_question_dispatch(path,&request),
    _=>return Err("A10b read-only operation not allowlisted".into()),
   };
   if obj.len()!=fields.len()||fields.iter().any(|k|!obj.contains_key(*k)){return Err("A10b operation exact fields required".into())}
   let store=Store::question_open_read_only_locked(path)?;
   let r=match op{
    "clarify-question"=>session.clarify_question(&store,request["request"].clone()),
    "select-question"=>session.select_question(&store,json!({"issuance_id":request["issuance_id"],"option_handle":request["option_handle"]})),
    "verify-selected-question"=>store.a10b_verify_selected(request["request"].clone(),request["selected_extent"].clone(),request["receipt"].clone()),
    _=>unreachable!(),
   };
   store.close()?;r
  })();
  a9z_reply(&mut stdout,result)?;
 }
 Ok(())
}
// Dedicated additive read-only A11-T typed finite table API. No language
// route, no arbitrary SQL, no candidate/gold data selection, no dispatch to
// legacy mutation/learning commands. Exact typed receipt may be verified.
fn a11_table_dispatch(path:&Path,request:&Value)->Res<Value>{
 let op=request["op"].as_str().ok_or("A11-T operation missing")?;
 let obj=request.as_object().ok_or("A11-T request not object")?;
 let fields:&[&str]=match op{"a11-table-eval"=>&["op","table","query"],"a11-table-verify"=>&["op","table","query","receipt"],_=>return Err("A11-T read-only operation not allowlisted".into())};
 if obj.len()!=fields.len()||fields.iter().any(|k|!obj.contains_key(*k)){return Err("A11-T operation exact fields required".into())}
 let store=Store::a11_table_open_read_only_locked(path)?;
 let result=match op{"a11-table-eval"=>store.a11_table_eval(request["table"].clone(),request["query"].clone()),"a11-table-verify"=>store.a11_table_verify(request["table"].clone(),request["query"].clone(),request["receipt"].clone()),_=>unreachable!()};
 store.close()?;result
}
fn a11_table_serve(path:&Path)->Res<()> {
 let stdin=io::stdin();let mut input=stdin.lock();let mut stdout=io::stdout().lock();
 while let Some(line)=a9v_bounded_line(&mut input,4*1024*1024)?{
  let result=(||->Res<Value>{let line=line?;let r=Store::a11_table_parse_wire(line.as_bytes(),4*1024*1024)?;a11_table_dispatch(path,&r)})();
  a9z_reply(&mut stdout,result)?;
 }
 Ok(())
}
fn a11_table_file(path:&Path,limit:usize)->Res<Value>{
 use std::io::Read;
 let m=fs::symlink_metadata(path)?;if !m.file_type().is_file()||m.len()>limit as u64{return Err("A11-T exact input file type/byte cap".into())}
 let mut b=Vec::new();fs::File::open(path)?.take(limit as u64+1).read_to_end(&mut b)?;
 Store::a11_table_parse_wire(&b,limit)
}
// Additive only: A12 typed authored finite snapshots, no raw English or
// evidence/learning mutations, independent conditional receipt verification.
fn a12_finite_dispatch(path:&Path,request:&Value)->Res<Value>{
 let op=request["op"].as_str().ok_or("A12 operation missing")?;
 let obj=request.as_object().ok_or("A12 request not object")?;
 let fields:&[&str]=match op{"a12-finite-eval"=>&["op","request"],"a12-finite-verify"=>&["op","request","receipt"],
 "a12-finite-batch"=>&["op","requests"],"a12-finite-verify-batch"=>&["op","requests","receipts"],_=>return Err("A12 read-only operation not allowlisted".into())};
 if obj.len()!=fields.len()||fields.iter().any(|k|!obj.contains_key(*k)){return Err("A12 operation exact fields required".into())}
 let store=Store::a12_finite_open_read_only_locked(path)?;
 let result=match op{
  "a12-finite-eval"=>store.a12_finite_eval(request["request"].clone()),
  "a12-finite-verify"=>store.a12_finite_verify(request["request"].clone(),request["receipt"].clone()),
  "a12-finite-batch"=>store.a12_finite_batch(request["requests"].clone()),
  "a12-finite-verify-batch"=>store.a12_finite_verify_batch(request["requests"].clone(),request["receipts"].clone()),
  _=>unreachable!()};
 store.close()?;result
}
fn a12_finite_serve(path:&Path)->Res<()>{
 let stdin=io::stdin();let mut input=stdin.lock();let mut stdout=io::stdout().lock();
 while let Some(line)=a9v_bounded_line(&mut input,4*1024*1024)?{
  let result=(||->Res<Value>{let line=line?;let r=Store::a12_finite_parse_wire(line.as_bytes(),4*1024*1024)?;a12_finite_dispatch(path,&r)})();
  a9z_reply(&mut stdout,result)?;
 }
 Ok(())
}

fn a12_raw_serve(path:&Path)->Res<()>{
 let stdin=io::stdin();let mut input=stdin.lock();let mut stdout=io::stdout().lock();
 while let Some(line)=a9v_bounded_line(&mut input,2*1024*1024)?{
  let result=(||->Res<Value>{
   let line=line?;let r=Store::a12_finite_parse_wire(line.as_bytes(),2*1024*1024)?;
   let op=r["op"].as_str().ok_or("raw operation missing")?;
   if op=="generation"{if r.as_object().map(|x|x.len())!=Some(1){return Err("generation exact fields required".into())}let s=Store::a12_finite_open_read_only_locked(path)?;let v=s.a12_raw_generation();s.close()?;return v}
   if !matches!(op,"start"|"extend"|"measure"|"status"|"next"|"apply"|"apply-batch"|"verify"|"audit-manifest"|"audit-chunk"){return Err("raw operation not allowlisted".into())}
   let mut s=if matches!(op,"start"|"extend"|"measure"){Store::open(path)?}else{Store::a12_finite_open_read_only_locked(path)?};
   let v=s.a12_raw_dispatch(r);s.close()?;v
  })();a9z_reply(&mut stdout,result)?;
 }Ok(())
}

fn a12_role_serve(path:&Path)->Res<()>{
 let stdin=io::stdin();let mut input=stdin.lock();let mut stdout=io::stdout().lock();
 while let Some(line)=a9v_bounded_line(&mut input,2*1024*1024)?{
  let result=(||->Res<Value>{
   let line=line?;let r=Store::a12_finite_parse_wire(line.as_bytes(),2*1024*1024)?;
   let op=r["op"].as_str().ok_or("role operation missing")?;
   if op=="generation"{
    if r.as_object().map(|x|x.len())!=Some(1){return Err("generation exact fields required".into())}
    let s=Store::a12_finite_open_read_only_locked(path)?;let v=s.a12_role_generation();s.close()?;return v
   }
   if !matches!(op,"start"|"measure"|"status"|"next"|"apply"|"verify"){return Err("role operation not allowlisted".into())}
   let mut s=if matches!(op,"start"|"measure"){Store::open(path)?}else{Store::a12_finite_open_read_only_locked(path)?};
   let v=s.a12_role_dispatch(r);s.close()?;v
  })();
  a9z_reply(&mut stdout,result)?;
 }
 Ok(())
}

fn main() -> Res<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let get = |i: usize| -> Res<&str> {
        args.get(i)
            .map(String::as_str)
            .ok_or_else(|| format!("missing argument {i}").into())
    };
    if args.is_empty() || args[0] == "--help" {
        println!("{USAGE}");
        return Ok(());
    }
    let path = PathBuf::from(get(0)?);
    let cmd = get(1)?;
    if cmd == "web" {
        return web::serve_web(
            &path,
            args.get(2).map(|p| p.parse()).transpose()?.unwrap_or(8765),
        );
    }
    if cmd == "serve" {
        return serve(&path);
    }
    if cmd == "a9t-serve" { return a9t_serve(&path); }
    if cmd == "a9x-serve" { return a9x_serve(&path); }
    if cmd == "a9y-serve" { return a9y_serve(&path); }
    if cmd == "a9z-serve" { return a9z_serve(&path); }
    if cmd == "question-serve" { return a10_question_serve(&path); }
    if cmd == "a10b-serve" { return a10b_serve(&path); }
    if cmd == "a11-table-serve" { return a11_table_serve(&path); }
    if matches!(cmd,"a11-table-eval"|"a11-table-verify") {
      let required=if cmd=="a11-table-eval"{4}else{5};if args.len()!=required{return Err("A11-T exact CLI argument count required".into())}
      let table=a11_table_file(Path::new(get(2)?),1024*1024)?;let query=a11_table_file(Path::new(get(3)?),1024*1024)?;
      let request=if cmd=="a11-table-eval"{json!({"op":cmd,"table":table,"query":query})}else{json!({"op":cmd,"table":table,"query":query,"receipt":a11_table_file(Path::new(get(4)?),2*1024*1024)?})};
      println!("{}",serde_json::to_string(&a11_table_dispatch(&path,&request)?)?);return Ok(())
    }

    if matches!(cmd,"verbnet-prior-register"|"verbnet-prior-summary"|"verbnet-prior-lookup"|"verbnet-prior-lookup-hash"|"verbnet-prior-verify"|"verbnet-prior-audit") {
        let n=match cmd{"verbnet-prior-register"=>5,"verbnet-prior-lookup"|"verbnet-prior-lookup-hash"=>3,"verbnet-prior-verify"=>4,_=>2};
        if args.len()!=n{return Err("VerbNet exact CLI argument count".into())}
        let mut s=if cmd=="verbnet-prior-register"{Store::open(&path)?}else{Store::verbnet_open_read_only_locked(&path)?};
        let v=match cmd{
          "verbnet-prior-register"=>s.verbnet_prior_register(Path::new(get(2)?),Path::new(get(3)?),Path::new(get(4)?)),
          "verbnet-prior-summary"=>s.verbnet_prior_summary(),
          "verbnet-prior-lookup"=>s.verbnet_prior_lookup(get(2)?),
          "verbnet-prior-lookup-hash"=>s.verbnet_prior_lookup_hash(get(2)?),
          "verbnet-prior-verify"=>s.verbnet_prior_verify(get(2)?,a11_table_file(Path::new(get(3)?),4*1024*1024)?),
          "verbnet-prior-audit"=>s.verbnet_prior_audit(),
          _=>unreachable!()
        };
        s.close()?;println!("{}",serde_json::to_string(&v?)?);return Ok(())
    }
    if cmd == "a12-raw-serve" { if args.len()!=2{return Err("A12 raw exact argument count".into())}return a12_raw_serve(&path); }
    if cmd == "a12-role-serve" { if args.len()!=2{return Err("A12 role exact argument count".into())}return a12_role_serve(&path); }
    if cmd=="a16-frame-store" {
      if args.len()!=3{return Err("A16 R3 exact CLI argument count".into())}
      let req=a11_table_file(Path::new(get(2)?),2*1024*1024)?;
      let op=req["op"].as_str().ok_or("A16 R3 operation")?;
      let fields:&[&str]=if op=="generation"{&["op"]}else{&["op","id","generation_sha256","payload"]};
      if !req.as_object().is_some_and(|o|o.len()==fields.len()&&fields.iter().all(|k|o.contains_key(*k))){return Err("A16 R3 exact CLI request fields".into())}
      if !fs::symlink_metadata(&path)?.file_type().is_file(){return Err("A16 R3 existing compatible Store file required".into())}
      let write=matches!(op,"import"|"revise"|"activate");
      if !write&&!matches!(op,"generation"|"status"|"propose-relative"|"verify-relative"){return Err("A16 R3 operation not allowlisted".into())}
      let mut store=if write{Store::open(&path)?}else{Store::question_open_read_only_locked(&path)?};
      let result=store.a16_frame_store(req);store.close()?;
      println!("{}",serde_json::to_string(&result?)?);return Ok(())
    }
    if cmd=="a16-frame-acquisition" {
      if args.len()!=3{return Err("A16 acquisition exact CLI argument count".into())}
      let req=a11_table_file(Path::new(get(2)?),2*1024*1024)?;
      let store=Store::question_open_read_only_locked(&path)?;
      let result=store.a16_frame_acquisition(req);store.close()?;
      println!("{}",serde_json::to_string(&result?)?);return Ok(())
    }
    if matches!(cmd,"a16-frame-relative-propose"|"a16-frame-relative-verify") {
      let required=if cmd=="a16-frame-relative-propose"{3}else{4};
      if args.len()!=required{return Err("A16 exact CLI argument count".into())}
      let req=a11_table_file(Path::new(get(2)?),4*1024*1024)?;
      let receipt=if cmd=="a16-frame-relative-verify"{Some(a11_table_file(Path::new(get(3)?),2*1024*1024)?)}else{None};
      let store=Store::question_open_read_only_locked(&path)?;
      let result=if let Some(r)=receipt{store.a16_frame_relative_verify(req,r)}else{store.a16_frame_relative_propose(req)};
      store.close()?;println!("{}",serde_json::to_string(&result?)?);return Ok(())
    }
    if matches!(cmd,"a15-relative-propose"|"a15-relative-verify") {
      let required=if cmd=="a15-relative-propose"{4}else{5};
      if args.len()!=required{return Err("A15 exact CLI argument count".into())}
      let receipt=if cmd=="a15-relative-verify"{Some(a11_table_file(Path::new(get(4)?),2*1024*1024)?)}else{None};
      let store=Store::question_open_read_only_locked(&path)?;
      let result=if let Some(r)=receipt{store.a15_relative_verify(get(2)?,get(3)?,r)}else{store.a15_relative_propose(get(2)?,get(3)?)};
      store.close()?;println!("{}",serde_json::to_string(&result?)?);return Ok(())
    }
    if matches!(cmd,"dialogue-intent-propose"|"dialogue-intent-verify") {
      let required=if cmd=="dialogue-intent-propose"{3}else{4};
      if args.len()!=required{return Err("A14 exact CLI argument count".into())}
      // Reuse the physically capped, strict duplicate-key-rejecting A11 wire
      // parser; no generic writable Store dispatch, no unbounded fs::read.
      let req=a11_table_file(Path::new(get(2)?),32*1024)?;
      let receipt=if cmd=="dialogue-intent-verify"{Some(a11_table_file(Path::new(get(3)?),2*1024*1024)?)}else{None};
      let s=Store::question_open_read_only_locked(&path)?;
      let result=if let Some(r)=receipt{s.dialogue_intent_verify(req,r)}else{s.dialogue_intent_propose(req)};
      s.close()?;println!("{}",serde_json::to_string(&result?)?);return Ok(())
    }
    if cmd == "a12-finite-serve" {
      if args.len()!=2{return Err("A12 finite service exact argument count".into())}
      return a12_finite_serve(&path);
    }
    if matches!(cmd,"a12-finite-eval"|"a12-finite-verify") {
      let required=if cmd=="a12-finite-eval"{3}else{4};
      if args.len()!=required{return Err("A12 finite exact CLI argument count".into())}
      let request=a11_table_file(Path::new(get(2)?),1024*1024)?;
      let req=if cmd=="a12-finite-eval"{json!({"op":cmd,"request":request})}else{
        json!({"op":cmd,"request":request,"receipt":a11_table_file(Path::new(get(3)?),2*1024*1024)?})
      };
      println!("{}",serde_json::to_string(&a12_finite_dispatch(&path,&req)?)?);return Ok(())
    }

    if matches!(cmd,"question"|"verify-question"|"question-inventory"|"question-book"){
      let load=|i:usize|->Res<Value>{let p=Path::new(get(i)?);let n=fs::metadata(p)?.len();if n>4*1024*1024{return Err("A10 request file limit".into())}Store::question_parse_strict(&fs::read(p)?)};
      let result=match cmd{
        "question"=>a10_question_dispatch(&path,&json!({"op":"question","request":load(2)?})),
        "verify-question"=>a10_question_dispatch(&path,&json!({"op":"verify-question","request":load(2)?,"receipt":load(3)?})),
        "question-inventory"=>a10_question_dispatch(&path,&json!({"op":"question-inventory"})),
        "question-book"=>{let s=Store::question_open_read_only_locked(&path)?;let r=s.question_book();s.close()?;r},_=>unreachable!()
      };
      println!("{}",serde_json::to_string(&result?)?);return Ok(())
    }

    if cmd == "a9v-context-serve" { return a9v_context_serve(&path); }
    if matches!(cmd,"a9w-directory-status"|"a9w-relevance-propose"|"a9w-relevance-replay"|"a13b-owner-closure-propose"|"a13b-owner-closure-replay"|"a13c-owner-closure-measure"|"a13c-owner-closure-measure-replay"|"a13c-owner-closure-indexed"|"a13c-owner-closure-indexed-replay") {
        let mut diagnostic=research_engine::idea::A9wDiagnostic::open(&path,Path::new(get(2)?))?;
        let result=match cmd{
            "a9w-directory-status"=>diagnostic.status(),
            "a9w-relevance-propose"=>diagnostic.propose(get(3)?),
            "a9w-relevance-replay"=>diagnostic.replay(get(3)?,a9w_read_receipt(Path::new(get(4)?))?),
            "a13b-owner-closure-propose"=>diagnostic.owner_closure_propose(get(3)?),
            "a13b-owner-closure-replay"=>diagnostic.owner_closure_replay(get(3)?,a9w_read_receipt(Path::new(get(4)?))?),
            "a13c-owner-closure-measure"=>diagnostic.owner_closure_measure(get(3)?),
            "a13c-owner-closure-measure-replay"=>diagnostic.owner_closure_measure_replay(get(3)?,a9w_read_receipt(Path::new(get(4)?))?),
            "a13c-owner-closure-indexed"=>diagnostic.owner_closure_indexed(get(3)?),
            "a13c-owner-closure-indexed-replay"=>diagnostic.owner_closure_indexed_replay(get(3)?,a9w_read_receipt(Path::new(get(4)?))?),
            _=>unreachable!()
        };
        diagnostic.close()?;
        println!("{}",serde_json::to_string(&result?)?);
        return Ok(())
    }
    let mut store = Store::open(&path)?;
    if cmd=="reading-batch" {
        store.reading_batch(io::BufReader::new(fs::File::open(get(2)?)?),io::stdout().lock())?;
        return store.close()
    }
    if cmd=="a7b-gate" {
        // Input-only controlled contrast evaluation. Each exact document is
        // persisted once using actual decoder and Grafeo, not scored here.
        // Multi-sentence documents unsupported by this single-slice parser
        // safely abstain; no oracle-selected target or generated name list.
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct InputRow{id:String,document_id:String,text:String}
        let input=io::BufReader::new(fs::File::open(get(2)?)?);
        let mut writer=io::stdout().lock();
        let mut rows=std::collections::BTreeSet::new();
        let mut docs=std::collections::BTreeSet::new();
        for line in input.lines(){
            let row:InputRow=serde_json::from_str(&line?)?;
            if !rows.insert(row.id.clone())||!docs.insert(row.document_id.clone()){return Err("duplicate evaluation row/document".into())}
            let observation=store.discourse_observe_a7b(&row.document_id,vec![row.text])?;
            let projection=store.discourse_role_projection(&row.document_id)?;
            let events=projection["events"].as_array().ok_or("projection events")?;
            let mut prediction=json!({"id":row.id,"status":"unsupported_parse"});
            if events.len()==1 {
                let event=&events[0];
                let roles=&event["roles"];
                if roles["agent"].is_object()&&roles["theme"].is_object(){
                    let complete=roles["agent"]["reference_resolved"]==true&&roles["theme"]["reference_resolved"]==true;
                    if complete{
                        prediction["status"]=json!("candidate");
                        prediction["event"]=json!({"predicate":event["predicate"],"predicate_span":{"start_byte":event["predicate_span"]["start_byte"],"end_byte":event["predicate_span"]["end_byte"]},"roles":roles});
                        prediction["reference_status"]=json!("document_local");
                    } else {prediction["status"]=json!("missing_reference");}
                }else{prediction["status"]=json!("binding_error");}
            }else if events.len()>1{prediction["status"]=json!("ambiguous");}
            else if let Some(reason)=observation["snapshot"]["observations"][0]["chart_candidate"]["reason"].as_str(){
                if reason=="no_complete_evidenced_event_shape"{prediction["status"]=json!("syntax_error")}
                else if reason=="no_compatible_learned_semantic_chart"{prediction["status"]=json!("unsupported_parse")}
                prediction["diagnostic"]=json!(reason);
            }
            writeln!(writer,"{}",serde_json::to_string(&prediction)?)?;
        }
        writer.flush()?;return store.close()
    }
    if cmd=="a7f-eval" {
        // Input-only independent human role evaluation. Project every actual
        // raw decoder candidate without using gold, token indices or POS tags
        // supplied externally. No graph mutations or lexical learning.
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct InputRow{id:String,text:String}
        let input=io::BufReader::new(fs::File::open(get(2)?)?);
        let mut writer=io::stdout().lock();
        let mut ids=std::collections::BTreeSet::new();
        for line in input.lines(){
            let row:InputRow=serde_json::from_str(&line?)?;
            if !ids.insert(row.id.clone()){return Err("duplicate A7f evaluation input row".into())}
            let actual=store.a7f_decode(&row.text)?;
            let span=|v:&Value|->Res<Value>{
                let lo=v["start_byte"].as_u64().ok_or("missing decoder span start")?;let hi=v["end_byte"].as_u64().ok_or("missing decoder span end")?;
                let lo:usize=lo.try_into()?;let hi:usize=hi.try_into()?;
                if lo>=hi||row.text.get(lo..hi)!=v["surface"].as_str(){return Err("decoder span does not match exact input".into())}
                Ok(json!([lo,hi]))
            };
            let mut candidates=vec![];
            for c in actual["candidates"].as_array().ok_or("missing actual candidates")?{
                let mut args=vec![];
                for a in c["arguments"].as_array().ok_or("missing actual role arguments")?{
                    args.push(json!({"role":a["role"],"head":span(&a["mention"]["head"])?,"phrase":span(&a["mention"])?,"identity_resolved":a["mention"]["identity_resolved"]}));
                }
                let digest=format!("{:x}",<sha2::Sha256 as sha2::Digest>::digest(serde_json::to_vec(c)?));
                candidates.push(json!({"lemma":c["predicate"]["lemma"],"roleset":c["roleset"],"voice":c["voice"],"predicate":span(&c["predicate"]["span"])?,"args":args,
                    "candidate_sha256":digest,"support_documents":c["evidence"]["support_documents"],"world_commitment":c["world_commitment"]}));
            }
            let pred=json!({"id":row.id,"status":actual["status"],"reason":actual["reason"],"candidates":candidates,"selected_roleset":actual["selected_roleset"],"selected_role_mapping":actual["selected_role_mapping"],"world_commitment":actual["world_commitment"]});
            writeln!(writer,"{}",serde_json::to_string(&pred)?)?;
        }
        writer.flush()?;return store.close()
    }
    if cmd=="a6-eval" {
        // Test harness, actual integrated Store APIs. This entry point receives
        // only input rows, never gold worlds or labels. Use an isolated copy.
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct InputRow {id:String,premise:Vec<String>,hypothesis:String}
        let input=io::BufReader::new(fs::File::open(get(2)?)?);
        let mut writer=io::stdout().lock();
        let mut ids=std::collections::BTreeSet::new();
        for line in input.lines(){
            let row:InputRow=serde_json::from_str(&line?)?;
            if !ids.insert(row.id.clone()){return Err("duplicate evaluation row".into())}
            let observation=store.document_observe(&row.id,row.premise)?;
            let result=store.document_query(&row.id,&row.hypothesis)?;
            let complete=observation["abstained"].as_u64()==Some(0);
            let strict=complete && observation["lexical_prior_unresolved"]!=true && result["lexical_prior_unresolved"]!=true;
            let label=if !strict{"abstain"}else{match result["status"].as_str(){
              Some("supported_by_passage")=>"entails",
              Some("contradicted_by_passage")=>"contradicts",
              Some("missing_evidence")=>"unknown",
              Some("ambiguous_reference")=>"ambiguous",
              _=>"abstain"
            }};
            let mut prediction=json!({"id":row.id,"label":label,"observation":observation,"result":result});
            if complete && prediction["observation"].get("worlds").is_some_and(|v|v.is_array()){prediction["worlds"]=prediction["observation"]["worlds"].clone();}
            writeln!(writer,"{}",serde_json::to_string(&prediction)?)?;
        }
        writer.flush()?;
        return store.close()
    }
    let out = match cmd {
        "reading-train" => store.reading_train(io::BufReader::new(fs::File::open(get(2)?)?),get(3)?)?,
        "read" => store.read_question(get(2)?,get(3)?)?,
        "a13-passage-segments" => store.a13_passage_segments(get(2)?)?,
        "a9-read-evidence" => store.a9_read_evidence(get(2)?,get(3)?)?,
        "a9-read-evidence-references" => store.a9_read_evidence_references(get(2)?,get(3)?)?,
        "a9-read-evidence-named-hypotheses" => store.a9_read_evidence_named_hypotheses(get(2)?,get(3)?)?,
        "a9-read-evidence-windows" => store.a9_read_evidence_windows(get(2)?,get(3)?)?,
        "a9-read-evidence-windows-attention" => store.a9_read_evidence_windows_attention(get(2)?,get(3)?,read(get(4)?)?)?,
        "a9-attention-plan" => store.a9_attention_plan(get(2)?,get(3)?,read(get(4)?)?)?,
        "a9-attention-next" => store.a9_attention_next(read(get(2)?)?)?,
        "a9-attention-train" => store.a9_attention_train(get(2)?,read(get(3)?)?)?,
        "a9-attention-status" => store.a9_attention_status(get(2)?)?,
        "a9-attention-challenge" => store.a9_attention_challenge(get(2)?,get(3)?,read(get(4)?)?)?,
        "quantifier-start" => store.quantifier_start(get(2)?,read(get(3)?)?)?,
        "quantifier-next" => store.quantifier_next(get(2)?)?,
        "quantifier-feedback" => store.quantifier_feedback(get(2)?,read(get(3)?)?)?,
        "quantifier-challenge" => store.quantifier_challenge(get(2)?,read(get(3)?)?)?,
        "quantifier-status" => store.quantifier_status(get(2)?)?,
        "quantifier-activate" => store.quantifier_activate(get(2)?)?,
        "quantifier-apply" => store.quantifier_apply(get(2)?,read(get(3)?)?)?,
        "quantifier-verify" => store.quantifier_verify(get(2)?,read(get(3)?)?,read(get(4)?)?)?,
        "quantifier-simulate" => store.quantifier_simulate(get(2)?,read(get(3)?)?,get(4)?)?,
        "structured-scene-propose" => store.structured_scene_propose(get(2)?,get(3)?)?,
        "structured-scene-project" => store.structured_scene_project(read(get(2)?)?)?,
        "structured-scene-link" => store.structured_scene_link(read(get(2)?)?)?,
        "structured-scene-verify-link" => store.structured_scene_verify_link(read(get(2)?)?,read(get(3)?)?)?,
        "grounded-operator-propose" => store.grounded_operator_propose(get(2)?)?,
        "grounded-operator-prepare" => store.grounded_operator_prepare(read(get(2)?)?)?,
        "grounded-operator-verify" => store.grounded_operator_verify(read(get(2)?)?,read(get(3)?)?)?,
        "grounded-operator-record" => store.grounded_operator_record(read(get(2)?)?)?,
        "grounded-operator-status" => store.grounded_operator_status(get(2)?)?,
        "procedural-catalog" => store.procedural_catalog_summary()?,
        "procedural-start" => store.procedural_start(get(2)?,read(get(3)?)?)?,
        "procedural-status" => store.procedural_status(get(2)?)?,
        "procedural-history" => store.procedural_measurement_history(get(2)?)?,
        "procedural-next" => store.procedural_next(get(2)?)?,
        "procedural-observe" => store.procedural_observe(get(2)?,read(get(3)?)?)?,
        "procedural-challenge" => store.procedural_challenge(get(2)?,read(get(3)?)?)?,
        "procedural-activate" => store.procedural_activate(get(2)?)?,
        "procedural-apply" => store.procedural_apply(get(2)?,read(get(3)?)?)?,
        "procedural-verify" => store.procedural_verify(get(2)?,read(get(3)?)?,read(get(4)?)?)?,
        "procedural-counterexample" => store.procedural_counterexample(get(2)?,get(3)?)?,
        "procedural-simulate" => store.procedural_simulate(get(2)?,read(get(3)?)?,get(4)?)?,
        "grounded-procedural-start" => store.grounded_procedural_start(read(get(2)?)?)?,
        "grounded-procedural-status" => store.grounded_procedural_status(get(2)?)?,
        "grounded-procedural-next" => store.grounded_procedural_next(get(2)?)?,
        "grounded-procedural-observe" => store.grounded_procedural_observe(get(2)?,get(3)?,read(get(4)?)?)?,
        "grounded-procedural-challenge" => store.grounded_procedural_challenge(get(2)?,read(get(3)?)?)?,
        "grounded-procedural-activate" => store.grounded_procedural_activate(get(2)?)?,
        "grounded-procedural-apply" => store.grounded_procedural_apply(read(get(2)?)?)?,
        "grounded-procedural-verify" => store.grounded_procedural_verify(read(get(2)?)?,read(get(3)?)?)?,
        "a9r-catalog-register" => store.a9r_catalog_register(read(get(2)?)?)?,
        "a9r-catalog-status" => store.a9r_catalog_status()?,
        "a9r-lattice-propose" => store.a9r_lexical_lattice_json(get(2)?)?,
        "a9r-lattice-replay" => store.a9r_lexical_lattice_verify_json(get(2)?,read(get(3)?)?)?,
        "a9r-compose-propose" => store.a9r_compose_propose(get(2)?)?,
        "a9r-compose-replay" => store.a9r_compose_replay(get(2)?,read(get(3)?)?)?,
        "a9s-catalog-build" => store.a9s_catalog_build()?,
        "a9s-catalog-status" => store.a9s_catalog_status()?,
        "a9s-catalog-full-audit" => store.a9s_catalog_full_audit()?,
        "a9s-compose-propose" => store.a9s_compose_propose(get(2)?)?,
        "a9s-compose-replay" => store.a9s_compose_replay(get(2)?,read(get(3)?)?)?,
        "a9s-lattice-propose" => store.a9s_lexical_lattice_json(get(2)?)?,
        "a9s-lattice-replay" => store.a9s_lexical_lattice_verify_json(get(2)?,read(get(3)?)?)?,
        "scope-neutral-scene-project" => store.scope_neutral_scene_project(read(get(2)?)?)?,
        "scope-neutral-scene-verify" => store.scope_neutral_scene_verify(read(get(2)?)?,read(get(3)?)?)?,
        "scope-controller-run" => store.scope_controller_run(read(get(2)?)?)?,
        "scope-controller-verify" => store.scope_controller_verify(read(get(2)?)?,read(get(3)?)?)?,
        "a9t-wrapper-register" => store.a9t_wrapper_register(Path::new(get(2)?),Path::new(get(3)?))?,
        "a9t-wrapper-status" => store.a9t_wrapper_status()?,
        "a9t-star-register" => store.a9t_star_register(Path::new(get(2)?),Path::new(get(3)?))?,
        "a9t-star-status" => store.a9t_star_status()?,
        "a9t-compose-propose" => store.a9t_compose_propose(get(2)?)?,
        "a9t-compose-replay" => store.a9t_compose_replay(get(2)?,read(get(3)?)?)?,
        "a9x-scene-ingest" => store.a9x_scene_ingest(get(2)?,a9w_read_receipt(Path::new(get(3)?))?)?,
        "a9x-scene" => store.a9x_scene_view(get(2)?,get(3)?)?,
        "a9x-procedure-inventory" => store.a9x_procedure_inventory_report()?,
        "a9x-event-start" => store.a9x_event_start(get(2)?,get(3)?,get(4)?,get(5)?)?,
        "a9x-event-status" => store.a9x_event_status(get(2)?)?,
        "a9x-event-next" => store.a9x_event_next(get(2)?)?,
        "a9x-event-observe" => store.a9x_event_observe(get(2)?,a9w_read_receipt(Path::new(get(3)?))?)?,
        "a9x-event-challenge" => store.a9x_event_challenge(get(2)?,a9w_read_receipt(Path::new(get(3)?))?)?,
        "a9x-event-activate" => store.a9x_event_activate(get(2)?)?,
        "a9x-event-apply" => store.a9x_event_apply(get(2)?,get(3)?,get(4)?,get(5)?)?,
        "a9x-event-verify" => store.a9x_event_verify(get(2)?,get(3)?,get(4)?,get(5)?,a9w_read_receipt(Path::new(get(6)?))?)?,
        "a9x-event-batch" => store.a9x_event_batch(get(2)?,a9w_read_receipt(Path::new(get(3)?))?)?,
        "a9y-source-pin" => store.a9y_source_pin(get(2)?)?,
        "a9y-start" => store.a9y_factor_start(get(2)?,a9w_read_receipt(Path::new(get(3)?))?,get(4)?,get(5)?,get(6)?)?,
        "a9y-status" => store.a9y_factor_status(get(2)?)?,
        "a9y-next" => store.a9y_factor_next(get(2)?)?,
        "a9y-observe" => store.a9y_factor_observe(get(2)?,a9w_read_receipt(Path::new(get(3)?))?)?,
        "a9y-challenge" => store.a9y_factor_challenge(get(2)?,a9w_read_receipt(Path::new(get(3)?))?)?,
        "a9y-activate" => store.a9y_factor_activate(get(2)?)?,
        "a9y-apply" => store.a9y_factor_apply(get(2)?,get(3)?,get(4)?,get(5)?)?,
        "a9y-verify" => store.a9y_factor_verify(get(2)?,get(3)?,get(4)?,get(5)?,a9w_read_receipt(Path::new(get(6)?))?)?,
        "a9y-batch" => store.a9y_factor_batch(get(2)?,get(3)?,get(4)?,get(5)?,a9w_read_receipt(Path::new(get(6)?))?)?,
// STAGED insertion after existing cmd handling in canonical bin/idea.rs:
// if cmd == "a9z-serve" { return a9z_serve(&path); }
// CLI match cases for bounded receipt files; stream state only JSON-lines.
        "a9z-source-pin" => store.a9z_source_pin(get(2)?)?,
        "a9z-evidence-ingest" => store.a9z_evidence_ingest(get(2)?,a9w_read_receipt(Path::new(get(3)?))?)?,
        "a9z-scene" => store.a9z_scene_view(get(2)?,get(3)?)?,
        "a9z-start" => store.a9z_start(get(2)?,get(3)?,get(4)?,get(5)?,get(6)?)?,
        "a9z-status" => store.a9z_status(get(2)?)?,
        "a9z-next" => store.a9z_next(get(2)?)?,
        "a9z-observe" => store.a9z_observe(get(2)?,a9w_read_receipt(Path::new(get(3)?))?)?,
        "a9z-challenge" => store.a9z_challenge(get(2)?,a9w_read_receipt(Path::new(get(3)?))?)?,
        "a9z-activate" => store.a9z_activate(get(2)?)?,
        "a9z-apply" => store.a9z_apply(get(2)?,get(3)?,get(4)?,get(5)?)?,
        "a9z-verify" => store.a9z_verify(get(2)?,get(3)?,get(4)?,get(5)?,a9w_read_receipt(Path::new(get(6)?))?)?,
        "a9z-batch" => store.a9z_batch(get(2)?,get(3)?,get(4)?,get(5)?,a9w_read_receipt(Path::new(get(6)?))?)?,
        "a9v-owner-audit" => store.a9v_legacy_owner_audit()?,
        "a9v-owner-replay" => store.a9v_legacy_owner_replay(read(get(2)?)?)?,
        "a9u-compose-propose" => store.a9u_compose_propose(get(2)?)?,
        "a9u-compose-replay" => store.a9u_compose_replay(get(2)?,read(get(3)?)?)?,
        "a9u-reader-syntax-evidence" => store.a9u_reader_syntax_evidence(get(2)?)?,
        "a9u-reader-syntax-replay" => store.a9u_reader_syntax_replay(get(2)?,a9w_read_receipt(Path::new(get(3)?))?)?,
        "scope-behavior-catalog" => store.scope_behavior_catalog(get(2)?)?,
        "scope-behavior-catalog-verify" => store.scope_behavior_catalog_verify(read(get(2)?)?)?,
        "scope-behavior-controller-run" => store.scope_behavior_controller_run(read(get(2)?)?)?,
        "scope-behavior-controller-verify" => store.scope_behavior_controller_verify(read(get(2)?)?,read(get(3)?)?)?,
        "a9q-local-question-prior-register" => store.a9q_local_question_prior_register(read(get(2)?)?)?,
        "a9q-local-question-prior-status" => store.a9q_local_question_prior_status()?,
        "a9q-local-question-prior-propose" => store.a9q_local_question_prior_propose(get(2)?)?,
        "a9q-local-question-prior-verify" => store.a9q_local_question_prior_verify(get(2)?,read(get(3)?)?)?,
        "question-grammar-start" => store.question_grammar_start(get(2)?,read(get(3)?)?)?,
        "question-grammar-observe" => store.question_grammar_observe(get(2)?,read(get(3)?)?)?,
        "question-grammar-status" => store.question_grammar_status(get(2)?)?,
        "question-grammar-propose" => store.question_grammar_propose(get(2)?,get(3)?)?,
        "question-grammar-replay" => store.question_grammar_replay(get(2)?,read(get(3)?)?,read(get(4)?)?)?,
        "a9q-morphology-catalog" => store.a9q_morphology_catalog()?,
        "a9q-question-candidate-propose" => store.a9q_question_candidate_propose(read(get(2)?)?)?,
        "a9q-question-candidate-verify" => store.a9q_question_candidate_verify(read(get(2)?)?,read(get(3)?)?)?,
        "a9q-morphology-propose" => store.a9q_morphology_propose(get(2)?)?,
        "a9q-morphology-verify" => store.a9q_morphology_verify(get(2)?,read(get(3)?)?)?,
        "opaque-count-answer-start" => store.opaque_count_answer_start(get(2)?,read(get(3)?)?)?,
        "opaque-count-answer-world" => store.opaque_count_answer_world(get(2)?,read(get(3)?)?)?,
        "opaque-count-answer-prepare" => store.opaque_count_answer_prepare(get(2)?,read(get(3)?)?)?,
        "opaque-count-answer-observe" => store.opaque_count_answer_observe(get(2)?,read(get(3)?)?)?,
        "opaque-count-answer-verify-measurement" => store.opaque_count_answer_verify_measurement(get(2)?,read(get(3)?)?,read(get(4)?)?)?,
        "opaque-count-answer-status" => store.opaque_count_answer_status(get(2)?)?,
        "opaque-count-answer-activate" => store.opaque_count_answer_activate(get(2)?)?,
        "opaque-count-answer-apply" => store.opaque_count_answer_apply(get(2)?,read(get(3)?)?)?,
        "opaque-count-answer-verify" => store.opaque_count_answer_verify(get(2)?,read(get(3)?)?,read(get(4)?)?)?,
        "nat-count-question-syntax-propose" => store.nat_count_question_syntax_propose(get(2)?)?,
        "nat-count-question-scene-project" => store.nat_count_question_scene_project(read(get(2)?)?)?,
        "nat-count-question-scene-verify" => store.nat_count_question_scene_verify(read(get(2)?)?,read(get(3)?)?)?,
        "nat-count-feasibility" => store.nat_count_feasibility(get(2)?,read(get(3)?)?)?,
        "nat-count-feasibility-verify" => store.nat_count_feasibility_verify(get(2)?,read(get(3)?)?,read(get(4)?)?)?,
        "nat-count-intervention-generate" => store.nat_count_intervention_generate(read(get(2)?)?)?,
        "nat-count-intervention-verify" => store.nat_count_intervention_verify(read(get(2)?)?,read(get(3)?)?)?,
        "nat-count-syntax-propose" => store.nat_count_syntax_propose(get(2)?)?,
        "nat-count-scene-project" => store.nat_count_scene_project(read(get(2)?)?)?,
        "nat-count-scene-verify" => store.nat_count_scene_verify(read(get(2)?)?,read(get(3)?)?)?,
        "nat-count-grounded-start" => store.nat_count_grounded_start(get(2)?,read(get(3)?)?)?,
        "nat-count-grounded-observe" => store.nat_count_grounded_observe(get(2)?,read(get(3)?)?)?,
        "nat-count-grounded-status" => store.nat_count_grounded_status(get(2)?)?,
        "nat-count-grounded-verify" => store.nat_count_grounded_verify(get(2)?,read(get(3)?)?,read(get(4)?)?)?,
        "nat-count-catalog" => store.nat_count_catalog(get(2)?.parse::<usize>()?)?,
        "nat-count-start" => store.nat_count_start(get(2)?,read(get(3)?)?)?,
        "nat-count-status" => store.nat_count_status(get(2)?)?,
        "nat-count-next" => store.nat_count_next(get(2)?,read(get(3)?)?)?,
        "nat-count-observe" => store.nat_count_observe(get(2)?,read(get(3)?)?)?,
        "nat-count-challenge" => store.nat_count_challenge(get(2)?,read(get(3)?)?)?,
        "nat-count-activate" => store.nat_count_activate(get(2)?)?,
        "nat-count-apply" => store.nat_count_apply(get(2)?,read(get(3)?)?)?,
        "nat-count-verify" => store.nat_count_verify(get(2)?,read(get(3)?)?,read(get(4)?)?)?,
        "procedure-inquiries" => store.procedure_inquiries()?,
        "procedure-list" => store.procedure_list()?,
        "procedure-discover" => store.procedure_discover(serde_json::from_value(read(get(2)?)?)?)?,
        "procedure-promote" => store.procedure_promote(read(get(2)?)?)?,
        "procedure-status" => store.procedure_status(get(2)?)?,
        "procedure-compose" => store.procedure_compose(read(get(2)?)?)?,
        "procedure-apply" => store.procedure_apply(get(2)?,read(get(3)?)?)?,
        "procedure-verify" => store.procedure_verify(get(2)?,read(get(3)?)?,read(get(4)?)?)?,
        "a9e-logic-propose" => store.a9e_logic_propose(get(2)?)?,
        "a9e-logic-infer" => store.a9e_logic_infer(read(get(2)?)?)?,
        "a9e-logic-verify-english" => store.a9e_logic_verify_english(read(get(2)?)?,read(get(3)?)?)?,
        "a9e-logic-check-typed" => store.a9e_logic_check_typed(read(get(2)?)?)?,
        "a9e-logic-verify" => store.a9e_logic_verify(read(get(2)?)?,read(get(3)?)?)?,
        "discourse-observe" => store.discourse_observe(get(2)?,read(get(3)?)?)?,
        "discourse-view" => store.discourse_view(get(2)?)?,
        "discourse-observe-a7b" => store.discourse_observe_a7b(get(2)?,read(get(3)?)?)?,
        "discourse-role-projection" => store.discourse_role_projection(get(2)?)?,
        "discourse-resolve-proposals" => store.discourse_resolve_proposals(get(2)?,read(get(3)?)?)?,
        "discourse-query" => store.discourse_query(get(2)?,read(get(3)?)?)?,
        "syntax-register" => store.syntax_register(Path::new(get(2)?),Path::new(get(3)?))?,
        "syntax-summary" => store.syntax_summary()?,
        "ewt-lexicon-summary" => store.ewt_lexicon_summary()?,
        "syntax-probe" => store.syntax_probe(get(2)?)?,
        "ewt-lexicon-register" => store.ewt_lexicon_register(Path::new(get(2)?),Path::new(get(3)?))?,
        "ewt-lexicon-lookup" => store.ewt_lexicon_lookup(get(2)?)?,
        "a7b-decode" => store.a7b_decode(get(2)?)?,
        "evidence-init" => store.evidence_init(get(2)?)?,
        "evidence-apply" => store.evidence_apply(get(2)?,read(get(3)?)?)?,
        "evidence-view" => store.evidence_view(get(2)?)?,
        "evidence-assess" => store.evidence_assess(get(2)?,read(get(3)?)?)?,
        "evidence-hypotheses-register" => store.evidence_hypotheses_register(get(2)?,get(3)?,read(get(4)?)?)?,
        "evidence-next" => store.evidence_next(get(2)?,get(3)?,read(get(4)?)?)?,
        "a7c-negation" => store.a7c_negation(get(2)?)?,
        "a7h-scope-propose" => store.a7h_scope_propose(get(2)?)?,
        "a7h-scope-acquire" => store.a7h_scope_acquire(get(2)?,get(3)?,read(get(4)?)?)?,
        "a7h-scope-status" => store.a7h_scope_status(get(2)?)?,
        "a7h-scope-apply" => store.a7h_scope_apply(get(2)?,get(3)?,get(4)?,read(get(5)?)?)?,
        "role-prior-register" => store.role_prior_register(Path::new(get(2)?),Path::new(get(3)?))?,
        "role-prior-summary" => store.role_prior_summary()?,
        "role-prior-probe" => store.role_prior_probe(get(2)?)?,
        "roleset-metadata-register" => store.roleset_metadata_register(Path::new(get(2)?),Path::new(get(3)?))?,
        "roleset-metadata-summary" => store.roleset_metadata_summary()?,
        "roleset-metadata-lookup" => store.roleset_metadata_lookup(get(2)?)?,
        "roleset-metadata-by-id" => store.roleset_metadata_by_id(get(2)?)?,
        "discourse-deduce" => store.discourse_deduce(get(2)?,read(get(3)?)?)?,
        "discourse-question" => store.discourse_question(get(2)?,get(3)?,args.get(4).map(String::as_str))?,
        "discourse-question-a13" => store.discourse_question_a13(get(2)?,get(3)?,args.get(4).map(String::as_str))?,
        "discourse-question-a13b" => store.discourse_question_a13b(get(2)?,get(3)?)?,
        "discourse-verify-witnesses" => store.discourse_verify_witnesses(get(2)?,read(get(3)?)?,read(get(4)?)?)?,
        "negation-scope-start" => store.negation_scope_start(get(2)?)?,
        "negation-scope-next" => store.negation_scope_next(get(2)?)?,
        "negation-scope-status" => store.negation_scope_status(get(2)?)?,
        "negation-scope-feedback" => store.negation_scope_feedback(get(2)?,get(3)?,get(4)?.parse()?)?,
        "negation-scope-challenge" => store.negation_scope_challenge(get(2)?,get(3)?,get(4)?.parse()?)?,
        "negation-scope-activate" => store.negation_scope_activate(get(2)?)?,
        "negation-scope-simulate" => store.negation_scope_simulate(get(2)?)?,
        "negation-scope-apply" => store.negation_scope_apply(get(2)?,read(get(3)?)?,read(get(4)?)?)?,
        "context-register" => store.context_register(get(2)?,read(get(3)?)?)?,
        "context-bind" => store.context_bind(get(2)?,get(3)?,get(4)?,get(5)?.parse()?,get(6)?)?,
        "context-start" => store.context_start(get(2)?,get(3)?,get(4)?,get(5)?,read(get(6)?)?)?,
        "context-next" => store.context_next(get(2)?,true)?,
        "context-passive" => store.context_next(get(2)?,false)?,
        "context-feedback" => store.context_feedback(get(2)?,get(3)?,get(4)?,get(5)?,get(6)?.parse()?,true)?,
        "context-activate" => store.context_activate(get(2)?)?,
        "context-member" => store.context_member(get(2)?,get(3)?,get(4)?,get(5)?,read(get(6)?)?)?,
        "a7f-decode" => store.a7f_decode(get(2)?)?,
        "a7f-semantics" => store.a7f_semantics(get(2)?)?,
        "role-document-observe" => store.role_document_observe(get(2)?,read(get(3)?)?)?,
        "role-document-view" => store.role_document_view(get(2)?)?,
        "role-document-probe" => store.role_document_probe(get(2)?,read(get(3)?)?)?,
        "role-reference-status" => store.role_reference_status(get(2)?,get(3)?)?,
        "role-reference-next" => store.role_reference_next(get(2)?,get(3)?)?,
        "role-reference-pair" => store.role_reference_pair(get(2)?,get(3)?,get(4)?)?,
        "role-reference-feedback" => store.role_reference_feedback(get(2)?,read(get(3)?)?)?,
        "role-reference-verify" => store.role_reference_verify(get(2)?,read(get(3)?)?)?,
        "boundary-start" => store.boundary_start(get(2)?,read(get(3)?)?)?,
        "boundary-world" => store.boundary_world(get(2)?,get(3)?,get(4)?,get(5)?.parse()?)?,
        "boundary-experiment" => store.boundary_experiment(get(2)?,read(get(3)?)?)?,
        "boundary-measure" => store.boundary_measure(get(2)?,read(get(3)?)?)?,
        "boundary-status" => store.boundary_status(get(2)?)?,
        "boundary-next" => store.boundary_next(get(2)?)?,
        "boundary-activate" => store.boundary_activate(get(2)?)?,
        "boundary-infer" => store.boundary_infer(get(2)?,get(3)?)?,
        "boundary-bind" => store.boundary_bind(get(2)?,get(3)?)?,
        "boundary-member" => store.boundary_member(get(2)?,get(3)?,get(4)?)?,
        "boundary-ask-english" => store.boundary_ask_english(get(2)?,get(3)?)?,
        "chart-register" => store.chart_register(Path::new(get(2)?))?,
        "chart-parse" => store.chart_parse(get(2)?)?,
        "chart-compare" => store.chart_compare(get(2)?,get(3)?)?,
        "document-observe" => store.document_observe(get(2)?,read(get(3)?)?)?,
        "document-query" => store.document_query(get(2)?,get(3)?)?,
        "init" | "inspect" => store.inspect(),
        "snapshot-audit" => store.snapshot_audit()?,
        "snapshot-export-public-seed" => store.snapshot_export_public_seed(Path::new(get(2)?),get(3)?)?,
        "ewt-lexicon-export-public" => store.ewt_lexicon_export_public_artifact(Path::new(get(2)?))?,
        "overview" => store.workspace_view()?,
        "world" => store.observation_view(get(2)?)?,
        "import" => store.import(Path::new(get(2)?), Path::new(get(3)?))?,
        "observe" => store.observe_json(get(2)?, read(get(3)?)?)?,
        "explain" => store.explain(get(2)?)?,
        "ask" => store.ask(get(2)?, get(3)?)?,
        "start" => store.start_json(get(2)?, get(3)?, read(get(4)?)?)?,
        "invent" => store.invent(get(2)?, get(3)?, get(4)?, get(5)?)?,
        "next" => store.next(get(2)?)?,
        "feedback" => store.feedback(get(2)?, get(3)?, get(4)?.parse()?)?,
        "activate" => store.activate(get(2)?)?,
        "scope-invent" => store.scope_invent(get(2)?, get(3)?)?,
        "scope-next" => store.scope_next(get(2)?)?,
        "scope-feedback" => store.scope_feedback(get(2)?, get(3)?, get(4)?.parse()?)?,
        "scope-activate" => store.scope_activate(get(2)?)?,
        "concept-start" => store.concept_start(get(2)?, get(3)?, get(4)?)?,
        "concept-next" => store.concept_next(get(2)?, true)?,
        "concept-passive" => store.concept_next(get(2)?, false)?,
        "concept-feedback" => {
            store.concept_feedback(get(2)?, get(3)?, get(4)?, get(5)?.parse()?, true)?
        }
        "concept-activate" => store.concept_activate(get(2)?)?,
        "concept-member" => store.concept_member(get(2)?, get(3)?, get(4)?)?,
        "concept-relation" => store.concept_relation(get(2)?, get(3)?)?,
        "wordnet-register" => store.wordnet_register(Path::new(get(2)?))?,
        "wordnet-preteach" => store.wordnet_preteach(Path::new(get(2)?))?,
        "define" => store.define(get(2)?)?,
        "wordnet-candidates" => store.wordnet_candidates(Path::new(get(2)?), get(3)?, get(4)?)?,
        _ => return Err(USAGE.into()),
    };
    store.close()?;
    println!("{}", serde_json::to_string_pretty(&out)?);
    Ok(())
}
