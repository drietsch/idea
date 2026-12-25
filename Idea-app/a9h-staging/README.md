# A9h — acquire finite quantifier programs from operational observations

Source: `Rust-Research/src/idea/a9_quantifier_acquire.rs`. This is a separate, persistent weight-free learner. It does not modify the A9e raw-English candidate or infer a quantifier from its spelling. The caller supplies an **opaque operator symbol**, a closed hypothesis-domain attestation, and complete operational set worlds. The learner chooses distinguishing experiments, receives true/false/unknown outcomes, and retains only programs consistent with confirmed evidence.

The hypothesis space itself and set primitives are currently **supplied**, not invented. The finite simulator is authored and its labels are independent executions of a supplied toy controller, not human English semantics or real-world observations. This stage therefore learns which executable procedure matches the operational feedback **within the declared domain**; unrestricted quantifier semantics, raw English binding and program-space synthesis remain subsequent research.

## Candidate domain and active experiments

Let (R) be the restrictor set and (S) the scope set, each a subset of a supplied nonempty finite universe.

| Candidate | Executable criterion |
|---|---|
| `forall_restrictor_implies_scope` | (R \setminus S = \varnothing) |
| `exists_restrictor_and_scope` | (R \cap S \ne \varnothing) |
| `no_intersection` | (R \cap S = \varnothing) |
| `exists_restrictor_and_not_scope` | (R \setminus S \ne \varnothing) |
| `nonempty_forall` | (R \ne \varnothing\) and (R \subseteq S) |
| `exactly_one_intersection` | (|R \cap S| = 1) |

Nonempty-all is an explicit competing hypothesis so the classical universal is **not** preselected over existential import. Exactly-one is a competing cardinality explanation for observations initially consistent with ordinary existence.

The deterministic experimental pool enumerates all independent (R,S) membership states for every element of universes of sizes 1, 2 and 3: (4+16+64=84) worlds, including empty restrictors. The unknown operator is not associated with a program when the inquiry starts.

For each unobserved world, partition surviving programs by their predicted truth. Choose the world maximizing `min(number_true, number_false)`, stable pool order as tie-break. The returned `guaranteed_elimination` is conditional on a **resolved Boolean feedback label**; unknown/null does not eliminate any hypothesis. Once only one candidate survives, explicit confirmation experiments collect both truth outcomes and an observed empty restrictor if still missing. Activation requires one unique surviving family, at least two distinct confirmed worlds, both truth outcomes, a confirmed empty restrictor and no unresolved same-world contradiction.

The learner implements set operations. A separate direct traversal of the supplied finite universe independently checks every surviving family, selected partition, activation history and operational prediction. The authored simulator is a third imperative controller that counts passing/failing members; its profile is part of measurement provenance but never used by the learner to eliminate candidates. The independent checker validates executions relative to supplied assumptions, not a proof of human semantic correctness.

## API

Store methods use exact JSON types. CLI routes take the inquiry ID and JSON file(s); JSON-lines serve requests use the following shape. All IDs are 1–80 ASCII alphanumeric/dot/dash/underscore bytes and local to the inquiry/world.

```json
{"op":"quantifier-start","id":"my-inquiry","spec":{
  "schema":"idea-a9h-quantifier-spec-v1",
  "operator_symbol":"opaque-token",
  "closed_hypothesis_domain_attested":true,
  "operational_domain":"finite_complete_set_world_v1"
}}
```

`quantifier-next` returns the selected experiment (if any), its exact world, guaranteed elimination and competing predictions. Use the returned `selection.experiment.id` and an explicitly observed outcome:

```json
{"op":"quantifier-feedback","id":"my-inquiry","feedback":{
  "experiment_id":"REPLACE_WITH_EXACT_SELECTED_ID",
  "truth":null,
  "source":{"kind":"caller_attested","measurement_id":"measurement-1","complete_world_attested":true}
}}
```

Truth may be `true`, `false` or explicit `null` for unknown. Do not select a convenient label or supply the intended program name as the operator interpretation. Feedback must refer to the current deterministic selection, and a measurement ID cannot be reused. `quantifier-status` shows survivor candidates and support. `quantifier-activate` explicitly activates a uniquely supported procedure.

```json
{"op":"quantifier-apply","id":"my-inquiry","world":{
  "universe":["entity-a","entity-b","entity-c"],
  "restrictor":["entity-a","entity-b"],
  "scope":["entity-a"],
  "complete_membership":true
}}
```

For a complete supplied world, application returns a conditional operational answer only with a current active program and no unresolved conflicting/unknown evidence. It validates unique set elements and membership within the universe. A partial world is explicitly withheld, not completed by a closed-world default. `quantifier-verify` receives the same `world` and exact prior `receipt`; it checks the current version, structured input hash, canonical world, full history, activated program and independent calculation. Verification of an abstention is distinct from verification of a predicted Boolean result. Application and verification are read-only.

For an external challenge or correction, use `quantifier-challenge` with `feedback` containing an exact world, explicit truth, source, and optional `supersedes` observation key:

```json
{"op":"quantifier-challenge","id":"my-inquiry","feedback":{
  "world":{"universe":["entity-a","entity-b","entity-c"],"restrictor":["entity-a","entity-b"],"scope":["entity-a"],"complete_membership":true},
  "truth":false,
  "source":{"kind":"caller_attested","measurement_id":"measurement-2","complete_world_attested":true},
  "supersedes":null
}}
```

The observation graph is append-only, under `quantifier-program:`. Multiple consistent observations on the same canonical world count as one confirmed world, not multiple votes. Any active unknown for a canonical world withholds that world's label, even if another active source reports a Boolean. Opposing active Boolean labels flag a same-world contradiction and block activation/application. Distinct worlds with no consistent candidate produce `no_surviving_program`; no automatic hypothesis invention or confidence weighting hides that failure.

Correction must use a new measurement ID and identify an active earlier observation in the same inquiry and exact canonical membership world. It appends a supersession link, preserves both historical values, and recomputes the confirmed evidence and hypothesis version space. **Any** new evidence after activation stales the prior policy; the caller must explicitly activate a new version after support is sufficient. Old receipts are rejected as current predictions even if the learned family is unchanged. Grafeo cold load replays exact root source assumptions, append order, observation request hashes, source label replay, active selections, supersession links and every policy version.

For a controlled simulator demonstration only:

```json
{"op":"quantifier-simulate","id":"toy-acquisition","spec":{
  "schema":"idea-a9h-quantifier-spec-v1","operator_symbol":"opaque-token",
  "closed_hypothesis_domain_attested":true,"operational_domain":"finite_complete_set_world_v1"
},"profile":"all_pass"}
```

Available authored profiles: `all_pass`, `any_pass`, `no_overlap`, `has_failed_member`, `all_nonempty`, `exactly_one_pass`. This convenience operation requires a fresh measurement inquiry and learns from the simulator-selected observations before explicit activation. The profile is an authored operational controller, not an English label. A caller-attested source does not prove the provenance of any external physical measurement.

## Verification

`cargo test --locked --manifest-path Rust-Research/Cargo.toml --lib a9_quantifier_acquire -- --nocapture` tests all six operational profiles, the deterministic first split, 504 declared-pool regression predictions, additional larger authored worlds, unknown/conflicting evidence, out-of-domain exhaustion, wrong experiment, bad simulator measurement, duplicate measurement, invalid correction, invalid membership, forged/stale receipts and Grafeo cold restoration with historical policy versions.

`quantifier_smoke.py` exercises the **actual CLI/protocol**, complete acquisition of six opaque symbols, independent Python cross-checks of four authored size-four operational worlds each, exact cold replay, challenge/correction and stale receipt rejection, and logical/physical database integrity. Use only a disposable copy. It appends the intended acquisition and correction records and separately checks that application, verification and cold read-only replay mutate nothing.

No human-language corpus or independent evaluation set is used. All authored operational strings, IDs, synthetic worlds and private traces are tracked in the separate exposure/evidence archive. Public source distribution does not include frozen candidate graphs, private ledgers or benchmark state.
