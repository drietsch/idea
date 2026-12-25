# A2 — learn where quantifiers bind

The same persistent application now distinguishes these two readings:

- “Is every green pyramid stone or small?” — `∀x∈green-pyramids: stone(x) ∨ small(x)`
- “Is every green pyramid stone or is every green pyramid small?” — `(∀x∈green-pyramids: stone(x)) ∨ (∀x∈green-pyramids: small(x))`

For a scene with one large stone pyramid and one small wooden pyramid, the first is true and the second false. The grammar provides the two possible structures, but **does not select the meaning of either frame**. The system generates counterfactual scenes, asks for discriminating evidence and stores the acquired policies with physical graph links to their actual connector and evidence. It executes the imported Phase45 OR truth table rather than replacing it with a memorized answer.

## Usage

After importing the earlier learned graph, or independently learning the connective:

```sh
idea idea.grafeo scope-invent grammar-or or
idea idea.grafeo scope-next grammar-or
# Use the actual chosen experiment ID and provide its semantic truth value.
idea idea.grafeo scope-feedback grammar-or CASE_ID true
# Repeat until both frame policies are uniquely identified.
idea idea.grafeo scope-activate grammar-or
```

All four operations also work through the local JSON-lines protocol.
For universal questions, supply an explicitly complete entity inventory in an
observation: `"complete_objects":true`. Missing property values are still
`null`. For example:

```json
{"complete_objects":true,"objects":{"a":{"color":"green","shape":"pyramid","material":"stone","size":"large"},"b":{"color":"green","shape":"pyramid","material":"wood","size":"small"},"outside":{"color":"blue","shape":"cube","material":"stone","size":"small"}}}
```

Lexical atoms are grounded in a unique observed attribute dimension. No unique
dimension means abstain. A zero or unknown restrictor does not silently yield
vacuous truth; an incomplete entity inventory is rejected. Before learning
scope, the application exposes alternative programs and readings; it returns
a consensus answer only if both readings independently agree. When a
previously activated scope program is contradicted or its connector changes,
the application abstains until a justified replacement is activated.

## Verified gate

- Actual imported OR: both scope policies acquired in **2 active inquiries**,
  versus 14 for ordered passive traversal of the same pool.
- The independent conjunction control found the two universal readings
  indistinguishable and did not purport to learn a unique scope.
- New held diagnostic: all 32 typed AST/truth outcomes across the two
  structures and all 16 property configurations, with new attribute names
  and values. Missing data, ambiguity, changed evidence, and cold restart
  controls passed.
- Real application baseline grew from 3,177 to 3,262 graph records on this
  controlled lesson, including persisted counterfactual cases and feedback.
- 83 ordinary Rust tests and all 1,137 earlier application regressions passed.

This remains a supplied finite frame and universal-domain primitive, not
induction of arbitrary syntax or a fresh human-language benchmark.
Future work learns further quantifier meanings, wider grammatical frames,
concept hierarchies and contextual lexical relations in the same store.
