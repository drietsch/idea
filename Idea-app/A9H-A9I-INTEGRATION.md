# A9h–A9i: active quantifier acquisition and bounded long-document reading

These are integrated operational capabilities of the Rust IDEA application, not claims of unrestricted English understanding. No conventional LLM or neural weights are used. The existing independently frozen T1/L1 and RepLiQA candidates are unchanged.

## A9h — operational quantifier acquisition

The learner receives an opaque operator, a supplied finite hypothesis language, and complete operational set worlds. It picks experiments using maximin information gain (minimum eliminated alternatives after a resolved Boolean label), asks for observations, eliminates incompatible executable procedures and activates only a unique, confirmed survivor. Unknown labels never count as rejection. Contradictions block activation; append-only correction and versioned policies preserve history. Membership completeness and hypothesis-domain attestation are explicit. Predictions are conditional, not asserted world facts.

Six supplied executable candidates include universal subset, nonempty universal, ordinary existence, exactly-one intersection, no intersection, and existence of a failed member. The experiment pool includes 84 set worlds with universe sizes 1–3. A separately implemented evaluator checks candidate selection and applications; an independent imperative simulator supplies toy controller labels. This learns the operator's procedure **within the supplied family**; the family and primitives are not yet invented, nor are raw human-language quantifier meanings acquired.

Actual development verification on an isolated persistent graph:
- Six opaque operators uniquely acquired in 20 measurements (3, 4, 3, 3, 3, 4). All 504 candidate/pool predictions independently matched in native module tests.
- 24 authored size-four predictions independently checked by Python and Rust receipt verification; all 24 recovered and rechecked after a cold opening.
- Unknown, conflicting, incomplete and out-of-domain observations; wrong-experiment feedback, tampered and stale receipts; corrections and historical policy versions 0, 1, 2 tested.
- Actual application working checkpoint: four separate opaque controllers acquired in 13 observations, persisting 21 new records (four inquiries, 13 observations, four active policies). 12 additional cold predictions and independent receipts match, including explicit incomplete-world abstention. Graph read-only replay unchanged. The private development graph contains 5,612 logical records, not all suitable for public redistribution.
- Browser and CLI expose start, next experiment, active feedback, challenge, activation, conditional application and receipt verification. The simulated teacher is explicitly marked as controlled, not an independent human or real-world teacher.

For exact API and smoke reproduction, see [A9h operational acquisition](a9h-staging/README.md).

## A9i — bounded document evidence windows

The previous typed evidence reader was limited to a short passage. The new read-only route admits a bounded larger input (up to 256 KiB), using disjoint complete source windows with exact UTF-8 byte offsets, per-window work bounds and explicit unresolved diagnostics. It does not silently truncate a block into a new meaning. Each candidate retains its local window identity and local witness; identical local internal IDs in different windows are not assumed to be the same entity.

Actual authored CLI/protocol cases:
- A source above 16 KiB returned two exact local original spans, retaining distinct window keys even when internal IDs repeated. Oversized blocks were marked unresolved, not interpreted.
- A name-dependent conditional case returned no unconditional candidate.
- A 33-block source was processed in a disjoint 32+1 partition, with two local candidates and 31 unsupported blocks explicitly unresolved.
- All graph backing and companion files stayed byte-identical across the authored reads.

There is no cross-window coreference, global proof, or guarantee that the document answer is complete. A local candidate must never be treated as a verified global claim. See [A9i limits and API](a9-windows-staging/README.md).

## Application browser

A real 430 px browser run exercised long-document input (two separated candidates), interactive acquisition and experiment feedback, simulated activation, conditional application and receipt checking. All checks passed with no horizontal overflow or JavaScript error.

## Next independent gates

The previously frozen formal logic test passed its finite T1 gate; the independently frozen legacy reading route performed poorly on held-out human data (see A9g). The full typed-reader human gate and independent L1 raw English compilation evaluation remain pending on their **original unchanged candidates**. No partial score, no selection, and no new training on the test data. These new authored development cases are tracked separately and excluded from future independent evaluations. English competence remains open; Rust coding acquisition is downstream of that gate.

Full integrated verification: all 207 regular Rust tests passed (including the actual registered evidence reader and long-window smoke tests) and all 1,137 earlier coordination/grounded cases reproduced in the separately invoked historical regression. The frozen independent evaluations were not changed.

A further independent Python read-only audit replayed all eight newly authored inquiry roots, 28 immutable observations, 21 deterministic experiment selections, 20 simulator labels, two supersessions and eight activation-prefix version spaces, including the exact 84-world pool digest. No logical or physical database change occurred. Reproduce using [the provenance audit](a9h-staging/quantifier_provenance_audit.py) on the disposable smoke graph.
