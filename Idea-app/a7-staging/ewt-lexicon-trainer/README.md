# A7b acquired lexical prior (EWT train only)

Standalone Rust lexical evidence learner and raw-span lookup. Reuses the exact pinned [English EWT r2.18 official source](https://github.com/UniversalDependencies/UD_English-EWT/tree/b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c) already acquired in A7. See parent `EWT-SOURCE-MANIFEST.json` and `EWT-LICENSE.txt`. CC BY-SA 4.0 annotation/database rights; underlying text has separate rights. Do not publish private corpus, full learned lexicon or private lookup/evidence. No new dev/test or training corpus data was downloaded. No original syntax-trainer or frozen app source changed.

## Learned evidence

From 204,578 annotated basic tokens, 12,544 sentences and 540 documents:
- 19,674 distinct exact surface forms, 14,116 distinct lemmas.
- 24,570 distinct (form, lemma, UPOS, XPOS, complete feature map) readings, including 8,985 attested in at least two documents.
- 2,966 surface forms with multiple readings; all candidates retained, no automatic choice.
- 2,614 multiword wrappers, 580 distinct wrapper surfaces and 632 observed component reading sequences. Wrappers do not add fictitious basic words.
- 37 enhanced virtual empty nodes, 31 distinct analyses, separately stored and **excluded** from raw surface lookup.

Every reading contains occurrence count and unique hashed source sentence and document IDs with exactly the preexisting A7 namespace. Feature values and lemma are supplied in training annotations, not invented by the learner. Counts from multiple source documents indicate repeat evidence, not guaranteed independent truth, semantic correctness or probability. No semantic role, identity resolution, or asserted facts.

Raw lookup emits UTF-8 byte spans, all exact surface readings, separately marked lowercase-form variants, all observed split-wrapper candidates and unknown status when no reading exists. It preserves base orthographic spans and overlapping attested adjacent punctuation-bearing forms, without selecting a segmentation path or POS. Internal apostrophes/hyphens remain orthographic spans; wrapper evidence comes from actual annotated token ranges, not hardcoded contraction expansions. The bounded span merge (up to 12 contiguous orthographic spans, no whitespace crossing) is an engineering hypothesis, not a fully learned tokenizer. Lowercase variants use Rust's Unicode lowercase operation, not semantic or morphological inference. Unseen inflections remain unknown; no forced suffix guesses.

## Reproduce

From workspace root, using the existing A7 source and license:
```bash
export PATH="$PWD/game-tools/cargo/bin:$PATH"
export CARGO_HOME="$PWD/game-tools/cargo" RUSTUP_HOME="$PWD/game-tools/rustup"
export CARGO_TARGET_DIR="$PWD/Idea-app/a7-staging/ewt-lexicon-trainer/private/build"
cd Idea-app/a7-staging/ewt-lexicon-trainer
mkdir -p private
cargo test --offline --locked
cargo build --release --offline --locked
bin=private/build/release/idea-a7-ewt-lexicon-trainer
"$bin" train ../private/ewt/en_ewt-ud-train.conllu ../EWT-LICENSE.txt private/memory.json > private/summary.json
digest=$(sha256sum private/memory.json | cut -d' ' -f1)
"$bin" inspect private/memory.json "$digest" > private/cold-summary.json
"$bin" train ../private/ewt/en_ewt-ud-train.conllu ../EWT-LICENSE.txt private/rebuild.json > private/rebuild-summary.json
cmp private/memory.json private/rebuild.json
cmp private/summary.json private/cold-summary.json
cmp private/summary.json private/rebuild-summary.json
"$bin" lookup private/memory.json "$digest" "Mira won't row." > private/lookup.json
```

Choose new memory output names if existing; training refuses overwrite. It verifies pinned training source and license hashes, validates wrapper range components, requires sentence/document/text source provenance, rejects duplicate IDs, reconstructs the canonical sorted memory and verifies source identity, support and occurrence consistency on cold open. Inspect/lookup require expected physical/canonical SHA256. The observed canonical memory hash is **e0609918743f9bfa7ef50a0e45afa95cd59290fa74d6ea9ec34df8b98cd4d199**. All three native authored tests passed; the independent rebuild memory and all three summaries were byte identical. A deliberately wrong digest failed closed. Full source-only summary and artifact fingerprints in `TRAINING-SUMMARY.json` and `MANIFEST.json`.

A real source lookup on the authored sentence returns unknown for Mira, one observed contraction wrapper analysis for won't, noun exact form for row plus two lowercase variants, and punctuation candidates. The synthetic unit fixture independently verifies multiple POS readings and wrapper components can coexist. This is training-grounded candidate lookup, not an external benchmark.

## Exposure and integration

Private authored-probe delta: `private/authored-exposure-delta.json.gz`, 17 normalized text hashes and 5 ID hashes; SHA e2ccae29c4c55ef3de3fce165682f0aa9a7349a24f5772592ba9cad32695a34a. Prior EWT TRAIN exposure covers the entire raw corpus; union the new authored delta into the cumulative ledger before any new independent evaluation. All raw/detailed artifacts, lookup output and toolchain builds remain under ignored private directories. For future decoder integration, load the canonical artifact once, build reusable `Index` and reuse its candidate lattice; restrict role inference to separately observed semantic-role evidence, never automatic subject→agent or object→theme. The lookup presently returns full support sets; a compact decoder can reference immutable evidence IDs and counts instead of serializing support repeatedly.
