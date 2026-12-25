# A9j exact structured-scene bridge — source-only development

## Scope and separation

`Rust-Research/src/idea/a9_structured_scene.rs` contains **no dataset reader**,
no answer parameter in candidate/world selection, no target quantifier-to-program
table, and no corpus example. It supports a prospective narrow declared NLVR
scene contract only, not unconstrained scene-language reasoning or visual
perception. It has not observed any new human training judgment. CLEVR-Humans
polar syntax is outside this first implementation; its mode explicitly abstains.

The operator spellings considered for syntax are `every`, `each`, `all`,
`some`, and `no` with an observed DET reading. Their meanings are opaque
to the bridge. Two supplied layouts compete for a complete exact-token parse:

* `DET box(es) [finite contain/have] a(n) [color?] shape(singular)` —
  a box-universe candidate, with a **supplied** box-local existential article
  interpretation, and no operator-program interpretation.
* `DET [color?] shape [finite be] color` — complete scene-object universe,
  candidate restrictor and predicate attributes, no quantifier program.

Roles must be licensed by actual EWT TRAIN reusable lexical reading support
and exact local dependency shape receipts (DET, amod, nsubj, obj/cop, ordered
before/after, projected UPOS, noun Number, VerbForm). Each shape individually
needs >=2 observed documents; this is compositional syntactic evidence, **not**
an attested complete scene-language sentence or joint parse proof. Full original
lexical readings/support hashes and every token span are retained in the
ephemeral proposal; no unsupported token can disappear. Trust candidate evidence
only, not resolved senses. A fixed layout is an explicit supplied hypothesis,
not learned grammar. Unsupported attachment, pronouns, negation, question
syntax, counts, unknown words/senses and multiple surviving candidates withhold
scene projection. Even a unique surviving bounded candidate may be wrong in
unrestricted English and requires separate explicit attestation.

The local surface-to-field mapping is supplied: exact circle/square/triangle
kind, color black/Black, yellow/Yellow, blue/#0099ff. The latter mapping and
the corresponding structured-representation field names/sizes appear in the
historical **source code** `Rust-Research/src/bin/phase41_grammar.rs`; we do not
import its semantic program, normalization, answer decisions or templates.
Coordinates and size are only validated against the declared source range and
preserved in the scene hash; no size, region, touch or geometry predicate is
inferred. The source contract needs independent review against actual source
documentation and an independent interpretation/membership attestation
before any feedback. Object attributes and box containment are supplied scene
observations; whether a human intended this reading remains unverified.

## API

* `idea DB structured-scene-propose SENTENCE nlvr_v1` returns the exact
  `idea-grounded-operator-proposals-v1` envelope and goc/gop content IDs.
  `semantic_contract_supplied:false` refers **only to the outer target
  quantifier**; the local membership contract in ephemeral `projection` is
  explicitly supplied and is not learned. No semantic family or candidate is
  automatically selected. No scene or label is passed here.
* `idea DB structured-scene-project REQUEST_JSON` takes only
  `{sentence,source:"nlvr_v1",candidate_id,structured_rep}`. Unknown fields,
  including any `label`, `gold` or `judgment`, fail deserialization. It replays
  exact source-backed proposal selection first, requiring one surviving
  candidate with exact ID. Then it validates the whole scene (three boxes,
  complete known object fields, stable local box/index IDs). It either emits
  `conditional_complete_membership_requires_attestation` with world and
  source/scene/projection hashes or abstains. Box universe always has the
  complete three boxes; object universe is **all** objects across the three
  boxes, and only size 1–4 is admitted. No truncation or arbitrary subset.
  Two distinct implementations (direct iteration and attribute intersections)
  must agree on every membership; this verifies local contract execution, not
  the human reading or source truth. The request interface assumes caller has
  verified the completeness/source of `structured_rep`; no self-authentication.
* `structured-scene-link REQUEST_JSON` persists a restricted, content-addressed
  scene link only with explicit permission. Request fields are `project_request`,
  `projection_receipt`, `grounded_request`, `grounded_receipt`,
  `source_provenance:{source_id,source_artifact_sha256,source_license_sha256,
  row_id_sha256,group_id_sha256,annotation_sha256}`, `persist_attested_link:true`.
  Exact prior scene projection, registered source-backed candidate, normalized
  world and stored grounded evidence are all replayed. A human-source declaration
  must identify the one historical Cornell NLVR train collection
  `cornell-nlvr-v1-train`, exact historical SHA `4232e234aa1a9765206c578e60b370230d9ec07517a2b0d8973acc0176c399e2`,
  and preserved original data-license documentation SHA
  `2cf54308df8230bd3e9f61c479416445c4775f26dd751906a29f0de170a95adf`.
  Author controls cannot claim those source identifiers. The link stores hashes
  only and typed IDs (no raw sentence, scene, row, rater, label or text). It rejects
  unpersisted/mismatched receipts, one measurement with different scene links,
  or a single source row silently changing exact scene or reading. Exact
  duplicate row measurements cannot create new provenance links unless they
  are an explicit latest-linked-grounded-measurement correction, with fixed
  collection/group/scene/reading. A detached ordinary grounded measurement
  must not be consumed as scene learning: the caller must require this linked
  receipt before applying procedural observations.
* `structured-scene-verify-link REQUEST_JSON RECEIPT_JSON` replays the original
  exact link and stored record (read-only). Verification does not authenticate
  caller's source/label identity, guarantee that the custodian did not see the
  label, certify linguistic truth, or activate a binding.

Integration: existing grounded-operator prepare/record replays this exact
candidate by ID (not change existing copular candidates or substitute a
paraphrase); independently attest the *same* exact raw reading, source scene
and complete world. Base grounded records hash candidate and world; the new
scene link immutably binds exact scene-projection receipt and declared source
provenance. Do not treat exact receipt replay as independent linguistic truth.
Keep the human source one collection, not one source per row/rater. Single-source
binding remains withheld. Passive corpus measurements must use existing
challenge path, not fake a generated active experiment.

## Authored tests and exposure

Unit tests use invented tiny lexical/dependency receipts; real registered-prior
smoke is separate. Authored string: `Every box contains a blue circle.`. Scene
controls use known fields with boxes containing blue/black circles, blue square,
yellow square, empty boxes, an invalid red color and an out-of-domain 5-object
scene. The direct/independent set projection comparisons do not supply a human
answer. The deterministic full object-domain projection control restricts yellow
squares and scopes blue objects, two potentially disjoint sets. No corpus row,
sentence, group ID, geometric scene or human label was fetched or read.

See `Idea-app/A9J-EXPOSED-TRAIN-FALLBACK-PROTOCOL.md` for the separate future
root-authorized exact train intake and pre-label freeze. Train acquisition
requires license and SHA receipt verification, split and row counts, full
eligibility/rejection accounting, selection without labels, independent role and
membership attestation, and source-linked old gate immutability. Do not claim
novel evaluation or English improvement from previously exposed train.
