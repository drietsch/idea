# A9z separate post-gate stable-object identity join

This is a fixed authored regression **outside the main A9z denominator**.
No new phrase, AST, operator, neural weight, source model, teacher measurement
or policy is learned. The test reuses the already active A9z interval factor
and exact learned quantifier identities, after the full main actual gate
and independent audit are complete. No new human-language corpus. No claim
of external sensor authentication or general English competence.

## Matched histories

All three objects A, B and C are in the restrictor. At tick 10 only A is at
the queried place. In both histories the exact interval is (10,20]:

- L: B enters at 12, A leaves at 14, A enters at 16, B leaves at 18.
- S: B enters at 12, B leaves at 14, C enters at 16, C leaves at 18.

At tick 20 only A is inside. In both logs point observations at 0,10,20,
site-pair identities, aggregate occupancy count at every integer tick,
transition timestamps and directions (with identity erased) are equal.
However the stable-object qualifying set for "leave and return" is
{A} in L and empty in S. Pooling events across objects creates a false
affirmative in S.

Use the existing A9z raw question grammar and independently grounded aliases,
not a new lexical expansion: "Did each/any/no silver tile leave and return to
the north bay during the watch?" binds (10,20] over the declared 0..20
discrete clock. This is representable through the **actual physical scope**
path and typed interval program; the compact finite signature batch is
intentionally limited to 4/5 ticks and does not represent this 21-point test.

| Evidence phase | Each | Any | No |
|---|---:|---:|---:|
| L complete | false | true | false |
| S no complete coverage | unknown | unknown | unknown |
| S sole A complete (false), B/C unknown | false | unknown | unknown |
| S complete | false | false | true |
| S stale certificate after explicit endpoint supersession | unknown | unknown | unknown |
| S revalidated certificate | false | false | true |
| L alpha-permuted fresh identities | false | true | false |
| S alpha-permuted fresh identities | false | false | true |

### Explicit revocation limitation

A8's correction mechanism supports same-source/same-event supersession,
and A9z supports negative exact directed-transition observations. Current
A9z does **not** expose an optional coverage-withdrawal/tombstone artifact.
Consequently this test is deliberately split into two actual cases:

1. Observe S's exact witnesses once with no interval certificates, then add
   A-only and full coverage to that same ledger without changing any
   transition records. This tests valid partial unknowns without falsely
   interpreting missing coverage as a negative.
2. On the complete S ledger, explicitly supersede B's witnessed endpoint
   sample with fresh same-label evidence; the old certificate still refers
   to the now inactive endpoint and must fail closed. Renew the exact
   certificate with the current endpoint record ID and verify restoration.
   This is a stale-certificate invalidation and revalidation, **not**
   pretend support for typed certificate withdrawal.

All transition record IDs, artifact digests, source IDs and exact events
remain unchanged over the five S evidence phases. Derived receipt evidence
IDs bind revision digests and may correctly change when unrelated evidence
changes. Positive L member proofs must contain its A-specific exact
outbound-at-14 and inbound-at-16 witness IDs; negative S member proofs
must cite each member's own exact complete-log negative coverage pin.
No duplicate/extra member is introduced by the consistent permutation
(A,B,C to C,A,B in fresh ID order); all artifacts, membership, points,
transitions, scope and receipt proofs are consistently joined to new IDs.

## Stage-only preflight completed

Independent Python fixture preflight checks the exact aggregate and member
truth contrast, all eight evidence phases, preserved transition identities,
alpha-renamed role mapping, and all 24 reference queries. The pure Rust
probe calls the existing staged evidence projector and count-completion core
(no canonical Store, no learned proof identity). It matched all eight
projections/refusals exactly, 21 valid member proofs and 21 valid aggregate
completions; the stale certificate refuses as designed. All Python source
compiles. This is authored feasibility, not actual A9z evidence until the
separate actual followup runs.

Repeat pure preflight at the source workspace:

```sh
# Use the existing configured Rust toolchain/cargo cache; build target outside source.
CARGO_TARGET_DIR=/path/to/private/pure-target cargo build --offline --locked \
  --manifest-path Idea-app/a9z-identity-followup/pure-probe/Cargo.toml
python3 Idea-app/a9z-identity-followup/pure_probe.py \
  /path/to/private/pure-target/debug/idea-a9z-identity-followup-pure-probe
```

Pure build took ~24s with warm dependencies; the fixture differential took
under 1s. No previous actual candidate/db was accessed by this preflight.

## Actual post-gate path (do not run prematurely)

The separate authored design and exact source hashes (including reused frozen
A9z evaluator helpers) have their own freeze AUTHORED-FREEZE.json.
It does not alter the previous main candidate's source or denominator.
If any reused source changes, independently review and freeze a distinct
followup version before execution, not on observed failures.

Proceed only if the actual main A9z finite 4,284,720/4,284,720 rows,
24/24 real stored authored scenes, all 24 cold receipts and separate
independent main post-audit are completed. The driver requires exact
candidate binary SHA, main frozen candidate and acquisition digests,
verified clean learned graph manifest and logical snapshot identity.
It clones the exact clean main graph family to a fresh private branch
and never mutates the original. It does not create, train or activate
any new factor inquiry.

```sh
python3 Idea-app/a9z-identity-followup/actual_followup.py \
  EXACT_MAIN_BINARY EXACT_CLEAN_LEARNED_DB MAIN_GATE_OUTPUT NEW_IDENTITY_BRANCH_OUTPUT \
  --main-post-audit VERIFIED_MAIN_POSTAUDIT_JSON \
  --design-freeze Idea-app/a9z-identity-followup/AUTHORED-FREEZE.json \
  --execute-post-gate
python3 Idea-app/a9z-identity-followup/postaudit.py \
  NEW_IDENTITY_BRANCH_OUTPUT > IDENTITY_POSTAUDIT.json
```

Paths are explicit next-run actual file arguments, not placeholders to
pass literally. The previous main output must contain:
SUMMARY.json, FROZEN-ACTUAL.json, ACQUISITION-FREEZE.json,
LEARNED-GRAPH-MANIFEST.json, and LEARNED-SNAPSHOT-AUDIT.json.
The main post-audit argument is the separately produced verified main
independent audit JSON. Driver checks the exact prior policy stability
before/after. If the main report or evidence protocol changed names
under a separately documented verified remediation, inspect the exact
main artifacts and adapt the *separate* harness with a new prospective
freeze. Do not waive gate inputs or silently redirect to a control graph.

Expected workload: 4 fresh A8 ledgers, 8 evidence phases, 24 actual raw
queries and 24 exact cold replays/verifies across fresh service processes,
12 prior-receipt revision refusals, about 102 actual RPCs. Budget roughly
5–15 minutes depending on Store/source proof replay cost; independent
log replay should be seconds. No actual 4.28m typed stream is repeated.
A scope/syntax refusal or independent proof mismatch invalidates the
separate regression and cannot be reclassified as a correct negative.

All output graph files, witness/teacher artifacts and full logs remain
private. Only an independently checked authored aggregate may be reported.
Add the fixture/source and actual followup log exposure commitments to the
cumulative private exposure ledger; do not treat the constructed histories
as a previously unseen human-language benchmark.
