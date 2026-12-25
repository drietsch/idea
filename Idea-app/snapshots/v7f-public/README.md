# IDEA public fast-start graph — v7f-public

A reviewable public seed reconstructed from the **published, verified** v7d-public archive (`graph-v7d-public`, commit `fce1aa7211d3fe0b3d2504b7fe36a676fd404a4a`) plus the independently licensed, reviewed PropBank v3.1 frame metadata companion, a fresh controlled semantic-scope exercise, and already-public authored role-document examples. No private v7f main graph files were copied or edited. This is native Grafeo memory for fast startup, not the complete research/evaluation archive.

## Exact source and restore

The compatible application source is pinned to commit **`42ffa4caaf4cf3a09dbd725bee1b384386f770c7`**. The build checked all 73 tracked `Rust-Research` files and the lockfile against that exact checkout; logical source-tree SHA-256 `1040b946c680b059d3f502b7c7e66c3ffcea3ad769dc51a32df13a5d4330637d`. Do not pair this seed with a silently different development branch. The intended graph release tag is `graph-v7f-public`; the source commit is independently pinned in the manifest.

After the release is published, restore the ZIP and manifest or the five checked repository parts using the existing safe unpacker. Example, from the repository root at the snapshot transport tag:

```sh
python3 Idea-app/snapshots/restore.py Idea-app/snapshots/v7f-public/manifest.json ./idea-data
# Exact source checkout; can be a separate directory from snapshot transport.
git clone https://github.com/drietsch/idea.git idea-source-v7f
git -C idea-source-v7f checkout --detach 42ffa4caaf4cf3a09dbd725bee1b384386f770c7
rustup toolchain install 1.101.0 --profile minimal
rustup run 1.101.0 cargo build --locked --manifest-path idea-source-v7f/Rust-Research/Cargo.toml --bin idea
python3 Idea-app/snapshots/v7f-public/verify_public_v7f.py Idea-app/snapshots/v7f-public/manifest.json ./idea-data idea-source-v7f/Rust-Research/target/debug/idea
idea-source-v7f/Rust-Research/target/debug/idea ./idea-data/idea.grafeo web 8765
```

Open `http://127.0.0.1:8765`. Restore checks the versioned ZIP's SHA, part hashes, file inventory, every extracted file and safe relative paths. It refuses to overwrite a data directory. No source corpus, network access or retraining is required for restoration/runtime; building Rust may fetch crate dependencies if missing.

## Inventory

- 41,506,777 compressed bytes, 138,571,211 restored bytes, 19 exact files, five transport parts of at most 8 MiB each.
- 2,026 committed main-graph records; exact logical SHA-256 `216266383a30bba7c42cfc2bbb00305ae615d02546c6613b5167595781ed25c3`.
- All v7d-public compatible priors retained exactly: WordNet, historical acquired Phase33 chart, EWT syntax, filtered public EWT lexicon, PropBank EWT observed role prior, abstract programs/concepts/reading policies and reviewed synthetic examples.
- PropBank official v3.1 frame metadata: 7,311 source documents; 10,687 rolesets; 27,084 roles; 15,575 aliases; 13,554 explicit role links (870 roles have competing thematic labels, one link is incomplete). No examples or notes retained. See [NOTICE.md](NOTICE.md) for separate CC BY-SA 4.0 adaptation attribution.
- One controlled scope program with 14 freshly simulated observations, reproduced from supplied typed operator/boundary semantics, not raw-English scope knowledge.
- One already-public authored role document, containing three sentences, four candidate event nodes and five local mention nodes. Competing rolesets and unresolved identities remain explicit. No role metadata is treated as an asserted world fact.

The 30 newly committed records are exactly one metadata registration record, one controlled scope inquiry/14 observations/one policy, and one authored role-document/three sentences/four events/five mention candidates. Public v7d's exclusions remain: 504 risky lexical readings, 2,814 detailed raw GQA evidence records, private evaluation worlds, raw corpora and private exposure/evaluation/user ledgers are not included. No raw frame XML or source examples are included. See `public-audit.json` for the additional review and `manifest.json` for exact per-file checks. The review found no unreviewed contact-like risk matches in the admitted metadata or new records; this is conservative data minimization, not universal anonymization.

## Source-only rebuild (operator)

The binary snapshot was generated from a fresh verified restoration of the published v7d seed, not by deleting records from a private database. The source-only path below reproduces the admitted logical graph without requiring a private graph or corpus annotation files. Physical Grafeo bytes and timing may vary on a new build; release manifest hashes identify the reviewed published bytes, never a silently modified prior.

1. Restore/download the official verified v7d manifest and its five parts from `graph-v7d-public`; verify `manifest.archive.sha256` is `66911d6f0188f74c881dea936ef1a9d8ad5ada77a6c8072894db695c71f0c516`.
2. Use the reviewed Rust importer in `Idea-app/a7f-metadata/importer/` to generate the canonical metadata-only artifact from the official PropBank frames v3.1 archive. Its expected SHA is `bb541d530bf1caccc8f996ab21668b7232b9a85b74a8497bb08e560368aec2f7`. The pinned original license is required. Do not fetch any separate annotation corpus or evaluation split.
3. Build the exact pinned IDEA source with `cargo build --locked --bin idea` as above, and run the exporter in a **fresh output directory**:

```sh
python3 Idea-app/snapshots/v7f-public/build_public_v7f.py \
  --source-checkout idea-source-v7f \
  --idea-bin idea-source-v7f/Rust-Research/target/debug/idea \
  --v7d-manifest ./v7d-download/manifest.json \
  --restore-script Idea-app/snapshots/restore.py \
  --metadata-artifact ./generated-propbank/metadata.json \
  --metadata-license ./generated-propbank/LICENSE.v3.1 \
  --destination ./fresh-v7f \
  --receipts ./private-export-receipts
```

4. The exporter cold-verifies the base logical graph, registers metadata into a new companion, runs the known controlled simulator and authored role document, and audits exactly the newly appended record keys. Receipts contain duplicate detailed source payloads for review; do not publish those private audit inputs. Run `audit_public_inputs.py ./generated-propbank/metadata.json ./private-export-receipts/new-records-private-audit.json` to confirm only the reviewed metadata and authored/simulated records are admitted. It emits aggregate counts only.
5. Copy this reviewed `NOTICE.md` into the fresh seed and invoke `package_public_v7f.py` with the fresh seed, base manifest, private receipts, pinned source checkout, measured build duration and a separate output directory. It enforces the exact 19-file allowlist and unchanged base companion fingerprints, writes one deterministic-profile ZIP plus 8 MiB parts, and starts with `cold_verified=false`. Verify both the single archive and a part-only restoration, execute cold CLI checks and record the actual manifest digest before marking reviewed. Never set `cold_verified` from a packaging result alone.

The versioned `publish-v7f-graph.yml` workflow checks the pinned source commit and whole source tree, runs Cargo `--locked`, restores versioned data and verifies actual cold application functionality. It checks that the release target contains the same exact Rust source tree and publishes the versioned release only after verification. Existing release assets are never overwritten.

## Measurement and fidelity notes

A fresh build of the exact source with Rust 1.101.0, Grafeo 0.6.4 and cached registry dependencies took **82.533 seconds**; this is separate from archive restoration and cold runtime checks. Build time is environment-dependent. The graph avoids the source-prior reconstruction and retraining stages. This snapshot preserves bounded lexical, syntax, role and program capabilities, not proof of unrestricted English understanding, independently grounded world facts or a new held-out evaluation result.

Executed public artifact verification passed: **ZIP restore 1.542 s**, **part-only restore 1.690 s**, both recovered the same 2,026-record logical fingerprint. The 14 cold CLI checks on the independent part-only restore passed in 56.553 s (separate fresh processes; not the ordinary interactive startup time). See `VERIFICATION.json` and the manifest's `cold_verification` section. The 14 checks exercise actual WordNet, historical grammar, EWT lexical/syntax, PropBank observed roles and frame metadata, the authored role-document graph, typed scope application, and abstention on unknown scope. They are smoke and reconstruction checks, not a held-out language benchmark.
