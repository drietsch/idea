# Phase 32 — Learned semantic compiler, independent compositional generalization

**Four of five preregistered gates passed.** The previous FOLIO experiment showed the Rust logic solver can reason well when given mathematical meaning while raw human English remains a bottleneck. This phase switches from more hand-written phrase grammar to a supervised, evidence-induced compositional semantic compiler. It is an important controlled laboratory result, not a demonstration of unrestricted human English understanding.

## Independent generalization result

All **21,000 official COGS generalization sentences** across 21 held-out categories passed the cumulative exact endpoint novelty check (English input and logical representation), including previous exposures and all official training/development rows. The model was frozen and archived before generalization retrieval. No test tuning.

| Native compiler | Exact normalized semantic graphs, all cases | Answered | Answered accuracy | Coverage | Atom F1 |
|---|---:|---:|---:|---:|---:|
| Delexicalized learned constructions, no type/role constraint | 15,427 (73.46%) | 16,435 | 93.87% | 78.26% | 71.10% |
| Learned type/role constraints, no recursive composition | 13,486 (64.22%) | 13,524 | 99.72% | 64.40% | 63.61% |
| **Learned type/role constraints + recursive composition (frozen primary)** | **15,797 (75.22%)** | **16,333** | **96.72%** | **77.78%** | **85.31%** |

The primary accepted 2,809 uses of learned recursive composition. It answered 16,333 of 21,000, was correct 15,797 times, and abstained on 4,667. Exact graph equality compares every predicate, semantic role, argument, variable anchor and definiteness marker, while disregarding irrelevant conjunction order. This differs from official raw-string exact match, so do not equate reported scores to another publication's score without checking its metric.

### Most revealing structural holdout (3,000 sentences)

Both nonrecursive variants scored **0/3,000**, while the same learned grammar with recursion scored **1,896/3,000 (63.20%)** with 82.11% exact accuracy among 2,309 answered (76.97% coverage).

| Unseen structure | Exact, all 1,000 cases |
|---|---:|
| Deeper clausal complement recursion | **940 (94.0%)** |
| Object prepositional modifier structure moved to subject position | **942 (94.2%)** |
| Deeper prepositional modifier recursion | **14 (1.4%)** |

The contrasting result isolates a real limitation: the learned contiguous modifier-removal/reinsertion operation can generalize a familiar modifier relationship to a new syntactic position, but it does not yet reliably assemble long nested modifier structures. In addition, passive-to-active, unaccusative-to-transitive and object-omitted-to-transitive all scored 0/1,000 under the strict learned role-frame union. These failures are not resolved. Primitive and subject proper names in object roles scored only 56.6% each. Other lexical/role recombinations often scored 96–100%. The results show precise areas to work next instead of declaring the English problem solved.

## What the system learned

From 24,155 official training examples (including the authors' deliberate primitive/exposure examples), the program recovered 24,012 full source/meaning graph pairs and 143 primitive mappings. The native learner used only those annotated pairs to induce:

- 731 surface word forms and lexical categories/lemmas.
- 134 predicate lemmas with observed semantic role frames.
- 10 function words.
- 3,561 delexicalized clause constructions.
- 36 complement wrapping constructions extracted from cross-span semantic edges.
- Six noun-modifier rewrite rules derived from contiguous annotated arcs.

The graph contains actual typed WordForm, LexicalClass, FunctionWord, PredicateFrame, ClauseConstruction, ComplementConstruction and ModifierConstruction nodes and evidence relationships. It is persisted in Grafeo and independently recovered, not merely a table serialized to a database. Canonical graph digest `7dafb5cdc2ab032ffc26b595722e49893a5e2b15c09b5fbc93d918dc1ca3645e`. Independent whole training on source produced identical digest and byte-identical complete generalization report. Two native tests passed, including an independently authored toy novel lexical substitution and subject modifier placement. Full graph/data/source hashes remained frozen.

At inference, the program receives the raw token sequence, not a supplied part-of-speech annotation, predicate lemma, gold variable positions or gold roles. It recovers its own surface categories from learned evidence, compiles a learned construction template, checks learned role-frame compatibility, and can recursively use previously acquired modifier/clause composition operations with explicit token-index remapping. The system uses no LLM, weights, vector embeddings or pretrained parser. Morphological fallback and extraction mechanics are supplied algorithms. The training targets (token-indexed semantic annotations) are explicit supervision, not ground-truth meaning discovered from raw observation.

The domain is a controlled PCFG-generated fragment of English with restricted vocabulary and compositional event forms. It is not spontaneous conversation, ambiguity and real-world grounding are limited, and full arbitrary English remains unproven. This learned event compiler is a new bounded component; its output can later be lifted into Phase31's shared FOL, but there is no verified end-to-end integration of the two in this checkpoint.

## Preregistered gates

1. Novel source: at least 10,000 fresh cases and 15 categories — PASS, 21,000 / 21.
2. All-case exact at least 70% — PASS, 75.22%.
3. Answered exact at least 90%, coverage at least 70% — PASS, 96.72% / 77.78%.
4. Gain at least 5 percentage points against untyped construction baseline — MISS, +1.76pp overall. Native typing improves precision but rejects many unseen verb alternations; the recursive gains make up most of this.
5. Structural exact at least 50% and gain at least 20pp over typed no recursion — PASS, 63.20% / +63.20pp.

The program selected the primary before the new test; no post-test variant choice. All three raw compiler ablations are reported.

## Next phase

Use the now-exposed COGS errors as development to learn argument-structure alternations (active/passive, transitive/unaccusative, omitted object), context constraints for names and recursively attached noun modifiers. Replace one-shot contiguous PP deletion with a proper chart-based induced typed constituent grammar/forest, so a noun phrase retains its attachment structure while nested spans compose. Introduce explicit testable lexical frame hypothesis learning rather than blindly unioning observed event roles. Then test on a new independently licensed human sentence-to-meaning corpus or a newly withheld compositional corpus with a new exposure gate. Integrate with Phase31's formal IR and actual grounded concept graph, not benchmark-specific strings alone. COGS gen is exposed from this point forward and cannot be called fresh independent evidence.

## Source and reproducibility

Original authors [Najoung Kim and Tal Linzen, COGS, EMNLP 2020](https://aclanthology.org/2020.emnlp-main.731/), [official GitHub repository](https://github.com/najoungkim/COGS), MIT license, commit `165a7b669eade971fa47bf568a2e51925360fed8`. Official train blob `eb101d5755415c4eea7071fb37d32ed56e610ef8`, development `a1b43fa194defad85fe8e3bbcfbae2f6d10e56ee`, withheld generalization blob `a54a3c9b5f46464daf9b10fc6df7133796f1f293`, retrieved SHA256 `d013d9eee0bafc153f8decc85f42814ac97260f84964d980e1e2b84577b82361`. Source metadata and MIT license bundled. The tested Rust source, derived graph, training/dev data, freeze protocol, categorized scores and raw prediction correctness per source row are retained. The withheld raw gen source is not included; the exact public immutable source and preparation script reproduce it. All input and target texts from train, dev, gen, excluded data and visible excerpts were added to the cumulative hash exposure ledger. Native runtime Rust/Grafeo. No restricted Franken Lean or neural weights.
