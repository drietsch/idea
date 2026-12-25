# A5 — first raw-passage reading vertical slice

IDEA now exposes a **Read** tab, a local JSON-lines `read` operation, and CLI `read CONTEXT QUESTION`. The real application returns a proposed span in the supplied text, original UTF-8 byte offsets, a supporting sentence slice, selected procedure and provenance. It does not assert that a passage is true or that the proposed answer is correct. Missing support can cause abstention; calibration remains inadequate.

## Mechanism

- The immutable, separately pre-taught Princeton WordNet 3.0 graph supplies lexical candidates, morphology exceptions, synonym senses and bounded hypernym traversal. Ambiguous senses are not grounded facts.
- Candidate span programs use explicit question constructions, lexical/exact anchors, local phrase boundaries, proper-name/numeric morphology and role/preposition constraints. 298 finite programs, including abstention, were evaluated against 20,000 external acquisition labels. The actual Grafeo policy stores 38 selected frame/construction routes and acquisition evidence counts. No neural parameters, embeddings or retained answer strings are used in inference.
- Training and development were disjoint by article. The exact cumulative exposure ledger through A4, all exposed training articles/paragraphs/sentences/questions/IDs, and the final pre-test freeze were preserved privately. No candidate tuning after official dev access.

## Evaluation

Source: [SQuAD 2.0 official dataset](https://rajpurkar.github.io/SQuAD-explorer/) (Rajpurkar et al., CC BY-SA 4.0). Official train SHA-256 `68dcfbb971bd3e96d5b46c7177b16c1a4e7d4bdef19fb204502738552dede002`; official dev SHA-256 `80a5225e94905956a6446d296ca1093975c4d3b3260f1d6c8f68bc2ab77182d8` used only as locked independent evaluation after freezing. Exact duplicate/exposure filtering is conservative but cannot establish absence of paraphrase or semantic overlap.

130,319 train questions were opened, of which 4,904 overlap-screened questions were excluded and 100,415 removed by predeclared caps. 20,000 acquisition, 5,000 training-derived development. Two development-only corrections are recorded in [the protocol](A5-PROTOCOL.md). Official dev: 11,873 input questions, 689 excluded by novelty filter, **11,184 evaluated**, 5,592 answerable and 5,592 unanswerable. Independent Python evaluator checked every predicted span and UTF-8 byte offset against source.

| Exact-match group | Fixed non-lexical baseline | IDEA learned |
|---|---:|---:|
| All questions | 2.83% | 23.44% |
| Answerable questions | 4.83% | 17.94% |
| Unanswerable questions correctly rejected | 0.84% | 28.95% |
| All token F1 | 11.57% | 27.77% |
| Answerable token F1 | 22.29% | 26.58% |
| Coverage (all questions) | 99.37% | 73.51% |
| Exact among answered answerable questions | 4.83% | 23.59% |

An always-abstain baseline is **50% overall exact** on this balanced set. The current reader does not beat that trivial baseline on overall exact. A5 is an **experimental baseline and a failed broad reading competence gate**, not complete English understanding. The fixed baseline is a joint no-lexical/no-learning comparator; improvement cannot be attributed solely to WordNet. The specific weaknesses are compositional clause roles, discourse/coreference, ambiguity and negative evidence. We need executable text-to-event/role grounding and independently verified entailment, rather than more overlap heuristics or simply more vocabulary.

All 93 ordinary Rust tests and 1,137 prior research regression cases passed. Actual Chromium local reader smoke test (desktop and 430px width) returned the correct authored date example and exact byte-offset evidence, no browser errors/overflow. The independent official dev predictions did not change the frozen code or database fingerprints.

## Local use

Restore the private A5 workspace checkpoint over the earlier Phase45 + A4 checkpoint, keeping `Idea-app/v5/idea.grafeo` alongside the original licensed `idea.wordnet.grafeo` and `idea.wordnet.LICENSE.txt`. Then:

```sh
cargo build --manifest-path Rust-Research/Cargo.toml --bin idea --locked
Rust-Research/target/debug/idea Idea-app/v5/idea.grafeo web 8765
```

Open the loopback address printed by the executable. No public deployment. The trained graph and raw benchmark artifacts stay private; source and aggregate results only are published. Rust coding is the next language after a satisfactory English foundation, not a substitute for it.
