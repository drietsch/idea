# A7e prospective semantic-negation acquisition (toy closed worlds)

**Status:** isolated executable Rust experiment. No canonical IDEA app edits, no external corpus, no neural weights, no independent English benchmark. The acquired rule is conditional on typed, supplied structural proposals and the simulated operational observation channel. It does **not** solve automatic English negation scope.

## Why this follows A7c

A7c can detect a negative morphological cue from registered EWT evidence and propose dependency attachments, but a cue/attachment is not logical scope. In particular, negation of the reporting occurrence differs from reporting negated content; a plan for a negative occurrence differs from negation of the positive plan; quantifier negation is not necessarily universal negation. An affirmative chart graph is not permission to insert a negative proposition.

This experiment supplies abstract frame types instead of pretending the raw decoder resolved them. Every frame has the **same** cue/attachment observation. The additional variable is a typed `Boundary` proposal (matrix, embedded, unknown), supplied by the semantic environment, with explicit limitations. `Unknown` always abstains. The experiment contains no English sentence strings or lexical rules, so it cannot acquire surface grammar or learn that a given English clause is matrix/embedded. The next research step is to acquire that boundary evidence from grounded interaction.

## Supplied operations vs acquired program

Supplied primitives are finite Boolean event observations, attributed report/plan content records, finite populations, logical negation, and universal/existential quantification. The learner's IR distinguishes a report of positive or negative content from the actual event truth. Similarly a plan is an independent content record and not an observed completion. The simulated actual event, report records, plan records and member truth observations vary independently.

Three procedural placements are available: negate outside the outer operator, negate its content, or flatten scope to negate the actual event (a deliberately dangerous hypothesis to be eliminated). They are generated uniformly over four operator families (report, plan, every, some) and two supplied boundary classes rather than assigning a preferred output per frame. The compact Cartesian product contains **3^8 = 6,561** candidate placement programs. A structural `compile` function executes any placement over the supplied IR. No placement is pre-selected, and no preference for shorter/shared rules chooses a truth value.

The teacher is a separate, deliberately simple operational oracle: report/plan observations are directly queried against complete toy logs, quantifier observations are computed by independent population counts. It never calls the learner's compiler/evaluator or sees its hypotheses. This oracle supplies known semantic contrasts in an artificial world; its operational channels deliberately encode the intended toy task. It is not a source of learned English annotation, and its closed-log absence operation must not be used for open-world negation in the app.

The active loop reuses the established IDEA mechanisms in `idea/scope.rs` (balanced worst-case elimination) and `idea/evidence.rs` (immutable observation/counterexample history and replay). A query is selected to maximize the minimum number of candidate programs eliminated by either possible answer, not by reading the oracle's label. Each observation is appended, then the version space is reconstructed. The fully factored procedural rule is accepted only when every family/boundary cell is uniquely identified and equal cells admit a shared rule. There is no activation by simplicity alone; unobserved operators may have candidate disagreement and abstain. A separate cue-only ablation uses a single placement for every frame; it cannot represent both scopes even when cue attachment is identical.

## Reproduction

```sh
export PATH="$PWD/game-tools/cargo/bin:$PATH"
export CARGO_HOME="$PWD/game-tools/cargo"
export RUSTUP_HOME="$PWD/game-tools/rustup"
rustc --edition 2024 --test Idea-app/a7-staging/negation-learning/src/main.rs -O -o /tmp/idea-a7e-neg-tests
/tmp/idea-a7e-neg-tests
rustc --edition 2024 Idea-app/a7-staging/negation-learning/src/main.rs -O -o /tmp/idea-a7e-neg-run
/tmp/idea-a7e-neg-run
```

The standalone experiment requires only Rust and the standard library. `TESTS.txt` and `DEVELOPMENT-RUN.txt` contain the executed development results.

## Results and limitations

- 1,024 possible two-member training worlds/contrasts across operator families and boundaries. Report and universal frames are explored first, then plan and existential frames. Only **14** selected operational observations are needed in this defined experiment.
- 6,561 initial programs, 81 remaining after two families; plan/existential scope is underdetermined at this point, and the learner does not prematurely factor a universal rule. After further feedback, one candidate survives. The shared rule factors to outside for matrix, inside for embedded, across all four families.
- The cue/attachment-only baseline has no surviving placement after the same feedback. Syntax cue evidence alone is insufficient here.
- Exhaustive **6,144/6,144** predictions on separately generated three- and four-member worlds after the rule has been identified, checked against the independent operational oracle. These are unseen synthetic world states, not an external benchmark; report/plan log configurations can recur with different populations, and there is no evidence for unseen operator families or nested attitudes.
- Six unit tests pass: acquire, abstain on underdetermination/unknown boundary, distinguish actual vs reported/planned content, distinguish quantifier scopes on mixed populations, retain conflicting observations, reject all candidates when a counterexample is incompatible with the hypothesis space.
- This is finite enumeration and independent executable checking, **not** a Lean proof or an unrestricted semantics result.

## App integration recommendation (next work, not implemented here)

1. Keep A7c morphology/attachment output as a diagnostic only; never strip cues or adopt the affirmative chart as a negative sentence. Feed prospective `Frame` candidates, explicit operator/attribution identity and boundary alternatives into a semantic learning task, not into factual storage.
2. Replace the simulated oracle with a real, independent source of contrast truth: a small interactive grounded world in which actual events, quoted/reported assertions, planned commands and quantified member observations are explicitly recorded. Human or independently executable feedback should identify the truth channel without supplying the target placement directly.
3. Learn which surface/compositional evidence maps to the boundary/type proposal, keeping unknown and conflicting readings intact. The present `Boundary` is supplied and must not be treated as raw-language knowledge. Establish transfer on unseen formulations/contexts before activation.
4. Persist source, observation IDs, candidate sets, program version, experimental split and contradictory feedback in Grafeo's existing revision and hypothesis ledgers. Re-evaluate the learned program after counter-observations; do not overwrite original feedback.
5. Only when independently supported scope and role/identity provenance agree should the A7c typed reasoner receive a closed scope proposal. Other cases remain pending or abstain. Report or plan content must stay separate from actual-world assertions.

## Development exposure log

No natural-language training or held-out corpus data was opened or generated. This experiment's entire input is authored typed frames and computationally generated Boolean world states. `EXPOSURE.json` explicitly records an empty text hash delta and the deterministic generated-world inventory; individual selected train experiment IDs are in `DEVELOPMENT-RUN.txt`. Do not include these synthetic worlds in any later independent evaluation score.
