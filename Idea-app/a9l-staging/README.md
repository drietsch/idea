# A9l — persistent typed reusable procedure library

Source: `Rust-Research/src/idea/a9l_procedure_library.rs`. This phase discovers **exact repeated typed proper subexpressions** in actually activated A9j programs, promotes them as immutable content-addressed definitions, and composes typed wrappers referencing those definitions. It does not merge merely finitely equivalent source expressions, invent arbitrary new primitives, acquire English meanings, or claim improved synthesis/search performance.

## Discovery and promotion

Use two or more distinct current A9j inquiry IDs (2–8 total). Each must have a current valid activated policy with a replay-verified history and finite proof in the same pinned domain. A candidate must occur as the identical original source AST subtree in at least two distinct inquiry IDs **and distinct behavior IDs**. Identical whole programs or merely equivalent outputs are not sufficient. Variables/constants and transparent literal/atom wrappers are excluded; the translated typed expression must be a nontrivial operation and genuinely proper after transparent wrappers are removed.

The source AST traversal retains the original exact JSON subtree, JSON-pointer path, typed translation, return type, free world-set parameters, and all occurrence pins. Each source pin includes inquiry ID, opaque symbol, historical policy key/version/value hash/history/active-evidence hash, exact upstream representative AST hash, canonical source AST Value hash, behavior ID, exact path and subtree hash. Existing A9j status/history replay the source records; promotion re-runs discovery against the current source policies and requires the exact evidence-specific candidate ID. It does not accept a caller-invented source body.

Distinct active inquiries/behaviors establish structural recurrence across acquired procedures, **not statistically independent human-language evidence**.

## Typed library and substitution

A promoted definition uses a typed AST with a signature listing its return type (`set`, `nat` or `bool`) and free supplied world-set parameters (U, R, S). Explicit wrapper expressions may reference existing definitions using exact content-addressed procedure IDs; references carry the same supplied world, not a global entity identity or captured mutable variable. Typed set operations, cardinality, constants 0–2, Nat comparisons and Boolean connectives are the existing fixed primitives. A wrapper must contain at least one valid reference. Type inference, reference/dependency replay, acyclic expansion and all bounds are checked before activation.

The definition ID includes exact source pins, typed signatures, compact and expanded ASTs, finite domain and direct/transitive dependency pins. Each dependency pins its exact record, signature, domain, expanded AST and substitution proof hashes. The transitive closure includes direct and indirect references. The immutable Grafeo record has explicit source-policy and dependency links; cold load reconstructs exact content address, complete source provenance, typed expansion and proof.

Bounds: 32 compact nodes/depth 8, 128 expanded nodes/depth 16, 8 direct reference dependencies, 16 transitive closure members, dependency depth 8, 4096 evaluation steps per interpreter/world. No hidden recursive calls or cycles. A compact AST may contain references; the expanded AST must contain none.

For each definition and wrapper, independently evaluate compact execution by following exact typed references and expanded execution by a different direct finite bitmask interpreter on **every one of the 340 frozen size-1–4 worlds** (69 count signatures). Compare exact typed results, not only Boolean status; the proof pins domain/grammar/catalog/pool, signature, compact/expanded AST, source and transitive dependency fingerprints, finite-result vector hash and measured interpreter steps. This is a new bounded substitution proof for each exact body, not reuse of an old A9j quotient-class result.

Actual application is permitted only for complete finite worlds of size 1–4. Incomplete membership, size >4 or stale source/dependency produces explicit abstention. The Dreamer-authored guardrail is crucial: P = `|R| > 1` and Q = `P AND NOT(|U \ R| > 2)` agree over all size-1–4 worlds yet differ at size 5 with two R members. A procedure and dependent wrapper must both reject size 5 even if their current expressions happen to generalize. A future broadened domain must start from the original prequotient grammar and obtain a fresh proof, never extrapolate a size-1–4 behavior-class certificate.

Structural compact-vs-expanded node count is reported for inspectability, not as evidence of search savings. A future independent reuse gate must measure actual search work and acquisition labels relative to a no-library baseline.

## Current policy and challenge behavior

The source A9j policy's historical record remains intact and its full history is replayed even if the current version is stale. Every current promotion requires the **same exact policy version and evidence digest**. Any source challenge/new evidence invalidates the old source policy; even reactivation of the same AST/behavior under a new version cannot silently reactivate the old procedure. Existing definitions remain inspectable as historical records but their current validity is false; wrappers referencing them are stale transitively. Restore use by rediscovering, promoting a new content-addressed definition with the new source pins, and explicitly composing a new wrapper. Do not edit old definitions or receipts.

All status, discovery, list, apply and verify operations are read-only. Application directly compares compact and expanded execution in the exact requested current world. The receipt pins the request, exact current record/proof/domain/dependency hashes and typed result. Verification rejects stale or altered receipts; verification of an abstention is not a verified prediction.

## Actual Store/CLI/protocol interfaces

`procedure-inquiries` lists up to 32 replay-verified existing A9j inquiry IDs, opaque operator symbols, current status, active behavior/version, and no target labels. `procedure-list` lists up to 32 replay-verified procedure IDs, kinds, current validity, signatures and compact AST/node counts. Both report explicit truncation.

```json
{"op":"procedure-discover","inquiry_ids":["inquiry-a","inquiry-b"]}
```

Select an exact returned candidate ID, not arbitrary supplied code:

```json
{"op":"procedure-promote","request":{
  "inquiry_ids":["inquiry-a","inquiry-b"],
  "candidate_id":"REPLACE_WITH_EXACT_DISCOVERED_ID"
}}
```

Compose a wrapper with at least one existing current exact reference. Example (assuming the selected definition returns Set):

```json
{"op":"procedure-compose","request":{"expression":{
  "op":"greater_than",
  "left":{"op":"cardinality","set":{"op":"ref","id":"REPLACE_WITH_EXACT_PROCEDURE_ID"}},
  "right":{"op":"constant","value":1}
}}}
```

Allowed expression node forms: `variable{var:universe|restrictor|scope}`, `intersection|union|difference{left,right}`, `cardinality{set}`, `constant{value:0..2}`, `equal|greater_than|and|or{left,right}`, `not{arg}`, `ref{id}`. Strict typed inference rejects incompatible results or references, missing dependencies and arbitrary reference-free composition.

`procedure-status` returns the exact procedure ID, kind, current_valid, signature, exact domain, compact and expanded ASTs, substitution proof, source pins, direct/transitive dependencies and stale reasons. Use a complete world:

```json
{"op":"procedure-apply","id":"REPLACE_WITH_EXACT_PROCEDURE_ID","world":{
  "universe":["entity-a","entity-b","entity-c","entity-d"],"restrictor":["entity-a","entity-b"],"scope":["entity-a"],"complete_membership":true
}}
```

A decisive result has `status:conditional_bounded_procedure_result`, `result` typed as `{type:set,members:[...]}`, `{type:nat,value:n}` or `{type:bool,value:b}`. `answer` exists only for Bool. `procedure-verify` receives the exact same `world` and prior `receipt` and independently reconstructs all current provenance and substitution execution.

## Verification

`cargo test --locked --manifest-path Rust-Research/Cargo.toml --lib a9l_procedure_library -- --nocapture` exercises the typed source parser and proper-subtree guard, authored finite-domain P/Q counterexample, actual fresh Grafeo acquisition of two distinct A9j behavior sources, promotion of shared Set and Nat terms, two-level wrapper proofs, wrong type/reference/promotion rejection, typed results, finite-domain refusals, forged/stale receipts, actual source reactivation and transitive invalidation, rediscovery/re-promotion and cold restore. These are authored development tests, not independent retrieval or English semantics.

`procedure_library_smoke.py` is the actual CLI/protocol check on a **separate disposable copy** of canonical v7i, using only existing controlled A9j inquiry sources `a9j-canonical-comp-a` and `a9j-canonical-comp-b`. It independently evaluates compact references and expanded ASTs in Python over the full finite domain, compares proof hashes/step counts, tests the size-five guardrail, cold read-only integrity and explicit source challenge/correction. No frozen A9g/L1 or blind candidate state, external corpus, or human-language judgments are used.
