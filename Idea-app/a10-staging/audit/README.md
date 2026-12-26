# Independent A10 prospective auditor

No Rust learner, Store, evaluator, or adapter is executed/imported. The auditor
consumes the private **read-only complete ordered Book export** and actual RPC
receipts/logs after freeze. Export contents and actual archival fixture remain
private; only audit source and aggregate results belong in public source.

- `book_audit.py`: independently reserialize typed Book, exact root/child key,
  kind, links and committed hashes; rebuild A8 revision/lineage and immutable
  artifacts at historical and current prefixes. Independently project point and
  interval evidence.
- `procedure_audit.py`: separate mathematical set AST evaluator, exact finite
  340-world proof-linked count projection, first counterexample, direct/expanded
  reusable procedure proof, source policy/measurement and dependency pins.
- `policy_audit.py`: replay all raw Cartesian historical candidates from the
  actual source pin records, retain exact identities and active-selection
  quotient, reconstruct observations/activation prefixes and stale authority.
- `query_audit.py`: validate complete repository census, exact actual query
  scene/alias inventories, certified exclusions and live/stale dispositions,
  each raw point/factor/interval model row with independently evaluated truth,
  interval member/witness/coverage/count completion, and cross-policy scope
  and tri-state reduction. Verify full query receipt commitment. An incomplete
  compact refusal is never considered a successfully completed authority audit.
- `audit_run.py`: consume the frozen driver's output directory, exact current
  Books by generation, full warm/verify/cold/adverse logs, exact prior legacy
  BEFORE/AFTER, setup evidence, basic measured performance and no-write
  checkpoint receipts. This consumes reported physical manifest equality;
  it does not open a graph. It verifies logical generation independently.

Run authored tests:
```
python -B Idea-app/a10-staging/audit/test_audit.py -v
python -B Idea-app/a10-unified-question-preflight/verify_fixture.py
```

Actual gate only after root's source/fixture/binary/graph freeze and separate
driver run:
```
python -B Idea-app/a10-staging/audit/audit_run.py OUTPUT
```

Single receipt:
```
python -B Idea-app/a10-staging/audit/query_audit.py BOOK-<sha>.json RECEIPT.json
```

The 340-world AST checker verifies stored representative and substitution
proofs and confirmed source observations; it does not reconstruct the entire
legacy A9j *selection catalog* search. Legacy catalog search is a frozen prior
gate and exact before/after regression. No external sensor/human semantics or
unrestricted English acquisition claim follows. Before actual outputs exist,
only the prospective authored tests are certified.
