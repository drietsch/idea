# A9u prospective: exact finite operational behavior classes for scope attention

**Plan only, written before candidate implementation or evaluation.** A9t's
actual A8-backed controller retains the complete finite typed program version
space, but allocates tests by program count. This can overweight behaviorally
identical alternatives (notably constant numeric predicates attached to
different selectors). A9u should change only the allocation unit; it must not
merge evidence, choose a semantic scope, introduce weights, or turn the
finite domain into a claim of English competence. Preserve the A9t candidate,
its actual authored development results and local routes as comparators.

## Fixed mathematical domain and catalogue

Reuse the earlier R5 domain, not an observed-output-tuned partition. For each
of the at most four present literal-matching objects, define exactly three
independently witnessed bits: membership in the uniquely referenced box,
membership in the uniquely referenced group, and visibility. Cell index is
`4 * in_box + 2 * in_group + visible`. The finite domain consists of all
8-tuples of nonnegative integer cell counts with sum at most four. The
preregistered denominator is `C(12,8) = 495`. Nonmatching objects contribute
nothing to any selector, but their existence and literal fields must still
pass the A8 readiness protocol and the **four-present-object** bound.

The existing six exact selector bodies are whole/box/group × exists/visible.
For a vector `c`, each count is the sum of cells satisfying the corresponding
area and visibility bit predicates. Retain all six count programs. For joint
Boolean mode retain all 78 typed programs (six selectors × the earlier 13
distinct numerical truth tables on inputs 0..4, including constant false and
true). Do not use any other counts or silently treat an incomplete referent
as empty. Keep the exact existing numerical catalogue ordering and ASTs.

Prospective mathematical gates (not test results yet):

- 495 distinct vectors in canonical lexicographic order, generated completely.
- 6 count candidates × 495 = 2,970 exact executions.
- 78 joint Boolean candidates × 495 = 38,610 exact executions.
- Exactly six count behavior classes. Exactly 68 joint Boolean behavior
  classes: two constant-response classes of size six and 66 singleton
  classes. Thus 78 original programs remain; no program is discarded.
- Any deviation requires a separately recorded diagnosis, not tuning to a
  scene or changing the preregistered domain.

For each exact program ID (SHA256 of a canonical typed selector+numeric AST
record with domain version), compute its ordered vector of 495 typed
responses. Equality is exact typed vector equality, not approximate similarity
or merely a hash match. A behavior class ID binds the domain and exact
signature; hash collisions are detected by full vectors. A class record
contains its entire sorted original program-ID set. A certificate carries
domain enumeration/version SHA, catalogue SHA, all program/signature pairs
and class membership, complete source partition, and independent verification
result. A separate verifier reconstructs 495 vectors using an independent
enumeration (all nondecreasing multisets of cell indices of lengths 0..4,
histogram conversion), checks numeric truth tables as finite truth sets
instead of invoking the producer's interpreter, computes count by a separate
element-wise count implementation, and reconstructs the complete equivalence
partition. Check exact member sets and pairwise sameness iff signatures equal,
not only producer counts/digests. No production trust in caller-provided
classes or certificates.

## Current A8 evidence adapter

Acquire candidate scene vectors from exact current A9s neutral projection
receipts. Accept only actual Store-replayed observation/source/artifact
records, no raw question, target scope, candidate answer, or scope
interpretation from the caller. Reconstruct the eight cell partitions
from exact matching identity sets, unique complete box and group membership,
and complete visibility. Independently validate the partition: disjoint cell
member sets whose union equals the literal matching set; all present object
IDs accounted for by matching/nonmatching sets, no unknown literal or
existence; six count marginals agree with A9s conditional candidate count
projection. The projection readiness flags are not a teacher label and
cannot resolve semantic scope. Require complete evidence for all six
candidate scopes during acquisition (including selected box/group reference
uniqueness). A8 contradiction, ambiguous referent, missing grouping/visibility,
stale scene receipt, or >4 present objects must refuse acquisition without
pruning programs or promoting partial facts.

Keep the separate A9t teacher ledger. Recompute the exact current scene
request/receipt/revision binding, event identity, observation/artifact bytes,
registered source and active observation ordinals. Retain all explicit
observations, supersession events and conflicting labels; correction must be
same-source/same-event and explicit, with changed artifact identity. A
scene correction can invalidate its previously bound teacher receipt; never
silently rebind it. Declared source groups must remain distinct across
acquisition and prospective pool cases; duplicate upstream artifact/row
identity across cases should separately refuse even if a different group
hash is asserted. Distinct groups are a conditional provenance guard,
not independent source authentication. Duplicate same-design measurements
do not inflate design support. Two incompatible labels to the same exact
cell vector (even different declared groups) contradict every deterministic
program in this finite domain; report contradiction and block activation.
Unknown/refuted response occurrence does not become false, and incomplete or
conflicting responses do not eliminate programs. Preserve unknown groups,
block activation until resolved by current explicit evidence.

## Version space, selection, and policy

Eliminate raw programs only when a fully grounded current teacher answer
contradicts their exact prediction on that scene. Keep original program IDs
and evidence of each elimination. Project the surviving raw set into the
verified behavior partition; include each nonempty class once for selection.
Equivalence guarantees a response at each finite scene for every retained
member; verify this by signature index lookup and independent count replay.

For each eligible **actual stored** prospective scene, form response buckets
of distinct surviving class IDs. Report class membership and raw program
counts distinctly. The exact allocation objective is
`number_of_surviving_classes - max_response_bucket_class_count`, not
raw program count, frequency, likelihood, reward weights, or tie breaking
by an unverified label. Exclude cases with any current teacher response
occurrence (positive or negative) without reading unrequested response
payloads in the pool. Conservatively exclude overlapping declared groups and
repeated acquisition design identities from new support counting. Use stable
canonical scene request SHA ascending as final tie-break, predeclare all
ordering and corroboration priorities. After unique raw program remains,
preserve A9t's existing missing-zero then new-answer then missing-third-design
corroboration priority and minimum three distinct six-count vectors in
distinct groups, at least two distinct known responses and observed zero for
the surviving raw program. No relaxation to get a positive. A single surviving
behavior class containing multiple incompatible selector/AST identities is
**not** a unique scope policy: report bounded extensional agreement with
the complete alternatives and keep activation blocked. It can expose the
exact finite class proof without assigning a semantic scope. Do not select
an arbitrary representative as the learned definition.

When a unique conditional finite program legitimately activates, application
may use its own complete A8 candidate evidence as A9t does, subject to the same
bound and literal/source-kind contract. Every result explicitly marks external
authenticity, source completeness, human semantics, semantic scope binding,
and world commitment false. Exact cold replay compares the full recomputed
receipt against current scene and teacher revisions; stale/tampered claims
refuse. No automatic semantic policy graph mutation.

## Concrete local interface and gates

Propose a new Rust module, preserving old A9t source and CLI. Pure bounded
producer/verifier helpers:

- `scope_behavior_catalog(mode)` returns typed catalogue/domain/certificate
  (no caller-supplied weights, programs, or equivalence classes).
- `verify_scope_behavior_catalog(receipt)` independently reconstructs exact
  finite domain, catalogue and partition.
- `project_exact_cells(scene_request)` is an internal Store method returning
  conditional cell identity sets and exact counts+current receipt digest.
- `scope_behavior_controller_run(request)` uses the A9t opaque construction,
  mode, separate teacher ledger, training and unlabeled pool scene requests,
  optional application request; no target or raw scope. Return original
  survivors and evidence, class survivors/certificates, class response buckets,
  selection/applicability and explicit refusal reason.
- `scope_behavior_controller_verify(request,receipt)` exact recomputation and
  independent class/partition replay, local only. Do not expose a mutation
  or raw-data route to the browser.

Preregister invented controls before execution, keeping prior exposed A9t
controls explicitly regressions. Gates:

1. All 41,580 finite program/vector checks replay identically, exact domain
   and complete six/68 classes with all originals; independent pairwise
   membership, constant class proof, changed member/signature/domain/numeric
   AST and missing-program controls reject. Verify class-order permutation
   does not change semantics; receipt canonical ordering remains exact.
2. Actual disposable A8 Store identity alignment: zero, maximum four,
   all eight cells individually present, mixed cells, matching and nonmatching
   objects, reference ambiguity, missing visibility/literal/existence/group,
   same-vector different source groups, duplicate upstream row, mixed source
   kind, positive/negative conflict and corrupt receipt; preserve uncertainty.
3. Independently precompute expected partition buckets and minimax choices for
   small invented stored scene pools (including a joint-Boolean pool where
   raw-program counting differs from class counting). Verify exact chosen
   scene and tie-break, no payload promotion, no discarded surviving program.
   Demonstrate that one class containing six constant-scope candidates does
   not activate any raw scope. Test explicit corrections, stale teacher
   bindings and unknown/conflicting responses as separate gates.
4. Actual CLI/stdio cold open in a disposable graph; verify immutable evidence
   before/after read-only projection, policy/selection receipts, corrections
   and rejections. Compile exact locked Rust, retain all A9t regression tests.
   Freeze candidate and authorized exposure history before any prospective
   independent source checks; none proposed here.

This plan changes finite operational experiment selection, not the knowledge
or meaning retained by the application. No source was fetched, no current
runtime was edited or executed, no candidate output or independent human
evaluation was used to design the quotient.

### Exact invented allocation counterexample (arithmetic preregistration)

For joint-Boolean mode take one known all-zero cell design with teacher response
true. Exactly five numerical truth sets contain zero: constant true,
`{0}`, `{0,1}`, `{0,1,2}`, `{0,1,2,3}`. Across six scopes this retains
30 raw programs; the six identical constant-true programs are one class,
so 25 distinct behaviors remain.

Use two still-unlabeled complete stored scenes, with distinct declared
groups and no repeated acquisition scene:

- P: cell 7 (box, group, visible) has count 2; every other cell zero.
  All six selector counts are 2, sum 12.
- Q: cell 7 has count 2 and cell 6 (box, group, hidden) has count 1;
  every other cell zero. Selector counts in whole exists/visible, box
  exists/visible, group exists/visible order are [3,2,3,2,3,2], sum 15.

For a scene whose six counts sum to S, among the four nonconstant
zero-true truth sets per selector, exactly (4−count) produce true, so the
raw-program true/false bucket sizes are (30−S,S); exact behavior-class
sizes are (25−S,S). P has raw buckets 18/12 (guaranteed elimination 12)
and class buckets 13/12 (12). Q has raw buckets 15/15 (15) and class
buckets 10/15 (10). The old program-count rule chooses Q; the new
behavior-class rule must choose P, independently of pool order. Both
source scenes can be represented as exact A8 object partitions, but no
scene or teacher packet is being constructed or executed in this plan.
No candidate results were used to derive this authored arithmetic gate.
