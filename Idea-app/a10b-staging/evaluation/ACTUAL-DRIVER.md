# A10b actual gate staging

The earlier README documents the original D1 and alias-permutation fixture
preflight. The remaining five D2 recipes and 54-request actual driver are
now staged, prospectively fixed, without a new candidate evaluation.

Pure preparation and fixture plumbing:
```sh
python3 Idea-app/a10b-staging/evaluation/instrument.py >/tmp/a10b-d1.json
cmp /tmp/a10b-d1.json Idea-app/a10b-staging/evaluation/AUTHORED-INSTRUMENT-RECIPES.json
python3 Idea-app/a10b-staging/evaluation/d2_instrument.py >/tmp/a10b-d2.json
cmp /tmp/a10b-d2.json Idea-app/a10b-staging/evaluation/AUTHORED-D2-RECIPES.json
python3 Idea-app/a10b-staging/evaluation/preflight_driver.py
```

D2 additional scenes have complete manifest/membership and sampled boundaries,
but intentionally no transition witnesses or interval coverage: the four alias
adversaries each preserve their full literal exact-hit inventory, independent of
truth. The valid scope mutation changes early-window end 10 to 9, retaining
all boundary sample record IDs and no dangling certificate. The independent
projector accepts both revisions. Only the new exact geometry may be offered.

Full actual gate requires the final real candidate binary, reviewed source
integration and all original private prior graph/archives, not a placeholder
binary. The freeze program does not invoke that binary:
```sh
python3 Idea-app/a10b-staging/evaluation/freeze_a10b.py \
 BINARY Idea-app/v7s/idea.grafeo graph-tools/a10-root/actual \
 graph-tools/a9z-root/actual-r2/LEARNED-GRAPH-MANIFEST.json FROZEN_ACTUAL.json
python3 Idea-app/a10b-staging/evaluation/actual_gate.py \
 BINARY Idea-app/v7s/idea.grafeo NEW_OUTPUT \
 --prior-dir graph-tools/a10-root/actual \
 --clean-graph-manifest graph-tools/a9z-root/actual-r2/LEARNED-GRAPH-MANIFEST.json \
 --freeze FROZEN_ACTUAL.json --execute-frozen
```

The exact prior A10 main graph is rebuilt from clean v7s and the one archived
partial observation request, then the C7 and adverse branches replay exact
archived setup requests with exact prior responses and Book pins. The exposed
adverse raw requests retain original wording and ledger/world but remove prior
explicit extent for the separate clarification interface. D1/D2 query ledgers
use only fixed A8 mutations. Each measured request opens and releases a
read-only Store; the local in-memory trusted handle registry persists in the
service process, and separate authenticated fixture setup/correction commands
mutate only the disposable graph.

Every measured row exports and compares physical file byte/mode manifests and
full exact Book generation both before and after the read, including malformed
transport. Setup and correction stages receive their separate generation
checkpoint and exact mutation replies, not counted as query requests. Only
completed disposable branch graph families are removed after the exact
generation/physical audit; no raw private logs, archived Books or base clean
graph are removed. A failed prerequisite is explicitly recorded as a blocker
for every dependent fixed row; no invented token or receipt substitutes for an
actual one. The gate preserves denominator 54 even if fewer requests could
actually be sent. A separate independent auditor must verify the exact Book
and candidate receipts, rather than relying merely on driver shape checks.

Private output contains complete trusted issuance/receipt details and must
not be published as public source. Opaque handles do not appear in aggregate
summary. The two tamper rows 51/52 omit an actual disjoint partition index and
alter an actual positive selected witness pin, respectively. Parent receipt
hash is recomputed and nonvacuity logged. If the genuine prior receipt or
witness is absent, mark the row blocked; no transport-only fake pass. Mock
preflight exercises these code paths using archived prior C7 diagnostic
grounding only and is not an actual gate result.

No actual aggregate overflow beyond oversized transport is demonstrated
by this driver; no human English or Rust coding competence is claimed.
