# A9k — measured categorical window attention

The frozen A9g human-context reader returned no positive witnesses; the new A9k path addresses bounded allocation of local reading work, not the underlying language coverage limitation. It is an opt-in scheduler, not a neural model and not a proof generator. The original A9i document-order entry point and output contract remain unchanged.

## Implementation

`a9_window_attention.rs` ranks an immutable set of existing local windows in one of three modes: source order, literal distinct query overlap, or an evidence-backed categorical table. It may inspect raw spelling and structural cues before calling the unchanged local reader, but no feature constitutes an answer, relation, negation, identity or world fact. Independent reviewed annotations are compared only after the actual local reader and byte-span remapper have returned. Repeated support from distinct documents/template groups permits a discrete priority; unknown and conflicting evidence remain neutral. Complete measurement and table replay preserve exact source and reader-version pins. Challenge appends a new version and withdraws the old. Active selection measures prospective top-K membership change without any reader calls, answer labels or writes.

The window order is a verified permutation; the same per-window proof/candidate budgets and complete local proof receipts remain enforced. The user chooses 1–32 calls. Unattempted, oversized and unresolved windows are explicit; the returned navigation and evidence are in original source order. The scheduler cannot merge local identities, assert global completeness, or turn unknown into false. No raw text, name, annotation or neural parameter is persisted by the policy.

## Verified actual development path

Exact source SHA-256 `0dd45c4429c69bd5e1739724de92c68901e3e667710573d0452152f20f683737` (attention); `51eece71f2ab486f8625b5d48427c2c1934d8ad211acd6d2de3e6d7040e46525` (window adapter). Final integrated Rust binary `df9b4c8c5e80204b7c0b26abb7a8ddb81b98925eeab84ffbb8c0c61992fd9396` (Rust 1.101.0, locked dependencies); both pinned source byte strings embedded exactly. Final learned source pin `7aa83f6bb1a1cb39fd5d6422c342c487c3a75643a4ecb24a5f266de7918140c2`.

The actual authored-only training fixture registered three matched independently annotated local measurements from three distinct documents and two template groups, each one local candidate/one exact match/zero wrong. One categorical cell became `supported_useful`; its table digest is `d75ed495cdedcd9ffc454a661ce1adf9ef48b565dba85ef9a9a0f3a8a062be3c`. The actual final CLI comparison used a deliberately authored late-relevant window separated by one withheld oversized block:

| Mode | K=1 | Actual local calls | Local candidates |
|---|---|---:|---:|
| Document order | [0,1] | 1 | 0 |
| Literal overlap | [0,1] | 1 | 0 |
| Learned categorical | [1,0] | 1 | 1 independently matched |

With K=2, all exact local candidate and receipt bytes matched across the schedule orders; the actual direct local call independently reproduced the selected receipt. The original default entry point still exported the same candidates without new attention fields. All 16 graph companion files were unchanged by read/plan/active operations. Active feature-only selection had symmetric top-K membership difference 2, zero reader calls. Explicit challenge withdrew the old policy; the new version cold-replayed, and the old request explicitly fell back to source order.

The real Chromium UI (430px mobile and 1280px desktop) verified zero-call planning, bounded one-call execution, source-order window display, missing-policy fallback, actual policy registration, learned one-call local witness and policy status, no horizontal overflow or JavaScript errors. The canonical private development graph gained one authored attention policy only, with all other 15 companion files unchanged. This graph is distinct from the public reviewed v7j fast-start archive.

Native focused A9k tests 3/3 passed with exact source embedded, original A9i window regression 7/7 passed, and the full 228-test Rust suite passed. The [prospective independent scheduler harness](a9k-eval-staging/PROTOCOL.md) has 12/12 independent Python mechanics tests; the independent actual **development** API smoke verified a separate lexical plan and one exact directly remapped local witness. No independent scheduler-benefit population was generated or scored. The above one authored example demonstrates mechanism, not a general effect size.

[API, policy and fixture details](a9k-attention-staging/README.md) · [Prospective independent evaluation](A9K-WINDOW-ATTENTION-PLAN.md). Real human-language competence remains separately open. The next independent attention comparison must be frozen from disjoint eligible cases, measure the same call/receipt budgets and actual correctness/coverage, and compare learned scheduling to both source-order and lexical baselines. Do not select or tune windows on the failed A9g test items.
