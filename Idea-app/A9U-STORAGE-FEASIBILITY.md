# A9u storage/byte-verification feasibility, no semantic claim

A9t strict-current service verifies the full dependency closure twice per
admitted request, uses immutable typed memory, and refuses after dependency
mutation. Its latency gate failed despite correct integrity behavior. This
follow-up isolates safe system-level alternatives on **invented disposable
bytes only**, without privileges, private graph mutation or new corpora.

## Observed storage support

Two tests used a fresh 8,192-byte invented file on the same cloud workspace
ext4 filesystem, ordinary process privileges and Linux UAPI
`FS_IOC_ENABLE_VERITY` / `FS_IOC_MEASURE_VERITY`. Both measurement before enable
and attempted SHA-256 verity enable returned **errno 95, EOPNOTSUPP**.
Therefore this workspace cannot presently offer the proposed authenticated
immutable storage mode. Do not retry with elevated privileges, alter the
filesystem, or interpret file mode/descriptor identity as data immutability.
This observation is specific to the tested workspace configuration, not
a claim that Linux or ext4 in general cannot support fs-verity.

A separate invented Linux memfd test succeeded in adding all four seals
(`F_SEAL_WRITE | F_SEAL_GROW | F_SEAL_SHRINK | F_SEAL_SEAL`, mask 15). Same
descriptor `pwrite`, shrinking/growing `ftruncate`, writable shared mapping
all returned **EPERM**, and the sealed bytes read back exactly. A same-size
write to the corresponding **mutable disk path still succeeded**; the old
sealed byte and current disk byte then differed. This demonstrates why
memory sealing is not evidence that the disk's current bytes agree with
the loaded snapshot.

For a future, explicitly historical loaded-snapshot diagnostic, kernel
seals can defend copied descriptor bytes from modification by ordinary
unprivileged writers. At creation, verify the ordinary exact SHA-256,
known registry/source identity, byte count and canonical typed integrity
from the actual sealed bytes; do not make a protection claim for the Rust
process's heap or against process/kernel compromise. A sealed memfd would
need a separate evidence schema and a strict prohibition on current-source
syntax admission or semantic/world promotion. The mutable original source
could change immediately after creation. Existing strict A9t evidence may
not be relabeled as protected immutable storage. There is no protected disk
mode implemented or admitted in this test.

If an authorized future host already supports fs-verity or equivalent
authenticated immutable files, explicitly test it first on invented files
at that location and pin a verified digest/measurement for the **same
bytes** as the registered ordinary SHA, including every dependency. File
verity does not pin pathname identity or prevent replacement by another
file; descriptor/path identity, mode, exact directory inventory and
registered graph/source generation still require checks. A filesystem or
kernel configuration/copy that lacks protection must refuse rather than
falling back silently. No current-source claim follows from a merely
loaded immutable memory snapshot.

### Reproduce the invented filesystem probe

```sh
cc -std=c17 -O2 -Wall -Wextra -Werror \
  Idea-app/a9u-storage-feasibility-probe/immutable_probe.c \
  -o /tmp/idea-immutable-probe
p=$(mktemp -d ./idea-invented-probe-XXXXXX)
/tmp/idea-immutable-probe "$p"
```

The program requires a new disposable directory; it creates an exclusive
invented file and never accepts an existing file as its target. Do not
substitute private graph paths. It is an engineering diagnostic, not a
runtime implementation of a C backend.

## Exact hash throughput: optimize only the pinned SHA-2 package

The previous development profile optimized the top-level IDEA crate but
compiled every dependency at opt-level 0. This can severely inflate the
cost of reading and hashing all exact source/index bytes twice per request.
The local CPU advertised SHA-NI. The following comparison keeps the exact
same pinned `sha2 = 0.10.9`, transitive dependency versions/registry
checksums from IDEA's Cargo.lock, same Rust 1.101.0 compiler, application
opt-level 2, same 1 MiB read chunks, same full SHA256 algorithm and same
data. The isolated crate's lock is the ten-entry dependency closure of
SHA-2 in the IDEA lock plus the separately authored probe package.
All builds succeeded with `--locked --offline`:

- `dev`: existing IDEA package wildcard opt-level 0, application 2;
- `sha-only`: same, overriding only the SHA-2 package to opt-level 3;
- `sha-opt`: additionally optimizing its digest/buffer/crypto support
  packages to level 3.

The input is a deterministic 128 MiB (134,217,728 bytes) invented file.
An independent system `sha256sum` verified its exact byte digest before
runs and warmed the filesystem cache. All 18 serial Rust runs (six per
profile, all six possible order permutations) produced the identical SHA
`f5049504b921cb954af301274fb8bc099ab1cf5f98a78e40d587577d62dc56d4`
and exact byte denominator. Timing includes opening the file, reading each
chunk, updating/finalizing the SHA and formatting the digest. External
process wall time was recorded separately. Root compilation was happening
concurrently on the host; alternating order helps but does not remove
resource-contention noise. This is not a cold-storage or whole-app latency
measurement.

| Profile | n | Median stream digest (s) | Min (s) | Max (s) | Median relative to dev |
|---|---:|---:|---:|---:|---:|
| dev | 6 | 2.658166 | 2.590684 | 2.838482 | 1.000x |
| SHA-2 only opt3 | 6 | 0.125314 | 0.113718 | 0.243812 | 21.212x faster |
| SHA-2 + support deps opt3 | 6 | 0.135337 | 0.120310 | 0.149098 | 19.641x faster |

Recommend the **smallest exact optimization**:

```toml
[profile.dev.package.sha2]
opt-level = 3
```

This changes compilation optimization of the same pinned dependency, not
source/algorithm/dependency versions, scope, bytes, identity checks,
mandatory double hash or proof semantics. Keep the Cargo.lock exact and
re-run all native verification/tamper/actual application tests with the
new executable and record binary identity. The SHA-only median is
21.21x faster in this constrained invented-byte experiment, **not** an
application speed claim or evidence that other proof costs are negligible.
Bookkeeping, full typed replay, composer, independent checker, lexical
reader and actual request startup still have separate costs. Measure
strict warm and cold app status/proposal/replay with the identical
source/index/graph and same current double-hash checks. Document failed
or interrupted runs rather than comparing old debug results across
unmatched hosts as if controlled.

### Reproduce the isolated benchmark

Use the repository's pinned Rust version and already available locked
dependencies; never fetch other versions for this comparison.

```sh
p=Idea-app/a9u-storage-feasibility-probe
export CARGO_TARGET_DIR="$PWD/target/a9u-invented-sha-probe"
cargo build --manifest-path "$p/sha-only/Cargo.toml" --locked --offline
cargo build --manifest-path "$p/sha-only/Cargo.toml" --locked --offline --profile sha-only
cargo build --manifest-path "$p/sha-only/Cargo.toml" --locked --offline --profile sha-opt
python3 "$p/bench_sha.py" \
  "$CARGO_TARGET_DIR/debug/idea-invented-sha-probe" \
  "$CARGO_TARGET_DIR/sha-only/idea-invented-sha-probe" \
  "$CARGO_TARGET_DIR/sha-opt/idea-invented-sha-probe" \
  ./new-invented-sha-bench
```

The benchmark itself generates all synthetic bytes in a fresh output
directory. Do not pass an actual IDEA graph or existing data as input.
Neither filesystem probe nor hash benchmark was run on private artifacts;
only source and aggregate results belong in the repository.
