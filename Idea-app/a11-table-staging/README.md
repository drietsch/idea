# A11-T staging: source-only SQuALL intake and independent finite table oracle

**No real dataset rows, human questions, heldout labels, raw SQuALL SQL or
tables, candidate predictions, or live Store operations were accessed.**
This is separate reversible staging for the owner's approved direction:
FOLIO first, then SQuALL. FOLIO evaluation is not consumed here. No actual
SQuALL intake is authorized by this source-only prototype; no canonical IDEA
code, public graph, or repository publication changed.

The [metadata/source recommendation](../a10-human-licensed-source-research/RECOMMENDATION-AND-GATE.md)
and [prospective table gate](../a10-human-licensed-source-research/PROSPECTIVE-TABLE-GATE.md)
remain the governing design. The code here demonstrates authored fixture
plumbing and independent executable semantics before candidate access,
not human English comprehension. IDEA runtime remains Rust-first; these
Python/SQLite tools are independent reference/custodian prototypes, not a
substitute for a future Rust/Grafeo application interpreter.

## Reproduce pure authored controls

From the repository root, no network/Store needed:

```sh
python3 Idea-app/a11-table-staging/custodian/intake.py >/tmp/a11-source.json
cmp /tmp/a11-source.json Idea-app/a11-table-staging/custodian/SOURCE-PIN-PREFLIGHT.json
python3 Idea-app/a11-table-staging/custodian/test_authored.py >/tmp/a11-intake.json
cmp /tmp/a11-intake.json Idea-app/a11-table-staging/custodian/AUTHORED-INTAKE-RESULTS.json
python3 Idea-app/a11-table-staging/oracle/test_authored.py >/tmp/a11-oracle.json
cmp /tmp/a11-oracle.json Idea-app/a11-table-staging/oracle/AUTHORED-RESULTS.json
python3 Idea-app/a11-table-staging/oracle/test_gold_adapter.py >/tmp/a11-gold.json
cmp /tmp/a11-gold.json Idea-app/a11-table-staging/oracle/AUTHORED-GOLD-RESULTS.json
```

Pure result: 820 finite tables (0..3 ordered rows, each nullable integer
0/1 and nullable text a/b), ten fixed typed queries per table, all 8,200
reference and SQLite results equal. 28 separate directly authored expected
results cover empty/null scope, duplicate rows, distinct, aggregate, exact
rational mean, Unicode text, date comparisons and all-tied extrema. Nine
missing/unsupported/malformed input controls refuse; three exact receipt
tamper/stale controls refuse; six SQLite mutation/attachment/function/PRAGMA
guards refuse. Two query pairs have equality over the declared whole finite
universe, and one pair with equal denotation on a chosen non-null table has
a genuine finite counterexample when a cell is explicitly NULL. This is
finite equivalence, not proof over arbitrary databases or natural language.

Toy gold token translation independently parsed seven authored token
sequences into exact expected ASTs and dual-executed them; eight malformed or
unsupported gold/control sequences refused. This adapter does not implement
or assert actual SQuALL schema/semantics. No raw SQL execution route; token
suffix is never silently discarded.

The authored metadata intake tested 12 toy rows across linked groups: ten
rights/novelty exclusions, two eligible in one indivisible group. All planned
raw rows remain accounted, and no eligibility gate pass is claimed. A
nonvacuous byte pin substitution, wrong rights scope, NC restriction,
missing revision, prior exact/partial/identity overlap, table/redirect
connected components, near-duplicate link, excluded/tampered/wrong-split
packet release and real-source mode all refuse. Candidate packet contains
only raw authored placeholder and table, not gold SQL/answer/alignment.
Oracle packet has table and independent gold, not raw language. Neither
prototype release API authorizes actual dataset intake.

## Exact source intake prerequisites, deliberately still blocked

`custodian/intake.py` matches the earlier metadata and search-exposure
commitments byte-for-byte, verifies the two separate data grant receipts
match CC BY-SA 4.0, and emits `metadata_only_blocked_for_real_assets`.
No downloader or real source decoder is provided. The data grant is not the
MIT software grant. Real admission must be a separate reviewed custodian
workflow after FOLIO and root's exact source/rights/exposure freeze:

1. Verify independently exact pinned immutable source objects:
   SQuALL commit `ee6dda91eacafd5ee800eb3fdc5d3a6575dc47e7`, annotation Git
   blob `e85b5b9af233c8087cbae3d2d76ccc9e8ce9ce81` 48,997,016 bytes and
   complete table/database subtree; underlying WTQ v1.0.2 commit
   `84dd647e7a2b47661e990c490d63b49d0b84c42a`, original raw question and
   exact source table/page metadata. Immutable blob framing + SHA-256 may
   be checked by a streaming custodian only after source/rights approval.
   No mutable latest URL or silently substituted derived release.
2. Keep per-asset evidence ledger: exact source file/version/digest and
   underlying original source attribution; original article identity,
   archived revision/canonical URL, original table index and byte/row/cell
   transformation receipt; exact data license scope and applicable
   source/content license; third-party/media exception check; license and
   attribution receipt hashes; textual-only source and completeness.
   Dataset grant alone is not proof of every table source's rights. Missing
   grant, original source revision/attribution, lineage, or exception status
   withholds the entire linked source group. Do not fetch linked media.
   Source license and downstream ShareAlike obligations stay separate from
   application code and publicly released graph. Private custodian storage,
   approved access controls, restricted raw records, no unnecessary personal
   identifiers or public raw source/SQL/utterances. No consent/recruitment
   interaction is added to this static dataset route.
3. Before candidate access, freeze the full prior IDEA exposure baseline
   after FOLIO, all prior corpora/authored/snippet exposure deltas, and
   source-group identities. The real scanner must be purpose-built for
   the complete SQuALL/WTQ population in an isolated custody boundary.
   The toy scanner shows exact normalized string/ID and 6/8/12-token window
   matches, near-question 3-shingle Jaccard >=4/5, and deterministic group
   union. Its bound is 64 toy rows; do not pretend it scales to actual
   corpus or proves full cross-source novelty. Freeze real index/cap/
   near-duplicate/table-content thresholds before population scan; include
   original page, redirect aliases, article/table/caption/header and
   complete canonical cell content, exact question ID/group, known
   transformations and linked question families, broader near-duplicate
   table text as well as questions. Unknown historic overlap, unresolvable
   source provenance or incomplete scan withhold instead of sampling.
4. Custodian retains all original rows, malformed/unsupported, exclusions
   and complete linked source groups. Split train/development/heldout by
   whole connected article/table groups; never row-level random splitting.
   Candidate code/agents receive only authorized split-specific source
   material after exact population and membership freeze. Gold SQL,
   target denotation, human annotation alignments, POS/NER tags or supplied
   column bindings must not enter heldout English route. Exposed material
   is appended to cumulative ledger including failures, while independent
   novelty uses the pre-acquisition exposure baseline. Do not treat
   toy-instances' two-row eligible result as real population viability.
5. The real annotation adapter must independently map original SQuALL
   token/column-suffix/deterministic conversion semantics and exact raw WTQ
   utterance/table join, prove source/table completeness and execute the
   human gold program on exact typed data. The authors describe slightly
   underspecified SQL requiring conversion. Do not assume the toy grammar
   matches it, import their neural models, or use supplied denotation to
   choose a convenient semantic operation. Read-only allowlisted AST to
   both independent reference and SQL interpreter; record malformed,
   unrepresentable or conflicting source annotations as explicit
   denominator exclusions before candidate output. Real source qualification,
   corpus-size and gold/reference validity remain open.
6. Only after independently frozen eligible human split and native Rust
   table route exists, root may execute a new human language gate. All
   candidate-side failures/unsupported/abstentions remain counted; no gold
   hints, no dropping difficult questions, no test-guided threshold changes,
   no teacher labels in test, no learning through query receipt. A10/A10b
   are separate and unchanged. Static table questions do not measure actual
   one-reply clarification, unrestricted English, external-event truth, or
   autonomous coding competence.

## Typed finite oracle boundary

`oracle/table_oracle.py` validates exact table/schema/cell IDs, source locator,
complete scope and typed values (integer bounded ±1e9, exact Unicode text,
canonical ISO date, explicit NULL). An absent cell or unverified scope is
not SQL NULL: refuse. Maximum 32 rows, eight columns, 64 boolean nodes,
depth eight, fixed text bound. All table rows are partitioned by a complete
three-valued predicate trace; null/unknown predicate outcomes are retained
and excluded from SQL selection, not interpreted as proof of external absence.
Projection is a typed bag with multiplicity unless DISTINCT; extrema return
all ties, no arbitrary tie-breaking; aggregates preserve null policy,
operands and every complete selected row (empty count zero, empty sum/min/
max/mean explicit NULL). Mean is exact rational. Each supported receipt
pins full input table digest, query AST, all rows/columns, complete filter
partition, selected/output IDs and source cell witnesses, with no writes
or human/world truth claim. Verification recomputes exact full receipt,
so a same-answer change to source still invalidates old receipt.

`oracle/sql_crosscheck.py` generates only fixed safe SELECT from independently
parsed typed AST (not caller SQL). Fixed safe column identifiers and
parameterized values; a fresh memory table only, query-only PRAGMA plus
strict authorizer, no attachment/network/extensions/mutations/arbitrary
function, bounded progress. Compare complete typed result independent of
Python execution logic, check table contents unchanged. A future real gold
adapter must keep equivalent safeguards and an independently audited
transformation; this SQL check is mathematical denotation relative to
the snapshot, not evidence that an English interpretation is correct.

`oracle/gold_token_adapter.py` is a separate authored token validation
boundary with complete token consumption and exact table/column identity.
Supports one-table SELECT/DISTINCT/COUNT/SUM/MIN/MAX/AVG and bounded filters;
does not implement SQL joins/grouping/subqueries/ORDER BY/LIMIT, arbitrary
arithmetic or raw SQL. Those remain explicit unsupported, as do
unrepresentable SQuALL dialect/type mappings until independent reviewed
adapter exists. No semantic equivalence assumed merely from one answer.
Further application integration must independently define Rust types and
proved operations rather than import Python gold into the runtime or
conditionally execute unauthorized source records.
