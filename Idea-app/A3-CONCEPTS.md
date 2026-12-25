# A3 — acquire concept definitions and their logical hierarchy

IDEA now learns a concept as an executable conjunction of grounded attributes,
not as an embedding or prewritten taxonomic claim. It chooses informative
label queries, retains observation-linked evidence, and derives conditional
subclass relations across its learned programs.

## Measured controlled result

Seven toy-world concepts were induced from 120 unlabeled observations and a
separate label oracle. The engine enumerated 404 candidate conjunctions.
It learned all seven in 65 active queries versus 649 queries for the same
deterministic passive ordering. Independent verification replayed all 714
feedback decisions and checked the complete candidate space and 13 structural
certificate atoms. It then classified all 672 cases over 96 novel observed
entities (including numeric values near the learned cutpoints), reproduced
11 relation checks and nine bounded English query/abstention tests.

| Concept | Active inquiries | Passive | Acquired definition in the toy environment |
|---|---:|---:|---|
| building | 8 | 81 | enclosure=yes |
| house | 8 | 91 | enclosure=yes ∧ purpose=home |
| cabin | 8 | 91 | enclosure=yes ∧ purpose=home ∧ material=timber |
| office | 10 | 111 | enclosure=yes ∧ purpose=work |
| small house | 11 | 85 | house conditions ∧ area≤60 |
| small office | 10 | 109 | office conditions ∧ area≤120 |
| small structure | 10 | 81 | enclosure=yes ∧ area≤120 |

The names and underlying attribute dimensions are supplied. The truth
conditions and cutpoints are not supplied to the learner. Values, roles and
thresholds describe this **controlled toy context**, not real definitions of
houses and cabins or universal measurements in actual units. Within these
definitions, the learned graph entails cabin → house → building, and
small house → small structure via the inequality 60≤120; non-entailment
is explicitly reported as unknown, not as the opposite proposition.

- Identical correlated features are not enough to pick one unique concept.
- Missing measurements remain unknown unless a known predicate refutes the
  conjunction.
- New contrary evidence invalidates the previously activated concept and
  its implication certificates. Explicitly activate a newly acquired
  revision; old versions and evidence remain inspectable.
- Actual independent source and target implication certificate edges are
  stored in Grafeo linked to both concept-program versions.

The actual A3 application memory contains 5,323 records, including 714 concept
feedback records, seven concept programs, eleven stored implication
certificates and one lexical-prior registration.

## Separate lexical prior

The previously verified Princeton WordNet 3.0 graph is registered through
its existing canonical cold verifier (117,659 synsets, 97,666 directed
hypernym edges, 5,947 morphological exceptions). For example it proposes
a cabin→house path for one sense, not for all senses. IDEA exposes those
sense candidates and their source, without equating lexical suggestions
with observed or logical knowledge; loading the prior does not make
unlearned classes true.

## Use

Given a previously observed world with entity records and known attributes:

```sh
idea idea.grafeo concept-start lesson-h house observations
idea idea.grafeo concept-next lesson-h
# Respond to the actual selected observation. A candidate is not an answer.
idea idea.grafeo concept-feedback lesson-h observations ENTITY true
idea idea.grafeo concept-activate lesson-h
idea idea.grafeo concept-member observations ENTITY house
idea idea.grafeo concept-relation cabin house
idea idea.grafeo ask observations "Is every cabin a house?"
```

The example feedback is not a required truth value. Respond to each actual
observation. Use a new lesson to revise a contradicted concept. Use
`concept-passive` as a baseline for comparison. Numeric fields represented
as integer strings yield finite observed cutpoints; units and broader
measurement semantics are not learned here.

To register and query the separate private WordNet graph from the previous
Phase28 state directory:

```sh
idea idea.grafeo wordnet-register Phase28-preflight/state
idea idea.grafeo wordnet-candidates Phase28-preflight/state cabin house
```

The same operations are available on the JSON-lines service. No network
access or LLM calls are needed at runtime.

The synthetic experiment is reproducible with the authored Rust example
`cargo run --manifest-path Rust-Research/Cargo.toml --example idea_concept_demo -- DB REPORT [WORDNET_STATE]`.
Use a fresh disposable database or a copy of the A2 checkpoint. The separate
verification script `Idea-app/verify_a3.py REPORT` uses populated evidence,
no learning-engine imports; run it locally after the Rust example.

See [A3 protocol](A3-PROTOCOL.md). The benchmark is a controlled diagnostic,
not independently authored human English. A3 establishes a finite child-like
acquisition mechanism; broader concept induction, exceptions, pragmatics,
and language coverage still require further development.

Final verification: 89 ordinary Rust tests passed. The optional private
A1/A2 checkpoint replay reproduced all 1,137 earlier outcomes. The A3 engine
files remained byte-identical to their pre-diagnostic freeze. Cold reopen
independently recovered the 5,323 records, a conditional cabin→house
certificate and the small-office contextual result.
