# A9e: conditional mathematical reasoning in the IDEA application

A9e is an executable Rust-first extension of the existing persistent Grafeo application. There are no conventional LLM weights, inferred global identities, hidden WordNet axioms or external proof service. These are bounded mathematical and controlled-language capabilities, not unrestricted English competence.

## Formal layer

The typed relational, equality-free EPR fragment uses explicit predicates, constants, bound variables and Boolean/quantified operators; a finite grounding and DPLL producer emits satisfiability models and refutation certificates. The independent Rust verifier separately reconstructs the formal grounding and directly evaluates the original formula in SAT models. It checks unsatisfiability certificates and classifies consistent entailment, refutation, dual-model underdetermination, inconsistent premises, unsupported fragment and resource limits separately. No proof on timeout or a missing certificate, no explosion from inconsistent premises.

The developer fixture has 23 cases: 17 valid formal requests with **32 checked SAT models and 15 checked refutation trees**, plus six malformed requests correctly rejected. All 17 full result receipts were independently replayed. Native focused solver and verifier tests cover bad bound variables, resource refusal, branch and model tampering, quantifier duals, binary tuple ordering, and unsupported non-EPR fragments. See [solver implementation and authored fixtures](a9e-staging/typed-solver/README.md) and [independent verifier contract](a9e-staging/VERIFY.md).

## Raw English interface

Registered EWT morphology and projected syntax evidence are matched exactly, with observed reusable source support and source-span receipts. The controlled copular class grammar proposes a literal formula only when every admitted structural alternative in a unanimous group has the same formula and exact noun readings. Multiple reusable syntax witnesses remain visible; ambiguous lexical sense, unsupported morphology, ambiguous universal negation and unsupported syntax stay unresolved. Quantifier meanings are explicitly supplied formal operator contracts, not claimed acquired meanings. The caller must explicitly choose the controlled-literal mode for hypothetical premises and local co-reading of admitted symbols; proposal-only is the default.

Initial authored prior smoke was 0/10 admissions. Principled refinement improved the observed result without lowering the two-document evidence requirement. The final compiler admitted **7 of 22 distinct authored developer phrases**; 15 were withheld. This is a deliberately bounded engineering demonstration, not an independent accuracy percentage. The real registered-prior application executed seven full raw inference bundles with independent exact candidate replay and proof/model verification. Examples include:

- Hypothetical “Every dog is an animal.” and “Every animal is a person.” imply “Every dog is a person.” **only under the stated literal premises**, not as a real-world claim.
- “All pilots are artists.” does not logically entail “Some pilots are artists.”; the result is underdetermined, with two checked model alternatives rather than a false closed-world conclusion.
- “No pilots are artists.” refutes the existential “Some pilots are artists.”; conversely the existential refutes that negative universal.
- The two contradictory premises produce inconsistent premises, not an assertion of any conclusion.
- The converse class implication remains underdetermined. Predicate-*not* plural wording and many sparse lexical or wrapper readings explicitly abstain.

[Raw candidate compiler](a9e-staging/RAW-COPULAR-COMPILER.md) documents exact syntax provenance, limitations and the actual application smoke harness.

## Application and verification

The Logic workspace exposes both text-to-candidate proposal and explicitly conditional formal checking. It also exposes a typed request mode and separate replay of the exact last receipt. The actual Chromium test at 430px exercised a typed entailment and independent replay, the raw proposal-only mode, a nontrivial hypothetical class chain, exact candidate and formal replay, and abstention on unsupported universal negation. Zero page errors and no horizontal overflow. All 16 non-lock database/companion files remained byte-identical; actual cold logic smoke retained 5,591 committed root records with no mutation.

Final native test run: **195 checks passed, 0 failures** (one optional historical regression run separately); the previous 1,004 coordination and 133 grounded earlier regression cases reproduced. The v7g public graph seed remains compatible with its pinned source; these read-only logic operations add no new private graph records and do not require a replacement snapshot.

CLI:
```
idea DB a9e-logic-propose "All pilots are artists."
idea DB a9e-logic-infer REQUEST_JSON
idea DB a9e-logic-verify-english REQUEST_JSON RECEIPT_JSON
idea DB a9e-logic-check-typed TYPED_REQUEST_JSON
idea DB a9e-logic-verify TYPED_REQUEST_JSON RECEIPT_JSON
```
For raw inference, the explicit request contains `premises` (array of sentences), `conclusion`, and `mode` either `propose_only` or `controlled_literal_v1`. Receipt verification replays exact compiler provenance and independently checks the emitted formal result; it never certifies natural-language semantic correctness.

## Independent tests are still required

The authored examples above do not establish unrestricted comprehension. The separate prospective [T1 typed diagnostic](a9e-t1-staging/PROTOCOL.md) uses an independent exhaustive monadic oracle. The prospective [L1 raw composition diagnostic](a9e-l1-staging/PROTOCOL.md) separately checks actual source admission, structural formula binding, verified logic, and unsupported abstention, with fresh instances generated only after an immutable freeze. A9f human split3 passed marker transport but [failed the preregistered source novelty gate](A9F-REPLIQA-SPLIT3-SOURCE-GATE.md) before any model input. A distinct A9g source protocol targets only truly novel document groups without claiming full-source breadth. R1 Rust-language acquisition remains gated on credible independent English competence.
