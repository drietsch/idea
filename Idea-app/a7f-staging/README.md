# A7f raw acquired roleset decoder (development, not independent evaluation)

New module `Rust-Research/src/idea/a7f_role_decoder.rs` with
`Store::a7f_decode(sentence)` and app CLI/protocol `a7f-decode`.
Minimal prior `a7b_decoder.rs` changes expose its existing
verified EWT lexical and nominal matching structures and construct a second,
independent generic-nominal event projection. Its original A7b exact event
projection, Phase33 role behavior, and previous development regression
remain unchanged. The A7f decoder does **not** use Phase33 semantic roles
as a fallback or map syntactic subject to Agent.

## Acquired sources and algorithm

- EWT raw lexical source uses the immutable registered 19,674-form
  lexical/morphology prior; exact UTF-8 token spans and all observed
  surface/case-variant readings retained. Unknown capitalized alphabetic
  words may be provisional proper nominal hypotheses **only** after a complete
  syntax/role candidate consumes them. No case heuristic establishes identity.
- Existing EWT nominal matcher supplies actual multi-document observed
  local nominal structures (head category + children). New EWT argument
  projection retains ordered dependency relation/side and verb/auxiliary
  VerbForm, generalizes only nominal UPOS of directly observed argument slots,
  aggregates **actual** source document/sentence IDs and original source
  pattern ordinals. Require support >=2 source documents. This permits
  syntactically licensed NOUN, PROPN and PRON arguments across observed
  nominal classes without a new lexical role or semantic type assumption.
- The already registered PropBank EWT semantic-role prior supplies actual
  complete observed frame records and separate partial role records.
  Group complete local-nominal frames by exact lemma, observed grammatical
  voice, ordered dependency side/relation and case-lemma sequence; retain
  all exact roleset+ordered ARG labels. Clausal/subordinate or nonlocal
  frames remain source evidence but are outside this bounded decoder.
- For each possible EWT verb lemma, intersect whole-input syntax paths
  with matching observed complete frame keys. The root token must have
  the exact acquired verb lemma/VerbForm; each case token must have an
  exact acquired lemma reading matching the observed role frame. Never
  substitute a synonym, invent a role, drop an extra argument, or build
  a complete frame from individual partial observations.
- Group semantically equivalent event candidates by exact predicate token/
  lemma/roleset/voice and ordered roles+mention head/phrase spans/category.
  Merge original source frame ordinals and union supporting documents,
  sentences and predicate IDs (not duplicate counts); retain exact observed
  UPOS vs licensed nominal-projection evidence. Retain all compatible
  EWT shape and nominal lexical/syntax alternatives. Multiple word forms
  with different verb lemmas or role senses are **not** collapsed.
- Each mention has a sentence-local ID derived from exact span/head, with
  `identity_resolved:false`, `same_spelling_implies_identity:false`
  and `global_named_entity_fact:false`. Two occurrences of the same
  spelling are distinct mention hypotheses, not a proven co-reference or
  proof of distinct world entities. Document-level persistence owns
  subsequent identity namespaces and resolution.
- A potentially negative lexical cue (including learned wrapper components)
  yields abstention in this positive local syntax/role slice. No assertion
  about logical polarity or modifier scope. Unsupported punctuation,
  questions, coordination, clausal scope, unlicensed case markers, missing
  lexical evidence and exhaustive candidate budget overflow abstain.
  Finite search limits are explicit, never silently truncate alternatives.
- `role_prior_records_for`, `syntax_patterns` and `ewt_lexicon_lookup`
  use the actual immutable registered/cold-verified companion graphs.
  Cached syntax integrity is checked per decode as in A7b. Runtime does not
  read raw training data or private derived JSON files. No neural model,
  generative gold or handcrafted role templates.

## Stable output contract

`status`:
- `candidate`: exactly one compatible event mapping with >=2 source
  documents of semantic-frame support;
- `ambiguous_role_candidates`: >1 mapping/roleset/mention candidate, all
  retained, no automatic choice;
- `under_supported_role_candidate`: one observed mapping supported by
  only one semantic-source document; no automatic choice;
- `abstain`: no supported mapping, unsupported scope or budget.

Every status has `selected_roleset:null`, `selected_role_mapping:null`,
and `provenance.asserted_world_fact:false`; unique multi-document status
signals only a unique candidate within this bounded inventory, not proof.

`candidates[].predicate.{lemma,span:{token_index,start_byte,end_byte,surface}}`,
`candidates[].roleset`, `candidates[].voice`.
Ordered `candidates[].arguments[]` contains:
`role` (exact PropBank ARGn), `qualified_role` (roleset:ARGn),
`syntactic_relation`, `side`, `case_lemmas`,
`mention.{id,start_byte,end_byte,surface,nominal_upos,head:{token_index,start_byte,end_byte,surface},identity_resolved}`.
Evidence includes `complete_frame_records[{ordinal,observed_nominal_uposes,nominal_compatibility,support}]`,
each full `observed_frame` source record and canonical `support_digest`; union `support_documents`, `support_sentences`, `support_predicates`,
`exact_upos_support_documents` and actual `syntax_proofs`.
Partial role observations remain in `partial_role_evidence`, with explicit
`partial_evidence_used_to_synthesize_complete_frame:false`.

A future source-based human gate should compare roleset+ARG label+head spans,
predicate span/lemma, and phrase spans separately; report all-candidate
recall, unique selective exact, coverage and ambiguity separately. Never count
ambiguous inclusion as unique interpretation success.

## Authored development probes

Chosen prospectively from actual admitted TRAIN role inventory, not independent
gate data. They are explicitly development examples and must be quarantined:

1. Mávren arrived.
2. Mávren wrote a letter.
3. Mávren followed Tolvi.
4. Mávren was surrounded by Tolvi.
5. Mávren followed Mávren.
6. Mávren flarbed Tolvi.
7. Mávren did not follow Tolvi.
8. Mávren followed Tolvi?
9. Mávren was surrounded toward Tolvi.

Intended evidence checks: arrive.01 has observed nsubj:ARG1; write.01
has observed nsubj:ARG0 + obj:ARG1; follow.01 nsubj:ARG1 + obj:ARG2
competes with follow.02 nsubj:ARG0 + obj:ARG1; surround.01 passive
nsubj:pass ARG2 and obl:agent/by ARG1 (not universal role labels).
Repeated spelling yields distinct mention offsets without asserting identity.
Unknown verb, possible negative scope, question and unattested case marker
should abstain. These are source-informed development checks, not proofs
of unrestricted English.

Private authored exposure delta:
`private/authored-exposure-delta.json.gz`, 54 normalized text hashes /
9 IDs, SHA256 `c442eecc463fa071ef16189a7e5006f06a45bf9e111812b2763e87f00444a010`.
Includes all authored sentences, names, predicate forms, selected role labels
and rolesets, phrase examples; prior non-A7f source TRAIN exposure belongs
to its existing ledger. Merge before freeze. No old name-gate evidence
or prospective independent test corpus was accessed.

## Actual development verification

Focused native test on the disposable v7d Store passed all 9 authored
probe assertions in 9.88 seconds on final source (including both competing follow
rolesets, exact scoped passive role mapping, UTF-8 spans, repeated
surface mention separation and all four abstentions). The original
A7b registered-prior development smoke also passed all 12 preexisting
assertions in 9.50 seconds on final source after new generic projection exposure.
Final module source SHA256: `d1d3d082f69b927dce3dd86df47a0fee1f961a79e47f085480a48973b973bbe5`; A7b compatibility module SHA256: `9ebf006d5d34d6c1825ff5bba3cd3187f1ec976a42dd3cda8bfa943240cec886`. Candidate provenance pins the actual lexical/syntax/role artifact digests. Final application CLI build succeeded. Cold CLI `a7f-decode Mávren was surrounded by Tolvi.` emitted exactly one surround.01/passive_syntax candidate: ARG2=Mávren byte span 0..7, ARG1=Tolvi phrase span 23..31 (case lemma by), 3 distinct source documents, 1 exact-UPOS source document and broader licensed nominal projection evidence; selected roleset/mapping both null. This is development smoke only, not a held-out score.

## Commands on restored v7d development DB

Use the graph-tools Rust toolchain from the workspace. Test against a
disposable, closed byte copy of the actual v7d Store and companions, not
private raw JSON or an example chart.

```bash
export PATH="$PWD/graph-tools/cargo/bin:$PATH"
export CARGO_HOME="$PWD/graph-tools/cargo" RUSTUP_HOME="$PWD/graph-tools/rustup"
export IDEA_A7F_DECODER_SMOKE_DB="$PWD/Idea-app/a7f-staging/private/dev-db/idea.grafeo"
export IDEA_A7B_DECODER_SMOKE_DB="$IDEA_A7F_DECODER_SMOKE_DB"
cd Rust-Research
cargo test --lib a7f_role_decoder::tests:: --offline --locked -- --nocapture
cargo test --lib a7b_decoder::tests:: --offline --locked -- --nocapture
cargo build --bin idea --offline --locked
cd ..
Rust-Research/target/debug/idea "$IDEA_A7F_DECODER_SMOKE_DB" a7f-decode 'Mávren arrived.'
```

All raw/development DB copies and detailed outputs remain in ignored
`private/`; only source and source-only documentation are distributable.
No held-out measurement in this document.
