# Staged actual A11-T typed table application overlay (not applied)

This directory contains a source-only additive integration overlay prepared in a **separate canonical copy** under `graph-tools/a11-table-integration-probe/Rust-Research`. The currently frozen canonical A10b/FOLIO source was not edited and no actual Store or new human data was accessed. All original 150 canonical source/manifest files have exact SHA-256 commitments in `BASELINE-CANONICAL-SHA256.json`; `MANIFEST.json` records the four additions/replacements, exact unified `INTEGRATION.diff`, copied authored build fixtures, and metadata check outcome. Cargo dependencies and `Cargo.lock` are unchanged. Apply only after root authorization/freeze: verify every recorded baseline SHA, verify the two new module paths are absent, verify all four overlay SHA values, then copy exact relative `Rust-Research/` paths. If current source changed, reconcile the additive patch against actual latest source rather than overwrite existing work.

## Additive real typed execution entry points

- `Rust-Research/src/idea/a11_table_core.rs`: exact tested native authored interpreter copied from `../src/lib.rs`, with only an additive shared bounded strict transport parser for ≤4 MiB service envelopes alongside original 1 MiB input parser. The six pure tests remain included. All typed evaluation semantics and canonical receipts unchanged.
- `Rust-Research/src/idea/a11_table_store.rs`: `Store::a11_table_eval(table: Value, query: Value)` and `Store::a11_table_verify(table: Value, query: Value, receipt: Value)` require physically read-only Store. The core is pure and touches neither `self.book` nor `self.db`; no evidence, teacher, learning, policy activation, result caching or other write. Raw supplied snapshot and typed AST are strictly checked and evaluated; unsupported/missing/incomplete input returns `abstain_unsupported_or_incomplete` with null result, exact complete receipt is conditional snapshot authority only. Exact `verify` replays entire current table/AST receipt, refuses malformed/stale/tampered/oversized. Receipt input is not executable SQL or supplied Gold authority. Raw table and typed query limited to ≤1 MiB each, complete receipt ≤2 MiB. No claim that a table is persisted in the graph or externally authenticated; unrelated graph revision does not change semantics of an identical supplied snapshot. Future real persisted observations must bind actual A8 revision/source/rights separately.
- `src/idea/mod.rs`: register the two new modules only.
- `src/bin/idea.rs`: additive dedicated local read-only commands:
  - `idea DB a11-table-eval TABLE_JSON QUERY_JSON`
  - `idea DB a11-table-verify TABLE_JSON QUERY_JSON RECEIPT_JSON`
  - `idea DB a11-table-serve` strict JSON lines `{"op":"a11-table-eval","table":<snapshot>,"query":<typed AST>}` and `{"op":"a11-table-verify","table":...,"query":...,"receipt":...}`. Exact operation fields required; only these two operations permitted. Existing bounded draining line reader, ≤4 MiB transport, duplicate JSON key rejection, no floating-point data, regular-file-only CLI inputs with bounded streaming read. Every request opens physically read-only Store and closes before returning; no hidden generic dispatch or mutation route. Ordinary legacy commands, A10/A10b and FOLIO diagnostic route unchanged. No new public/web deployment.

## Prospective actual authored entrypoint check (NOT executed now)

After root freezes exact integrated source and binary and independently verifies prior regressions, use the generated exact authored Python/SQLite fixture from `../README.md`. `prospective_entrypoint_check.py` syntax-checks in staging; it is an actual-entrypoint driver for a **disposable graph only**, requiring frozen binary SHA and exact authored fixture SHA. Every fixed 28 direct valid case, nine invalid controls and three exact tamper/stale refusals run through actual read-only service. Additional current receipt verify, duplicate keys, extra authority fields, mutation route and oversized-line controls verify fail-closed and transport recovery; one valid exact direct CLI eval/verify compared. Before/after each service/CLI request the driver compares every physical graph/companion byte SHA and mode except cooperative lock inode; whole suite also compares actual read-only logical Book/root inventory before/after. No new data access, no typed result passed to English training, no Gold labels to candidate. Source-only stage ran no actual graph checks or new candidate outputs; freeze and execute this actual check separately.

Example after canonical integration and exact frozen candidate:

```sh
python3 prospective_entrypoint_check.py "$FROZEN_IDEA_BINARY" "$DISPOSABLE_GRAPH/idea.grafeo" \
  "$AUTHORED_FIXTURE_JSONL" --binary-sha256 "$FROZEN_BINARY_SHA256" \
  --disposable-graph-dir "$DISPOSABLE_GRAPH"
```

This proves only a typed finite runtime path. It does not answer a human utterance, learn a column binding, qualify SQuALL rights/novelty, map real SQL/headers/cells or establish language comprehension. The future human-language source gate requires separate independently licensed/qualified raw input custody, an exact prospective train/dev/heldout group freeze, generated typed executable meaning from raw English alone, and no Gold/label/access leakage.
