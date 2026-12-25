# Phase 40 — Independent human-written English exposes the gap
**Three of five preregistered gates passed. Coverage and improvement gates missed.**

Source: Alane Suhr, Mike Lewis, James Yeh and Yoav Artzi, *A Corpus of Natural Language for Visual Reasoning* (ACL 2017). [Cornell NLVR corpus](https://github.com/lil-lab/nlvr/tree/master/nlvr), licensed CC-BY-4.0 for synthetic scenes, structured representations and annotations, as stated in the repository README. No image downloads or neural models. Human-written English and truth judgments on independently collected synthetic scenes; this is not physical-world perception.

## Exact semantic induction
The Rust engine enumerated typed executable interpretations of sentence constructions, rather than learning scores. Candidate programs agree with every training observation in their construction group. Candidate disagreement produces abstention. Slots and geometric primitives and some syntax abstractions are supplied, not acquired from raw perception. Phase39's digest is provenance; its procedures are not dynamically called by this implementation.
- A: 714 learned exact surface constructions, 233,399 exact candidate programs, support from 4,077 of 12,410 training rows.
- B: adds abstract typed count frames; development outcome unchanged.
- C: enforces hard linguistic consistency (explicit attributes and count arguments must be represented), 539 retained constructions, 27,163 exact candidate programs, 3,206 training-group memberships, 20 abstract grammar constructions.
- On 539 novel development rows, C answered 56 and got 48 correct, compared to A's 43 correct on 51 answered. C chosen before test based on development and much smaller program space.

## Held-out evaluation
990 test rows fetched only after all graphs, source, executable, protocol and independent checker freeze. 524 rows (139 unique human sentences) remain after removing overlap with all earlier semantic string exposures and Phase40 train/dev using two normalization hashes.

| Approach | Correct / answered | Coverage | Correct / all |
|---|---:|---:|---:|
| A exact constructions | 25/28 (89.29%) | 5.34% | 4.77% |
| C compositional constraints | 24/24 (100%) | 4.58% | 4.58% |

C's 100% answered accuracy is a very small selected sample, not a broad performance claim. 485 examples used unknown constructions and 15 had incompatible valid programs. Full 990-row test: C 77/79 answered correct, 7.98% coverage. 128 contrastive sentence groups had both positive and negative labels; C completely solved three.
Independent interpreter checked 129,151 training program/observation combinations, all 524 test predictions matched native engine; cold Grafeo repeated output identical; three native tests passed. No source changes after test.

## Finding and next step
Exact template-to-program induction is too sparse. A few learned constructions do not compose into full English. The remedy is not a statistical similarity score over sentence templates: it is a recursive grammar that builds executable meanings from noun phrases, quantified sets, relative clauses, spatial predicates and nested scopes, with explicit ambiguity and counterexamples. Build the mathematical/linguistic compiler independently of any particular sentence template, integrate learned prior procedures via the graph, and verify on a separate unseen human corpus or the public hidden NLVR split, excluding all Phase40 exposures.
