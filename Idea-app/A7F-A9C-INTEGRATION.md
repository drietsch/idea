# IDEA: acquired roleset semantics, persistent scope/context learning and actual question execution

The following slices are integrated into the unified Rust/Grafeo application. There are no conventional LLM weights and no generic grammatical-subject-to-Agent or PropBank-ARG0-to-Agent assumption. The prior v7d release remains compatible; private continuing state is versioned separately.

## A7f: acquired frame-based event candidates

The actual decoder combines the acquired EWT lexical and syntax evidence with the earlier human-annotated 4,796 PropBank frame patterns. It constructs ordered local argument candidates with exact UTF-8 spans and roleset-specific labels. Complete observed frames are distinct from partial-role observations. Nominal-category projection is allowed only within the independently licensed syntax shape, and exact UPOS support is reported separately. Opposing candidate mappings, limited document support, unknown references and unsupported structures remain explicit.

New official PropBank frames v3.1 metadata is stored in a separate immutable Grafeo companion with source license and exact fingerprint:

| Metadata | Count |
|---|---:|
| Source XML files | 7,311 |
| Rolesets | 10,687 |
| Roles | 27,084 |
| Aliases | 15,575 |
| Explicit VerbNet links | 13,554 |
| Roles with competing thematic labels | 870 |
| Incomplete link | 1 |
| Example sentences retained | 0 |

The importer was rebuilt independently byte-identically, two importer tests and the actual Grafeo cold-reconstruction test passed. The application preserves roleset-specific descriptions and original explicit thematic-link alternatives rather than globally defining an ARG label. These mappings are lexical evidence, not grounded truth or selected senses.

Examples from authored development probes:
- The acquired arrive.01 subject is ARG1, not automatically Agent.
- A passive surround.01 candidate binds the grammatical subject to ARG2 and the by-phrase participant to ARG1. Official roleset metadata contributes the explicit candidate thematic labels Destination and Theme, respectively. Neither is asserted as the only real-world interpretation.
- Competing follow.01 / follow.02 mappings remain visible, and same-spelled mentions have distinct span-anchored local identifiers rather than forced identity.

The actual persistent role-document graph stores source sentences, candidate role events, exact document-local mention spans, roleset descriptions and explicit thematic-link alternatives. Cold recovery reconstructs the exact candidate graph. A development document produced four role candidates and five local mention nodes; one sentence remained ambiguous.

CLI operations: a7f-decode (observed frame candidates), a7f-semantics (enriched source-local metadata), roleset-metadata-register / summary / lookup / by-id, role-document-observe / view / probe. The loopback UI demonstrates the actual registered prior, enriched passive candidate, persisted role-document and alternate interpretations.

### The preregistered human source gate could not be scored

The official PB/EWT DEV source gate was frozen before any DEV text was retrieved, including executable, graph and companions, evaluator/protocol, and exact cumulative exposure ledger. It planned strict raw-text-only semantic frame predictions against independently human-annotated role/predicate spans. Two documented transport corrections addressed the official DEV list's .xml.conllu path suffix and the absence of 21 expected skeleton blobs in the pinned source tree. No candidate, gold alignment, score, threshold, or source selection was tuned using model predictions.

All 318 official DEV list documents intersected UD DEV, containing 2,001 sentences. The pinned source had skeleton files for 297 documents (21 unavailable). The exact prior-exposure screen excluded **all 297** available documents, each with matching normalized text and source ID evidence from prior research. No PropBank DEV annotation rows were downloaded, no eligible raw inputs were supplied to the model, no gold/prediction rows were produced, and no accuracy or coverage estimate is defined. The novelty gate failed. The entire fetched UD DEV text and metadata exposure is now recorded; DEV is not available for a future independent test. TEST remains unopened. Do not relax the screen or present this as zero-percent model accuracy.

A new source-preflight protocol must identify an eligible independent human corpus (ideally document-level semantic role/reference/reading annotations with explicitly verified source rights) before an immutable test. An independently generated controlled contrast can measure compositional transfer but cannot substitute for human evaluation. The [prospective protocol](a7f-staging/HUMAN-ROLE-GATE.md) and [input/source gate](a7f-staging/human_role_gate.py) document the raw-only evaluation; the private freeze retains the original evaluator plus the two transport amendments.

## A7e: persisted operational scope learning

The actual Store now runs the acquired version-space procedure, not a copied scope answer. It records immutable selected experiments and measurements, exact minimax split evidence, policy activation and replay. In the controlled simulator 14 observations reduce 6,561 placement programs to one reusable matrix/embedded rule. The previously exposed 6,144 synthetic operational checks reproduce. The active policy survives cold recovery; a contradictory observation challenges the prior policy and predictions abstain without erasing old evidence. Unknown boundaries abstain. These are supplied typed scope families and boundary inputs in a finite simulator; raw-English negation still requires the learner to acquire those boundary interpretations from evidence.

CLI: negation-scope-start / next / feedback / challenge / activate / status / simulate / apply. Raw negative cue and scope candidate inspection remains separate in a7c-negation.

## A8d: persistent, revisable context boundary

Actual Grafeo-backed boundary program acquisition uses pinned learned reference procedures, typed candidate feature domains, independent observation receipts, discriminating intervention selection, explicit finite applicability tests and versioned boundary activation. The actual simulated lift integration test passed: competing correlated feature hypotheses initially abstain; intervention distinguishes them; both contexts remain valid, incorrect/missing scope is rejected, cold recovery exact. A correction invalidates the affected binding; a correction to decisive boundary evidence challenges the boundary itself. A revised boundary linked with SUPERSEDES acquires from active receipts without erasing the original scoped procedures.

Feature observations remain caller-attested in the generic interface, and applicability is finite and conditional, not automatic universal context discovery. [Implementation and evidence](a8-staging/A8D-BOUNDARY.md).

## A9c: English question execution and proof checks

The actual Store compiles a bounded positive question using the previously acquired chart question/gap structure, not a hand-coded question-word-to-role table. An explicit local entity confirmation is required for a named question reference. A class-constrained indefinite nominal query retains the acquired class constraint, enumerates positive persisted local class evidence and executes one exact-key typed subquery per candidate; unknown class members remain possible, never a closed-world enumeration. Unsupported WordNet-only lexical hypotheses, definites and open same-spelling references abstain. The actual independent receipt checker validates every positive proof against cold committed source spans, including individual class membership receipts. Forged evidence text and forged class membership are rejected. The focused real-Grafeo authored integration test, cold recovery and loopback UI passed. [Detailed A9c result](a9c-staging/QUESTION-COMPILER.md).

CLI: discourse-question ID QUESTION [CONFIRMED_ENTITY_KEY], discourse-verify-witnesses ID QUERY_JSON RESULT_JSON. User can explicitly confirm a candidate reference in the local UI.

## Verification

The full integrated Rust suite passed 170 ordinary tests, including the registered actual A7b/A7f development probes, with the historical optional replay run separately: 1,137 earlier coordination and grounded cases reproduced. The actual loopback browser smoke confirmed enriched passive roles, four persisted candidates/five distinct local mentions, the 14-observation scope procedure, explicit raw-question reference confirmation and one independently verified witness; desktop and 430px mobile had no JavaScript errors or overflow. These engineering/development checks do not replace the novelty-blocked human evaluation.

## Next phase

Acquire broader structural semantics, sense selection and context-bound argument meanings from independently verified evidence (not arbitrary thematic defaults); integrate raw negation-scope and coreference acquisition, broaden raw sentence/document coverage and compile more question forms. Run a fresh eligible independent human-language evaluation after freeze and exact exposure screen. R1–R6 Rust programming language learning still depends on a credible independently measured English foundation. No unrestricted English, human-level intelligence, source-derived world truth, or general coding competence is claimed.
