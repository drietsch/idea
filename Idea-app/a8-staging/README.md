# A8 prospective typed evidence and revision layer

**Development staging only; not an A8 gate, deployed feature, general learner or Grafeo persistence implementation.** This consumes resolved A7 records and trusted structured observations rather than parsing English itself. No hidden A6 inputs, labels, output or frozen graph accessed.

## Files and reproducibility

- [evidence.rs](evidence.rs): standard-library-only typed occurrence keys, passage/source/observation ledger, explicit correction/supersession, scoped evidence assessment, finite hypothesis counterexamples and deterministic experiment selection.
- [a7_adapter.rs](a7_adapter.rs): integrates the actual staged A7 discourse types ([discourse.rs](../a7-staging/discourse.rs)). Only registered, unaltered PassageClaimOnly records accepted; projection requires an independently validated binding artifact, resolved participant IDs, exact event time, unscoped occurrence modality, and explicit world namespace. An incomplete or ambiguous reference, report, plan, missing role or ungrounded time leaves claim unprojected. No observation is created by this adapter.
- [tests.rs](tests.rs): four authored integration tests plus four existing A7 tests, run together with Rust 2024 edition. Result: 8 passed, 0 failed. Run from repository root with a pinned Rust compiler:

    rustc --edition=2024 --test Idea-app/a8-staging/tests.rs -o /tmp/idea-a8-tests
    /tmp/idea-a8-tests

Tests directly exercise the shared cabin/office fixture semantics; the labels, world IDs, example artifact names and hashes are authored placeholders, not actual sensor provenance or held-out measurements. The test showing a direct occurrence projection supplies the typed interpretation explicitly, rather than pretending to parse an attributed English utterance into that interpretation.

## Integration contract

A7 remains the immutable source of attribution, scope, modality, references and exact UTF-8 byte spans. A8 stores ClaimLink pointing to its registered claim ID, source document ID, span, polarity, and (where independently identified) a possible occurrence key. The A7 record itself is retained for full speaker/time/role witness inspection. A7 local entity/time IDs are never globally merged based on alias spelling. A trusted binder maps resolved document-local IDs to scoped world IDs and attaches the artifact identifying the binding evidence. The binder itself is still to be implemented/validated. Predicate strings must be canonical identifiers agreed by the caller, never silently conflated by WordNet overlap. A8 deliberately requires exact predicate, agent, theme, time, world and optional recipient.

The key represents an existential occurrence within an explicitly identified time scope. A direct positive may witness one occurrence. To negate that proposition, the trusted measurement must independently establish complete negative coverage over the appropriate time/event domain. A missing detection is not automatically a negative. Evidence authenticity, completeness of a time scope, actual artifact hashes and channel attestation must be verified by the integration boundary before registration and observation; the core validates only their structural presence and consistency. An observation source cannot be conferred by passage content, a lexical prior, an engine prediction or its own generated label.

A9 should query A7's typed discourse for **what the passage says** and call A8 Ledger::assess for **what independently grounded observations support**. Return both statuses if requested, preserving IDs and offsets; do not silently prefer world over source or vice versa. Assessment carries immutable ledger-prefix revision, positive and negative observation IDs, and linked passage IDs.

| A8 outcome | Meaning |
|---|---|
| Unknown | No active independent evidence for either truth value; linked claims may still exist. |
| Supported | Active direct evidence witnesses the precise occurrence, no active refutation. |
| Refuted | Explicit independently grounded negative coverage, no active witness. |
| Conflict | Active evidence in both directions. Seek independent adjudication, not majority vote or latest-wins. |

Every record is append-only in memory. An independent opposing measurement records a conflict while preserving all passage claims and observations. A verified correction replaces only one active observation of the same key and registered source, requires distinct artifact digest and reason, and records the explicit old/replacement link. Neither passage text nor older observations disappear. A9 should return historical revision identifiers, not label outdated evidence as still active.

Finite competing hypotheses contain supplied explicit prediction maps for possible experiments, not synthetic truth labels. A hypothesis is ruled out only by an active unambiguous counterexample, not by conflict, missing evidence or a passage. Hypothesis assessments contain evidence snapshot revision and counterexample keys. Future procedure adapters should compute predictions using the real A3 executable attribute programs or other typed mathematical concepts and bind them to immutable program IDs; this staged layer does not learn their programs itself. Do not equate absence of viable alternatives with a universally proven hypothesis.

Experiment ranking matches the actual A3 active selection rule in [concept.rs](../../Rust-Research/src/idea/concept.rs), concept_next and concept_candidates: maximize the smaller of positive/negative predicted counts over non-refuted hypotheses, break ties by count of known predictions then stable experiment ID. Unknown predictions do not guarantee elimination. No question if none is distinguishing; a unique remaining hypothesis still requires independent positive evidence and applicable obligations before activation. A8 returns the next permitted experiment only; the trusted caller supplies the observation or explicitly declines; no execution or feedback is made up. Conflicting evidence is a separate adjudication problem. This is a conservative version-space research utility without neural weights or arbitrary reward tuning.

## Grafeo integration and next evidence

In the eventual real application, persist records under a new A8 namespace via the existing content-addressed commit markers. Use store IDs rather than local vector indices; preserve stable entity/time mapping and immutable evidence artifact digest links. Make correction transactions atomic (replacement + supersession), validate old/replacement scope/source and chronological order on cold replay, reconstruct active evidence only from committed records. Store the immutable hypothesis program fingerprint, prediction bindings, experiment permission and assessment prefix digest; link each counterexample to its direct observations. Keep lexical, passage and inference edges distinct from evidence-backed observation edges. Never automatically promote a theorem or learned relation into a direct observation.

Required before milestone acceptance: integrate and cold-reopen a disposable copy using actual Grafeo storage, validate independent evidence acquisition and binder authentication, run real A3 concept learner for feedback/revision cases plus A7-to-A9 queries and regressions, add independent authored or newly generated hidden human-language and observation tests with frozen protocol and provenance. Quantify ambiguity, source fidelity, temporal/counter-observation correctness, question efficiency and retained revisions separately. The current 8 unit tests constitute development integration checks only.
