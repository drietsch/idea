# A9q learned bounded question grammar inquiry

New Rust module `Rust-Research/src/idea/a9q_question_grammar.rs`. It learns exact
interrogative construction templates from explicitly supplied typed syntax
observations, not a hardcoded universal how-many layout. The grammar's question
mode `count` is the declared research scope, not an inferred human intent.
No observed or predicted physical world, numeral value, comparator, answer,
truth label or learned semantic membership is part of grammar acquisition.

## Explicit teaching modes and source receipts

`authored_teaching` receives invented explicitly annotated parse examples from
an authored teacher. It has no human syntax claim. `prior_backed_teaching`
receives caller-attested exact previously exposed official EWT r2.18 **TRAIN**
annotation packets, source identifier `ud-english-ewt-r2.18-train`, source kind
`caller_attested_ewt_train_syntax_annotation`, pinned TRAIN file SHA-256
`d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143`, license
SHA-256 `b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7`.
An external source custodian independently verifies original TRAIN row, text,
annotation, spans, source block/source receipt and distinct document group;
runtime verifies exact digest fields, typed complete tree and source pins,
but cannot authenticate original raw source from opaque receipts alone. It
**does not require the old derived EWT dependency prior to already contain
the new annotated relation or full topology**. That would make learning the
missing grammar circular. These two source modes are separate inquiries;
authored examples cannot borrow reserved EWT or NLVR source/artifact/license
pins. No direct corpus reader is present.

## Learned layout mechanism

An observation is a complete UTF-8 sentence, typed lexical spans and every
dependency edge (one root, exactly one directed parent/relation per non-root
token, connected acyclic tree), supplied role per token, explicit scope and
visibility/negation/reference flags, and exact source provenance. Every span's
surface bytes must match its source range, with only whitespace in gaps. Root
may be nominal or verbal. Required at least one annotated operator token,
exactly one generic NOUN `restrictor_head`, optional one ADJ
`attribute_modifier` whose annotation edge is `amod` to that noun; no count noun
is assigned a scene meaning. Operator order/lexical identity, token count,
role order, full classes/morphology, dependency topology, scope flags and
protected roles are preserved exactly. Raw operator tokens and all other fixed
roles are literal hashed anchors, regardless of spelling. No code hardcodes
their lexical order or requires a specific “how many” sequence.

From each active source observation, derive all literal/abstract variants of at
most two allowed typed slots: `noun_slot` abstracts only the lexical identity of
the annotated generic NOUN head; `attribute_slot` only the annotated ADJ modifier.
The slot retains its exact lexical class, role position and dependency edges.
This syntax abstraction does not imply either slot denotes a literal shape or
color: separate source-backed lexicon/membership bridge required. A layout is
reusable only with ≥2 distinct `(artifact_sha256,group_sha256)` source groups;
each abstracted slot additionally needs ≥2 distinct observed lemma digests
across those groups. Literal-only layouts require the same independent group
threshold, though no lexical-slot diversity. Equal templates merge exact
support; all distinct candidates are retained, no weight, rank or frequency
preference. Different reusable or provisional source-supported interpretations
of the same raw input force ambiguity instead of an arbitrary first result.

Separate `status.reusable_local_fragments` diagnostics learn local dependency
edges directly from active recorded complete typed trees: exact relation,
relative side, head/child role/class and literal or generic noun/ADJ slots.
They require the same two independent source groups and per-slot lemma
diversity, with their own content IDs and support digests. A source may supply
reusable operator/nominal edges while no complete topology is reusable. These
local fragments are **not used to synthesize or authorize a full layout**, do
not resolve scope and do not manufacture a sentence-level candidate from
separately supported edges. The root-owned aggregate local EWT pattern registry
from its larger separate source scan is a distinct source evidence mechanism.

Exact append-only observations store raw sentence SHA, byte lengths and span
offset/digests, lexical lemma digests, class/morphology, role/edge tree,
source receipt digests and historical chain. For prior-backed source, no raw
sentence, surface lexeme or lemma is persisted. Authored mode retains explicitly
taught lemma strings as lexical teaching (not human source content) to allow
raw reapplication on isolated empty graph. A new measurement cannot relabel a
previous document group/source row to count twice. Explicit correction must
supersede the current active observation with identical source identity, row,
group and source sentence; official EWT raw annotation SHA is fixed. Revision
creates an immutable linked observation; all layouts and grammar version SHA
recompute from active evidence. Conflicting active parse annotations for the
same exact sentence force refusal; a previously valid proposal receipt becomes
stale after any history change. Historical original observation receipt replay
with the exact historical teaching remains available.

## Scope and lexical contract

Role vocabulary: `operator`, `restrictor_head`, `attribute_modifier`,
`predicate`, `auxiliary`, `expletive`, `punctuation`, `literal_syntactic`,
protected `scope_marker`, `location`, `visibility`, `negation`, `reference`,
`other`. Scope is explicitly `whole_scene`, `box_relative`, `unresolved` or
`other`; visibility, negation, reference each `none`, `explicit`, `unresolved`.
All tokens are covered, no suffix dropped. Protected flags/roles, dependent
clause/locative/negation/reference scope cues and conservative scope-bearing
lexical/syntax guards prevent a broad whole-scene candidate. These guards are
explicit supplied refusal constraints, not learned semantic meaning, and the
grammar topology is still learned from annotations. Protected layouts remain
available as blocked syntax alternatives, not silently discarded or mapped into
whole-scene questions. Generic noun/ADJ slots are not scene attributes. A
separate bridge must verify lexical type, literal scene field contract, scope,
visibility, negation and reference before any count projection. EWT source
annotations generally have `scope:"unresolved"` and cannot authenticate scene
scope; the source syntax may be learned while executable interpretation is
withheld. Even an authored safe whole-scene candidate requires external scope
attestation; no world commitment.

Raw proposal in authored mode uses exact taught surface/lemma/class lexical
readings, no unknown noun guess. Prior-backed proposal uses actual reusable
registered EWT lexical/morphology reading candidates, exact source spans and
wrapper guards; newly acquired tree layouts do not rely on old dependency
patterns. One-document wrapper paths remain unadmitted alternatives; reusable
competing wrappers or merged-token ambiguity block lexical proposal. The
internal `question_grammar_propose_with_lexical_lattice` accepts a separate
read-only verified morphology composition bridge's candidate lattice, validates
exact spans/classes and applies only learned templates, marking its upstream
lexical evidence as **conditional** in this module. The bridge independently
replays the actual source/morphology receipts and exact complete composition;
no standalone caller-supplied human lexical or scope bypass.

## Exact API contract

* `question_grammar_start(id,{mode:"authored_teaching"|"prior_backed_teaching",persist_inquiry:true})`.
* `question_grammar_observe(id,{observation_id,sentence,tokens:[{start_byte,end_byte,surface,lemma,upos,xpos,feats,role}],edges:[{child,head:null|index,relation}],scope,visibility,negation,reference,source:{source_id,source_kind,artifact_sha256,license_sha256,row_sha256,group_sha256,annotation_sha256,source_receipt_sha256,typed_parse_attested:true},persist_observation:true[,supersedes_observation_id]})` returns the **plain immutable observation receipt**, including record key, observation/history/parse/sentence digests.
* `question_grammar_status(id)` exposes derived competing layouts, exact support
  groups and lemma-diversity counts, reusable flags, conflicts and current grammar
  history/version fingerprints, plus separate reusable local-fragment diagnostics
  and their digest, not raw source sentences.
* `question_grammar_propose(id,sentence)` returns
  `idea-a9q-question-grammar-proposal-v1`, exact source/history/grammar digests,
  `syntax_candidate_requires_attestation` only unique reusable safe syntax;
  other cases explicit abstention (including protected/ambiguous/insufficient
  evidence). Candidates contain exact typed raw token spans/classes/readings,
  edges/role order, generic slot bindings, supporting/reusable layout IDs,
  blocked alternatives, SHA-pinned candidate core and proposal digest. No
  semantic membership, numeric value, program selection, human claim or world
  commitment. A unique source-level syntax candidate with unresolved scope is
  retained blocked and does not become an executable count question.
* `question_grammar_replay(id,{kind:"observation",observation:<exact original>},receipt)`
  replays historical immutable source teaching; `question_grammar_replay(id,{kind:"proposal",sentence},receipt)`
  exact current read-only learned proposal replay; stale, altered, or mismatched
  receipt refused. Caller-authored source receipt digest binds source provenance
  without pretending to independently authenticate its external raw archive.

Limits: maximum24 tokens,2048 raw UTF-8 bytes,128KiB request,36 distinct source
groups,96 immutable observations including corrections, at most2 slots and512
considered lexical/layout combinations. On resource limit, abstain without
retaining truncated favored candidates. No weights or ordered corpus label score.

## Authored development controls

Two exact typed invented parses `How many blue circles are there?` and
`How many yellow triangles are there?`, same observed topology, distinct source
groups and both slot lemma values. Recombination `How many blue triangles are
there?` should uniquely use the doubly abstracted template (literal operator
and exact role/dependency order). One teaching observation cannot license a
reusable layout. Unknown lexical words, explicit box suffix, visibility and
negation are withheld. Additional generic authored noun/ADJ examples `How many
careful people are there?` and `How many old trains are there?`, recombined
`How many careful trains are there?`, explicitly unresolved scope: syntax may
reuse, but executable whole-scene interpretation remains blocked. Tests also
cover conflicting source annotations and immutable correction, group laundering,
reserved source pins, malformed tree/span and extra label field rejection,
historical/current cold exact replay and conditional external lexical candidate
application (`How many green cubes are there?`, generic syntax without asserted
scene membership). Separate invented short nominal-root `How many yellow
triangles?` versus the full first authored tree tests genuinely reusable local
fragments while **zero** complete layouts reuse; recombination still abstains
rather than stitching edges into a guessed interrogative tree.

The independent source custodian separately reported aggregate availability of
actual previously exposed EWT TRAIN annotated interrogative examples: three
eligible typed packets in three distinct documents and three distinct full
topologies, zero complete-template two-document reuse under that exact filter.
No raw case text from that scan was accessed by this implementation task. Any
runtime actual-source learning is a separate root-authorized development result;
do not combine it with authored teaching or call it independent evaluation.
