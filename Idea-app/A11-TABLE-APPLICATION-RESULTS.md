# A11: typed table execution in the actual Rust application

IDEA now has a bounded, native Rust typed table interpreter wired into the existing Grafeo-backed command-line and JSON-lines application. It runs exact typed input, not a learned statistical answer selector, and returns a replayable proof of the result for the supplied finite table. No table data or semantic observations are written to the graph by these commands.

## Verification

The full native typed interpreter reproduced 8,228 independent authored reference receipt hashes and typed results against the Python oracle and SQLite, including 8,200 outcomes over 820 finite tables and 28 direct cases. All 8,228 native receipts independently replayed. Nine unsupported or malformed inputs and three stale or tampered receipts refused.

The actual application binary (not the standalone interpreter) passed **46 service requests and two direct CLI checks** with a disposable copy of the reviewed 1,343-record synthetic graph. All 28 direct typed cases, nine invalid controls, three tampered receipt refusals, strict transport controls and subsequent normal request recovery passed. The entire graph's logical inventory, physical companion bytes and file modes were unchanged. Writes: zero.

The exact same application candidate then passed the full existing gates:

- A10: **52/52 prior RPC replies**, 26/26 prior legacy replies and an additional exact diagnostic, all adverse/performance gates passed.
- A10b: **54/54 native checks and 54/54 independent receipt/provenance checks** with all prior source and fixture commitments preserved except the four intentional additive Rust source changes. The original clean graph remained unchanged. No prior result was replaced by a partial score.

Exact candidate binary SHA256: `471b87eefb13d9e25136233a0a53a1445390bc8176beee51066b762b67db395a`.

## Read-only command surface

```text
idea DB a11-table-eval TABLE_JSON QUERY_JSON
idea DB a11-table-verify TABLE_JSON QUERY_JSON RECEIPT_JSON
idea DB a11-table-serve
```

The service accepts strict JSON lines for the two typed operations only. The table, query and receipt resources are bounded; malformed fields, duplicate JSON keys, unsupported types, incomplete inputs, stale or tampered receipts and oversized transport refuse safely. Verification recomputes the full typed receipt, including ordered row/column and source identities, predicate proofs, selected data and typed result, rather than merely matching an answer hash.

The result is conditional on the supplied complete table snapshot. The application does not assert the table is a verified fact about the outside world or that it has been stored as a graph observation. A real persistent table observation must have provenance, rights and revision evidence before it obtains authority.

## Scope of current evidence

This is a useful native application foundation for composed filters, projections, counts, comparisons and aggregations. The mathematical oracle deliberately distinguishes expressions that happen to yield the same answer on one table but differ on counterexamples.

It is **not** an English-to-SQL parser, proof of general SQL equivalence, or a demonstration of unrestricted English understanding. No weights, conventional LLM, gold query, or human question was used by the typed evaluator. The licensed SQuALL/WTQ research has completed the source metadata census; a separate historical content-rights, group novelty, raw utterance-to-typed-operation learning and independent executable gold validation gate is still required. Raw tables, annotations, private ledgers and private proof logs are not included here.

The authored tests and fixture generation are reproducible under `Idea-app/a11-table-staging/`. Existing Rust application and graph formats are preserved. The next step is a compositional relation/event semantic layer with explicit ordered roles and independently grounded meanings.
