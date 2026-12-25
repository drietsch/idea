# IDEA A6: learned grammar and executable event meanings

**Engineering candidate, not an English competence release.** This is an extension of the actual persistent Rust application, without a classical LLM, learned neural weights, an LLM API, or Python at runtime. Python independently constructs and scores test cases only.

## Integrated application

- Import the real historical Phase 33 constituent chart: 33 induced chart productions, 767 lexical forms, 134 verb frames from 32,755 controlled-language acquisition rows. Physical database files, canonical grammar digests, prior source and license are verified on cold open. The prior is not an asserted world fact.
- Parse into typed event/participant-role graphs with token byte spans; keep alternative readings and match active/passive roles rather than lexical overlap. Positive extensional existential entailment is directional. A role swap produces missing evidence, not the negation of the original event.
- Persist passage-scoped documents, sentences, separate entity/event nodes, role edges and source references inside Grafeo. Unresolved lexical hypotheses from the full WordNet sidecar can propose candidate readings but never promote to verified facts; formal comparison abstains on those readings.
- Keep relative-clause subevents as distinct positive extensional claims. Avoid merging separate sentence-local entities, flattening nonfactive complements, converting absent evidence into denial, or accepting unresolved definite references. The explicit negative-graph evaluator is tested on typed structures, but the raw-language chart remains unable to acquire the required negative scope.
- New local CLI, JSON interface, and Meaning tab display typed candidates, entailment, attached document evidence, uncertainty, and source. Browser QA tested an actual local Rust-backed app, on desktop and a 430px viewport, plus cold reload; no JavaScript errors or horizontal overflow. Browser test remains a development fixture, not evidence of general English.

## Run

Restore the independently verified application memory snapshot with the adjacent WordNet and historical chart files intact. Alternatively, register the verified historical source from its original directory:

```sh
cargo build --manifest-path Rust-Research/Cargo.toml --bin idea
IDEA=Rust-Research/target/debug/idea
$IDEA idea.grafeo chart-register Phase33-preflight/memory-v2
$IDEA idea.grafeo chart-parse 'A boy helped a dog.'
$IDEA idea.grafeo chart-compare 'A boy helped a dog.' 'A dog was helped by a boy.'
printf '%s\n' '["A boy that a dog helped helped a cat."]' > passage.json
$IDEA idea.grafeo document-observe illustration passage.json
$IDEA idea.grafeo document-query illustration 'A dog helped a boy.'
$IDEA idea.grafeo document-query illustration 'A boy helped a dog.'
$IDEA idea.grafeo web 8765
```

The two relative-clause events are represented separately: help(dog,boy) and help(boy,cat). The first query is supported by the passage, the swapped second one is missing evidence. These are authored development demonstrations. The source and graph came from real acquisition; exact public source does not contain the private graph snapshots or evaluation corpora.

### Known implementation limits

The raw chart is historical and narrowly acquired, not an unrestricted grammar. There is no automatic sense selection for arbitrary WordNet words, broad durable discourse coreference, general negation or quantified scope, modal interpretation, or external-world verification. Proposed lexical events deliberately abstain at the strict evaluation boundary. The A6 adapter's read-only hardening also made the original historical `save3` training writer read-only; the existing frozen prior loader and runtime work, but re-training that historical binary requires a separately tested writer repair in A7. The frozen A6 source is retained unchanged for reproducibility.

## Frozen independent combination test

The prospective [protocol](A6-EVALUATION.md) was written before generation. The exact compiled engine, canonical v6 Grafeo memory and source/sidecar hashes were placed in a durable private archive at 13:39 UTC on 2026-12-25, before drawing a single fresh 256-bit seed. The generator constructed event worlds before natural-language realization, using an independent implementation and no engine predictions. Only input sentences and hypothesis were given to the application; gold labels and graphs were never application inputs. All categories and lexical strata are retained, and abstention counts as incorrect. Test is synthetic fresh combinations, not newly authored human text. A5 exposure and pre-freeze authored A6 exposure screen removed entire contrast groups: 17 of 960 (1.77%); 943 groups and 3,063 of 3,120 rows eligible. Novelty gate passed. No replacement samples.

| Metric | A6 result | Prospective gate |
|---|---:|---:|
| Exact semantic labels (all rows) | 66 / 3,063 = 2.15% | ≥80% |
| Complete contrast groups | 11 / 943 = 1.17% | ≥70% |
| Decisive correctness | 49 / 49 = 100% | ≥90% |
| Decisive coverage | 49 / 3,063 = 1.60% | report |
| Recall of determinate cases | 2.60% | ≥75% |
| Unknown correctness | 17 / 1,060 = 1.60% | ≥80% |
| Ambiguous correctness | 0 / 119 = 0% | ≥80% |
| Contradiction correctness | 0 / 353 = 0% | report |
| Exact scene graph (all rows) | 80 / 3,063 = 2.61% | ≥75% |
| Graph coverage | 80 / 3,063 = 2.61% | report |
| Strongest trivial baseline (always entails) | 49.98% | ≥15-point gain required |
| Unordered-token overlap baseline | 49.95% | report |
| Always unknown baseline | 34.61% | report |

**Failed competence gate.** Correctness on the tiny decisive subset is not evidence of broad comprehension. 2,997 rows returned abstention. The complete-groups, accuracy, coverage/recall, graph and baseline gates all failed. The conservative decision boundary prevented any incorrect decisive claims on this sample, but rejected even most semantically determinate cases. This is an engineering result, not a practical language model.

| Phenomenon | All-row accuracy | Rows |
|---|---:|---:|
| ambiguity | 0.00% | 357 |
| complement | 0.00% | 468 |
| ditransitive | 8.89% | 360 |
| negation | 1.92% | 468 |
| relative object | 0.00% | 351 |
| relative subject | 0.00% | 345 |
| role swap | 2.80% | 357 |
| voice | 4.20% | 357 |

| Lexical stratum | All-row accuracy | Rows |
|---|---:|---:|
| common definite | 0.00% | 986 |
| common indefinite | 6.36% | 1037 |
| name | 0.00% | 1040 |

### Diagnostic conclusion

The principal blocker is **grammar and grounded lexical/reference acquisition**, rather than a need to relax the verifier: 3,140 sentence-level chart rejections, 319 unresolved definite references and 161 nonextensional/unsupported relation rejections; 2,061 query chart rejections, 472 unresolved definite references, and 82 unsupported/nonextensional query rejections. An additional 250 query responses reported unresolved lexical hypotheses. The chart and event layers support very few of these novel constructions. Exact source data and test inputs are kept private for reproducibility. These exposed combinations may be used for diagnostics, never called independent again.

Next: repair historical chart writer, acquire broader morphology/POS/argument frame evidence (names and definites first), learn scoped negation and attitudinal complement constructions, then integrate a document-level referent and time/attitude model. Compare acquired grammar against conservative lexical-only and exact-frame baselines on a different preregistered, fresh evaluation. Keep explicit source/query semantics; do not launder a lexical guess into a proof. A7 discourse core, acquisition plan, and A8–A10 integration contract can progress in parallel while the A6 gate is remediated. Rust R1–R6 execution remains downstream of the English competence gate.

### Regression and evidence

121 ordinary Rust tests passed (one intentionally ignored historical integration test run separately), including chart and event semantics tests; the 1,137 earlier coordination/grounded cases reproduced. The actual desktop/mobile Meaning tab passed development smoke and restored the same source-linked answer after reload. The frozen engine, canonical memory, source and all sidecar hashes were unchanged after evaluation.
