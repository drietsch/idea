# Independent Rust checker for positive deduction receipts

This staging executable opens the real IDEA database with the existing cold graph verifier, obtains the immutable document snapshot, and validates each presented positive conjunctive witness independently. It does not import the deduction/compiler implementation or rerun its graph join. The query and proof are input files.

It checks exactly one local committed claim per requested clause (respecting distinct-claim constraints), positive unscoped occurrence modality, the exact predicate, every represented resolved participant, document-local IDs, source UTF-8 byte slices for predicate/whole/mention/ground spans, consistent joined variables, and selected bindings. It rejects fabricated entities, changed source spans and invalid bindings. It returns SHA-256 receipts linked to the exact snapshot, typed query and result.

Run from repository root:

```sh
cargo build --manifest-path Idea-app/a9-staging/proof-checker/Cargo.toml
# The canonical development document has two disjoint positive help claims.
Rust-Research/target/debug/idea IDEA_DB discourse-deduce DOC QUERY.json > RESULT.json
Idea-app/a9-staging/proof-checker/target/debug/idea-deduction-proof-checker IDEA_DB DOC QUERY.json RESULT.json
```

Actual authored development fixture: two distinct-claim proofs, each independently accepted against the cold graph. Three independent modified receipts were rejected (forged cross-document role, changed predicate byte span, fabricated binding). No independent held-out test data was accessed. The source claims are text-derived candidates, not independently authenticated external facts. Verification is witness soundness relative to the stored graph and query, **not** completeness, abstention correctness, unrestricted English understanding, or a full Lean proof.
