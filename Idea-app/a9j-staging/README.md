# A9j — complete bounded typed AST procedural invention

Source: `Rust-Research/src/idea/a9_procedural_invent.rs`. This is a separate, persistent, weight-free acquisition engine. It generates executable typed syntax from a supplied grammar rather than selecting one of the six named A9h quantifier programs. The learner receives a complete finite operational world and measured true/false/unknown outcome for an opaque symbol. It never receives the target AST, a named target family, or unrequested truth labels.

The typed primitives, finite grammar, domain and caller attestation remain supplied. The engine is **not** unrestricted program synthesis, human English understanding, or a proof that a mathematical program is the meaning of an English word.

## Frozen grammar and feasibility

Before testing Rust acquisition, `preflight.py` independently counted the authored finite grammar and domain. The prospective general AST bound was narrowed to the exact two-literal grammar below (derived maximum 21 AST nodes, depth 6; not arbitrary recursive programs) **before testing implementation outcomes**.

| Typed grammar layer | Complete syntactic domain |
|---|---|
| Set | U, R, S; one union or intersection of distinct unordered variables; one directed difference of distinct variables (15 terms) |
| Nat | Cardinality of a typed set term; constants 0, 1, 2 (18 terms) |
| Atom | Equality of distinct canonically ordered Nat terms; directed greater-than of distinct Nat terms; at least one cardinality term (450 atoms) |
| Literal | Atom or one Boolean NOT of atom (900 literal ASTs) |
| Program | One literal; conjunction/disjunction of two distinct literals, operands canonical |

Universe size is nonempty 1–4, with all four independent R/S membership possibilities per element: 340 exact authored worlds, 69 membership-count symmetry signatures. No recursion, arbitrary arithmetic, functions, external data, or identity-specific element predicates.

**Finite completeness:** independently evaluate all 900 literal ASTs on every one of the 340 worlds. Verify exact finite equivalence before quotienting to 182 distinct literal behavior classes. AND/OR are pure Boolean connectives, so substituting any equivalent literal within the domain preserves its behavior. Compose every unordered distinct pair of literal behavior classes with AND and OR (32,942 representative composite ASTs); identical-class pairs are idempotent and already covered. Quotient exact composite behaviors only after independent truth-table checking. This covers all finite behaviors of the explicit two-literal grammar, without enumerating every syntactic equivalent pair among 900 original literals. The final catalog contains **17,496 distinct finite behaviors**, 33,842 generated representative forms including all original literals.

Every class has a canonical representative selected by minimum AST nodes, then canonical JSON lexical order, **only after exact finite equivalence**, with member-count and member-form hash receipt. This is not a ranking of differing surviving behaviors. The catalog is content-addressed, immutable, and cached only as a pure derived artifact; a new runtime reconstructs its exact grammar/domain fingerprint.

The learner evaluates literal ASTs using small finite bit masks; a separate direct interpreter computes actual entity-ID set operations. Composite behavior is independently composed from direct-checked literal truth values, not the learner bitwise operation. All literal membership-signature invariance is independently verified, and Boolean composition preserves it. Therefore active search can score one first-available world per symmetry signature while retaining the same complete selection/tie-break as scanning all 340 worlds. Every activated representative AST is independently directly executed again across all 340 worlds, and every application is directly checked on its exact supplied world.

Bounded catalog work: 4,847,040 literal AST-node evaluations across both interpreters (cap 5 million); 11,200,280 independent composite Boolean checks (cap 12 million); 197,652 learner composition word operations (cap 250,000); 33,842 generated forms (cap 50,000). Actual counters and complete grammar proof state appear in catalog summary. The cap is never a license for partial enumeration. If the full specified catalog cannot be built/verified, activation is impossible.

## Acquisition

The deterministic active experiment chooses an unobserved world maximizing worst-case elimination among distinct surviving finite behavior classes, i.e. `min(predicted_true_count,predicted_false_count)`. The elimination guarantee is explicitly **conditional on resolved Boolean feedback**. Unknown yields no Boolean constraint. A concrete true/false witness candidate pair for the selected world is directly independently executed. The full partition scan is required, with finite symmetry reduction checked and a cumulative logical partition-probe cap of 5 million per inquiry; a budget failure returns explicit abstention, never a partial best candidate. The observation cap is 64.

Once one behavior class survives, confirmation experiments collect both truth outcomes and a confirmed empty restrictor if missing. Activation requires one unique behavior class, at least two distinct confirmed complete worlds, both truth outcomes, a confirmed empty restrictor and no unresolved contradiction. A unique minimum-node AST among different possible behaviors is never enough. The independently replayed representative behavior is exact only within the frozen size-1–4 domain. Application outside that domain is **withheld**, rather than assuming finite equivalence extrapolates.

### Wire interface

The new Store routes are `procedural-catalog`, `procedural-start`, `procedural-next`, `procedural-observe`, `procedural-challenge`, `procedural-status`, `procedural-activate`, `procedural-apply`, `procedural-verify`, `procedural-counterexample`, `procedural-simulate` and measurement-history inspection. Exact Store method names are `procedural_catalog_summary`, `procedural_start`, `procedural_next`, `procedural_observe`, `procedural_challenge`, `procedural_status`, `procedural_activate`, `procedural_apply`, `procedural_verify`, `procedural_counterexample`, `procedural_simulate`, `procedural_measurement_history`. CLI/protocol registration is separate.

```json
{"op":"procedural-start","id":"my-inquiry","spec":{
  "schema":"idea-a9j-procedural-spec-v1",
  "operator_symbol":"opaque-token",
  "closed_grammar_domain_attested":true,
  "operational_domain":"finite_complete_set_world_1_to_4_v1",
  "grammar_version":"a9j-complete-two-literal-set-grammar-v1"
}}
```

`next.selection.experiment` is exactly `{id,world}`, with a complete normalized finite world. Feedback must refer to the current complete selected experiment:

```json
{"op":"procedural-observe","id":"my-inquiry","feedback":{
  "experiment_id":"REPLACE_WITH_EXACT_SELECTED_ID",
  "truth":null,
  "source":{"kind":"caller_attested","measurement_id":"measurement-1","complete_world_attested":true}
}}
```

Truth may be explicitly true, false or null. Measurement IDs are immutable and may not be reused. IDs are local, 1–80 ASCII alphanumeric/dot/dash/underscore bytes. The engine does not authenticate a caller-attested external source; the attestation is an explicit assumption. Status reports survivor count, a small non-selective candidate sample, unique candidate if established, current and historical policies, support, cumulative partition probes and remaining budget.

An application world is:

```json
{"universe":["entity-a","entity-b","entity-c","entity-d"],"restrictor":["entity-a","entity-b"],"scope":["entity-a"],"complete_membership":true}
```

Incomplete membership or universe size greater than four returns explicit abstention. No implicit closed-world completion. A decisive application response has `status:conditional_bounded_operational_prediction`, exact canonical world and input digest, current policy/version, representative typed AST and finite-domain proof, independently checked result, and false human-semantics/world-commitment flags. Verification receives the same exact world request and receipt, reconstructs the immutable acquisition and direct finite calculation, and rejects stale or altered receipts.

Challenge/correction accepts `{world,truth,source,supersedes}`. The optional supersession key must be an active earlier observation in the same inquiry and exact canonical membership world. An unknown on a world withholds that world's evidence, even if another active source reports a Boolean; opposite Boolean measurements on one world block activation/application. Distinct worlds with no consistent grammar behavior exhaust the declared domain. Correction preserves historical labels and requires a new measurement ID. All new evidence stales earlier activated policy versions; explicit reactivation is required.

The source-specific binding layer can inspect the replay-verified measurement history: exact measurement ID, normalized world, truth, source kind, observation key, superseded flag and correction link, plus current activated policy/hash. Simulator and caller-attested source kinds remain distinct. This module itself does not bind any spelling, lexical sense, English scope or source construction to a program.

The separate simulator convenience operation requires a fresh measurement inquiry and uses authored profiles `all_pass`, `any_pass`, `no_overlap`, `has_failed_member`, `all_nonempty`, `exactly_one_pass`, `mixed_required`, `two_pass_and_failure`, `both_overlap_and_external_scope`, `one_or_no_failure`. The latter four have finite behaviors outside every A9h supplied family and cannot be expressed as a single literal in this grammar. The independent imperative controllers count passing/failing/external members. Profile names are provenance checked but never used by the learner to eliminate candidates.

## Persistence, verification and remaining limitations

Grafeo append-only records under `procedural-acquisition:` store the exact spec/catalog/pool fingerprints, every immutable observation request/world/digest/source, replayable complete active partition, correction links and each activated policy prefix with direct finite AST proof. Cold load independently revalidates the catalog, request hashes, source measurements, deterministic choices, old histories and activated program. Application and receipt verification are read-only.

`cargo test --locked --manifest-path Rust-Research/Cargo.toml --lib a9_procedural_invent -- --nocapture` tests exhaustive inventory, independent literal/composition checks, opaque authored controllers, unknown/partition-budget abstention, conflict/correction/out-of-domain behavior, concrete distinguishing counterexamples and actual fresh Grafeo policy-version cold replay.

This is **bounded procedural invention** from supplied primitives, not arbitrary mathematical discovery. The finite behavior catalog is complete only for this exact grammar and domain. Reusable definition promotion and search-library benefit must be a separate measured phase; finite-domain equivalents cannot be generalized to larger sets by implication. No raw English binding or independent human measurement is claimed. No human-language corpus or blind evaluation data is used in this implementation.
