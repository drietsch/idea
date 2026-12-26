# A9z pretraining audit import remediation

The initial actual frozen invocation stopped in the Python independent
verifier before the first teacher measurement or heldout query. Its first
11 successful RPCs end at `a9z-start`: the exact prior proof/source status
and point regression receipts were read, and one preregistered root scene
and root inventory were recorded. No teacher event was appended.

The traceback identifies `_value` in the frozen
`Idea-app/a9z-staging/integration/audit.py`: it calls
`json.loads(canonical(value))` without a module-global `json` binding.
The candidate, original audit and outputs must remain unchanged.
A separate invocation wrapper may explicitly import stdlib `json`, bind it
to the already-loaded frozen `audit` module, and then invoke the unchanged
driver. It is an import-only verifier fix, not a model change or change to
prospective test design. A fresh exact disposable graph clone is required
for the actual resumed run because the interrupted graph already contains
the root records.

Offline verification:

```sh
python3 -B Idea-app/a9z-audit-remediation/check_pretraining_import.py \
  graph-tools/a9z-root/actual
```

This checks all 14 Python source hashes enumerated by the actual freeze,
recursively scans each module/function/class symbol table for references to
unbound globals, and reproduces exactly the original missing `json`
NameError. No other unresolved global is present. It then changes only the
runtime module binding `audit.json = json` and independently runs the
captured root typed hash verification and raw attention check.

A separate second checker (staged A9z audit) reconstructs the original
root A8 record/artifact transcript from the actual successful ingestion
request and returned actual A8 ledger view, independently projects the
root scene, compares the complete active A9y source pin against its actual
prior source status and complete inventory, and recomputes all raw interval
hypotheses and typed root/source/history commitments. This verifies 7 actual
proof-linked operators, the previous 28 raw A9y extensions / 4 survivors,
24 raw interval hypotheses / 6 behavior classes, zero teacher measurements,
and the frozen next active index 2.

Frozen source files and existing original outputs remain untouched.
The checker accesses no database, starts no Store process, and reads no
heldout outputs. This static scan cannot prove every future runtime control
path. The full actual candidate still needs all prospective measurements,
six complete fixed streams, 24 actual heldout scenes, all controls,
cold replay and independent post-audit before a completed milestone claim.
