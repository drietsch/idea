# A7b acquired syntax + lexical event decoder (development)

Module: `Rust-Research/src/idea/a7b_decoder.rs`. Integrated via
`mod a7b_decoder;`, a per-Store `OnceCell<a7b_decoder::A7bSyntaxIndex>`,
`Store::a7b_decode(sentence)`, and `idea DB a7b-decode SENTENCE`.
The Store obtains already registered immutable EWT lexical and syntax
priors using `ewt_lexicon_lookup` and `syntax_patterns`; the latter exposes
actual pattern ordinals. The decoder adds a projected syntax index once per
Store. The actual learned Phase33 chart is invoked by
`Store::chart_parse_with_forms(sentence, &forms)` (existing read-only
verified chart cache). Runtime does not access the raw training file.

## Architecture / safety

- Lexical candidate lattice: exact source byte spans, actual EWT surface
  readings and case variants. Wrapper hypotheses are not silently expanded.
  An unseen capitalized alphabetic token may propose PROPN, not a confirmed
  name or identity. It becomes a local surface mention candidate only when
  a complete multi-document learned nominal + argument shape consumes it.
- Reusable EWT syntactic projections are induced from real stored
  `argument_shape` and `nominal_shape` patterns by retaining ordered side,
  relation, UPOS, VerbForm and aggregating unique source-document evidence.
  Require support from at least 2 documents; preserve original pattern
  ordinals. No syntactic subject=agent or object=theme mapping.
- Bounded contiguous nominal shapes match actual nominal POS and local
  child roles (determiner, case, modifier, compound/flat), as evidenced
  by learned records. Then a complete one-event syntax shape is required.
  A strict Phase33 pre-parse may constrain EWT root/nominal position search to actual graph anchor positions (not semantic role labels), avoiding unbounded ambiguity enumeration on known chart inputs; unseen names still require independent syntax licensing. Semantic arcs must come from the historical learned Phase33 chart;
  morphologically aligned event/nominal lemmas and participant/root
  positions must agree with at least one complete EWT match.
- Raw unseen-name hypotheses retain exact UTF-8 start/end offsets,
  possible UD relations, and explicit unresolved identity. Ambiguous
  grammatical alternatives are retained: e.g. active object may have
  both obj and obl proposals, but Phase33 event graph carries its own
  learned .theme arc. Name spelling does not establish coreference.
- The only result is a candidate linguistic graph; `asserted_world_fact`
  is false. No world-knowledge commitment. Discourse resolving actual
  identities is separate. Unknown, unsupported negation/scope,
  repeated ambiguous surface participant, or exhausted finite chart
  budget abstains, not a silent fallback. No open-English or semantic
  scope/reference claim.
- Support projection intentionally abstracts away non-VerbForm morphology
  (agreement not fully checked). Unrestricted argument attachment, multiword
  segmentation, pronoun resolution, complements, negatives, questions,
  coordination, and unlearned verb role frames are outside this bounded slice.

Actual source audit: after projection, active PROPN/nsubj + Fin VERB +
PROPN/obj supported by 3 documents, passive PROPN/nsubj:pass + Fin
AUX/aux:pass + Part VERB + PROPN/obl:agent by 2 documents. Bare PROPN
nominal supported by 408 documents, ADP case before PROPN by 238.
These counts are from actual EWT TRAIN annotation records, not evaluation.
Learned Phase33 `NP V NP` and `NP was V by NP` arcs supply role inversion.

## Actual exposed development probes (not held-out)

1. Néva helped Oril
2. Oril was helped by Néva
3. Télin helped Mivaro.
4. Mivaro was helped by Télin.
5. Oril helped Néva.
6. Néva was helped by Oril.
7. Néva flarbed Oril.
8. Néva Oril.
9. néva helped oril.
10. Néva helped Néva.
11. Néva did not help Oril.
12. A boy helped a dog. (preexisting exposed strict chart regression)

Names, literal words and sentences have been included in
`private/authored-exposure-delta.json.gz`: 37 normalized text hashes +
12 source IDs, SHA256
`6ce5b18c9812074d63b0ba3b00a7e5f775d6334a706d0c4a566cd4ac2e8d7dcd`.
Merge before freeze. No A6 held-out corpus or external development/test
corpus accessed. EWT data is the previously admitted TRAIN-only source.

## Commands

With the existing workspace Rust toolchain configured:

```bash
cd Rust-Research
cargo build --bin idea --offline --locked
cd ..
B=Rust-Research/target/debug/idea
D=Idea-app/v7b/idea.grafeo
"$B" "$D" a7b-decode 'Néva helped Oril'
"$B" "$D" a7b-decode 'Oril was helped by Néva'
# Smoke uses a disposable, closed byte copy of registered Store and sidecars.
export IDEA_A7B_DECODER_SMOKE_DB="$PWD/Idea-app/a7-staging/decoder/private/db-copy/idea.grafeo"
cd Rust-Research
cargo test --lib a7b_decoder::tests:: --offline --locked -- --nocapture
```

Actual cold CLI active/passive development probes returned the same learned
semantic arcs help .agent=Néva, help .theme=Oril and retained two compatible
EWT syntactic candidates each. Exact byte offsets preserved and name
hypotheses report `identity_resolved:false`, `global_named_entity_fact:false`.
The final real-prior unit smoke passed all 12 positive/abstention probe assertions in 10.54 s, including the common-noun strict chart regression. Nominal def markers and lemma anchors constrain actual EWT DET/Definite lexical evidence to reduce article/name ambiguity; final source SHA ef9c4f7c0dd0d22fbbd005304ac755fcd047efdf145c37d35f3a78ffc542e0b2. This is development smoke only. The real-prior unit requires the explicit
disposable DB environment variable; without it the test reports that the
integration fixture was not run. Root owns the separately frozen
independent gate, source registration and discourse integration.
