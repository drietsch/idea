# A8c prospective automatic context boundary discovery

**Verified staging development diagnostic only.** New standalone Rust crate [context-discovery](context-discovery/Cargo.toml) depends on the actual IDEA application crate. No canonical/shared application source was changed. It addresses the remaining limitation of [explicit context activation](CONTEXT-REMEDIATION.md) after the [grounding lab](GROUNDING-LAB.md): when a previous executable law fails, discover observable conditions that distinguish the applicability of known procedures, rather than globally replacing knowledge. It does not claim general context induction, independent human-language evaluation, or real-world sensing.

## Mechanism

1. Reuse the lift dynamics from the existing controlled grounding lab in a fixed switch-on, brake-free subdomain, with finite integer motion and a three-tick observation horizon. The standalone adapter implements the same state transitions directly, rather than editing/importing the canonical example's private code. Two discrete load modes (2, 4) and independent nominal marker choices (amber, blue) are supplied measurable feature dimensions. Marker has no effect on motion. Crucially, they begin correlated.
2. Use real A3 active acquisition through the actual context wrapper to learn two reference executable programs from simulator observations. These reference context IDs are initially attested; the discovered boundary will determine applicability to novel configurations. Actual Store queries produce the reference predictions; no handwritten truth table or learned neural weights.
3. For each of the two measured reference configurations, run a rig whose actual reference program predictions disagree and record the simulator outcome in A8. Generate numeric threshold and nominal equality predicates over measured context feature values, with both orientations and canonicalization of binary complementary categories. Filter candidate boundary predicates only by the independent measured outcome, choosing which of two learned programs applies.
4. An unresolved candidate set remains a hypothesis set. If all surviving boundaries agree on a new configuration, propose that reference context; if they disagree, abstain. If no candidate remains, do not force a choice: request new measurements or expand the supplied hypothesis grammar. If allowed interventions provide no discriminating experiment, preserve the ambiguity. Never infer context IDs from strings or infer general equality of worlds.
5. For proposed experiments, evaluate each hypothesis using reference program predictions in the provided configurable environment, and choose the experiment maximizing the minimum count of predicted-positive and predicted-negative candidates. Unknown reference predictions must abstain. This is the actual A3 worst-case elimination principle, not an arbitrary weighted reward. The simulator—not the learner—executes the chosen intervention, and the actual A8 evidence ledger records the result.
6. Recompute surviving boundary predicates after the intervention. A predicted context is not yet a binding: require independent finite applicability checks of the chosen procedure before calling the real context_bind API. Keep other known contexts active. The binding is still an attestation by the prospective adapter, not an assertion that the boundary was universally proved.
7. Freeze the resulting boundary and check the other unused crossed configuration. These finite checks are **authored development diagnostics**, not an independent benchmark. Reopen Grafeo cold, verify underlying reference and derived scoped queries, original evidence ledger and all recorded artifact digests/trajectories.

## Executed result

| Controlled fixture | Measured result |
|---|---|
| Reference executable programs acquired by real scoped A3 | drive>2 and drive>4 |
| Correlated initial observations | 2 distinct surviving boundary predicates: load>2, marker≠amber |
| Crossed configuration before intervention | abstention (disagreement) |
| Intervention choices restricted to original correlated configurations | none distinguishing; preserve both hypotheses |
| Selected allowed intervention | load=2, marker=blue, drive=3 |
| Measured outcome | reached platform; marker hypothesis refuted |
| Surviving boundary | load>2 selects heavy reference; otherwise light, **on discrete allowed load modes only** |
| Finite applicability verification on selected new configuration | 8/8 rigs |
| Distinct opposite crossed configuration, frozen boundary | 8/8 rigs |
| Unsupported intermediate load=3 | abstain (no interpolation) |
| Synthetic measurement artifacts independently checked after cold replay | 27 |
| Actual A8 evidence records | 31 |
| Old reference and newly bound context queries after cold replay | exact |

Independent arithmetic checker verifies finite heights and observed reach outcomes from persisted trajectory artifacts after cold open. It is not a feedback oracle and is not consulted during acquisition or intervention selection. The private report logs every actual exposure (world, rig, purpose, observation index, digest, measured outcome), initial candidate set, selected intervention, counterexample, retained boundary and applicability check. None of these cases qualify as independent future evaluation.

## Reproduce privately

From the repository root with restored Rust/Cargo environment and offline cached dependencies:

    export PATH="$PWD/game-tools/cargo/bin:$PATH"
    export CARGO_HOME="$PWD/game-tools/cargo"
    export RUSTUP_HOME="$PWD/game-tools/rustup"
    export CARGO_TARGET_DIR="$PWD/Rust-Research/target"
    umask 077
    RUN=$(mktemp -d /tmp/idea-context-discovery.XXXXXX)
    cargo run --offline --locked --manifest-path Idea-app/a8-staging/context-discovery/Cargo.toml -- "$RUN/idea.grafeo" "$RUN/report.json"

Both paths must be fresh. Publish source/aggregate metrics only; keep database, report, measurement artifacts and exposure log private.

## Remaining architecture and acceptance protocol

The example discovers a boundary between **two already known reference procedures**, not arbitrary new context structures, unknown measurable dimensions or multiple unseen laws. The atom grammar, observable load/marker fields, safe intervention permits, declared finite domain, seed contexts, two program alternatives and physical model are supplied. Outside the disclosed finite domain, abstention is explicit. If all hypotheses predict the same outcome, that measurement cannot identify a context even if it is independently true. Context binding itself is still explicit/caller-attested at the Store API; production integration must store boundary evidence, candidate revisions, and applicability checks as first-class immutable Grafeo records with physical links. The standalone program currently preserves that trace in the private report and the underlying measurement and binding evidence in actual Grafeo; the boundary hypothesis set is not yet a cold-replayed production node.

Next steps:

- Generate candidate context predicates and composite guards over independently observed features, with type/domain/measurement units and availability metadata. Never treat missing values as false. Enumerate bounded conjunctions/intervals and competing revision partitions; use known-unknown predictions rather than forcing binary assignment.
- Separate a diagnostic counterexample to a local program from unresolved identity/time, inconsistent evidence, context change, and genuine new law. Do not invent new measurements to confirm a favored candidate. If two reference programs agree on a probe, that probe cannot disambiguate their applicability.
- For each intervention, validate permission, causal feasibility, invariant controls, exact affected observation scope and cost budget. Select maximal guaranteed elimination with deterministic ties; if no legal informative intervention exists, ask for a human measurement or abstain. Keep multiple surviving boundaries and evidence-linked counterexamples. Avoid coercing physically correlated features into separate intervention knobs.
- Persist boundary candidate program IDs, exact source observation and feature measurement artifacts, reference program IDs, discriminating experiment requests/results and new binding proof receipts. Revalidate boundary assumptions after both program and context evidence revision. A discovered context candidate must have its own precise domain; no default reuse on other worlds, and do not equate causal relevance with correlation.
- Note that existing A3 formula implication edges may connect opaque labels across contexts because their mathematical definitions entail each other syntactically. Such an edge is conditional on the corresponding programs, **not an applicability relation across worlds**. The boundary lab never uses those implication edges as evidence of shared applicability. Future formal context-aware inference must enforce this distinction.
- Independent evaluation must freeze grammar, measured features, experiment budgets, source provenance and evaluation policy before revealing new configurations. Include unidentifiable/same-prediction cases, hidden confounders, missing readings, multi-feature interaction, changing domain, multiple new contexts, and conflicting evidence. Report context assignment accuracy, ambiguity/abstention, applicability errors, intervention efficiency, retained revision correctness and recovery. No claims of broad context learning until those gates pass.
