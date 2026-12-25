# A9 window-local long-document evidence reader — authored development slice

New Rust-only `Store::a9_read_evidence_windows(&self, passage:&str, question:&str) -> Res<Value>` delegates to the *actual* existing `Store::a9_read_evidence` API for each permitted window. This does not change A9 reader semantics, learned graph, proof checker, identity policy or independent frozen evaluation candidates. No external corpus, benchmark gold or held-out prediction has been used.

## Input and boundaries

Explicit blank-line-delimited blocks only (the existing local reader convention); soft line wraps remain inside the same block. Each disjoint contiguous window consists of complete adjacent eligible blocks with original bytes, including internal separators. No paragraph/sentence splitting, truncation, parser-independent sentence claims or lexical overlap fallback. Conservative count of raw ASCII periods is an upper bound on the existing local reader's proposed sentence segments; it is not a new linguistic sentence detector. Each window <=16,384 bytes and <=32 raw periods. A single block exceeding either limit is withheld whole and is a barrier: windows never stitch source text across withheld content. Unsupported punctuation/grammar still rejected by actual local decoder. No closed-world negation, missing-answer inference or global fact inferred from unexamined/unsupported windows.

Document limit 256 KiB UTF-8 bytes, question 2,048 bytes, <=512 explicit blocks, <=32 synchronous local calls. Additional aggregate limits 256 exported candidates, 512 witnesses, <=512 KiB serialized receipt+candidate projection per window, <=2 MiB full serialized response. The elapsed limit (30 seconds) is **cooperative**: stops scheduling additional calls after elapsed budget; cannot interrupt a current synchronous local call. The actual local reader retains its existing internal limits. A bounded counting JSON writer checks size without serializing oversized output into a temporary buffer. A local call itself necessarily materializes its bounded response; wrapper cannot impose a hard in-call memory interruption. Oversized receipt/window projection is withheld whole, not partially clipped; if final envelope exceeds cap all candidates withheld rather than a partial proof. Whole blocks and windows not examined due planning/resource limits are explicitly listed with offsets and unresolved reason. For whole document/block-count limit, no partial processing. Digests of supplied raw document/question identify output; no source is persisted to Store.

## Output contract

`schema=idea-a9-evidence-windows-v1`, status `local_evidence_candidates` only if a local A9 result has an actual positive candidate and passes all remap checks. Root `verified_answers=[]`, `globally_verified=false`, `complete_answer_verified=false`, `cross_window_identity_resolved=false`, `cross_window_inference=false`, `world_commitment=false`, `asserted_world_fact=false`, `raw_text_persisted=false`, `closed_world=false`.

Each `windows[]` row carries unique window namespace (whole source SHA + index + exact byte range), complete block indices, precise window status, unresolved flag, original-document admitted/rejected spans where supplied and untouched local receipt with SHA. The receipt retains **window-local original coordinates and internal joined-coordinate execution**, not a document-global proof. Root `local_evidence_candidates[]` carries window ID + local candidate index + original local entity key, original-document answer spans and original-document whole/predicate/role mention/ground spans. Every remap validates UTF-8 bounds and exact returned text against both local substring and original document. Validate positive local root answer projection against actual per-execution answers and local proof receipt source snapshot/count/commitment; selected answer spans must exactly match selected role witness mentions. Local proof and source hashes scoped only to that window. Identical local-content windows may have identical local graph entity IDs/receipts; **window ID must remain part of candidate identity**, no deduplication by ID or spelling. No global entity identity or multi-window deductions.

Unknown, unsupported, missing/ambiguous reference, resource bounds, local error, receipt-invalid, and unconfirmed name alternatives explicitly unresolved with zero root positive candidates for that window. Conditional alternatives preserved only inside original local receipt, never promoted. A positive window can also have rejected blocks or unresolved alternative executions; preserve unresolved flag. No assertion that even a fully admitted window exhaustively answers the question. Root unknown means no proved local answer, not false. Candidate display evidence is not global answer or truth.

## Authored smoke

The tests use only authored examples, including exact UTF-8 offsets, soft line wrap, >32 raw period block separation, overbudget block withheld as barrier, duplicate-content windows with distinct namespace, invalid/stale UTF-8 span and digest rejection, serialized output counting, and actual registered-prior Store test over >16 KiB document with identical supported local blocks on either side of oversized block. Actual proof results remain window-scoped. The actual Store smoke compares entire pre/post in-memory record map; physical non-lock files independently hashed before/after. Tests do not access protected sources or independent gate data. See private exact authored exposure delta. This is not a new independent language benchmark.

Run:
```sh
IDEA_A9_WINDOWS_SMOKE_DB=/path/to/disposable/idea.grafeo cargo test --lib a9_reader_windows::tests:: --offline --locked -- --nocapture
cargo build --bin idea --offline --locked
# Actual CLI and protocol are separate app integration:
idea /path/to/disposable/idea.grafeo a9-read-evidence-windows "RAW_DOCUMENT" "RAW_QUESTION"
# JSON lines: {"op":"a9-read-evidence-windows","passage":"...","question":"..."}
```

## Verified authored execution

- Native test run: 7/7 checks passed, including actual registered-prior Store test explicitly enabled (12.23 s total test runtime), not skipped. Complete Store record map unchanged.
- Cold actual CLI on a >16 KiB authored document: two supported complete-block windows separated by one overbudget whole block. Two local candidates/two witnesses, identical local entity key but distinct window IDs and original source positions. Independent original-byte validation of every emitted answer/witness/predicate/role mention/ground, and exact local receipt digest replay. Named-reference variant produced zero root candidates, both windows unresolved; root resource-limited because of withheld oversized block.
- Actual JSON-lines protocol on 33 authored explicit blocks: two disjoint windows with raw-period counts 32 and 1, two local candidates/two witnesses, 31 rejected whole blocks in first window explicitly unresolved, second window locally supported. No root verified answers/global commitment.
- All physical non-lock graph/companion files byte-identical across unit and cold CLI/protocol runs on the disposable registered-prior copy. No canonical/frozen graph modified.
- Private exact authored fixtures and exposure hashes are retained. The demonstration is development only; no external/human held-out or full-language score.
