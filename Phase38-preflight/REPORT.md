# Phase 38 — executable, versioned meaning revision
**Result: all five preregistered gates passed.** Independent synthetic world, not a demonstration of unrestricted English.

## What was discovered
- The engine entered a second context with the six old executable concepts and actions. It first tested the inherited programs, without being told which had changed.
- Two counterexamples invalidated cabin and institutional-office definitions. The engine synthesized a new cabin threshold (40 rather than 60) and added the appointment requirement to the institutional office branch. Physical office, house, enter, hold and vacant behave as before; four full programs were retained byte-for-byte, and only the office and cabin programs were replaced in the new context.
- It discovered the action procedure `rent = enter AND office AND vacant`, calling all three existing named executable definitions. The labels and primitive observation fields, finite program grammar and context names were supplied; the target programs and invalidations were not supplied to the Rust learner.
- 1,024 training observations, 15 distinguishing experiments, 23 additional counterexamples, two inherited falsifications, four inherited revalidations and three newly synthesized whole-training validations; 8,010 oracle outcome checks. Counts prioritize verification, never determine truth. A separate simulator implements the policy.
- Context-dependent definitions are persisted in Grafeo. Two supersession edges link new and old cabin/office definition versions. Unchanged programs share content-addressed definition records; named procedure calls resolve within the selected context. Both Phase 36 and Phase 37 prior graph files stayed byte-identical.
- Local semantics are explicit: if a house made of wood measures 50 square units, old-context cabin can be true and new-context cabin false. Unknown context abstains where the consequences disagree. New rent knowledge is unavailable in the old context, so it abstains for all unknown-context rent questions.

## Independent tests
- 2,048 new simulated worlds after source, graph, executable and protocol freeze: 26,624/26,624 explicit-context results correct.
- 14,336/14,336 unknown-context results correct, including 2,273 abstentions (53 cabin, 172 office, 2,048 rent).
- Separate Python executor evaluated every stored procedure and both context views, checked falsifying observations, and exhaustively verified cabin implies house over 1,536 finite representative valuations per context under explicit observed invariants. This proves a conditional property of these procedures, not the empirical validity of a human definition.
- Three native tests passed. Fresh-process Grafeo restoration and repeated evaluation output byte-identical. Freeze verified after test.

## Next limitation
This is programmed simulation, not natural-language grounding. The learning grammar was supplied. The next step is to let the learner invent typed relational/numeric procedures from raw observations/interventions, then connect language through reusable programs rather than learned sense scores. This is the intended distinction from a neural-weight model.
