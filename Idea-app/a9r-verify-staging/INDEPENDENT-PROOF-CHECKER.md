# A9r R3 independent finite syntax proof checker

## Implementation boundary

`Rust-Research/src/idea/a9r_verify.rs` checks the current A9r typed fragment catalogue and raw lexical lattice. The producer composes overlapping fragment instances by joining partial reading/parent vectors. The checker uses a different search: independent exact raw-span path enumeration, typed placement matching, and enumeration of possible incoming parent/relation/reading assignments. No producer agenda, join memo, search index, candidate count, frequency score or preferred reading is used to establish a checked candidate set.

For each candidate full tree, the checker verifies every compatible fragment's entire complete basic star, including root or incoming parent, exact internal directed edges, both directions of adjacency/non-adjacency, external endpoint shape, outgoing open-port multiset and exact multiplicity. Coverage requires explicit internal body support for every non-root edge, an explicit source root, and all source spans. An open port alone cannot supply an edge. A complete nonreusable fragment/weak-reading competitor is retained even when another tree is entirely reusable and lexically admitted. The entire diagnostic leaf set and reusable/lexically admitted proof subset are compared, not merely one successful proof path.

The parent-assignment enumeration is exhaustive within the bounded catalogue because every admissible full tree must choose one explicitly supported incoming edge or root at each source-span position. Each possible supported assignment is considered; cyclical/multiple-root/disconnected assignments are not trees. The independently selected reading IDs and complete star closure determine the final exact set. Their comparison checks additions, omissions, distinct reading/segmentation choices, missing/repeated leaves and nonadmitting competitors. A protected vertex is preserved as a syntactic flag; it is not itself a semantic reading.

## Evidence binding and refusal

The Store loads the exact registered private source catalogue, replays the actual lexical receipt, and calls the independent checker. The production checker additionally requires the pinned catalogue/aggregate/receipt fingerprints; synthetic catalogue input is accepted only in native `cfg(test)` fixtures. The checker independently verifies the current fragment body IDs, connected bounded fragment shapes, source witness/support counts and reusable slot-diversity conditions. For the actual lexical source it verifies exact record hashes, EWT TRAIN source and commit, observed document/sentence support counts, raw form versus case-variant relation, exact lexical shape/lemma and admission threshold. For derived morphology it binds the independently replayed procedure receipt and exact candidate digest to the selected raw spelling/reading. Wrapper evidence binds its original source record and component alignment; even a weak uncomposed wrapper on a legal full raw path blocks unique admission. A legal path with missing direct reading inventory is also unresolved, not silently deleted.

These checks do **not** independently authenticate the original external EWT text or prove the human parse. The external source custodian's validation and current exact runtime source/witness replay are distinct requirements. This module verifies the finite registered evidence and its logical consequences, not where the original annotation truth came from. It does not infer a semantic scope, choose a noun sense, recognize box versus whole-scene count, authorize a measurement, or assert a world fact.

`verify_finite(catalog, lattice, text, claimed)` returns a sealed checker receipt:

- `verified_complete_candidate_set` only when the independent full typed candidate/leaf set, exact raw-path/placement/catalogue-examination counts and derived conservative status match the complete parser receipt. Unique conditional syntax additionally requires the producer's unique-admissible status, one checked candidate, and no structural blocker.
- `verification_resource_abstention` if the independent checker cannot finish its bounded search. Candidate soundness, completeness and uniqueness are all unverified; there is no selection from a truncated prefix.
- `verified_parser_refusal_no_uniqueness` if the producer exposed no candidates and explicitly withheld completion; this checks the refusal envelope only, not finite impossibility.
- An error if a contradictory, stale, malformed or tampered claim is found. Changed source, IDs, fragment support or compatible/reusable leaf sets cannot yield a verified candidate.

All semantic, human-parse and world-commitment flags remain false. Replay re-evaluates the exact current evidence. The proof does not establish language completeness outside the source catalogue and declared lexical/fragment family.

## Bounds and remaining implementation limits

The production source input cap follows the actual lexical lattice (1,024 UTF-8 bytes and 256 span edges). The typed limits are at most 16 path-local tokens, eight direct reading alternatives per span, 4,096 placed fragments, 65,536 search states, 128 distinct complete trees, and 4,096 aggregate diagnostic/proof leaf references. Both paths and all compatible placements are included in resource accounting, with a fixed one-million catalogue-entry examination ceiling. The independent checker also caps its deterministic structural-work units at eight million, separate from the producer's states. It never uses an exceeded cap to certify uniqueness.

One development limitation remains: the independent structural-work counter charges catalogue fitting attempts, recursive placement work, parent branches and complete-leaf checks; MRV domain compatibility scans are bounded by the finite state and placement ceilings but are not individually charged. Before an independent human gate freezes a production candidate, those scans should also be charged against the deterministic work cap, with explicit measured wall-clock and resource policy. No current result is a claim of unbounded complexity or general parsing completeness.

## Authored verification controls

The module includes five native tests using invented in-memory catalogues/lattices (not runtime source registration): a new three-token tree assembled from overlapping complete-star edge fragments (`Amber nests settle`), exact replay and altered/missing leaves, weak complete competitor omission, duplicated open port and forged support, producer and independent resource refusals, lexical receipt mutation and weak-wrapper refusal. The separate A9r authored oracle supplies independently specified exact candidate sets; no held-out human row, source label, answer or hidden benchmark population was opened by this checker implementation.

Source SHA-256 at pre-native-test freeze: `fcbdf687e106d97168c97c44446efa3d1e8c7879b7b4402a95cfb57ca935e78e`.

### Native verification observed

The integrated native test executable with SHA-256 `69a18a965c4cb3c9582a9174396ccef64b269946ed765760e6793d5a23a629e9` passed all five checker tests listed above. The same run passed both independently authored oracle harness tests: the composer matched the exact intended candidate sets or declared refusal on 21 authored controls, and the checker matched/rejected tampering on all 22 authored controls. This is native operational evidence for the declared finite tree and exact proof-set contract, not independent human-annotated syntax accuracy. Actual pinned source application probes and any human-language gate are separate.
