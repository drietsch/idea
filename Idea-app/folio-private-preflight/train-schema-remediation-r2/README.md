# R2 source-only exact witnessed blank-carrier grouping correction

Preserve first 1004/1004 malformed outcome and R1 qualification: 1004 raw,
1000 structurally recognized; 4 malformed raw, 980 otherwise withheld due
to unresolved linkage, 11 validation-overlap and 9 contact-related, zero
pairs and learner calls. Exact first and R1 freeze/seal/aggregates pinned. Root
revealed **only** blind structural census: four malformed rows each carry a
six-element premise list with exactly one blank string, zero nonstrings,
valid integer story/example IDs and nonempty string conclusion. No raw
value/gold/label viewed; no learning output.

R2 accepts that exact malformed shape solely into group-linkage/privacy
custody, not an eligible annotation. Preserve entire original ordered premise
list including blank. Use all available nonblank normalized premise text,
raw conclusion and exact official story/example IDs to link components.
The normalized premise-set grouping proxy omits the empty element only to
link remaining content; this is not a transformed teacher or reconstructed
sentence. Mark direct row `blank_premise_carrier`, no gold evaluation, never
learner. Its entire component excluded as malformed annotation or source
conflict, unless earlier conservative validation/privacy/duplicate overlap
already excludes. Original schema rules for every other defect unchanged;
unassignable malformed raw rows still globally block. Exact actual custody
requires exactly four such rows; no alternative carrier fallback. No
supplementary train/validation retrieval, no validation teacher, no truth
labels or missing conclusion-FOL, no canonical/source/learner changes.

The R1 custody code is reused unchanged except the bounded build_rows
function and outer freeze check. Existing premise-only pair projection,
exact original full private exposure delta, learner and independent rule
replay unchanged. No removal or repair of prior results. Actual outputs
only after root verifies new freeze and explicitly authorizes same
reserved bytes.

Exact root blind metadata:
`graph-tools/a10b-root/folio-train-private-r1/BLANK-CARRIER-SCHEMA-DISCREPANCY.json`,
SHA `615bd225587d6ee24cb9be91cbc99adca0f95bef92dc5b05f326ce94e1dc1e71`.
Its exact contents and linked R1 freeze/seal/qualification, raw SHA and
structural-pattern counts are validated in the new freeze.

```sh
export PYTHONDONTWRITEBYTECODE=1
R=Idea-app/folio-private-preflight/train-schema-remediation-r2/remediation.py
# FIRST=graph-tools/a10b-root/folio-train-private
# R1=graph-tools/a10b-root/folio-train-private-r1
# META=root blind metadata JSON, V=exact reserved full validation exposure delta
# OUT=new 0700 private directory outside source tree
python3 "$R" freeze "$FIRST" "$R1" "$META" "$V" "$OUT/FREEZE-R2.json"
# After root freeze/authorization, TRAIN=exact same reserved official train blob
python3 "$R" qualify "$OUT/FREEZE-R2.json" "$FIRST" "$V" "$TRAIN" "$OUT/custody"
# Inspect aggregate then pin custody. Existing unchanged learner:
python3 "$R" learn "$OUT/FREEZE-R2.json" "$OUT/custody/CUSTODY-SEALED.json" "$OUT/custody/ANNOTATION-PAIRS.json" "$OUT/custody/QUALIFICATION.json" "$OUT/learning"
```
Data and learned rules private only. No human performance or independent
validation claim. This narrowly addresses observed carrier structure without
a candidate result or a success-dependent denominator change.
