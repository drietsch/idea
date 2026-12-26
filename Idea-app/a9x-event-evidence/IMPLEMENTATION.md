# A9x typed A8 temporal projection

This adapter uses the actual immutable A8 evidence ledger, not the utterance,
to determine the physical world and all class/site/time memberships. No
external sensor authenticity, ordinary language truth, or syntax authority is
claimed. The simulator/instrument supplies its own source attestation.

The CLI/service can ingest a manifest and independently attested observed cells
with the A8 source/observe operations. A bounded instrument batch (at most
128 requests) uses the same typed Ledger validators, artifact and record
construction, and one atomic append after validation; single-event A8
behavior is unchanged. The batch native control compares exactly equal
logical A8 views and assessments against individual operations, includes
atomic tamper refusal, and checks restart. A manifest has one to four unique
objects, one to eight distinct classes, exactly two different physical places,
exactly three unique ordered observation time IDs, and a bounded manifest of
class/place aliases. Aliases are independent of candidate predicates and are
retained even when their same text binds competing distinct identities. Each
alias witness digest binds the ledger revision, the actual active manifest
observation, alias index and exact raw alias. No alias supplies operator
meaning.

Expected event kinds are `a9x-manifest`, `a9x-class-member`, and
`a9x-occupancy`. Artifact schemas `a9x-scene-manifest-v1` and
`a9x-cell-v1` are independently checked against committed exact event,
truth, extent and artifact digest. A8 positive occurrence or full negative
coverage is required; absent cells do not become false. A manifest requires
exactly one active observed artifact. Every expected cell must be uniquely
observed, with no extra A9x cells, and physical occupancy of both distinct
places at the same tick is inconsistent. Ordinary A8 linked passage claims
and lexical records are never read as physical observations.

The adapter cold-replays the typed A8 book and verifies revision hash, active
record IDs, source IDs/records, artifact layouts, manifest identity and
all expected cells. The scene includes exact record/artifact witnesses and
revision digest, plus a hash of the scene itself. Correction supersedes the
old observation using explicit A8 same-source/event correction rules; new
revision/scene/alias witness hashes differ. A raw-language acquisition must
pin and recheck these hashes before using evidence. Partial observations
remain committed, but scene projection refuses until all cells are explicit,
valid and unique.

For each selected grounded class/place, the adapter derives the sorted object
signature independently from observed memberships: bit 8 restrictor, bits
1/2/4 presence at the three declared ticks. Empty restrictor is outside this
pilot's domain, so refuses. Sorting quotients only object order; raw class
and place IDs and their alias witnesses remain distinct in language bindings.

Authored native Store controls construct real Grafeo evidence, test exact cold
replay and explicit correction, missing and conflicting cells, a correctly
hash-bound A8 artifact with the wrong A9x payload schema, and invalid duplicate
time identity. No external corpus or human label is used.
