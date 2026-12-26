# A9t bounded, conditional R5 controller on persisted A8 observations

This module connects the earlier authored R5 finite scope/count procedure to the
actual A9s neutral observation adapter. The teacher and scene observations are
separate registered A8 ledgers. Their source identities and lineage are
**caller-attested, not independently authenticated**. There is no English syntax
binding, universal meaning, independent human evaluation or external world
truth claim. The controller writes nothing. It projects from persisted evidence
and reconstructs its version space from current records on every invocation;
a policy is not automatically committed to the application graph.

## Local API

`scope-controller-run` accepts a JSON request with exactly these fields:

- `construction_id`: opaque identifier; no scope is supplied.
- `mode`: `count` or `joint_bool`.
- `teacher_ledger`: identifier beginning `a9t-scope-teacher-`.
- `training`, `pool`: arrays of exact A9s neutral scene request objects.
- `application`: optional A9s scene request, or null.

Training and pool must jointly contain 1–64 cases, all six scope projections
must have complete conditional observations, scene groups must be nonempty and
pairwise disjoint by declared group hash, scene request identities must be
distinct, and literal/source-kind contracts must match. A label for a pool
case excludes it from selection; its response payload is not read by this
controller. Any evidence error refuses the request rather than assigning a
false count. A selected policy can apply to a partly observed scene only if
its own candidate evidence is complete. A conditional result is not a
semantic target binding. The declared finite maximum is four present objects.

The response carries exact request/scene receipt identifiers, scene revision
hashes, actual neutral source groups, the candidate count vector, teacher
ledger revision and observation/source/artifact evidence, numerical
hypotheses and surviving scope candidates, selected next observation (if
available), and any conditional result. `scope-controller-verify` recomputes
the full receipt against current stored evidence, with exact equality; stale
or tampered receipts are refused.

## Teacher provenance contract

Persist a teacher response via the existing `evidence-init` and
`evidence-apply` operations, not via a scope controller field. The positive
witnessed-occurrence event is:

- world, time, recipient: the neutral scene request world, time_id, observer_id;
- predicate: `a9t-scope-teacher-response`;
- agent: the opaque construction identifier;
- theme: `scene-` followed by the exact scene request SHA256 from the replayed
  A9s receipt.

Observation artifact kind: `a9t-scope-teacher-observation-v1`. Its payload
JSON uses these exact keys:

```text
schema, source_id, source_kind, construction_id, mode,
scene_request_sha256, scene_receipt_id, answer,
artifact_sha256, row_sha256, group_sha256, license_sha256,
authority_receipt_sha256
```

All hashes are lowercase hexadecimal SHA256. The observation's artifact digest
must bind the exact payload bytes and its evidence locator must equal
`a9t-teacher-row-` plus the row SHA. The label must bind the current
scene receipt ID and one of its declared source groups. The declared teacher
source ID must differ from each scene witness source identity; this does not
independently authenticate separate teachers. The source kind agrees with the
scene provenance kind. The controller independently replays active observation
indices and explicit corrections. Unregistered identity, missing artifact,
malformed payload, duplicate upstream row, mixed scene context, wrong
group/revision, stale or contradictory label evidence cannot justify a policy.

## Finite program acquisition

The six selectors are whole/box/group × exists/visible. The count mode
enumerates six candidates. The joint Boolean mode composes each scope with the
earlier R5 finite catalogue of 13 distinct numerical truth tables on the
0–4 count domain (78 candidates before distinguishing observations). Literal
membership is intersected with candidate area/visibility; a second
object-wise comprehension independently checks each resulting identity set.

Eliminate only from explicit complete current teacher observations, retaining
all compatible programs. Activation requires exactly one surviving program,
three distinct **count vectors** in distinct declared scene groups, two
distinct responses and an observed zero for that surviving scope. These
are finite evidence guards, not independent source or human competence
verification. Unknown/conflicting response evidence blocks activation.
No latest-wins policy; explicit same-source A8 correction can change the
version space and invalidates earlier receipts. For an unlabeled pool, select
the greatest worst-case elimination among surviving finite programs, followed
by missing zero/answer/design corroboration, then stable input order.
This is program-test allocation, not learned weights or semantic probability.

## Authored development checks

The four native tests (including actual joint-Boolean 0–4 count-domain acquisition) and Python RPC smoke use only invented objects, packet and
teacher records in disposable stores. They exercise minimax selection,
corroboration, distinct-group refusal, candidate reference ambiguity,
conditional application restricted to the learned complete scope, cold
receipt reproduction, explicit correction and conflict, and tamper refusal.
No test uses an independent human question, label, benchmark row, corpus,
or external observation. The final candidate requires the root's locked test
and exact-binary CLI execution; a source file alone is not a test result.

Explicit limitations: source authenticity/completeness and meaning are not
established; labels are conditional evidence; supplied opaque construction
identities and literal contracts are not understood language. The pool must
already contain neutral actual observations. No unrestricted actuation,
intervention generation, automated target scope assertion, or persistence of
a committed semantic policy is claimed.

Attention limitation in this integrated revision: partition cardinalities count
surviving finite programs, including distinct scope candidates that happen to
be behavior-equivalent on the earlier R5 cell domain. The earlier isolated R5
controller grouped behavior signatures for allocation. This revision retains
the full candidate set and does not claim that its allocation heuristic is
the behavior-quotient minimax rule. A separate bounded refinement can quotient
only exact finite signatures for allocation while retaining all originals for
activation. No program scores or weights encode meaning.
