# A7 prospective grammar acquisition: from learned constituent charts to scoped discourse

**Status:** design, not an implemented or evaluated A7 result. Audit uses the historic Phase33 training source, original chart's Grafeo nodes, learned-memory report and existing Rust sources. No A6 held-out/generated/screened/prediction/gold/test files or results were opened. No new corpus was fetched. Do not select or tune this plan from A6 held-out outcomes.

## 1. What the actual learned chart knows

Read-only Grafeo query on `Phase33-preflight/memory-v2/constituent-chart.grafeo`:

```gql
MATCH (n:ClausePattern) RETURN n.evidence
```

Canonical chart digest: `ab0461fd21e020abfc77989610932497360122b892c6d206704e90b8ad5be631`; lexical/role memory digest: `caaed78c3fb47171517e2b664bccfa2e5841a935efd2db95e07abb10da3336b5`. Historic training comprises 32,755 controlled SLOG rows including 183 primitive rows, **not spontaneous conversation**. 32,572 full examples were aligned into 33 distinct productions (13 declarative C, 17 gap G, 3 question Q), 767 surface word forms and 134 verb frames. Counts below are stored support counts, not probabilities, not independent episodes, and may include structures derived by gap lifting.

| Learned full-clause production (actual stored slots, zero-based) | Support | Semantic arcs |
|---|---:|---|
| NP V | 1,668 | agent(V,NP) |
| NP V | 1,095 | theme(V,NP) |
| NP V NP | 9,147 | agent(V,NP1), theme(V,NP2) |
| NP V NP F:to NP | 2,247 | agent, theme, recipient |
| NP V NP NP | 2,281 | agent=NP1, recipient=NP2, theme=NP3 |
| NP F:was V | 2,106 | theme(V,NP) |
| NP F:was V F:by NP | 4,224 | theme(V,NP1), agent(V,NP2) |
| NP F:was V F:to NP | 1,386 | theme(V,NP1), recipient(V,NP2) |
| NP F:was V F:to NP F:by NP | 1,558 | theme, recipient, agent |
| NP F:was V NP | 1,822 | recipient(V,NP1), theme(V,NP2) |
| NP F:was V NP F:by NP | 1,263 | recipient, theme, agent |
| NP V F:that C | 3,533 | agent(V,NP), ccomp(V,embedded C root) |
| NP V F:to V | 1,336 | agent(V1,NP), xcomp(V1,V2), agent(V2,NP) |

Gap variants preserve the corresponding agent/theme/recipient slot or gap; the lifted NP V F:that G (3,533) threads a gap through an embedded clause without asserting its truth. Actual question productions are `F:what F:did NP V` (1,032, theme query), `F:who F:did NP V` (598, theme query), `F:who V NP` (698, agent query). There is **no** stored ordinary negation, pronoun, plural determiner, present-tense auxiliary, or generalized yes/no question production. Do not count tokens or lexical coverage as understanding these constructions.

### Specific capability audit

| Phenomenon | Evidence and implementation | Limitation to preserve |
|---|---|---|
| Proper names | `Arg::Name` in Phase33 training alignment produces P lexical class; single-token P→NP leaf; semantic role attachment uses the same observed clause frames as common nouns. Counting only full historic training LF strings with regex for capitalized names gives 102 distinct name tokens and 16,874 agent, 5,796 recipient, 1,277 theme named-role occurrences. | Surface string is a local symbolic label, not a resolved real entity. No multiword name boundary learner. Capitalization basis in IDEA bridge is a hypothesis, not a binding. Sentence-initial unseen name remains ambiguous; role frame must already be evidenced. Do not equate equal spelling across discourse. |
| Definite descriptions | Learned `(a,false)` 28,649 and `(the,true)` 28,838; NP = determiner + N leaf, with exactly attested recursively right-branching PPs (beside 2,501, in 2,533, on 2,386), relative marker that (6,224). `Atom.def` and anchor list survive into projection. | A definite atom is not proof of unique referent, same entity across mentions, or a universally true fact. Current NP structure fails bare/plural/adjectival/possessive descriptions. Existing extensional bridge deliberately withholds comparison when definite anchors unresolved. |
| Pronouns | Counting normalized whitespace-separated tokens in the 32,572 full training rows: he, she, it, they, him, her, them, his, its, their, we, us, you, i, me, my each **zero** occurrences. No P→pronoun production or learned antecedent resolution. | Adding pronouns as ordinary proper names, assigning first/last antecedent, or treating gender cues as proof would conceal the gap. |
| Negative clauses | Same count: not, never, no, neither, cannot each **zero**. `Parser3` retains unsupported tokens rather than deleting them. Existing event layer may represent explicit negative graph if supplied; that does not constitute a learned negative grammar. | Ignorance/absence ≠ negative; polarity must scope over a proposition, not the nearest token. Negative existential events and bound arguments are not equivalent to positive event witnesses. No default stripping of negation. |
| Complements | Historic training LF rows contain 3,622 ccomp arcs in 2,958 rows, 1,417 xcomp arcs in 1,417 rows. Exact productions above. `Induce3::event` recurses on ccomp; xcomp control events stay local so repeated shared agent slot is not duplicated. | No factivity, belief, speaker, time, desire or reported-speech semantics induced merely by ccomp. Existing `extensional3` withholds projection for ccomp/xcomp. Different propositional attitudes need distinct worlds and evidence; even factive presupposition requires learned lexical evidence plus context, not blind inference. |

Training-only token counts and role counts were computed from `Phase33-preflight/train.json` (fields id,s,g,tag). Role counts distinguish LF arc occurrences vs row occurrences. Source `phase33_chart.rs::learn`, `Induce3::{np,event}`, `learn3`, `Parser3::{frames,leaf,match_rule,candidates_with}` confirm implementation. `Parser3::frames` strict mode uses same-role signature or attested superset; transfer remains disabled. Its span beam is finite; top-two differing highest-scoring graphs can abstain, not calibration.

## 2. First fix the training persistence path, prospectively only

The existing A6 chart reader intentionally opens both source graphs read-only. Source audit found `save3` was changed to `GrafeoDB::open_read_only(p.join("constituent-chart.grafeo"))` as collateral of that change. This cannot create/write new grammar memory and is separate from the verified cold-read adapter. Do **not** modify frozen A6 or rewrite the existing pinned chart.

A7 branch/new trainer: restore writable create-new in the training-only writer, e.g.:

```rust
let file = out.join("constituent-chart.grafeo");
if file.exists() { return Err("existing chart graph".into()); }
let db = GrafeoDB::open(&file)?;
// create typed root, productions, evidence, edges; close before publish
```

Use a temporary output directory, verify the newly closed graph by cold read-only reconstruction, record canonical digest + file SHA + license and only then atomically publish to a wholly separate A7 source-prior directory. Regression: historic TRAIN ONLY tiny aligned training fixture -> learn -> write -> close -> reopen -> exact canonical equality -> reject overwrite -> parse a disjoint authored construction regression. Rebuild byte-identical canonical records in an independently fresh directory; physical file bytes pinned for each published artifact (do not assume database allocation determinism). Check old Phase33 files and frozen A6 source digest unchanged. Add migration tests even if no new corpus is available.

## 3. Acquire reusable grammar rather than extending a lookup table

Separate the grammar learner and typed scope/reference layer:

1. **Token/morpheme alignment and nominal acquisition.** Human syntactic training annotations supply N/PROPN/PRON, morphology, determiner, compound, case, and NP dependencies. Align by source offsets, not string search, so repeated names and contractions remain distinct. Induce typed local constituent productions from attested contiguous or indexed non-contiguous subtrees. Derive pronoun feature candidates from labeled person, number, grammatical case and agreement. Names are discourse mentions (span, spelling, features, optional entity candidate), not global constants. Names and noun types have no gender/person world-model assertion solely from names.
2. **Learn role-bearing clause templates from semantically aligned evidence.** Syntax does not identify agent vs theme reliably: intransitive subjects can be themes, passives swap syntactic positions, and ditransitive objects differ. Only QA-/semantic-role-aligned training examples justify role values. Group by normalized head lemma, syntactic voice/argument signature and observed role graph; retain all competing mappings and count unique source groups. Learn nominal and syntactic patterns from treebank independently; intersect at inference with the actual executable role frames. Unsupported lexical verbs must either ask for new grounding or abstain; broad syntactic frames alone do not introduce a role. Do not map all subject→agent or all object→theme.
3. **Learn polarized/scoped constructions from semantic supervision.** Represent `Not(P)` as an explicit proposition operation. Train alignment of negating operator span + finite predicate/clause span + target scope graph; include matched sentence-pair counterexamples, quantifier/relative/complement scoping and contracted negation. Syntax-based negation markers may propose hypotheses; promoting a scoped semantic production requires aligned target polarity evidence. An absent cue is not positive proof and a negated predicate is not a negative fact about every entity of that type. Use existing Phase31 IR `F::Not`, `F::All`, `F::Ex`, `F::And` and sound exact EPR checking where applicable; non-EPR bounded search remains inconclusive, and never identify event witnesses across different worlds by local index.
4. **Induce discourse binding proposals from annotated coreference chains.** Learn an antecedent candidate lattice using mention alignment, clause/sentence position, agreement, discourse accessibility, syntactic/semantic compatibility and remention evidence. Each feature is a constraint or evidence item, not an opaque score. Keep tied or conflicting candidates. Hard-filter inaccessible (e.g. subordinate scope), impossible agreement or contradictory descriptions only where independently verified. Positive selection if unique remaining compatible candidate under explicit scope conditions; otherwise ask or abstain. A definite with no accessible entity stays presupposition unresolved. Avoid inventing entity existence on an unresolved reference; indefinite introduces a fresh scoped witness.
5. **Acquire complement/operator semantics in separate worlds.** Learn local `Attitude(holder,operator,proposition)`, `Speech`, `Desire`, `Control` candidates from aligned semantic training or feedback; use scoped nested proposition IDs (including negation) and explicit sharing of controlled arguments when evidenced. Never equate `says(P)` with `P`; do not flatten xcomp as an asserted event because the matrix verb may be desire or attempt. Factive projection is a separately testable candidate inference with defeaters, never an unconditional verb dictionary mapping. Preserve alternatives and source world provenance.
6. **Active learning and correction, not hidden weights.** Rank research queries by expected reduction of candidate disagreement, independently verified utility, then simplicity and deterministic tie-break. Ask a small contrastive question for a new frame/operator/reference; persist feedback with source and context. Promote only after held-out calibration and counterexample checks. Keep conflicting historical observations and explicit supersession; don't rewrite historical lexical or world truth. Every promoted construction can be regenerated from supporting annotated examples plus deterministic code.

## 4. Training source strategy (candidate sources, not newly accessed)

Use existing pinned Phase33 TRAIN only as continuity, historic dev only for attempted remediation. Phase33 historical generalization is regression, never new evidence. Existing QA-SRL/QAMR Phase16–18 evidence can be reused as *training priors* if the earlier license/source hashes and train-only split can be restored; never represent them as unseen. Existing Phase31 FOL, Phase41/43 bounded grounded training, Phase45 evidence/coordination and IDEA concept/reading modules supply verified executable semantics, not an independent open English grammar corpus.

Before new acquisition, verify upstream source, exact version, redistribution rights and potential dataset contamination, fetch only documented training split files and public schema. Proposed independent **human** sources:

| Candidate source | Use | Explicit constraint |
|---|---|---|
| Universal Dependencies English EWT and GUM (official UD pinned repositories, prospective) | Human-annotated raw sentence/token, POS, morphology and dependencies; names, pronouns, ordinary negatives and clause types; induce reusable syntactic spans | Do not assume syntax alone grounds meaning. Acquire only permitted train files; verify official license before download/redistribution. GUM may vary by document license; exclude incompatible source documents. |
| QA-SRL bank or QAMR (official human question/answer alignment) | Reusable event-role evidence from answer spans, attach role hypotheses to existing chart/syntax; lexical roles need corroborating semantic annotation or feedback | Historic exposure likely overlaps earlier phases; train only; do not assume WH string provides a precise role. No new test fetch until freeze. |
| Licensed MASC/other human semantic/coreference source or independently commissioned, consented annotated dialogues | Reference chains and multiword names with explicit ambiguous/no-reference annotations | Check access/licensing; no private data/public share without authorization. Resolve annotation chains within document, never globally by name. |
| Human-authored negation scope corpus (e.g. source with explicit negation cue + scope annotation), factivity/propositional-attitude corpus with annotated context | Train polarity attachment and complement projection constraints, evaluate contrastive scope and belief separation | Confirm license and split before access. If absent or insufficient, create authored training contrasts and request independent, separately authored human evaluation. A synthetic score alone is not general-English validation. |

No blanket pretraining on all internet English, no neural POS tagger, no LLM-generated gold hidden inside training/evaluation. A lightweight procedural chart may induce categories using supervision; clearly report that the categories/operator IR are designed primitives and acquisition is supervised, not spontaneous discovery.

### Source admission protocol

For every admitted source, record `SourceManifest` (canonical dataset URL/version or commit, split identifier, license digest, raw SHA256, normalized text hashes, doc IDs, upstream schema version, fetch timestamp, original provenance) and emit `AlignedEvidence` with byte spans and annotated roles/scope/coreference plus annotation quality and training group. Raw source remains an immutable source prior. WordNet remains a separate lexical prior with **all** candidate senses and known frame constraints; never insert dictionary fact directly as an observed assertion. Before development, hash train/dev/document groups and merge into cumulative exposure ledger; exclude collisions at both normalized text and document/group level.

## 5. Proposed Rust and Grafeo interfaces

Do this as new A7 modules and source-prior directory; preserve frozen A6.

```rust
struct AlignedEvidence {
    source: SourceId, document: DocId, sentence: SentenceId,
    span: ByteSpan, syntactic: Vec<Dependency>,
    semantic: Vec<ScopedArc>,  // optional, distinction from syntax explicit
    coref: Vec<MentionLink>,  // optional, ambiguity annotation preserved
}
struct Construction {
    signature: SlotSignature, semantic: Option<ScopedTemplate>,
    support_groups: BTreeSet<EvidenceId>,
    competing: BTreeSet<ConstructionId>, contradicted: BTreeSet<EvidenceId>,
}
struct ScopedCandidate {
    graph: Vec<ScopedArc>, mentions: Vec<MentionCandidate>,
    proposition_root: PropId, scope: WorldId,
    unresolved: Vec<Reason>, construction_ids: Vec<ConstructionId>,
    source_ids: Vec<EvidenceId>,
}
```

Suggested application methods:

- `grammar_train(manifest, train_path, out_dir)` -> train-only immutable grammar artifact + evidence ledger; reject overwrite or wrong split.
- `grammar_register(manifest_path)` -> read-only verified Grafeo companion with source record (does not add facts), validates physical and canonical digests and each construction support edge.
- `grammar_parse(sentence, discourse_context)` -> list of candidates including original Phase33 strict graph or extended graph, spans, world/proposition scope, support groups and unresolved reasons.
- `grammar_compare(p,h,context)` -> only semantically resolved/scoped candidate entailment; unknown/unsupported/ambiguous explicit. Distinguish linguistic candidate from truth of actual world.
- `discourse_feedback(dialogue_id, question_id, selected_or_unknown, evidence)` -> immutable evidence linked to exact candidate and source; no forced answer. A7 discourse-core owner handles actual Store integration.

Grafeo labels: `GrammarSource`, `AlignedEvidence`, `Construction`, `RoleMapping`, `Mention`, `EntityCandidate`, `Proposition`, `World`, `ScopeOperator`, `Feedback`. Edges: `SUPPORTED_BY`, `CONTRADICTED_BY`, `COMPETES_WITH`, `PROPOSES_REFERENT`, `SCOPED_IN`, `SUBPROPOSITION_OF`, `DERIVED_FROM`. Observed facts and source priors have disjoint record kinds and assertion pathways. Content-address each artifact, include source IDs for every arc and derivation, retain local witness scope across restart. Keep immutable cached snapshots with full cold verification; do not assume a cached object is still a valid on-disk artifact.

A7 trainer should first learn syntax/nominals and scope patterns on frozen dev-only data, then test whether actual role-bearing semantic induction adds correct executable graph structure. Use baseline comparisons: Phase33 strict; Phase33 + A6 lexical prior; syntax-only lexical expansion; role-only expansion; full grammar + referential/scoped candidate engine. No candidate selected merely because the expanded chart has more coverage.

## 6. Proposed prospective independent gates

Preregister source versions, eligible phenotypes, exact normalization, grouping, thresholds, source/graph hashes, baselines, scoring and fail conditions **before first test access**. Use human test sets/annotations genuinely unexposed under the updated ledger (or separately authored independent human evaluation if no suitable public data), not A6 fixtures or the historic SLOG benchmark. Exclude all source document/near-duplicate groups that overlap training/dev/earlier phases; count eligible once; record exclusions. Hide test labels from model/inference. Freeze all production, frame/admission thresholds and code. One-shot evaluation with no post-test repair; later remediation requires genuinely new independent heldout set.

Proposed measurable targets, freeze before access and report actual failures:

| Gate | Target |
|---|---|
| Coverage/novelty | At least 1,000 eligible independent human examples total, >=100 per named entity/definite/pronoun/negation/complement group; separate novel lexical lemma, novel construction recombination and discourse-distinct subsets. At least 20 intentionally ambiguous or unresolved examples per applicable group. If not enough data, report insufficient rather than silently relaxing. |
| Syntax & constituent alignment | >=85% exact span alignment on all cases of nominal/pronominal/negative/complement scopes; >=95% of answered alignments correct. |
| Semantic execution | >=65% exact normalized scoped event/role graph on all eligible semantic cases, >=90% selective precision with >=65% coverage; >=10 pp all-case gain over frozen Phase33+A6 on same eligible cases. Report role micro-F1 plus exact graphs; exact requires polarity, scope, role binding and open variable match, not only tokens. |
| Discourse reference | >=75% exact entity-chain linking with >=90% answered accuracy, >=70% coverage on resolved items; correct abstention on >=90% genuine ambiguity/unresolved cases. Entity IDs scored by graph isomorphism, never raw spelling. |
| Logical safety | Zero asserted embedded non-factive facts, zero existential witness assertions solely from negative propositions, zero use of unresolved lexical sense as world fact, zero merging inaccessible referents in a preregistered >=100-case safety suite; distinguish contradicted, unproved, conditional, and unknown. Report any failure independently of aggregate. |
| Persistence and reproducibility | Native tests, cold-rebuilt chart digest and deterministic per-case report equality; original A6 graph intact; every answer derivation links training evidence; run complete source/physical integrity checks. |

Metrics by group: correct / all eligible, answered / all, correct / answered, exact type/span/role/scope graph, reference identity, false assertions, unresolved accuracy, and baseline delta. Answers can remain conditional and unresolved; do not count unsupported assertion as successful understanding. A gate demonstrates only tested scope/corpus, never “English fully understood.” Independent human judgement must eventually measure pragmatic meaning, metaphor, general world knowledge and real coding capability beyond A7.

## 7. Implementation order and blockers

1. New A7 branch/module with training writer fixed; recreate historic training prior and independently compare canonical records. Keep A6 frozen.
2. Source preflight/licensing and cumulative exposure admission; only training/dev.
3. Train nominal/syntactic inducer and inspect learned support. Test lexical name, definite and pronoun proposals against controlled authored regressions; no reference assertion.
4. Train semantic role and negation/construction expansion; verify sound scoped IR. Train complement/operator hypotheses; hold back unlicensed evidence.
5. Connect candidate chart to separately owned discourse state and active feedback; compare against original strict chart, expose ambiguity and all provenance.
6. Freeze new A7 code/graph/protocol; only then obtain independent gold/test, score once. Persist artifact/evidence only after verified report.

Blockers: actual licensing/data access for human scope/coreference and semantic-role alignment not yet established; no full independent corpus selected or downloaded; equality/identity and intensional semantics exceed the pure Phase31 equality-free FOL checker, so typed reference and world-context semantics require separately verified code. The nominal syntax chart alone cannot solve those problems.
