# IDEA A7 — grammar acquisition and discourse, first integrated milestone

**Engineering milestone, not an independent A7 competence gate.** A6's broad semantic evaluation failed. Fixing grammar acquisition is the next major effort; this release does not disguise that failure or inflate lexical coverage into understanding. Runtime remains Rust + Grafeo, with no neural language model weights.

## 1. Real human-annotated syntax acquisition

A parallel training workstream admitted only the pinned TRAIN split of [Universal Dependencies English Web Treebank](https://github.com/UniversalDependencies/UD_English-EWT/tree/b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c), version r2.18. Original source and licence fingerprints were verified. Annotations/database rights CC BY-SA 4.0; underlying texts have separate rights. The raw corpus and detailed derived inventory are privately retained; only source code, aggregate metrics, license/attribution and reproducible acquisition instructions are public.

The Rust learner consumes actual annotated dependency trees with basic tokens, morphology and document IDs. It induced reusable ordered syntactic shapes with explicit source-group evidence. It does **not** substitute a subject dependency for an agent, equate a negative marker with known scope, or infer entity identity from a name.

| Training inventory | Patterns | Supported by ≥2 source documents |
|---|---:|---:|
| Nominal shape | 6,230 | 1,908 |
| Proper-name shape | 2,478 | 643 |
| Pronoun morphology | 129 | 85 |
| Pronoun attachment | 1,215 | 672 |
| Argument shape | 13,137 | 2,616 |
| Negative attachment candidate | 129 | 67 |
| Complement/subordinate shape | 8,552 | 1,074 |
| **Total** | **31,870** | **7,065** |

12,544 human-annotated training sentences from 540 documents; 204,578 basic tokens. 1,837 negative attachment and 12,547 complement/subordinate syntax observations. The independent re-run of training and cold reconstruction produced identical canonical artifact bytes. No DEV or TEST was accessed and no accuracy claim is made. Three standalone trainer tests passed.

The historical Phase33 chart writer defect recorded under A6 was repaired; full historical TRAIN-only rebuild yielded the identical canonical grammar and constituent chart digests (33 rules, 767 lexical forms, 134 frames), without modifying the original source graphs. New test verifies two fresh writes, cold reconstruction and rejection of overwrite.

## 2. Integrate the actual application

- Register all 31,870 syntax patterns in a **separate embedded Grafeo source-prior graph**, each connected to the verified source metadata, with ordinal, lexical surface if known, syntax family, occurrence count and hashed source sentence/document support.
- Verify artifact fingerprint, source/license, cold graph reconstruction and pattern digest. Main IDEA graph links the exact physical fingerprint of the companion; a mutated companion file was rejected. No observed-world facts are imported.
- Local Meaning workspace now has acquired-syntax inspection and a persistent discourse graph. The real learned historical chart generates the candidate roles, not a handwritten fixture-specific decoder. The new typed adapter uses exact source offsets and claims with document-relative IDs and candidate sets. A repeated name does not assert identity just because of spelling. A definite description with two matching prior mentions is withheld.
- Typed query execution traverses the actual evidence-linked discourse state. Cold reopen reconstructs it from the committed chart outputs, verifies the snapshot and actual entity/claim/role records, and returns identical results. Repeated submission is idempotent; a conflicting immutable document ID is refused.
- The A7 typed discourse core includes explicit polarity, source, plans, event time vs speech time, scoped attitude and candidate identity. **The raw chart adapter does not yet induce those structures from unrestricted raw text.** It is bounded to strict positive single clauses and conservative candidates for repetition; unresolved WordNet, definites, complement scope, negation, pronouns and unsupported spans are withheld rather than guessed. The existing A6 event API is preserved for relative-clause candidates.

## 3. Commands and verified authored demonstrations

Restore the v7 IDEA memory including chart, WordNet and EWT syntax companions. To register from the privately rebuilt syntax artifact:

```sh
cargo build --manifest-path Rust-Research/Cargo.toml --bin idea
IDEA=Rust-Research/target/debug/idea
$IDEA idea.grafeo syntax-register syntax-memory.json EWT-LICENSE.txt
$IDEA idea.grafeo syntax-summary
$IDEA idea.grafeo syntax-probe 'She did not help them.'
printf '%s\n' '["Emma helped a dog.","Emma helped a cat."]' > passage.json
$IDEA idea.grafeo discourse-observe demo passage.json
$IDEA idea.grafeo discourse-view demo
printf '%s\n' '{"predicate":"help","agent":"bind","theme":2}' > query.json
$IDEA idea.grafeo discourse-query demo query.json
$IDEA idea.grafeo web 8765
```

The syntax probe retrieves learned candidate structures for “She”, “not” and “them”, without claiming to have interpreted the sentence. In the repeated-name case the first event is a passage candidate, the second is conditional and its agent is unresolved; the typed query returns ambiguous reference without a witness. Independent development example: “A boy helped a dog.”, “A dog helped a cat.”, “The dog helped a cat.” records two separate positive claims and withholds the third because two matching prior dog mentions exist; a typed query binds the first agent and returns precise source offsets. These are authored demonstrations and **not** independent heldout accuracy.

## 4. Verification status and next

131 ordinary Rust application/research tests passed, including 8 discourse/adapter tests, writer persistence tests, plus 1,137 earlier coordination/grounded regression cases. 3 Rust EWT trainer tests passed separately. Actual local browser on desktop/mobile reported no errors or horizontal overflow; it inspected learned syntax, produced a conditional reference claim and executed the ambiguity-preserving query, then cold-reloaded identical persisted discourse. A7 remains in progress.

The next decoder must acquire broader lexical morph/POS/argument evidence, learn grammatical compositions with multiple competing candidate parses and then learn actual event-role and scope bindings from semantic annotations or independently grounded feedback. Do not equate annotation coverage with comprehension. Require genuinely unexposed evaluation after candidate freeze and ledger admission. The [grammar acquisition design](a7-staging/GRAMMAR-REMEDIATION.md), [EWT reproduction steps](a7-staging/EWT-TRAINING-README.md), [semantic evidence plan](A6-EVALUATION.md), [A7–A9 integration fixture](A7-A9-INTEGRATION-FIXTURE.md) and [overall roadmap](ROADMAP.md) specify next gates.

Parallel A8 staging supplies a typed evidence/revision and active-attention layer with tests: passage claims remain separate from independent evidence, explicit contradictory observations are preserved and same-source revisions supersede without deleting history. It is not yet a live Grafeo A8 integration. [A8 design and tests](a8-staging/README.md). A9 and A10 remain downstream; Rust R1–R6 follows the credible English competence gate.
