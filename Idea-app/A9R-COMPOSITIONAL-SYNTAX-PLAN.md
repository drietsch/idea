# A9r — proof-carrying compositional syntax

## Why this phase

A9q's authored teaching can learn a full interrogative topology from two
independent examples, replace the noun and adjective with typed slots, and
recombine those slots. Its source-backed result is intentionally different:
the already-exposed, pinned EWT TRAIN scan yielded ten reusable local patterns,
and three eligible complete typed observations in three distinct topologies.
No complete topology had enough support for reuse. The actual source grammar
therefore refused to invent a question layout. Novel plural readings can be
replayed through the separate morphology bridge, but morphology does not fill
in missing dependency structure.

The next capability should be **compositional inference from reusable local
evidence**, not a larger list of supplied whole-question templates. This is a
bounded syntax-learning milestone, not unrestricted English understanding or
an inferred meaning for an interrogative. No new corpus, raw row, benchmark
label or source example was accessed when writing this plan.

## R1. Acquire reusable boundary-aware fragments

Keep the A9q exact whole-tree learner and its existing refusals unchanged as
the comparator. Add a separate source-only fragment constructor and a distinct
append-only Grafeo namespace. An acquisition job consumes custodian-verified
typed EWT TRAIN annotations, with actual source/document/row/annotation,
artifact, license and extraction-version fingerprints. Use only a newly
authorized pass over the already-exposed, exact EWT TRAIN artifact for
development; do not retrieve independent evaluation inputs during design.
The existing ten aggregate local patterns are lower-order evidence, not proof
that any specific complete fragment basis exists. Missing context metadata must
remain unknown until extracted from actual annotations.

An immutable fragment has a content-addressed canonical typed body:

* one or more lexical vertices with UPOS, XPOS, exact morphological features,
  and literal lemma hash or an explicitly abstracted lexical slot;
* directed typed dependency edges, relative token ordering, adjacency/gap
  requirements only where observed, and any original shared lexical anchor;
* a typed incoming/root boundary (`incoming relation`, `root`, or `open`),
  and outbound attachment ports describing the known relation and endpoint
  constraints; an unobserved attachment is **open**, not forbidden;
* a declaration of whether a port is consumed, open or closed. A closed port
  requires verified complete source-star evidence and a matching fragment
  interface; projecting a partial edge must never claim absence of other
  dependents;
* exact contextual constraints (agreement or co-indexed shared feature only
  when the source pattern records actual support), and protected cues for
  negation, subordinate clauses, visibility, location and reference;
* the derivation rule, exact source-group support, slot-lemma diversity,
  observation digests and source/evidence version.

Start with direct edges and bounded radius-one connected head stars or connected
two-edge subtrees, with maximum four vertices and explicit open interfaces.
Enumerate a fixed, preregistered family of projections and typed abstraction
operators from complete observed trees; do not hand-select the English example
that makes a target question succeed. Do not copy full target topologies into
the grammar library. A fragment may be literal or abstracted; reuse requires
at least two distinct `(artifact, document group)` observations and, for every
abstract slot, at least two distinct observed lemma fingerprints across groups.
Hash canonical ordering so duplicate derivations and duplicate source rows do
not fabricate support. Preserve less-supported fragments as non-admitting
alternatives and report their possible competition. Recompute support after
an explicit immutable correction; never inherit a stale fragment proof.

Do not treat a universal POS pair as a grounded operator, assign semantic roles
from an ARG number, assume all NOUN slots denote shapes, or assign a number to
a spelling. Fragment decomposition is an explicitly supplied learning grammar;
the fragments and their allowable interfaces are learned from observations.

## R2. Compose complete candidate trees, not bags of edges

Obtain an exact raw UTF-8 token/span lattice from the existing registered
lexical and morphology mechanisms. Keep all admissible readings and competing
wrappers. Use the existing lexical provenance and reusable-source guard; never
infer a reading merely because it would complete a desired parse. Source words
not admitted by that lattice remain unknown.

Implement a bounded Rust exact search over fragment instances (an instance is
an injective mapping from fragment vertices to original token indices plus a
chosen lexical reading). Start with an agenda indexed by typed ports or a
constraint solver over complete finite instance sets. A join is legal only
when overlapping vertices map to the same original token, lexical reading and
observed features, and overlapping edges give exactly the same head/relation.
The join must satisfy every open/closed port, relative-order, required
co-indexing and observed context restriction. No free edge insertion, no
automatic compatibility inferred from spelling or matching POS alone, no
disconnected graph assembly, no head substitution. If two fragments require
incompatible surrounding contexts or different readings, reject that join.
Preserve all applicable support alternatives rather than choosing a favored
source fragment or a maximal support count.

A complete candidate requires exactly one evidence-supported root, one
evidence-supported incoming edge for every other token, no contradictory
edges or cycles, connectedness, all source spans covered, and all required
interfaces discharged. Each protected cue and every unconsumed attachment
remains explicit; unknown boundary compatibility cannot close a tree. A mere
collection of locally frequent independent edges is insufficient. Relations
absent from the learned inventory cannot be invented to force completeness.
If the acquired fragments cannot prove a complete tree, return a partial
diagnostic with unmatched spans/ports, not an accepted parse. Do not silently
ignore punctuation, unseen suffixes, clause boundaries, or alternate token
segmentations.

Canonicalize by full typed tree and lexical interpretation, retaining complete
support/derivation sets. Multiple distinct trees or materially different
lexical/attachment interpretations imply `abstain_ambiguous_syntax`, even if
one has more support. A sole complete reusable candidate with any credible
unresolved competing interpretation remains a diagnostic. Report
`syntax_candidate_requires_attestation` only if all competing candidates are
accounted for within the declared finite grammar and no structural blocker
remains. This is a conditional syntax proposal, not a proof of the human parse.

## R3. Independent proof checker and completeness envelope

Parser and verifier must be separate modules with no shared search logic. The
parser emits a proof DAG with original source SHA and exact spans, lexical
reading IDs/receipts, fragment IDs and immutable source support records,
instance mappings, typed port substitutions, join steps, final root, all
normalized edges, protected cues, unmatched/alternative diagnostics, and
grammar/domain/history fingerprints. The checker loads the exact frozen
fragment catalog and verifies every leaf against registered current source
support, every lexical reading against its source receipt, every mapped
instance against the raw spans, and every join using a small independent
unification/graph validator. It verifies all edges and coverage, root, acyclic
connected tree, context restrictions, port discharge and candidate digest.
The checker does not use a parser-emitted score or accept an asserted support
count without replay. An external source custodian's validation of original
EWT bytes is separately pinned; a hash does not independently authenticate
those bytes inside the runtime.

One valid derivation does not establish uniqueness. Declare the bounded grammar,
instance enumeration and search budget before tests. Compare parser's complete
typed-candidate set with a slower independent exhaustive enumerator on small
domains (e.g. all source spans and fragments up to eight tokens). In production,
verify a finite coverage/exhaustion certificate or independently enumerate the
declared bounded domain; if only soundness of one derivation was checked,
explicitly mark `uniqueness_unverified` and decline unique admission. Memoized
subproblem keys must include the complete lexical and boundary state; merging
states that differ in unresolved scope/ports is unsound. On timeout, memory,
instance, lexical ambiguity or proof limit, return resource abstention; never
use a truncated prefix as the unique parse.

Initial prospective bounds: 16 tokens, 2,048 UTF-8 input bytes, at most eight
admissible readings per span, 4,096 instantiated fragments, 65,536 search
states, 4,096 proof edges, 128 retained distinct candidates, and an explicit
wall-clock/RSS limit measured on the development host. Treat these as proposed
limits; use authored feasibility preflight to fix all numeric bounds **before**
revealing independent input. Do not prune an admissible reading merely to
fit a cap. A proof receipt includes all actual resource counts, caps, source,
grammar, lexicon, candidate-set/exhaustion certificate and verifier versions.
Cold replay validates the same current proof; changed source/grammar/version
invalidates current admission while historical receipts remain distinguishable.

## R4. Tests and independent gate

Development mechanics: use invented typed trees with no complete topology reuse.
Acquire independently repeated compatible operator/nominal/root fragments and
demonstrate a genuinely new complete topology assembled from multiple fragment
proofs. Include a same-local-edge control whose overlap context, direction,
root, attachment or feature interface is incompatible; the join must refuse.
Other controls: ambiguous lexical readings, two valid distinct complete trees,
partial-only evidence, wrong token span, unsupported edge, cycle, disconnected
component, extra suffix, protected cue, duplicated source group, correction or
stale proof, tampered proof, incomplete enumeration and forced resource cap.
Test source-based acquisition and independently replay all proof fields; verify
the graph is unchanged by propose/replay. Authored successful construction is
only an operational mechanics result, not human syntax competence. Include
independent exhaustive small-domain differential tests and compare both parser
and verifier to exact tree/instance enumeration, not each other alone.

TRAIN-development acquisition: custodian fixes exact source and extraction
recipe, excludes all evaluation populations and records every source exposure
digest, retains qualified source provenance and licenses, and may expose only
reviewed derived metadata. Report how many actual reusable fragments exist by
kind, interface and slot diversity, how many complete parses derive versus
remain partial/ambiguous, and exact reasons for coverage gaps. If actual source
still has no complete reusable basis, publish that limitation instead of making
up a fragment or relaxing the gate after seeing an evaluation result.

Prospective independent evaluation: after complete implementation, freeze exact
source code/binary, acquired graph, lexical prior, complete grammar and checker
fingerprints, bounds, split/exposure ledger, candidate selection and scorer.
An independent evaluator identifies eligible unseen human-annotated raw
interrogative trees, screens source/normalized text/template lineage against
development, preserves all eligible cases and predeclares controls/partition
rules. Candidate execution sees raw text only, not gold parse, labels or answer;
scoring and gold remain separate until exact population completion. No test
adaptation, no replacement of refused/hard rows, no partial score. Separate
unseen lexical combinations from genuinely unseen complete topology, and
report whether each accepted novel topology has a compositional proof using
multiple non-identical reusable fragments rather than a whole-tree match.

Primary metrics: full typed tree exact accuracy over all eligible raw inputs,
coverage, precision conditional on candidate admission, labeled dependency
accuracy as a diagnostic only, complete proof and exhaustion verification,
ambiguity/refusal control outcomes, and gains versus frozen A9q exact-layout
and lexical-only/edge-only baselines on the same population. Preregister a
meaningful minimum novel-topology sample and numerical accuracy/coverage and
gain gates after label-blind source feasibility and before independent raw
input/gold access. Proposed minimum: 100 eligible unseen trees including at
least 30 unseen full topologies, at least 95% admitted exact precision, at least
30% all-case exact accuracy and a 10 percentage-point all-case exact gain over
A9q, 100% checker/replay validity, 100% explicit unsafe-scope/ambiguity-control
refusals. If a valid population cannot meet the minimum size without reuse or
leakage, gate is unavailable, not passed on an authored substitute. Report
denominators and binomial uncertainty, including every abstention. Edge-only
baseline must not yield an executable semantic interpretation.

## R5. Meaning remains a distinct acquisition problem

The parser composes syntax. A formal complete tree cannot itself authorize a
whole-scene count, distinguish a box-relative restrictor, resolve a referenced
object, infer visible-vs-existing objects, or determine the operational meaning
of an operator. Treat scope, negation, reference and visibility as unresolved
unless separate evidence-backed semantic programs resolve them. Keep protected
cue interpretation even when the dependency tree is unambiguous. No conversion
to a human-sourced count or answer from syntax alone.

Use the existing typed Nat/procedural learner and sealed source-attested
scene-evidence bridge only behind explicit verified construction/source/span,
scope and membership receipts. Candidate operator remains opaque. Future
scope acquisition must distinguish competing executable scope programs with
grounded interventions: same total count but different box allocation, same
shape/color distribution but changed visible count, or changed referenced
group while preserving unrelated quantities. Choose experiments by the
distinguishable behavior classes they eliminate, not by neural weights or
support scores claiming meaning. Independent human/operational feedback must
be recorded with exact source and intervention lineage; synthetic controllers
can test machinery but cannot authenticate human semantics. Reserve genuinely
distinct source groups and counterexample interventions, require correction and
current-policy replay, and abstain if readings remain equivalent on available
measurements. This is a later semantic gate, not R4 syntax success.

## Incremental application integration

Implement isolated source modules for (1) fragment acquire/catalog/status,
(2) proof-producing compose/propose, (3) independent verify/exhaustion, and a
read-only graph/UI explorer for raw spans, competing lexical readings,
fragment support, joins, missing ports and refusal explanations. Start with
authored tests on a disposable graph, then explicitly authorized development
source acquisition; no mutation of frozen A9q/A9p candidates. Namespace and
version every immutable record and proof. Store no raw human source text in
public snapshots; separately review license, attribution, source evidence and
public/private exports. Existing A9q/A9p APIs and safety gates are the unchanged
baseline until independent evaluation justifies a new opt-in route. No new
neural-model dependency, no autonomous Rust coding claim, no claim of complete
English understanding.
