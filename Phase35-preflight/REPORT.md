# Phase 35 — empirical context evidence, independent diagnostic (3/5 gates)

The data-driven context decision graph improves coverage but does not generalize as reliably as we hoped. This is diagnostic only, not the intended architecture for weight-free intelligence.

From 8,000 human MCL-WiC training pairs (no test labels), the native Rust program constructed 12,000 contextual use nodes, 8,000 signed same/different meaning observations, 8,000 positive-equivalence components (no inconsistent negative link in the corpus), and a shallow decision graph induced by evidence counts. It represents explicit predicates and observed true/false counts, not a neural parameter tensor. Canonical Grafeo cold digest `aff74a7c02d3fcc0881c8202c7d45fc25c43eff9a46dd63b7d3fd8e1457f4801` and topology recovery verified; four native unit tests passed. MCL-WiC training corpus actual license CC BY-NC-SA 4.0, private noncommercial research only. WordNet is separately attributed licensed prior.

The 1,000 exposed MCL dev examples showed tree 636/1000 exact forced vs prior 608/1000; 338/447 correct when selective (75.62% accuracy, 44.7% coverage) versus previous strict 142/213 (66.67%, 21.3%). These are dev results, not independent evidence.

The independent [GrainWiC coarse benchmark](https://huggingface.co/datasets/cardiffnlp/GrainWiC), official revision c0eae8a9555a11cba7c6c9fa6420ce21876cc7de, was fetched only after immutable model + protocol prereg was saved. Source 2,798 pairs across 20 nouns, derived automatically from human Wikipedia contexts and coarse source sense labels, not new human pair judgments. Five overlaps, one duplicate pair, one invalid target index excluded following frozen protocol; 2,791 eligible (1,397 same/1,394 different). No fine-grained test downloaded. Source card license CC BY-SA4; model's training corpus remains NC-SA. Marked noun/target index supplied and converted exactly; no labels or test sources used for training or model selection. Original frozen hash checks and independent cold-reopened report byte-identical.

| Method | Correct / 2791 | Coverage | Accuracy when answered |
|---|---:|---:|---:|
| Phase34 overlap forced | 1781 | 100% | 63.81% |
| Phase34 graph forced | 1844 | 100% | 66.07% |
| Phase34 graph strict | 406 | 18.63% | 78.08% |
| Phase35 learned count tree forced | 1757 | 100% | 62.95% |
| Phase35 learned count tree selective (primary) | 1074 | 54.60% | 70.47% |
| Empirical context-cluster only | 3 | 0.14% | 75% (four responses) |

Freshness, selective threshold and forced minimum passed; gain over Phase34 forced and selective gain both missed. Selective coverage improved 35.97 points while accuracy fell 7.61 points. Forced accuracy fell 3.12 points. The empirical cluster generally could not transfer to unseen words/context. All source test endpoints are now exposed. This result reinforces the distinction raised by Dietz: storing a larger number of evidence scores does not itself produce executable meaning. Phase36 pivots to counterexample-guided synthesis of explicit executable predicates from observations, with symbolic constraint disambiguation and formal finite-domain checks, not classification scores as the semantic representation.
