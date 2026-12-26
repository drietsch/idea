# A9r R1 source catalogue integration

A9r's fragment catalogue is a **private, exact, audited source prior**.
It is not a complete parser, independent human-language evaluation, meaning
learner, or a claim that the original EWT corpus is authenticated by IDEA.
The previously exposed EWT r2.18 TRAIN (commit
`b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c`) source scan validated exact
annotation bytes externally. The application opens only the separately
sealed derived catalogue, not the original TRAIN sentences, labels or gold.

## Exact artefacts

- Full private catalogue: SHA256
  `005630f2cfdff85870973236e3accc928cb046b4a90edb14813f5f58f8aebab9`,
  347,251,743 bytes, 43,352 distinct fragment bodies, 46,558 witnesses.
- Text-free aggregate: SHA256
  `2bc34e2c62ff0c1996b36948c8a8008973028e608c4d81958acd3a396941f449`.
- Exact source-scan receipt: SHA256
  `ba4ad35b4906dcfd73ca6b57596f008e855b8803eebf757396ab7d3e37993d63`.
- Compact private subset: SHA256
  `43b7dba23d796019e9837b851fe0706f5cce1f261331385203ec883f2e6a6f78`,
  233 reusable bodies and 673 witnesses.
- Compact independent review: SHA256
  `bcdab58b2bc972b99c7505ced5331617295d272da1a5cb696c2624d79a76c16c`.
- Exact EWT licence: SHA256
  `b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7`.
  [Official upstream metadata](https://github.com/UniversalDependencies/UD_English-EWT/tree/b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c).
  CC BY-SA 4.0 annotations; underlying source text has separate rights.

The compact subset is convenience transport only. The full 43,119
nonadmitting alternatives are retained for parser competition and completeness;
the subset alone must never establish uniqueness or support an admission.

## Registration contract

The native Rust Store registration accepts an explicit local request:

```json
{
  "catalog_path": "<exact private full catalogue>",
  "aggregate_path": "<exact text-free aggregate>",
  "receipt_path": "<exact source receipt>",
  "compact_path": "<exact private subset>",
  "compact_review_path": "<exact independent subset review>",
  "license_path": "<exact EWT license>",
  "persist_catalog": true
}
```

This is a local-owner-only file-registration operation, not a remote endpoint
for arbitrary file paths. No new caller-supplied catalogue qualifies as the
reviewed EWT source merely by having plausible shape or support. The
implementation checks exact file identity and bytes, source receipt,
complete typed local bodies, original witness digest and source-star receipt
consistency, distinct document/slot-lemma support, full aggregate/interface
counts, compact matching against the full records, and exact source pins.
The original source text and raw ID strings are neither accessed nor
reconstructed. In particular, complete basic star and UTF-8 span receipts
can be replayed as exact source-derived metadata but not independently
validated against the original text at runtime. The custodian's attestation
remains explicit.

The entire large catalogue is streamed one record at a time; it is not
loaded as a single deserialized JSON tree. Loaded typed bodies and support
remain available to both parser and independent checker, and the witness
SHA identifiers remain attached. Exact source-star receipt replay checks
internal children, incoming root/head, omitted-child multiset and closure,
ordered relative adjacency, original ranges, and slot witness identity.
Literal lemma digests bind exact UTF-8 lemma bytes, not a weighted score.
Reuse requires at least two distinct original documents and each abstract
slot having at least two distinct lemma digests across distinct docs.

A private owner-only sibling companion directory is staged, verified and
atomically renamed before the append-only Grafeo source registry is committed.
Only immutable source hashes and safe counts are recorded in the main graph.
A crash before final commit leaves no admitted source; an orphan companion
can be adopted only by replay of exact pinned artifacts. A missing, modified,
symlinked, unexpectedly permissive or extraneous companion fails closed.
Cold load replays all source records independently. Later use in the same
Store rechecks exact registered file bytes, not just timestamps. Read-only
inference and checking must not write new catalogue records or observations.

## Privacy and verification boundaries

Do not publish the private sidecar, complete catalogue, witness records, or
compact subset. Their digest-form literals and source fingerprints may be
dictionary reversible. An approved public fast-start snapshot may include
only the reviewed text-free aggregate and source-only code/attribution, not
private catalogue companions or graph registry unless explicitly reviewed.
In the absence of the private sidecar, the source must be unavailable;
it must not silently fall back to a compact-only or unregistered fixture.

The source-only unit tests use invented typed trees and controls for false
closure, missing children, wrong endpoint shape, conflicting spans, misbound
slot lemma, duplicate source bodies, inadequate distinct-doc/slot support,
scope fabrication and unpinned source attestation. Actual exact application
registration/cold replay and parser/checker tests are separate runtime gates;
these source tests alone are not verified human syntax or meaning.
