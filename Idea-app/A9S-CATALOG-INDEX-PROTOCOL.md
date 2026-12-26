# A9s — opt-in private complete fragment catalogue index

The A9r source catalogue and comparator are unchanged. This A9s Rust module
is an opt-in startup optimization, built from the full verified A9r source
catalogue and using the identical typed catalogue for composition. It does
not change syntax admission, source support, semantics, uncertainty, or
world claims. All 43,352 fragment bodies and 46,558 source witness SHA IDs
are retained, including 43,119 nonadmitting bodies; the 233-body/673-witness
compact subset alone never qualifies.

## Store operations

- Local-owner-only a9s-catalog-build: no request-supplied path, source
  data, checksum, graph ID, validator digest or trust flag. Requires
  existing exact A9r registry. Runs actual full private A9r witness/source/
  support replay via a non-deserializable capability minted only inside
  the A9r validator; neither A9r's cached typed list nor a caller-created
  FragmentCatalog can supply the capability. Derives the complete typed
  index, exact entry-set digest and audit receipt, compares the frozen
  aggregate/interface counts, and writes owner-private index bytes with
  exact byte/typed replay before immutable metadata commit. First creation
  inserts two linked graph records and returns full replay performed=true.
  Idempotent build rechecks the current indexed source, inserts zero, and
  does not claim another full witness replay. No new corpus access.
- a9s-catalog-status: read-only current index verification. With no
  registered index returns explicit unregistered status, or rejects an
  inconsistent partial registry. With registered index validates all six
  exact current private A9r source file byte hashes/modes, immutable
  graph/source registry and validator identity, exact current index
  byte hash, complete typed structure, body/support/witness digest
  identities and anonymous aggregate/interface counts. Does not parse
  full private source witness records. Reports historical full replay
  receipt bound, current source byte hashes checked, typed index integrity
  checked, full witness replay performed=false.
- a9s-catalog-full-audit: read-only actual full A9r witness replay even
  if no indexed source has been registered. If current index exists and
  qualifies, compares *all* verified typed records/support/witness IDs
  against full replay, not only the admitted records. If index current
  verification refuses, report full source audit success independently
  with index comparison refused; this does not authorize stale cache
  use. Explicit full source replay performed=true. No index repair/write.
- A9s application composition uses the same composer/checker plus the
  verified indexed complete typed catalogue and explicit loader evidence;
  root integration keeps the existing A9r full-source route separate.

Registry keys are a9s:private-fragment-index-graph-identity:v1 and
a9s:private-fragment-index:ewt-r2.18-train-v1. The graph identity is SHA
of fresh OS entropy from the existing Rust getrandom dependency; the
raw entropy is never persisted. The index record binds that exact
committed graph identity and canonical exact A9r source record digest,
with immutable graph links DERIVED_FROM and BOUND_TO_GRAPH_IDENTITY.
Its validator identity is a domain-separated digest of the compiled
A9s source, A9r validator source and Cargo.lock bytes. Changed code
requires a new audited index version; the current version fails closed
rather than adopting stale bytes. Exact source registry and all artifact
pins remain mandatory.

The private sibling directory .a9s-fragment-index-private contains one
PRIVATE-TYPED-INDEX.json file, created owner-only (directory 0700,
file 0600). Existing A9r six-member sidecar remains byte-identical.
The private index is staged, synced, exact byte/typed verified, atomically
renamed, then immutable metadata records append together. A failure
cleans only this invocation's new temporary sidecar; unregistered
destination sidecars are not silently adopted or removed. An intentional
exact private graph clone with matching immutable records and companions
retains its lineage and can restore. Copying an index alone to an unrelated
graph cannot create authority. No mutable whole-graph hash dependency:
unrelated legitimate observations do not make a fixed source index stale.

## Boundaries and verification

All six source file identities are streamed by SHA256 on current cold
index load; their full witness JSON is not decoded. Exact file length,
regular-file type, owner-only permissions, descriptor identity and
current path stamps are checked, and observed source/index changes during
load cause refusal. Stamps never substitute for exact byte hashing.
The index itself is prehashed, then independently hashed again over the
actual parsed/exhausted descriptor, and checked by canonical body and
entry-set digests, local structural integrity, exact counts, witness
identity uniqueness, support and aggregate/interface consistency.
This verifies cache integrity and binding to prior full source
verification, not original EWT authentication or fresh source-witness
recalculation. No raw original source corpus or text is accessed.

Source-only A9s preregistered protocol and authored native shim (4/4
synthetic tests) are in a9s-catalog-cache-staging. Actual application
integration tests add immutable registry links/build-identity control.
These native controls are not human-language validation. Actual source
cold-index/full-replay equality, tamper controls and same-host serial
performance qualification must be reported separately. The previously
observed A9r cold status 48.952 s and first composition 54.076 s motivated
this optimization but do not establish A9s speedup.

Private A9r source and A9s index are derived EWT annotation evidence,
not public snapshots. All bodies and witness digests may be linkable or
dictionary-reversible. No public raw/typed index, private source registry,
sidecar or graph-instance identity. Retain the exact source archive and
full replay receipt for independent future audit/rebuild. EWT r2.18
annotations CC BY-SA 4.0; original text has separate rights and remains
unaccessed by the runtime. Exact source metadata and license remain
bound to A9r source registration.
