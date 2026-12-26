# VerbNet 3.4 narrow lexical-candidate seed, v7
This is an isolated source-attributed lexical hypothesis index for IDEA, not an English-understanding model. The canonical seed contains 329 source documents, 609 class identities and 6,740 member alternatives, including 3,407 held alternatives represented as hash shadow. Only 188 documents, 339 class labels, 3,333 member labels and 559 direct class-local role labels qualify as candidate-only metadata. 4,580 lexical lookup hash groups were independently checked. No source example sentences, original XML, foreign-resource values, executable semantic templates, assigned participant roles, inferred world facts or selected senses are included.
 
The original full-source XSD gate did **not** pass (5/329 documents valid); source-wide semantic authority remains held. Source-declared DTD accepted 293/328, and the narrow candidate threshold additionally requires exact independent structural verification. A matching held shadow prevents a complete proposal or single-sense claim. Even a single eligible candidate is unresolved and does not establish a unique meaning in actual English. No clinical/legal/safety use, generalized language competence, learned grounded meaning, or coding capability follows from this metadata.

## Rebuild or extract
Use the IDEA native Rust application containing the verified VerbNet companion commands. Exact public candidate source commit: `2d77d7dfc1f0e12e0ae4da2d66596ea8132aa1b9` (tree `34dee0b61d22d490e660b678a1cab611b226c4b8`); the tested source hashes and predecessor commit are in SOURCE-PROVENANCE.json.
 
On a fresh graph:
```sh
idea fresh-idea.grafeo verbnet-prior-register verbnet-v7-narrow-candidate-prior.json AUTHOR-LICENSE-NOTICE.txt INDEPENDENT-V7-AUDIT.json
idea fresh-idea.grafeo verbnet-prior-summary
idea fresh-idea.grafeo verbnet-prior-lookup ASCII_LEMMA
```
 
The optional standalone graph ZIP contains only `idea.grafeo` and sibling `idea.grafeo.verbnet-3.4-narrow-v7/` with the immutable prior graph and author license notice. Extract into a fresh empty directory, preserving relative paths; run the read-only summary or lookup against the extracted `idea.grafeo`. Do not merge or overwrite a working graph. Registering a new source in an existing IDEA Store legitimately changes generation and can stale prior role/raw roots; it does not refresh them.

## Source and license
Derived, narrowed source-local metadata from [VerbNet 3.4](https://github.com/cu-clear/verbnet), exact source commit ae8e9cfdc2c0d3414b748763612f1a0a34194cc1, subtree 7c6cf066b6b2f215891756f0ea0f89e4688ca2b4. The University of Colorado's exact author copyright, license statements and disclaimer appear in [AUTHOR-LICENSE-NOTICE.txt](AUTHOR-LICENSE-NOTICE.txt), retained byte-for-byte; the graph companion carries the same notice. No endorsement is implied. Reference: Karin Kipper, Anna Korhonen, Neville Ryant, and Martha Palmer (2008), *A Large-scale Classification of English Verbs*, Language Resources and Evaluation 42(1), 21–40.
