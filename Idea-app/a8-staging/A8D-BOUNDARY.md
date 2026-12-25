# A8d persistent context-boundary programs

Actual application module: [context_boundary.rs](../../Rust-Research/src/idea/context_boundary.rs). This follows the [A8c bounded context-discovery lab](CONTEXT-DISCOVERY.md), converting its discovered applicability boundary into a first-class, revisable, executable Grafeo program. No new corpus, human-language benchmark or independent test was accessed.

## Supplied vs acquired

The caller supplies two already learned reference contexts, a scoped concept label and exact target event (predicate/theme/time/optional recipient), matched reference probes with identical observed entity attributes, finite typed integer/categorical context feature domains, and an allowable intervention pool. Feature readings are structured JSON in an immutable A8 observation-source attestation, with schema context-boundary-features-v1 and a features map; the Store derives the feature vector from that actual registered same-world source rather than accepting a replacement vector at inference. The source/origin and domain completeness are still caller-attested. A digest and graph link cannot prove an external sensor is genuine.

The actual context wrapper produces and pins both reference program IDs and reference probe predictions; the learner enumerates threshold cuts from ordered supplied integer domains and categorical equality splits with both orientations, deduplicating complementary binary categories. No hand-coded load or marker answer exists. A candidate maps its feature predicate to either pinned reference procedure. Each direct A8 observation is checked against exact target event, world/agent, source ID, identical probe attributes, current unambiguous active evidence and registered feature receipt. It eliminates candidate boundaries that predict the wrong measured outcome. No caller true/false argument. The finite structural hypothesis grammar is supplied; the surviving boundary program is acquired. Unknown feature values or features outside the discrete declared domain abstain, even if a numeric threshold could mathematically be evaluated there.

## Operations

Public Store methods (root handles local CLI/protocol exposure, with mutation restricted to authorized callers):

| Operation | Contract |
|---|---|
| boundary_start(id, spec) | Create immutable inquiry, pin real context scoped programs/predictions, record supplied features/probes and candidate grammar. Optional supersedes links to prior boundary program. |
| boundary_world(id, world, ledger, source_index) | Register immutable feature vector extracted from actual A8 source record and linked observed world; unsupported vectors persist but cannot infer or bind. |
| boundary_experiment(id, spec) | Register explicit permitted prospective feature vector and probe. This is a question candidate, not an executed observation. |
| boundary_measure(id, spec) | Link an exact independent active A8 observation to feature receipt/probe; purpose boundary (hypothesis elimination) or applicability (specific binding validation). If claimed experiment, exact configured feature vector and probe must match. |
| boundary_status(id) | Cold replay of hypotheses, evidence, reference program identity and activation state; exposes surviving candidates, challenged cases and current reference program status. |
| boundary_next(id) | Select an unused permitted experiment maximizing the minimum positive/negative predicted candidate counts; deterministic stable ID tie-break. If none discriminates, retain ambiguity and return no question. |
| boundary_activate(id) | Require unique unchallenged surviving predicate and direct distinguishing evidence supporting both reference program roles. Commit exact acquired predicate and frozen acquisition evidence. |
| boundary_infer(id, world) | Return candidate context only if all surviving hypotheses agree on measured in-domain vector. Before activation this is not authorized applicability. |
| boundary_bind(id, world) | Require activated unchallenged boundary and active independent applicability observations for every declared reference probe on that exact world. Commit derived binding with program, feature receipt and observation links. |
| boundary_member(id, world, entity) | Revalidate boundary/reference/binding evidence, compare entity attributes against exact declared validated probe domain, execute pinned A3 program; no fallback to global or different context label. |

The spec object carries label, target, domains (map of feature -> {kind:"integer" or "category", values:[sorted distinct allowed values]}), references (exact two objects {context,world}), probes (array of {id,entities:[ref0 entity,ref1 entity]}), and optional supersedes boundary ID. The experiment object carries id, features, probe. Measurement carries id, world, entity, probe, observation (immutable A8 record index), purpose ("boundary" or "applicability"), and optional experiment ID.

Source attestation example for the authored controlled fixture: {"schema":"context-boundary-features-v1","features":{"load":2,"marker":"blue"}}. A production adapter must independently verify provenance, measurement scope and context feature values before registering the A8 source.

## Persistence and revision

The existing Store append/commit mechanism stores typed Grafeo records with physical links: inquiry to reference programs/reference contexts/reference worlds and probe entities; world receipt to source and observed world; experiment to inquiry; case to world receipt, direct measurement, probe entity and optional allowed experiment; program to inquiry, pinned reference programs and exact frozen active acquisition cases; derived binding to boundary program, feature receipt, selected reference program and precise per-world applicability cases. Root Store cold-open verifies immutable batch digests and physical edges. Boundary reads additionally reconstruct typed candidates, compare immutable source/probe scope, verify original acquisition subset uniquely identified the program, and revalidate current active evidence and pinned actual reference programs.

An opposing direct measurement creates a conflict rather than silently updating knowledge. An explicit source correction, even one that retains the same polarity, supersedes the precise old observation ID and suspends the dependent boundary version if it was used as boundary acquisition evidence. Applicability-only corrections suspend only the affected derived world binding. A different boundary version can use the current independent corrected receipt, activate a new program and link SUPERSEDES to the old immutable program. Historical graph records are preserved. No global concept is relabeled, and no inferred binding is written as an ordinary caller-attested context_bind; boundary_member controls separately derived applicability. If a pinned seed context program is replaced or challenged, the dependent boundary version abstains.

The existing A3 implication graph may contain conditional mathematical implication between hashed scoped programs; these are not cross-context applicability evidence. Boundary inference never consults those edges. Scope and evidence links, not aliases or shared logical shape, govern the choice.

## Focused actual development test

Run against pinned offline dependencies:

    export PATH="$PWD/graph-tools/cargo/bin:$PATH"
    export CARGO_HOME="$PWD/graph-tools/cargo"
    export RUSTUP_HOME="$PWD/graph-tools/rustup"
    cargo test --offline --locked --manifest-path Rust-Research/Cargo.toml --lib idea::context_boundary::tests -- --nocapture

The authored fixture trains two actual scoped A3 lift programs using independent finite simulated dynamics (not truth tables), matching the prior A8c setup with load 2/4, marker amber/blue and drive 0..7. It checks initially correlated candidate ambiguity, no informative allowed experiment while correlated, selected crossed intervention, activation and both crossed configurations' full applicability checks, unsupported intermediate load, refusal to use generic context binding, exact cold recovery, applicability-only correction, boundary-level correction, and newly derived version linked to earlier historical program. It preserves original reference programs. **Executed result: 1/1 focused real Grafeo integration test passed (21.55 seconds).** The two acquired reference programs remain intact, both crossed configurations passed their eight declared applicability probes, and the corrected boundary version is replaced by a separately activated version from current evidence. The synthetic source corrections exercise a measurement correction protocol, not a second physically authentic trajectory.

## Limits and broader gate

This establishes bounded software behavior, not independently evaluated context induction. Future phases need unknown feature acquisition, compositional guards, multiple and newly invented reference laws, missing/uncertain features, meaningful causal interventions, partial probe coverage with calibrated abstention, explicit applicability domain expansion and true external source authentication. Present implementation requires all declared probe signatures validated; it refuses unseen attribute combinations. Before claiming broader generalization, freeze data, grammar, source provenance and evaluation policy; use truly new independent domains with confounders/negative cases, report coverage, assignment error, counterexample revisions, selective failures, and action/resource costs. All authored inputs are marked exposed development material.
