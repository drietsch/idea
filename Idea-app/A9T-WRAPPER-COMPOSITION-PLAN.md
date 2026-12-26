# A9t — acquire and verify wrapper/component composition

## Purpose and isolation

A9r composes independently supported complete-basic-star fragments, and A9s
quotients exactly equal typed lexical readings while preserving source evidence.
Neither architecture should silently turn an observed multiword/wrapper
alternative into an ordinary token. Wrapper paths need their own executable,
source-backed alignment and compatibility rules. A9t is a **prospective** design
for a distinct candidate; it does not change A9r/A9s source or thresholds.
No A9s probe result, new corpus, raw source row, benchmark label or actual
application run was consulted in preparing this design. It does not choose a
rule or target phrase based on already-exposed probes.

There are two separate acquisition questions:

1. How does an exact raw source span correspond to ordered syntactic components,
   including non-concatenative normalized component forms?
2. Which complete basic dependency stars are compatible over those components
   and their neighboring tokens? A wrapper alignment does not supply a
   dependency edge, and a dependency tree does not settle semantics.

## T1. Typed source observations and explicit alignment

After separately authorized source feasibility, acquire wrapper observations
from exact custodian-verified annotated TRAIN data. Pin artifact, license,
source version, original raw sentence/block and MWT/wrapper row digests,
component basic-token IDs, complete basic dependency annotation, source row
and independent document group. Verify original raw parent span and each
component's source annotation before constructing the typed record. Distinguish
original annotation from supplied structural interpretation. No source raw
text or potentially reversible private row content enters a public graph
snapshot without separate license review. No corpus reader in the runtime.

Proposed typed structures:

```text
WrapperObservation {
  source_receipt, document_group, wrapper_row_digest, annotation_digest,
  raw_sentence_digest, parent_span {start_byte,end_byte,surface_sha256},
  components: [BasicComponent {source_token_id,ordinal,annotated_form,
                              lemma,upos,xpos,feats}],
  complete_basic_tree_receipt,
  alignment_candidates: [AlignmentWitness], evidence_kind, revision
}
AlignmentWitness = ExactPartition {component_raw_byte_ranges}
                 | NormalizedComponents {parent_raw_span, ordered_edit_programs,
                                         component_output_digests,
                                         byte_ownership, inserted_output_markers}
```

`ExactPartition` is allowed only if original annotated forms concatenate to
the exact parent substring, in order, at valid UTF-8 scalar boundaries. Each
component owns an exact disjoint raw byte range; all parent bytes are covered.
Case-folding, apostrophe normalization, deleting punctuation and inserting
implied letters are not exact substring alignment.

For non-concatenative wrappers, keep ordered **virtual basic components** under
one shared raw parent span. Give every component a stable `(parent_span_id,
ordinal)` identity. A normalized component's form may not be a raw substring;
its proof must say so. Use a small typed string-edit DSL with exact input byte
ranges and outputs (`Copy`, `Delete`, `InsertLiteral`, `ReplaceLiteral` and
typed concatenation). Input-consuming operations partition the raw parent
bytes exactly once; insertions have an explicit zero-width source boundary
and a learned, evidence-pinned rule ID. Account for all whitespace/punctuation
and bytes, preserve original raw span, output forms and order. Never invent
per-component raw offsets for inserted/replaced letters. If exact source
annotation determines components but not a unique alignment, preserve all
admissible bounded alignments or return `unresolved_component_alignment`.
The source annotation supports a normalized syntactic component sequence,
not an independent claim about underlying human word meanings.

## T2. Acquire reusable alignment programs, not a supplied wrapper dictionary

Begin with literal source-attested exact wrapper analyses, retaining every
observed competing plain-token/MWT interpretation and weak observation. Learn
reusable alignment candidates from repeated typed observations across at least
two distinct `(artifact,document group)` sources, with explicit per-slot lexical
diversity for any generalized variable. Duplicate source row/group cannot
manufacture support. A literal mapping may be reused only for the exact raw
form and exact component class tuple observed; an unseen spelling needs an
acquired reusable program, not a guessed split.

Preregister a bounded transducer hypothesis grammar: typed string slices,
ordered copying, finite observed literal substitutions/insertions/deletions,
explicit component breaks, and feature guards supplied by exact source
annotations. Enumerate source-consistent programs; each observation's raw
bytes and complete ordered component forms/classes are the executable test.
Keep the full version space. A more compact program may determine an experiment
order but cannot override a compatible distinct alignment. Never treat edit
distance, token frequency or spelling resemblance as truth. Activation requires
a unique verified operational behavior in the declared finite domain and
independent-group support; distinct programs with same behavior may be
quotiented only after exhaustive exact domain equivalence proof, not semantic
equivalence. Out-of-domain input abstains. A new counterexample or correction
creates an append-only observation, revises the version space and invalidates
stale activation/proofs transitively. Exact historical replay remains available.

Distinguishing experiments should be source-backed: same raw parent form with
different annotated component classes, different raw forms sharing a candidate
program, alternative plain-token analyses, and complete annotations that
contradict a proposed boundary or normalized output. Absence of a wrapper in
incomplete data is not a negative label. An authored transducer controller may
exercise acquisition mechanics, but only actual verified TRAIN annotations
may support a source-language alignment claim. No claim that a program
learned human syntax merely because a supplied synthetic controller was fitted.

## T3. Learn compatible complete stars over basic components

Extend the separate fragment extraction source version to include verified
MWT--basic-token source trees. Preserve exact original basic-token ordering,
all dependency relations, root, incoming/outbound ports, full child multisets,
relative direction and adjacency. For MWT sentences, measure syntactic order
and adjacency on **ordered basic-component indices**, not raw-span adjacency.
Raw spans are a separate ownership layer: two components sharing a parent
span are not duplicate source tokens, nor are they overlapping independent
physical spans. Never allow two incompatible wrapper choices to share the
same parent occurrence. Unknown/empty/enhanced dependencies are not flattened
into a basic edge; refuse those source structures unless a later separately
designed learner explicitly models them.

Acquire exact reusable boundary contexts from complete observed stars rather
than lowering A9r's closure tests. Each fragment instance carries a typed
`BoundaryContract`:

```text
BoundaryContract {
  local_component_id, exact_shape, lexical_class_or_typed_slot,
  wrapper_context: Plain | ExactAligned {wrapper_program_id,ordinal,arity}
                        | Virtual {wrapper_program_id,ordinal,arity},
  incoming: Root | Consumed {internal_head,relation}
                 | Open {endpoint_shape,relation,direction,adjacent},
  outbound: multiset<ConsumedEdge | OpenPort>,
  observed_complete_basic_star, source_support_ids, protected_cues
}
```

For joins, require exact overlapping component identity, lexical-syntax class,
wrapper context and feature commitments, identical explicit head/relation,
and compatible complete star contracts. A source-open port is a constraint
to discharge on the final basic tree, not evidence authorizing a new edge.
Every root and directed edge still requires an internal fragment witness.
Compare exact omitted-child multiplicities and endpoint shapes/directions/
adjacency after subtracting consumed edges. No extra unobserved child is
implicitly optional. Preserve separate incompatible contexts even if they
share a relation/POS pair.

If exact contexts prove too sparse, learn **families of explicitly observed
complete star signatures** from repeated independent groups: typed slot
abstraction, exact distinct alternatives for child inventory, and repeated
compatible interfaces extracted from actually observed complete trees. A
separate context procedure may propose finite slot/multiplicity variation only
within an exhaustively enumerated, evidenced domain. For each admitted branch,
require exact complete-star positive evidence, including evidence of absence
when an attachment is not present. Do not infer arbitrary optional children,
unbounded recursion, arbitrary root or a Cartesian product of observed ports.
Each resulting tree still needs internally witnessed edges and a full
compatibility proof. If lack of compatible source support prevents composition,
report which boundary/port is missing and retain partial diagnostics. Acquire
new source evidence under a new candidate/version rather than relax closure
after seeing a held-out result.

## T4. Compose all paths and independently check the proof

Construct a raw wrapper lattice where every path is an exact partition of the
non-whitespace source into plain token spans or wrapper parent spans. A selected
parent expands to an ordered array of verified basic components. Each complete
candidate joins a particular full path plus a specific normalized component
alignment and exact syntax-class interpretation. Preserve all complete paths,
including weak source wrapper analyses; weak-only alternatives are diagnostic
and can prevent uniqueness. A wrapper whose alignment cannot be replayed is
an unresolved competing path, not permission to drop it. Distinct supported
alignments or trees compete; equivalence only by an exact proven syntactic
identity of the entire component/span mapping and tree, retaining all original
member receipts. No word-sense or semantic equivalence.

Use the existing finite composer pattern with path-local **basic-component**
indices, not raw-span indices, and independently checked `ComponentMap` leaves.
Keep source bytes, parent span, virtual/physical status, all member IDs,
alignment rule/version and source witnesses in the proof. A small independent
checker verifies raw byte ownership and UTF-8 boundaries, exact edit execution,
all normalized output forms/classes, all component memberships, root/edges,
complete-star contracts, no cycles/disconnects and explicit edge coverage.
Then independently enumerate all permitted wrapper/plain paths, alignments,
lexical classes and complete trees under frozen bounds and compare the exact
candidate/proof set. One verified derivation is not a verified uniqueness
claim. Checker exhaustion failure, omitted alternative, unknown alignment,
source mismatch or resource limit returns an explicit refusal. Read-only
proof replay checks current source, grammar, alignment, lexical and graph
version pins; changed source/history stales dependent proofs. Retain the
semantic/world flags false. This is not a scene interpretation pipeline.

Proposed API (new namespaces only):

* `wrapper_observe(inquiry_id, TypedWrapperObservation, explicit_persist)`:
  append caller-attested exact source observation with custodian receipt or
  explicitly separate authored teacher; immutable provenance/revision.
* `wrapper_status(inquiry_id)` / `wrapper_next(inquiry_id)`: surviving alignment
  programs, distinguishing source/operational experiment requirements, exact
  support and unresolved alternatives; no invented feedback.
* `wrapper_activate(inquiry_id, exact_history_pin)` and `wrapper_propose(raw)`:
  produce all typed exact physical/virtual component analyses (including
  weak/blocked), proof traces, domain/version and complete member references.
* `wrapper_verify(raw, receipt)` verifies exact current alignment and source
  membership; no public test-only source injection route.
* `wrapper_compose(raw, limits)` returns a proof-carrying complete candidate
  set or explicit abstention; `wrapper_compose_verify(raw, receipt)` is an
  independently implemented soundness/exhaustion checker. No caller-supplied
  semantic role or unverified component can enter executable composition.

Proposed preflight bounds: preserve actual upstream 1,024 UTF-8 bytes and full
raw provenance inventory; max 16 ordered basic components per complete path,
8 distinct syntax classes per component, max 4 ordered components per wrapper,
32 Unicode scalar values in parent span, max 128 normalized output bytes per
wrapper, max 4 literal edit operations in acquired program, max 16 alignments
per wrapper occurrence, and explicit complete path/fragment/solver budgets
at least as conservative as A9s (4,096 placed instances, 65,536 search trials,
128 trees, 4,096 total proof references, and a bounded catalogue scan). Charge
every alternative, rejected trial and member/port/byte-map proof reference.
Apply exact source receipt size and wall-clock/RSS bounds; no partial candidate
admission on any cap. These are prospective values requiring authored
feasibility and freeze *before* any independent input is revealed, not a claim
that the domain covers human contraction morphology.

## T5. Prospective gates and next research decision

1. **Authored mechanics**: direct concatenative alignment, non-concatenative
   edit/virtual alignment, Unicode multibyte boundary, repeated provenance,
   unknown/weak wrapper competing with complete plain parse, same raw form
   with two supported component analyses, missing component/edge, wrong
   ordinal, altered edit or source receipt, missing/extra child and duplicate
   port multiplicity, stale correction, cap exhaustion. Independent exhaustive
   small-domain oracle must reproduce complete candidate sets and proofs. No
   human-language competence credited to authored fixtures.
2. **TRAIN source acquisition**: separately approved pinned source extraction
   by source custodian, preregistered MWT eligibility and complete basic-star
   projection recipe before inspecting relevant new rows. Report counts for
   exact vs normalized alignments, independent document groups, reusable vs
   unresolved rules, competing programs and reusable complete-star interfaces.
   Freeze all exposures, provenance and source versions. If no reusable
   alignment/context basis exists, preserve that negative result. Do not
   hand-author a missing program tailored to an exposed application probe.
3. **Independent evaluation**: freeze binary, source catalogue, grammar,
   alignment rules, lexical prior, checker, bounds, split/exposure ledger and
   scorer before raw test access. Independent evaluator screens documents,
   normalized text, wrapper construction/lemma lineages and complete topology
   against all development exposures. Candidate sees raw text only; reference
   component order/forms, exact-vs-virtual alignment and basic dependency tree
   remain hidden until every fixed case completes. Distinguish unseen document,
   lexical combination, wrapper form/program application and full topology;
   if feasibility cannot provide a genuinely unseen population, gate is not
   available. No substitute authored pass, no replacement of refused rows,
   no partial score or post-hoc tuning.
4. Report exact component sequence and alignment (including byte/virtual
   identity) accuracy, all-case exact full tree, conditional precision,
   coverage, independently verified proof/exhaustion rate and all ambiguity/
   safety refusal controls. Compare A9s unchanged on exactly the same raw
   population. Preregister minimum sample, accuracy/coverage and gain gates
   through label-blind feasibility before independent data/gold access; aim
   for at least 95% admitted exact precision, meaningful all-case improvement
   over A9s, 100% independent proof validity and 100% unsafe-control refusals.
   Report missing data/coverage frankly rather than confuse syntactic closure
   with unrestricted English understanding.

Successful wrapper composition remains only a syntax mechanism. Executable
meaning, world grounding, scope, negation, reference and human operator
interpretation must be separately acquired and verified from grounded evidence
and counterexamples. A9t neither changes those gates nor authorizes autonomous
Rust coding before independently demonstrated English competence.
