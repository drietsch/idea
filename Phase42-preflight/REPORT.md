# Phase 42 — evidence-driven grammatical attachment

**All five preregistered gates passed.** The Rust learner selected one executable grammar rule from a supplied finite typed hypothesis language (160 possible policies before applicability filtering). The policy was selected after seven information-seeking ground-truth questions and independently checked against all 640 training observations. It learned where a relative clause attaches, which predicate belongs inside it, when relation argument order reverses in an object relative, and how the relative clause restricts quantifier scope. This was not word-frequency ranking, a sentence-template lookup, or learned numeric weights. The allowed primitives, lexical typing, candidate grammar operators and teacher are supplied; the relative clause policy is learned from observed feedback.

Frozen test (seed 42002):
| Strategy | Exact ternary correctness | Answered | Precision when answering |
|---|---:|---:|---:|
| Learned shared rule | 2,072/2,072 (100%) | 1,960/2,072 (94.59%) | 100% |
| Correct supplied policy | 2,072/2,072 (100%) | 1,960/2,072 (94.59%) | 100% |
| Consensus before learning | 771/2,072 (37.21%) | 659/2,072 (31.81%) | 100% |
| Naive fixed attachment | 1,548/2,072 (74.71%) | 1,954/2,072 (94.31%) | 75.28% |

All 112 genuinely unknown scenes correctly returned Unknown; all 24 fixed contrast scenarios passed; 1,941 rows were surface strings not seen in the 640 training examples. New shape/color combinations, coordinate ranges, alternate relative-clause markers and missing properties were exercised. An independent regex-to-AST and mathematical truth table checker verified all 2,072 ASTs and truth labels plus seven training feedback labels. It independently counted 5,369 eligible grounded relation calls. Prior Phase 39 Grafeo graph hashes unchanged; the actual learned procedure ASTs were loaded for spatial relations and invoked, not replaced by a score. Identical cold Grafeo results in two fresh processes and unchanged preregistration SHA checks. Two Phase42 native tests pass (suite reported separately).

This does **not** solve unrestricted English. The language is generated (not human authored), structured perception is supplied, the four surface constructions and hypothesis language were deliberately bounded, and seven active queries are followed by 640 teacher checks rather than seven total labels. The next meaningful experiment is human-written grounded language, while preserving all ambiguity, not selecting the successful rule via benchmark test responses.
