# A7d: human-acquired sense-specific semantic role evidence

**Completed training slice, no held-out claim.** New standalone Rust trainer
in `Idea-app/a7d-staging/role-trainer`. No frozen IDEA source or A7b
gate fixture, gold, predictions, or test data inspected or modified. Inputs
only admitted public UD English EWT TRAIN and official human PropBank
EWT TRAIN annotation skeletons. No external development/test data retrieved.

## Why this source

Historic Phase33 induces actual Agent/Theme/Recipient event arcs from
32,755 controlled SLOG training rows but has 134 learned verb frames,
so its scope is bounded. Historic Phase43's human CLEVR questions
learn grounded attribute/relation/program associations from scene/question
answers (`phase43_human.rs::Observation, Binding, learn`); they are not
a suitable open-English predicate-argument frameset resource.
Prior Phase16–18 QA-SRL/QAMR role/span priors may be helpful if their
train-only artifacts/licensing are recovered, but question-answer span
supervision does not by itself identify sense-specific Agent/Theme roles.
Do not represent prior datasets as newly independent.

Official [PropBank annotation release](https://github.com/propbank/propbank-release/tree/4abade0b53ce4a181e1d98b3518101c1a44d395a)
explicitly provides annotation-only `.gold_skel` files, corresponding to
[PropBank frames v3.1](https://github.com/propbank/propbank-frames/releases),
with human predicate sense and numbered argument labels. The
[official CoNLL conversion notes](https://github.com/propbank/propbank-release/blob/4abade0b53ce4a181e1d98b3518101c1a44d395a/docs/conll-conversion-notes.md)
explain frame-file vs roleset fields and bracketed spans. The
[official license](https://github.com/propbank/propbank-release/blob/4abade0b53ce4a181e1d98b3518101c1a44d395a/LICENSE)
is CC BY-SA 4.0. Original source text is separately licensed through LDC:
the skeletons contain [WORD] placeholders, and this work neither retrieves
nor reconstructs LDC source text. Instead, it conservatively aligns
annotation token positions to the previously admitted, pinned UD EWT
TRAIN corpus, which is independently available with annotation/database
rights CC BY-SA 4.0 and separate underlying text rights. Keep raw skeletons
and all detailed derived pattern inventories private. Attribution and any
adapted annotation redistribution must meet source license/share-alike and
underlying text terms.

The pinned PropBank commit is 4abade0b53ce4a181e1d98b3518101c1a44d395a,
verified by official Git ref. Downloaded README/license, Git tree **metadata**
and only `docs/evaluation/ewt.train.txt`, not other split lists/files.
The train list contains 540 documents and intersects exactly the 540
already admitted UD EWT TRAIN document IDs. Every fetched `.gold_skel`
was allowlisted by this intersection and its content checked against its
pinned Git blob SHA-1; 540 downloaded, zero failures. Per-file SHA256
and source paths recorded in private `pb-train-manifest.json`.

## Actual induction

1. Match the exact cross-source document IDs, converting source EWT
   sentence suffix from one-based to zero-based PropBank sentence ordinal.
2. Require contiguous basic UD and PropBank token indices, exact sentence
   token count and exact **entire XPOS sequence**. Reject misaligned sentences,
   never approximate or manually correct them. This is conservative
   cross-annotation alignment evidence, not proof of original word identity:
   skeletons do not carry words.
3. At each verbal predicate, require the UD UPOS VERB and exact lowercase
   UD lemma agreement with PropBank's frame-file field (not its masked
   lexical word). Exclude cross-frame/unified or differently aligned cases.
   Preserve the actual PropBank *roleset* as part of the role namespace.
4. Decode each simple contiguous argument span in its own predicate column.
   Require a single V anchor aligned with the predicate. Admit core
   ARG0–ARG5/ARGA only when a unique UD direct argument dependency from span
   to actual predicate exists and every token in the span can reach that
   role head within the span. Keep exact UD dependency relation, head UPOS,
   side, case-lemma sequence and argument order. Passive evidence comes from
   observed Voice=Pass or aux:pass/nsubj:pass/csubj:pass; otherwise the frame
   is marked **nonpassive syntax**, not an inferred semantic action type.
   Conflicting voice evidence declines.
5. Frames named "complete" mean every observed core role of that predicate
   is aligned and no observed continuation/reference or duplicate core
   label is ignored. This is not a claim that every possible roleset
   argument is expressed or that a whole sentence's full semantics is
   represented. Adjuncts are not interpreted. Individual aligned role
   records also populate a separate partial evidence index; partial
   evidence is never promoted to a complete frame.
6. Group by lemma, roleset, observed voice and ordered side/relation/UPOS/
   case-marker/role slots. Keep all alternatives, occurrence counts,
   hashed source document, sentence and predicate IDs. A support of >=2
   unique source documents is reported, not automatically a proof or
   acceptance rule. A separate projected syntax key removes UPOS to
   count competing role/roleset hypotheses; it does not select a winner.

No direct rule converts ARG0 to Agent or ARG1 to Theme; these mean different
things in different senses. No nsubj=Agent mapping. No world assertions.

## Verified counts

See `TRAINING-SUMMARY.json` for full aggregate results:

- 540 admitted documents; 12,543 PropBank sentences, 12,544 UD sentences.
- 11,486 exact XPOS/token/ordinal-aligned sentences; 1,057 rejected.
- 35,576 predicate annotations in aligned sentences; 18,689 strict
  VERB+frame-file/lemma anchors.
- 30,163 core spans, 23,174 aligned; 6,989 declined.
- 10,179 complete observed frame occurrences; 7,954 incomplete frame
  occurrences; 556 malformed/nonlocal predicate-column cases declined.
- 4,796 distinct ordered complete frames, 1,192 lemmas, 1,439 rolesets.
  1,100 complete frame patterns have >=2 distinct document supports.
- 637 distinct passive complete frames, 73 supported by >=2 documents.
- 6,828 distinct partial role patterns, 2,318 multi-document-supported.
- 3,148 projected syntax keys; 198 have alternative rolesets or role
  assignments, explicitly retained.
- Real lookup of already exposed `help` returns 32 complete candidates,
  21 partial patterns, no selected meaning. In actual source, help.01
  nonpassive nsubj:ARG0 + obj:ARG1 and nsubj:ARG0 + obj:ARG2 occur in
  separate multi-document constructions. This is exactly why a blanket
  argument-number-to-role rule would be unsafe.

All 3 native authored tests passed. Two independent TRAIN builds produced
byte-identical memory and reports; cold inspection has the same canonical
digest, wrong expected digest rejected. Private role memory SHA256:
`379d44c1cdee24062551a759193ce1d36926442baf885fd854a4fa5a681295d2`.
No external model, generated answers, or pretrained neural weights used.

## Reproduce

From workspace root (existing pinned Rust toolchain + prior EWT TRAIN):

```bash
export PATH="$PWD/game-tools/cargo/bin:$PATH"
export CARGO_HOME="$PWD/game-tools/cargo"
export RUSTUP_HOME="$PWD/game-tools/rustup"
export CARGO_TARGET_DIR="$PWD/Idea-app/a7d-staging/private/build"
cd Idea-app/a7d-staging
mkdir -p private
git ls-remote https://github.com/propbank/propbank-release.git refs/heads/master
base=https://raw.githubusercontent.com/propbank/propbank-release/4abade0b53ce4a181e1d98b3518101c1a44d395a
curl -fLsS "$base/README.md" -o private/PB-README.md
curl -fLsS "$base/LICENSE" -o private/PB-LICENSE.txt
cmp PB-LICENSE.txt private/PB-LICENSE.txt
curl -fLsS "$base/docs/evaluation/ewt.train.txt" -o private/PB-ewt-train-list.txt
curl -fLsS 'https://api.github.com/repos/propbank/propbank-release/git/trees/4abade0b53ce4a181e1d98b3518101c1a44d395a?recursive=1' -o private/PB-tree-metadata.json
python3 fetch_train.py
cargo test --manifest-path role-trainer/Cargo.toml --offline --locked
cargo build --manifest-path role-trainer/Cargo.toml --release --offline --locked
b=private/build/release/idea-a7d-role-trainer
"$b" train ../a7-staging/private/ewt/en_ewt-ud-train.conllu private/PB-ewt-train-list.txt PB-LICENSE.txt private/pb-train-manifest.json private/pb-train private/role-memory.json > private/summary.json
digest=$(sha256sum private/role-memory.json | cut -d' ' -f1)
"$b" inspect private/role-memory.json "$digest" > private/cold-summary.json
"$b" train ../a7-staging/private/ewt/en_ewt-ud-train.conllu private/PB-ewt-train-list.txt PB-LICENSE.txt private/pb-train-manifest.json private/pb-train private/rebuilt-role-memory.json > private/rebuilt-summary.json
cmp private/role-memory.json private/rebuilt-role-memory.json
cmp private/summary.json private/cold-summary.json
cmp private/summary.json private/rebuilt-summary.json
"$b" lookup private/role-memory.json "$digest" help > private/help-lookup.json
python3 role_exposure.py
```

Source manifest pins upstream hashes. Fetch uses tree metadata, never a
full repository clone or dev/test file downloads. Private output names
must be fresh; training refuses overwrite. `role_exposure.py` matches
prior ledger normalization using Unicode casefold for annotation lemmas/
rolesets, source document/sentence/predicate IDs, and new authored unit
probes ("Ivy rested.", "rested", "rest.99" etc.); EWT raw text already
covered by earlier train exposure. Private delta 8,513 normalized text/
annotation hashes, 120,226 IDs, 540 document groups, SHA256
`e3fbac54a477d617c3c2d6097eb7df9f4567ee6fd571227ccd7eb7e8abbffa8f`.
Merge before new independent evaluation. Private files excluded by
`.gitignore`; public source only (manifest/summary aggregate).

## Next integration (prospective, not yet implemented)

- Register a new immutable semantic-annotation graph prior, separate from
  existing Phase33/chart and EWT syntax/lexical priors. Canonical source
  artifact digest + license + source manifest required on cold open.
  Nodes: Roleset, role (roleset, ARGn), observed FrameSignature,
  PartialRoleEvidence, ArgumentSlot, DocumentEvidence, and source
  annotation provenance. Edges HAS_ARGUMENT, SUPPORTED_BY, COMPETES_WITH,
  OBSERVED_IN. No asserted facts in the prior.
- At raw parse time, project a complete EWT lexical/syntax candidate to
  ordered lemma+voice+relation+case signature. Intersect with all actually
  observed complete semantic frame candidates, preserving sense and role
  hypotheses; never fill missing role from a positional default. Keep
  Phase33 known role arcs as separate evidence, not automatically
  equivalent to numbered PropBank labels. Unattested construction, competing
  mappings or unresolved scope/reference should abstain or ask.
- If the application needs canonical Agent/Theme/Recipient, first admit
  **pinned PropBank frames v3.1** lexical metadata and explicit rolelinks
  where available, with separate license/provenance; [official frame
  repository](https://github.com/propbank/propbank-frames). Role descriptions
  and VerbNet class role mappings are sense-specific lexical priors, not
  observed real-world truth. Do not fetch a mixed evaluation archive; if
  XML examples are acquired, log exposures or parse metadata-only.
  Distinguish alternatives (e.g. Recipient vs Destination vs Beneficiary)
  and abstain unless context/grounded evidence resolves ambiguity.
  Wider [VerbNet](https://github.com/cu-clear/verbnet) might support thematic
  mappings, pending exact version/license audit; dictionaries alone cannot
  prove learned argument structure. QA-SRL's human answer spans may
  complement further relation acquisition, subject to train-split and exact
  source-license verification; not a replacement for roleset labels.
- Calibrate against old training-only document-group splits and authored
  contrastive feedback; freeze source/prior/policy before any genuinely
  independent test acquisition. Report exact graph, scope, role binding,
  coverage and selective precision by voice/lemma/sense, and unsupported
  controls; no A7b heldout tuning. Aim gain in coverage without sacrificing
  precision, using new independent human annotation evidence. This build
  does not measure English test performance or improve frozen A7b scores yet.

Limitations: matching source annotation alignment is conservative but
masked source cannot prove token identity; tokenization/POS changes and
unified frame-file names reject valid cases. Source document support is
not necessarily independent statistical evidence. Sparse role inventories,
control/raising, discontinuity, implicit arguments, logical scope and
actual entity/world grounding remain open.
