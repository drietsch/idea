# IDEA: acquired raw grammar, grounded revision and typed deduction

Implementation in the single persistent Rust/Grafeo application. No conventional LLM weights, no neural name classifier and no theorem prover required at runtime. WordNet remains a separate attributed lexical prior. These are engineering vertical slices and controlled diagnostics, not general English competence.

## A7b — acquired lexical and syntactic candidates

The actual EWT train-only learner is shared by the trainer and integrated application. The companion Grafeo graph contains 19,674 exact forms, 14,116 lemmas, 24,570 readings, 2,966 ambiguous forms, 632 wrapper analyses and 31 enhanced-only analyses. All readings and evidence remain separate from world facts. Cold reconstruction reproduces the pinned canonical training artifact; changes to the registered graph fail closed.

The raw event decoder combines the acquired lexical lattice, multi-document-supported EWT nominal and argument productions and the actual learned Phase33 semantic frames. Strict chart token/nominal anchors constrain grammar search without supplying role labels. An unfamiliar orthographic name is a local mention hypothesis only when compatible with a learned syntactic construction. Semantic roles originate in the learned chart, not a subject=agent rule. Positive active/passive development examples and consistent renaming preserve ordered roles and exact UTF-8 byte offsets. Repeated names are not automatically the same or different people.

New local operations:
- `ewt-lexicon-register ARTIFACT LICENSE`, `ewt-lexicon-summary`, `ewt-lexicon-lookup SENTENCE`
- `a7b-decode SENTENCE`
- `discourse-observe-a7b ID SENTENCES_JSON`, `discourse-role-projection ID`

The original strict discourse mode remains available. A7b persists exact document source, semantic claim candidates and resolved local graph IDs; an unresolved reference is withheld, not asserted. See [decoder development record](a7-staging/decoder/README.md) and [preregistered name contrast gate](a7-staging/name-gate/PROTOCOL.md).

### Independent controlled unfamiliar-name gate: not passed

A separately authored generator was run only after the actual A7b executable, database, sidecar memories, scorer, protocol and exact exposure ledger were durably frozen. It generated 560 contrast groups / 1,600 rows. Exact prior-exposure screening excluded 28 whole common-control groups (84 rows), leaving 532 groups / 1,516 rows. The preregistered novelty gate failed within the common-control stratum (35% exclusion), so the retained diagnostics cannot be presented as a fully independent overall pass. All six nonce-name strata were unexcluded.

| Stratum | Exact candidates / eligible rows | Coverage |
|---|---:|---:|
| ASCII name voice / reversal | 104 / 320 | 32.5% |
| Unicode name voice / reversal | 108 / 320 | 33.8% |
| Mixed name/common noun | 52 / 320 | 16.3% |
| Common-noun controls (screened subset) | 36 / 156 | 23.1% |
| Same spelling, unresolved identity | 0 / 160 | 0% |
| Cross-document isolation | 50 / 160 | 31.3% |
| Explicit distinct same-spelling people | 0 / 80 | 0% |
| **Overall eligible diagnostic** | **350 / 1,516** | **23.1%** |

All 350 emitted candidates had exact predicate, source offsets, role graph and reference-safe result (100% conditional accuracy). There were no unsafe emitted identities or document-ID leaks. The engine withheld 1,166 rows; 103/532 groups were completely correct (19.4%). Controlled unknown ASCII/Unicode name role binding is therefore possible and voice/reversal invariant on the supported subset, but the narrow coverage threshold and full reference competence thresholds were not met. Same-spelling and ordinal-reference cases require a separate acquisition step.

Coverage diagnostics: 661 had no compatible learned semantic chart; 442 lacked a complete evidenced syntax shape; 63 exhausted syntax candidate budget. Only two of six sampled predicate families supported output. This directs the next generic acquisition phase toward broader corpus-backed frame induction, not hardcoding predicate answers from the now-exposed test. All generated rows, including excluded groups, have been added to the cumulative exposure ledger; no second seed or repaired candidate was tested against them.

## A7c — reference and negation candidates

`discourse-resolve-proposals ID PROPOSAL_JSON` executes typed entity/time/scope proposal logic against cold-verified discourse. It requires explicit local identity evidence and doesn't treat matching names or incomplete candidate sets as resolved reference.

`a7c-negation SENTENCE` proposes observed negative morphology and attachment structures without deleting cues or transforming a negated sentence into an affirmative one. Four authored raw probes retained conditional attachments; none established logical semantic scope. This is intentionally not negative entailment or truth assertion.

## A8 — evidence, active observation and revision

The existing A3 procedure learner and actual A8 observation store now work together. The append-only evidence ledger separates passage claims from independently supplied observations and distinguishes **Supported, Refuted, Conflict, Unknown**. A correction supersedes but does not erase the old artifact. Competing hypotheses are compared on actual active evidence, and experiment selection uses guaranteed elimination rather than a learned scalar reward.

A finite controlled lift simulator generated state trajectories using force, acceleration, velocity and height. The engine enumerated 293 conjunctions. Active acquisition needed 8 experiments versus 55 passive (85.5% fewer), acquiring the same procedure; 16/16 distinct development rigs matched. A physically simulated load change produced a counterexample, suspended the old definition and induced a revised procedure with 8 further experiments; 16/16 revised diagnostics matched. All 104 exposure-linked artifacts were independently checked by closed-form trajectory arithmetic after cold recovery. The global revision lost one old-environment result, exposing a real limitation.

The subsequent explicit context wrapper retains both definitions under the same surface concept label. A focused Grafeo test learned separate light/heavy definitions, preserved their different predictions after restart, rejected wrong binding and suspended only the corrected context. Context definitions are currently supplied/attested; the engine does not yet autonomously discover context boundaries.

See [evidence storage](a8-staging/PERSISTENCE.md), [controlled grounding lab](a8-staging/GROUNDING-LAB.md) and [context-scoped applicability](a8-staging/CONTEXT-REMEDIATION.md). These are synthetic development fixtures, not independent human/world evaluations or external sensor authentication.

## A9 — typed executable deduction

`discourse-deduce ID QUERY_JSON` executes bounded positive conjunctive queries over actual persisted passage claims. Variables join on genuine resolved document-local identities, not matching lexical strings. Proof witnesses retain exact source spans and claim IDs. Open references, negative or reported scope, and unsupported premises prevent unwarranted positive deductions. The real persisted development test proved a disjoint-claim conjunction and withheld an unearned cross-claim identity join; a supplied typed identity chain demonstrates the generic join mechanism. This does not yet parse unrestricted English questions or establish causal/temporal inference.

See [typed deduction](a9-staging/DISCOURSE-DEDUCTION.md).

## Verification and next gates

The integrated Rust suite passed 156 ordinary tests, including opt-in registered-prior A7b/A7c/A9 integration tests; all 1,137 earlier coordination and grounded regression cases reproduced. The shared lexical trainer passed three standalone tests. Actual loopback browser smoke verified lexical/decoder/discourse/evidence/negation/deduction operations, cold reload, desktop and 430px layout with no JavaScript errors. The evidence and context tests are controlled development fixtures, not independently evaluated human-language competence.

- Broader raw grammar and cross-sentence binding must be acquired, not supplied by a caller.
- Negative morphology is not logical scope; reported content, temporal events, quantifiers and genuine reference closure are open.
- Real human-language semantic-role and coreference tests require independently screened licensed sources; controlled nonce contrasts cannot substitute for them.
- Typed deduction is not natural-language question compilation. Integrate and independently evaluate the full passage→query→proof path, including nonanswers and contradictory evidence.
- A10 independently measured competence remains open. Rust as a second language (R1–R6) starts after an adequate measured English foundation; architectural work remains documented.

The runtime implementation is Rust-only with Grafeo persistent memory. Formal verification uses permitted development-time tooling; empirical simulation evidence and logical proof obligations are not the same thing.
