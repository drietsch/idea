# Phase 33: a learned chart of executable candidate meanings

**All five preregistered gates passed.** Independent structural generalization improved from 22.26% to 80.49% exact meaning graphs on the same training data and fresh held-out test cases; selective accuracy was 99.64% at 80.78% coverage.

## What changed
The prior engine learned whole-clause templates and then removed/reinserted phrases. The new Rust engine learns a compact chart grammar of contiguous constituent spans. Noun phrases, relative clauses, nested complements and question gaps carry explicit entity/event heads and typed role bindings. Reusable subgraphs attach by bound references, not by guessing a string. This is a genuine compositional improvement: **33** learned clause/gap/question rule patterns (13 ordinary, 17 gap, 3 question) were enough to represent structures far deeper than those seen in the training data. The separate lexical graph has 767 word forms and 134 verb frames. Determiner evidence, PP and relative marker evidence, question prefixes and role-transfer evidence are persisted as typed Grafeo nodes and edges. The strict mode uses observed/compatible frame evidence; a transferred-frame diagnostic made no difference. It abstains for ties or unsupported constructions.

Training supervision: 32,755 official SLOG records including 183 primitive word/role examples; all 32,572 complete aligned examples induced chart evidence. The supplied graph annotations, role ontology, chart/NP/gap architecture and finite decoding policy are necessary scaffolding. This is not a machine that has independently discovered all linguistic concepts from the physical world. No LLM, neural weights or restricted Franken Lean dependency.

## Independent test
Source: [SLOG, Li et al. (EMNLP 2023)](https://aclanthology.org/2023.emnlp-main.194/), [official MIT repo](https://github.com/bingzhilee/SLOG), pinned commit `1c55df85006d58b842520c79dcb8e1b43df2836f`. The generalization ZIP was retrieved only after source, trained graph, primary model choice, scoring protocol and SHA-256 manifest were frozen and independently saved. Of 17,000 source records, 300 overlapped prior normalized exposure or training/development endpoints; all remaining 16,700 records in 17 categories were scored. No held-out record was used to train or select the model. Both representations of every generalization source row enter the cumulative exposure ledger. Gold graphs were used only to score inference results. Exact means normalized atom-set equality including every role, variable anchor, name and definiteness marker, not raw-string scoring. SLOG is generated controlled English, not spontaneous human speech or unrestricted English.

| Model, same official training | Correct / 16,700 | Exact all | Coverage | Exact when answered | Atom F1 |
|---|---:|---:|---:|---:|---:|
| Phase32 recursive baseline (retrained) | 3,717 | 22.26% | 26.33% | 84.53% | 43.35% |
| Phase33 constituent chart (frozen primary) | 13,442 | 80.49% | 80.78% | 99.64% | 94.37% |

Gain **58.23 percentage points** overall. The chart answered 13,491; 49 responses were incorrect. It abstained on 3,209 cases. Dev exact 3,997/4,046 (98.79%). All five gates passed: freshness, exact overall, selective accuracy/coverage, improvement over same-training baseline, category breadth. Independent fresh graph rebuild and full cold scoring report byte-identical; 17 native tests passed. Rust 1.101.0, Grafeo 0.6.4.

| Structural category | Exact / eligible |
|---|---:|
| PP depth 3; PP depths 5–12 | 1,000/1,000 each |
| Center embedding depth 3; depths 5–12 | 1,000/1,000 each |
| Complement depth 3; depths 5–12 | 988/1,000; 693/700 |
| PP on subject; indirect object | 985/1,000; 1,000/1,000 |
| Relative on subject; indirect object | 967/1,000; 958/1,000 |
| Long-distance question movement | 1,000/1,000 |
| Direct-object ditransitive questions | 1,000/1,000 |
| Active subject questions | 957/1,000 |
| Modified-NP questions | 628/1,000 |
| Passive subject questions | 266/1,000 |
| Indirect-object ditransitive questions; extracted indirect-object relatives | 0/1,000 each |

The 0% categories are important: the engine does not yet know how to bind the indirect object of a ditransitive question or relative clause in the relevant unseen construction. This is abstention, not a hidden error metric. Passive questions and modification in questions remain incomplete.

## Mathematical execution
`phase33_chart --mode parse --sentence 'A boy beside a chair helped a dog .' --memory ...` returns the graph with explicit entity/event variables and a positive existential projection into the existing Phase31 first-order IR. `--mode compare --sentence 'A boy helped a dog .' --hypothesis 'A dog was helped by a boy .'` returns `yes` for the *formal candidate entailment*. Native tests also disallow swapped roles and withhold proof for embedded belief or an open question. The projection preserves definite presupposition anchors separately; it is only an existential weakening and not a proof of referential uniqueness. The selected engine projected 7,212 candidate graphs (6,527 with definite presupposition anchors); withheld positive fact projection on 6,279 answered graphs containing a nonextensional or question construction. The CLI comparison abstains when reference is definite or the expression cannot be conservatively projected. Formal correctness about a candidate graph is not evidence that the underlying language itself is fully understood.

## Next
Improve role binding and contextual word senses; then human-authored language with ambiguous references, discourse and pragmatic meaning. This benchmark has now been exposed, so it may be used for development only; subsequent claims require an independent lexical or semantic challenge. The whole research prototype still requires autonomous grounded concept invention and ongoing evidence-driven revision.
