# IDEA public fast-start graph — v7g-public

A reviewable public seed reconstructed **only** from the published, verified v7f-public graph (`graph-v7f-public`, commit `e83ee807d331da40b22d0ea61a28a4160a65ed45`) plus newly executed, authored controlled learning examples. No private v7g database files were copied or edited. All licensed source companion bytes from v7f remain identical. This is native Grafeo memory for fast startup, not the complete research/evaluation archive.

## Exact source and restore

The compatible application source is pinned to commit **`2be20193208b1086de65453f4ec3bdf6f365dd6a`**. The build was made from an isolated GitHub checkout of that exact commit with the corresponding lockfile, not the newer live application tree. Do not pair this seed with a silently different development branch. The intended graph release tag is `graph-v7g-public`; the source commit is independently pinned in the manifest.

After the release is published, restore the ZIP and manifest or checked repository parts using the existing unpacker. Example, from the repository root at the snapshot transport tag:

```sh
python3 Idea-app/snapshots/restore.py Idea-app/snapshots/v7g-public/manifest.json ./idea-data
# Exact source checkout; can be separate from snapshot transport.
git clone https://github.com/drietsch/idea.git idea-source-v7g
git -C idea-source-v7g checkout --detach 2be20193208b1086de65453f4ec3bdf6f365dd6a
rustup toolchain install 1.101.0 --profile minimal
rustup run 1.101.0 cargo build --locked --manifest-path idea-source-v7g/Rust-Research/Cargo.toml --bin idea
python3 Idea-app/snapshots/v7g-public/verify_public_v7g.py Idea-app/snapshots/v7g-public/manifest.json ./idea-data idea-source-v7g/Rust-Research/target/debug/idea --v7f-verifier Idea-app/snapshots/v7f-public/verify_public_v7f.py
idea-source-v7g/Rust-Research/target/debug/idea ./idea-data/idea.grafeo web 8765
```

Open `http://127.0.0.1:8765`. Restore checks the archive SHA, exact part hashes, inventory, every extracted file and safe relative paths. It refuses to overwrite a data directory. No source corpus, network access or retraining is required for restoration/runtime; Rust build may fetch crate dependencies if missing.

## What's new since v7f-public

- **A7h raw operational scope bindings:** fresh acquisition of Report and Plan families using four previously public authored scope sentences, actual A7e scope program predictions and independently evaluated complete toy operational logs. The caller-attested closed domain is explicit, and the result remains conditional rather than a raw-English world fact.
- **A7i local reference learning:** four explicit authored fictional attestations on the already-public v7f role-document (three synthetic sentences). Transitive equality and distinct-reference witnesses are verified against exact mention offsets. No spelling-based or global identity inference.
- **A8e measured context boundary:** two scoped reference procedures learned from controlled lift simulation; crossed feature worlds separate load from a correlated marker. Complete simulated applicability measurements license context use. Same-truth synthetic source corrections deliberately invalidate old receipts, and a new active version preserves the history. All new evidence packet IDs, finite trajectories and artifacts are generated inside this public-only exporter; none are prior private source readings or held-out observations.

All v7f public priors, attributions and exclusions remain. The only modified database file is the main graph; all source companions are byte-identical. No additional frame XML, corpus texts, benchmark rows, evaluation answers, private source/exposure ledgers or user documents are included. See `NOTICE.md` and the manifest; these are bounded conditional capabilities, not unrestricted English/world truth or new independent evaluation scores.

## Source-only rebuild (operator)

The exporter is allowlisted and only accepts the reviewed published v7f base. It uses actual application APIs and an isolated fresh database rather than copying or deleting from a private v7g graph.

1. Download the published v7f manifest and its archive/parts from `graph-v7f-public`; the expected archive SHA is `24ce11d6ee87cb200b7b246b9e245a45663e4b954b487fe65ff7d121254633f4`.
2. Build the exact pinned IDEA source with Cargo `--locked` using the previous section.
3. Run the exporter in a **fresh output directory**:

```sh
python3 Idea-app/snapshots/v7g-public/build_public_v7g.py \
  --source-checkout idea-source-v7g \
  --idea-bin idea-source-v7g/Rust-Research/target/debug/idea \
  --v7f-manifest ./v7f-download/manifest.json \
  --restore-script Idea-app/snapshots/restore.py \
  --destination ./fresh-v7g \
  --receipts ./private-export-receipts
```

The exporter verifies the v7f logical hash, derives only the named new programs/attestations through the actual API, compares new record kinds/counts against the baseline, and collects private aggregate review inputs. Receipts contain duplicate detailed evidence for audit; **do not publish** those private review inputs. Run `audit_public_inputs.py ./private-export-receipts/new-records-private-audit.json` for the conservative new-record review. It checks allowed authored text and namespaces, recomputes controlled simulation trajectories and reports counts without emitting source payloads.

4. Copy this reviewed `NOTICE.md` into the fresh seed and invoke `package_public_v7g.py` with the fresh seed, base manifest, private receipts, pinned source checkout, measured build duration and separate output directory. It enforces the exact 19-file inventory and unchanged base companion fingerprints, writes one deterministic-profile ZIP plus 8 MiB parts, and starts with `cold_verified=false`. Verify both single-archive and part-only restoration and the actual cold CLI checks before marking reviewed. Never set `cold_verified` from packaging alone.

The staged `verify-v7g-graph.yml` is a read-only CI gate template to install under `.github/workflows/` after review. It checks the source commit and whole source tree, runs Cargo `--locked` on the exact checkout, restores the versioned data using the existing verifier, and verifies actual cold application functionality including raw operational binding replay, local reference witnesses, typed/restricted English context queries and evidence revision. It deliberately does not publish or overwrite release assets.

## Measurement and fidelity notes

A fresh build of the exact source with Rust 1.101.0, Grafeo 0.6.4 and cached registry dependencies took **79.256 seconds**; this is separate from archive restoration and cold runtime checks. Build time is environment-dependent. The graph avoids the source-prior reconstruction and learning demonstration stages at restore. The exact current inventory, archive hashes and final cold verification timings are recorded in `manifest.json` and `VERIFICATION.json` after verification.

Verified seed: **2,272 main-graph records** (2,026 base + 246 new), 19 files, 139,077,239 restored bytes. Compressed ZIP **41,549,846 bytes**; five checked parts. Measured full ZIP restore **1.927 s**, split-only restore **1.527 s**; both independently recovered the logical graph SHA-256 `900fecc422743dc89234e9f4bf0519fcfb99589229beb921de8ef6388fad70c0`. The independent part-only restore then passed all **23 cold CLI/protocol checks** in **139.416 s**, separately timed from extraction and compilation. New controlled demonstrations are explicitly not new independent benchmark evaluations.
