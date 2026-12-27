# IDEA A16 — grounded frame acquisition and provisional chart integration

**Status: native authored-simulator qualification, not human English coverage.** A16 addresses one of A15's actual upstream blockers: a physically unknown surface form could not produce a learned-chart verb leaf because no compatible predicate frame existed. A16 now connects a conditionally acquired typed frame to the real Rust/Grafeo application without replacing the historical learned grammar, changing a shared graph, assigning unrestricted English meanings, or using neural-network parameters.

## What runs in the application

The new read-only CLI operations reuse the existing bounded, strict JSON file reader and read-only locked Store. `REQUEST_JSON` and `RECEIPT_JSON` are paths to JSON files, not inline JSON:

```
idea DB a16-frame-acquisition REQUEST_JSON
idea DB a16-frame-relative-propose REQUEST_JSON
idea DB a16-frame-relative-verify REQUEST_JSON RECEIPT_JSON
```

R1 `a16-frame-acquisition` accepts the exact existing A16 frame-acquisition wire: `status` and `activate` operations with `state`; `observe` with `state` and `observation`; `predict` with `state`, `activation` and `query`; and `verify` with those prediction inputs plus its exact `receipt`. The state is a caller-owned capsule `{root,pool,history}`. Its root supplies an exact raw frame scaffold, typed slot sorts and competing authored event concepts, with an explicit teacher-source content pin. The independent teacher supplies the outcome of an actively selected finite experiment, tied to the exact raw phrase, trace, extent and revision. The learner enumerates all typed candidate programs and ordered slot placements, distinguishes SameEvent from PooledRoles, and retains finite-compatible alternatives rather than a score-selected concept. It uses exact disagreement for experimental allocation and A12's separately checked executable role and finite semantics. A history replay must establish an exact ready conditional state before activation; it never trusts a caller-supplied selected model or assertion of readiness. The teacher pins establish exact content and scope, **not** independent external authentication, human word meaning, or truth outside the declared finite authored observations.

R2 `a16-frame-relative-propose` accepts exactly `{state,activation,passage,question}`. It independently recomputes the full R1 activation, including every candidate/pool proof cell, and checks for exact equality. Its provisional frame is deliberately narrow:

- One exact previously unsupported lowercase alphabetic surface spelling and one surviving SameEvent identity. Both raw passage and raw question must contain that exact spelling. No aliases, normalization, invented inflections, tense interpretations or known-prior overwrite. A collision with the historical learned lexical/frame prior is refused. No unresolved WordNet bridge is enabled in this route.
- The supplied raw teaching scaffold must be `[Slot(0), Literal(surface), Slot(1)]` with two entity sorts. The surviving executable role mapping must be `agent -> 0`, `theme -> 1`, independently of the declaration order of role labels. The labels and slot types are supplied by the authored teacher contract; the concept identity and ordered mapping are acquired from contrasts in that declared hypothesis catalog. Reverse mappings, PooledRoles, and multiple surviving identities cannot be cast into the historical active chart's predicate frame. All candidates remain visible in the refusal; none is silently selected.
- The ephemeral provider permits an otherwise unknown V leaf only through physically verified Phase33 learned C/G production records: the active NP–V–NP rule or a single subject/object gap with exact ordered arcs. It creates no grammar production, no support count, no predicate-frame subset or role-transfer permission, and contributes zero new frame score. Historical grammar support counts still rank a bounded, incomplete chart; they do not choose semantic truth. Each retained chart graph keeps exact physical opaque-event role occurrence census and activation provenance.
- The existing A15 checker composes positive indefinite relative-clause candidates with A7 claim-local entities, A9 conjunctive proof witnesses and A12 finite positive witness submodels. The R2 independent postcheck verifies exact opaque event heads, nominal determiner/head ownership, root/relative role direction, physical gap owner, and the precise compatible registered learned pattern for every A15-admitted graph; a missing, weak, duplicate or wrong pattern/argument is a refusal, not an omitted branch. A15's semantic relative adapter is **authored**, and its SameEvent selection is typed, not newly acquired human relative meaning. The new surface is an opaque predicate identity inside this one capsule and receipt, not a resolved lexeme sense or cross-capsule equivalence.
- The receipt binds the request, R1 exact capsule and activation, separate current Store generation, original token spans and registered chart evidence. The verify command replays all of it. A positive witness is conditional on these exact passage/query candidates only. Negative inference, final answers, complete ambiguity or witness census, external truth and persistent graph promotion are explicitly withheld. Both old and new paths remain read-only. The historical prior's physical graph is not modified and the previously separate A12 learning roots are not merged.

## Measured qualification

Native Rust `1.101.0` (`4fe83d837d4fb63f0c49e9bf5c74ea07cb8ced25`), exact locked offline build `cargo build --locked --offline --bin idea -j2` succeeded (optimized dev, 7m58s). Base revision `e8c45c381726defcfa6630c08ae8cfd184c544d7`. Native SHA-256 `d114985e81795abb4d781914779ebc9582e07b98adb49b3ef53b6d684fdd3b6b`; R2 core module SHA-256 `9adbfe903fe23e70e836f81375063571d3753b262bb289785711df292cba8d40`; R1 core SHA-256 `10e7de99f6fc62f60f03e8364ed8d03a96887b2e75bc5d11d86187f964905706`.

### R1 isolated independent qualification (before chart integration)

- 11 actively selected independent authored teacher observations; 184 exact candidate/pool proof-cell checks.
- 25/25 exact conditional held-out predictions; 11 appropriate abstentions on unresolved/open conditions; all six malformed held-out requests refused. No claim beyond the finite declared authored simulator domain.

### R2 actual registered-chart, independent fresh authored qualification

The independent assessor froze 17 fresh raw passage/question pairs and four independently generated R1 roots before observing the R2 executable results. No A15 frozen pilot cases were reused as novel examples, no new corpus data was fetched, and no output-driven tuning or denominator change occurred. Data are authored finite operational cases, not human-language benchmark samples.

| Fixed cohort / check | Exact outcome |
|---|---:|
| Fresh eligible positive raw pairs | **5/5** exact conditional positive witnesses; no wrong witness |
| Passage and question typed graph checks (positive cohort) | **10/10** exact candidate graphs |
| No-positive controls | **12/12** no positive witness |
| Additional R1 roots, raw candidate models | 4 roots; 32 models |
| Selected-only teacher acquisition | 15 observations; 19 exact active prefixes |
| Candidate/pool and selected-observation check cells | 256 + 120 exact |
| Exact R2 receipt verifications | 16 |
| Hard stale/tamper refusals and original historical replay | 6 refusals; 1 exact historical replay |
| Native route calls (main assessment) | 119; 17 prior A15 baseline calls |
| Existing A15 read-only output compatibility | 17/17 exact across prior/current binary and before/after |
| Public v7j disposable prior graph | 19/19 nonlock files exact; 2,329 logical records unchanged |

The 12 no-positive controls explicitly comprise two typed semantic executions with no witness; one nonrelative pair outside the admitted slice; six unsupported raw cases (three exact-surface refusals including a one-sided occurrence, three unsupported composition); and three incompatible activations (two structured reversal/alias refusals, one hard existing-prior collision). No absence of a witness is asserted as falsehood. The five positives covered fresh opaque forms in root and relative child roles, repeated exact physical occurrences, distinct same-class identities and Unicode; all went through actual registered chart derivation and existing A15/A9/A12 conditional proof execution. Registered public v7j logical generation SHA-256 `1013bd8ec722546843120e1d95489d1fe96545a25abc220fb34a9df892276135`. Independent public-safe aggregate SHA-256 `56c600ace95b97455a0ad18456914993940e3fc6c2c7cbf4006d1c0fefda9ed9`.

An additional descriptive paired baseline recheck of the same five eligible positives against A15 (not a new independent split) had 0/5 witnesses and both raw chart sides retained zero candidates for all five. R2: 5/5 exact conditional witnesses. This isolates an improvement to lexical-frame admission for this authored slice, not an unrestricted language coverage percentage. Supplementary aggregate SHA-256 `dbce5367265cf31564756a1954950eb5637b00d76e9fbda6efdf3da59aab542f`.

Independent adversarial review separately compiled the final exact R2 projection helpers with the actual tokenizer: six authored test groups passed including valid active/WH/relative gap directions, reversed/unowned/missing roles, wrong relative owner and marker, tampered anchor bytes, omitted/duplicate/weak exact learned-pattern evidence, and resource-refusal/no-positive handling.

Full exact native regression suite: `cargo test --locked --offline --lib -j2` passed **453/453**, no failure, ignore, or filtered case (7m27s optimized compilation; 20.64s test execution). All three new A16 R2 unit tests passed, including omission, reversed/unowned role arguments, unknown/pooled/ambiguous role projection, and omitted registered pattern refusal. Test executable SHA-256 `22def35e682b76069000b43ec230f786dd7a07a7ebfde7af6d761f064decd8ce`. Exactly seven existing tracked authored fixtures from the public base were available; no corpus was fetched.

## Remaining gates

This milestone is intentionally smaller than real English comprehension. The scaffold, role labels, concept inventory and finite teacher/world correspondence are supplied under an authored contract; acquisition is not independent external meaning discovery. R2 supports only a particular supplied active frame with exact spelling, not arbitrary verbs, inflections, voice, arity, multiple competing readings or unknown noun concepts. Historical Phase33 derivation remains top-two and incomplete; A15's relative composition is authored and current finite A12 witness models are internal conditional constructions, not proof of facts in the world. The capsule remains caller-owned and read-only, not a persistent learned graph root or a merged generation. A future acquisition of relative restriction/gap meaning must use independent distinguishing grounded contrasts rather than assume `.nmod` itself determines a semantic operator. Real human-English coverage must be measured independently against a rights-, novelty-, custody- and oracle-qualified human dataset. None of these authored results qualifies that gate or the later autonomous Rust-coding goal.
