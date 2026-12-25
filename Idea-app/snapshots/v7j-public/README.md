# IDEA public fast-start graph v7j

A reviewed, directly restorable Grafeo state for the Rust IDEA application. It avoids relearning the already published reviewed graph when rebuilding locally. The native runtime is built from exact source commit `fa2929b607c3284bd076beb9cb012167861fb60c`; that source commit is deliberately separate from this snapshot transport commit. The graph is not the full private research or evaluation state.

* ZIP: [GitHub release asset](https://github.com/drietsch/idea/releases/download/graph-v7j-public/idea-graph-v7j-public.zip), 41,595,984 bytes, SHA-256 `b436ce876a8792247f2aa04eb7268d42dfed5661e5cf23ed7b440fad18dfb29c`.
* [Manifest](https://github.com/drietsch/idea/releases/download/graph-v7j-public/manifest.json) records every file/part hash, exact source pin and provenance.
* Native main graph: 2,329 committed records, logical SHA-256 `1013bd8ec722546843120e1d95489d1fe96545a25abc220fb34a9df892276135`.
* 19 files, including main Grafeo DB and 17 byte-identical third-party companion/license files inherited from v7h. See the included [NOTICE](NOTICE.md).
* Parent public release v7h only: 2,293 prior committed record payloads preserved byte-for-byte; 36 reviewed new records (2 opaque procedural inquiries, 29 active controlled simulator measurements, 2 activated policies, 1 promoted Nat-returning shared subtree, 2 typed Bool-returning wrappers).
* The prior WordNet, historical chart, licensed EWT lexical and syntax, PropBank and graph-derived knowledge remain in the reviewed public seed. Nothing is imported from private canonical research graph, raw training corpus, human observations or independent evaluation.
* Actual conditional procedural and library outputs are checked only inside the declared finite complete-set world domain (universe size 1–4). This release is not full English understanding, unbounded equivalence, real-world truth, or demonstrated faster search.

## Fast restore

From a repository checkout, using Python 3 for the transport integrity check (the deployed application/runtime is Rust-only):

```bash
git worktree add --detach ../idea-v7j-source fa2929b607c3284bd076beb9cb012167861fb60c
cargo build --locked --manifest-path ../idea-v7j-source/Rust-Research/Cargo.toml --bin idea
python3 Idea-app/snapshots/restore.py Idea-app/snapshots/v7j-public/manifest.json ./idea-data-v7j
../idea-v7j-source/Rust-Research/target/debug/idea ./idea-data-v7j/idea.grafeo snapshot-audit
```

The generic restore helper assembles the checked-in 8 MiB immutable parts if the ZIP is absent; alternatively download both release files into one directory and pass that directory's manifest. Use an empty target directory. Do not copy or overwrite a live mutable database. The native runtime expects adjacent companion databases at their exact restored relative paths.

The ZIP and part-only restore paths were separately checked with the exact candidate binary; they recovered the same logical digest. Full prior functionality and the new procedural/library receipts are checked by the scoped read-only verification script. Source-level generation scripts document the fresh controlled acquisition only; do not run them against frozen or personal databases. The CI workflow rebuilds exact source, re-verifies all committed-record deltas and proof replay, validates cold functionality, and then creates the immutable release only if it does not already exist. Raw audit dumps and evidence traces are not committed.
