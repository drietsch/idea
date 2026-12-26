# Exact private TRAIN-only driver (prospective, source-only)

No corpus fetch or human output in development. Separate custody and learner
processes. Actual driver consumes only root-authorized exact train blob, never
the validation body. Root checks new freeze/source hashes first. The existing
v0 validation is excluded by complete R1 hash-only delta, including raw text
from rows with malformed gold. Dataset labels are checked solely for declared
carrier validity (same prior exact policy, unknown labels counted as malformed),
never forwarded or used in symbolic grammar fitting or evaluation. No
compiler/graph world mutation and no independent human score.

Training unknown shape or unassignable raw/malformed row blocks otherwise
qualified cohort because whole source grouping would be unresolved. Rows
with parseable raw but malformed annotations still enter proxy group closure
before exclusion, so cannot hide validation/privacy links. Complete prior
validation raw-text match of any linked train row excludes entire group.
Training may be previously exposed by design; not an independent benchmark.
Equal premise-set or shared nontrivial whole-utterance grouping is a conservative
proxy, not an unavailable official story ID. All qualified exact raw+gold pairs
deduplicated per component, preserve every contributing row/position, retain
conflicting formula annotations. No source category claim.

Learner output complete explicit rule inventory and literal lexicon with
source receipt/group/slot bindings, alternative ASTs and status. Original
frame learner's eligibility is preliminary: independently normalize gold
AST directly from annotation parse, verify learned template instantiation
matches that local AST, then exhaustively replay **each provisionally eligible
rule on every qualified training annotation pair**. A matching raw input with
unavailable gold alignment blocks, as does a conflicting exact normalized AST.
Partial inventory, resource exhaustion or incomplete replay blocks **all**
promotion, no partial authority. A confirmed rule is reusable within the
declared training evidence, not proof of actual human interpretation or
heldout grammar. No scores reported as independent; all source records private.
No canonical Rust integration; next stage is actual bounded recursive typed
grammar learning and persistence, separate freeze. This is a whole-frame
training prototype only.

## Exact invocation

```sh
export PYTHONDONTWRITEBYTECODE=1
P=Idea-app/folio-private-preflight/training-only
# V=exact R1 PRIVATE-POSTCAMPAIGN-EXPOSURE.json (hash-only)
# RIGHTS=root reviewed train-only full v0 private author license manifest
# OUT=new private 0700 run root outside source directory
python3 "$P/test_train_driver.py"
python3 "$P/frame_grammar.py"
python3 "$P/train_driver.py" freeze "$V" "$RIGHTS" "$OUT/FREEZE.json"
# After root checks freeze SHA and explicitly authorizes exact train blob:
# TRAIN=official authenticated train JSONL; no other corpus fetch
python3 "$P/train_driver.py" qualify "$OUT/FREEZE.json" "$V" "$TRAIN" "$OUT/custody"
# Review aggregate qualification only and pin custody seal; isolate learner
# from original corpus, label values, and full custody/validation content.
python3 "$P/train_driver.py" learn "$OUT/FREEZE.json" "$OUT/custody/CUSTODY-SEALED.json" "$OUT/custody/ANNOTATION-PAIRS.json" "$OUT/custody/QUALIFICATION.json" "$OUT/learning"
```

Rights JSON requires `full_official_v0_private_qualified:true`,
`train_only:true`, `private_diagnostic_only:true`,
`validation_never_teacher:true`, exact
`version_commit:"5d7bb84c7edab3fb358e057d2807f19cf5cf5e2d"`,
`license:"CC-BY-SA-4.0"`, and nonempty source-backed
`provenance_basis:[... reviewed official evidence ...]`.
No generated data or automatic fetching. Keep whole raw population exposure
hashes for subsequent distinct diagnostics; don't merge into own reserved
validation screening. Preserve train exposure, license, and all exact
receipt files privately. Report aggregate counts and refusals only.
