# A11-T native Rust typed table core (source-only authored staging)

**No SQuALL/WTQ source rows, raw SQL/gold/alignments, human questions, dataset candidate output, network intake, actual Grafeo Store or canonical IDEA source changes.** This isolated Rust crate implements the bounded authored finite table semantics specified in `../README.md` and checked by the existing independent Python/SQLite oracle. It does not interpret English, select a column based on a question, map external source schemas, or establish source rights. Real source qualification, linked-group novelty, independently frozen split and gold separation remain separate prerequisites after FOLIO. Runtime code contains no Python dependency, SQL engine, neural weights or raw SQL execution interface.

## Typed IR and exact proof boundary

The strict JSON transport utility rejects duplicate object keys (including nested), floating-point values, invalid UTF-8/JSON, trailing data and >1 MiB inputs. Any future API must use `parse_strict` before translation, not normalize away duplicate/unknown fields through generic parsing. `execute(&table, &query)` independently validates exact fields and constructs private immutable `Table`, typed scalar, predicate and operation structures; the execution plan binds indices only to that checked snapshot, not arbitrary supplied hints. It verifies:

- Authored schema only (`idea-a11-authored-table-v1`), exact source locator/declared source-group and asset-digest shape, `authored_synthetic_only` rights status, `conditional_snapshot_only` scope, explicit complete `scope_complete`. A caller cannot admit an external corpus by claiming a license. The declared asset digest is a provenance pin, **not an independent authentication of source bytes or rights**; real acquisition/lineage must be independently qualified. Exact full table digest and every cell digest bind the actual current conditional snapshot.
- 0..32 rows, 1..8 columns, distinct ASCII typed IDs (1..80), exact all columns in each row, unique row IDs and nonempty exact cell source locators, nonempty column source locators. Missing/extra cell and unverified scope refuse, never become NULL. Input integer ±1e9, exact UTF-8 text up to 256 bytes without C0/DEL/C1 controls, exact canonical Gregorian `YYYY-MM-DD` dates (validated leap year/month/day). Rust's UTF-8 string order matches Python Unicode-scalar lexicographic ordering on this valid text domain. Typed comparisons do not coerce strings, dates, booleans or numbers. Aggregate outputs can exceed the input scalar magnitude because at most 32 checked integer operands are summed in `i64`; arithmetic checked and mean reduced to exact signed numerator/positive denominator.
- Typed immutable project/explicit distinct, extrema/min|max all ties, aggregate `count_rows`, `count_nonnull`, `count_distinct`, `sum`, `min`, `max`, `mean`; complete explicit `where` field with ≤64 predicate nodes and depth ≤8, AND/OR 2..8 children, NOT, typed equality/ordering comparisons and explicit null checks. No join, grouping, arbitrary arithmetic, order/rank, LIMIT, first/last rows, raw SQL, subquery, unsupported date conversion, hidden entailment or inferred ordering. All predicate subexpressions are evaluated even when a Boolean child is decisive; explicit NULL comparisons yield Kleene unknown with exact trace, not false world fact. Only true rows enter snapshot selection. Output projection is **bag** multiplicity unless DISTINCT; canonical byte ordering of result representation is not inferred table order. Extrema exclude null keys, return all tied rows (and every selected key cell witness). Empty count is zero; empty/null-only sum/min/max/mean is explicit NULL; mean exact rational. Duplicate rows retained as distinct source witnesses.
- Full explicit receipt (`idea-a11-authored-table-proof-v1`): exact source, table SHA, raw typed query AST, complete ordered row and column inventories, every row's predicate proof and three-valued result, selected/output IDs, all operand/projection/key cells with value, exact locator and cell SHA, explicit operation proof and typed deterministic result. `verify` recomputes and compares the *entire* receipt, not just digest/answer. Same-answer source/cell revision invalidates old receipt. Complete receipt ≤2 MiB; oversized refuses rather than serving a partial proof. Empty/malformed/unsupported request returns typed abstention via `attempt`. `world_truth_attested`, `human_semantics_acquired` always false; `writes=0`.

## Reproducible cross-language authored checks

The new Python export script invokes only unchanged prior authored table/SQLite tests from `../oracle/test_authored.py`, capturing complete reference receipt digests and exact denial inputs. It does not fetch/decode real datasets or consume Gold SQL. Independent reference and SQLite typed results are checked before export; full native receipt hash comparisons independently include provenance and filter partitions, not just denotation. Fixture itself is deterministically regenerated in private temporary storage, not a source archive obligation. Both aggregate reports are included here.

From repository root (new output path must not already exist):

```sh
export CARGO_HOME="$PWD/graph-tools/cargo" RUSTUP_HOME="$PWD/graph-tools/rustup"
export PATH="$CARGO_HOME/bin:$PATH"
mkdir -p graph-tools/a11-table-native-recheck
PYTHONDONTWRITEBYTECODE=1 python3 Idea-app/a11-table-staging/rust-core/generate_fixture.py \
  graph-tools/a11-table-native-recheck/AUTHORED-FIXTURE.jsonl \
  > graph-tools/a11-table-native-recheck/FIXTURE-MANIFEST.json
cmp graph-tools/a11-table-native-recheck/FIXTURE-MANIFEST.json \
  Idea-app/a11-table-staging/rust-core/AUTHORED-FIXTURE-MANIFEST.json
root="$PWD"
(cd Idea-app/a11-table-staging/rust-core && cargo test --locked --offline)
(cd Idea-app/a11-table-staging/rust-core && cargo run --locked --offline \
  --bin authored_fixture_check -- \
  "$root/graph-tools/a11-table-native-recheck/AUTHORED-FIXTURE.jsonl" \
  "$root/Idea-app/a11-table-staging/oracle/AUTHORED-RESULTS.json") \
  > graph-tools/a11-table-native-recheck/NATIVE-CROSSCHECK.json
cmp graph-tools/a11-table-native-recheck/NATIVE-CROSSCHECK.json \
  Idea-app/a11-table-staging/rust-core/AUTHORED-NATIVE-RESULTS.json
```

Verified result: six native unit tests; 8,240 full authored fixture rows; 8,228 valid (8,200 outcomes over all 820 finite tables and 10 queries each, plus 28 directly expected authored cases). All 8,228 **complete native receipt SHA-256** values exactly equal independent reference receipt hashes, and all typed result values equal the Python/SQLite crosscheck. Every native receipt replayed exactly (8,228 checks). All ten prior behavior-vector hashes equal; two pairs equivalent only in the explicitly declared finite universe, one same-base-denotation pair differs on complete NULL-containing table. Nine invalid inputs and three re-sealed tampered/same-answer-stale proofs all refuse. Additional native strict transport, type, source, NULL/unknown/tie/empty and resource tests passed. No claim of arbitrary database equivalence or human-language competence.

Independent authored fixture SHA `6d10661b10d4013ecf99f508ddbc2792c5546f4250e2304cfb4d3a133eb6cc66` (generated JSONL ~11 MiB), deterministic manifest SHA `9344a3eaee344b557ab38f675fbe86e4d422aaf340bbda2ca7c1d364dd44cba7`, native aggregate SHA `ae10258df73b49857f1d91527cc308bd2244485f5b9cf7753aa0243d9148ff28`. Do not include generated fixture, Rust target or any private real source/labels in public source; source-only crate and aggregate reports are sufficient to reproduce authored tests.

## Later integration gate (not performed)

Map eligible, independently audited real tables into exact native typed observations with source and license/provenance custody checks, then build language-to-typed-operation acquisition without a supplied gold predicate/column/query or LLM. Human source constraints in parent prospective gate continue to apply. Do not silently add unsupported SQL/ordering operations in response to heldout labels. This native interpreter makes independently verifiable finite execution available, but does not yet know the human utterance-to-IR mapping or external table schema semantics. Add actual persisted Grafeo source receipt/revision, independent real gold interpreter and complete novelty/exposure freeze before any human SQuALL gate.
