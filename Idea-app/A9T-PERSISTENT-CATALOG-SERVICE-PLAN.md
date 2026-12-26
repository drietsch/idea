# A9t — persistent, proof-bound private catalogue service

**Prospective design; no implementation, benchmark or new source access.**
A9s already binds a private complete typed index to the exact full A9r
source-witness replay, immutable Grafeo source/index records, graph identity,
validator, six source file hashes and exact index bytes. Its cold path still
hashes all files, decodes the JSON index, verifies all body/support/witness
IDs, and opens and revalidates the Store for each request. Preserve A9s as
the strict current-source comparator and A9r as independent full-witness
audit. Do not remove any of the 43,119 nonadmitting bodies, source witnesses,
or alternative syntax analyses to obtain latency.

## 1. Fundamental trust distinction

A file hash proves the bytes actually read, at that check. A long-lived
Rust process can safely reuse its already verified immutable typed snapshot,
but mode0600, an open read-only descriptor, inode/length/mtime/ctime, a
filesystem watcher or an exclusive cooperative lock alone **cannot prove
that the file's current bytes still equal the previous SHA**. Same-size
mutation, in-place writes, replacement, lost events and privileged writers
must be considered. Do not label a warm memory hit a fresh source hash or
full source-witness reaggregation.

Provide three explicitly different operating modes; never silently downgrade:

| Mode | Evidence on a request | Admission policy |
|---|---|---|
| Strict-current (initial default) | Current exact source/index/dependency byte hashes; verified immutable in-memory typed catalogue from the same immutable registry, full typed verification performed at generation creation; current graph-generation check | Same proof/qualification as A9s regarding current source bytes. No fresh full-witness reaggregation claim. |
| Protected immutable generation (optional future) | Previously exact byte-hashed and typed-verified generation; independently verified kernel/storage immutability and authenticated reads, pinned identity and protection proof checked at request boundary | Can claim use of exact verified *protected* bytes within the specified protection threat model, not a fresh SHA stream. Refuse on unavailable/inconsistent protection. |
| Loaded-snapshot demonstration (optional developer diagnostics only) | Immutable loaded memory, prior exact generation verification, metadata/watch invalidation guards; no current disk-byte guarantee | Conditional diagnostics tied to the historical loaded snapshot only. Never claim current-source admission; no production answer/semantic promotion. |

First implement strict-current with a persistent read-only Store and typed
memory. It should eliminate repeated graph open and JSON parsing/full typed
index reaggregation while retaining exact per-request byte checks. Measure
that independently. A protected mode is a separate capability gate, not a
performance setting that skips a required proof.

## 2. Persistent local service and single-writer boundary

Current JSON-line serve and HTTP handlers each open/dispatch/close a Store
per request. A9t introduces a **separate local, read-only** operation with
one Store opened and verified at service start, holding its existing
cooperative .idea.lock for the lifetime of the generation. Initially use
one owner-only process and serial request loop. Do not assume Store or its
OnceCell caches are Send/Sync, or share a mutable Grafeo handle across
threads. Exclude all generic mutators/registration/import/learning writes
from this read-only service allowlist, including arbitrary local file paths.
The normal CLI and existing A9r/A9s browser paths are unchanged and refuse
busy while the exclusive service lock is held. Mutations require service
quiesce/close, ordinary authenticated operator action, then a fresh
validated generation. No hidden background source retrieval, external
listener or corpus acquisition.

Suggested local API (names provisional, separate from existing routes):

- Store::a9t_open_generation() -> Res<ValidatedGeneration>:
  verify committed graph/source/index registry, exact A9s current-byte/
  typed index and exact lexical dependency pins at startup. Acquire lock,
  construct private immutable Arc/Rc typed state (no mutable catalogue
  access). Operator chooses explicit strict mode at service startup;
  no caller trust flag or arbitrary generation pin.
- idea DB a9t-serve [strict-current]: existing bounded JSON-line style,
  or private Unix-domain socket with owner-only directory and socket;
  optional existing loopback authenticated token, Host/Origin checks and
  request caps retained. No browser access to mutation or arbitrary files.
- a9t-catalog-status: readiness/integrity mode, generation identity,
  exact source/index/validator/registry digests, counts, historical full
  audit receipt, current validation evidence and resource status. Never
  return private source witness payload, graph identity secret, paths,
  or full catalogue.
- a9t-compose-propose TEXT; a9t-compose-replay TEXT RECEIPT:
  obtain a request-specific validated generation guard, use A9s exact
  class lattice and the same composer+independent checker with all
  admitting/nonadmitting bodies. Receipt carries core proof and distinct
  serving envelope.
- a9t-revalidate / a9t-full-audit / a9t-close: authorized local operator
  controls; not exposed via generic web request. Revalidate exact current
  bytes and create a fresh generation; full audit independently invokes
  actual A9r full source-witness replay and compares all typed records
  against current index/loaded generation. Close releases lock and memory.

Status machine: unloaded -> verifying -> ready(mode) -> invalidated or
resource_refused -> closed/revalidate. While verifying or invalidated,
all proposals/replays refuse, no stale result fallback, partial generated
index or old in-flight proof admission. Queue and request bounds explicit:
one live request/Store mutation lane, bounded input/receipt, bounded cache
memory and request timeout. Use immutable generation IDs (domain-separated
digest of graph/source/index/validator/typed-set pins and service epoch).
The epoch is locally minted, not supplied by caller; no secrets or raw
graph-instance entropy in responses. A deliberate exact private clone
retains source/index lineage only if it preserves matching committed records
and private companions; another graph or validator is refused.

## 3. What must be bound, not only the fragment file

A validated generation contains:

1. Exact committed A9s graph identity, source/index registry links and
   record digests; source/index schema/validator digest, full replay
   receipt, complete typed entry digest and all exact body/support/witness
   records. Source six artifacts and current index all exactly byte-hashed.
2. Actual graph logical generation and read-only physical invariants.
   At Store open verify its committed records and physical links (existing
   Store open behavior), hold its cooperative lock and capture exact
   graph/commit identity. For strict service, pin the graph storage file
   identity/bytes after successful open, and check current read-only graph
   bytes as well as companion source files at each request. Determine
   whether read-only Grafeo operations produce journal/housekeeping writes
   in authored feasibility preflight; if so, use a verified read-only
   snapshot/reader or explicitly stop rather than falsely reporting byte
   identity. Capture lock inode identity and reject unexpected graph,
   registry, directory or lock replacement. Unrelated later writes happen
   only after service closure/revalidation. An open cooperative lock is
   not proof against an uncooperative disk writer.
3. The actual lexical evidence dependency closure, not just catalogue.
   A9r/A9s lattice reads the registered EWT lexical companion and the A9q
   morphology learner can consult registered WordNet noun evidence and
   exact source records. Include exact registered lexical artifact/source
   metadata, physical lexical companion and license hashes, WordNet
   companion/source/rights pins and all other artifacts used by the
   actual path in a closed manifest derived from trusted Store registry
   (no caller paths). Audit the exact source access closure in implementation.
   The existing Store's short-lived lexical caches sometimes use file
   signature checks; a long-lived service may not stretch a metadata-only
   check into proof of current source bytes. Strict mode byte-checks all
   those dependencies and uses unchanged, validated cached in-memory
   typed source where applicable. Otherwise call the existing strict
   reader, or refuse a mode that cannot provide the evidence.
4. Exact raw UTF-8 input, lexical-lattice receipt/class partition, fixed
   composer/checker bounds, algorithm/version and independent proof
   result. Do not substitute cached linguistic output solely by normalized
   wording or a confidence score.

Strict-current request guard: rehash all pinned current files (including
complete private derived source bytes, index and lexical dependency
closure) from exact regular owner-private descriptors; check current
immutable registry/graph generation and exact file set, pin metadata and
descriptor/path identity; compare to the validated loaded state. Hashing
does not require JSON decode or full witness support replay. Check
identity/permissions/membership again before emitting response. Explicit
verification interval: if the claim is that current persisted bytes were
checked both before and after the request, actually perform the second
hash; otherwise state exact hash at request admission plus post-identity
check, not continuous disk authentication. Under an uncooperative writer
model, require a protected immutable snapshot or a second exact hash
before receipt admission; no mtime-only shortcut. Any mismatch/refusal
invalidates generation; do not silently reopen under new pins. Subsequent
full revalidation requires an operator action and exact registered current
artifacts.

## 4. Optional genuinely immutable protected mode

Investigate platform-supported authenticated immutable file storage (for
example a Linux fs-verity-style immutable authenticated file capability),
or an independently trusted read-only verified volume/snapshot. These are
candidates, not assumed available in cloud, macOS or all filesystems.
Feature-test exact host, storage, permissions, protection semantics and
threat model using synthetic files first. A kernel-authenticated digest is
not necessarily the same value as our ordinary SHA256 of full file bytes.
At initial authorized sealing, stream the exact ordinary byte hash, typed
verification and independently measure protection root/algorithm of the
**same file**; bind both to an immutable registry with graph/source/validator
identity and exact byte length. Verify immutable property remains active,
authenticated root and original exact descriptor/path identity, owner
permissions and directory membership before/after each request. Read
failure/integrity event or changed root/descriptor/path refuses generation.
Require all source/lexicon dependencies and graph snapshot to satisfy the
same protected contract, not index alone. Do not silently downgrade if the
filesystem lacks the feature, proof read is unavailable or protection only
covers some bytes. Privileged kernel/process compromise is outside this
specified threat model; owner-writable mutable files are not immutable.

Do not misuse read-only open flags, chmod alone, mtime, lock, watcher or
ordinary mmap as proof of verity. A sealed-memory file/immutable Rust Arc
may protect the **loaded snapshot** against application mutation and provide
a fast exact loaded-generation proof, but cannot alone guarantee the original
source paths still contain those bytes. Such a capability is suitable for the
explicit loaded-snapshot diagnostic or as backing for a separately proven
protected source generation. Real portable support must be measured and
documented; absent that, strict per-request current hash remains default.

## 5. Stable validated binary index (separate source format milestone)

Even strict current-byte mode need not parse hundreds of MB of JSON per
new process once a separately checked binary representation is available.
Retain existing A9s JSON index and original six companions as authoritative
prior and audit comparator. Introduce A9t binary format v1 only after current
exact A9s index verification and independent full A9r typed-record equality
on the same source. No generic caller-supplied binary index or trusted
opaque blob accepted. Create private owner-only sibling with its own
immutable linked graph record, source/index/digest/validator/build and
format/schema pins, exact binary SHA+length and complete typed-set SHA.
Original A9s sidecar file-set unchanged; no public export/index/raw witness.
Atomic write+sync+verify+rename then commit; orphan or migration requires
actual full-source audited rebuild, not trust of existing bytes.

Use explicitly documented versioned deterministic binary serialization
rather than dumping Rust object memory or trusting platform layout. Header:
magic, fixed endian/width, version, byte length, graph/source/index/validator/
full-audit/typed-set digests, all counts, section offsets/lengths and digests.
Each canonical body ID and witness digest encoded exactly as 32 bytes
with lossless lowercase-hex conversion; sorted typed entry table and
checked offset/length. Shape features and relation strings may be interned
via sorted unique UTF-8 tables, preserving exact values; typed slot/index
integers with declared widths. Bounded enum variants for open/consumed/root
ports, exact multiset order, slot and support fields. Every section bound
and nonoverlap verified by checked arithmetic; all records account for file
bytes exactly; reject unknown versions/fields, integer overflow, invalid
UTF-8, dangling offset/reference, duplicate IDs, trailing bytes, malformed
ports, missing witness, changed support or incomplete nonadmitting set.
No unsafe transmuting Rust struct layouts or treating an mmap of a mutable
file as a validated Rust object; read/hash and parse the actual same
descriptor or protected immutable verified snapshot. At load reconstruct
the same A9s FragmentCatalog typed values, recompute existing canonical
body SHA and complete entry-set/support/interface counts; exact equality
with full replay required. Binary index keeps ALL entries, not just reusable
ones. Any serialization/validator/dependency version change creates a
new audited index record, never a permissive old-format fallback.

An additional deterministic placement lookup index may group exact shape,
literal lemma digest, relation/port and slots to avoid scanning all bodies
per lexical path. This is a finite database lookup, not a weight or score.
Build/verify index exhaustiveness against all 43,352 typed bodies, including
nonadmitting competitors; enumerate and preserve all matching placements.
Independent verifier must reconstruct candidates separately, or verify a
complete exact lookup coverage certificate. Existing caps remain; an
incomplete search cannot masquerade as unique. Treat this as a separate
optimization with the same candidate-set comparison gate.

## 6. Proof and replay receipts

Separate deterministic proof core from serving evidence. Core includes the
exact raw input SHA and bytes/spans where permitted, lexical source/classes/
admitted-member IDs, graph/source/index/typed-set digests, exact bounds,
complete candidate set and independent proof-check status. Same immutable
source and input must reproduce the A9s core exactly (or explicitly version
the new envelope fields); serving mode, PID, wall time or random cache
epoch cannot alter the syntax conclusion. All human parse/semantics/
scope/world/measurement assertions remain false unless the separate existing
grounding gate establishes them.

Serving envelope schema idea-a9t-validated-generation-receipt-v1:
generation ID and current immutable graph/source/index/validator pins,
proof-core SHA, mode, exact current request source-byte hash flag and
validation interval, protected immutability proof flag/type if applicable,
typed-index integrity replay at generation creation,
historical_full_source_reaggregation_receipt_bound,
full_source_witness_reaggregation_performed_this_load:false (unless actual
full audit ran), cache/snapshot provenance, invalidation state and
independent candidate verification status. Avoid volatile wall-clock
numbers in canonical semantic receipt; transport latency and administrative
timestamps separate. A receipt must say whether its checker actually
ran this request; never relabel a historical cached proof as fresh
independent execution. Warm snapshot diagnostics explicitly say
current_source_byte_hashes_verified_this_request:false and no current-source
admission. Protected mode state its specific verified protection contract,
not falsely claim a fresh whole-file hash.

Exact replay of a serving receipt is only within its still-valid generation
and evidence mode. On generation change/restart, reject stale outer receipt;
a separate revalidate-core operation can independently check the old core
against current exact pins and issue a new serving envelope. User-provided
old receipt, cache key or epoch cannot authorize service access or mutate
state. Optional exact repeat-request memoization separate later milestone:
key exact input byte hash + generation + caps + code/source digests; never
normalize or infer equivalence. Cache sealed previously checked result,
distinguish historical proof reuse vs fresh checking; initially rerun
composer and independent checker every request. Bounded eviction is a
resource policy, not semantic ranking.

## 7. Prospective experiments and acceptance gates

Freeze source, service/format version, mode, exact dependency manifest,
test protocol and scorer before evaluation. No new corpus or independent
question inputs. Use only separately authorized authored fixtures and
private exact A9s catalogue on a disposable clone; original user graph
unchanged. Stage mechanics first:

- Source-only synthetic: current file byte/mode checks, same-length
  mutation with restored mtime, symlink/broken link, rename replacement,
  missing/extraneous file, wrong graph/registry/validator/source/typed set,
  old receipt and attempted trust-flag injection. Test during-load and
  in-flight mutation, generation invalidation, read-only operation and
  writer lock contention, service restart/revalidation, unexpected
  lexical dependency change, corrupted binary offsets/lengths/UTF-8/
  endian/schema, changed support/witness and removed nonadmitting body.
  Protection feature-test includes unsupported filesystem, changed root,
  replaced path, unavailable protection and read integrity failure.
  Watcher overflow/missed event simulation never counts as current-byte
  proof. Every tampered/stale/incomplete control refuses safely.
- Actual authored private clone: perform full A9r audit, exact A9s cold
  verification, A9t generation open, independent full typed equality
  (43,352 bodies, 46,558 witnesses, 233 reusable, 673 reusable witnesses,
  43,119 nonadmitting). Compare identical frozen authored queries and exact
  A9s candidate/core set with strict service, binary load and any protected
  path; complete independent checker results and explicit resource
  refusals preserved. No semantic accuracy claim, no new independent
  population, no cherry-picking. Confirm private files/modes and graph
  bytes/logical records unchanged by read-only queries and replay.
- Performance: same host, same source bytes and exact current candidate
  code, one active process/request, fixed order and denominators, separate
  cold process/Disk OS-cache-warm state vs persistent generation. Record
  start/open, source/graph byte hash duration/bytes, JSON/binary decode,
  typed validation, lexical/morphology replay, class partition, composer,
  independent checker, response serialization, peak RSS, CPU, throughput,
  every refusal/time-out and full request latency. Report medians and p95
  over at least 20 read-only status and 20 proposal/replay requests per
  mode, plus exact setup/build/full-audit costs separately. No partial
  score; report any failed or interrupted repetition. Compare strict
  warm with A9s cold current-hash mode separately from any protected
  mode; composition latency is not solely catalogue cost.
- Set numeric speed, RSS and queue targets after source-only authored
  feasibility preflight, before exact private comparative benchmark.
  Prospective engineering objective: eliminate repeated 347 MB witness
  JSON or typed-index parse in a ready generation, materially reduce
  median and p95 without memory blow-up, and make protected immutable
  generation status subsecond if supported. Do not promise interactive
  end-to-end response until lexical/morphology and proof search are
  separately timed. Mandatory correctness: exact same supported core
  candidate sets/abstentions, complete nonadmitting coverage, 100% current
  integrity/protection flags accurately describe actual operations,
  100% refusal controls, 100% exact replay within valid generation,
  no unsafe fallback or source mutation. If protected storage cannot
  satisfy trust contract or strict hash remains dominant, keep A9s/current
  strict path and report bottleneck. Performance changes never loosen
  semantics, support threshold or independent completeness gate.
