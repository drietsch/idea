# A10: one scoped question interface across acquired executable policies

**Bounded actual Rust/Grafeo application consolidation, not unrestricted English competence.** Previously the caller had to choose an internal A9x, A9y or A9z command and policy ID. The additive A10 `question` entry point accepts a single raw English question, an explicit observation ledger/world and optionally a physical extent. It independently inventories every eligible persisted policy root and child, proves applicability or a sound exclusion, evaluates every current admissible raw model with exact scoped evidence, and requires complete same-scope unanimity. It does not choose the first successful result, rank alternatives by scores, or treat a lexical/syntax guess as authority. The old `ask` behavior and existing learned policy contracts are retained for legacy callers.

## Real application entry points

```sh
idea DB question REQUEST_JSON
idea DB verify-question REQUEST_JSON RECEIPT_JSON
idea DB question-serve
idea DB question-inventory
```

A local request has exactly the following shape, without internal policy or model IDs:

```json
{"question":"Did each silver tile leave and return to the north bay during the watch?","scope":{"ledger":"<observation-ledger-id>","world":"<world-id>","extent":{"kind":"interval","interval_id":"<verified-scope-id>","start":0,"end":4}}}
```

The ledger and extent must refer to actual current stored evidence. Point extents use the exact ordered tick identifiers, not guessed numeric times. If an extent is missing, unverified, ambiguous or does not bind the raw question, the engine withholds rather than silently narrowing a meaning. `question-serve` is a bounded local JSON-lines read-only operation allowlist, not a public network deployment. The exact complete receipt is independently replayable against the current graph generation; stale or tampered receipts refuse. The private audit-only full Book export is not exposed through the service.

## Actual prospective fixed gate

The complete existing authenticated inventory was three A9x point-event roots, one A9y compositional point-factor root and one A9z interval-factor root. The private pre-adversarial graph started at 11,228 records. In a separate disposable main branch, one previously authored partial evidence ledger was rebuilt exactly, yielding 11,264 records. All main and adverse question runs held the actual committed graph read-only, with all 27 nonlock graph/companion files unchanged between their exact pre/post generation checks. Original clean graph unchanged. The prior 12 questions (three whole point frames, three recombined point frames, three full interval questions and three partial-coverage interval questions) used the exact archived simulator evidence and reference outcome; all were fixed before this candidate's first question output.

| Actual gate | Result |
| --- | ---: |
| Prior raw scoped questions | 12 / 12 |
| Fresh process exact receipt replay | 12 / 12 |
| Exact current receipt verification | 12 / 12 |
| Prior legacy receipts, before and after | 24 / 24 |
| Adverse control categories | 12 / 12 |
| Measured A10 service requests | 52 / 64 cap |

Three whole-point questions are genuinely supported by both exact A9x and A9y policies: their separate raw model identities remain in the receipt, with same-scope executable unanimity. One partial-coverage question has a uniquely bound physical scope and correctly remains unknown. Tested corrections included stale relevant prior point-source and proof-generation pins, explicit interval exclusion of genuinely stale but irrelevant point policies, a new never-activated inquiry with no authority, an acquired factor policy genuinely admitting both true and false raw models, conflicting teacher evidence, two exact competing interval extents, explicit scope mismatch, missing coverage/manifest, receipt tampering and strict bounded transport rejection/recovery. The two-scope control preserves all eight raw rows and both interval identities rather than selecting a name or answer.

No separate genuinely conflicting live *cross-policy* model pair was newly acquired in the precommitted domain; the eight-model disagreement is within one actual learned factor policy. The >32-root or aggregate-model caps were not exercised by injecting fake policies; authored reducer and native cap tests are separate from the actual transport cap. User-selected resolution of multiple scopes is a subsequent phase; current A10 properly refuses. These limitations are not evidence of human English failure or success beyond this bounded task.

## Work, performance and verification

A complete committed Book census and physical/semantic provenance were authenticated on each query, under one immutable read-only generation. The existing source-defined mathematical grammar catalogue was independently initialized under its existing static generation limits, with that first-build cost included in actual cold latency. Request-local exact typed proof/scene/training-vector memoization is scoped to the locked generation; no final answer or cross-generation result is cached. Existing distinct history, full Book and raw alternative caps were unchanged. The actual highest counted interpreter proof/typed truth evaluations across the measured question cases were 197,845 (250,000 cap); highest retained exact serialized pin/cache bytes 5,305,384 (32 MiB cap). Full exact receipt size cap 2 MiB. No partial authority on resource failure.

- Warm measured p95 **3.887 s** (11 warm questions, cap 5 s); first cold **4.461 s** (cap 30 s); fresh process first question 4.229 s.
- Peak measured service RSS **378,272 KiB** (cap 768 MiB), all performance gates passed.
- Actual frozen binary SHA-256 `4afe6dffcd2680c68ccda92cdb76b835cc363df7a3e45f05616928ea566ef1af`; candidate freeze SHA-256 `89a35d5fad086ac29c29e6adff353c7c8a4698391986f6dcaf90048c70c1d0ee`; 184 pinned source paths exact after execution. Actual driver summary SHA-256 `085f22ee534242c940d7bea22e1c03cf51cc3ae6a1827203b724afbfa3bacd77`.
- [Prospective plan](a10-unified-question-preflight/PROSPECTIVE-PLAN.md), [integration contract](a10-staging/root/INTEGRATION.md), [actual gate driver](a10-staging/evaluation/actual_gate.py), [independent audit](a10-staging/audit/README.md). Private exact prior semantic policies, source fixture and Book exports are not public. The [reviewed public fast-start seed](snapshots/README.md) remains separate and does not contain all current authenticated research policy/evidence records.

An independent prior Book audit rechecked all 11,228 records, five historical policy roots, three reusable definition proofs, six acquisition histories and seven activation proofs before any A10 outputs. The original frozen audit had a wire-path-only gap: the interval adapter retained the complete ordered interpretation inventory at its explicitly declared `groundings[].interpretation_inventory` path rather than duplicate it at the top level. A [separate transparent audit remediation](a10-audit-remediation/README.md) independently resolves that exact path and validates every ordered raw candidate and proof; six altered/resealed path, omission, order, operator and truth controls all refuse. The complete independent post-audit verified nine committed Book generations, all 35 full query receipts, all 12 current verifications/cold replays, 24 legacy regressions and all 12 adverse controls, without invoking or changing the frozen actual candidate. Full audit SHA-256 `942c1d31d10fc7da87e24777f33a556c129befddf44843e2998610cdd4197720`; independent freeze/cap audit SHA-256 `a2fecceecd77357f95d7acb22e150e861f2acd3b2e1b0d3a1295ecd761ee5588`.

All 457 ordinary native Rust tests passed, including the eight new A10 scoped-authority and work-meter tests; one separate opt-in historical import/regression (1,137 earlier cases) also passed. **458 native Rust tests total.**

## Remaining work

A10 is an actual unified scoped interface for the previously acquired bounded English procedures, not independent human-English understanding. The separate authored answer-blind clarification design will make the assistant ask about the missing grounded referent (or required observation) rather than ask a user to choose a policy or truth label. A selection must freshly evaluate an exact physical scope without becoming a training label. Independent human-language testing remains separate and requires an appropriately licensed immutable dataset plus group-level novelty and evidence controls. Rust-language acquisition begins only after a credible independent human-English competence gate.
