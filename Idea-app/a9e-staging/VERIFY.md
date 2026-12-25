# A9e independent Rust proof and model checker

Source: [a9_logic_verify.rs](../../Rust-Research/src/idea/a9_logic_verify.rs). This is a separate Rust implementation of the formal verification part of the [A9e plan](README.md), not a natural-language reasoner or evidence of complete English understanding. No external corpus, held-out rows, restricted Lean implementation or neural weights were used.

The checker's public crate-private interface is verify(request, branch, certificate) for a single explicit branch, and verify_typed_result(request, result) for an entire result receipt. The Store producer calls the latter independently before exposing a logical status. The pure verification function accepts only the formal four-field result envelope; transport wrappers with noncommitment and prior-verification metadata must be stripped after checks by the caller. It never trusts a producer's claimed verification flag.

## Formal contract

Input schema idea-a9e-typed-v1. Equality-free, function-free classical relational first-order logic with nonempty domain, explicit predicate arities 1 or 2, declared constants, closed formulas and unique binder IDs within each original formula. Atom, not, and, or, implies, iff, xor, all and exists are interpreted precisely. Names are case-sensitive formal identifiers, not natural-language lexical facts. Empty conjunction is true; empty disjunction false. Three receipt branches are ordered P, P ∧ H, P ∧ ¬H.

SAT certificate: an explicit nonempty finite domain, interpreted constants and total named relations via true tuples (all other tuples false **inside that model only**). Independent model replay directly evaluates the original, pre-normalization closed formula, enumerating quantifiers and interpreting all connectives. Every declared predicate and constant must be present, no duplicates, unknown entries, malformed tuple, or out-of-range individual. Distinct formal constants need not denote distinct individuals in a directly supplied model. The first production slice restricts issued certificates to EPR branches; a valid model outside EPR is not used to advance this scope.

UNSAT certificate: independently reconstruct the entire NNF, then effective quantifier fragment and Skolem witness enumeration. If an effective existential occurs within an effective universal, this branch is not supported by this EPR refutation contract. All original constant names are sorted for distinct finite Herbrand representatives, witnesses are assigned left-to-right after polarity/connective expansion, domain size is max(original constants + witnesses,1). Equality-free non-EPR is not assumed decidable by this procedure. Under the EPR small-model argument, any satisfiable branch has a model with at most those representatives (with a nonempty filler if necessary), and equality-free logic allows duplicating interpretations of individuals into distinct representatives without invalidating relations. Therefore unsatisfiability of the full reconstructed encoding establishes unsatisfiability for the supported branch, not merely one arbitrarily chosen small domain.

The checker builds the full lexicographically sorted signed atom dictionary, recursively grounds all universal assignments, distributes disjunction over conjunction into canonical CNF, drops tautological clauses and deduplicates/sorts remaining signed literals and clauses. Every producer atom ID, witness count, domain size and clause must exactly match reconstruction. No external proof clause, omitted universal instance or claimed input clause is accepted.

Proof is a flat postorder DPLL witness tree with a unique final root; backward children, every non-root has exactly one parent, no disconnected/unreachable/shared child or cycles. The checker uses its own iterative assignment replay:

- conflict: cited reconstructed ground clause is fully false on current path;
- unit: cited reconstructed clause contains the unassigned signed literal and every other literal is false; add its logically implied assignment along this path;
- split: previously unassigned ground atom has two independently checked false/true children; no assignment leakage between branches.

Proof replay is not search. It validates every path until an actual conflicting clause. Model replay never calls a proof solver, and reconstruction never calls producer code.

## Limits and result classification

Request/AST/signature/domain budgets: 128 KiB canonical request, at most 16 premises, 16 predicates and 16 original constants, 512 formula nodes, depth 32, supported arities 1..2, domain ≤16. Checker bounds expanded NNF nodes 4096, combined grounding work 45,000 (instantiated visits, canonical AND merged clause counts, and OR cross-product pairs), additional CNF pair cap 1,000,000, ≤4096 clauses and ≤256 literals per normalized clause; direct model evaluation ≤1,000,000 original-formula visits; ≤25,000 proof nodes and path depth ≤512; 4 MiB each certificate and 32 MiB verification envelope. Producer can use stricter search/grounding limits. Failure of any verifier limit **withholds** verification; it is not UNSAT or a proof that a producer exhausted its budget. A resource_limit null certificate conveys only abstention. An unsupported_non_epr null receipt is checked against independently reconstructed effective quantifier scope.

All three branches must occur exactly once, in prescribed order, with hash-matched explicit request and certificate kind appropriate to status. Aggregate status is recomputed independently:

- refutation of P: inconsistent_premises, with no explosion into an answer;
- checked P consistency witness and refutation of P∧¬H: entailed;
- checked P consistency witness and refutation of P∧H: refuted;
- checked models of both P∧H and P∧¬H: underdetermined;
- unresolved non-EPR fragment: unsupported_fragment;
- otherwise absent necessary proof/model: unknown_resource_limit.

A SAT branch of P∧H or P∧¬H itself witnesses P consistency. Logically incompatible branch receipts are rejected. An unsupported or resource-limited branch is never accepted as a logical countermodel.

## Focused authored tests

The verifier fixtures create certificates manually rather than using the producer. They cover logical inheritance entailment, existential witness count and dual countermodels, explicit split-tree refutation and non-explosive inconsistency, unsupported effective ∀∃ and invalid binder/model shapes, empty conjunction/disjunction, proof size/depth limits and signed-literal bounds. Tampering exercises atom map order, clause content, root reachability, backward child indexes, unit polarity, conflicts, model maps/duplicate tuples, certificate envelope and request hash/status. Producer integration tests separately run generated receipts through the verifier.

Run pinned offline:

    export PATH="$PWD/graph-tools/cargo/bin:$PATH"
    export CARGO_HOME="$PWD/graph-tools/cargo"
    export RUSTUP_HOME="$PWD/graph-tools/rustup"
    cargo test --offline --locked --manifest-path Rust-Research/Cargo.toml --lib idea::a9_logic_verify::tests -- --nocapture

**Executed result:** all five independent verifier tests passed. A final combined A9 logic module run passed 16/16 tests, including six solver producer tests (actual receipt replay, quantified iff witness order, resource refusal), four authored English bridge tests and one interface test; combined results belong to the integrated modules, not verifier-only evidence. These are authored formal checks, not independent natural-language evaluation. Log exact formal fixture exposure separately; no raw English sentences were added by the verifier. Receipt verification is conditional on the explicit formal assumptions. It neither endorses their actual truth nor verifies how a natural-language interpreter selected them. No source-to-world commitment, lexical synonym inference, or proof of general-language understanding is established.
