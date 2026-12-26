# A9s — private checked catalogue index, prospective performance phase

**Staging only; not part of current IDEA application.** A9r R1 full runtime
catalogue registration validated 43,352 fragment bodies and 46,558 source
witnesses, 233 reusable bodies/673 reusable witnesses. Cold status took
48.952 s and the first authored composition 54.076 s on the reported host.
Most startup work repeatedly parses and reaggregates the 347,251,743-byte
private derived witness JSON. The new objective is reducing repeated
startup cost without changing what is admitted or the set of competitors.
No actual source or catalogue bytes were reopened to create this proposal;
no new corpus, independent inputs or candidate outputs were accessed. The
initial protocol preceded authored synthetic tests; see AUTHORED-RESULTS.md
for the separately approved standalone test result.

## A9s1 — index creation authority

Retain current A9r complete validation as baseline and mandatory offline
audit/rebuild primitive. Introduce a private FullReplayValidated capability
returned only by the actual successful A9r full source registration/replay
implementation, not by serde input, a caller trust flag, publicly
constructible FragmentCatalog, an asserted count, or the compact subset.
Integration must mint it within the trusted A9r validator after all current
checks: exact full artifact bytes and pinned custodian authorization;
43,352 canonical body IDs; 46,558 original witness digests; complete
basic-star/port and typed source receipt replay; two-document/slot diversity
calculation; exact anonymous aggregate/interface counts; exact compact
233-body/673-witness subset; all required licence and receipt pins. Original
TRAIN annotation text is not available or reopened in either path. Source
custodial attestation remains explicit.

At index creation, derive a compact **complete** typed index from the
verified full source replay: every body, support object and ordered exact
source witness SHA identifier list, including 43,119 nonadmitting bodies.
A reusable-only snapshot is never a substitute. Retain the immutable
exact full catalogue and source companions separately. The compact subset
remains only transport convenience. The index must not contain source text,
raw source/group/row IDs, complete source star payloads or raw source
witness structures. Nevertheless it is PRIVATE: literal hashes and source
witness digests are potentially reversible/linkable, and must not be put
in a public GraphDB snapshot or GitHub.

Record a versioned digest of the *entire* typed entry set. Order body IDs
lexicographically (canonical body SHA, lowercase 64 hex); for each entry
bind its ID, body SHA, exact support and ordered witness digests with
length-prefixed deterministic canonical serialization. Structural validation
recomputes each body SHA, checks vertex/edge/order/port shape invariants,
semantic/whole-world claims false, valid root/connected local projection,
literal/slot syntax, exact support inequalities, unique ordered witnesses,
cross-document slot-diversity conditions, reuse flags, full counts and
anonymized histogram. A full witness record is no longer present in the
index, so this is typed integrity and consistency, not another proof of
source witness or support authenticity. Those facts come from the trusted
immutable full-replay receipt that created this particular index.

## A9s2 — immutable private registry and atomic storage

Use separate opt-in Grafeo A9s index namespace; do not edit the existing
A9r source record or six-member .a9r-fragments-private source companion.
New owner-only sibling .a9s-fragment-index-private has **one** index file,
fixed name, mode 0600; directory mode0700. Refuse symlinks, extra members,
unexpected modes, missing files and changed bytes. Build into a fresh private
temporary directory, write and sync full index, hash exact bytes, independent
typed index verification, atomically rename/sync parent, then append one
immutable registry record committing exact index SHA + byte size + entry-set
digest and immutable provenance. No record can be visible until exact source,
index and full-replay receipt validated. A failed/interrupted build may leave
an uncommitted sidecar; never adopt it without the same full replay and
exact typed index comparison. No automatic writing from a read-only request.

Registry pin links to the exact committed A9r source record (canonical
payload SHA, graph key, record kind, immutable registry provenance).
A second immutable private **graph-instance identifier** is generated with
trusted OS entropy during index build inside the Store and persisted in a
graph record before/atomically with index record. It is not a request field,
path name, public graph hash, or caller-selected label. Both the index header
and committed index record bind its exact value. Merely copying an index to
another graph without its matching graph identity + committed source/index
registry cannot authorize use. An intentional byte-identical private clone
retains all immutable records and exact companions and can restore as that
verified lineage; an unrelated graph/source or missing registry refuses.
No dependency on mutable whole-graph logical digest: new unrelated
observations do not invalidate a source index. Replaced source registry/
validator version/graph lineage requires full rebuild, new immutable
index record, no stale activation. Store identifies the single current
index version explicitly; conflicting registry records fail closed.

Exact registry pin includes schema/serialization version, validator
algorithm/binary-or-source version digest (chosen at trusted build, never
supplied by a user), verified full-audit/typed-entry receipt digest, graph
identity, source-record digest, complete source catalog SHA+size, aggregate,
receipt, compact, compact-review and license SHA+size. Source values retain
current exact A9r pins, no alternate artifact accepted. Index raw-byte hash
binds exact encoded bytes, and source files retain exact A9r filenames.
Current A9r source is immutable; only explicitly registered full-replay
output may generate index. Version migration is a new audited immutable
record, not permissive acceptance of unknown formats.

## A9s3 — checked cold path and current-source safety

Cold load a trusted index pin from the committed graph; never accept pin,
graph ID, checksum, source status or index payload from a caller. Check
source-registry digest, graph identity, current validator/schema version,
source file names/modes/lengths and **all six exact source file bytes**:
stream SHA256 of full private derived catalogue (347 MB) and the aggregate,
custodian receipt, compact subset, compact-review and license. No JSON
witness decoding is needed on this path. Do not cache modification time
alone; source byte hash must match current immutable pin even after a
modified file is restored to same length/mtime. Ensure files used for hash
are exact regular owner-private files, no symlink. Exact hash on the same
descriptor whose bytes are validated; reject changed directory/file
identity during check as feasible. Rehash source and index for each cold
or current receipt use (or explicitly verified immutable descriptor
snapshot). Never rely on paths alone.

Then verify owner-only index directory/filename, exact index byte length and
file SHA against immutable registry. Prehash before parsing (avoid treating
unapproved input as trusted), and hash again on the same descriptor while
deserializing and exhausting input. Validate exact graph/source/validator/
audit metadata and full typed structural integrity, all 43,352 body digests,
46,558 witness IDs, 233 reusable bodies/673 reusable witness IDs, 43,119
nonadmitting bodies, exact summary/interface counters and complete entry
digest; compare to the validated source aggregate/receipt and immutable
registry. This path trusts the prior full verification of the **identical**
source+witness bytes that produced this index. It must not label itself
runtime_full_source_witness_reaggregation_verified_now; report
runtime_current_source_byte_hashes_verified,
runtime_typed_index_integrity_verified,
historical_full_source_reaggregation_receipt_bound,
and full_source_witness_reaggregation_performed_this_load:false.
Keep exact source custodian authentication boundary unchanged.

Return the same private FragmentCatalog type containing every reusable
and nonadmitting record; composition and independent proof checker consume
exactly the same candidates/support/witness IDs as A9r baseline.
No cache-only candidate inference, score, threshold change, or altered
uncertainty. A9r full reaggregation remains an explicit audit and repair
mode, serial and owner-authorized. Absent index/old graph remains the safe
full-A9r baseline; a stale/tampered indexed graph reports integrity failure
rather than silently trusting stale data or rewriting. Explicit full
verification may diagnose/rebuild under a new immutable record, without
changing previously committed evidence. A public/source-only checkout
cannot use private A9s index without separately authorized matching source/
graph artifacts. Do not publish private index, source catalogue, raw witness
payload or approval record.

## A9s4 — acceptance gates (prospective, not executed)

Authored synthetic-only fixtures: full typed body/support/witness-ID index
construction with mixed admission, exact entry digest and complete
nonadmitting retention; wrong graph/source/validator/audit pin, altered
index or source bytes/mode/size, duplicate witness or body, removed
nonadmitting body, stale registry, bad support/slot counts, malformed port,
wrong schema, tampered proof, incomplete writes/unregistered sidecar
refused. Synthetic full-replay capability is test-only; never import it as
a source or publish it as external source evidence. No corpus retrieval,
no evaluation during staging.

After source and implementation freeze, owner-authorized disposable private
source graph integration only. First full A9r validation + derived index
creation, independent full source audit, exact equality between full-replay
FragmentCatalog and cached cold load (all body/support/witness ID records),
reopen under fresh process. Preserve old source/full registry bytes, prove
append-only metadata changes and read-only physical bytes unchanged after
repeated loads/proposals. Tamper one copy at time and require explicit
refusal, then restore exact private source/index; no repair by weakening
pin. Verify compact-only index never initializes. Compare A9r and A9s on
identical frozen authored calls, exact same proposal/refusal/verification
candidate set and receipts modulo explicitly separate loader evidence;
no human-language accuracy claim. Existing A9r is unchanged until passed.

Performance preregister before implementation/actual measurements: serial
same-host tests, one live application child, fixed order, same graph/source
and exact candidate binary family, 10 cold status and 10 cold authored
composition calls per path (alternating order, cold process per call, warm OS
page cache noted separately; no forced machine cache flush without
authorization). Record complete timestamps, elapsed, bytes hashed, bytes
decoded, peak RSS, CPU, all receipts, full denominator incl failures,
no partial score. Target median cold index status >=3x speedup over full
source replay and p95 <= half baseline p95, no increased failure or memory
budget beyond 2 GiB peak for catalogue-only loads; index generation one
time bounded by full-source audit and same host budget. Actual feasible
thresholds can be frozen after source-only authored mechanics/resource
preflight and before actual private-source comparative runs. No performance
claim yet. If hashing itself dominates, investigate efficient IO/digest
without weakening exact bytes or requiring a neural model. Reject alternate
digest/mmap trust shortcuts without a prospective proof and explicit gate.

## Source-only prototype boundaries

The staged index.rs and authored_tests.rs reuse the actual A9r
FragmentCatalog/CatalogEntry/body-hash types so the index cannot substitute
another representation in later integration. They deliberately have no
Store route and no production capability-mint implementation. Future work
moves them into a private IDEA module, relocates the non-deserializable
FullReplayValidated capability to the verified A9r-validator boundary, and
mints TrustedRegistryPin only after the actual immutable Grafeo linked
record lookup. Synthetic fixture construction remains test-only, including
an explicit control that synthetic capability/source pins cannot build a
real index. The uncommitted writer accepts the opaque capability rather than
a caller-constructed typed Index. Current graph/source identity must be
derived by the Store and compiled validator identity, not user input.

Full source byte streaming and typed index hash reads are bounded to their
exact pinned byte counts plus one, and regular-file descriptor/path identity
and owner-only modes are checked. Descriptor/path stamps and source/index
membership are compared after checks to detect observed replacement during
replay; they never replace exact content hashing. A trusted local Store lock
serializes cooperating writes. This is not a defence against a privileged
outside process that can rewrite the application and its immutable registry
simultaneously. The original source scan/custodial proof and complete private
raw-witness catalogue remain the authority for audit/rebuild.

No performance test or integrated application test has been executed in
this phase. The four authored groups were run in an isolated native schema
shim after the initial protocol and exact prototype were frozen. Future
authorized build should repeat the authored tests and include
a controller-level integration test of the actual trusted capability
mint, immutable registry commitment and crash/orphan handling before
private-source performance evaluation.
