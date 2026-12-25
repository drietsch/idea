# A9g independent contextual reading diagnostic — typed evidence result

**The frozen typed reader failed its independent bounded diagnostic.** All 1,200 questions produced abstentions. This establishes no positive raw-English reading competence on this sample; avoiding unsupported answers alone is not sufficient.

## Population and experimental integrity

The official RepLiQA split 2 source consists of 3,591 complete documents (17,955 human questions). The prospectively declared target was only the strict exact-novelty-qualified complete-document subpopulation: 2,262 documents (62.99%) qualified; 1,329 were excluded by prior document/question exposure. This is **not** a representative result for the whole split. A fixed deterministic 240-document sample, all five questions per document, produced exactly 1,200 questions: 939 answerable and 261 unanswerable. Of answerable questions, 578 had a unique literally aligned gold evidence paragraph. Previous split 3/4 source failures remain separate, consumed and unscored.

Exact candidate binary, graph, protocol, exposure ledger and source were frozen before retrieval. The legacy and typed readers received the identical frozen raw document/question population without gold, answerability markers or caller-confirmed identities. All ten predetermined 24-document typed ranges completed; physical companion files and logical graph matched the frozen baseline across the ranges. The complete 1,200-row merged prediction receipt and private archive were sealed and durably recorded before separate final scoring authorization. No training/tuning, source relaxation, row replacement or partial score.

## Complete frozen sample

| Metric | Typed evidence reader | Prior legacy retrieval comparator |
|---|---:|---:|
| Answerable normalized exact answer | **0 / 939 (0%)** | 23 / 939 (2.45%) |
| Answerable token F1 | 0% | 11.08% |
| Answerable positive-witness/proposal coverage | **0 / 939 (0%)** | 607 / 939 (64.64%) |
| Exact answer conditional on positive output | Undefined (0 positive outputs) | 23 / 607 (3.79%) |
| Unanswerable abstentions | 261 / 261 (100%) | 202 / 261 (77.39%) |
| Incorrect positive/proposal on unanswerable | 0 / 261 (0%) | 59 / 261 (22.61%) |
| All witness / sentence contained in unique gold paragraph | 0 / 578 (0%) | 269 / 578 (46.54%) |
| Overall strict selective exact | 261 / 1,200 (**21.75%**) | 225 / 1,200 (18.75%) |
| Missing, engine error, invalid/unsafe receipt | 0 | 0 |

Always-abstain baseline: 261 / 1,200 (21.75%), **exactly tied** by the typed reader. Fixed internal always-propose legacy baseline: 5 / 1,200 (0.42%). The legacy path is unverified extractive proposal, not typed semantic proof; compare only the shared answer/abstention denominator, never treat retrieval proposals as verified witnesses.

Typed status counts: 1,175 unsupported-passage (97.92%) and 25 resource-limit (2.08%); all 1,200 were within the initial document/question byte bound. No positive typed witnesses occurred, so the correctness of positive witness interpretation on human input and conditional exact-answer accuracy remain unmeasured. Unsupported parsing/resource refusal is not mathematical proof of unanswerability. No accepted positive evidence implies no answer coverage, even though no unsafe positive answer was emitted.

## Preregistered typed acceptance

| Frozen criterion | Actual | Result |
|---|---:|---|
| At least 10% answerable verified-positive coverage | 0% | **Fail** |
| At least 80% conditional strict exact answer | No positive denominator | **Fail** |
| At least 98% unanswerable abstention | 100% | Pass |
| At least 8% all-witness containment recall, unique aligned evidence | 0% | **Fail** |
| Zero missing, engine errors, invalid or unsafe receipts | 0 | Pass |

**2/5 checks passed; diagnostic did not pass.** Safety is preserved by abstention in this particular dataset, but this is equivalent to always refusing and does not establish reading competence. Comparison against independently verified formal reasoning must remain separate: the earlier T1 typed monadic logic gate tests supplied mathematical assumptions, not natural-language reading.

## Implication

The current narrow learned passage/parser admission path is a bottleneck on natural long-document questions. The aggregate outcomes alone do not identify the precise cause of every refusal; there has been no row-level diagnosis or post-hoc tuning. New engineering slices must be verified prospectively against independently novel material, with strong nonzero coverage and exact source-supported semantics, not by retuning and rescoring this now-consumed sample. Long-document windowing and attention in later app versions are not part of this frozen candidate, so these results do not evaluate them.

No raw row, gold, predictions, private exposure hashes or private graph contents are published. See [frozen protocol](a9g-repliqa-staging/PROTOCOL.md), [prior legacy retrieval result](A9G-REPLIQA-SPLIT2-READING-RESULT.md), and [T1 formal diagnostic](A9E-T1-INDEPENDENT-FORMAL-RESULT.md) for scope.
