# A3 preregistration: grounded executable concepts

This controlled integration experiment does not test unrestricted English or actual world facts. It tests whether the persistent app can acquire and reuse class definitions and contextual thresholds without supplied semantic labels or neural weights. Training observations provide entity identifiers and typed categorical/numeric attributes only. A separate teacher provides an answer only when the learner requests it. English class labels are opaque to the learner.

## Fixed candidate and attention protocol

- One conjunction of zero to three atomic predicates on distinct observed fields. Categorical fields have equality candidates. A field whose observed non-null values are all integers gets finite cutpoint predicates ≤ and > rather than a categorical equality; cutpoints are derived from training values, not from answers. Explicit domain and finite candidate cap. No weights.
- Exact candidate elimination from feedback. Missing measurements cannot refute a candidate. Select the question maximizing the smaller number of definitely true vs definitely false predictions (then fewer unknowns, deterministic tie break); compare with deterministic passive ordering. If remaining candidates are not identifiable or no positive evidence exists, abstain instead of activating a definition.
- Activation stores evidence-linked definition and revision in Grafeo; derive implication from a checked inclusion/monotone-threshold certificate, conditional on definitions and the represented feature semantics. Candidate lexical prior links are separate from logical implications. New contrary evidence invalidates the active program; historical versions and stale edges remain inspectable but not used.
- Complete feature observations are not a complete real-world ontology. Inference applies only within the represented model. Missing features produce unknown except when another known atom refutes the conjunction.

## Diagnostic gates (controlled, frozen before independent test generation)

1. Acquire building, residential house, cabin and a context-specific small-house threshold, and an office/size counterpart, from unlabeled feature observations; independently verify teacher feedback and final learned program. Require unique definitions or honest abstention for indistinguishable controls.
2. Compare active vs passive feedback counts over identical training observations, report actual result, no predetermined win claim.
3. Independently generate novel entity names and feature values/configurations after freezing acquisition engine. Check exact truth including unknowns, conditional subclass edges (cabin→house→building), non-entailment, contextual size and unknown/ambiguous inputs. Verify certificates independently from learned programs, not just label accuracy.
4. Save, cold reopen, revise after a new label counterexample; old certificate must become stale, replacement evidence must determine the new rule before activation. Preserve source evidence and all prior A1/A2 regressions.
5. Register actual Phase28 WordNet graph using its existing cold digest verifier; query sense candidates separately; never assert lexical links as grounded facts. Show that loading a lexical candidate alone leaves unknown concept queries unknown.

No new human-language benchmark in this milestone; previous and new synthetic observations are exposure records, not independent human tests. User's next Rust-learning goal remains after the English foundation.
