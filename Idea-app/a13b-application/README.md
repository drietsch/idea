# A13b named-reference and owner-aware grammar diagnostics

This adds two read-only language-hypothesis routes to the existing Rust/Grafeo application. Existing A9 and A13a readers, their receipt shapes, and the original graph store remain unchanged. The application still does not declare unrestricted human English competence or verified final answers from incomplete syntax and identity.

## Named reference decomposition

```sh
cargo test --locked --manifest-path Rust-Research/Cargo.toml --lib
cargo build --locked --manifest-path Rust-Research/Cargo.toml --bin idea
python3 Idea-app/snapshots/restore.py Idea-app/snapshots/v7j-public/manifest.json ./a13b-data
IDEA=Rust-Research/target/debug/idea
"$IDEA" ./a13b-data/idea.grafeo a9-read-evidence-named-hypotheses 'Emma gave a book to a boy.' 'What did Emma give to a boy?'
```

A13b makes every locally introduced named-alias candidate explicit, preserving an open outside-domain possibility and no automatic identity confirmation. Each retained Phase33 graph and local hypothetical reference has its own execution and class-constraint receipt. Complete known local class/query census, exact role binding, source spans and independent typed proof are checked, and incomplete or resource-bounded evaluation never becomes a final answer. The raw reader remaps alias grounds, class evidence, and answer/witness spans into original source bytes, checking exact ordered execution census and monotone UTF-8 occurrence geometry, including identical repeated sentences. Its claims concern admitted positive passage candidates, not a fully interpreted whole document or real-world identity. The historical Phase33 chart retains a bounded ranked candidate list; this route does not use a score to choose truth among retained graphs, and never claims the list is exhaustive.

For a persisted-document example, use the separate `discourse-question-a13b ID QUESTION` command against an existing discourse. `discourse-observe` is mutating and should be used only on a disposable working copy for authored experiments. New reader output keeps top-level `verified_answers` empty; a conditional witness is not a verified final answer.

## Owner-aware syntax closure

`a13b-owner-closure-propose DIRECTORY TEXT` and `a13b-owner-closure-replay DIRECTORY TEXT RECEIPT_JSON` are read-only diagnostics under the exact existing A9w directory protocol. They bind both materialized per-path selected fragment IDs and the union to separately verified relevance receipts, preserve original physical owner partitions (even repeated identical wrapper variants), enumerate complete rooted trees in the bounded admitted fragment domain, and independently compare placements, trees, and proofs. Open ports alone never create a parent edge. Weak lexical and fragment alternatives are retained but are not reusable proofs. Every accepted or rejected producer placement/domain/tree trial is charged against the existing state and structural work caps; refusal yields no partial proof. The public source-only package intentionally does not distribute the exact private A9w catalogue or witness directory. A missing or mismatched directory is a refusal, not an accepted synthetic prior.

See the [A13a next-phase plan](../a13-application/NEXT-PHASES.md) and [independent English evaluation gate](../english-competence-gate/README.md). Neither authored controls nor finite tree closure independently measure broad English coverage. A fresh rights-qualified, novelty-qualified corpus and independently checked meanings/evidence are required before any such claim.

## Native authored results

Using exact Rust 1.101.0 and Grafeo 0.6.4 locked dependencies, baseline 419 native library tests and integrated **437/437** tests passed. Three optional actual Store tests were additionally executed on a restored public v7j graph. Independent focused native reviews passed 24 owner-closure tests (including 64 exact rooted trees in one bounded authored fixture), 32 named-reference tests and three mapper tests. These are overlapping review suites, not additional independent human examples.

Eight paired legacy A13a raw reader RPC responses remained byte-identical across binaries. In these eight authored raw cases, two previously unsupported named questions now yield one conditional positive source witness each. The known direct two-class question retains its witness. Missing name, missing class, negation, quotation and unsupported WHY produce no positive witness, with the missing-class case retaining the open alias hypothesis. All 19 restored graph non-lock files remained byte-identical across reads. Separately, a disposable persisted-discourse actual Store run produced “a book” with one independently checked class constraint and one typed positive proof under a **hypothetical**, not confirmed, named reference. Missing name produced zero witnesses. Fresh actual CLI invalid directory propose and replay both failed at the existing custody gate, with no output proof. The exact valid private owner directory was not available and successful application-level owner closure against it is unverified. See [aggregate native result](AUTHORED-NATIVE-RESULTS.json) and [verification](VERIFICATION.json).

These demonstrate bounded authored integration, not an independently measured real-English coverage gain.
