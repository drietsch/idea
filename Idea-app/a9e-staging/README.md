# A9e — raw English logical inference, with independently checkable proof/model receipts

**Status:** prospective source-only engineering plan, not implemented or evaluated.
A9c/A9 reader currently execute a bounded positive event/question fragment.
A9e adds an explicitly conditional, multi-premise first-order inference interface:
quantified class propositions, negation, entailment, refutation, and demonstrated
underdetermination. Keep all previously frozen A9 binaries, data and graph
snapshots unchanged. No new corpus or held-out rows were accessed for this plan.

The decisive distinction: a formal result can be checked against a formula,
while the formula's correspondence to natural English is a separate empirical
claim. IDEA must never declare natural-language understanding just because its
solver proves something. It must not infer the meaning of the premises by
choosing the interpretation that makes a desired conclusion provable.

## 1. Existing implementation audit

| Existing code | Actual reusable capability | Boundary |
|---|---|---|
| `Rust-Research/src/bin/phase31/logic.rs`: `Term`, `F`, `nnf`, `check`, `infer` | Equality-free relational FOL AST, polarity normalization, existential Skolem constants, EPR complete grounding, Tseitin CNF, bounded DPLL. Outside EPR, bounded finite-model search plus resolution. | Current return types are only `Check::{Sat,Unsat,Limit}` and `Answer::{Yes,No,Unknown,Abstain}`. No replayable model or proof certificate; do not expose an independently checked status yet. |
| `Rust-Research/src/bin/phase31/resolution.rs`: `refute` | Bounded first-order resolution/factoring, freshening, unification, occurs check and Skolem functions. | Returns boolean, not clause/substitution history. Failure includes resource exhaustion, not proof of satisfiability. Defer certificate-based non-EPR refutation until next slice. |
| `Rust-Research/src/bin/phase31/raw.rs`: `Parser`, `OrMode`, `names` | Useful exploratory **supplied** English rules for class quantifiers, Boolean connectives, relative phrases, conditions, typed relations, copulas and negation. Inclusive/exclusive variants demonstrate semantic ambiguity. | Lowercases and discards most punctuation/offsets; first morphology candidate; arbitrary capitalized constants; lexicalized VP unary fallback; generic plurals and multiple generic words treated as universal; pronoun substitution; assumptions on adjective intersectivity and `never`. These are not learned semantic contracts. Do not wrap it as a production understanding engine. |
| `Rust-Research/src/bin/phase31_unified.rs`: `learn/cold`, `aliases`, `known_shape`, `lexical_axioms` | Historic source-derived construction counts and predicate equivalence candidates. Existing graph companion at `Phase31-preflight/memory-v4/semantic-alias.grafeo` plus digest sidecar. | Shape alignment compares variable occurrences by kind, not full binder correspondence; first lexical reading and noun normalization remain heuristic. Alias edges and even a unique WordNet noun sense are not logical equivalence/world axioms. Source artifact must be independently provenance/licence-qualified before a future registered prior. No new graph access required for A9e. |
| `src/idea/chart.rs`: `chart_parse/chart_compare`; `phase33_chart.rs`: `extensional3`, `compare_candidates` | Actual verified learned constituent grammar, exact caller UTF-8 token spans, candidate semantic role atoms. Positive event projection uses existential event/participant variables and conjunction. | `extensional3` binds **every** graph variable existentially. No general universal/negative scope. Complement/question graphs withheld; definite anchors excluded by compare; bridged lexical hypotheses abstain. Compare supports one premise and status only. Printed `extensional_projection` is debug text, not canonical AST. Chart beam top-two is not exhaustive semantic alternatives. |
| `src/idea/syntax.rs` + `ewt_lexicon.rs` | Actual registered source `source:ewt-syntax-a7` with 31,870 acquired patterns and verified source support. `syntax_patterns` exposes the full cold-checked cache; `ewt_lexicon_lookup` exposes exact lexical/morphology lattice. | EWT UD annotations describe syntax, not truth conditions, word sense, role identity or scope semantics. `argument_shape` collects any VERB or head with argument dependents, so copular NOUN/ADJ heads can be present; its selected children include `nsubj`, `cop`, and `advmod`, but not `det`. `nominal_shape` separately records determiner and noun syntax. `negative_attachment_candidate` records negative morphological cue + attachment. Need actual acquired compatible support, never assume a pattern exists just because source schema allows it. |
| `src/idea/a7b_decoder.rs`, `a7f_role_decoder.rs`, `role_semantics.rs` | Learned source-backed role graphs: A7b learned phase33 role frames, A7f complete PropBank roleset alternatives with ordered ARGn, and separate official role metadata. | Do not equate any syntactic subject / ARG0 with Agent. Do not turn a bare surface verb into universal predicate identity across rolesets. No first-slice generic quantified event relation. |
| `src/idea/a7h_raw_scope.rs` + `negation_model.rs` + `negation_scope_store.rs` | Acquired EWT source structure candidates and active learning of finite operational scope programs. Report/Plan boundary bindings supported when actual feedback narrows the closed domain. | The executable `Formula` covers Actual/Report/Plan/Every/Some with toy finite world channels and positive/negative content. Raw quantifier alternatives remain unresolved; nested propositions cannot flatten. Its feedback and operational world are not a general FOL semantics or real-world truth. Reuse acquisition pattern, not generalize its policies. |
| `src/idea/concept.rs`: `concept_member/concept_relation` | Actual learned contextual predicates and verified implication certificates between resolved programs, with challenged-state checks. | Conditional implication is over pinned learned definitions, not WordNet universal noun-class fact. Use only a later explicitly authorized formal signature binding concept program + context/domain; never automatically inject into raw premise set. |
| `src/idea/discourse_inference.rs`, `question_compiler.rs`, `a9_evidence_reader.rs` | Actual resolved-ID positive conjunction, independent proof witness replay and exact original passage coordinate mapping; input-only reader no persistent passage writes. | Not a quantified/negative proof calculus. Positive witness proof validates against snapshot, not parser truth. No auto-confirmation of named references. Keep this path intact; A9e is separate. |

**Reuse policy:** preserve original Phase31 executables and old status-only
regressions. Prefer a new `src/idea/a9e_logic/{mod.rs,ir.rs,solver.rs,checker.rs,raw.rs}`
that imports or extracts the existing IR/normalization and deterministic
search primitives with parity tests. If extraction is too invasive, copy the
small algorithm under its existing project licence, documenting exact source
hash and derivation, and maintain explicit differential regression rather
than reimplementing a black box. Existing `phase31/logic.rs` expects sibling
`resolution`; do not include only one path module and silently lose fallback
semantics. No external runtime, LLM weights, or prohibited proof stack.

## 2. First target fragment

Equality-free, function-free, nonempty-domain classical first-order logic.
First **raw** slice focuses on unary common-noun class predicates and explicit
single quantified copular clauses:

- universal positive: `∀x(P(x) → Q(x))`;
- existential positive: `∃x(P(x) ∧ Q(x))`;
- universal negative: `∀x(P(x) → ¬Q(x))`;
- existential negative: `∃x(P(x) ∧ ¬Q(x))`;
- explicit NOT of a proposition when independently established by a supported
  structural form; NOT-universal is existential counterexample, NOT-existential
  is universal negative relative to its restrictor.

Candidate English operator markers: determiner *every/all/each*, *some*, *no*
and predicate-attached *not*. These are proposed standard **supplied formal
contracts**, not EWT-acquired semantic meanings. Admit only complete supported
copular noun/class structure and actual morphological agreement; initially
exclude adjectival modification, temporal/aspect, bare plural generics,
indefinite articles with generic/existential ambiguity, pronouns, definite
descriptions, quoted claims, report/plan, relative clauses, modal and causal
language, and complex coordination. `Not every` / multi-token negative
determiner scope stays proposed only until its whole acquired attachment shape
is supported. No fallback from unsupported phrase to an invented atomic symbol.

Truth-condition details: no existential import from universal conditionals.
Empty restrictor is possible, domain nonempty. Negative information is explicit
formula negation, not closed-world absence. No unique-name assumption in
formal semantics, no equality or distinctness predicates in this slice.
No world identity from spelling, capitalization or morphological normalization.

**Raw literal contract** explicitly declares repeated *admitted noun-lemma,
POS, exact surface reading* within the request to represent the same symbolic
class under a controlled reading. This is a local modeling assumption, not
an automatically resolved polysemous sense. EWT agreement can narrow lemma/POS
but cannot resolve world sense. No WordNet synonym or hypernym substitution;
no learned alias axiom. Initially omit names from raw compilation entirely.
Typed caller-declared constant symbols can be exercised separately.

A later opt-in graph projection may expose the existing Phase33
`extensional3` as canonical AST using actual role-atom provenance, not parse
its debug string; reject unresolved names, definites, bridged lexical priors,
gaps, complements and uncertain roles. Preserve event IDs/arg order. Do not
mix those event predicates with a Phase31 heuristic binary relation unless
a separate executable semantics and equality/identity contract establish
equivalence.

## 3. Typed interface, inference table, verifiable receipts

New canonical tagged serde IR, derived from Phase31's AST:

```text
Term = Var { binder_id:u32 } | Const { symbol_id:String }
Formula = Atom { symbol_id:String, args:Vec<Term> }
        | Not { body } | And { items } | Or { items }
        | Implies { left,right }
        | Iff { left,right } | Xor { left,right }
        | All { binder_id,body } | Exists { binder_id,body }
Signature = explicit predicate symbol+arity map, explicit constant declarations
```

Canonical bound variable IDs (alpha normalization), strict arity, no unbound
variables, no hidden functions, no malformed tags, no implicit duplicate
binder IDs; reject equality, free variables, unknown symbols and unsupported
operators. Keep source spans/provenance external to pure formulas. Define
canonical versioned SHA256 (UTF-8 canonical JSON) and record algorithm/version
parameters; never trust a returned status string alone.

Proposed Store APIs (Rust, separate from existing reader):

```rust
pub fn a9e_logic_propose(&self, sentence: &str) -> Res<Value>;
pub fn a9e_logic_infer(&self, request: Value) -> Res<Value>;
pub fn a9e_logic_check_typed(&self, request: Value) -> Res<Value>;
pub fn a9e_logic_verify(&self, request: Value, receipt: Value) -> Res<Value>;
```

- `propose`: actual lexical/syntax source-backed raw candidate structures,
  operator contract provenance, exact byte spans, competing alternatives and
  explicit unsupported status. No world truths.
- `infer` request:
  `{premises:[String],conclusion:String,mode:"propose_only"|"controlled_literal_v1"}`.
  Default propose only; controlled mode is an explicit caller choice (all raw
  premises hypothetical assumptions, repeated admitted symbols locally
  coread under stated contract). No persistent receipt or passage by default.
- `check_typed` request:
  `{schema,signature,premises:[Formula],conclusion:Formula}`; caller-provided
  formal assumptions, no raw-English assertion. Solver is shared with
  `infer` after compilation.
- `verify`: independently check receipt(s) against canonical typed request;
  for raw inference optionally require reconstruction of the actual raw parse
  candidate bundle from same immutable prior pins and exact source bytes.
  Distinguish parse/provenance replay from formal proof checking; never claim
  replay equals semantic correctness.

CLI/protocol:
`a9e-logic-propose SENTENCE`, `a9e-logic-infer REQUEST_JSON`,
`a9e-logic-check-typed REQUEST_JSON`,
`a9e-logic-verify REQUEST_JSON RECEIPT_JSON`.
Web read-only route with bounded request size. No Store append, global lookup
of named entities, raw-text logging/temporary files, or cross-document inference
by default. Existing cache cold integrity and same-process metadata tripwires
must be active. A caller may intentionally save an approved hypothetical
scenario later under a separate explicit mutation API, not this reader.

For a formal premise conjunction P and query H:

| Verified evidence | Formal status |
|---|---|
| Consistency witness (model of P), refutation certificate of P ∧ ¬H | `entailed` |
| Consistency witness (model of P), refutation certificate of P ∧ H | `refuted` |
| One checked model of P ∧ H and one checked model of P ∧ ¬H | `underdetermined` |
| Refutation certificate for P itself | `inconsistent_premises` (never use explosion to assert an answer) |
| Missing necessary checked certificate because of bounds | `unknown_resource_limit` |
| Invalid/unclosed IR, unsupported source/form, unresolved scope or readings | `unsupported` or `ambiguous_interpretation`, not logical unknown |

Can use the model of P ∧ H or P ∧ ¬H as the P consistency witness to avoid
duplicating work. If both contradictory tests are proved unsatisfiable, request
a direct P refutation or independently checked constructive case-combination
certificate; until then do not classify inconsistent from unchecked search
state. Never equate missing proof with refuted or underdetermined.

### 3.1 SAT model receipt

Extend existing DPLL search to return the actual assignment on SAT, not just
status. Decode ground predicate tuples and formal constant interpretation
to an explicit finite nonempty domain model. Include predicate arity and
all true tuples, with remaining tuples declared false **inside this model**,
not in the world. Check the original pre-normalized formulas with a tiny
separate recursively defined evaluator on the model (enumerate quantifier
assignments, direct connective semantics, lexical binding and symbol table).
Model checker validates all domains, variable binding, constants, tuple
arity/ranges, duplicate and unknown entries independently, never calls DPLL.
If model is partial, totalize unassigned atom values deterministically and
verify original formulas; if verification fails, withhold.

This yields genuine countermodels even outside EPR where a bounded model is
found. Bounded failure to find a model is never a refutation.

### 3.2 UNSAT receipt (first slice: EPR only)

Reuse Phase31's equality-free EPR small-model argument: after alpha-renaming
and NNF, no existential under a universal; all existential witnesses can be
fresh constants independent of universals. Nonempty domain and at least one
representative, enough elements for all constants plus existential witnesses;
distinct named elements are a valid satisfiability search construction in
equality-free relational logic (not an asserted identity or unique-name rule).
Universal instances over this domain form a complete propositional problem.
Refusing the non-EPR cases is intentional.

Produce a certificate with:
1. Original canonical IR digest, query branch (P / P∧H / P∧¬H), exact
   alpha-renaming, structural NNF/Skolemization trace with freshness and
   no existential dependency violations.
2. Deterministic ground domain/symbol map and CNF with checked Tseitin
   definitions (including empty And=true, empty Or=false), input-clause
   origin and universal instantiation records.
3. DPLL refutation tree: each deterministic unit propagation references
   an actual clause and its falsified other literals; each branch splits
   one unbound propositional variable into both Boolean possibilities;
   each terminal conflict cites an actual fully false clause. No missing
   branch, unresolved leaf, arbitrary clause, guessed UNSAT or solver-status
   shortcut.
4. A separate checker reconstructs canonical transformation and ground
   encoding via an independent small implementation, checks certificate
   source hashes and structural equivalence/freshness, then replays
   propagation and branches. It does not import solver search or call
   `check/infer/refute`. Pin proof receipt version and resource bounds.
   On disagreement or replay exhaustion, return no verified refutation.

The first slice should restrict accepted inputs to the conservative
EPR criterion above, rather than advertise all decidable FOL. If adopting
the previous 16-constant, 24k Boolean variable, 45k grounding-step and 3M
propagation-scan limits, freeze and expose them. Additional proof-node/byte
bounds mandatory (e.g. 25,000 nodes, 4 MiB receipt). Typed and raw budgets
may be smaller prospectively. Never emit truncated certificate as verified.

Phase31 resolution fallback is deliberately **unverified** in A9e until
there is an independent Skolem-function CNF proof checker with standardization
apart, checked substitutions, occurs checks, exact factor/resolvent verification,
freshness, and empty-clause certificate. Outside EPR, model-backed
underdetermination still possible; UNSAT without certificate is unresolved.
No Franken Lean dependency; Rust checker is independent implementation,
not a Lean theorem proving its soundness. A later permitted Keal/Lean extraction
can formalize specific checker invariants, not natural-language correctness.

## 4. Raw compiler and learning loop

1. **Acquire actual form lattice.** Call `ewt_lexicon_lookup(sentence)` and
   validate exact UTF-8 token offsets and complete nonspace coverage (no
   silent punctuation deletion, typo correction or arbitrary first reading).
   Bounds e.g. 24 tokens, 1,024 bytes each sentence, 16 premises, 8 canonical
   unary symbols, 16 candidate combinations. Lexical form from source must
   have correct POS/lemma/feats; retain distinct readings. Unknown/ambiguous
   nominal morphology withheld, not made a new type automatically.
2. **Build actual copula/nominal structure.** Load `syntax_patterns()` with
   source digest and support IDs; cache projected shapes with integrity
   checks. Require observed `argument_shape` with copular NOUN/ADJ head,
   `nsubj`, `cop`, optionally predicate-attached negative cue.
   Initial fragment admits noun heads only, no context-dependent adjective
   subtyping. Require source-backed `nominal_shape` of subject restrictor
   and predicate noun/determiner; `negative_attachment_candidate` when
   cue present. Include head/children side, relation, UPOS, determiner
   PronType, copula morphological agreement and exact token spans. Validate
   actual patterns with >=2 distinct source documents; where claiming
   complete joint observation require actual intersecting sentence/document
   support, otherwise call it a compositional proposal only.
   Current EWT projection separates `argument_shape` from `nominal_shape`;
   if co-occurrence or determiner-parent attachment cannot be recovered,
   add a deterministic joint copular/quantified pattern trainer using the
   already-exposed pinned EWT TRAIN file only, with new source manifest,
   normalized exposure delta and cold graph digest. Do not inspect DEV/TEST.
3. **Map explicit quantifier/negative operator contract.** For initial
   controlled slice, version a compact supplied mathematical contract
   `controlled_literal_v1` implementing the admitted restricted
   quantifier, implication/conjunction and scoped negation rules. Source
   syntax decides structure; contract decides truth conditions. It is not
   learned. Output exact operator cue and restrictor/scope spans, semantic
   clauses/AST, contract version, source pattern ordinal and supporting
   document/sentence evidence IDs. No implicit unary property entailments
   from adjectives or lexical prior. For unsupported markers/attachments
   return candidate-only or abstain; no lexical rule fallback.
4. **Preserve ambiguity.** Keep all complete admitted syntax/lexical/scope
   interpretations and mark any suppressed due budget. Do not identify
   separate ambiguous senses by common spelling. If raw mode has multiple
   admitted symbolic readings, evaluate complete bounded cross-product,
   with receipts per distinct canonical reading. A consensus formal result
   is only relative to the candidate set and must be marked nonexhaustive
   unless generator has complete fragment guarantee. If readings disagree,
   any is ungrounded, or search truncates, root raw status ambiguous/withheld;
   display verified per-reading conditional reasoning independently. Never
   treat chart score ranking as proof of interpretation. Do not resolve
   an ambiguous premise using its conclusion.
5. **Explicit premises and no world facts.** Input premises become
   hypothetical assumptions only after controlled mode chosen; no
   assertion made to the persistent knowledge graph. Parse and pin the
   whole premise list, including any unsupported sentence. Never drop a
   difficult premise and then call the intended problem consistent;
   no partial-set inference for first slice. Record exact original
   source/question digests and spans with the receipts.
6. **Next acquired semantic layer (A9e.2).** Use A7h/A7e active
   distinguishability methodology rather than assume the supplied contract
   proves language understanding. Define finite explicitly observed worlds,
   typed restrictor/body sets and independently supplied measurement labels
   for raw constructions. Learner enumerates candidate executable formulas
   (universal implication vs existential conjunction; no vs not every;
   complement scope alternatives); active attention chooses world that best
   separates candidates, including empty restrictor, mixed and nonmatching
   entities; reward actual independent prediction, never self-validate using
   solver-generated labels. Store source cue/attachment key, explicit closed
   hypothesis-domain attestation, measurement receipts, versions, competing
   formula eliminations, challenge/revision semantics. Require successful
   disjoint compositions and cold replay before replacing a supplied operator
   contract. Existing A7h Report/Plan operational bindings remain separate.
   A finite test does not establish unrestricted human meaning.

### Raw response shape

```text
{
 schema:"idea-a9e-logic-v1",
 language_status:"controlled_candidate"|"proposed_only"|
    "ambiguous_interpretation"|"unsupported"|"resource_limit",
 formal_status:"entailed"|"refuted"|"underdetermined"|
    "inconsistent_premises"|"unknown_resource_limit"|null,
 premise_candidates:[{source_sha256,span_map,canonical_formula,
                      lexical_evidence,syntax_evidence,operator_contract}],
 conclusion_candidates:[...],
 conditional_alternatives:[{candidate_bundle_sha256,formal_status,
                            checked_receipt_ids}],
 verified_formal_receipts:[{type,request_sha256,certificate,verification}],
 source_pins:{...}, policy_and_budget:{...},
 semantic_correctness_verified:false, interpretation_exhaustive:false,
 world_commitment:false, asserted_world_fact:false, raw_text_persisted:false
}
```

Do not collapse `language_status` and `formal_status` into a single
`true/false` answer. UI distinguishes interpreted text, explicit assumptions,
mathematical proof/model, and missing semantic evidence. A valid proof on an
incorrect interpretation fails a semantic gate.

## 5. Prospective gates (no new corpus required initially)

All authored/development literals, generated source templates, test IDs,
source fragments and normalized text fingerprints enter the cumulative
exposure ledger. Freeze source, binary, graph pins, compiler mode and budgets
before evaluator runs. Historical Phase31/FOLIO and Phase33/SLOG examples are
regression only; prior source metadata has FOLIO leads, but do not assume public
validation is novel. No new corpus for this implementation.

### Gate T0 — formal type and verifier unit tests

- Every AST connective, alpha-renaming, shadowing rejection/normalization,
  scope of quantification and variable/constant collision, arity consistency.
- Empty conjunction/disjunction, nonempty domain, empty restrictor with
  universal true/existential false, nested quantifier outside EPR,
  resource-limit refusal.
- Compare original Phase31 `check/infer` on authored agreed-fragment
  formulas; mismatches adjudicated formally, not hidden by changing test gold.
- Mutate model truth tuple, domain, symbol, binding, constant and digest;
  mutate Skolem witness ID/dependency, CNF literal, Tseitin clause, grounding
  instance, unit justification, branch child, conflict clause, receipt hash.
  Mandatory 100% false-certificate rejection; all valid emitted certificates
  independently replay. No acceptance on checker timeout.
- Verify non-EPR bounded UNSAT cannot be labeled proof. A bounded SAT
  model must pass original formula evaluation.

### Gate T1 — generated formal reasoning (separate frozen evaluation)

Predeclare deterministic generator seeds and type/constant budgets, then a
separate agent builds a disjoint typed set and independent small finite-model
oracle / symbolic proof cases, not using IDEA solver output as gold. For
the initial monadic fragment use independent enumeration of unary truth
types and representative models (each feasible type need only one representative
without equality or distinctness), rather than merely fixed domain of size two.
Make the independent exhaustive-oracle shard tractable: at most three unary
symbols means eight truth types and 255 nonempty type sets; explicit
constant assignments can also be exhaustively enumerated under a separate
small bound. Larger structured cases use independently constructed witnesses
and symbolic proofs, not a purported exhaustive test over infeasible spaces.
Include entailment chains, inverse implications that do not follow, negative
class disjointness, existential witness propagation, empty classes, conjunction
and quantifier polarity, inconsistent premises, no shared predicate, renamed
symbols, order permutations, and resource-limit cases. Hold recipe/gold away
from implementer until freeze. Use exact P and H separately, not supplied gold
labels in runtime. Report each of the five statuses and refusal separately.
Require 100% consistent formal status on supported generated fragment,
100% positive proof and model replay, and zero emitted proof on any malformed
or unverified receipt. Record coverage and resource exhaustion separately;
do not erase difficult cases. Generated formal gate does **not** establish
English understanding.

### Gate L0 — raw compiler development

Author controlled examples of the admitted schemas (all/every/some/no and
predicate `not`), exact UTF-8 spans on unknown Unicode words, morphology
plural/singular variations, repeated class labels, unsupported bare plural,
definite/named/relative/modal/reported clauses, and ambiguous scope.
For every candidate check exact span identity, actual source support and
supplied operator contract provenance. Manually independently compile
the intended gold AST and compare alpha-equivalence; no assumption that
same solver label means same formula. Test syntax source tamper/cold
reload and source version mismatch. Apply the actual Store entry points,
CLI/protocol and web route; compare all physical non-lock files and Store
record map before/after, including unsupported requests, to establish
ephemerality within tested environment. Ensure A9c/A9 reader regressions exact.

### Gate L1 — independent controlled raw composition

Freeze the decoder and symbolic contract first. Separate evaluator authors
fresh controlled natural-language paraphrases and noun vocabulary combinations
without exposing them to compiler implementation. Exact exposure screening
(by normalized full source, constituent sentence and story group) before
run. Do not adapt implemented grammar based on heldout outputs. Score:
- admitted semantic candidate exact alpha-equivalent FOL / structural binding;
- end-to-end logical label accuracy and macro/per-label accuracy;
- unsupported and ambiguity separately, correct abstention vs false proof;
- proof/model receipt replay, exact source spans, no hidden assumptions;
- candidate coverage (%), selective accuracy conditional on answer, overall
  performance with refusals counted as nonanswers, and resource latency.

Initial prospective targets: 100% replay on emitted receipts, zero
false unconditional statuses for corrupted/ambiguous/out-of-fragment
inputs, >=95% exact AST+label on *admitted defined controlled fragment*,
and >=80% coverage of that independently specified fragment. Separately
report broad out-of-fragment abstention; don't count rejection as correct
logical unknown. If thresholds fail, document failure then specify next
new decoder and new frozen independent set rather than tune against gate.

### Gate L2 — future genuinely independent human logical language

Only after a distinct source/rights qualification and preregistration. The
existing project A7-EVALUATION plan identifies FOLIO-like tasks, but Phase31
already used related human data for source learning/evaluation; therefore
do **not** fetch validation/test again and call it novel. Any subsequent
eligible corpus must be screened for all prior exposure groups and matched
to explicitly supported populations. Freeze before retrieval; runtime gets
raw premises and conclusion only, never formal gold/answer label. Keep
gold in isolated scorer. Compare FOL semantic translation independently
from logical proof validity, publish full denominators and ambiguity.
Until then the app is a bounded controlled English reasoning prototype.

## 6. Implementation order / acceptance handoff

1. New IR + pure explicit checker module and typed Store API (T0/T1).
2. Actual acquired lexical/syntax copular candidate builder with source
   receipts and controlled logic contract (L0). If no joint source evidence,
   train additional syntax patterns from existing exposed TRAIN only;
   do not fallback to ungrounded grammar. Keep contract acquisition separate.
3. Raw multi-premise service with all-candidate consensus, exact span and
   cold/integrity checks, no persistence. Validate A9 regression + L1.
4. Add optional positive Phase33 AST source adapter, later verified
   resolution extension and active scope/quantifier acquisition with
   challenge support. Stage these behind separate gates; no unsupported
   inference flattening.

Deliver source-only modules, documentation, public reproducible formal
generator/proof checker and authored fixture; private raw source/exposure
ledger and evaluation evidence as appropriate. Record exact code/artifact
SHA256, stable recipe, compiler/checker provenance, metrics with denominators,
physical DB integrity result and explicit remaining limitations.

**Honest milestone:** IDEA can take a bounded declared reading of English
statements, compile actual source-supported syntactic candidates into explicit
hypothetical logical formulas, and give independently checkable entailment,
refutation or dual countermodel evidence. It does not yet know arbitrary
English truth, resolve every semantic sense, reason about all quantified
event structures, or prove that its supplied language semantics are correct.
