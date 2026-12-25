# A9 first engineering slice: typed, source-linked conjunction

**Status:** implementation and authored development tests only. No human benchmark DEV/TEST corpus opened, no raw-English question interpretation or broad reading competence claimed. The real application reopens and reconstructs actual persisted A7/A7b discourse records with `discourse_cold`, validates source and record consistency, and executes a bounded typed positive conjunctive query. Every proof cites actual claim IDs, predicate evidence, role mentions, reference grounds, and full sentence UTF-8 byte offsets/text; no source reconstruction from string heuristics. Passage assertions remain passage claims, never verified world facts.

## Query contract

```json
{
  "clauses": [
    {"predicate":"see","agent":{"var":"a"},"theme":{"var":"b"}},
    {"predicate":"visit","agent":{"var":"b"},"theme":{"var":"c"}}
  ],
  "select":["a","c"],
  "distinct_claims":true
}
```

This means conjunction of two positive unscoped occurrence claims, joining only identical resolved document-local participant IDs for variable `b`; it does not mean causality, chronology, transitivity or a newly discovered fact. Each role may be omitted (unconstrained), a variable `{"var":"b"}`, or exact full stored key `{"entity":"discourse:YOUR_DOCUMENT:entity:0"}`, which is validated against that document's resolved entity inventory. Variables repeat across clauses or within a clause, enforcing equality on IDs. Entity spellings/aliases are never used as join keys; full entity keys from another document are rejected even if the numeric ID or spelling matches. No query-supplied role strings, arbitrary object fields, predicate synonyms, negative patterns, modality, quantifiers or scope accepted. `select` is optional and empty means no projected WH bindings; all internal bindings and complete proof witnesses remain available. Selected variables must be present in clauses and unique. `distinct_claims` is optional false by default; true requires each conjunct to consume a different persisted claim record, not necessarily different real-world events.

## Execution and safety

- 1–8 clauses, at most 16 variables, max 100,000 join comparisons and max 1,024 intermediate proof rows. Reject malformed or nonlocal exact queries. Resource limit -> `unknown_resource_limit`, no partially completed proof.
- For each typed predicate, build relation of candidate rows from actual persisted claims. Require positive polarity, occurrence modality, empty attitude scope, passage-only commitment and all represented participants locally resolved with supporting references. Open/incomplete reference sets never create bindings. Explicitly exhausted candidate sets excluding a requested entity are not possible matches. Skip known role mismatches. Reuse an existing claim only as allowed by `distinct_claims`.
- Natural joins over variable maps return all finite compatible binding/witness combinations up to budget, deterministically ordered by clause and claim IDs. Repeated name or type class never implies identity. A conjunction with no join is unknown, not contradiction. Plans, reports, attitudes, negative claims, nonlocal references and observations/inferences cannot become unscoped positive passage facts. A fully disjoint conjunction is allowed; it is not called a shared-entity chain.
- Status `supported_by_passage` for one or more complete witnesses; `ambiguous_reference` when no proved join but open references exist for at least one required predicate and candidates may exist for every clause; `unknown` otherwise. Ambiguity is a conservative diagnostic, not proof that open alternatives actually can satisfy the join. A supported proof can coexist with unresolved possibilities and remains marked incomplete. `complete_relative_to_parsed_positive_graph` false for any relevant unresolved/ineligible claim or source parsing rejection, or resource exhaustion. Even true means only completeness relative to parsed positive claim subset, never exhaustive natural-language or world knowledge. Multiple complete witnesses are returned rather than selecting one based on salience. Claim IDs in diagnostics permit inspection of open/ineligible candidate evidence without admitting it as support.
- No write of derived world truths or mutations during query. Actual application Grafeo document is immutable; repeated inference must produce byte-equivalent JSON across cold reopening.

## Authored development validation plan

Rust module tests:
1. Explicit typed two-claim fixture with reference to the same annotated document-local entity in two different source spans, a true joined conjunction and validated multibyte evidence. This proves typed inference behavior, not raw language interpretation.
2. Nonlocal exact key rejected; role-direction mismatch returns unknown and no witness.
3. Unbound projected variable rejected; distinct-claim option prevents counting one claim twice.
4. Typed negation, reported scope, and unresolved pronoun cannot prove positive conjunctions; open reference results remain ambiguous.
5. Actual persisted Grafeo A7b integration with the existing train-only registered chart and lexical/syntax priors. On a closed disposable copy, parse two independent positive source sentences, prove the conjunction via distinct claim IDs, and check a second two-sentence example containing a repeated spelling cannot generate a shared-entity join automatically. Reopen DB and require exact result equality in both. The strict current name/coreference adapter rightly keeps repeated spelling unresolved, so this is not a successful raw multi-hop shared-entity demonstration.

Native focused command after root registers module:

```sh
export PATH="$PWD/game-tools/cargo/bin:$PATH"
export CARGO_HOME="$PWD/game-tools/cargo"
export RUSTUP_HOME="$PWD/game-tools/rustup"
# A closed disposable DB, with its companion chart/lexical paths preserved
# via existing project setup. Do not use any evaluation or production DB.
export IDEA_A9_DEDUCTION_SMOKE_DB="/absolute/path/to/closed/disposable/idea.grafeo"
cargo test --manifest-path Rust-Research/Cargo.toml --lib --locked discourse_inference::tests -- --nocapture
```

The smoke fixture is intentionally exposed. Sentences and authored whole text appear in the module; add A9-DEDUCTION-DEV-EXPOSURE.json to cumulative ledger before any future held-out validation. No raw DEV/TEST, public benchmark examples or generated independent cases accessed. A9 broad gate remains the prospective A7-EVALUATION.md source-based independent reading/evidence/semantics gate. A5 failed reader is not fixed by a typed API alone.

### Observed focused result (development only)

Actual `cargo test --lib --locked discourse_inference::tests -- --nocapture` with `IDEA_A9_DEDUCTION_SMOKE_DB` pointing to an isolated copy of the closed registered v7b development baseline: **5 passed, 0 failed** in 14.73 seconds (68 unrelated tests filtered out). Real Grafeo replay executed, not skipped. Typed supported chain, role mismatch/nonlocal key rejection, repeated-claim and unbound projection protection, scoped/negative/open-reference safety, real persisted disjoint-claim conjunction and repeated-name non-join all passed. Exact cold reopen result equality verified. This is a bounded engineering slice; full library regression and independent human evidence/query evaluation remain separate requirements.
