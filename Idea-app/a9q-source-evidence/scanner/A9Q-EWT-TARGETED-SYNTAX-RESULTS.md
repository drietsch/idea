# A9q — what the exact EWT TRAIN annotations actually support

This targeted source audit uses previously exposed, original English-EWT r2.18 **TRAIN only**, not an independent test and not a demonstration of acquired English meaning. Official source [UD English-EWT pinned commit](https://github.com/UniversalDependencies/UD_English-EWT/tree/b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c). UD annotation/database derivatives are attributed to English-EWT contributors under CC BY-SA 4.0; the underlying source texts have separate rights and are not distributed. Original TRAIN SHA-256 `d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143`; exact license SHA-256 `b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7`. Exact root-authorized scanner and preregistration were sealed and passed authored mechanics before raw archive access. Only the exact train and license ZIP members were extracted.

## Denominator and target inventory

| Measure | Observed |
|---|---:|
| Original documents | 540 |
| Sentences | 12,544 |
| Regular basic tokens | 204,578 |
| Multiword token rows / empty-node rows | 2,614 / 37 |
| How target tokens / many target tokens | 250 / 184 |
| Sentences containing both target tokens | 14 |
| Forward pair instances / distinct sentences / documents | 13 / 11 / 10 |
| Direct adjacent how→many annotated advmod instances / sentences / docs | 11 / 10 / 10 |
| Reverse pair instances (diagnostic, not fronted layout) | 5 |
| Direct adjacent amod→plural noun / obj→verbal governor | 8 / 3 |
| Unique structural pattern groups / groups supported by ≥2 docs | 68 / 10 |
| Full sentence dependency skeletons / reusable full skeletons | 13 / 0 |
| Exact initial whole current-A9p bounded question layouts | **0** |
| Exact unambiguous bounded private typed source packets / distinct documents | 3 / 3 |
| Distinct packet topologies / reusable typed topologies with required lexical diversity | 3 / **0** |

Every forward pair instance has original how = ADV/WRB, PronType=Int and many = ADJ/JJ, Degree=Pos in this target subset. No DET/PDT many analysis was observed among these 13 instances. Eight direct adjacent pairs have many → plural NOUN/NNS (Number=Plur) with amod before its governor, two from question-mark documents and six without question marks. Three direct adjacent pairs have many → VERB/VB (VerbForm=Inf) or AUX/MD (VerbForm=Fin) with obj, in two distinct documents. The two remaining forward pairs are nonadjacent dependency-path cases, not direct constructions. All markers are annotation/orthographic evidence, not an interpretation of human question scope. Pair occurrence counts are not independent source counts; multiple forward combinations in a sentence can repeat a node, so document and sentence counts are separately retained.

## Ten local structural groups with genuine repeated document support

The following are exact source-derived structural groups from the aggregate, not reconstructed question text. Pattern IDs are SHA-256 over canonical structural objects and family tags; source rows and support membership hashes stay in private evidence. A7 projected morphology omits Degree from its 13-feature class projection; full contexts preserve actual XPOS and FEATS. `before` refers to dependent position relative to its governor.

| Group (pattern ID prefix) | Exact structural signature | Pair occurrences / sentences / docs |
|---|---|---:|
| Direct annotated pair, question mark (6eb62055756b) | ADV/WRB PronType:Int → ADJ/JJ Degree:Pos via advmod before; ADJ → NOUN/NNS Number:Plur via amod before, adjacent, noninitial | 2 / 2 / 2 |
| Same direct pair, no question mark (ef2d1f7752a2) | Same annotation and adjacency, no annotated question mark, noninitial | 6 / 6 / 6 |
| Many-headed projected argument (a4da532ac223) | Head ADJ projected morph {}; preceding ADV PronType:Int advmod sole projected child | 11 / 9 / 9 |
| Many-headed complete nonpunct context (7dbe303f7d9a) | ADJ/JJ Degree:Pos with ADV/WRB PronType:Int sole nonpunct child, advmod before, no excluded children | 11 / 9 / 9 |
| Many-governor projected nominal (8e6fdef7c4d9) | NOUN Number:Plur head, preceding ADJ amod sole projected nominal child | 9 / 9 / 8 |
| Same nominal complete context (033b1acb1af3) | NOUN plural projected head, one preceding ADJ/JJ Degree:Pos amod, no excluded nonpunct children | 7 / 7 / 7 |
| Other governor projection (3807fd5530e6) | VERB VerbForm:Inf with empty amod/det nominal projection; **not noun evidence** | 2 / 2 / 2 |
| Higher governor projected argument (be4eca88e78e) | VERB Mood:Ind, Number:Sing, Person:2, Tense:Pres, VerbForm:Fin; preceding NOUN Number:Plur obj then preceding PRON Case:Nom, Person:2, PronType:Prs nsubj | 2 / 2 / 2 |
| Same higher governor full context (45134b8e5d87) | Same exact children with NOUN/NNS and PRON/PRP XPOS, no excluded nonpunct children | 2 / 2 / 2 |
| Many noun governor annotated (f86b2eb7bd23) | NOUN/NNS Number:Plur with preceding ADJ/JJ Degree:Pos amod sole nonpunct child; noun itself preceding obj of finite present indicative second person singular VERB/VBP | 2 / 2 / 2 |

The many-headed and nominal projected groups support genuine **local** how→many and adjective→nominal syntax evidence. These are not repeated full questions, and an object-fronted governor is not interchangeable with the supplied BE-there expletive template. The adjective→noun structure does not prove a visual restrictor's meaning. Preserve each pattern's exact role-projection family and full-context distinction, and do not synthesize an unobserved combined layout or whole-scene scope from these local witnesses.

## Why no full layout is admitted

Twelve forward pair instances are not exact initial A9p how-many layouts; the sole exact initial pair is in a multiword/empty-node source layout excluded by the current bounded full-layout contract. There is no exact compatible complete A9p layout in this targeted subset. Private typed packet selection from the 11 forward-pair sentences admits only 3; excludes 1 multiple-pair sentence, 1 nonadjacent pair, 3 token/byte-budget sentences, and 3 wrapper/empty-node sentences. Each of the 3 packets has its own topology and original document, and each abstracted lexical slot only one lemma in that topology. No topology meets two-document + lexical-diversity reuse guard. Actual EWT source packet scope is unresolved and supplied flags/structural role tags are explicitly distinct from original UD dependency annotations. No semantic roles or human scene scope are inferred, no answer label read, no graph change. The honest next step is modular local syntax acquisition/evidence from the repeated observed groups, or a separately authorized new human source containing repeated full question layouts; do not lower the full-layout reuse gate after these results.

## Verification and recoverability

A separate scanner independently matched 21 denominator keys and all 13 forward / 5 reverse target-annotation witnesses. Pattern support was independently reaggregated for all 68 groups. The exact aggregate SHA-256 is `99227a7adeb494ffdd8a256a45eacaaa572e1c14b1b9a9d8d536354d753805fa` (145,484 bytes); exact scan receipt SHA-256 `c5f03ee6f2fb10dac6c827b7bac10002ca40b801b02f49922505b83e42cd1406`. The aggregate contains only target lexical classes, typed dependency patterns, structural hashes and counts; no source sentences, unrelated raw forms/lemmas, original source IDs, scene membership, answers or labels. Private source proofs and the minimal exact typed packets are separately governed. Run time 2.684 seconds after verified extraction.
