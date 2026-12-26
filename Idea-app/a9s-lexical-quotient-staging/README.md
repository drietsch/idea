# A9s preflight: exact syntax-level quotient of lexical provenance

**Status: source-only prospective staging.** This does not change A9r, its frozen candidate, its graph, its parser, or its evaluation. It has not been run on any actual source sentence or prior result. The supplied aggregate diagnosis was that one authored A9r token had 12 raw provenance readings in just 5 exact lemma/UPOS/XPOS/FEATS classes and another had 9 in 6 classes. Counting provenance duplicates as distinct syntactic alternatives consumes the unchanged 8-reading syntax budget unnecessarily. This preflight addresses that mathematical distinction without raising the budget or introducing weights. It does not imply the original query would become parseable; other paths, grammar, ambiguity, support and work ceilings remain.

## Exact finite quotient

For each original raw span edge, let `r` be one member of its immutable source-replayed lexical inventory. Define

`K(r) = (start_byte, end_byte, surface, lemma, lemma_sha256, UPOS, XPOS, exact FEATS map)`.

Two members are equivalent **only at this syntax interface** iff all key fields are exactly equal. No lowercasing, feature weakening, lemma normalization or semantic sense equivalence is performed. Different spans (including repeated words), surfaces, lemma bytes or hashes, POS tags and feature maps remain distinct. The quotient class identity is `a9s-class-` followed by SHA256 of the canonical JSON object `K`; the verifier additionally checks pairwise exact equality, so membership is not justified by a hash alone.

Each class contains all original full member records with their immutable IDs, exact source evidence, observed/case-variant/derived distinctions, original admission and exact-form-attestation flags; a separate list records all admitted member IDs. `class.admitted` is true exactly when **at least one original separately source-replayed member** is admitted. This is not a new source-form observation or semantic assertion. A weak member is not upgraded; source-form attestation remains per original member. All weak-only classes remain candidates/competitors. No arbitrary representative, selected semantic sense, frequency/rank score, or best path exists.

Every source span, punctuation/symbol, orthographic-versus-overlap indicator, original wrapper path (including weak/unusable alignment and reusable blockers), morphological candidate/refusal receipt, and source diagnostic is preserved unmodified. In particular wrappers are **not** quotient members and remain separate structural alternatives; the receipt records reusable-wrapper composition blockers. Missing readings remain missing. Source refusals remain refusals and return no classes.

The existing syntax reading cap is still 8, but the prospective adapter would apply it to the count of exact syntax classes per span. More than 8 classes results in `quotient_complete_class_cap_exceeded`, with every class still present; it must not be interpreted as a complete compositional search. The source's existing A9r envelope, exact UTF-8 bytes, span inventory, maximum complete source input/span/alternative/receipt limits and exact source replay linkage are checked. No source clipping or new search budget is introduced.

## APIs and independent checker

This standalone Rust source imports only JSON and SHA256 dependencies; no Cargo project, application module, database or API endpoint is changed.

```rust
pub fn quotient_propose(raw: &str, lattice: &Value, source_replay: &Value)
    -> Result<Value, String>;
pub fn quotient_verify(raw: &str, lattice: &Value, source_replay: &Value,
                       claim: &Value) -> Result<Value, String>;
```

A future Store integration **must generate and reverify the actual current A9r lexical receipt using registered source**, then pass its exact `verified_exact_lexical_lattice_receipt` to this preflight API internally. The pure Rust functions verify receipt linkage/structure, not external authenticity; caller-supplied JSON is never an authenticator. The receipt explicitly states `external_source_authenticated:false`, `human_semantics_acquired:false`, `sense_resolved:false`, `semantic_equivalence_claimed:false`, `world_commitment:false`, and `classic_weights:false`. This staging is deliberately not exposed via a public route.

The producer groups source records by their canonical key digest and includes the exact full member inventory. The independent checker does **not** call the producer, its grouping/key constructor, lexical-envelope validator, token validator, or wrapper-count function. It independently reconstructs keys from the exact named fields and hashes them with a separate digest implementation; validates raw UTF-8 span coverage, exact original source/member/wrapper receipt IDs, source pin/replay linkage, source bounds and preservation; enumerates every member pair per span and checks `same class iff exact field equality`; proves the claimed partition is total, disjoint, no unknown/duplicate members, and all member objects exactly match the original source. Independently recomputes each class's admitted witness IDs and all counts/cap/wrapper-blocker flags. A syntactically valid resealed hash alone is insufficient to pass. This finite checker is independent of the grouping algorithm, not a proof of grammar correctness or external source authenticity.

## Prospective integration and evaluation gate (not executed)

1. Keep A9r source and frozen candidate immutable. Open a distinct A9s candidate after current A9r evaluation is finalized. Adapt a new composer/checker boundary to the exact class keys; don't substitute an arbitrary original member ID or erase a weak competitor. Retain the original lattice alongside a verified quotient, including exact member evidence. Tree/placement proofs use the new class ID and key, with **all** original member IDs and admitted witness IDs accessible and receipt-bound. Invariants apply to each class separately.
2. The independent finite syntax checker must first verify the quotient against actual current raw lexical replay and then independently enumerate compatible class-level trees, not trust producer grouping/candidate counts. A unique *syntax-class tree* is not a unique source observation, word sense, semantics, or a human-attested parse. Use a distinct result schema and digest identity so A9r claims cannot masquerade as A9s proofs. Preserve existing wrapper/unresolved-path blockers and all other fixed search/resource ceilings.
3. Keep app transport below its actual receipt/request bounds. This source-only full-copy receipt retains complete member objects for easy auditing; a production compact representation may instead bind ordered member IDs to the **full original immutable lattice** and recheck all exact member values there, with no omission. Do not duplicate huge source evidence needlessly, and return an explicit whole-receipt resource refusal if the exact proof cannot fit. Never truncate a member/source/wrapper path.
4. Prospective freeze exact A9s source, upstream artifacts, class equivalence, unchanged 8-class budget and other resource ceilings, candidate binaries, evaluator and exposure ledger **before** selecting independent unseen human data. Use fresh source-group separated inputs and exact novelty/provenance checks; exclude all prior exposed controls. Compare frozen unmodified A9r and class-level A9s on identical new eligible inputs. Evaluate lexical partition/replay integrity, class-budget reductions, exact conditional syntax correctness, ambiguity/refusals and resource bounds separately. No success claim from the already-exposed authored motivation or this synthetic preflight.
5. Any broadened language competence requires separate semantic/grounded evaluation; exact syntactic identity is not meaning. This preflight supplies no new human labels, corpus, lexicon, grammar acquisition or world knowledge.

## Authored native mechanics evidence

The standalone source was compiled with the installed Rust `1.101.0` directly via `rustc --edition=2021 --test -C opt-level=0 -C debuginfo=0`, linking existing serde_json and sha2 rlibs only. No Cargo invocation, Store, graph, real corpus, actual A9r probe or gold data. `run_authored_native.sh` records the exact compiler command/dependency hashes/source/test-binary SHA and private fixture outputs; `make_exposure.py` creates the deterministic normalized text/ID hash delta from those outputs and additional authored failed-call literals.

Five of five synthetic tests passed (0 failures):

- A made-up token's 12 provenance members partitioned into 5 exact syntax classes; 9 admitted members became 4 admitted classes. Both wrapper paths and all member evidence remained. The independent checker verified all 66 intra-span member-pair equivalence decisions, plus the separate punctuation span. No real lexical observation was fabricated or claimed.
- Nine distinct synthetic feature classes stayed nine and explicitly exceeded the unchanged limit of 8. No member was pruned.
- Seven independently resealed claim tamper variants (missing class, duplicated member, changed admission, changed key, omitted wrapper, changed morphology, false semantic flag) were rejected. A changed raw input also failed.
- UTF-8 surface offsets, case-distinct lemmas, repeated raw spans and an unknown punctuation edge remained separate.
- A source refusal remained a refusal; an oversized malformed complete source, stale replay and duplicate source member failed closed.

All fixture source-shaped receipts are explicitly invented mechanics-only inputs, not EWT or an actually authenticated Store replay. No real A9r query was rerun, inspected or retuned. These unit tests establish the exact partition and checker mechanics only, not a working parser nor an independent language result.
