# A7g: prospectively frozen MASC semantic-role source eligibility gate

The existing A7f raw-role candidate was frozen before accessing this distinct source. Its exact native binary, source, full private main and companion Grafeo files, input-only adapter/scorer, immutable protocol, licensed frames metadata and cumulative prior exposure ledger were separately preserved. No new MASC training or decoder changes were made. This run measures source eligibility, **not model accuracy**.

## Candidate source and result

The [official MASC catalog](https://anc.org/data/masc/downloads/data-download/) and [annotation inventory](https://anc.org/data/masc/corpus/annotations/) identify PropBank and original Penn Treebank annotations; the [corpus homepage](https://anc.org/data/masc/) declares CC BY 3.0 US for MASC and its annotation resource. The gate joined verified MASC raw text and original PTB release assets with metadata-only filenames of modern PropBank v3.1 annotations ([pinned official repository](https://github.com/propbank/propbank-release/tree/4abade0b53ce4a181e1d98b3518101c1a44d395a)). Only raw text and PTB source assets were fetched, after freeze. The corresponding modern `.prop` and `.gold_skel` files were **not** fetched. Original source documents and private evidence remain private.

| Frozen eligibility check | Result |
|---|---:|
| Metadata-paired modern annotation documents | 97 |
| Unique source joins | 94 |
| Exact whole-document PTB-to-raw UTF-8 alignment | 61 / 94 (64.9%; required ≥70%) |
| Novelty survivors after exact cumulative text/ID screen | 25 / 61 (41.0%; required ≥90%) |
| Prior-exposed aligned documents excluded | 36 |
| Transport gate | Failed |
| Novelty gate | Failed |
| Modern PropBank gold opened, model inputs scored | **0 / 0** |

The 390 raw-source documents and 94 matched-classified treebank documents (including all unmatched, malformed and excluded data opened during screening) contributed normalized exposure fingerprints and provenance IDs to the private cumulative ledger. Neither source gate was relaxed. No model predictions, independently aligned gold semantic role labels, recall, precision or language-competence estimate were produced. A low eligibility count is not a low model accuracy. The frozen MASC protocol was a distinct prospective complete role phrase-span test, not a substitute UD-head score.

The data provenance and transport rules, authored adapter smoke tests and scoring code are available in `a7g-masc/` as source-only files. The exact frozen model and private source/exposure evidence were preserved separately. Existing EWT TEST stays unopened. Further research should use a genuinely new, metadata-qualified source; previously exposed MASC text is no longer an independent test source.
