# A9j grounded English operator bridge

This application slice separates **syntactic evidence, operational procedure acquisition, and caller-attested linguistic judgments**. It has no LLM, learned neural weights, implicit truth rule for a word like “every,” or automatic use of the formula supplied by the earlier A9e controlled-literal contract.

## What the actual implementation does

1. **Propose exact syntax.** `grounded-operator-propose` uses the A9e bounded copular layout and admitted EWT lexical/morphology/dependency support. The A9e envelope remains supplied and only recognizes a narrow set of constructions. This bridge deliberately extracts exact original spans, source-backed syntax, and lexical evidence, not the A9e formula or its supplied quantifier operation. It preserves compatible syntactic alternatives; a caller must explicitly select an exact candidate. The construction key includes the operator lexical form, morphology, projected roles, complement/negation shape and source pins. Noun lemmas and raw sentences are not part of the construction key. It is not a resolved sense or general grammar.
2. **Prepare a linguistic observation.** The caller specifies a world of one to four local entities, complete restrictor and positive-predicate memberships, the intended raw construction and true/false/unknown judgment. All assumptions must be explicitly attested. Source type is declared by the caller, not authenticated: caller-attested human interpretation, caller-attested grounded language observation, or authored development control. Unknown is not false.
3. **Record and replay.** With explicit persistence permission, the graph atomically appends the construction and hashed evidence; raw source text and noun lemmas are not stored. The evidence includes exact raw-text/projection hashes, caller-declared source and measurement IDs, and the complete operational world. To independently replay raw syntax, supply the original sentence again. Conflicting immutable IDs are rejected. Corrections can only supersede an earlier measurement from the same declared source, exact raw projection and finite world; previous records remain visible. Different judgments on a shared abstract membership signature are marked as potential context/judgment conflicts, never silently voted away.
4. **Acquire one operational procedure through grounded observations.** The separate A9j procedural AST learner starts from a complete, explicitly bounded grammar. The only underlying measurement identity is a content-addressed hash of the independently prepared raw-language evidence. The learner receives the complete finite sets and caller-attested Boolean/unknown label, not a supplied quantifier family or any raw English formula. Every actual operational history entry, world, truth, source kind and supersession is independently matched against exact stored language evidence. Unlinked, stale, simulated, contradictory or unattached measurements block a language binding. The observational and program writes are separate append-only commits; an interruption may leave unattached evidence but cannot activate a binding. Retry the exact measurement or attach an earlier recorded observation with the explicit challenge route.
5. **Conditional application, not human semantic certification.** If the finite program is activated and all linked active judgments are authored development controls, only `controlled_development` mode can apply it. If all active labels are non-development caller attestations, with resolved labels from at least two distinct declared source IDs, the app may issue a `caller_attested_scoped` conditional prediction on the exact selected construction and declared world. Source identities and judgment truth are **not independently verified**; neither status proves human-level meaning. Mixed sources, unresolved conflicts, unlinked histories, incomplete memberships and stale receipts remain withheld. The grounding and operational receipts are checked separately.

The source of the raw syntax is the existing EWT TRAIN-only registered priors. No human annotation corpus has been accessed in developing this bridge. All current test labels are explicitly authored development controls, not independently observed human judgments.

## Protocol

One JSON request per line through `idea DB serve` or the local application. All write operations require the stated explicit consent. The following is the API shape; substitute your own real candidate ID and local entity/source IDs.

- `grounded-operator-propose {sentence}`: exact syntax alternatives and source provenance; no selection.
- `grounded-operator-prepare {request}`: replay/prepare a finite linguistic observation without writing.
- `grounded-operator-record {request}`: append a caller-attested observation with `persist_attested_evidence:true`.
- `grounded-operator-status {id}`: stored source digests, evidence history and potential conflicts; `id` is the construction ID, not a word.
- `grounded-operator-verify {request,receipt}`: exact proposal and attestation replay, optionally verifies stored record. It does not authenticate the caller's claim.
- `grounded-procedural-start {request:{sentence,candidate_id,closed_grammar_domain_attested:true,persist_construction:true}}`: create a linked empty procedural inquiry, no assumed meaning.
- `grounded-procedural-next {id}`: next distinguishing set world and experiment ID.
- `grounded-procedural-observe {id,experiment_id,request}`: exact current world, explicit raw reading and attested judgment.
- `grounded-procedural-challenge {id,request}`: append new conflicting/corrective evidence; optional `supersedes_measurement_id` refers to an earlier grounded evidence measurement ID, not an operational key. Underlying program supersession is resolved and checked.
- `grounded-procedural-status {id}` and `grounded-procedural-activate {id}`: inspect or activate the bounded operational policy; no binding unless all observation links and source conditions hold.
- `grounded-procedural-apply {request:{sentence,candidate_id,world,interpretation_attested:true,restrictor_scope_membership_attested:true,complete_world_attested:true,mode}}`: conditional prediction only; mode must be `caller_attested_scoped` or `controlled_development`.
- `grounded-procedural-verify {request,receipt}`: replay the exact source-grounded and operational receipt without mutation.

An observation request contains:

```json
{
  "sentence": "<original raw sentence>",
  "candidate_id": "<exact goc-... candidate from proposal>",
  "world": {
    "universe": ["entity-a","entity-b"],
    "restrictor": ["entity-a"],
    "scope": ["entity-a"],
    "complete_membership": true
  },
  "judgment": true,
  "attestation": {
    "source_id": "declared-source",
    "measurement_id": "unique-measurement",
    "source_kind": "authored_development_control",
    "interpretation_attested": true,
    "exact_raw_construction_attested": true,
    "restrictor_scope_membership_attested": true,
    "complete_world_attested": true
  },
  "persist_attested_evidence": true
}
```

For actual human or independently observed linguistic feedback, use the appropriate caller-declared source type and actual observation. Never relabel a simulator, authored test, or generated response as a human source. The raw proposal, recording, and scope-program paths do not call the supplied A9e formal consequence solver.

## Reproduction

`grounded_operator_smoke.py` tests the real source-backed raw candidate, exact byte spans, selected reading, malformed/stale/tampered evidence, immutable recording, potential conflict and correction, cold history and receipt replay. `grounded_procedural_smoke.py` drives the actual active experiment loop with an independent authored finite controller; it is a controlled development test, not English evaluation. Use a disposable graph with registered EWT priors, never a frozen independent-test candidate. The real local browser exposes these paths in the Discover panel, including explicit selection/attestation, finite world, source type, activation and independent receipt replay.
