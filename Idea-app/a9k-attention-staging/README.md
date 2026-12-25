# A9k — opt-in deterministic window attention (authored development slice)

A9k allocates the existing A9i reader's limited local-call budget. It does
**not** create an answer, a semantic role, a negative fact, global identity,
cross-window inference or additional proof. No neural-network weights or
new external source. Default `a9-read-evidence-windows` remains original
document-order behavior, original output schema and limits. New opt-in
routes use the same immutable planner, actual A9 reader and remapper.

## API

- `Store::a9_read_evidence_windows_attention(&self,passage,question,request:Value)`
  actual scheduled local calls; CLI `a9-read-evidence-windows-attention
  PASSAGE QUESTION REQUEST_JSON`.
- `Store::a9_attention_plan(&self,passage,question,request:Value)` actual
  immutable window + feature-only preflight, **zero reader calls**; CLI
  `a9-attention-plan PASSAGE QUESTION REQUEST_JSON`.
- Request: `{"mode":"document"|"lexical"|"learned",
  "attention_policy_id": optional string (required for learned),
  "call_budget":optional integer 1..32}`. Invalid request/policy/feature
  budget falls back explicitly to document order. Valid lower call budget
  retained on policy fallback; invalid budget restores original 32.
- `a9-attention-train ID SPEC_JSON` explicit caller-authorized append of
  reviewed operational policy, actual measured reader observations below.
- `a9-attention-status ID` replay table, verify policy/source pin and
  challenge state.
- `a9-attention-challenge ID NEW_ID SPEC_JSON` append measured new evidence
  to prior policy observations, withdraw old policy and publish a new
  immutable version. Conflicting evidence stays mixed/neutral; no averaging
  or automatic reactivation of old policy.
- `a9-attention-next SPEC_JSON` feature-only active allocation from a
  caller-attested complete authored calibration pool, no labels, reader
  execution or writes. See pool schema below.

Protocol uses op names above; runtime/plan fields `passage`, `question`,
`request`; train fields `id`, `spec`; status `id`; challenge
`id`, `new_id`, `spec`; next `spec`. JSON CLI arguments are paths.

## Feature contract

Unicode Rust char alphanumeric boundaries and to_lowercase; no stemming,
embeddings, lexical reanalysis, external calls or parsing during ranking.
Question leading marker (who/what/which/where/when/other), fixed literal
auxiliary presence, distinct alphanumeric content-token overlap band
0/1/2/3+, all/some/none of question content tokens present together in any
raw-period fragment, shared first-occurrence token order
aligned/reversed/mixed/unavailable, literal negative/report marker bits,
byte bands <=256 / 257..2048 / >2048 and period bands 0 / 1 / 2..8 / 9+.
Fixed exclusions, auxiliaries, markers documented in source; no names or
raw token strings stored. These cues are scheduling features, **never**
evidence of negation scope, identity or truth. Lexical baseline sorts exact
distinct overlap descending then original source index. Learned priority
sorts supported useful > neutral/mixed > supported not useful, then exact
overlap and original index. Document mode original order.

Feature computation ≤256 distinct question tokens, 1,000,000 scan operations,
96 KiB metadata, same cooperative 30s schedule timer as local calls; no
extra reader/proof call. Invalid or oversized feature computation gives
explicit unranked document-order fallback. The per-window proof/candidate
export cap is unchanged. The output remains capped, and if final serialization
would exceed cap, all evidence is withheld, not truncated into a proof.

Runtime windows and local candidates returned in **source order**, including
unattempted windows, with complete `evaluation_order` (original index
permutation), `attention` applied/requested mode/fallback/policy/table
digest/call budget/feature steps, per-window `attempted`, 1-based
`attempt_sequence` or null, `schedule_reason`, `attention_features`
and `attention_priority`. Original local receipts/digests, exact window IDs,
ranges, block indices, withheld oversize barriers, remapped original source
spans and all no-global-claim flags preserved. A verified local candidate is
not necessarily a valid human answer; rank never upgrades it. Conditional
name alternatives still never become exported answers.

## Measured operational training

Training spec:
```text
{
 attestation:"independently_reviewed_authored_window_annotations_v1",
 cases:[{
   document_id, template_family, passage, question, window_index,
   annotation:{status:"complete"|"unknown",witnesses:[
     {answer_span:{start_byte,end_byte,text},
      support_span:{start_byte,end_byte,text},predicate,role:"agent"|"theme"|"recipient"}
   ]}
 }]
}
```

Actual planner validates the selected whole immutable window. Exact
original UTF-8 annotation bytes, support containing answer span, role,
predicate and unique annotation witnesses checked before any call. The
existing local reader receives only raw window and question; annotations
enter independent comparison **after** the unchanged local proof/remap.
Conservative per-window export bound (2KiB reserved for scheduling
metadata) means no oversized local witness is rewarded. Complete reviewed
annotation + actual local positive witness matches exact original answer
mention, whole support span, predicate and selected role => useful.
Actual positive witness mismatching complete annotation and no valid witness
=> measured not useful / wrong-witness count; this is not a judgment of
external fact. Unexamined, unsupported, unknown, conditional, failed
remap/receipt/resource or incomplete annotation stays unknown, not negative.
A useful observation can retain wrong or unresolved alternatives.

Policy registration is explicit, immutable, bounded ≤120 measurements,
≤4,096 planned training windows, ≤128 observed buckets and 4MiB input.
Distinct consistent resolved support from >=3 different source-byte
document hashes and >=2 independent caller-attested template-family hashes
required, without contradiction. Duplicate document/question/window
measurement rejected; identical source bytes under different document IDs
do not increase support. No unmeasured self-labeling, no use of model answer
frequency. Unknown does not increase resolved support; mixed stays neutral.
The policy stores compact categorical observation records, hashes of
source/question/doc/template/window/annotation/local receipt and measurement,
pre-policy graph digest, immutable source/reader code pins, table and table
digest. No raw passage, question, name, annotation or local receipt stored in
the policy. Source-prior or reader code change and explicit challenge
invalidate the version. Cold status recomputes categorical table/digests;
it is table/receipt provenance replay, not independent validation of human
semantic annotation without original inputs. Authored attestation is an
explicit supplied contract, not established external truth.

### Feature-only active choice

`a9-attention-next` takes
```text
{
 attestation:"complete_planned_training_feature_pool_v1",
 attention_policy_id?:String, call_budget:1..32,
 documents:[{source_sha256,question_sha256,template_family_sha256,
  windows:[{window_id_sha256,window_index,bucket,distinct_content_overlap}]}]
}
```
The custodian gets exact buckets from `a9-attention-plan` and hashes its
actual window IDs. Complete pool and template lineage are caller-attested
and frozen externally. No labels or raw passages accepted here. For each
unresolved non-conflicted candidate bucket, simulate useful vs not useful
priority over every complete pool document, count exact top-K symmetric
difference, select maximum impact, tie least prior distinct-document
resolved support then canonical bucket. Request an unmeasured window with
preference for unseen resolved template then unseen resolved document,
then deterministic hashes. Cap 4,096 windows, 128 buckets, 10M integer rank
comparisons and 120 labels; exhausted and zero-impact stop explicitly.
This is selection of a requested experiment, not evidence that the chosen
window is useful. The learner needs independently supplied annotation
through train/challenge, never auto-labels a question.

## Limits

Same actual whole explicit-block planner, 256KiB document, 2048-byte question,
512 blocks, 16,384 bytes/32 raw periods per window, 32 maximum local calls,
256 exported candidates/512 witnesses, 512KiB per-window receipt/projection,
2MiB serialized response, 30s cooperative schedule limit (no hard in-call
interruption). No rank-based proof bypass or early stop on success.
Raw user requests are transient, Store policy mutation occurs only
through explicit authored train/challenge. Initial policy observations
are compact within immutable policy records, not separate graph nodes
per observation; active selection is stateless feature-only preflight,
not an autonomous research loop yet. Cold status verifies stored table
and source pins; independent verifier with original annotation source is
a future gate. No new corpus, held-out rows, gold or A9g row diagnostics
accessed. All fixtures in this directory are exposed development only.

## Authored development evidence (not a benefit gate)

Final exact module-source native tests: 3/3 passed in 11.78s against an
actual registered disposable Store. Verified 3 useful training documents
from 2 template families, same-window direct receipt equality, K=2 exact
candidate and receipt parity, feature-only active selection (top-K symmetric
difference 2), old policy challenge withdrawal and cold replay. Existing
A9i window reader tests: 7/7 passed, including actual registered Store
long-document disjoint identity and read-only regression in 12.84s.
Compiled native executable contains both exact source byte strings:
attention `0dd45c4429c69bd5e1739724de92c68901e3e667710573d0452152f20f683737`,
reader `51eece71f2ab486f8625b5d48427c2c1934d8ad211acd6d2de3e6d7040e46525`.

Actual staged integrated CLI/protocol smoke (binary SHA
`5e28c1cbf54da977c20e20357184d5613be16507ba408b4a234c085f9f1395e2`):
3 actual positive witnesses matched independent caller-authored annotations
(0 wrong), 3 distinct document hashes and 2 template-family hashes, one
supported-useful bucket and exactly one policy record appended. Two
whole-block windows separated by one withheld oversize barrier. At K=1,
document and lexical order [0,1] both emitted no candidate; learned
[1,0] emitted one exact local candidate for Oril, each schedule used one
call. K=2 exact local candidate/receipt parity, exact direct local receipt,
original default shape unchanged, all 16 non-lock DB files byte-identical
across read-only runtime. Unknown challenge append produced cold-valid v2
and old policy fallback. Staged binary captured attention source before final
distinct query-token cap/bucket consistency guard; **do not freeze staged
policy as final**. Final exact-source native tests above include the guard.
Rebuild final integrated app and retrain from exact fixture before independent
gate. No result from A9g row-level data or future held-out evaluation was used.

Reproduce actual CLI/protocol smoke with a **disposable** full registered
Store copy and final binary (creates policy versions; never use canonical DB):
```sh
python Idea-app/a9k-attention-staging/smoke_authored.py \
  /path/to/exact-idea /path/to/disposable/idea.grafeo /path/to/new-private-output
```
All emitted raw authored smoke receipts remain under private output directory.

Final exact integrated CLI binary SHA
`df9b4c8c5e80204b7c0b26abb7a8ddb81b98925eeab84ffbb8c0c61992fd9396`
contains both exact final source byte strings. Entire authored CLI/protocol
smoke repeated on a **fresh separate v7j clone**, all assertions passed.
Same three matched/zero wrong training receipts; final source pin
`7aa83f6bb1a1cb39fd5d6422c342c487c3a75643a4ecb24a5f266de7918140c2`,
base graph digest
`e2d14c132d9387cd654df248b52a5756d6c3dc63e61a991b87dcb9e9787903cc`,
training spec digest
`a89b3d6bdb070552a7265c1b4719cb96eae0d3697ef595fd8c48cdc487636e71`,
observation digest
`e3d99c250ae2ebc6c82dde73505cfcb4133cb63d1aedae1cca51bd791b3453cb`,
table digest
`d75ed495cdedcd9ffc454a661ce1adf9ef48b565dba85ef9a9a0f3a8a062be3c`.
K1 doc/lexical each one call zero candidates; learned one call one
independently authored matching local candidate. K2 same exact candidates
and receipts, exact direct local receipt, old default shape unchanged.
Feature-only active inquiry actually returned top-K membership symmetric
difference 2 with zero reader calls. All sixteen non-lock DB files were
byte-identical across runtime/plan/active calls. Appended challenge produced
cold-valid v2 and withdrew v1, no raw data persistence or global answer
commitment. This is the final authored development receipt; it is **not**
the independent population benefit or safety gate.
