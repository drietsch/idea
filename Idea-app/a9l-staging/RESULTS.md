# A9l — verified persistent typed procedure reuse

This is an authored development result using existing replay-verified controlled A9j source programs. It does not establish improved synthesis/search performance, arbitrary primitive invention, human English semantics or equivalence outside the frozen finite domain.

## Executable result

- New source module SHA-256 `fedb7afac88c6de1a9cc90e72c910d4c154264a64b8f24f69f34924216f3e19f`.
- Root-pinned integrated CLI binary SHA-256 `b46020d20f5d6e25fe02d8a1a380da269cb017e5edeb97fdab3382306a7bb72e`.
- Cargo `--locked` targeted tests: **3/3 passed**, 135 filtered, 16.07 s after compilation. The tests verify proper typed subtrees, invalid typing, the authored extension guardrail, actual two-source Grafeo promotion, wrapper substitution, invalid/stale receipts and cold source-version invalidation.

## Actual discovery and reusable typed definitions

Actual executable discovery on a disposable v7i graph used existing current A9j inquiries `a9j-canonical-comp-a` and `a9j-canonical-comp-b` (distinct finite behavior IDs for the controlled `two_pass_and_failure` and `both_overlap_and_external_scope` profiles). Both current, independently replay-verified source policies contain an identical proper Set operation `intersection(restrictor,scope)` and the identical composed Nat operation `cardinality(intersection(restrictor,scope))`. The library promoted those exact typed subtrees with distinct source inquiry/behavior IDs, original AST hash/path and exact active policy version/evidence pins. Neither repeated trivial leaves nor finite-equivalent-but-different source expressions qualify.

Two later wrappers use the promoted Set definition through explicit references:

```text
P = cardinality(union(ref(intersection(R,S)), difference(R,S))) > 1
Q = ref(P) AND NOT(cardinality(difference(U,R)) > 2)
```

The first expands to P = `|R| > 1`. The second has a direct dependency on P and a transitive dependency on the promoted Set operation. It expands to Q = `P AND NOT(|U \ R| > 2)`. The source Set and Nat definitions returned exact typed values (intersection set and cardinality) on an authored finite application; the wrappers returned Bool.

| Persistent procedure | Signature return | Compact AST nodes | Expanded AST nodes |
|---|---|---:|---:|
| Promoted exact Set intersection | Set | 3 | 3 |
| Promoted exact Nat cardinality of intersection | Nat | 4 | 4 |
| P wrapper referencing promoted Set operation | Bool | 8 | 10 |
| Q wrapper referencing P and transitively Set | Bool | 9 | 18 |

These are structural compact/expanded counts, **not measured search or acquisition savings**.

## Exact finite substitution and explicit domain guardrail

All four procedures independently replayed compact-reference execution against the expanded AST over every one of the pinned 340 complete size-1–4 worlds. The standalone actual CLI smoke independently reconstructed their typed AST/hash serialization, exact result-value vector hashes and interpreter step counts in Python: **1,360 complete typed compact/expanded comparisons passed**. Four actual typed application receipts also passed exact cold replay.

P and Q have **different exact procedure IDs/ASTs/dependency structure** but matching result vectors within that domain (finite result hash `713f8ac30bc7be58536f27ee7587e9e0cec55a80152e8982cd10842f06ba8450`). They were not merged. The separate authored guardrail enumerated all 69 size-1–4 count signatures (340 labeled worlds) and found agreement, whereas at size 5 they disagree on 12 of 56 signatures (320 of 1,024 labeled worlds). This is a deliberately authored counterexample to extrapolation, not a bug or a held-out evaluation result. In the actual smoke, direct test-only Python evaluation of the explicit expanded ASTs at size 5 with two R members returned P=true, Q=false; the application **refused size 5 for all four procedures**, including the transitive Q wrapper. Incomplete worlds were also refused.

Each proof explicitly pins the original A9j grammar/catalog/pool, separate typed wrapper grammar, complete domain, typed signatures, source pins, exact compact/expanded AST and transitive dependency closure. No old bounded behavior-class proof is reused outside its domain. Extending the domain requires a fresh proof from original exact expressions/prequotient grammar.

## Actual Grafeo persistence and source revision

`procedure_library_smoke.py` executed through the integrated IDEA serve entry point on a separate exact copy of live canonical v7i, not any frozen evaluation graph. It checked the read-only inquiry/library inventories, discovery, precise promotions, typed wrappers, exact verification, old/forged receipt rejection and cold graph integrity. The smoke took 84.625 s, including actual source/procedure replay and graph/process startups; this is an engineering timing, not a throughput benchmark.

After four definitions were active, an explicitly authored unknown measurement challenged one pinned A9j source inquiry in the disposable graph. The original source policy became inactive and both promoted definitions and P/Q wrappers became stale, including Q transitively. Application abstained, receipt verification rejected the old decisive result and new composition with the stale wrapper was refused. An explicit source correction and reactivation under source policy version 1 (same behavior) did **not** make the old definitions current. Rediscovery from exact current source pins produced a distinct new promoted procedure ID and current typed execution. A fresh process cold-replayed all four old stale records and the one new valid record.

| Disposable graph stage | Main graph records | Intentional append delta |
|---|---:|---|
| Exact v7i copy | 5,693 | — |
| Two promotions + two wrappers | 5,697 | 4 reusable procedure definitions |
| Source challenge/correction/reactivation + new promotion | 5,701 | 2 source observations, 1 source policy, 1 reusable definition |

Original canonical v7i bytes were unchanged. Both read-only cold cycles preserved the disposable graph's exact logical/physical fingerprints. Final disposable graph logical SHA-256 `86b4c3c312c17b0b11c7459ccb240dde831d84e2a5e98c0528d9f852d3a87a26`, physical SHA-256 `4ec30c23d0d546de06c84fc6a265c7953851ed7f4a5cb8fc06f826ab4ec9762a`.

## Independent provenance replay

`procedure_library_provenance_audit.py` independently reconstructed exact content-addressed procedure cores, typed signatures, original source AST JSON-pointer subtrees and policy version/evidence fingerprints, typed expansion, source/dependency links and transitive closure, and finite proof hashes. It opened only the five new library records and their exact two named controlled A9j inquiry sources/pinned historical versions, plus aggregate graph integrity checks. No new measurements were produced.

The independent Python audit passed all **5 procedure records**, 6 exact source occurrence pins, 2 direct/3 transitive dependency pins and 5 × 340 = **1,700** compact/expanded finite-world comparisons; independently reconstructed current validity exactly matched four stale and one current definition. Runtime 21.746 s, with unchanged logical/physical graph. The actual smoke and independent audit summaries/traces and exact authored exposure hashes are retained privately; source-only scripts and docs are reproducible without a corpus.

## Next milestone

This proves persistent typed structural reuse and bounded substitution consistency under current source evidence. It does **not** prove search improvement. Next, independently evaluate whether a library of activated exact definitions reduces candidate evaluations, measurement count or computation under equal accuracy/coverage and matched resource budgets on disjoint procedural-target lineages, without introducing stale or out-of-domain dependencies. Human-language binding remains separate and grounded, not inferred from a procedure name or simulator profile.
