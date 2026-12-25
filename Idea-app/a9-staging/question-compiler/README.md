# A9b staged raw question compiler (Rust)

A deliberately narrow executable bridge from real **acquired** Phase33 Q/gap meaning graphs into A9's actual persisted discourse deduction. No canonical IDEA source edited. This is not a new complete English question parser or a broad reading competence claim.

## Acquired structure inventory / suitability

- The actual registered Phase33 SLOG chart source `Rust-Research/src/bin/phase33_chart.rs` induces reusable Q, gap and WH prefix rules. `Parser3::candidates_with` derives a question via Q rules or acquired WH-prefix+gap and substitutes `Name("?")` at the witnessed semantic roles. `LearnedChart::parse_extra_json` preserves graph candidates/ties and disables extensional proposition projection on questions. `chart.rs` decorates the actual response with UTF8 token spans and verified grammar/chart digests; source prior not a world assertion. This existing acquired structure is preferable to a handcrafted subject/object question template.
- On four authored development-only raw probes with actual registered chart (no data files opened), the chart selected: `Who helped a dog?` gap in **agent**, `Who did a boy help?` gap in **theme**, `Who was helped by a boy?` gap in **theme**, and `Who helped Oril?` gap in **agent**, named theme. These are execution demonstrations, not held-out metrics. The common-noun probes contain unary nominal class atoms that A9's current typed clause language cannot yet express; the compiler rejects such graphs rather than dropping the class.
- Phase43 `phase43_human.rs` compiles human grounded scene questions to scene programs using domain lexicon/programs and supervised lexicon induction; useful architecture, not a general document role/scope parser. Phase45 `phase45_coordination.rs` learns executable coordination truth tables from active teacher feedback but frame/alternative bound positions are supplied; it cannot substitute for question induction. The current source archive includes Phase27+ engines; actual Phase16–18 runtime/memory not here. Prior summary indicates Phase17 acquired five-slot question grammar and Phase18 sought automatic anchor discovery; if restoring those archives, verify source/memory/exposure hash and use only already-exposed training as development. No held-out rows accessed, no need to restore legacy question parser to complete this narrow Phase33-derived stage.
- For broader question learning, acquire independently sourced human question-role annotations (previous QAMR/QA-SRL are exposed regression, not independent final). Train/development document grouping, lexical and structural acquisition priors, then unseen official or blinded human test with role/scope/reference gold. EWT/GUM syntax/dependency labels alone cannot prove meaning. Read A7-EVALUATION.md for source/license screening. Extend A9 typed executor first with existential typed entity class filters that distinguish observed semantic class from WordNet prior, explicit restrictions, scope/time/modal queries, and subsequently multi-event Q graphs. Do not remove unrepresented noun/negative/complement atoms from learned graph.

## Implementation and safety

Standalone Rust crate calls the actual frozen IDEA executable via its public read-only interfaces: `chart-parse QUESTION`, `discourse-view DOCUMENT`, then JSONL `{op:"discourse-deduce",id,query}`. No answer lookup, no independently scripted semantic inference. The selected event root and one gap role come from learned graph, not WH position or question word order. The adapter verifies source prior and complete original UTF8 token spans and rejects ties/unparsed, non-local/multi-event/scope or nominal-class atoms, multiple gaps, non-person WH marker, non-anchored content, unsupported lexical senses, and multiple named arguments. Structural whitelist merely limits already-acquired graph to simple positives/voice; it does not assign roles. The root may have unused noun hypotheses from lexical bridge, e.g. noun `help`; allow these only at selected event-root token with **no** proposed V and no nominal atom, while all actual event arcs and selected root lemma agree. At anchored name, allow only unresolved proper-name hypotheses. Other unresolved hypotheses cause abstention; no WordNet sense is silently chosen.

Exact alias surface matches in already persisted **named** entities propose local reference candidates with original alias source spans. A singleton string match does not establish identity. The caller must explicitly confirm a candidate full document-local key; multiple candidate options and lack of identity are returned. The confirmation selects the question's intended mention, not global identity or an open mention in the passage; downstream actual A9 will refuse a join on unresolved passage roles. Cross-document or noncandidate keys are rejected. The compiler does not resolve pronouns, infer referential uniqueness, or interpret “who” as a verified biological person type; current source candidates are named/common entities as supplied by graph. Query requires 1 WH, at most 1 named argument; this intentionally excludes ditransitive questions with two fixed names, class restrictions, quantification, time, negation, plans, embedded belief, and multi-event questions.

The staged adapter uses separate read-only processes for chart and discourse snapshots; in production integrate into the same Store transaction/cache to guarantee a consistent read, avoid repeated reopen and preserve chart and document digest on the candidate. Existing immutable document records prevent mutation but concurrent source registries remain a deployment concern. No canonical files modified.

## Run

```sh
export PATH="$PWD/game-tools/cargo/bin:$PATH"
export CARGO_HOME="$PWD/game-tools/cargo" RUSTUP_HOME="$PWD/game-tools/rustup"
cargo build --manifest-path Idea-app/a9-staging/question-compiler/Cargo.toml --offline --locked
# Actual disposable **development** database from A9's smoke, not production
# or independent evaluation DB. No confirmation -> explicit options only.
COMP=Idea-app/a9-staging/question-compiler/target/debug/idea-a9-question-compiler
BIN=Rust-Research/target/debug/idea
DB=Idea-app/a9-staging/private/smoke/idea.grafeo
"$COMP" "$BIN" "$DB" a9-authored-disjoint 'Who helped Oril?'
"$COMP" "$BIN" "$DB" a9-authored-disjoint 'Who helped Oril?' 'discourse:a9-authored-disjoint:entity:1'
```

All questions in this document and actual tests are authored and now exposed; keep question compiler development exposure delta in cumulative ledger. No independent fixture generation, name-gate evidence or raw DEV/TEST corpus files accessed.

## Prospective independent evaluation (not run)

Freeze actual real app executable, learned chart/graphs, adapter, role labels, document/reference policy and scorer before independently generating challenge cases. Use new seed/nonce, document-group holdout and full ledger screen (both normalized text hashes, original document/row IDs; whole group excluded, no replacement/relax). Controlled generator chooses positive hidden event worlds and raw passage/questions via subject/object/passive WH voice alternations with role reversals, novel names and Unicode. Human annotators produce additional paraphrases independently; no author exposed to implementation. Separate cases requiring explicit mention confirmation from pure automatic raw question tasks; never have evaluator infer or silently supply gold ID. Count unsupported/clarify separately from incorrect role binding. For confirmed mode, confirmation is an explicit task input representing genuine user intent, not answer label. Include same-spelling distinct mentions, unresolved pronouns, unknown names, nominal class (unsupported now), nested/modal/negative, and misleading role changes; exclude none after scoring.

Independent primary >=600 groups with >=100 each subject, object, passive, Unicode, ambiguity/unresolvable and unsupported-clause strata; ≥95% overall novelty and ≥90% each category. Report exact graph-to-typed-query and role (all and conditional), query reference options precision/recall, exact answer IDs with source evidence correct, answer coverage and uncertainty. Engineering target ≥85% learned gap role exact across supported single-event categories, ≥95% committed answer precision at ≥75% determinate coverage **within explicitly confirmed-reference mode**, ≥90% appropriate clarification/abstention for unresolvable/unsupported, zero wrong global identity or flattened attributed/negative facts. Report automatic mode separately; it currently deliberately asks for confirmation on every named argument, so must not be presented as complete automatic question comprehension. Compare frozen A5 retrieval, no-context chart and simple positional WH baseline; none receives hidden role gold. Source-based separate gate: blinded human documents/questions with event role, scope, discourse references, gold evidence; A9 full preregistered gates remain mandatory. No corpus admitted/held-out test opened in this stage.

### Observed authored integration results

Offline Rust compilation passed. The staged executable used the actual closed disposable A9 smoke graph (not a fabricated chart or mock answer table). All 7 authored integration checks passed:

| Raw question mode | Actual outcome |
|---|---|
| Name not confirmed | reference_confirmation_required; no execution |
| Confirmed active subject question | learned agent gap; entity 0 supported by passage |
| Confirmed object question | learned theme gap; entity 1 supported by passage |
| Confirmed passive question | learned theme gap; same entity 1 supported by passage |
| Indefinite noun class | unsupported_question, not erased |
| Absent name | missing_reference |
| Confirmed first local mention but open repeated-name passage role | ambiguous_reference, no answers |

Actual supported answer evidence yielded the exact original UTF-8 sentence and no world commitment. These are development smoke checks, not independent performance metrics. `target/` and `private/` are temporary build/smoke artifacts, not publication source.
