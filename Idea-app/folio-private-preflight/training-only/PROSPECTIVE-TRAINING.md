# FOLIO TRAIN-only explicit semantic grammar acquisition (not implemented in IDEA yet)

## Status and source boundaries

FOLIO v0 R1 independent validation qualification: 204 official raw rows,
127 structurally parsed; all 127 exact raw-text exposure matches (125
raw-only, 2 raw+gold); 77 annotation/schema failures (67 unknown_label,
10 nonaligned premises). No eligible heldout rows, zero candidate calls,
no independent score, no training. This is a separate **training-only**
prospective direction, not remediation of that evaluation result.

Exact official train JSONL metadata:
- repository Yale-LILY/FOLIO, commit
  `5d7bb84c7edab3fb358e057d2807f19cf5cf5e2d`
- path `data/v0.0/folio-train.jsonl`, Git blob
  `6b199ee52af24a6e74fda22f87760a8647c9dbbd`, 787,496 bytes
- same official CC BY-SA 4.0 dataset grant; author paper §3.1 describes
  expert-authored stories from source topics and abstract logical templates.
  Private learning experiment only, exact original license/author citation,
  no raw text, derivation-bearing annotations, or pre-trained private graph
  released publicly without separate license/provenance review.
- no train body downloaded, no actual training or candidate inference run.
- official validation bytes remain reserved, never train on them, never use
  their labels/formulas as teacher, never evaluate on them after any access.
  No v2 or test retrieval. No corpus-specific grammar modification after body
  inspection until explicit prospective new phase.

Prior independent qualification exposure artifact retained:
`graph-tools/a10b-root/folio-v0-private-r1/custody/PRIVATE-POSTCAMPAIGN-EXPOSURE.json`,
SHA-256 `0f0eab7ca5063a0e95d59dca4bf75fd8bf9440cf271dd0e14b4f8ba92198822d`.
Use in SQuALL and any new independent evaluation exposure screening. Do not
include the new FOLIO train body in this reserved validation file or use
validation to select successful grammar rules. The recorded raw-exposure
conflict means FOLIO validation is not a suitable future independent gate.

## T0 custody, split integrity and a priori finite scope

Root separately authorizes/freeze train-only acquisition: exact byte size,
Git SHA envelope and new SHA-256, full candidate source and original clean
private Grafeo generation, isolated teacher/custodian source, grammar/token
parser source and caps, validation exposure digest, source license notice,
rights, evaluation protocols. Verify exact train blob without any other
train/test/validation body fetch. Custodian only sees raw annotation pairs;
learner sees only qualified aligned sentence/formula receipts (never dataset
truth label; except source-custody label validation accounting if necessary).
No synthetic fixture derived from official rows. Do not search exact source
sentences in external services. No protected raw trained material public.

First train-only custody census all raw rows and five-field schema; training
file shape not yet verified (do not assume validation shape. Unknown carrier
is a schema refusal). For each row require exact ordered raw premise→gold
formula count, strict UTF-8/duplicate keys, exact original conclusion→formula.
Example outcomes not teacher truth. A sentence may be hypothetical/false;
we learn how the annotation represents it, not whether it is world fact.

Train group proxies as validation remediation: normalized complete unordered
premise set + shared normalized nontrivial exact sentence transitive closure,
duplicate exact normalized question conflict quarantine. No unavailable
official story/category inference. Against existing R1 reserved validation
hashes, screen *every* raw sentence/document, normalized NFC/NFKC casefold
spaced, compact and alnum variants; exact match in **any** linked training
component excludes entire component. This excludes every exact source-text
overlap even when the validation row was malformed gold. Custodian verifies
all 204 reserved row strings included in prior hash-only artifact from its
own already-held bytes, may generate additional exact normalized premise-set
fingerprints privately if needed, never show data/labels to learner. Maintain
total exclusions and group closure; no train/validation pair leakage. Do not
claim paraphrase/source-family novelty beyond exact recorded content. No
training uses official validation-formula information to decide rule success.

Privacy: use prospective F0R contact-like pattern scan on train raw utterances,
quarantine entire linked component before gold/learner execution. Source
rights unresolved rows/components fingerprint custody only. Preserve data at
0700 and receipts private, raw protected text not returned in progress output.

## T1 bounded independent explicit learning prototype

`frame_grammar.py` is newly authored test-only Python prototype; no data
import, no actual IDEA Store execution and no external dependency beyond the
already independently authored monadic parser. It demonstrates principled
typed slot anti-unification, not a complete grammar. Rules are explicit
symbolic objects:
- Orthographic relation between annotation predicate/constant name and every
  literal raw token occurrence (casefold, underscore/CamelCase split only).
  This is source spelling alignment, not proof of lexical sense. No synonyms,
  inflection guessing, inferred entity truth, role weights, neural network,
  smoothing, frequency scores, ranker or selection from uncertain matches.
- Preserve all exact occurrences and their spans; missing or overlapping
  name alignments refuse. Variables alpha-normalized to de Bruijn indices;
  only unary predicates and explicitly named ground constants accepted at
  this stage; same parser restrictions as previous monadic oracle. Each
  distinct aligned symbol gets typed predicate/constant slot by first mention
  order; repeated occurrence keeps same symbol slot, preserving equality of
  references at literal symbol level. The AST uses slots, not training names.
- Anti-unify exact literal token frame and typed AST shape across independent
  training groups. Same frame with any distinct admitted AST is a conflict,
  not positive-vote selection. Every raw alternative and source receipt/group
  retained. Promote only at least two distinct group proxies, and every slot
  differing lexical instantiations across groups. These are boolean
  prerequisites, not learned weights. One group repeated 1,000 times cannot
  promote. This is a limited **whole-sentence template learner**, not yet
  recursive semantic grammar or unrestricted language.
- Runtime enumerate every compatible active/provisional/conflicting frame
  and every exact lexical slot binding. A relevant unresolved/conflicting
  frame blocks; different admitted AST outputs block; none refuse. Identical
  instantiated AST across complete candidates allows conditional literal
  proposal, never a world claim. Lexical symbol output local literal phrase,
  not a globally unified sense. The correct interpretation depends on supplied
  formal annotation and caller's controlled literal contract.
- Fixed bounded prototype: 1024 raw bytes, 32 tokens, 8 symbols, 256 literal
  alignment occurrences, 8192 source receipts, 256 rule frames, at most 64
  distinct templates/frame, 4096 match states/frame. On cap return unsupported
  or refuse without using incomplete inventory. Production solver must use
  aggregate global work/memory receipts and exact generation bounds.

Six authored tests: unseen compositions of two learned reusable frames,
literal unknowns/unsupported construction refusals, failed partial inventory blocked, contradictory frame
blocked, identical-group repetition unable to promote, omitted/overlapping
literal alignment rejected, repeated-symbol identity preserved. No actual
source performance or human data competence is asserted.

## T2 actual acquisition protocol (future freeze; not executed)

A separate custodian+learner implementation, staged then integrated into Rust:
1. Qualify and seal every exact train row/group, all validation-overlap,
   privacy/source/schema/annotation/fragment/resource exclusions. Flatten only
   admitted premise/conclusion alignment pairs; deduplicate exact pair per group,
   preserve conflict pairs and receipt IDs, no label injection. Freeze full
   eligible denominator and exact source commitments. Training can use previously
   exposed text (it is training); never count it as evaluation.
2. Enumerate typed semantic alignment candidates before selecting anything.
   If raw surface/gold orthographic name alignment fails, preserve unresolved
   example. Do not weaken gold, replace unknown annotation operators, inject
   missing constants, infer quantifier scope from label, or teach world truth.
   Prospectively freeze any future morphology rule inventory independently;
   current literal alignment may have low coverage. Gold annotations with
   multiple predicates/constants or n-ary roles outside fragment withheld.
3. Build append-only typed grammar rule records keyed by exact typed slot
   token/AST signature. Source evidence edge links group proxy, raw span,
   exact annotation/compiler source hash, role arity, derivation, restrictions,
   alternative and contradiction records. Grafeo persists separate
   `semantic_annotation_prior` namespace; no world/action policy authority.
   Distinct syntax alternatives preserved. Label values not passed to engine.
4. Promotion requires exhaustive compatible alternative inventory, explicit
   independent group support and slot-instantiation diversity, exact replay
   of every structurally applicable qualified train pair. If incompatible
   formulas for same frame, no activation. If a positive rule matches another
   qualified training raw sentence whose annotation is incompatible (under
   independently established predicate mapping), block all affected rule
   candidates. No best-score or post-hoc exception. Train replay success
   reports only reconstruction/coverage, not heldout.
5. Next scoped grammar induction: factor learned frames into typed
   contiguous constituents only where exact token-span partition and FOL AST
   subtree identity across groups permit unambiguous decomposition. Enumerate
   all bounded partition/role assignments, include rejected alternatives.
   Generalize with typed AST anti-unification, capture-avoiding substitution,
   exact argument binding, variable scope, multiword lexical spans, recursive
   compositional rules. Validate recursive derivations under explicit depth,
   candidate/work caps with independent AST interpreter and alpha-equivalence
   checking. Promotion still contingent on complete structural alternatives
   and consistency, not likelihood. This is not implemented in the prototype.
6. Runtime read-only raw proposal API returns complete candidate ASTs,
   provenance and refusal reasons; independent formal checker verifies
   consequences *conditional on hypotheses*, not correctness of English or
   external truth. Ambiguous scopes/referents/contradictions request
   clarification, not silently choose parse. Separate lifecycle for learning
   new evidence-backed world concepts and eventually understanding Rust code.

## T3 prospective independent evaluation

Before execution, pin a fresh independent legal corpus/license/version/group
split with exact exposure through FOLIO train+validation, no self-evaluation.
Source-only authored withheld compositions can test typed grammar reuse and
counterexamples, but must be separately marked synthetic. Independently
check formula equivalence in declared fragment under fixed documented
predicate/constant mapping; benchmark entailment label alone insufficient.
Keep all eligible raw inputs in denominator, unknown/unresolved/cap failures
not removed, report exact label/AST agreement, precision, coverage, all-case
accuracy, complete group and clause/operator breakdown. No tuning on this set.
SQuALL is a separate SQL/semantic qualification, not evidence FOLIO grammar
works. Ambition to fully understand English still requires independently
grounded broad linguistic competence across entities, ambiguity, abstraction,
events, discourse, syntax and semantics; no claim of completion from T2.
