# A9q acquired noun-form procedures (read-only)

A9p's exact EWT lexical prior correctly withheld `cubes`, `objects`,
`spheres`, and `cylinders` rather than manufacture source-backed forms.
This module develops a different, explicitly **derived** morphology
candidate. It does not change A9p's exact lexical observation rules, write
a dictionary entry or world fact, identify a WordNet sense, parse an
answer, or claim human meaning. No new corpus is retrieved. The only edit
training inputs are exact basic plural-noun readings already acquired
from the immutable, licensed EWT TRAIN companion.

## Source and deterministic acquisition

Two minimal read-only accessors expose exact NNS/NOUN/Number=Plur basic
entry payloads from the existing cold-verified lexical memory, retaining
original canonical ordinals, exact record hashes, form/lemma/morphology
and source-document/sentence support. Wrapper/enhanced-only records do
not train an edit. Lowercase ASCII alphabetic lemma/form pairs of length
2..40, with clean noun-plural features, can train a procedure. Other
source rows remain exact observations, not synthetic training forms.
Known observed noun paradigms retain the source records and case variants
as conservative conflict evidence. This slice does not extrapolate
uppercase/Unicode/multiword inflections.

For each eligible observed nonidentity pair, find its longest shared
prefix (minimum two bytes); infer the bounded removed and appended
suffixes from the remaining bytes. The remove/append bounds are 4/6
bytes. No English suffix constant or spelling-to-answer table is supplied.
Learned context guards are suffixes of length 0..3 taken from the observed
lemma. Each admitted edit+guard requires at least three distinct
**training lemmas** and three distinct source documents supporting exact
application. Every supporting record is independently replayed using
a separate byte concatenation implementation.

The deterministic split is whole-lemma SHA-256 using the fixed
`a9q-ewt-train-lemma-development-v1` domain (first digest byte modulo 5
equal to zero is held). All forms of a held lemma stay out of rule
induction and rule selection. This is a fixed development diagnostic
within the **already exposed TRAIN prior**, not a new held-out source
or independent English benchmark; training/development documents may
overlap. For held lemmas, predict using the frozen training rules and
*without* their held paradigms, then report unique correct/wrong,
ambiguous and unsupported counts plus an exact source-result digest.
No rule is tuned from these outcomes. For subsequent actual candidate
proposals, all previously available exact source paradigms can veto
conflicting inferred forms.

At application, invert each learned suffix edit and verify its forward
application independently. A deterministic structural guard precedence
uses maximal specificity (maximum of guard-suffix length and required
removed-suffix length); it is not frequency ranking or a learned weight.
All equally specific outputs remain competing alternatives. A known
source paradigm that does not contain a predicted form vetoes that
prediction; source exception rows and their exact digests remain visible.
Weaker structural alternatives are retained, not silently deleted.
The resulting learned finite procedure is a candidate extrapolation,
not proof of universal English inflection.

WordNet is **separate attribution**, never the edit trainer. Query the
exact derived lemma's WN3Word→WN3Sense noun records directly, not the
older `define` interface that has a hardcoded orthographic fallback.
Preserve all exact noun-sense IDs/record digests/lemmas, never choose
one sense or use a gloss to assign a scene concept. The original
WordNet noun.exc source is allowed **veto only**: a conflicting explicit
exception base/form alternative blocks a novel learned form, preserving
its exact records and source-file/graph fingerprint. Exception data never
generate an inverse candidate or admit any rule. Even a compatible
exception is not positive derivation evidence. The exception inventory
is not claimed exhaustive.

Any competing exact or observed case-variant nonplural lexical reading
(including one-document VERB evidence), reusable wrapper path, or
conflicting exact plural lemma prevents a derived admission. Do not
override the original lexical observation. If a reusable exact or
observed-case noun plural already exists with no conflict, report that
prior is available instead of duplicating it as a new derived reading.
A unique derived lemma still needs separately attributed exact WordNet
noun sense(s); competing learned lemmas, equally specific different
outputs, or conflicting exception alternatives cause abstention.

## Actual Store API

- `Store::a9q_morphology_catalog(&self)->Res<Value>`, CLI
  `idea DB a9q-morphology-catalog` and stdio
  `{"op":"a9q-morphology-catalog"}`: aggregate source/train/held lemma,
  distinct pair/document counts, admitted rule-support inventory, held
  diagnostic counts/receipt, source digest, and deterministic rule-catalog
  SHA. No raw source inventory is emitted by this aggregate route.
- `Store::a9q_morphology_propose(&self,surface:&str)->Res<Value>`, CLI
  `idea DB a9q-morphology-propose SURFACE`, stdio
  `{"op":"a9q-morphology-propose","surface":SURFACE}`.
  Only `derived_noun_plural_candidate_requires_attestation` admits one
  unique provisional derived candidate. Other statuses include
  `exact_noun_plural_prior_available`,
  `abstain_competing_exact_lexical_reading`,
  `abstain_conflicting_wordnet_noun_exception`,
  `abstain_ambiguous_morphology`, `abstain_unsupported_morphology`,
  and resource limits. The outer `selected_candidate` is null.
  Candidate has exact UTF-8 bytes 0..surface.len, reading
  `{lemma,upos:"NOUN",xpos:"NNS",feats:{Number:"Plur"}}`,
  `provenance_kind:"derived_ewt_train_inflection_procedure"`,
  exact learned procedure/support/exception receipts, separate WordNet
  noun candidates and veto evidence, original EWT lexical evidence and
  source/catalog pins. `source_attested_exact_form:false`,
  `sense_resolved:false`, `human_semantics_acquired:false`,
  `world_commitment:false` always. The candidate ID is
  `morphq-<SHA256 canonical candidate payload without candidate_id>`.
  The complete outer receipt is similarly
  `morphq-receipt-<SHA256 canonical outer without receipt_id>`.
- `Store::a9q_morphology_verify(&self,surface:&str,receipt:Value)`,
  CLI `idea DB a9q-morphology-verify SURFACE RECEIPT_JSON`, stdio
  `{"op":"a9q-morphology-verify","surface":SURFACE,"receipt":...}`.
  Recompute from the actual registered verified sources, require exact
  full response equality, and return
  `verified_exact_derived_morphology_receipt` or
  `verified_exact_morphology_refusal`. No write, no semantic claim.

The optional native registered-prior test uses a disposable v7l copy with
`IDEA_A9Q_MORPHOLOGY_SMOKE_DB` set. Pure native test source pairs are
invented fixtures; they are not EWT rows. The actual CLI smoke uses only
the authored inputs listed in `exposed-authored-probes.json`, compares
before/after logical and physical file hashes, independently replays
candidate edits and canonical receipt IDs, and retains exact output
evidence privately. No real human label, new source corpus, or prior
independent benchmark population is accessed.

## Limitations

This is bounded learned suffix morphology, not a complete morphological
grammar, semantic lexicon, question parse, or confirmed noun sense. It
can fail on irregular transformations beyond the edit bounds, source
noun evidence gaps, capitalization, context-specific POS ambiguity or
novel words. A previously observed exact VERB interpretation of
`objects` must not be overwritten even if an orthographic plural is
plausible. Further syntax evidence is a separate A9q question-grammar
component; a derived lexical form alone cannot license an unsupported
whole-scene question or numeric answer.

## Actual registered-prior application result

Exact integrated app binary
`066ba5f38932e81ecdbff5cfd80d8bcb0d68f7755be2095b5237329ee0e08a91`
(initial A9q integration build; the morphology source and both accessors
are unchanged by the later unrelated local-question-prior fix).
A serial, cold-per-request authored CLI/stdio smoke completed.

The actual acquired catalog was byte-identical across two cold calls.
All **26 exact aggregate counters** matched the separate independent
Python audit of the registered EWT evidence and the declared algorithm.
The rule-catalog digest is
`20854cf50376c06a7b8533b04eed89afd0c02775a1f5527751bcf3a84ef63265`;
the held-lemma diagnostic digest is
`e8576300771d4b29b9751f00d640be49d09b476b5ffec21d21e95a9600c71e0c`.

| Source/induction inventory | Actual |
| --- | ---: |
| Exact basic noun-plural rows | 2,314 |
| Source occurrences / distinct documents | 8,253 / 525 |
| Clean lowercase rows / bounded nonidentity edits | 1,884 / 1,854 |
| Excluded from clean edit training | 430 |
| Training distinct lemmas / pairs / documents | 1,498 / 1,503 / 501 |
| Held development distinct lemmas / pairs / documents | 379 / 381 / 321 |
| Generated rule keys / admitted reusable rules | 696 / 255 |
| Admitted rules with explicit training exceptions | 49 |
| Distinct supporting lemmas / exact records / documents across admitted rules | 1,469 / 1,469 / 499 |

The fixed **already exposed TRAIN** whole-lemma diagnostic returned
363 correct unique forms, 7 wrong unique forms, 9 ambiguous abstentions,
and 0 unsupported abstentions (379 held lemmas). No rule was selected or
tuned from those observations. This is not an independent linguistic
benchmark: the procedure set has real errors/ambiguities and no universal
guarantee.

Eleven authored surface controls were evaluated:

| Surface | Actual outcome |
| --- | --- |
| cubes | unique derived cube/NOUN/NNS candidate; requires attestation |
| spheres | unique derived sphere/NOUN/NNS candidate; requires attestation |
| cylinders | unique derived cylinder/NOUN/NNS candidate; requires attestation |
| objects | refused; an otherwise plausible object plural procedure was withheld because an exact one-document object/VERB/VBZ reading competes |
| books, circles | reusable exact lexical prior already exists; no derived claim |
| mouses, childs | refused; exact known EWT paradigms mice/children veto incompatible regular extrapolations |
| zzzzzzs | refused; no exact dictionary noun candidate, competing possible edit outputs retained |
| red cubes, cübès | refused; outside the single lowercase ASCII surface contract |

The chosen **learned**, not supplied, edit in all three derived cases was
append `s` with no removed suffix. Their different guards and provenance
are significant: cube guard `e` (278 training lemmas, 337 documents,
five explicit training exceptions); sphere guard `re` (25 lemmas, 48
documents, no known training exceptions); cylinder guard `der` (15
lemmas, 26 documents, no known training exceptions). The original
missing/one-document EWT surface evidence remains separate from the
derived reading. Exact WordNet noun priors retained all 5/7/4 senses,
respectively, without choosing a shape meaning. The exact immutable
WordNet noun exception inventory contained 2,050 rows; the three
admitted candidates had no conflict, and no WordNet exception generated
a form. The authored irregular examples were already rejected by known
EWT paradigms; they are not claimed as actual WordNet-veto branch tests
(the pure unit fixture tests that veto mechanism explicitly).

All three exact derived and one exact refusal historical response
receipts independently replayed and all four tampered response receipts
were refused. All 16 non-lock database/companion files and the full
logical graph audit remained byte-identical (5,703 records). The
application emitted no human meaning or world fact. These are authored
development controls and source-evidence diagnostics, **not** a new
independent language gate or proof that IDEA understands these English
words. Any later acquired question grammar must preserve derived-vs-exact
lexical provenance and ambiguity; the older exact A9p route remains
unchanged.

The shared exact initial native executable
`0702cf47fd85479ec98be427e2076c3b3461382d8daa05c66ab36fcbc85576dc`
reported all six morphology module test names passing. Five are focused
pure assertion tests (generic derived edits and independent replay,
distinct source supports/whole-lemma holdback, conflicting procedures
and known paradigms, exact competing VERB evidence, and separate
WordNet exception-veto-only fixtures). The optional actual registered
DB diagnostic was not separately rerun with its environment variable;
the actual CLI smoke independently verified the public source-backed
route on 11 authored surfaces, duplicate catalog and exact receipts.

Public-checkout note: the full diagnostic assumes the exact privately retained complete EWT lexical prior and its independent audit aggregate. The reviewed public seed filters some lexical readings, so it deliberately has a different inventory; the private 379-lemma denominator must not be reconstructed or claimed from that seed. The source-only smoke scripts expose the verification protocol rather than distributing the private graph or corpus.
