# A9q — learned procedural morphology and question syntax

## What changed in the real application

The Rust/Grafeo application now acquires reusable suffix-edit procedures from observed noun paradigms, preserves lexical exceptions and alternative readings, acquires typed question grammar from explicitly attested syntax observations, and composes new lexical and grammar candidates without neural weights. All of these APIs are part of the one application; source provenance, exact replay and abstention are first-class. They do **not** make a world assertion, select a WordNet sense, or answer a question before meaning and scope are grounded.

## Real annotated development evidence

The independently implemented source auditor accounted for the complete previously exposed Universal Dependencies English-EWT r2.18 **TRAIN** annotations (12,544 sentences, 540 original documents, 204,578 regular basic tokens). The application and auditor agreed on all 26 directly comparable morphology counts, including 2,314 distinct full plural readings (8,253 occurrences), 255 reusable edit rules, and 49 rules with explicit training exceptions.

The fixed internal whole-lemma split produced 363 correct unique predictions, 7 incorrect unique predictions, and 9 ambiguous abstentions out of 379 development lemmas. That is 95.78% correct unique overall, 98.11% conditional accuracy at 97.63% unique coverage. This is a developmental test within already exposed TRAIN data, **not an independent language assessment**. The acquisition algorithm uses discrete edits and exact supporting examples/documents, not weights for semantic content.

The actual application proposed unique provisional `cubes → cube`, `spheres → sphere`, and `cylinders → cylinder` readings from learned procedures. It retained competing verb evidence for `objects` and withheld it, vetoed known conflicting paradigms, and preserved WordNet noun senses separately without selecting a meaning. Eleven authored probes, four exact receipt replays, four tampered-receipt refusals, and byte-identical read-only graph replay passed.

A separate targeted syntax audit found 13 forward `how`–`many` pairs, 11 adjacent pairs in 10 documents, and 68 structural groups, of which 10 had multi-document support. It produced three exact bounded typed whole-tree observations in three source documents with three distinct topologies. **No complete matching question layout had reusable support.** The source-backed graph therefore retained 10 partial patterns and 3 typed observations without promoting any complete grammar/scope or answer. Local probes produced two edge candidates for `How many blue circles are there?`, one for `How many cubes are there?`, and two for `How many blue circles are there in each box?`; each replayed exactly and remained partial. The private root graph grew from 5,703 to 5,708 records and cold replay preserved all 16 non-lock graph files. Core logical SHA-256: `397fe177baac97aad5135f92499033d298a5c16f322655b93c38435d3d624951`.

## Authored operational integration

With two explicitly authored typed teacher observations, the grammar learner proposed one newly recombined question and safely withheld four authored controls. This does not claim acquisition from independent human annotation. The composed runtime accepted two additional conditional question candidates containing the initially unsupported plurals `cubes` and `cylinders`; all five authored requests replayed exactly. Three box-relative, visibility and negation controls were withheld at the predeclared lexical-composition budget, **not because their semantic scope was solved**. Tampering and unexpected answer labels were refused. There is no automatic human semantic interpretation, complete language layout, program acquisition or answer inference from these tests.

The serial research RPC transport remediation also passed 15 authored mock checks, 122 actual authored RPCs and 61/61 paired semantic-receipt comparisons, with at most one live child process and unchanged graph bytes. This establishes transport parity in those authored probes, not a proven cause for the earlier independent-run failure or a new independent result. The old independent gate remains terminal and was not rerun.

## Run and restore

- [Latest reviewed full public Grafeo seed](snapshots/v7j-public/README.md) (2,329 reviewed root records; exact compatible source and direct ZIP/part-only restoration instructions).
- [A9q reviewed structural prior, attribution/license and registration instructions](a9q-source-evidence/NOTICE.md). The structural aggregate is included; raw TRAIN text and source packets are not published. The current source was verified with the approved private complete development graph. The public snapshot's filtered lexical source is intentionally distinct and does not recreate the private morphology diagnostic denominator.
- [Procedures and authored morphology smoke](a9q-morphology-staging/README.md), [typed grammar](a9q-staging/QUESTION-GRAMMAR-IMPLEMENTATION.md), [lexical/grammar bridge](a9q-question-candidate-staging/ACQUIRED-QUESTION-CANDIDATE.md), [partial source graph](A9Q-LOCAL-QUESTION-PRIOR.md).
- [Source rights and prospective evaluation](a9q-source-preflight/RIGHTS-AND-SOURCE-PREFLIGHT.md), [prospective evaluation protocol](a9q-source-preflight/PROSPECTIVE-EVALUATION.md).

These regression/evidence scripts which depend on prior private exact development graphs or source packets are included as source-only research artifacts, not standalone public benchmark runners. No private research database is embedded in the repository. The public v7j archive remains a verified quick-start seed; use a separate data directory for work and preserve source compatibility pins.

## Next research gate

We now have a concrete mechanism for learning a previously unsupported word form and recombining it in a typed question. The limitation is **whole-question grammar and grounded scope**, not the ability to store knowledge or score strings. Next: derive reusable, independently justified grammatical composition from more distinct source groups; treat local evidence as partial constraints and retain competing completions, rather than stitching unrelated trees. Acquire scope by independent interventions with explicit observable differences, then measure complete raw-English understanding on newly qualified, untouched human examples. A distinct prospective population and resource qualification are required before any new independent run. Do not start autonomous Rust coding before a credible independent English-competence gate passes.

## Build and verification

The final integrated Rust build succeeded and all 196 native library tests passed. A first actual integration attempt caught a truncated constant pattern identifier; it was corrected to the exact reviewed 64-character ID and registration now validates all four required pattern IDs before storing anything. The complete source-backed integration was repeated on a pristine clone, including exact record and proposal replays. The failed initial attempt is retained privately as diagnostic evidence. The final binary also passed seven real loopback HTTP calls and two blocked write attempts; the stored graph bytes remained unchanged. This verifies the actual app transport and embedded UI resources, not full rendered browser interaction. No independent new English case or label was acquired in this phase.

The full locked Cargo suite subsequently passed all 279 ordinary tests, plus the opt-in historical import test (1,137 earlier coordination and grounded cases). Total: 280 tests, zero failures. The next phase is specified in the [proof-carrying compositional syntax plan](A9R-COMPOSITIONAL-SYNTAX-PLAN.md).
