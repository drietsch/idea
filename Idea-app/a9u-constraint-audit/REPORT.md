# A9u independent finite authored oracle

This is **synthetic constraint-mechanics verification**, not a linguistic or independent human-language evaluation. The entire input population, expected exhaustive candidate/proof sets and original placement/domain inventories are authored nonce data, frozen before candidate execution. No corpus, old real probe output, or human label was consulted.

Frozen inputs:
- preregistration SHA `40e091309ee23fdd98e93e9d77ba353d02b312018e0700d758b7bc0e112318fa`;
- oracle generator SHA `4e62cb8e1ebc56394686881b018d029d9859b4b115e99f62ef00a79521d1e7e2`;
- complete fixture SHA `93e1ff469dbfd7473bc124cf538f4595923783917e55b6288398c670536b49eb`;
- complete original placement/domain inventory SHA `2ce47366098d867a91e6dd185f6e5b0aa7a0605f1e9b48eb86cde3a0a97fb837`.

19 authored cases, 21 independent component paths, 61 initial explicit root/edge placement instances. Python exhaustively enumerates 1,072 class/parent assignments, retaining 299 well-formed rooted trees before full support and complete-star compatibility; 14 exact diagnostic candidates survive all complete contracts. It independently computes every matching fragment placement and reusable/admitted subset. The candidate's independent checker does not have access to these authored oracle expected outputs during live production.

| Oracle status | Cases |
|---|---:|
| Unique candidate requiring independent verification | 4 |
| No complete syntax | 8 |
| Unadmitted syntax | 1 |
| Ambiguous syntax | 3 |
| Unresolved star path | 1 |
| Unresolved component path | 2 |

The authoritative status and candidate sets are in `AUTHORED-FIXTURES.json`; complete independent placement/domain inventory in `AUTHORED-PRUNE-INVENTORY.json`. Both files regenerate byte-for-byte. The native harness compares both unchanged A9t and new A9u full tree/placement/admission sets, independent full checker verdicts, and validates every emitted new propagation event against exact reconstructed prior branch states and surviving oracle candidates: no compatible placement or joint class-parent value may be removed from any viable completion, and no viable branch can be rejected. A separate fixed proof-reference cap control requires explicit refusal without partial paths or trees.

No accuracy/coverage extrapolation follows. Native verification result is reported separately after integration.
