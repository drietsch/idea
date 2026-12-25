# IDEA: broader role evidence and next executable learning slices

These are follow-up engineering and controlled development milestones after the failed independent A7b coverage gate. The earlier evaluation remains frozen and unchanged; its generated cases are permanently exposed and will not be reused to tune or independently score a new candidate.

## A7d: human semantic role acquisition

An official pinned PropBank EWT **TRAIN-only** stand-off annotation source has been aligned with the already admitted EWT TRAIN syntax source. The raw source word is masked in the skeleton; alignment requires exact document ID, sentence ordinal, token count, XPOS sequence, and predicate frame/UD lemma correspondence. Ambiguous, malformed and noncontiguous argument spans are withheld. No human DEV or TEST corpus was accessed.

| Acquired inventory | Count |
|---|---:|
| Official training documents | 540 |
| Strictly aligned sentences | 11,486 |
| Verified verbal anchors | 18,689 |
| Aligned semantic role spans | 23,174 |
| Distinct complete observed frames | 4,796 |
| Distinct verb lemmas in complete frames | 1,192 |
| Distinct rolesets | 1,439 |
| Multi-document supported complete frames | 1,100 |
| Distinct passive frame patterns | 637 |
| Separate partial-role patterns | 6,828 |

All three Rust importer tests passed; the independent rebuild was byte-identical. The actual IDEA application now registers the 4,796 complete and 6,828 partial frame records in a separate immutable Grafeo companion with source/annotation license, physical graph fingerprint and canonical record digests. Cold reopening reconstructed the same inventory and a tampered companion was rejected. `role-prior-register ARTIFACT LICENSE`, `role-prior-summary`, `role-prior-probe LEMMA` use the real local Store; the local browser can inspect alternative rolesets.

A role label is **specific to a PropBank roleset**, not a universal Agent or Theme. The acquired inventory preserves competing analyses, distinguishes complete and partial annotation evidence, and does not create world facts or choose senses. The next step is to acquire/verify broader semantic role mappings and raw-decoder execution from these actual frames, including ambiguity; no new independent decoder performance is claimed yet.

[Training source, provenance, reproduction and next integration plan](a7d-staging/README.md).

## A7e: procedural scope learning (independent staged slice)

A finite operational simulator supplies explicit report/plan/quantifier boundaries and independently evaluated observations. The learner enumerated 6,561 placement programs and selected discriminating contrasts by worst-case elimination. Fourteen observations uniquely identified a reusable rule for matrix versus embedded negation. An attachment-only baseline could not satisfy the contrasts; 6,144/6,144 generated synthetic world evaluations matched the selected program and six Rust tests passed. Unknown boundaries and conflicting evidence abstain.

This is conditional on supplied typed scope boundaries and operational simulator semantics, not raw-English scope acquisition. The next task is to acquire such boundaries from actual lexical, syntax and semantic evidence rather than simply supply them.

[Semantic-negation learning source and controlled evidence](a7-staging/negation-learning/README.md).

## A8c: discover context boundaries rather than globally overwrite

The staged executable uses the actual context/evidence/A3 learner APIs and a measured lift simulator. It acquired two scoped programs and initially retained two competing context-boundary hypotheses (physical load and a correlated irrelevant marker). With correlated-only observations, applicability remained underdetermined. It deliberately intervened on load/marker and measured the outcome, eliminating the spurious marker hypothesis.

Eight finite boundary applicability checks passed before inferred binding, and eight further distinct developmental crossed configurations matched. The program abstained for a load outside the declared discrete context domain. All 27 stored measurements were independently checked after cold recovery. The learned boundary itself still needs first-class persistent/revisable graph representation, not just its observed binding artifacts.

[Context discovery implementation and protocol](a8-staging/CONTEXT-DISCOVERY.md).

## A9b: bounded questions compiled from acquired grammar

The staged Rust compiler uses actual Phase33 learned Q/WH/gap productions, the persistent discourse view and the real typed deduction endpoint. It does not assign roles from question words by hand. Seven authored end-to-end checks verified active/passive question roles, explicit local reference confirmation, exact supporting answer/evidence, and abstention on unknown or open same-spelling references and unimplemented nominal-class constraints.

The caller must currently confirm a local reference; singleton spelling is not identity. Broader English questions and independent human-language evaluation remain open. [Question-to-deduction compiler](a9-staging/question-compiler/README.md).

A separate **independent Rust witness checker** validates positive typed deduction receipts against the exact cold document snapshot, not by rerunning the inference engine. Two actual proof witnesses were accepted; changed source offsets, a forged role identity and fabricated variable binding were independently rejected. It proves witness soundness relative to the stored graph and query, not graph truth, completeness, or abstention correctness. [Proof checker](a9-staging/proof-checker/README.md).

## Integrated verification

After role graph integration, all 156 ordinary Rust tests and 1,137 earlier regression cases reproduced. A cold role graph probe retained 32 complete and 21 partial alternatives for an authored previously exposed lemma, with no sense or role selected. Actual mobile browser smoke at 430px returned all candidates with no overflow or JavaScript errors. The earlier opt-in A7b/A7c/A9 registered-prior tests are preserved in the prior release.

## Continuation

Integrate the acquired roleset graph into actual raw event decoding, learn context and scope acquisition from broader grounded data, turn the staged raw question compiler into the actual application interface, and create independent pre-frozen human-language evaluation gates. The synthetic and authored demonstrations are not evidence of unrestricted English comprehension. R1–R6 Rust programming language acquisition remains gated on a credible independently measured English foundation.
