# A9r R1 — prospective EWT TRAIN fragment acquisition

Frozen design before raw access. Development only, no semantic or test labels.
Use exact prior-exposed EWT r2.18 commit b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c,
TRAIN SHA d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143,
license SHA b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7.
UD annotation CC BY-SA 4.0; underlying human text remains private. Archive
88e912ebf91f5b7c9e3cbc041387546d7b129d709c376804b1284e3f07495a9f; exact two
members from A9q. No dev/test or answers. Require a separate exact parent
authorization tied to scanner, this preregistration, exact authored mechanics,
and pinned A9q parser source. No raw access before it. No graph writes.

## Population and projection

Parse complete TRAIN with the reviewed A9q strict basic-tree/text reader
(known whole denominator 12,544 sentences/540 docs/204,578 regular basic tokens,
2,614 wrappers/37 empty nodes). Select all sentences containing a PUNCT '?' OR
a forward lexical how/many pair (matching casefold form OR lemma). Denominator
includes all rows, candidate counts and exclusions, not just successful rows.
Exclude entire candidate sentence for wrapper/empty nodes, non-exact UTF8
source spans, missing lemma or XPOS, or >64 basic tokens / >8192 UTF8 bytes.
No repair, normalization, selection by score, or replacements.

Enumerate every distinct connected strict subset of 1–4 vertices consisting
of a singleton root; one directed edge; a radius-one head star with 2 or 3
children; or a directed two-edge chain. Never export a fragment covering all
vertices of its sentence, even if it is short. Root singleton needs actual
root witness; other singletons not acquired. Each vertex is ordered by
source token order, with an exact UPOS, XPOS, complete FEATS and either
a SHA256 of exact lemma or a typed slot. Produce two abstraction variants
per projection: literal all vertices; abstract all eligible nonprotected
NOUN or ADJ vertices. To avoid operator leakage, authored protection includes
how/many, scope/cardinality/negation/reference/visibility/location cues,
pronoun/DET/ADP/NUM/SCONJ/PART and any dependent in protected relation classes.
No other lexical generalization and no inferred semantic role. Protected
matching is conservative: additional unknown cues may remain, never claim
scope resolved. Unseen literal lemma digests never become lexical admission.

Each vertex's outgoing star is complete under original **basic UD** tree only:
record every selected child as internal consumed edge; every omitted actual
child as an open typed outbound port containing exact endpoint shape (not
lemma), relation, direction and adjacency. Port multiplicity is retained;
outbound boundary closed only if zero omitted children, and the original
star receipt proves exactness. Incoming is internal consumed, observed
root, or explicit open port with exact governor shape, relation, direction
and adjacency. Incoming/root exclusivity required. Open ports describe
actual omitted observed neighbors; unobserved evidence must not imply
absence outside this specific complete basic star. No enhanced graph,
coreference, semantic claim or inter-sentence join. For every vertex pair
record observed chronological order and adjacency (true or false); no
synthetic agreement relation beyond exact recorded FEATS.

Canonical body uses local indices ordered by original token position; no
source-relative absolute position, doc or sentence ID in catalog body.
All fragments deduplicated by SHA256 of canonical JSON bytes. Exact duplicate
witnesses are not counted twice. Reusable if >=2 distinct original docs and
each abstract slot has >=2 distinct observed lemma digests across distinct
docs (not merely two lemmas in one doc). Retain nonadmitted bodies privately
and report their counts. Full corpus tree remains private; no full-tree
template exported.

Private witnesses are exact source rows/groups/annotation/block/token-row
digests, UTF8 byte span offsets and hashes, lemma digests, original mapping
and complete-star witnesses with endpoint token IDs/shapes and row digests.
Per-witness replay recomputes body from exact source tree before accepting;
support replay independently reconstructs all per-document/per-slot counts
from witnesses. Original human text and original source IDs are not exported
at all: IDs are digest-pinned; private witnesses are still sensitive and
must not be published. Private content-addressed literal hashes may be
dictionary reversible: they and complete source-derived bodies are *not*
public aggregate. Only source attribution, denominator, counts by family,
abstraction and reuse, all anonymous aggregate artifact digests may be
reviewed for publication. No source body or witness digest indexed by a raw
row in public aggregate. Runtime caller attestation is not authentication.

Scan outputs are written once to a new private destination; exact source
identity and archive member hashes checked before parsing. Freeze raw access
only after authored tests (Unicode, invalid spans, wrappers, partial versus
complete star, incoming root, shared ports, duplicate group, slot diversity,
full-tree exclusion, tamper) pass. Any execution/resource failure stops and
needs a separate prospective amendment. No benchmark or held evaluation
population access. R2 composition and R3 independent verifier are separate
future implementations; this scanner cannot certify complete syntax or
uniqueness. Report all support failures and aggregate limitations.

Global ceilings: 100,000 unique fragment witnesses and 50,000 fragment bodies.
Exceeding either causes a hard failure with no catalog or aggregate output,
never a partial acquisition. Maximum one selected sentence retained at a
time outside the private aggregate catalog. The two support replayers use
different set/group representations; no quadratic cross-product.

Aggregate reports support failures (nonexclusive), family/abstraction/admission
counts, anonymized open incoming/outgoing port counts, closed-star counts and
slot arity, not individual typed fragment descriptors. Witness-star verification
uses an independent implementation against the exact original sentence tree,
including outgoing endpoint shape and multiplicity, original UTF8 byte span,
source row and proof of no omitted dependent for closed ports. Authored controls
tamper a closure and remove an original child; both must be rejected.
