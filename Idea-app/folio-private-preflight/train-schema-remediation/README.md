# Train carrier remediation (new prospective freeze, no body inspection)

Original first exact TRAIN corpus qualification remains unchanged:
1004/1004 malformed raw schema, zero qualified annotation pairs, zero learner
calls. Exact official train Git blob, bytes, original frozen source, first
qualification/seal and later **schema-only** discrepancy are pinned. The
new carrier is based solely on blind key/type metadata: conclusion:str,
example_id:int, label:str, premises:list, premises-FOL:list, source:str,
story_id:int. No conclusion-FOL. No data value or label was inspected during
implementation. Author dataset CC BY-SA4 private train-only qualification
already supplied by root remains unchanged, no public graph/data release.

Learn only aligned **premise→premise FOL** pairs. Raw conclusions participate
in overlap/contact/whole-group closure, but never teach any formula or label.
No reconstruction of missing conclusion FOL, and no use of truth-label
values (label checked only as required string type). Exact story/example
IDs are namespaced to Yale-LILY/FOLIO v0.0 train; group whole official story,
and additional content proxies from normalized unordered full premise set
and shared nontrivial exact sentence of ≥24 alphanumeric characters,
transitive closure. Duplicate example IDs or inconsistent premise-set/source
values within same story cause linked group quarantine. Source category
recognized only as documented metadata, not license qualification or a
teacher field; unrecognized string counted generically without displaying
values. All source categories covered by private full-official-v0 license
review, not source-name inference.

Use exact prior entire 204-row validation exposure hash delta (includes raw
strings from malformed rows) and same source rights/bytes as first freeze.
Any exact train raw premise/conclusion/document overlap excludes full group.
Contact-like fields exclude full group. If malformed annotation carrier,
quarantine full linked group; if malformed raw identity/linkage impossible,
withhold all unlinked groups too. Preserve total raw row census, annotation
failures, IDs/source-category metadata counts, qualified groups and distinct
premise alignment pairs with all original row/position links. Labels never
forwarded. Conclusions used as teacher is exactly zero. No validation teacher.

Original learner and source-only authored frame prototype remain byte
identical. Only their outer freeze checker is rebound to new exact source
and first-failure commitments; rule induction, independent direct gold AST
normalization, replay and conservative conflict promotion unchanged. First
custodian already fingerprinted all exact train values; reuse its exact
private exposure delta for later distinct corpus evaluation; not learner
input, no self-screening. No human performance or world commitment claim,
no canonical Rust edits. All actual data, learned grammar and receipts private.

## Invocation

```sh
export PYTHONDONTWRITEBYTECODE=1
R=Idea-app/folio-private-preflight/train-schema-remediation/remediation.py
# FIRST=graph-tools/a10b-root/folio-train-private
# V=exact R1 PRIVATE-POSTCAMPAIGN-EXPOSURE.json from entire heldout validation
# OUT=new private 0700 run root
python3 "$R" freeze "$FIRST" "$V" "$OUT/FREEZE-R1.json"
# After root checks freeze and explicitly authorizes entire same reserved train
python3 "$R" qualify "$OUT/FREEZE-R1.json" "$FIRST" "$V" "$TRAIN" "$OUT/custody"
# Inspect aggregate qualification only, pin exact custody seal.
python3 "$R" learn "$OUT/FREEZE-R1.json" "$OUT/custody/CUSTODY-SEALED.json" "$OUT/custody/ANNOTATION-PAIRS.json" "$OUT/custody/QUALIFICATION.json" "$OUT/learning"
```
All exact source/rights/validation and first-failure pins checked before body
read. No new download; no train validation labels or actual missing conclusion
gold are accessed by implementation.
