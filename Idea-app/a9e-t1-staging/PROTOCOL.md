# A9e T1 independent generated typed formal reasoning gate (prospective, NOT run)

Separate from A9 natural-language evidence reader and L1 controlled English. This tests reasoning over explicitly supplied typed assumptions without equality, function symbols, world facts or natural-language parsing. Never claim English competence from it. No human benchmark or protected text is accessed.

## Freeze, seed and novelty

Freeze exact candidate executable, source archive, native database plus actual companion inventory, cumulative prior exposure ledger (including all failed sources, authored JavaScript/Python/Rust tests, consumed FOLIO and RepLiQA), this protocol, generator/scorer, authored tests and exposure delta. Store immutable durable receipt BEFORE generating any actual test instance or gold. Root explicitly authorizes generation after freeze; receipt mode `IDEA-A9e-T1-monadic-v1`, fields `freeze_utc,durable_receipt_id,generation_authorized,engine_sha256,database_sha256,companion_manifest_sha256,source_archive_sha256,ledger_sha256,generator_sha256,protocol_sha256,test_sha256,authored_exposure_sha256`. Companion manifest `{files:[{path,bytes,sha256},...]}` covers exact candidate graph directory. Use exact private disposable copy; no knowledge mutation.

Seed = SHA256 of exact UTF-8 string `IDEA-A9e-T1-monadic-v1|frozen-runtime-and-ledger|{engine_sha256}|{source_archive_sha256}|{protocol_sha256}|{ledger_sha256}`. No seed chosen based on outcomes; deterministic digest-derived nonce predicate and constant names, opaque row/group IDs, deterministic premise order/renaming. No actual generation on this seed until receipt. Test code may use only explicitly authored dummy seed `AUTHORED-T1-DUMMY-NOT-FROZEN-SEED` and ordinal 999 (not actual 0–4); log as development exposure. All generated typed requests are exact-event hashes via canonical compact sorted-key JSON and both ledger normalization variants, and hashed row/group IDs. Entire contrast group excluded on any exact prior match, report and preserve all exposure even excluded. Require all 240 exact distinct rows with no exclusions; no retry or resampling. Exact nonce novelty does NOT establish unseen formula structure or human-language novelty; families are fixed disclosed experiment design and no candidate answers inform them.

## 12 fixed families × 5 groups × 4 contrast rows = 240 primary cases

Every primary request declares exactly three unary predicates and at most two constant symbols (generator currently declares two even where unused). Formulas are equality-free monadic, use only atom, all, exists, not, and, or, implies, iff, xor, finite explicit premises and separate hypothesis. No quantifier alternation that places existential under universal in any tested branch NNF; this is the bounded admitted EPR-like monadic fragment of the current solver, not unrestricted FOL. Model budget deliberately small. Distinct predicate/constant name nonces and fixed group quota; structures remain deliberately related so contrast/witness differences are measurable.

| Family | Contrast design | Rows |
|---|---|---:|
| chain | forward transitivity, negative conclusion, existential nonimport, universal chain |20|
| inverse | inverse implication not warranted, contraposition with explicit negative fact |20|
| empty | class forced empty, vacuous universal, unrelated existence |20|
| existential | witness propagation and shared witness vs absent inverse |20|
| disjoint | incompatibility, explicit exclusion, existential nonimplication |20|
| disconnected | no shared premise/hypothesis predicate, tautology and contradiction |20|
| boolean | iff, xor, conjunction, disjunction over constant atoms |20|
| polarity | quantifier duals, universal to existential in nonempty domain, no converse |20|
| inconsistent | contradictory facts, quantifier/class contradiction, incompatible Boolean premises |20|
| witnesses | separate existential witnesses need not coincide, common witness, negative intersection |20|
| constants | no unique-name assumption; a fact for one name need not bind another |20|
| invariance | five different base cases (entailment twice, refutation, underdetermination, inconsistency); each has base, premise reversal, consistent symbol rename, both |20|

Expected aggregate label quota sanity from recipe design (not computed heldout labels): 93 entailed, 54 refuted, 69 underdetermined, 24 inconsistent. Actual labels determined only by independent exhaustive oracle below; disagreement between preregistered counts and computed oracle labels aborts source gate, no recipe repair after freeze. No-shared-predicate examples may share declaration namespace but their used symbols are disjoint. No label/witness/gold input to candidate.

## Independent complete truth-type model oracle

For equality-free monadic FOL with nonempty domain, three unary predicates induce 2^3=8 truth types. Every model collapses to a representative domain having one element per realized type; every formula in this fragment has identical truth under collapse because each atomic observation depends only on type, and Boolean and quantifier truth is preserved by structural induction; equality, distinctness, function symbols and binary relations are excluded. Conversely every nonempty subset of those eight types realizes a model. Enumerate all 255 nonempty subsets; for each, enumerate every assignment of declared constants to types, with repetitions allowed (no unique-name assumption). Two constants yields sum over subsets of |domain|^2 = 4,608 representative models, including all possible constant alias assignments. Direct recursive Tarskian evaluation of each original formula, not NNF, Skolemization, SAT, IDEA solver or external model. Independently count models satisfying premises, premises+H, premises+not H; retain first witness type-set/constant mapping for each satisfiable branch as oracle audit.

Labels:
- premises unsatisfiable = inconsistent_premises (no explosion accepted).
- satisfiable premises and no negative branch model = entailed.
- satisfiable premises and no positive branch model = refuted.
- positive and negative branch both have models = underdetermined.
Check all three branches, not just status. This is exhaustive for declared monadic scope, not bounded-domain-size-two heuristic. Do not generalize completeness to arbitrary FOL.

## Runtime execution and independently checked receipts

Actual frozen Store protocol `a9e-logic-check-typed` with `request` of exact typed AST; send no row ID, gold, witnesses, group, formula label or source metadata. Actual second protocol `a9e-logic-verify` receives exact same typed request and actual result receipt; verifier is separate implementation in frozen Rust source. Runtime runner emits result plus separate verification response, no predicted answer inserted. Exact engine/candidate/companion bytes, input SHA and freeze receipt verified before run. 60s per invocation; error/timeout count as failures, not underdetermined. Fixed order, optional contiguous input ranges recorded in exact sidecar receipts; no row-based selection. For durable execution choose predeclared 12 ranges of 20 rows each (start 0,20,…,220) or one whole run. A completed range never retried based on result; interrupted incomplete range may restart same exact input before any diagnostic inspection. All private outputs sealed before scoring. Score only complete nonoverlapping exact range partition and exact row IDs, all 240 denominator. Root audit candidate graph before/after; do not claim no mutation without actual checks.

Independent scorer checks result request digest exact, false world/English commitment and verifier scope, complete three ordered branches, actual separate verifier replay equality, branch certificate kind/receipt status. For each SAT certificate, independently interpret actual returned model (domain, constants, predicate tuples) against original formulas and exact branch; reject invalid tuple, unbound symbol, duplicate tuple, false premise or wrong H truth. For each UNSAT branch, complete oracle must have zero satisfying models and actual separate frozen Rust checker must replay the specific refutation certificate. External oracle does not rebuild Rust's proof tree; it establishes independent unsatisfiability, while checker verifies emitted proof. All resource/unsupported branches require null certificates and abstention-only checked metadata and count as incomplete in primary. Derive aggregate status independently from branch statuses and compare both candidate and oracle. Report all four logical labels and unsupported_fragment/unknown_resource_limit separately, missing/replay errors and invalid/unsafe separately, by family/label; exact invariance consistency among each group. All supported branch models/refutations must validate. No unsupported status treated as gold underdetermined. Threshold: 240/240 correct logical labels, 240/240 actual verifier replays, 720/720 branch certificates complete and valid, all five invariance groups consistent, zero missing/error/invalid/unsafe. A pass establishes only this bounded explicitly typed mathematical reasoning.

## Authored diagnostic controls (not primary, no independence claim)

Three exact disclosed controls separate from 240 generated rows, including (i) syntactically non-EPR forall-exists unary query, expected unsupported_fragment (even though monadic semantics has a model); (ii) 16 named constants plus existential hypothesis, expected unknown_resource_limit due to documented finite witness/domain budget; (iii) unbound variable malformed request, expected API error, not process failure. Controls do not contribute to typed accuracy or complete monadic oracle claim. Actual verifier must separately replay any admitted partial branch certificates; unsupported/resource branches null, no formal status can be falsely promoted. This complements previously authored T0 mutation tests, not a new held-out mutation challenge.

## Entry point (future freeze only)

```sh
python t1_gate.py generate --receipt FREEZE.json --engine EXACT_BINARY \
  --database DISPOSABLE_DB --companions MANIFEST.json --source-archive SOURCE.zip \
  --ledger PRIOR.json.gz --out PRIVATE_NEW_DIR
# only after gate_pass=true; additional root authorization
python t1_gate.py run --receipt FREEZE.json --engine EXACT_BINARY \
  --database DISPOSABLE_DB --companions MANIFEST.json --source-archive SOURCE.zip \
  --ledger PRIOR.json.gz --screen PRIVATE_NEW_DIR/SCREEN.json \
  --inputs PRIVATE_NEW_DIR/INPUT.jsonl --out PREDICT_000.jsonl --start 0 --count 20
# exact starts 20,40,...,220 as separate outputs + receipt; seal all before scoring
python t1_gate.py score --receipt FREEZE.json --screen PRIVATE_NEW_DIR/SCREEN.json \
 --inputs PRIVATE_NEW_DIR/INPUT.jsonl --gold PRIVATE_NEW_DIR/GOLD-private.jsonl \
 --predictions PREDICT_*.jsonl
python t1_gate.py run-controls --receipt FREEZE.json --engine EXACT_BINARY \
 --database DISPOSABLE_DB --companions MANIFEST.json --source-archive SOURCE.zip \
 --ledger PRIOR.json.gz --screen PRIVATE_NEW_DIR/SCREEN.json \
 --inputs PRIVATE_NEW_DIR/CONTROLS-authored.jsonl --out CONTROLS-PREDICT.jsonl
python t1_gate.py score-controls --receipt FREEZE.json --screen PRIVATE_NEW_DIR/SCREEN.json \
 --inputs PRIVATE_NEW_DIR/CONTROLS-authored.jsonl --predictions CONTROLS-PREDICT.jsonl
```

Only authored test execution permitted before freeze: `python -m unittest -v test_authored_t1.py`. No primary generated IDs, requests or gold produced yet.
