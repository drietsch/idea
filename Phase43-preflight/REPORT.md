# Phase 43 — grounded human questions and self-extending lexicon

**Four of five preregistered gates passed.** The first gate missed strict unseen-language coverage and overall correctness. The system learned 14 discrete lexical meanings from human answer feedback, including three only after earlier learned concepts provided context. It reused the real Phase42 learned relative-clause binding policy and real Phase39 executable mathematical relation procedures from Grafeo. No conventional LLM or neural weights. Candidate lexical types, grammar operators, structured perception and canonical scene labels are supplied.

## Human-authored question evaluation
Official [CLEVR-Humans](https://cs.stanford.edu/people/jcjohns/iep/) validation was untouched until the immutable preregistration. A strict novelty filter excluded 2,592 rows with previously exposed text, leaving 4,610 distinct novel questions and scenes of 7,202 full validation rows. There were no identical cross-split scene graph fingerprints. Labels are exact answers, not gold programs.

| Partition | Strategy | Correct | Answered | Precision answered | Coverage | Overall exact |
|---|---|---:|---:|---:|---:|---:|
| Novel 4,610 | Learned | 1,325 | 1,398 | 94.78% | 30.33% | 28.74% |
| Novel 4,610 | No alias learning | 752 | 791 | 95.07% | 17.16% | 16.31% |
| Full 7,202 | Learned | 3,239 | 3,351 | 96.66% | 46.53% | 44.97% |
| Full 7,202 | No alias learning | 2,055 | 2,121 | 96.89% | 29.45% | 28.53% |

On the same strict novel questions the learned lexical bindings contributed 573 additional correct answers, +12.43 percentage points overall, +13.17 points answered coverage, and 0.29 points lower answered precision. The full-validation score includes repeated surface strings from training, so it is secondary. Strict coverage remains substantially lower than the preregistered 40% gate; no unrestricted English claim.

## Acquired meanings and mathematical evidence
From a supplied typed set of 25 possible alias tokens, two discrete acquisition passes accepted 14 mappings. Examples: ball→sphere, block/square→cube, shiny/metallic→metal, matte→rubber, big→large, silver→gray, teal→cyan. The second pass learned dull→rubber, little/tiny→small using earlier accepted words in new training contexts. 1,350 distinct word/scene evidence records, 3,824 independent candidate answer checks, 3,804 independently executed training ASTs. All acceptance decisions reproduced independently; counts choose whether a symbolic binding is retained, not weights for runtime semantics. Data consists of supplied structured scene graphs with 14,243 human training questions, 3,574 disjoint dev scenes/questions. No gold syntax or gold programs received.

Actual prior graph and rule book unchanged, direct prior learned spatial procedures called 1,192 times and learned attachment policy invoked in 161 set evaluations on the novel human validation; zero observed relation disagreements on these executions. Independent evaluator agrees on all 4,610 predictions and 1,617 emitted programs (1,590 parsed questions). This verifies executable semantics consistency, not that every human question has a uniquely identified correct program.

## Independent scene interventions
348 separate constructed diagnostic scenes across 108 matched groups and nine families (count, existence, property, same attribute, reverse relative gap, quantity comparison, size comparison, learned aliases, bootstrapped aliases). All 348 expected answers/abstentions correct. Relevant changes 108/108, irrelevant invariance 108/108, missing/ambiguous references 24/24 abstentions. Each constructed question had an explicit independently determined expected outcome, with inverse scene relations recomputed. These are synthetic mathematical evidence diagnostics, not human benchmark scores.

## Validation and limitation
Gates 2–5 passed: paired alias gain, discrete evidence and independent execution, all matched interventions, immutable/cold reproducibility and all 68 native Rust tests. Gate 1: sample size and precision passed; 30.33% coverage and 28.74% overall missed the 40% and 36% preregistered minima. A lot of genuinely new human wording remains beyond the supplied compositional grammar, including questions about reflections or missing perception, coordination, comparison of multiple attributes, paraphrases and nonliteral uses. No tuning on this validation. Future phase must use a genuinely fresh benchmark or a separately frozen diagnostic corpus; this validation remains exposed permanently.
