# A7–A9 shared integration contract: event, source, time and polarity

This authored development fixture is visible to the team and **not an independent evaluation**. Every phase should preserve a common typed event representation (predicate, agent, theme, time, polarity, modality, source, scope), exact UTF-8 byte-offset links to source text, and separate passage-claim and world-commitment status. It prevents workstreams from building separate incompatible prototypes.

## Passage

The schedule said Mira was due to inspect the cabin on Tuesday. She did not inspect it that day. On Wednesday, Lena inspected the cabin. Quinn inspected the office next door on Monday.

| Question | Required semantic result |
|---|---|
| Who inspected the cabin on Wednesday? | Lena, supporting third sentence and exact phrase offsets; source is passage, not independent observation. |
| When was Mira due to inspect it? | Tuesday, planned inspection, not completed event. |
| Did Mira inspect it on Tuesday? | Explicit negative claim, with coreference and temporal scope; not absence of evidence. |
| Did Mira inspect it on Friday? | Unknown; no relevant evidence. |
| Who inspected the office? | Quinn; cabin and office are distinct themes. |

Reported-claim minimal pair: replace third sentence with “On Wednesday, Lena said she had inspected the cabin.” The system may report a claim attributed to Lena; it must not turn it into an observed inspection or infer that the inspection itself occurred Wednesday rather than the saying. A non-verbal counter-observation should challenge an asserted event's model without destroying the original attributed text.

- **A6 contract:** retain candidate event/roles and proposition scope with offsets; if unsupported, abstain rather than flattening embedded reports, plans, explicit negatives or unresolved definites. Current grammar has narrower coverage than this fixture.
- **A7 contract:** link She/Mira, it/cabin, that day/Tuesday with evidence; reject other readings when supported, otherwise expose ambiguity. Maintain time of inspection, time of saying, plan time and source separately.
- **A8 contract:** ground observations in a scoped world and revision history. Distinguish report/plan, direct evidence and inferred facts. Test counter-observation, ambiguous identity, and unknowns rather than asserting text as truth.
- **A9 contract:** answer each question by executing a query over this shared representation; return source byte offsets and witness/contradiction/unknown status. Do not rank spans merely because they share vocabulary.
- **A10:** independent held-out sources, not this authored development fixture. Require separate usable-answer and correct rejection gates, calibrated abstention, role/scope validity, coverage, ambiguity, and evidence correctness. An always-abstain baseline is not a competence pass.

No LLM weights. Any formal proof is conditional on the chosen interpretation and the grounded evidence, not proof that arbitrary English was correctly interpreted.
