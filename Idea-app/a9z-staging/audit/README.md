# A9z independent prospective audit

This directory is **staged**, separate from the frozen A9y application and from
the authored A9z oracle. It makes no claim that A9z has run in the actual
Grafeo application. Python is used only as a second independent verifier; core
runtime and persistence remain Rust.

## Run now (authored fixtures)

From the repository root:

```sh
python3 Idea-app/a9z-staging/audit/test_audit.py
python3 Idea-app/a9z-staging/audit/oracle_audit.py
```

The latter independently reconstructs four prior toy point-frame histories,
every raw source scaffold/role product, all six interval programs for every
retained structural model, and exact active max-min choices. It streams all
six complete fixed authored heldout groups (4,284,720 rows), compares every
count, polarity, result SHA-256 and the first/last teacher-true/false indices
to the immutable `a9z-interval-events/AUTHORED-RESULTS.json` report. The optional
`--quick` flag only verifies source/training freeze (not heldout). Its expected
denominator includes no actual observations. It does not import the first
oracle or use learner outputs to choose cases.

Optional isolated staged implementation crosscheck:

```sh
cargo build --manifest-path Idea-app/a9z-staging/audit/wire-probe/Cargo.toml --locked
A9Z_PROBE="$PWD/Idea-app/a9z-staging/audit/wire-probe/target/debug/a9z-audit-staged-wire-probe" \
  python3 Idea-app/a9z-staging/audit/test_audit.py
```

The probe only accepts authored JSON fixtures and returns staged Rust evidence
or semantic core wire outputs. It never opens a Store. Test comparisons include
typed witness/source/artifact/scene digests, all raw interval hypotheses,
active choice replay and complete signature receipt. The independent Python
checker uses separate algorithms: relation composition for binary occupancy
reachability, explicit combinations for ordered witness subsequences, exact
count completion and exhaustive active behavior columns. 1,000 deterministic
partial-history constraint sets are checked against exhaustive 32-state-trace
enumeration (five points), including explicit directed negatives.

## Future actual Store post-audit API

Do not supply toy operators/models or caller-invented source/projection hashes
to the actual audit. Preserve successful and refused actual requests and
responses, order and scenario identity; receive the full current A9x procedure
inventory from the Store and A9y activation pin. Preserve prior source proof
and A9y independently audited full status/activation evidence.

- `evidence_audit.LedgerTranscript.accept(ledger,mutations,response)` reconstructs
  the A8 ledger and immutable artifact records from the exact successful
  source/observe/correct request and actual resulting `evidence_view`. Keep
  payload strings/digests unchanged. `cold_view` verifies actual reload. No
  failed mutation may be fed as successful. `project` independently checks
  typed prefixes, current source/artifact links/hashes, exact member/point/
  transition/coverage provenance, full same-source witness listing and
  endpoint/order/continuity, and bounded partial history feasibility.
  The actual `evidence_view` cold graph check enforces artifact links/kinds;
  if a separate physical graph export is available, compare all artifact
  records byte-for-byte against the transcript reconstruction.
- `store_audit.verify_source_pin(pin,inventory,previous)` independently
  reconstructs the live prior A9x raw behavior programs, all three source
  histories, complete A9y scaffold+role alternatives and extension
  inventories, and A9y active raw survivors using all currently applicable
  procedure IDs. It checks proof receipt inventory hashes and typed source
  model commitments; it **does not rerun Lean proofs** or recover omitted
  older raw artifacts from their hashes. Actual gate requires prior full
  A9y evidence/activation independently audited, supplied as `previous`.
- `verify_status(status,inventory,ledger_views,artifacts,prior_a9y,old_root)`
  checks actual interval root digest, exact alias/model/proof inventories,
  complete whole-clock signature, ordered historical teacher hashes,
  independently projected A8 scope at every immutable revision, exact
  active attention and correction lineage, and current activation/live
  dependency. `ledger_views` and `artifacts` must come from the independent
  observed mutation/cold transcript above, not copied from status. Use
  `allow_stale=True` only for overt stale-control checking. For source-stale
  compact refusals that omit the full status, independently verify the
  changed prior source or operator inventory and require explicit null
  answer; never treat an omitted status as positive authority.
- `verify_query(receipt,scene,activated_status)` checks an actual full
  application receipt after independent current status and evidence checks:
  all token-boundary alias hits and covers, every raw candidate's scope
  interpretation, exact ordered witness IDs/coverage IDs and all operator
  count-completion outcomes. It verifies deterministic scope and receipt
  SHA-256. A null/refusal with no full grounding inventory must be separately
  accounted against its specific invalidated evidence, bounds or source.
- One `StreamAudit(manifest,actual_alias_scene,activated_status)` for each
  actual heldout read-only locked stream. For every successful exact ordered
  chunk call `chunk(requested_offset,worlds,receipt)` using original request
  signatures. It verifies every raw interpretation, finite prediction,
  chunk body and receipt hash, exact offset/count/world digest and rolling
  chain. Call `close(receipt)` only after all 714,120 rows. A denied or
  incomplete stream contributes no complete-group result. Pass six complete
  reports to `verify_stream_gate`; it checks all fixed denominators/polarity
  indices and reports actual coverage and correctness without assuming success.
- `verify_fixed_observations(records,activated_status,frozen_heldout,ledger_views,artifacts)`
  requires precisely 24 actual records identified by (window, raw frame,
  fixed signature index), actual independent current A8 projection (explicit
  full member log coverage), exact observed whole-horizon signature from
  complete measurement rather than interpolated points, teacher truth,
  actual/cold replayed apply receipts and exact verify acknowledgement.
  No replacement by successful predictions. For a heldout subinterval,
  the full signature may be independently established by complete
  whole-clock coverage or independently witnessed state at every point.
  The queried event still requires its own relevant interval log coverage.

Actual gate still requires all prospective refusal/adversarial controls,
stale source/program/teacher/evidence, same-label correction and cold
replay, actual persisted learned graph preservation, and A9x/A9y regression
checks. The staged functions support those comparisons; no full actual RPC
log, independently authenticated sensor, human test, or autonomous coding
capability is claimed here.
