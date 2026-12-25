# Phase 34: contextual lexical meaning — useful result, quality gates missed

The system now represents a word as potentially many senses with separate evidence. However, **a static dictionary and relation graph alone do not sufficiently resolve which meaning a person intends**. On a human-annotated held-out challenge, the selected method answered only 24.90% of cases and was 69.39% correct when it answered. Two of five preregistered gates passed. The experiment is a bounded negative result, not a claim of full English understanding.

## Native Rust/Grafeo sense graph
The original licensed WordNet 3.0 source was imported as an explicitly attributed lexical prior: 117,659 sense nodes and glosses, 364,552 typed lexical/semantic relationships, 48,359 original example contexts, 5,947 morphological exception records, 35 verb frame templates applying to 13,767 senses. The canonical graph digest is `0f1bec9d5095187943721fce9c3e4eaa379701d86acc704c13e88c11585147f8`; cold reconstruction matched exactly. No LLM, learned neural weights or embeddings. WordNet is imported semantic reference knowledge, not autonomously discovered grounded knowledge.

The candidate ranker considers the word's sense inventory, explicit glossary and synonym overlap, evidence from source usage examples, typed graph edges, original verb frames and adjacent lexical cues. The marked target span, lemma and part of speech are supplied by the challenge. The strict comparison abstains when candidates overlap ambiguously or evidence is too weak. The forced diagnostic yields a binary answer even on weak evidence, using a context overlap fallback. The initial eight-pair English trial exposed a gap in complement evidence; source frame and adjacent example cues were added before the model freeze. No MCL-WiC full training or dev labels were used to fit this version.

## Independent human-language test
[SemEval-2021 MCL-WiC, Martelli et al.](https://aclanthology.org/2021.semeval-1.3/), [official repository](https://github.com/SapienzaNLP/mcl-wic), pinned commit `30d05d85a9902081bec8ca2eb2ba552e7570b1e7`. The repository README declares CC BY-NC 4.0; the actual distributed data archive includes the stricter **CC BY-NC-SA 4.0** license, included with the evidence. Use the corpus and derived benchmark data solely for licensed noncommercial research and preserve attribution and share-alike requirements. This code's WordNet reference data has its separate original license.

Both full dataset and test gold ZIP were downloaded only after the trained/imported graph, primary model, immutable source manifest and protocol were saved. The author-provided test has 1,000 English monolingual pairs; 16 were excluded via strict normalized prior/training/development overlap, leaving 984 fresh pairs (490 same sense, 494 different). All corpus endpoints, including foreign-language/unused train and dev contexts, and WordNet glossary/example exposures were included in the cumulative ledger. The English test uses string-encoded decimal offsets whereas trial uses integers; a logged lossless adapter converted all 3,936 offset fields. Inputs, gold labels, eligible rows, model and scoring were unchanged. Test was evaluated twice, with independently reopened Grafeo memory; full reports were byte-identical. Two native tests passed.

| Method | Correct / 984 | Coverage | Accuracy when answered |
|---|---:|---:|---:|
| Always different (majority) | 494 | 100% | 50.20% |
| Simple context overlap | 578 | 100% | 58.74% |
| Direct lexical evidence only, strict | 105 | 15.96% | 66.88% |
| **Typed graph + context evidence, strict (frozen primary)** | **170** | **24.90%** | **69.39%** |
| Graph loose (diagnostic) | 326 | 51.63% | 64.17% |
| Graph forced (diagnostic) | 600 | 100% | 60.98% |

Inventory has at least one candidate for 982/984 (99.80%); mere vocabulary coverage is therefore not the limiting factor. Gates: freshness and inventory passed; selective coverage (required 30%), forced gain (required 3pp above simple overlap, observed 2.24pp), and graph incremental gain (coverage +8.94pp; selective accuracy +2.51pp) failed. Strict responded correctly to 70 same-sense and 100 different-sense pairs. It incorrectly answered 75 and abstained on 739. The loose variant is reported, not retroactively made primary.

## A concrete failure with the user's example
For “She held the office of president,” the system ranks the government-position sense correctly (explicit source gloss/example cues). For “The office was a room with desks and computers,” it ranks the office-workers sense above the physical-place sense after finding a weak adjacent-example cue. This is wrong despite the model marking the sense as supported. The graph provides possible meanings, but the contextual evidence scoring is too weak to choose reliably. It cannot yet understand this distinction at the level a child does. This is why a high inventory coverage or successful formal graph proof must not be conflated with language understanding.

## Next: learn contextual evidence, rather than only consult a dictionary
Use the now-exposed 8,000 labelled human training pairs and 1,000 English dev pairs to induce explicit sense-use clusters and negative edges, context-level cues and an evidence-count decision graph. Detect conflicts between same-sense links and different-sense labels, generalize cue patterns over words and track when empirical observations contradict graph priors. Keep WordNet candidates separate from learned empirical relationships. Evaluate on a genuinely new separately licensed corpus, with proof of cold memory recovery and strict novelty quarantine. MCL-WiC test is now exposed and must not be claimed independent again. The current Phase33 chart parser and lexical candidate graph are not yet integrated end-to-end. Grounded experience and autonomous concept invention remain separate objectives.
