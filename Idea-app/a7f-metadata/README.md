# A7f official PropBank roleset metadata

## Provenance and rights

This metadata-only lexical prior uses the official [PropBank frames v3.1 release](https://github.com/propbank/propbank-frames/releases/tag/v3.1), at the tag resolved by `git ls-remote` to `ccafedadc65bbb73e8b0dfff47ade8bf4ae7db3e`. The pinned [license](https://github.com/propbank/propbank-frames/blob/v3.1/LICENSE) is Creative Commons Attribution-ShareAlike 4.0 International. The importer validates the exact official archive and separately acquired license hashes before parsing, plus the license inside the archive; `SOURCE-MANIFEST.json` records those source identifiers and the generated canonical artifact's fingerprints.

This is the frames lexicon, **not** the PropBank annotation corpus release, not a train/dev/test dataset, and not a learned mapping from English syntax to roles. No separate corpus/task rows or held-out name-gate fixtures were opened. Every XML frame is read from the pinned archive in an in-memory parser with no external entity/network resolver. Example sentences and notes are ignored for metadata extraction; no example text is retained in the artifact or graph.

The official archive, extracted frame files, detailed derived metadata artifact, and detailed exposure delta reside under `private/` and are excluded by `.gitignore`. Keep any resulting Grafeo companion private until separately reviewed for attribution/share-alike and any underlying material rights. Do not copy raw example sentences into public artifacts. Public source code and this aggregate manifest do not redistribute the detailed metadata inventory. The release license is linked above; its verified bytes are stored with the companion at registration.

## Exact admitted metadata

The Rust importer preserves every roleset ID, predicate lemma, roleset description/name, alias text and source attributes, roleset-local argument number/function tag and role description, and every explicit source mapping. It records source XML path/SHA and source order ordinals. Numeric argument labels are rendered `ARG`+`n`; modifier records with source `n=m` or `M` are rendered `ARGM-`+uppercase function tag, preserving the original values and their ordinals. This avoids conflating the five rolesets that contain more than one `m` modifier record with different function tags.

The actual v3.1 XML contains **`vnrole`** links with `vncls` and `vntheta` attributes. This is the original official explicit linkage, not the later v3.4 XML `rolelink` schema. v3.1 does not specify a VerbNet version on these records, so the version is null. Alias-level `verbnet` and `framenet` attributes are retained exactly but do not create a thematic mapping. The importer preserves source spelling/case, duplicates and the single incomplete link with an empty class; mapping completeness and multiple-label diagnostics are explicit. It does not infer a role from a function tag, select a class/sense, label ARG0 as agent universally, or convert an incomplete link into a role fact.

| Inventory | Count |
|---|---:|
| Source frame documents | 7,311 |
| Unique rolesets | 10,687 |
| Roleset-local roles | 27,084 |
| Aliases | 15,575 |
| Explicit role-level VerbNet links | 13,554 |
| Roles with multiple distinct thematic-label candidates | 870 |
| Incomplete explicit links | 1 |
| Example sentences retained | 0 |
| Asserted world facts | 0 |

Every single-label diagnostic still means **source metadata**, not an assigned semantic role, and multiple source mappings are not eliminated. All returned frame candidates have unresolved predicate sense.

## Reproduction (Rust importer)

From the restored workspace root, with the current Rust toolchain:

```sh
export PATH="$PWD/graph-tools/cargo/bin:$PATH"
export CARGO_HOME="$PWD/graph-tools/cargo"
export RUSTUP_HOME="$PWD/graph-tools/rustup"
base=Idea-app/a7f-metadata
mkdir -p "$base/private"
git ls-remote https://github.com/propbank/propbank-frames.git refs/tags/v3.1
curl -fLsS https://raw.githubusercontent.com/propbank/propbank-frames/v3.1/LICENSE -o "$base/private/LICENSE.v3.1"
curl -fLsS https://codeload.github.com/propbank/propbank-frames/tar.gz/ccafedadc65bbb73e8b0dfff47ade8bf4ae7db3e -o "$base/private/propbank-v3.1.tar.gz"
sha256sum "$base/private/LICENSE.v3.1" "$base/private/propbank-v3.1.tar.gz"
cargo test --locked --offline --manifest-path "$base/importer/Cargo.toml"
cargo run --locked --offline --manifest-path "$base/importer/Cargo.toml" -- \
  "$base/private/propbank-v3.1.tar.gz" "$base/private/LICENSE.v3.1" "$base/private/metadata.json" \
  > "$base/private/IMPORT-SUMMARY.json"
sha256sum "$base/private/metadata.json"
```

The importer refuses to overwrite an existing artifact. Use new output filenames for a repeat. Initial dependency installation may require Cargo online; the committed lockfile pins dependency resolution. The expected canonical artifact SHA-256 is `bb541d530bf1caccc8f996ab21668b7232b9a85b74a8497bb08e560368aec2f7`. The metadata manifest SHA is `2118498606d9ab67b08766f2f079e7548fe3d912b02973dd6e2ad521c0ffe411`.

## Grafeo integration and verification

`Rust-Research/src/idea/roleset_metadata.rs` adds a separate immutable companion directory beside the IDEA graph: `.propbank-frames-v3.1/metadata.grafeo`. It creates source→document→roleset and frame→alias/role→mapping nodes/edges, not just a JSON blob. Each record has an immutable source ordinal, identity and stored metadata payload. Cold reconstruction verifies every child owner, index, physical link, total node count and the exact canonical artifact SHA. Root registration records the physical companion fingerprint, verified license SHA and logical metadata summary with `world_commitment=false`; a changed or unlinked node cannot silently change the lexical prior. Lookup caches only after cold verification and checks file signature while open.

Store methods:

- `roleset_metadata_register(artifact, license)` / `roleset_metadata_summary()`
- `roleset_metadata_lookup(lemma)` exact case-normalized predicate/alias candidates, no sense choice
- `roleset_metadata_by_id(roleset_id)` exact metadata frame, no role inference
- `roleset_metadata_records_for(ids)` batched internal decoder enrichment by exact role set

For independently learned raw role candidates, only use metadata attached by exact roleset ID and role label. Keep `ARGn` even if an explicit thematic mapping candidate is present; if absent/incomplete/ambiguous, report the description/raw links without choosing. No metadata lookup establishes a grounded event claim.

Run the opt-in actual graph test on a new disposable temp Store (the test creates its own path, registers, verifies and reopens cold):

```sh
base="$PWD/Idea-app/a7f-metadata/private"
cd Rust-Research
IDEA_A7F_METADATA_SMOKE_ARTIFACT="$base/metadata.json" \
IDEA_A7F_METADATA_SMOKE_LICENSE="$base/LICENSE.v3.1" \
  cargo test --locked --offline --lib idea::roleset_metadata::tests -- --nocapture
```

## Exposure screening

The metadata and source archive are development/lexical-prior exposure, never a held-out evaluation. To prevent accidental contamination, `exposure.py` hashes text and source IDs using IDEA's existing Python Unicode-casefold normalization. It includes all metadata text/attributes and, conservatively, ignored frame example/note strings and document text aggregates, with source-qualified paths/roleset/role/mapping/alias IDs. This script writes hashes only, never raw example content or labels. It does not train the importer or decoder. The source archive includes in-frame examples; they are screened from future evaluation even though the importer does not retain them. No separate benchmark data is accessed.

```sh
python3 Idea-app/a7f-metadata/exposure.py \
  Idea-app/a7f-metadata/private/propbank-v3.1.tar.gz \
  Idea-app/a7f-metadata/private/exposure-delta.json.gz
sha256sum Idea-app/a7f-metadata/private/exposure-delta.json.gz
```

The private delta contains 270,117 normalized text hashes, 149,659 IDs and 7,311 document-group hashes; it conservatively includes hashes from 22,637 ignored example elements. SHA-256 `110a3246ea8f1d9a150d22045ddeaf2b89bc2ac47d4943b9774d61a9c290dbaa`. Merge this delta before freezing future independent evaluation inputs.
