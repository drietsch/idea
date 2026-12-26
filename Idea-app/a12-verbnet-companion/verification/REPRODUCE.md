# Local native verification and lexical companion rebuild

Use the released Rust source and locked dependencies to build `idea`. The recorded verification used Rust/cargo 1.101.0, `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2 cargo build --locked --offline --bin idea` from `Rust-Research`. A new build has its own binary hash, so freeze it and the exact source inputs before running the authored checks.

Use the separate [canonical licensed candidate seed](../../snapshots/verbnet34-v7-candidate-only-v1/README.md). Check its `SHA256SUMS`, including the exact author license notice and independent source audit. Do not fetch the original XML or examples; only the narrow, reviewed projection is supported. It preserves held alternatives and cannot assert complete lexical coverage, sense, role, template or world authority.

For the isolated complete native lexical gate, define absolute paths `IDEA`, `ART`, `NOTICE`, `AUDIT`, `WORK` (a new working folder) and `SCRIPTS` (this directory). Keep logs and reports outside the isolated graph parent, and keep the downloaded source artifact immutable. Before invocation record the exact executable, source scripts, artifact/notice/audit and selected fixture hashes in a local frozen manifest. Never register the prior in your existing work graph just to test it.

```sh
mkdir -p "$WORK/lexical" "$WORK/results"
"$IDEA" "$WORK/lexical/idea.grafeo" init
"$IDEA" "$WORK/lexical/idea.grafeo" question-book > "$WORK/results/lexical-book-before.json"
python "$SCRIPTS/verify_unregistered_refusal.py" --exe "$IDEA" --db "$WORK/lexical/idea.grafeo" --receipt "$WORK/results/unregistered.json" --execute-frozen
python "$SCRIPTS/verify_runtime.py" --exe "$IDEA" --db "$WORK/lexical/idea.grafeo" --artifact "$ART" --license "$NOTICE" --audit "$AUDIT" --out "$WORK/results/lexical.json" --execute-frozen
"$IDEA" "$WORK/lexical/idea.grafeo" question-book > "$WORK/results/lexical-book-after.json"
python - "$WORK/results/lexical-book-before.json" "$WORK/results/lexical-book-after.json" <<'PY'
import sys,json
a,b=[json.load(open(p)) for p in sys.argv[1:]]
assert a['record_count']==0 and b['record_count']==1
row=b['records'][0]; assert row['key']=='source:verbnet-3.4-narrow-v7'
assert row['record']['kind']=='IdeaVerbNetLexicalPrior' and row['record']['links']==[]
assert row['record']['value']['world_commitment'] is False
PY
```

Expected: one exact source root, 4,580 lookup-group hashes matching the independently generated expectations, registered/unknown/held-only/mixed controls, idempotent registration, forged receipt refusal and exact read-only behavior. The output is an aggregate verification result, not a human English score.

For public staleness smoke tests, download the separate [A12 authored role and raw fast-start seeds](../../snapshots/A12-AUTHORED-SNAPSHOTS.md), verify the package hashes, and extract each to its own disposable folder. The original verified gate used corrected authored role/raw fixtures with 1,354/1,360 records; those can be regenerated from their original published authored acquisition drivers. These public *ready* seeds instead contain 1,352/1,359 records, so expect different physical/Book hashes and counts while requiring the same exact preservation and stale-generation behavior. Neither variant is an independent human benchmark.

```sh
# $WORK/role and $WORK/raw contain only the separately extracted idea.grafeo
# files; put any README or manifest outside their test directories.
python "$SCRIPTS/verify_additive_staleness.py" --exe "$IDEA" --db "$WORK/raw/idea.grafeo" --artifact "$ART" --license "$NOTICE" --audit "$AUDIT" --tamper-root "$WORK/raw-negative-copies" --out "$WORK/results/raw.json" --namespace raw --id raw-initial --execute-frozen
python "$SCRIPTS/verify_additive_staleness.py" --exe "$IDEA" --db "$WORK/role/idea.grafeo" --artifact "$ART" --license "$NOTICE" --audit "$AUDIT" --tamper-root "$WORK/role-negative-copies" --out "$WORK/results/role.json" --namespace role --id direct --execute-frozen
```

Expected: every existing logical row preserved, exactly one additive source root, stale old-generation and current-generation dependency requests both refused, exact author license bytes, corrupted/missing sidecars and bad source pins rejected. Do not interpret that refusal as an English failure; it is a conservative scope guard. The two namespaces must not be merged.
