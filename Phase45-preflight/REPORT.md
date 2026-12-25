# Phase 45 — A coordination production acquired through active inquiry

**All five preregistered gates passed in this controlled synthetic experiment.** Unlike earlier phases with the AND/OR mapping already specified, the learner started with all 16 possible two-input Boolean truth tables and four possible explicit-reference/distractor binding schemes per connector. It was never told the word-to-table or binding mapping. A supplied frame identifies the subject, two attribute slots, connector, explicit comparison reference, and distractor; the comparison primitive is equality. This is productive operator and binding acquisition, not yet full syntax induction.

## Learning

The Rust system began with 64 candidate executable programs per token. On 32 unlabeled possible training-world observations (16 each for and and or), it independently selected feedback requests using worst-case elimination of hypotheses. An external synthetic teacher returned Boolean feedback on each requested observation, not the grammar or truth table. Each active observation halved the relevant hypothesis set, 64 → 32 → 16 → 8 → 4 → 2 → 1. Six observations per connector recovered its exact truth function and both explicit-reference bindings: and=8 (true only when both equality inputs are true), or=14 (true when at least one is true). The numbers are bit encodings of executable truth tables, not learned weights. The passive fixed-order comparator required 26 inquiries to reach the same two programs versus 12 active, **53.85% fewer**. All inquiry choices and teacher feedback were independently checked over the entire hypothesis universe.

The exact acquired productions and linked inquiry evidence are persisted in the native Grafeo graph, recovered in a separate process, digest 9f625c737fa31189b2568c5d54094103a33f33a102d04d4c51c00c40ad1786a2.

## Independent frozen synthetic test

After immutable source/executable/graph/teacher/protocol freeze, generate new attribute pairs, entity names, two question paraphrases, and all 3^4 known or unknown comparison combinations. No test label enters inference.

- **972/972** typed frames, operator tables, and reference bindings correct on material/shape, texture/pattern, weight/height; all new relative to the color/size training pair.
- **648/648** determinate truth results correct; **324/324** appropriately unknown. Of **540** cases with missing explicit-reference evidence, the acquired program produced the correct determinate or undetermined result in every case.
- **32/32** unsupported connector and malformed frames correctly abstained without inventing a rule.
- In total **1,004/1,004** expected outcomes, including abstentions. This deliberately constructed test is synthetic, not a performance claim on human-authored English. Two paraphrase frames are supplied, not acquired.
- A separate cold process emitted byte-identical results. Independent Python truth/binding oracle reproduced every active/passive inquiry and all held-out programs; full Rust suite 73 tests.

## Gates

1. At most 16 active feedback requests and >=25% fewer than passive: **12 vs 26, 53.85% fewer**.
2. >=95% exact expected answers on 972 novel composition cases: **100%**.
3. >=95% correct typed programs: **100%**.
4. 100% missing-evidence truth/abstention and unsupported syntax abstentions: **540/540 and 32/32**.
5. Native tests, cold graph, independent checks: **pass**.

## Limitations and next question

No classic LLM, learned continuous weights, neural attention or statistical token ranking. This is a finite discrete search over supplied primitive equality and possible typed program templates; the inquiry teacher is a simulator, not human English data. The target sentence frame and two possible comparands are supplied, and the test worlds remain controlled. Supervaluation gives the correct determinate answer when all completions agree, and abstains when they do not. This does not discover arbitrary grammar or prove open-world English understanding.

The next milestone should acquire the *structure of the sentence frame* itself, not just its operator and referent bindings, and generalize to multi-attribute coordination and nested shared scope. Exposed NLVR, CLEVR-Humans and GQA validation can diagnose gaps but are not independent re-tests. A new licensed human-language grounded benchmark or a separately held-out independent controlled syntax experiment is necessary. Phase44's coverage and parse/answer bottleneck remains open.
