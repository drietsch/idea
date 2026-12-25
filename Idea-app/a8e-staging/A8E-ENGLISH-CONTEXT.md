# A8e explicit English context and applicability interface

**Bounded controlled development slice, not unrestricted English learning.** New canonical module [context_english.rs](../../Rust-Research/src/idea/context_english.rs) extends the actual A8d boundary Store with a read-only boundary_ask_english(id,text) interface. No classic LLM, learned weights, keyword-to-answer rules, new corpus, MASC data or independent test was used. A8d computes the answer from actual persisted scoped reference procedures and current measurement evidence. A8e supplies a conservative explicit grammar and maps its typed values to that application.

## Linguistic interpretation and exact evidence

The grammar accepts a deliberately small controlled-English form:

- In world WORLD, with FEATURE VALUE and FEATURE is VALUE, does ENTITY PREDICATE THEME during TIME?
- Given FEATURE VALUE in world WORLD, does ENTITY PREDICATE THEME during TIME?
- In world WORLD under FEATURE = VALUE, does the selected rule apply to ENTITY?
- Under FEATURE VALUE in world WORLD, which context applies?

The optional qualifiers with, under, given and if introduce explicit measured-feature restrictions for the named existing world. A condition must match the immutable measurement exactly. A changed or hypothetical condition produces stated_condition_not_observed and an abstention; it never creates a world, changes an observation, binds a context or gives a false occurrence answer. Exact predicate, theme, event time and recipient (when applicable) are required for an occurrence query, not inferred from lexical overlap. The controlled phrase uses explicit canonical single-token event and entity identifiers, not unrestricted tense, inflection, references, implicit temporal scope or real-world entity linking. Unsupported clauses, negation, new discourse referents, units, missing/ambiguous targets and multi-proposition questions abstain. A bare hypothetical without explicit measured world identity abstains. Context input values are interpreted using the supplied typed discrete feature domains; no synonym conversion, arbitrary threshold interpolation or silently inferred missing feature value. If only some conditions are stated, the named world's other measured features are retained separately in the response.

The supplied grammar performs byte-accurate tokenization including UTF-8 identifiers; the typed reading exposes exact start/end byte offsets and surface text for world, qualifier, feature and value, entity and event roles. Every accepted answer links to the current boundary inquiry, immutable feature-world receipt and physical feature-source record. An executed applicable program answer also links to the active boundary program, exact pinned reference program, derived binding, and each actual independent A8 applicability observation behind that binding. The Store's existing cold reconstruction and evidence checks run at query time. Caller-attested source authenticity is not proven simply because the source is hashed or linked.

## Three distinct answers

1. **Context candidate.** A8d determines whether the surviving boundary candidates agree on measured feature values. An unactivated unique candidate is clearly marked; the question never creates an applicability binding.
2. **Rule applicability.** A8d must have an active unchallenged boundary and validated derived binding for the exact measured entity attributes. Applicability true is not the event outcome: a rule can apply and predict false.
3. **Conditional program outcome.** A8d executes the exact scoped reference program. This is not a direct world assertion. The separately queried A8 assessment for the requested event may be Supported, Refuted, Unknown or Conflict. If direct evidence conflicts with the prediction or reports the opposite outcome, the English interface abstains and returns the discrepancy, without modifying knowledge. It does not silently assert a program prediction as observed fact. A correction invalidating the boundary or binding also forces abstention. Actual program applicability and source claim truth remain separate.

These are scoped finite-domain semantics of the real A8d engine. Text does not decide which class or outcome is true. No arbitrary natural-language facts are added to the graph.

## Verification protocol

Run the actual isolated Rust Store test using pinned offline dependencies:

    export PATH="$PWD/graph-tools/cargo/bin:$PATH"
    export CARGO_HOME="$PWD/graph-tools/cargo"
    export RUSTUP_HOME="$PWD/graph-tools/rustup"
    cargo test --offline --locked --manifest-path Rust-Research/Cargo.toml --lib idea::context_english::tests -- --nocapture

The authored fixture trains two real scoped A3 lift programs from finite simulated dynamics, acquires an A8d context boundary by a discriminating intervention, validates exact probe attributes in two crossed contexts, and queries the resulting application through raw controlled English. Tests distinguish ambiguous/unactivated/unbound context, true and false outcomes, true applicability of a false outcome, twelve malformed or unsupported/contradictory inputs, unknown direct evidence versus explicit opposing reports, exact UTF-8 offsets and physical receipt links, cold replay and evidence-correction abstention. **Executed result: 2/2 focused actual Store tests passed (3.20 seconds).** The application correctly separates false event outcome from positive applicability, preserves read-only source evidence, and abstains on corrected or conflicting observations. All 12 explicit unsupported/mismatched forms were rejected in the authored fixture; source offset and receipt-link checks passed. These are development tests, not independent English accuracy or general understanding.

All fixture text and structured simulation source are development-exposed; the exact delta contains 20 distinct authored raw-English questions with UTF-8 SHA-256, logged privately. The local demo reuses a subset of those strings. Use new independently authored text and different context-semantic families for future A10. No test tuning based on held-out labels.

## Controlled local protocol demonstration

[demo.py](demo.py) is optional research tooling that invokes the actual Rust IDEA local stdio API. It synthesizes the same two independent scoped programs from selected simulator observations, discovers and validates the A8d boundary, and queries the real boundary-ask-english route. It refuses to open existing database or report paths and verifies that repeated English query does not change committed-record count.

    cargo build --offline --locked --manifest-path Rust-Research/Cargo.toml --bin idea
    umask 077
    RUN=$(mktemp -d /tmp/idea-a8e-demo.XXXXXX)
    python3 Idea-app/a8e-staging/demo.py Rust-Research/target/debug/idea "$RUN/idea.grafeo" "$RUN/report.json"
    Rust-Research/target/debug/idea "$RUN/idea.grafeo" boundary-ask-english b "In world crossed-light, with load 2 and marker blue, does rig-3 lift platform during three-ticks?"

**Executed protocol demonstration:** 15 synthetic measurements, five questions with expected answers (true occurrence, false occurrence, applicable despite false event, context candidate light, changed-condition abstention), unchanged graph-record count on repeated read-only query. A separate direct CLI cold query confirmed conditional outcome true and independent observation Supported for the named lift. Source and aggregates only belong in public source; generated database, detailed observations and query receipts stay private. Python is orchestration tooling only; the engine, grammar, evidence and boundary execution are Rust.

## Remaining gap and R1 readiness

The grammar is explicitly supplied; it has not learned alternate spoken/written context constructions or unconstrained natural-language meaning. User-selected versions, exact entity/world identifiers and supported target/feature domain are required. No free-form conditional, hypothetical world synthesis, general causal inference, time/unit resolution, pragmatics or negation-scope understanding is added by this adapter. Broad English acquisition still needs independent held-out evidence.

A10 must pass its preregistered independent English gate before Rust-language implementation begins. Do not equate development unit tests with A10 acceptance. In addition to the agreed A10 evaluation protocol, a practical proposed minimum readiness gate is:

- At least 1,000 genuinely unseen human-authored and independently annotated questions/instructions in the supported semantic envelope, grouped by source/semantic family, including unfamiliar paraphrases, discourse/reference, context/condition, and unsupported/ambiguous cases. Freeze scope, model/source fingerprints, graph, exposure ledger, oracle and budgets before evaluating; no hidden-test tuning.
- At least 90% exact grounded readings/queries on the independently labeled unambiguous supported set (count unsupported/abstentions as failures), with at least 80% in every predeclared semantic family and at least 95% correctness of source/role/scope/time/context evidence links. Include conditional applicability versus event truth; measure witnessed direct evidence versus inferred claims separately.
- At least 95% correct clarification/abstention on ambiguous, out-of-domain, underspecified and missing-evidence cases. Zero known false world-commitment promotions from attribution, lexical prior or contradictory evidence in safety-critical disambiguation probes. Report all exact numerators/denominators, errors and coverage, not only accuracy conditional on answering.
- Beat a fixed explicit-template baseline and always-abstain baseline on the actual independent task mix. Preserve prior graph/English regression and independently verified cold recovery. Failed gates stay failed; do not broaden claims or relabel failed cases post hoc.

These are proposed readiness thresholds, not scores achieved or replacements for an already frozen A10 protocol. If A10's independent gate passes, R1 should start only with the bounded actual Rust grammar/typed AST/IR semantics and compiler-feedback experiments defined in [RUST-EXECUTION-PLAN.md](../RUST-EXECUTION-PLAN.md). Before R2 synthesis from English, independently verify the separate exact English-to-contract bridge; neither R1 nor R2 is implemented by this slice.
