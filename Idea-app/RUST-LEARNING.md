# Rust as IDEA's second language

## Objective

After the English foundation has demonstrated independently evaluated, compositional understanding, IDEA should learn to understand Rust and create correct new Rust programs. It should not become a conventional code-predicting language model. Rust programs are executable mathematical objects; the learning system can represent their types, behavior, invariants, evidence and meaning in the same persistent concept graph used for English.

This is a research roadmap, not a claim that IDEA can code already. English learning remains first priority. Its readiness gate should measure grounded interpretation, unseen compositions, dialogue and abstention on independently held-out human language, with explicit limitations.

## Learning loop

1. Ground an English requirement into a typed specification and explicit preconditions, postconditions and examples. If the requirement is ambiguous, ask for clarification or propose distinguishing tests.
2. Build candidate programs from typed syntax trees and reusable executable concepts, rather than next-token prediction. Search is guided by types, constraints, a finite grammar, independently verified prior procedures, and information gain.
3. Compile a candidate in an isolated, resource-bounded environment. Represent compiler diagnostics as observations about language rules, not as instructions to blindly follow.
4. Execute independently specified examples, property tests and counterexamples. A successful compilation does not establish that the candidate meets its specification.
5. Where possible, prove invariants or equivalence using permitted formal verification tools. Keep formal proofs distinct from empirical observations.
6. Retain the successful implementation, contract, provenance and counterexamples in Grafeo; reuse it compositionally and revise it when evidence contradicts its assumptions.

## Phases after the English foundation

| Phase | Deliverable | Acceptance evidence |
|---|---|---|
| R1 | Rust syntax and executable semantics: literals, typed expressions, variables, functions, control flow, pattern matching. | Explain and predict behavior of held-out small programs; distinguish parse, type and runtime failures. |
| R2 | Type-directed synthesis: arithmetic, collections, iteration, enums and Result/Option, with a Rust emitter. | Generate novel pure functions from English specifications and independent executable contracts; evaluate compilation and behavioral correctness separately. |
| R3 | Ownership, lifetimes, borrowing, moves, mutation, traits and generics. | Predict and repair independently selected compiler failures; preserve functional behavior through repairs. |
| R4 | Learn reusable procedures and algorithmic strategies, abstraction and composition. | Solve hidden compositional tasks requiring acquired abstractions, compare against primitive-only search; retain evidence-linked procedures across cold restarts. |
| R5 | Project-level reasoning: modules, Cargo packages, tests, documentation and controlled refactoring. | Complete and verify isolated multi-file tasks with regression tests, no hidden dependency or environment assumptions. |
| R6 | Autonomous coding loop: understand a requirement, investigate unknowns, design, implement, test, explain and revise. | Independently evaluated novel tasks; report uncertainty, semantic correctness, repair success, transfer, resource consumption and proof coverage, not just generated code volume. |

## Constraints

- No pretrained LLM or neural weight store. The compiler provides a precise feedback mechanism and program synthesis provides explicit hypotheses; neither supplies the intended behavior on its own.
- Explicit separation of supplied grammar/compiler semantics, learned procedures, user requirements, and verified evidence.
- All candidate execution is sandboxed by default, with controlled capabilities and time/resource budgets. No automatic external actions or edits to production systems.
- Preserve the existing English and graph learning tests. Evaluate on new tasks, freeze the protocol before accessing held-out solutions, and do not learn from the test set while evaluating.
- Rust runtime and the current Grafeo graph remain the architecture. Formal verification uses permitted tooling only.

The end goal is not merely to write syntactically valid code, but to acquire the ability to reason about programs as executable knowledge, with observable evidence of semantic correctness.
