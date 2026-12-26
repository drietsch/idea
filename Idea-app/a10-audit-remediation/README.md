# Independent audit-only wire-path remediation

The source and actual A10 gate remain frozen and unchanged. The original
independent auditor succeeded on the first six main questions and stopped on
Z1 (RPC sequence 7) with `KeyError: active_interpretation_inventory`.
Reproduction is retained privately as `FROZEN-AUDIT-MAIN.log`
(SHA256 75b536ddd03ef1250bd6e21c9f7b143d54c343bf09a3698d5991e1667fd6fa11).

The final, prospectively frozen Rust adapter intentionally deduplicates this
exact list after successful interval evaluation. It retains all raw entries
in `groundings[].interpretation_inventory` and explicitly declares the path
as `active_interpretation_inventory_path`. The initial independent auditor
still expected the redundant top-level list. All root census, policy history,
operator proofs, actual scene, alias inventory and historical hypotheses had
already matched before that missing-key error. The replacement accepts
neither missing inventory nor a digest-only substitute: it requires the
exact declared path, independently rederives every raw hypothesis
interpretation from the committed Book, and compares the complete ordered
rows. Existing per-binding physical scope, per-member witness/coverage,
completion, model-answer and reducer checks are unchanged.

The exact diff is `query-wire-path.diff`. Frozen original
`../a10-staging/audit/query_audit.py` has SHA256
3fa671083dd7e5e564c24660a66213c8972639267960925b0d355f2e041aac5e.
Separate remediated copy SHA256:
630a8166061af9246f45d83be63e1561514cd9bda4459ac87f7ee9fdc0dbc706.

Run the frozen independent batch driver with only the separate replacement
checker using:
```
python -B Idea-app/a10-audit-remediation/run_audit.py OUTPUT
```

No candidate tuning, training, rerun, graph edit, receipt change, new query,
or denominator change. This fixes an independent verifier wire assumption,
not a semantic or candidate failure.
