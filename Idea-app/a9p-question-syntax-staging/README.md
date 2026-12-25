# A9p bounded count-question syntax candidate

This read-only Rust Store module is separate from the A9n existential
statement and true/false acquisition route. It does not interpret numerals,
parse an answer token, use an answer dictionary, inspect a scene, or accept
a label. The outer cardinality question interface and literal CLEVR-style
restrictor membership are explicitly supplied contracts. They are **not**
claims that IDEA understands the question, synonyms, or whole-scene scope
from human observation.

## Exact candidate interface

`Store::nat_count_question_syntax_propose(&self, question:&str) -> Res<Value>`.
CLI: `idea DB nat-count-question-syntax-propose QUESTION`.
Stdio: `{"op":"nat-count-question-syntax-propose","question":QUESTION}`.
The separate projector is responsible for a new explicit source/scope/scene
attestation; this route never projects a count or accepts an answer.

- Outer schema `idea-a9p-count-question-syntax-proposals-v1`. Every result
  has `answer:null`, `numeric_value_assigned:false`,
  `answer_token_parse:false`, `label_seen:false`,
  `human_semantics_acquired:false`, `world_commitment:false`, and
  `query_kind_supplied_not_grounded:true`.
- Only a uniquely supported bounded layout without a supported locative
  rival gives `syntax_candidates_require_attestation`. It still has
  `selected_candidate:null` and requires explicit candidate selection.
  Other outcomes distinguish unsupported token/layout/contract/dependency
  evidence, supported alternatives, and resource limits.
- Candidate `candidate_id = natq-<SHA256 canonical projection JSON>`,
  `construction_id = natq-scope-<SHA256 canonical construction JSON>`.
  The exact operator span "How many" (including the original intervening
  whitespace) is opaque; its SHA is not a numeric value. The separate
  construction family does not alias A9n existential statement IDs.
- Projection: exact raw `source_sha256`, conditional `scope:whole_scene`,
  `scope_requires_attestation:true`, exact UTF-8 byte role/token spans,
  lexical reading provenance, matching acquired dependency patterns and
  support digests, `joint_parse_verified:false`,
  `whole_scope_independently_verified:false`.
- Contract `clevr_literal_shape_color_v1`:
  `restrictor_attributes` is a shape atom
  `{kind:"shape",value:"cube"|"sphere"|"cylinder"}` and optional
  `{kind:"color",value:"gray"|"red"|"blue"|"green"|"brown"|"purple"|"cyan"|"yellow"}`.
  Under an explicitly attested complete scene only, the generic supplied
  all-present-objects candidates for lemmas `object`, `thing`, `item`
  have no shape atom (empty list, or the one literal color atom).
  This is **not** global synonymy or equivalence of these English words.
  The exact selected lemma and `generic_all_present_objects_contract`
  are preserved. No fallback from dictionary or hardcoded spelling:
  every role's exact lexical form/observed case variant must have at least
  two EWT TRAIN documents supporting its exact lemma/UPOS/XPOS/features.
  Unsupported literals never produce a scene candidate.

## Bounded grammar and acquisition evidence

The supplied layout is "How many [optional single color adjective]
[plural literal shape/generic noun] are there?" with reusable exact
question-mark punctuation. It requires the reusable EWT interrogative
ADV/WRB reading for how, ADJ/JJ (or separately supported DET/PDT) many,
plural NOUN/NNS, finite third-person plural present be, and the EX PRON
reading of there. The locally hypothesized dependency edges are how →
many (advmod), many → noun (amod/det), optional color → noun (amod),
and the existential VERB or nominal-copular argument shape. Each relevant
head and its ordered dependency relation/side/morphological child classes
must have exact acquired EWT support from at least two source documents.
Joint full-sentence parse is not established by local patterns.

Lexical-only refusals do not need to open/clone the large dependency prior; any emitted candidate still requires the actual cold-verified acquired syntax source. No selecting highest count or semantic score. Reusable alternatives,
below-threshold lexical readings, below-threshold wrapper paths and
competing merged spans remain explicit; reusable disjoint scope alternatives
block admission. A locative reading of there with actual dependency
support is a competing candidate, not coerced into an existential.
Exact lexical form gaps cause abstention; no morphology extrapolation,
novel-name heuristic, WordNet semantic fallback, or manually assigned
numeric result. Diagnostics can check dependency shapes for a reusable
noun outside the supplied scene contract but cannot emit a world
candidate for that noun.

The interface is deliberately narrow: no relative clauses, spatial
relations, comparatives, multiple modifiers, coordination, ellipsis,
unresolved box/subscene scope, or missing question mark. The raw text
remains in the response's exact spans but is never appended as a world
fact. Actual Store lexical/syntax priors are cold-verified and read-only.

## Initial actual lexical-prior probe (authored only)

Using the previous exact frozen Rust binary and registered EWT priors,
the following authored input forms have the indicated lexical support:

- "How many red cubes are there?": no exact or observed case-variant
  reading for `cubes`.
- "How many objects are there?": only a one-document **verb** reading
  object/VBZ for `objects`, no supported plural noun reading.
- "How many blue spheres are there?": one-document sphere/NNS.
- "How many green cylinders are there?": one-document cylinder/NNS.
- "How many red circles are there?": circle/NNS in five documents;
  outside this CLEVR literal membership contract.
- "How many books are there?": book/NNS in six documents; outside
  the literal membership contract.

The question operators and other words have acquired readings, but
these facts cannot repair missing restrictor evidence. This is a genuine
coverage limitation of the registered exact lexical prior, not a reason
to relax admission after observing outcomes. Generic all-present-object
probes with things/items were explicitly approved as authored diagnostics;
no corpus or human labels were accessed. Actual full candidate smoke and
native tests will be reported separately when run. Synthetic native
fixtures test the adapter's mechanics, not acquired source support.


Run the actual authored application smoke on an isolated v7l development
copy with registered EWT priors:

```sh
python3 Idea-app/a9p-question-syntax-staging/smoke_authored.py   PATH_TO_IDEA PATH_TO_DISPOSABLE_DB PATH_TO_PRIVATE_OUTPUT
```

This tests the CLI/stdio response boundary, preserves exact result receipts,
independently checks byte spans and canonical candidate/construction
hashes, and compares logical audit plus every non-lock file before and
after read-only execution. Its sole question list is
`exposed-authored-probes.json`. All native synthetic unit fixtures and
this authored smoke are excluded from future independent source gates.

## Actual final application result

Exact integrated Rust binary:
`7624559b424615798c1529a8d98cf4e0d0d90716140fe6a0467e86dd208504f2`.

The read-only actual CLI/stdio smoke completed all 13 authored questions:
**0 uniquely admitted; 13 explicitly withheld**. No scene, answer or human
label was supplied. Exact UTF-8 token spans and all result non-commitment
flags passed, the logical graph audit remained identical at 5,703 records
and all 16 non-lock database/companion files were byte-identical across the
cold-per-request read-only calls.

| Refusal reason | Authored probes |
| --- | ---: |
| No reusable exact lexical reading | 5 |
| Missing reusable dependency support | 4 |
| Outside supplied literal restrictor contract | 2 |
| Unsupported question scope or token shape | 2 |

The four generic things/items questions, including the blue/red modifiers,
had reusable plural noun lexical evidence: thing/NNS in 57 exact-form
documents (plus an observed case variant with two documents), item/NNS in
18 documents. Each had four hypothesized layouts within the literal
contract. The current registered syntax artifact nevertheless lacked
exact reusable support for ADJ head with ADV `advmod` before it (the
how → many group), the verbal `nsubj`-before/`expl`-after existential
shape, and the nominal copular `cop`/`expl`-after shape. The exact
locative verbal `nsubj`-before/`advmod`-after shape occurred only in
one source document (pattern ordinal 3777), below the fixed threshold.
The nominal modifiers alone cannot license these missing dependencies.
The books/circles lexical controls also remain outside the supplied CLEVR
literal contract. The original missing shape-form lexical support is
unchanged.

The focused synthetic native unit tests passed on the actual compiled
application library: exact Unicode byte spans and digest replay,
generic-object supplied contract with missing lexical refusal, missing and
one-document dependency refusal, supported locative rival abstention,
scope/punctuation/wrapper alternatives. The synthetic dependency receipts
are fixtures, not acquired source support. The actual CLI results above
are the registered-prior measurement; they are not a benchmark or human
language understanding result.

## Prospective gap remediation (not applied here)

A separate acquisition stage should extend the *registered evidence*,
rather than reduce the threshold on these authored diagnostics. It should
revisit the already exposed, eligible EWT TRAIN annotations to induce
interrogative modifier and inversion dependency constructions with exact
source provenance; the missing patterns above are absent from this
registered derived artifact, not proof that the original training source
contains no relevant examples. Likewise, source-backed inflection and
lexical form induction or additional licensed human noun-form evidence
should be developed prospectively, retaining derived-vs-observed
distinctions. Do not insert CLEVR shape words or parse an answer as a
substitute for missing lexical/grammar evidence. Freeze the resulting
acquisition mechanism and evaluate new source examples separately before
claiming expanded coverage. No relaxation, new corpus, or source labels
were used for this phase.

The shared exact native executable
`7ef40517c0e1bc0648d412adc107d7e9e270a3d8267682cd0980b1dc46c6f35d`
reported all five module test names passing. Four are focused synthetic
assertion tests. The optional registered-DB diagnostic was not separately
rerun with its environment variable; the actual registered-prior CLI
smoke above independently exercised the real public route, preserved
all 13 complete receipts, and performed the cold logical/physical audit.
