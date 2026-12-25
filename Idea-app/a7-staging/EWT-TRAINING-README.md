# A7 training vertical slice: human-annotated syntax

**Status:** trained and serialized, no semantic or held-out claim. Standalone Rust trainer only. Frozen A6 and Rust-Research source/graph were not edited. No new development or test data was accessed. The source annotation corpus is English Web Treebank r2.18, pinned at commit b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c. Only README, license and TRAIN were retrieved. The [official repository](https://github.com/UniversalDependencies/UD_English-EWT/tree/b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c) and [pinned license](https://github.com/UniversalDependencies/UD_English-EWT/blob/b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c/LICENSE.txt) identify the source. Annotation and database rights are CC BY-SA 4.0. Underlying text is separately copyrighted; do not redistribute the private source data or detailed derived annotated inventory. Attribution and permitted future distribution need license review. No corpus text appears in public source artifacts. 

## Training and evidence

- 12,544 training sentences, 540 source documents, 204,578 basic dependency tokens.
- 2,614 multiword wrappers and 37 enhanced empty nodes counted but not mistaken for basic nodes.
- 31,870 distinct typed patterns across 7 families; 7,065 patterns seen in at least two unique source documents (repeat independent-document support is an admission heuristic, **not correctness or statistical independence**).
- 1,837 negative-attachment candidate occurrences: morphology-tagged negative tokens with observable syntactic dependency attachment, not semantic scope truth.
- 12,547 complement/subordinate shape occurrences: observed `ccomp`, `xcomp`, `acl`, `advcl` families and local syntax, not belief/factivity/entailment.
- Every source occurrence contributes a count and sets of hashed document/sentence IDs. Source IDs align with the exposure delta's qualified hashes. No name spellings included in learned name shapes; only pronoun/negative morphological lexical candidates use surface/lemma. Detailed inventory remains private.

See `EWT-TRAINING-SUMMARY.json` for all counts, per-family reusable patterns and represented occurrences. A syntax subject is not automatically an agent; a direct object is not automatically a theme. The adapter does not generate any semantic role mapping, resolve antecedents, infer logical negation scopes, interpret intensional complements or assert any facts. The grammar chart still needs the A7 semantic acquisition plan and human verification.

## Reproduce from workspace root

Use the existing pinned project toolchain (Rust 1.101.0 at execution; stable Cargo lock). The dependency versions are fixed in `ewt-trainer/Cargo.toml` and `Cargo.lock`.

```bash
export PATH="$PWD/game-tools/cargo/bin:$PATH"
export CARGO_HOME="$PWD/game-tools/cargo"
export RUSTUP_HOME="$PWD/game-tools/rustup"
export CARGO_TARGET_DIR="$PWD/Idea-app/a7-staging/private/build"
cd Idea-app/a7-staging
mkdir -p private/ewt
git ls-remote https://github.com/UniversalDependencies/UD_English-EWT.git 'refs/tags/r2.18*'
base=https://raw.githubusercontent.com/UniversalDependencies/UD_English-EWT/b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c
curl -fLsS "$base/README.md" -o private/ewt/README.upstream.md
curl -fLsS "$base/LICENSE.txt" -o private/ewt/LICENSE.txt
cmp EWT-LICENSE.txt private/ewt/LICENSE.txt
# TRAIN split only; do not clone repository or fetch DEV/TEST.
curl -fLsS "$base/en_ewt-ud-train.conllu" -o private/ewt/en_ewt-ud-train.conllu
sha256sum EWT-LICENSE.txt private/ewt/README.upstream.md private/ewt/en_ewt-ud-train.conllu
cargo test --manifest-path ewt-trainer/Cargo.toml --offline --locked
cargo build --manifest-path ewt-trainer/Cargo.toml --release --offline --locked
bin=private/build/release/idea-a7-ewt-trainer
"$bin" train private/ewt/en_ewt-ud-train.conllu EWT-LICENSE.txt private/ewt/syntax-memory.json > private/ewt/summary.json
"$bin" inspect private/ewt/syntax-memory.json > private/ewt/cold-summary.json
"$bin" train private/ewt/en_ewt-ud-train.conllu EWT-LICENSE.txt private/ewt/rebuilt-memory.json > private/ewt/rebuilt-summary.json
cmp private/ewt/syntax-memory.json private/ewt/rebuilt-memory.json
cmp private/ewt/summary.json private/ewt/cold-summary.json
cmp private/ewt/summary.json private/ewt/rebuilt-summary.json
python3 ewt_exposure.py private/ewt/en_ewt-ud-train.conllu private/ewt/exposure-delta.json.gz
sha256sum private/ewt/syntax-memory.json private/ewt/exposure-delta.json.gz
```

All corpus-derived detailed files and build files are excluded by staging `.gitignore`. In an existing workspace, choose fresh artifact filenames, because both trainer and exposure utility refuse to overwrite existing files. Source bytes and license must equal the pinned SHA256 values in `EWT-SOURCE-MANIFEST.json`. Training and cold inspection reproduce digest 2065276ffed1710174a61fc002bd4b6039a353e00698a0509b8441715942acb2. The train/rebuild memory and warm/cold/rebuild summaries were byte identical. All 3 authored native tests passed. The exposure utility uses Python only to exactly match existing Unicode casefold exposure normalization, not for linguistic training: 26,623 unique normalized text hashes, 31,092 source-ID hashes, 540 qualified document-group hashes. Output SHA256 52dc7041168b9b028078cca6bb5b59ae9838b0f478e3833f0fefd81212d90b5a. The delta is private and awaits inclusion in the cumulative exposure ledger by the integrator.

## Scope of verification

Cold inspection requires schema/source/commit/split/hash metadata, canonical ordering, valid support set sizes and canonical JSON bytes. Exact source-derived integrity is additionally established by reproducing the published SHA from pinned source and comparing bytes. A canonical-looking altered memory is not inherently trusted unless its digest matches the manifest. The trainer rejects malformed/cyclic basic dependencies, zero/multiple roots, duplicate sentence IDs, missing document/text provenance and dangling heads. It does not interpret enhanced dependencies or multiword morphology beyond counting their wrappers. It uses all admitted annotated basic tokens, not a held-out evaluation.

The current pattern keys deliberately preserve full selected morphology and observed order, producing a sparse inventory. The next actual A7 learner should derive a more compact construction lattice (e.g. projections of evidenced features, leave-one-document-out support within training) and retain derivation provenance, rather than treating all support >=2 patterns as independently validated grammar rules. The present work is a defensible source-prior bootstrapping milestone, not proof of unrestricted syntax or English understanding.
