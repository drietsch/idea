# A9e L1 — preregistered independent controlled-composition gate

**Source-only prospective protocol.** No final held-out population, gold typed formula, oracle label, row-level novelty result, or candidate inference has been instantiated. No external corpus or MASC/RepLiQA data is accessed. [l1_gate.py](l1_gate.py) is an evaluator-owned generator/runner/scorer. Its fixed seed, authored common-noun lexicon with explicit singular/plurals/articles, proposition families, and fixed quotas are committed before the exact candidate freeze and not provided to the compiler implementer. Do not query compiler output to pick vocabulary, templates or supported cases.

Gate L1 tests the explicitly declared controlled copular symbolic contract, not unrestricted English, lexical sense resolution, or actual learned semantic operators. A9e's earlier [plan](../a9e-staging/README.md) and [raw compiler contract](../a9e-staging/RAW-COPULAR-COMPILER.md) specify equality-free monadic propositions over hypothetical classes and explicit formal operator semantics. A source-correct parse candidate and a valid formal proof are separate metrics.

## Fixed population and independent gold

- **240 supported composition examples**: 24 structural semantic families, ten examples per family, 60 for each planned entailed/refuted/underdetermined/inconsistent-premises class. Families cover inclusion/disjointness chains, existential witness and negative propagation, inverse inclusion, empty class/no existential import, existential counterexamples, contradictions and non-explosive inconsistent premises. Each has 1–4 premises and one conclusion, at most three distinct unary class symbols. No constants, no relations, no actual world truth.
- **80 withheld controls**, separate from formal logical unknowns: ten families × eight. Six unsupported structural families (modal, relative, coordination, definite, report, adjective =48), four withheld ambiguity/scope families (bare generic, indefinite generic, universal predicate-negation, not-every =32). Exactly half of each family puts the withheld sentence in a premise, half in a conclusion, so silently dropping a premise cannot be scored as success.
- Each quantified supported proposition is rendered into both singular and plural constructions using deterministic variant rotation: every/all, no, some, some with predicate-attached not. Singular indefinite predicate articles are explicitly authored; no universal+not in the supported set. Optional trailing period varies by a fixed rule. Entire vocabulary and SHA-derived stable selection scheme is contained in the frozen generator source. No candidate-dependent lexical availability screening, synonym guessing or syntax threshold changes. Failure due unregistered or ambiguous lexical readings is a valid abstention and counts against declared-fragment coverage, not novelty.
- **Independent gold**: explicit typed AST assembled from semantic proposition tuples, not parsed back from text or copied from IDEA. Unary symbol ID specified by the declared formal contract: lowercase lemma's exact UTF-8 SHA-256 of NOUN + NUL + lemma, prefixed with p_ and truncated to the first 60 hex characters. Explicit inflection lexicon binds singular/plural to the same intended noun lemma. Every/all = universal implication, no = universal negative implication, some = existential conjunction, some-not = existential conjunction with explicit predicate negation. Same-labeled noun forms co-read only within the hypothetical local controlled contract.
- Label oracle is independent of IDEA and its EPR implementation: enumerate all 255 nonempty subsets of the eight truth types of three abstract unary slots (including unused slots). Equality/distinctness/function-free monadic formulas need no duplicate representatives of a type; these subsets fully decide satisfiability in this controlled fragment. Test premise truth and conclusion truth/false separately. Classify no satisfying premise model as inconsistent, one polarity impossible as entailment/refutation, both possible as underdetermination. Any planned family label that disagrees with the independent oracle aborts the whole generation; never repair or replace that case after freeze.
- A SHA-ranked fixed seed chooses distinct class lemmas per example. No sampling conditioned on compiler output or novelty. No resampling, no replacing rejected examples, no hidden exclusions. Repeated constituent sentences within the frozen population may be part of deliberate compositional evaluation, not train/test leakage; they are screened against prior exposure and document-group duplication is rejected.

## Novelty and separation

At generation time, independently screen every complete premise/conclusion sentence, complete ordered joined story, premise-only document group, and order-independent premise group against the **current cumulative exposure ledger** supplied in the exact freeze receipt. Use both project-compatible normalizations: Unicode casefold then remove all whitespace; casefold then retain only alphanumeric characters; SHA-256 of resulting UTF-8. Also screen source-qualified generated case IDs against the ledger's ID hashes, and reject complete generated groups duplicated earlier in this fixed population. Hash arrays are streamed from the ledger (no raw corpus read). A hit rejects the entire example, retained in the private planned/gold ledger with the exact rejection reason. Do not replace. Exact hashes cannot prove absence of paraphrase or semantic exposure. Document novelty/eligibility separately from conditional accuracy and all denominators.

The generator writes private runtime.jsonl with only case ID and raw premises, conclusion and mode controlled_literal_v1, and separately gold-isolated.jsonl with typed formula, independent oracle labels, expected role/source spans, planned category and novelty decision for all 320 examples. Runtime script never reads the gold file and passes only raw request (not case ID or labels) to IDEA. Scorer independently opens the gold after execution. Keep gold, generated inputs, hash ledger and traces private until the gate is scored; no implementer receives generated examples or outcomes pre-freeze. All generated cases become exposure afterward, including rejected novelty examples and errors.

## Exact candidate freeze and commands (do not execute generate prefreeze)

Before authorizing held-out generation, root freezes exact source archive, binary, isolated database copy, every companion file, cumulative ledger and evaluator source/protocol/test/exposure files. The isolated database directory must contain only the frozen DB/companions; put receipt, manifest, output and logs elsewhere. fingerprint-db is a source-only command that creates a canonical mapping of every regular non-lock file relative to the database parent; it does not generate any test cases.

    python3 Idea-app/a9e-l1-staging/l1_gate.py fingerprint-db --database ISOLATED_DB --out PRIVATE_COMPANION_MANIFEST.json

Create a durable root-approved freeze receipt with these exact fields:

    {"mode":"IDEA-A9e-L1-controlled-v1","heldout_generation_authorized":true,
     "freeze_utc":"...","durable_receipt_id":"...",
     "engine_sha256":"...","database_sha256":"...","source_archive_sha256":"...",
     "companion_manifest_sha256":"...","ledger_sha256":"...",
     "generator_sha256":"...","protocol_sha256":"...","test_sha256":"...","authored_exposure_sha256":"..."}

The four evaluator paths are l1_gate.py, this PROTOCOL.md, test_mechanics.py, and DEV-EXPOSURE.json. Every field must match actual file SHA-256 and exact companion manifest bytes. Both generate and runtime execution reject absent or mismatched authorization/fingerprints before proceeding. No final generation until root explicitly signals the immutable candidate freeze.

After freeze signal only:

    python3 Idea-app/a9e-l1-staging/l1_gate.py generate \
      --receipt FREEZE.json --engine IDEA_BIN --database ISOLATED_DB \
      --source-archive SOURCE.zip --companions PRIVATE_COMPANION_MANIFEST.json \
      --ledger EXACT_PREFREEZE_LEDGER.json.gz --out FRESH_PRIVATE_DATASET
    python3 Idea-app/a9e-l1-staging/l1_gate.py run \
      --receipt FREEZE.json --engine IDEA_BIN --database ISOLATED_DB \
      --source-archive SOURCE.zip --companions PRIVATE_COMPANION_MANIFEST.json \
      --ledger EXACT_PREFREEZE_LEDGER.json.gz --run FRESH_PRIVATE_DATASET \
      --shard 0 --out FRESH_PRIVATE_RESULTS
    python3 Idea-app/a9e-l1-staging/l1_gate.py score \
      --run FRESH_PRIVATE_DATASET --results FRESH_PRIVATE_RESULTS --out FRESH_PRIVATE_SCORE

The eligible ordered runtime population is frozen into deterministic, contiguous ranges of 20 rows (last shorter; at most 16 shards). Run every manifest-listed shard index serially, using the same results root and exact isolated frozen database; do not score or expose row outcomes until all ranges are complete. Each row is stored in its own exclusive atomic JSON file, fsync'ed and renamed with a content digest, exact global index and raw request. If interrupted mid-shard, add --resume on the identical command. Previously finalized rows are checked against the exact frozen prefix and never rerun; an unfinished temporary file is quarantined, and only the unfinalized suffix executes. A timeout/error is a finalized row; it must not be retried. A completed shard cannot be rerun. Each range receipt verifies exact candidate/graph fingerprints before and after; scorer checks the complete partition, no duplicates/missing rows, individual/aggregate digests and exact input order before producing any metric. Partial results are not an evaluation result.

The runner uses actual local JSON-lines a9e-logic-infer and a9e-logic-verify-english on each row, each request in a separate process with a 120-second limit; failed inference, missing replay, process exit and timeout are recorded, not silently replaced or excluded. It verifies all emitted result receipts and candidate replay, exact logical snapshot audit and all physical non-lock input file hashes before/after. Output remains outside isolated graph directory. Use elapsed latency and status counts, not a purported independent real-language score.

## Metrics and gates

Independent scorer, frozen before candidate execution:

- Supported coverage = admitted typed requests / all eligible supported cases. Abstentions are nonanswers, not correct logical unknown.
- Exact structural alpha-equivalence of every formula and signature, binder renaming only; subject/predicate order, quantifier polarity, explicit negation and premise sequence preserved. Same solver status alone never earns AST credit.
- Independent source witness integrity: exact UTF-8 byte/span reconstruction including operator, noun heads, subject/predicate phrases, copula, negative cue and punctuation; expected attachment proposal and source lemma/number/symbol mapping; complete occurrence inventory. If compiler exposes multiple agreeing alternatives, every retained candidate must agree exactly with declared consensus and independent witness, with minimum independent lexical/syntax support and no claim of jointly observed dependency instances or resolved senses. No choice of a candidate because it matches gold. Checker also validates all exposed byte spans and source digests.
- Overall and selective formal label accuracy; macro/per-label accuracy and complete family denominators. Joint exact AST+label+source witness among admitted and among all eligible supported. Separate source replay/independent formal proof replay, including exact typed request hash and actual complete verification receipt. Unsupported vs ambiguity controls scored separately, ambiguity recognition reported without confusing refusal with logical underdetermination. Any control admitted as a formal proposition or with a formal result/status is a false proof/admission for this gate, even if a conditional label is supplied. No world-commitment or hidden lexical axiom flags accepted.
- Minimum eligible population: ≥40 of each planned 60 label examples, ≥5 per planned family, and ≥48 of 80 controls. Below this the gate is inconclusive due to novelty denominator. No replacement.
- Quantitative prospective gate (consistent with A9e L1): ≥80% supported coverage, ≥95% joint exact AST+label+source witness among admitted supported cases, 100% replay of every emitted formal receipt, 100% withheld controls correctly abstain, zero false control proof/admission or world overclaim, zero integrity errors, exact logical and physical read-only stability. Report joint accuracy with refusals counted as nonanswers overall even when selective target passes. A pure always-abstain baseline has zero coverage and zero joint accuracy; control abstention alone cannot pass.
- Report source/semantic candidate errors, proof receipt failures, unsupported/ambiguous/refused forms, errors, resource limits, median/max latency and all numerators/denominators. A failed gate stays failed; no held-out-driven tweaks, no substitution, no scope narrowing after results.

## Authored mechanics tests only

    cd Idea-app/a9e-l1-staging
    python3 -m unittest -v test_mechanics.py

Eight authored mechanics tests passed. Tests exercise independent type oracle, alpha normalization/binder misuse, authored token/role spans, streamed dummy hash ledger across chunk boundaries, novelty rejection/no replacement, explicit freeze refusal without calling population generator, source/replay/tamper scoring, denominator handling and fixed shard/atomic row/no-partial-score checks. They use separately named dummy nouns and synthetic receipts, recorded in DEV-EXPOSURE.json, not actual compiler output and not members of the final fixed lexicon. No held-out population is instantiated by tests.
