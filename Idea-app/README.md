# IDEA application — milestones A1–A9 (bounded slices; A7–A10 gates in progress)

**A persistent Rust world-model application, not an LLM.** This is the first integrated product vertical slice, not a claim of general English comprehension. Prior research remains available as regression binaries. The application shares the actual Phase 44 and Phase 45 implementations rather than copying learned answers into new source.

## Fast start with a prebuilt graph

Use the [versioned public Grafeo snapshot](snapshots/README.md) to start with the actual learned priors and reviewed demo graph, without retraining.

## Run

From the repository root:

```sh
cargo build --manifest-path Rust-Research/Cargo.toml --bin idea
IDEA=Rust-Research/target/debug/idea
$IDEA idea.grafeo init
$IDEA idea.grafeo inspect
$IDEA idea.grafeo invent lesson-x dax texture mass
$IDEA idea.grafeo next lesson-x
# Answer the selected case, using the case ID in the response.
$IDEA idea.grafeo feedback lesson-x case-00 false
# Repeat next / feedback until the reported status is learned.
$IDEA idea.grafeo activate lesson-x
```

The example case and answer illustrate the API, not a required or universally correct answer. The learner constructs sixteen counterfactual scenes, enumerates 64 executable hypotheses, and chooses the experiment with the best worst-case split. It needs actual feedback, not labels chosen by itself. A unique program is eligible for activation. Later contradictory feedback causes an activated program to abstain until revised by new evidence. Old programs and observations remain inspectable.

```json
{"objects":{"book":{"texture":"woven","mass":"heavy"},"chair":{"texture":"woven","mass":"light"},"lamp":{"texture":"smooth","mass":null}}}
```

Save this as `world.json`:

```sh
$IDEA idea.grafeo observe living-room world.json
$IDEA idea.grafeo ask living-room 'Does the book have the same texture dax mass as the chair?'
$IDEA idea.grafeo explain revision:dax:00000000
```

Missing attribute values stay unknown. A response includes its executable program, reading and provenance when supported. For a supplied complete scene graph, the existing grounded compiler also supports bounded attribute, relation, existence and other queries. An incomplete scene is deliberately not treated as a closed world.

### Import prior research (optional)

Restore the privately retained verified Phase 44 and Phase 45 Grafeo memory directories (not checked into the public source repository):

```sh
$IDEA idea.grafeo import Phase45-preflight/memory Phase44-preflight/memory-v2
```

Actual source digests and category edges are checked by the original cold readers; the import is idempotent and keeps observed evidence, learned truth tables, traversal operators, and proposed category memberships. Category proposals are not axiomatic facts. The application separates empirical learning from formal guarantees.

### Local application protocol

```sh
$IDEA idea.grafeo serve
```

Write one JSON request per line; each response is one JSON object. The process handles valid and invalid requests without restarting and acknowledges writes after the database closes. Supported operations: inspect, explain, observe, ask, start, invent, next, feedback, activate. Example: `{"op":"inspect"}`. No network listener or public service is exposed in A1.

## Latest integrated semantics
[A9j bounded procedural invention and grounded English evidence](A9J-PROCEDURAL-INTEGRATION.md) generates 17,496 distinct finite executable behaviors from typed primitives, learns authored operational targets through active experiments, and links raw syntactic alternatives to caller-attested finite-world observations. This remains bounded and does not establish human language meaning.

[A9h–A9i active quantifier program acquisition and long-document evidence](A9H-A9I-INTEGRATION.md) adds an operational learning loop and read-only bounded evidence windows. Six opaque operators were acquired from 20 controlled measurements; global language understanding remains open.

[A9e conditional mathematical logic](A9E-LOGIC-INTEGRATION.md) adds an actual typed EPR solver, an independent Rust proof/countermodel checker, and a conservative acquired-syntax English compiler. A supplied literal semantic contract remains explicit; no world facts or unrestricted language competence are asserted.

[A9 evidence reader](a9-reader-staging/README.md) now checks typed passage witnesses and returns exact original source spans, with unresolved references kept as conditional alternatives. The older statistical-free retrieval path is explicitly separate.

See [A7h–A8e operational English and active reference learning](A7H-A8E-INTEGRATION.md) and [the preceding A7f–A9c integration](A7F-A9C-INTEGRATION.md). Two independent human roleset source gates remain blocked by transport/novelty, not scored. The [v7j-public fast-start graph](snapshots/v7j-public/README.md) is the latest reviewed, versioned baseline with an exact compatible source checkout.

## Architecture / roadmap

- **A1: vertical slice**. Reusable Rust library, Grafeo persistent graph, verified-source importer, English query compiler, active experimental acquisition, feedback and explicit revision, CLI and local protocol. Graph records are immutable and content-addressed. Physical provenance edges and every committed batch digest are verified on cold open. A commit marker exposes the completed batch; orphaned partial batches are not logically visible. This is not a production crash-durability or hostile-input security certification.
- **A2: compositional scope and grammar**. First universal quantifier scope policy acquired through contrasts and integrated into the same application API. [A2 verification and examples](A2-SCOPE.md). Further quantifier types and unrestricted grammar remain open.
- **A3: child-like concept learning (first controlled gate verified)**. Seven executable class/size definitions acquired through active observations; conditional implication certificates, counterevidence and revisions, plus a separate verified WordNet lexical prior. [A3 report and quickstart](A3-CONCEPTS.md). Richer exceptions and unrestricted semantic grounding remain open.
- **A4: user experience and full WordNet pre-teaching verified**. Local Rust-backed browser teaching, observation, English questions and evidence graph; complete separately attributed lexical sense/gloss/pointer graph, no conventional weights. [A4 quickstart and verification](A4-WORKSPACE.md).
- **A5: raw reading with independently held-out human questions**. [Reading report](A5-READING.md). The competence gate failed; exact span selection is not complete language understanding.
- **A6: mathematical grammar and executable event meanings**. Real learned constituent chart, explicit role graphs, passage-scoped entailment and uncertainty, persisted in Grafeo. [A6 report](A6-SEMANTICS.md). See the [subsequent roadmap](ROADMAP.md) and [prospective evaluation](A6-EVALUATION.md).
- **A7: human-annotated syntax acquisition and persistent discourse (first engineering milestone)**. Actual EWT train-only structural pattern evidence and strict chart adapter with document-local reference candidates; [A7 report](A7-ACQUISITION.md). Independent semantic/discourse gate remains pending.
- **A7b–A9: acquired raw event candidates, context-scoped learning, and typed deduction**. Actual integrated lexical and syntax prior, conservative reference/negation proposals, append-only evidence and controlled simulator, conditional concept applicability and graph joins. [Integration report](A7B-A9-INTEGRATION.md). These are engineering slices; the broad language gates remain open. [A7d broad role prior and subsequent controlled stages](A7D-A9-NEXT-SLICES.md).
- Formal verification and operations remain cross-cutting: Keal extraction for Rust invariants, independent Rust proof checking, migration, recovery and resource budgets. Franken Lean remains excluded absent suitable permission.

### A9l: reusable executable mathematical definitions

[Procedure-library integration](A9L-PROCEDURE-LIBRARY-INTEGRATION.md) discovers and persists repeated typed subtrees, composes references and replays bounded proofs. [Prospective reuse-benefit evaluation](A9L-REUSE-EVALUATION-PLAN.md). Grounded human-language training options: [source preflight](A9J-HUMAN-GROUNDED-SOURCE-PREFLIGHT.md) and [previously exposed training-only fallback](A9J-EXPOSED-TRAIN-FALLBACK-PROTOCOL.md).

Independent English gates are now complete and **failed**: [L1 controlled raw syntax and proof admission](A9E-L1-CONTROLLED-ENGLISH-RESULT.md) achieved 24/237 supported inputs (10.13%); all 24 admitted cases were exact. [A9g human-context reading](A9G-REPLIQA-SPLIT2-TYPED-RESULT.md) produced no positive witnesses on 1,200 questions; 0/939 answerable questions answered, 261/261 unanswerable safely abstained. This is a material coverage failure, not English understanding. The earlier finite mathematics success does not satisfy the English or autonomous Rust coding prerequisite.

[A9k evidence-directed window attention](A9K-WINDOW-ATTENTION-INTEGRATION.md) adds an actual measured categorical scheduler to the local reader. An authored bounded one-call comparison passed and all 228 native tests passed; the independent benefit gate is not run. [Structured scene grounding and the real training intake](A9J-STRUCTURED-HUMAN-INTAKE-RESULT.md) verifies exact scene-to-evidence links, but the fixed 12,410-row prior-exposed human training intake had zero eligible raw constructions. No human labels were acquired yet. The [next independent source recommendation](A9M-HUMAN-CONTEXT-SOURCE-PREFLIGHT.md) is metadata only.

[Label-blind human training grammar discovery](A9J-NLVR-TRAIN-LABEL-BLIND-DISCOVERY.md) on 12,410 prior-exposed NLVR train rows found 2,215 distinct sentences and 1,535 lexical skeletons, with recurrent existential/cardinality frames. No human labels were accessed. The [prospective Nat cardinality acquisition plan](A9N-HUMAN-GROUNDED-CARDINALITY-PLAN.md) treats surface numeral/quantity phrases as opaque symbols, to be learned from independently attested complete scene observations rather than a supplied numeric interpretation.

[A9n bounded Nat operational acquisition core](A9N-NAT-COUNT-CORE-RESULT.md) is integrated. It acquires an opaque cardinality comparison from authored complete membership measurements, with independent finite-domain replay and correction/refusal receipts; native and actual CLI checks passed. The human raw existential/count syntax and independent original human-label binding still remain open.

### Rust as the second language

Once the English foundation is independently evaluated, IDEA will learn executable Rust semantics and code synthesis using the compiler, tests, counterexamples and formal checks as feedback, without a conventional LLM. [Rust learning and coding roadmap](RUST-LEARNING.md), with the [detailed execution plan](RUST-EXECUTION-PLAN.md).

The prototype runs without any classical LLM, learned neural weights or theorem prover at runtime. The finite grammar, equality primitive and program hypothesis language are supplied. Ambiguous meanings, broader grammar, real-world observation acquisition, automatic grounded experiments beyond the current finite domain, and robust production deployment remain open.

## A9q: acquired morphology and partial question syntax

See [A9q results](A9Q-APPLICATION-RESULTS.md). The [reviewed EWT structural aggregate and exact import instructions](a9q-source-evidence/NOTICE.md) can be used to rebuild the new local syntax prior, independently of the public v7j fast-start archive. The v7j snapshot is the latest reviewed full public graph; newer private development snapshots are not automatically published. These are bounded syntactic candidates, not general English understanding.


## A9s: exact syntactic classes and faster authenticated private catalogue

See [A9s application results](A9S-APPLICATION-RESULTS.md). The actual private indexed catalogue retained all 43,352 source fragment bodies and matched full offline replay. Exact class partitioning removed duplicate syntactic interpretations without losing source members; the eight authored developmental questions still yielded zero admitted syntax candidates. The reviewed public v7j fast-start remains separate from the exact private graph and index.

## A9t: exact component alignment, contextual-star evidence and procedural scope controller

See [A9t actual application results](A9T-APPLICATION-RESULTS.md). The actual private graph registers 630 typed wrapper variants (170 reusable across documents), 58 competing plain variants and 6,464 contextual complete-star bodies, retaining all weak alternatives. All eight prior authored questions replayed exactly; three searches completed with zero unique syntax admissions. The conditional scope controller executed on real stored A8 observation/teacher records with authored evidence, not independent human annotations. The strict-current read-only warm service reproduced the A9s core exactly, but this measured smoke was slower than cold A9s; it is not a speed improvement. Next [exact constraint-propagation](A9U-CONSTRAINT-PROPAGATION-PLAN.md) and [behavior-quotient attention](a9u-scope-behavior-staging/BEHAVIOR-QUOTIENT-PLAN.md) plans preserve exact evidence and uncertainty. Private wrapper/star sidecars and research graph remain separate from the reviewed public v7j fast-start archive.

## A9u: exact propagation, behavior-equivalent attention and hash profile

See [A9u actual application results](A9U-APPLICATION-RESULTS.md). A9u independently verified all six completed authored raw searches on the same eight-case denominator (A9t completed three), preserving all ambiguous/weak alternatives, fixed limits and exact candidate/proof sets on jointly complete cases. None admitted unique syntax or human meaning. The finite A8-backed controller retains 78 programs in 68 exact behavior classes for more informative experiment allocation, never raw activation by extensional equivalence. Exactly the pinned SHA-256 package is optimized while the current-byte proof remains intact; [storage/hash feasibility](A9U-STORAGE-FEASIBILITY.md) distinguishes sealed-memory snapshot protection from verified current disk bytes. The private v7p graph remains unchanged, the reviewed public v7j fast-start archive remains separate. [Independent-source metadata preflight](A9U-INDEPENDENT-SOURCE-METADATA-PREFLIGHT.md) found no newly qualified natural-English benchmark; [A9v local star/physical occurrence plan](A9V-LOCAL-STAR-OCCURRENCE-PLAN.md) is implemented as a diagnostic; its larger inventory was not admitted.

## A9v: local syntax contracts and exact occurrence diagnostics

See [A9v results](A9V-APPLICATION-RESULTS.md). Complete independent source replay found 19,900 contextual predicates and 20,572 witnesses, retaining every legacy witness. The combined 63,252-body inventory exceeds the unchanged 50,000 limit; no broader syntax authority was admitted. The legacy occurrence diagnostic and strict-current A9u contextual service preserve the prior graph and independent proof checks. [A9w prospective certified relevance](A9W-CERTIFIED-RELEVANCE-PLAN.md) describes the next exact proof contract, not an enabled parser. The reviewed public v7j fast-start archive remains separate and unchanged.

## A9w: independently checked full-directory relevance diagnostic

See [A9w results](A9W-APPLICATION-RESULTS.md). The complete directory preserves all 63,252 structural predicates and 67,130 witnesses, with exact posting/index and independently derived path-complement checks. The new read-only diagnostic has distinct prospective resource bounds and a 50,000 all-path relevance-union cap; the old A9v admission cap remains unchanged. Anchor relevance does not admit placements or semantics. [A9x grounded temporal-language acquisition](a9x-grounded-events/PROSPECTIVE-PLAN.md) is the next proposed application direction, not yet integrated. Public v7j fast-start graph stays separate.

## A9x: conditional temporal-language learning from evidence

[A9x actual application results](A9X-APPLICATION-RESULTS.md). A9x binds raw class/place alias covers to independently attested A8 observation snapshots, acquires an executable temporal/aggregate behavior by exact active measurements over the current proof-linked A9j/A9l procedure inventory, and retains ambiguity and revision provenance. This bounded conditional route is independent of broader syntax admission and is not human-language competence. The actual heldout finite signature denominator and separately observed A8 scene cases are reported distinctly.


## A9y: reusable executable language factors rather than whole-frame templates

[A9y actual application results](A9Y-APPLICATION-RESULTS.md). The engine independently replays seven current proof-linked count procedure IDs, discovers all viable scaffold/role assignments from three learned frames, and acquires a new compositional factor from two selected simulated measurements. Four raw structural models remain. Five untaught raw combinations pass all 17,730 finite signature outcomes and 20 separately observed A8 scenes, with exact cold replay and genuine learned-interpretation disagreement withheld. The independent audit correction and all boundaries are documented. This is not human-English competence. [A9z prospective interval grounding](a9z-interval-events/PROSPECTIVE-PLAN.md) is the follow-on to distinguish sampled occupancy from witnessed events and explicit interval coverage.

## A9z: interval event meaning and exact evidence coverage

[A9z actual application results](A9Z-APPLICATION-RESULTS.md). Three active simulated measurements resolve 24 raw interval programs to four equivalent structural survivors; 4,284,720 complete typed cases and 24 separately observed A8 scenes are exactly correct, all 24 cold receipts and 52 actual controls independently verified. Positive transition evidence and explicit negative interval completeness remain distinct. All 450 native Rust tests passed. This is bounded authored simulator reasoning, not independent human-English competence.

Separate [stable-identity event regression](a9z-identity-followup/ACTUAL-RESULTS.md): 24/24 exact raw applications and cold replays, 12 stale receipt refusals. Identical event order and aggregate occupancy do not establish that the same object left and returned. The already learned policy was reused without new teaching.

## A10: one scoped question interface across complete learned policy inventory

[A10 actual application results](A10-APPLICATION-RESULTS.md). The additive `question` interface takes raw English and an explicit grounded scene scope rather than a policy ID, and retains every current eligible interpretation. Complete root census, 12 prior queries, 12 exact cold replays and current verifications, 24 unchanged legacy receipts and 12 adverse controls independently passed. First-match/score selection is not answer authority. Warm p95 3.887 s; 458 native Rust tests passed. This is bounded executable meaning, not independent human-English competence.

## A10b: grounded clarification and fresh answer after evidence changes

[A10b actual application results](A10B-APPLICATION-RESULTS.md). The separate local `a10b-serve` interface asks which verified logged interval the person means, issues opaque one-use choices and recomputes all compatible raw interpretations against fresh current evidence without learning a truth label. All 54 actual checks passed the separately frozen independent audit, including same-prompt true-to-false correction, stale/foreign/replayed handle refusal, complete selected/disjoint witnesses and exact cold semantic-only replay. All 52 prior A10 RPC results and 26 legacy rows remain exact; 458 native Rust tests passed. The [prospective human clarification gate](a10-human-clarification-source-preflight/PROSPECTIVE-CONSENTED-HUMAN-GATE.md) is not executed. The reviewed public v7j graph remains separate; no raw private graph or Book receipts are released here.

## Fresh synthetic runtime fast-start graph

The [fresh synthetic runtime seed](snapshots/fresh-synthetic-runtime-v1/README.md) contains 1,343 freshly acquired authored synthetic records, independently audited source and evidence closure, five current temporal policy roots, and executable mathematical procedures. All G1/G2 finite and observed semantics gates passed, and 64 actual A10/A10b smoke requests plus exact ZIP-only cold restore passed. This lightweight graph is separate from the older v7j lexical/WordNet starter and from the private full research graph. [Download the reviewed ZIP](snapshots/fresh-synthetic-runtime-v1/idea-fresh-synthetic-runtime-seed.zip). No human English competence is claimed.

## Licensed English source qualification: FOLIO then SQuALL

[FOLIO v0 qualification result](A11-FOLIO-QUALIFICATION-RESULT.md): official CC BY-SA 4.0 validation file was verified privately. All 127 structurally readable cases matched earlier recorded text exposure and 77 failed the frozen annotation contract; no candidate inference, accuracy score or training was performed. The source remains a possible explicitly training-only resource with the official validation reserved. [SQuALL prospective table evidence gate](a10-human-licensed-source-research/PROSPECTIVE-TABLE-GATE.md) is the follow-on, with source-specific rights, table-group novelty and independently executable gold still required.
