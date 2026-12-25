# Phase 36 — executable meaning, not learned weights

**All five preregistered gates passed in a bounded simulated world.** The Rust machine invented six executable programs from its observations and counterexamples, then resolved ambiguous English using logical compatibility, not a learned score vector. In 2,048 new simulated entities it matched all 12,288 independently generated naming/action outcomes and all 8,192 controlled-language context denotations exactly. This is a genuine proof-of-concept of the proposed architecture, not general English or real-world intelligence.

## What the machine invented

The learner received observable primitives (geometric extent, measured area, existence of a term record, work, habitation, authority, entry and appointment event signals, wood test and occupancy), six word/action names, a bounded program-synthesis grammar, and feedback from an external world simulator. It was **not given the definitions below, their appropriate sense labels, or a lexical ranking model**. It searched for minimal executable programs, queried discriminating examples, rejected contradicted programs and reused previously learned procedures. These are the actual learned predicates, translated into readable mathematical notation:

```text
house(x)  := extent(x) AND habitation_event(x)
cabin(x)  := house(x) AND wood_test(x) AND measured_area(x) <= 60

office(x) := (term(x) AND authority_event(x))
             OR (extent(x) AND work_event(x))

enter(x)  := extent(x) AND entry_signal(x)
hold(x)   := term(x) AND appointment_signal(x)
vacant(x) := (extent(x) AND occupancy(x) <= 0)
             OR (term(x) AND occupancy(x) <= 0)
```

The cabin procedure explicitly calls the already-learned house procedure; this reuse was not supplied. The machine discovered an observed mutual-exclusion relationship: geometric extent and a term record never co-occurred in the supplied environment, with independent witnesses of each. This is a candidate empirical invariant, not a claim about all conceivable worlds.

## How contextual meaning works without weights

The candidate meanings of office are executable disjuncts. On `enter the office`, the program for entering requires physical extent; the role-sense term requires a term record. Both together violate the separately discovered invariant. The machine eliminates the incompatible sense by logic. For `hold the office`, the constraint works in the other direction. It does not merely select whichever sense has the largest score.

| Raw controlled English | Actual result | Compatible meanings |
|---|---|---:|
| `enter the office` | Unique physical meaning | 1 |
| `hold the office` | Unique institutional meaning | 1 |
| `is the office vacant` | Ambiguous, no guess | 2 |
| `enter the cabin` | Unique learned cabin meaning | 1 |
| `teleport the office` | Abstains: unknown action | 0 |

An independent verifier exhaustively checked 1,536 representative Boolean/numeric-threshold valuations under the explicit learned invariant, including the logical implication `cabin(x) => house(x)` and each context compatibility certificate. The proof concerns the learned programs and finite mathematical model, not the truth of arbitrary natural-language statements or an unrestricted world.

## Learning loop and verification

- 768 simulated training entities from a separate outcome oracle. The Rust learner does not access the oracle's hidden definitions; it requests actual labels or counterexamples via a process interface.
- 30 deliberately distinguishing queries and 34 counterexamples returned to the learning program; six complete training-pool validations. Feedback requests are chosen by how they divide competing symbolic hypotheses. The external environment actually evaluated **5,313** outcomes in total (including validation cost); no claim only 64 total observations sufficed.
- Definitions, source observation records, feedback, actual reuse edges and the hypothesized invariant are persisted as typed Grafeo nodes and edges. Actual cold graph digest `04bbbf67753e74ab4f8f51c093f282a111c342b40762e201086f3ee7ca89e04b` reconstructed from the graph. The entire held-out test report reproduced byte-for-byte from a separate cold process.
- The independent Python certificate checker verified all 70 evidence records (64 returned labels plus six acceptance records), independently interpreted the Rust-program output, verified all hidden test outcomes and logical proofs. Two native tests passed. Rust 1.101.0, Grafeo 0.6.4. The Python process is independent research tooling for the simulator and verifier; the learning/program execution/graph are Rust.
- Immutable source/model/protocol checkpoint saved before generating the new test world (seed36002). New world has 2,048 distinct entity IDs and previously unseen numeric area values, e.g. 59, 61 and 160. All six tasks 2,048/2,048, all four known context denotations 2,048/2,048, unknown action abstained, no held-out invariant violations. All five preregistered gates passed.

## Why it matters, and what's still missing

The prior Phase35 evidence-count tree improved some development measures but its independent transfer failed the key gain gates: forced accuracy was 62.95% versus the prior 66.07%. Merely making a better score system is not the goal. Phase36 tests a different representation entirely: **programs with truth conditions, explicit observations and counterexamples, not numbers standing in for concepts**. Structural simplicity is an explicit inductive bias and attention uses counts to choose experiments; neither constitutes semantic content. The learned definitions can be read, executed, proved about and changed.

Limits: The simulator is deliberately designed; observables, available word names, program grammar and the phrase-composition interface are supplied. It is not spontaneous concept acquisition from unstructured sensory data or unrestricted language. The machine can only invent programs expressible in its supplied bounded DSL. The next steps are persistent belief revision when the world changes, inventing new operators/reusable predicates, more varied physical/social observations, learning grammar itself, and connecting to external information and experiments without trusting source text as truth. No claim of AGI or complete English comprehension.
