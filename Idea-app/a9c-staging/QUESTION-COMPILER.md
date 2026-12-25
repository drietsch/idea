# A9c canonical question compiler and independent witness verification

**Scope:** bounded raw positive person-WH questions with one local event, a single learned gap role, at most one fixed proper-name mention and one indefinite nominal class. No claim unrestricted reading, identity, personhood, or world truth. Prior A9b standalone prototype used already acquired Phase33 chart Q/gap meaning graphs and actual A9 typed deduction. A9c uses the same canonical Store, registered chart, cold-verified discourse and actual typed executor without process boundaries. No new weights, hand-coded word-order role map or question-to-answer dictionary.

## API

```rust
Store::discourse_question(&self, document_id: &str, question: &str, confirmed: Option<&str>) -> Res<Value>
Store::discourse_verify_witnesses(&self, document_id: &str, query: Value, result: Value) -> Res<Value>
```

Actual registered chart parses raw text. Compiler verifies original UTF-8 token anchors, single event root, exactly one learned `Name("?")` role, selected predicate and positive role graph; rejects unsupported scope/negation, nonlocal atoms, definite descriptions, unlinked nominal classes, unresolved lexical senses, malformed or tied parses, multiple name/class constraints. Narrow surface guard only permits unrepresented structural auxiliaries/voice marker; never assigns semantic roles by WH position. Questions are not asserted as propositions. Original question, candidate meaning graph, chart provenance, WH and event anchors, reference candidates and evidence are retained.

### Named mention

Exact alias matches against actual persisted named mentions propose local reference candidates with exact original source spans. Singleton lexical match is **not** identity or exhaustive. Return `reference_confirmation_required` or `missing_reference` with options; require explicit caller-confirmed full `discourse:<document>:entity:<id>` drawn from options. Cross-document, invented or noncandidate ID is rejected. Confirmation selects the intended question mention, not a global person or unresolved passage reference. Then execute one typed query on that explicit local key; return `typed_query_candidate`, actual `execution` (supported/unknown/ambiguous), and independent positive witness receipt. No caller confirmation means no execution for a reference-constrained name question.

### Indefinite nominal class

The existing A9 executor supports entity/variable roles, not an inline class term. Preserve the actual learned unary nominal atom **and** its association to a semantic role variable (not word order). Only one acquired indefinite class with verified `a/an` article and noun anchor; if a selected noun lexical hypothesis is unresolved, abstain. No definite or quantifier scope assumed. Enumerate distinct local entity objects that have positive explicit type feature in cold-verified discourse graph. Contradictory `!class` evidence excludes a candidate; absent typing is unknown. A WordNet sense or equal noun surface alone does not establish that class.

Return `typed_class_query_candidates`, class evidence and exact-entity typed expansions, then execute each actual query and independently verify both class constraint (query role binds the candidate's actual local key, verified positive class feature, exact introduction span) and proof witness. Exact per-candidate evidence stays linked; no lexical class identity merge. E.g. a document with two different mentioned dogs produces two exact type-constrained queries; a cat is never silently admitted. If no verified member, `unknown_class_membership`; if budget exceeds 32 members, `unknown_resource_limit`. Aggregate `class_execution` reports deduplicated **role witness** entity keys and all individual proofs/unknowns; class inventory never closed or exhaustive, personhood not inferred from WH marker. A class proof is conditional on typed passage evidence and its selected question interpretation.

### Independent witness verification

The canonical module adapts the independent staged checker (Idea-app/a9-staging/proof-checker/src/main.rs) without reimplementing or calling deduction inside the checker. It validates each proof's query schema/shapes, exact claim IDs in verified cold snapshot, positive unscoped occurrence passage-only commitment, role bindings and variable joins, source byte slices and evidence, projection and distinct-claim condition, and emits snapshot/query/result SHA256 plus actual positive witness count. A9c additionally verifies class receipt against independently checked persisted entity feature and introduced span. All positive answers are checked before being returned. Any tampered witness is an error. Empty/unknown receipt does **not** prove correct abstention or completeness, and proof soundness says nothing about external truth or correctness of raw-language interpretation.

### Development test and exposure

Opt-in native test `question_compiler::tests::actual_question_execution_and_verified_witnesses_development` uses closed disposable registered v7d database (environment `IDEA_A9C_QUESTION_SMOKE_DB`), writes authored documents and checks actual raw questions, reference options and confirmed roles, negative missing/foreign reference and open repeated-name abstention; tests class-constrained distinct dogs and role/voice; tampered proof text and class type rejected; close/reopen byte-equivalent direct/class result. This is engineering development, not new independent language evidence. All authored question/passage texts and IDs in A9C-DEV-EXPOSURE.json must be merged into cumulative ledger. No raw benchmark DEV/TEST files or name-gate evidence accessed.

Build after module declared by root:

```sh
export PATH="$PWD/graph-tools/cargo/bin:$PATH"
export CARGO_HOME="$PWD/graph-tools/cargo" RUSTUP_HOME="$PWD/graph-tools/rustup"
export IDEA_A9C_QUESTION_SMOKE_DB="/absolute/closed/disposable/v7d/idea.grafeo"
cargo test --manifest-path Rust-Research/Cargo.toml --lib --locked question_compiler::tests -- --nocapture
```

The independent source-based and raw question role gates remain prospective. Use A9b's preregistered protocol and A7-EVALUATION.md. The final gate must test actual human documents/questions and evidence, not merely authored smoke.

First development run reached the missing-class assertion after all earlier name/class/role checks passed. Rabbit was not admitted by learned lexical prior (WordNet-only hypothesis); correct outcome is unsupported, not evidence that class membership is missing. Keep strict policy and add a distinct acquired-class absence case plus a definite-reference guard. These are exposed test-development corrections, not independent metric changes.

### Observed focused result (development only)

Fresh registered v7d development Store copy, opt-in environment variable supplied: **1 native integration test passed, 0 failed, 82 filtered out, 21.63 s**. All assertions executed (no skip). Three confirmed direct active/object/passive positive witness receipts, two exact and distinct dog class receipts, two boy-agent class/voice receipts, with actual source evidence, no world commitment. Unconfirmed name, absent name, forged foreign document ID, repeated-alias open reference, unseen WordNet-only rabbit class, acquired but source-absent chair class and definite dog stayed appropriately withheld/unknown. Independent checker rejected tampered witness text and mismatched class feature. Cold reopen returned exactly equal direct and class results. The first run's only failed assertion was a too-strong expectation for an unverified WordNet noun; corrected test preserved runtime policy and added separate known-class absence case. No independent corpus or held-out test generation occurred.
