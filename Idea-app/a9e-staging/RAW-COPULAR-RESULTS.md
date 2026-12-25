# A9e raw compiler — authored development results

These are **development controls**, not independent English understanding accuracy. No new corpus or held-out rows were accessed. Actual source-backed candidates were evaluated against the registered EWT syntax/lexicon in a disposable copy of the v7g graph. All English premises are hypothetical; the deliberately contrived class chain below is not a real-world claim.

## Exact executable checks

- Compiler source: `Rust-Research/src/idea/a9_logic_english.rs`, SHA-256 `47fbefaf539f20637209c47e6d47b1d47bbabb63d474037ac9034d2a8cda6fa3`.
- `cargo test --locked --manifest-path Rust-Research/Cargo.toml --lib a9_logic_english -- --nocapture`: 5/5 authored synthetic unit tests passed (107 filtered). The synthetic evidence checks control paths, not actual learned source support.
- Reproducible actual Store/CLI protocol test: `raw_copular_smoke.py`. Use a disposable registered-prior graph, never a canonical or private research database as a write target.
- Initial smoke: 0/10 raw controls admitted; all 3 requested inferences withheld. It exposed incompatible terminal punctuation annotation alternatives, external multiword POS alternatives, sparse source lexical support and missing compositional syntax. These results remain preserved.
- Refined smoke: 2/16 exact authored controls admitted, 14 withheld; 1 independently replay-verified controlled entailment, 9 withheld inference requests. No support threshold was lowered. Incompatible terminal-boundary/external-POS readings were excluded and controlled symbolic consensus kept only when every surviving independently reusable alternative agreed on exact formula and noun readings.
- Final diagnostic smoke: 7/8 controls admitted (5/6 newly authored), one withheld. Six fully admitted inference requests executed and all six independently replay-verified; one explicit-not bundle was deliberately not run because its premise did not compile. Across the 22 exact distinct authored controls in the three passes, the final compiler admitted 7. These are engineering exposures rather than an evaluation sample, and coverage is not an accuracy score.

## Actual source support

The admitted plural examples use the acquired exact copular argument pattern ordinal 1712 supported by 13 independent source documents; the bare nominal complement pattern 24296 by 308. Explicit restrictor determiner nominal shape support differs appropriately: `all` pattern 25630 (19 docs), `no` 25613 (14 docs), and `some` 25537 (49 docs). The independently reusable noun readings `pilots` and `artists` have 3 and 2 supporting documents respectively. The two retained `all` function-word annotation variants agree on the same controlled mathematical reading and no syntax alternative is selected.

The singular examples use acquired copular pattern 2035 (73 docs), quantified subject nominal pattern 28745 (44 docs), and indefinite predicate noun nominal pattern 28088 (272 docs). The noun readings `dog`, `animal`, and `person` have 15, 8, and 46 supporting documents respectively. These are separately acquired projected source patterns, **not an observed joint dependency instance or resolved sense**.

## Verified conditional formal results

All seven executed formal results (one refined, six diagnostic) had exact compilation replay and the separate mathematical proof/model verifier. They did not prove the correctness of English interpretation and made no persistent world commitments.

| Hypothetical premises | Conclusion | Formal result |
|---|---|---|
| All pilots are artists. | All pilots are artists. | Entailed |
| All pilots are artists. | Some pilots are artists. | Underdetermined — checked models both with and without existential conclusion |
| No pilots are artists. | Some pilots are artists. | Refuted |
| Some pilots are artists. | No pilots are artists. | Refuted |
| No pilots are artists. / Some pilots are artists. | All pilots are artists. | Inconsistent premises; no explosion |
| Every dog is an animal. / Every animal is a person. | Every dog is a person. | Entailed, conditional transitive chain |
| Every dog is an animal. | Every animal is a dog. | Underdetermined — converse is not entailed |

The transitive example's independent EPR refutation used a nonempty domain of size 1, three ground atoms, four ground clauses, 27 grounding steps and a four-node replayed proof, alongside direct SAT model checks. The underdetermined cases had checked positive and negative models, not failure to find proof. Inconsistent premises had a separately checked direct premise refutation.

## Read-only integrity and remaining gaps

All three actual smoke passes preserved both the main graph's logical fingerprint and database bytes. Initial, refined and diagnostic measured wall times were 112.864, 183.748 and 156.343 seconds respectively, including protocol process startup, actual repeated source-backed parsing, applicable replay checks, and final graph audit; the initial checksum/audit was outside that timer. These are engineering smoke timings, not throughput benchmarks. The refined and diagnostic executable SHA-256 was `c0fb2342683e3de158b0f837b1470d61662e0cf81854982a309d69886f8be13d`. Separate private traces, complete source receipts, before/after graph hashes and exact normalized exposure deltas are retained in the private research evidence, not distributed as raw corpora.

Important failures remain: singular `artist` and `painter` readings lack reusable document support; some plural dog/animal forms have unresolved attested wrapper alternatives. Predicate-attached `Some pilots are not artists.` has one agreement-compatible lexical combination but zero reusable compatible copular argument shapes in the registered syntax projection. Consequently explicit predicate-not raw compilation is not demonstrated on actual acquired evidence, although typed logical negation and negative-determiner `no` work. Do not solve this by dropping a cue, ranking a weak reading, bypassing observed wrappers, or claiming the supplied quantifier contract was learned.

Next substantive directions: complete acquired segmentation/attachment alternatives, collect reusable copular-negation structures from already-authorized training sources, and independently measure/acquire quantifier and scope semantics using distinguishable executable observations. Keep those separate from the verified typed solver.
