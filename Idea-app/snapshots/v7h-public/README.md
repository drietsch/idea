# IDEA public fast-start graph — v7h-public

A reviewed public native Grafeo seed for fast startup. This version was rebuilt **only** from the previously published, reviewed [v7g-public release](https://github.com/drietsch/idea/releases/tag/graph-v7g-public) plus newly executed authored operational quantifier acquisition. All 2,272 prior committed payloads and all existing provenance are preserved exactly. No private research database, conversation, benchmark dataset, external corpus, private source/exposure ledger or evaluation answer was copied.

## Exact source and fast restore

The compatible application source is pinned to commit **`c4356b0f944c73846f1f2ecc20f47b937a708fc2`** (83 Rust source files, exact tree SHA-256 `4878aff6cf66fc2548fcb7e0220cb2224e6997a82b738de82fdfc9ba67966a3c`). The graph transport/release tag is independently pinned as `graph-v7h-public`. Build the compatible app from that exact source commit, not a silently newer development branch.

After the release has been verified and published, download its [ZIP](https://github.com/drietsch/idea/releases/download/graph-v7h-public/idea-graph-v7h-public.zip) and [manifest](https://github.com/drietsch/idea/releases/download/graph-v7h-public/manifest.json) to the same directory, or use the checked ZIP parts in this repository. For example, from a checkout at the snapshot transport tag:

```sh
python3 Idea-app/snapshots/restore.py Idea-app/snapshots/v7h-public/manifest.json ./idea-data
git clone https://github.com/drietsch/idea.git idea-source-v7h
git -C idea-source-v7h checkout --detach c4356b0f944c73846f1f2ecc20f47b937a708fc2
rustup toolchain install 1.101.0 --profile minimal
rustup run 1.101.0 cargo build --locked --manifest-path idea-source-v7h/Rust-Research/Cargo.toml --bin idea
python3 Idea-app/snapshots/v7h-public/verify_public_v7h.py \
  Idea-app/snapshots/v7h-public/manifest.json ./idea-data \
  idea-source-v7h/Rust-Research/target/debug/idea \
  --v7g-verifier Idea-app/snapshots/v7g-public/verify_public_v7g.py \
  --v7f-verifier Idea-app/snapshots/v7f-public/verify_public_v7f.py
idea-source-v7h/Rust-Research/target/debug/idea ./idea-data/idea.grafeo web 8765
```

Open `http://127.0.0.1:8765`. The standard unpacker checks archive SHA-256, optional part size/hash, exact file inventory, every extracted file and safe relative paths. It refuses to overwrite an existing data directory. No source corpus, network access or retraining is required for restoration/runtime; the Rust build may fetch crates if missing.

## What's new since v7g-public

- **Four opaque operational quantifier procedures**, acquired through 13 actual controlled simulator measurements. The app chooses distinguishing or confirmation experiments over a finite domain of 84 complete set worlds and activates a unique supported hypothesis. The four inquiries, observations and policies make up exactly **21 new committed graph records**.
- **Independent read-only review** recovered every committed record and physical provenance edge from both the restored public v7g and derived graph; all 2,272 prior serialized payload bytes and typed values stayed exact. A separate Python oracle enumerated all 84 declared worlds, replayed each deterministic maximin/confirmation choice and independently checked all 13 controlled measurements and four unique activations. Newly persisted strings are exact reviewed authored runtime schema/IDs; no unreviewed risk match was admitted.
- **Long-document reading compatibility** (A9i): read-only cold smoke verifies two exact original UTF-8 evidence spans in separate windows of a >16 KiB authored document, withholding an oversized block and an unresolved name-dependent question. It does not claim complete answer or global cross-window identity and does not persist the document.
- All existing public WordNet/EWT/PropBank source priors, prior authored scope/reference/context evidence, and their licenses/attributions remain unchanged. The only modified database file is the main graph; all 17 other archive companion/attribution files apart from `NOTICE.md` retain the exact parent bytes.

The quantifier hypothesis family and finite-world primitives are supplied. These toy controller results do **not** establish acquired unrestricted human-language quantifier meaning or world truth. There is no conventional LLM/neural weight in the runtime and no raw English mapping claimed for these opaque operators. This is bounded operational acquisition, not a new independent language benchmark. See the included [NOTICE](NOTICE.md).

## Source-only rebuild (operator)

The fast path is restoring the versioned graph above. To recreate the reviewed public seed from its exact already-public parent (not an arbitrary local/private database):

1. Download `idea-graph-v7g-public.zip` and `manifest.json` from the exact published `graph-v7g-public` release into `./v7g-download/`. The exporter pins manifest SHA-256 `ab63297d47e82b0f090db95ff06ad210770e6d6d8a7cd49978d4f92c0d925230` and archive SHA-256 `69b0501da6501fa38bcd7d6fdf4b885fd55a19f4abad95a2f0c7b5f40d4bcd46`.
2. Build the exact pinned IDEA source with Cargo `--locked` as above. Independently compile the public-only audit helper **after** verifying/building the pinned source tree; use the existing crate's dependencies and a temporary example file, not a modification to the pinned application binary:

```sh
cp Idea-app/snapshots/v7h-public/public_snapshot_diff.rs \
   idea-source-v7h/Rust-Research/examples/public_snapshot_diff.rs
rustup run 1.101.0 cargo build --locked \
  --manifest-path idea-source-v7h/Rust-Research/Cargo.toml --example public_snapshot_diff
python3 Idea-app/snapshots/v7h-public/build_public_v7h.py \
  --source-checkout idea-source-v7h \
  --idea-bin idea-source-v7h/Rust-Research/target/debug/idea \
  --audit-bin idea-source-v7h/Rust-Research/target/debug/examples/public_snapshot_diff \
  --v7g-manifest ./v7g-download/manifest.json \
  --restore-script Idea-app/snapshots/restore.py \
  --destination ./fresh-v7h --receipts ./private-export-receipts
```

The exporter insists on the exact pinned 83-file source receipt, the v7g manifest/ZIP digests, and matching cold logical inventories. It invokes only the authored controlled program acquisition and verifies exact logical delta, full prior record equality, all physical record nodes committed, and provenance edges. The aggregate text/independent replay audit is public; duplicate detailed review inputs and exposure deltas are not distribution artifacts. The only new source assertions are simulated operational measurements.

3. `package_public_v7h.py` enforces the exact 19-file parent allowlist and unchanged companion bytes, using the fresh seed, base manifest, independent aggregate public audit, source tree receipt, fresh pinned locked-build receipt and generation receipt. Run `--help` for the explicit inputs. It produces a deterministic-profile archive and immutable 8 MiB parts with SHA-256 receipts and initially sets `cold_verified=false`. Independently restore both the ZIP and part-only transport and run the actual cold verifier before marking the manifest reviewed.

The separately staged CI workflow checks the exact pinned source and lockfile, independently restores the public parent and current part-only seed, replays the physical/typed delta audit and all cold API checks, verifies byte invariance after read-only operations, then assembles and publishes the immutable release only if every check succeeds. An existing tag/asset is never overwritten.

## Measurements and scope

The final exact archive, source and file hashes, restore times and cold compatibility checks appear in `manifest.json` and `VERIFICATION.json`. Build time is measured separately from file extraction and cold application checks. Runtime can use the native snapshot without rebuilding priors or retraining. A separate source-only re-generation independently reproduced the exact 2,293-record logical graph and authored audit; Grafeo physical allocation bytes may differ when recreating the database from scratch. Restoring this published ZIP/parts, by contrast, reconstructs the exact reviewed physical files identified in the manifest.

Verified seed: **2,293 main-graph records** (2,272 parent + 21 new), 19 files, 139,582,800 restored bytes. Compressed ZIP **41,618,610 bytes** (five checked parts), SHA-256 `cb0c988b71fa123edcd087fa60f9620e7e544df9e0df6fe11599964d5c5614d0`. The isolated exact pinned `Cargo --locked` build reproduced the previously verified binary byte-for-byte in 309.111 seconds (one low-priority job). Independent full-archive and final part-only restoration took **2.144 s** and **1.539 s** respectively. Both recovered the exact logical SHA-256 `1aefcc740211fd7489ae0f8279f6055a538ef0234465ef5efe91fcd9dbba8181`. All **41 cold application compatibility checks** passed in **209.643 s** separately, with every manifest-listed file byte-identical after read-only execution. These are authored/compatibility checks, not independent language-competence results.
