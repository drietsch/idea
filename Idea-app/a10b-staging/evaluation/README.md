# A10b authored instrument recipe preflight

This is a fixed, independent discrete-simulator instrument, not human English
evidence. It does not import candidate Rust or invoke a real Store and is not an
actual A10b result. It follows `a10b-clarification-actual-plan/AUTHORED-SCENE-PLAN.json`
without changing that plan; generate and compare its complete fixed JSON:

```sh
python3 Idea-app/a10b-staging/evaluation/instrument.py > /tmp/a10b-instrument.json
cmp /tmp/a10b-instrument.json Idea-app/a10b-staging/evaluation/AUTHORED-INSTRUMENT-RECIPES.json
```

The actual driver must ingest only each stage's `mutations` in listed order,
on a fresh disposable ledger. Use the existing A8 evidence operation, compare
actual entire view to `cumulative_view` and independently project the valid
stages. Keep prior invalid artifacts and supersessions; no tombstone, synthetic
answer, or wholesale ledger replacement. The after-absence-12 stage is the
fixed intermediate checkpoint before the remaining corrections. The
after-absence-17 checkpoint is also invalid; mutations for it and
after-certificate may be appended together after the actual intermediate
read as required by the already committed check sequence. Preserve exact prior
and current receipt bytes and generations. Use the separate alias-permutation
ledger for D2. The visible scope labels/endpoints are compared independently;
the raw service prompt equality, handle behavior, reducer decisions and
receipt pins remain untested here.

Preflight checks the complete trajectories as separate teacher input, never
passed to the Store. It reconstructs the complete typed artifact hashes,
negative extents, ordered record IDs, coverage witness lists, replay digest,
scene projection and direct witness/certificate semantics using prior
independent A9z instrumentation. The D1 direct teacher and projected scope
answers agree on [true,true] before and [true,false] after. Both intermediate
stages refuse due to the stale certificate's positive witness inventory; the
unchanged early record IDs, point-sample record IDs and visible interval
descriptors remain exact. D2 manifest alias ordering permutes without scope
geometry or truth changes, but the revision and projected scene hashes change.
Other D2 controls and actual A10b requests have not been implemented or run.
