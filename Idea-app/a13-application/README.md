# A13 raw-English evidence path

This application slice is an additive Rust/Grafeo integration, not a neural model. It preserves the legacy reader and proof contracts. The new interface deliberately does not convert an incomplete linguistic candidate into a final answer.

## Run

With the repository's Rust 1.101.0 toolchain and exact Cargo.lock:

```sh
cargo test --locked --manifest-path Rust-Research/Cargo.toml --lib
cargo build --locked --manifest-path Rust-Research/Cargo.toml --bin idea
python3 Idea-app/snapshots/restore.py Idea-app/snapshots/v7j-public/manifest.json ./a13-data
IDEA=Rust-Research/target/debug/idea
"$IDEA" ./a13-data/idea.grafeo a13-passage-segments 'Dr. Néva helped a dog. Oril helped the dog.'
"$IDEA" ./a13-data/idea.grafeo a9-read-evidence-references 'Néva helped a dog. Oril helped the dog.' 'Who helped a dog?'
"$IDEA" ./a13-data/idea.grafeo a9u-reader-syntax-evidence 'Who helped a dog?'
```

The reader is nonmutating and the ordinary graph is not changed. The public v7j seed may lack the newer A9u registered catalogue; a missing prior yields a refusal, not a pretend parse. `a9u-reader-syntax-replay TEXT RECEIPT_JSON` recomputes current exact projection. `discourse-question-a13 ID QUESTION [CONFIRMED]` evaluates an existing local discourse. To demonstrate raw chart-only discourse observation, use a **disposable graph copy**, not the seed, and `discourse-observe ID SENTENCES_JSON`; then ask the A13 question. Class, role and source proofs are relative to the actual registered chart and local claims, not verified world facts.

The new reader's `legacy_selected_graph_witnesses` are relative to a legacy selected candidate; `a13_conditional_execution` and its separate original-source-coordinate view enumerate all retained Phase33 graphs, not all possible parses. The new route keeps `verified_answers` empty. `passage_accounting` verifies byte geometry, not language segmentation; `question_syntax_hypotheses` is a separate finite grammar receipt. Explicit resource/refusal and unresolved identity statuses dominate. The default `a9-read-evidence` command remains the same.

## Verification boundaries

A complete source-only native integration and authored smoke are separate from unbiased human language measurement. Run the independent Python gate in `../english-competence-gate` only against a qualified, prospectively frozen corpus under independent custody; it cannot grant semantic credit merely for a matching string or a self-issued proof. See [next phases](NEXT-PHASES.md) for the next implementation and evaluation gates.

## Native authored results

Using exact Rust 1.101.0 and locked Grafeo 0.6.4, the baseline passed 393 native library tests and the integrated code passed **419/419**, with 26 new tests (including 10 passage-accounting tests, four grammar-bridge tests, six semantic question tests and six reference tests). Both optional actual Store tests were additionally executed against a restored v7j graph, not merely skipped in the normal test suite. Standalone independent evaluation passed 24/24 authored tests.

Eight paired legacy raw-reader RPC replies were byte-identical across the two binaries. On the same eight *authored* cases, the new route preserved positive conditional witnesses for the original supported case and gained conditional witnesses for two formerly unsupported cases: the open definite paragraph, and the two-class WHAT question. It retained refusals for negation/report scope, missing derivation, unsupported WHY and unresolved named identity. The graph's 19 non-lock files were byte-identical after baseline and new reader runs. A separate disposable persisted-document test returned “a book” at byte span 12..18 with two independently checked class constraints and one independently verified positive typed proof; complete candidate census and final answer remained false. A separate fresh graph refused the absent A9u catalogue, exact replay passed, and tampered replay refused. See [aggregate native result](AUTHORED-NATIVE-RESULTS.json) and [verification](VERIFICATION.json). The diagnostic tests do not establish an independent real-English coverage increase.
