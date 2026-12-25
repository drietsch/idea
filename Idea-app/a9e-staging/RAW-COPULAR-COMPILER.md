# A9e controlled raw copular compiler

Implementation: `Rust-Research/src/idea/a9_logic_english.rs`. This is a conservative conditional candidate compiler for a deliberately narrow fragment, not a general English parser or a learned semantic operator.

## Interface

`Store::a9e_logic_compile_english(&self, premises: Vec<String>, conclusion: &str) -> Res<Value>` is read-only. An empty premise list is valid for a single-sentence proposal. The response exposes `premise_candidates` and `conclusion_candidates`, a raw-source SHA-256 per sentence, every base token span, supported lexical and projected syntax receipts, and either `typed_request` with the exact `idea-a9e-typed-v1` schema or null. It declines to compile the entire request if any sentence is unsupported, ambiguous, or resource-limited; it does not drop a premise. The separate interface controls actual proof/model inference and defaults to proposal-only.

An admitted conditional formula assumes local same-lemma common-noun inflections are co-read as one unary class; exact noun lemma, POS, full morphology, source form, and UTF-8 occurrences remain in the symbol-reading map. This assumption does not resolve word senses. No synonyms, hypernyms, graph facts, class-existence axioms, names, or equality/identity assumptions are imported.

## Actual source-backed restrictions

- The registered EWT lexical lookup is checked for its exact input, source and world-commitment flags; all orthographic spans must cover the nonspace UTF-8 input without overlap or omission. Base token readings are retained by exact lemma, POS, XPOS and full feature map, combining distinct observed casing forms for identical readings. Wrappers and attested merged alternatives are withheld.
- The verified EWT syntax cache must contain independently reusable (at least two distinct source documents) **exact morphology** projections for all of the copular argument, subject nominal and predicate nominal shapes. For standalone predicate negation it must also contain the exact negative-cue-to-predicate attachment candidate. No hardcoded syntactic subject-to-Agent mapping.
- Morphology classes use the 13 feature keys from the existing EWT source trainer. The allowed surface envelope is deliberately supplied, present tense only. Only common nouns in explicit quantifier clauses, with appropriate singular/plural subject/copula/complement agreement, and an indefinite predicate article for singular complements, are admitted. An optional final literal period is preserved with lexical evidence. Bare plurals as subjects, bare singular or collective/mass coercions, adjectives, names, definites, modal/aspect, quotations, coordination, relatives and report/plan clauses are outside the fragment.
- Source patterns are projected component evidence, not a complete observed syntactic parse. A reported intersection of source sentence IDs does not establish that the components came from the same dependency instance; `joint_dependency_instance_verified=false` is never changed. The compiler constructs a bounded compositional candidate, not an exhaustive ambiguity lattice.
- Every compatible complete admitted morphological reading is considered up to the bounded search. Different exact noun readings or different controlled formulas are withheld rather than ranked. If all surviving complete independently reusable alternatives yield exactly the same canonical formula **and exact noun readings/spans**, a conditional symbolic consensus is allowed, but all distinct function-word/syntax witnesses are retained and no syntax candidate is selected. If even one surviving complete candidate lacks two independent lexical source documents, withhold. A literal terminal period admits only its sentence-boundary PUNCT XPOS `.` reading; a conflicting external POS in a fixed construction is not standalone slot evidence. The output supplies pattern ordinals, exact patterns, counts, representative already-hashed source document/sentence IDs and support digests, immutable prior pins, lexical slot counts and first missing projected-syntax component counts. No external lookup.

## Supplied formal contract (not acquired)

The admitted constructions are:

| Operator | Conditional truth condition |
|---|---|
| every / all / each | ∀x (P(x) → Q(x)) |
| some | ∃x (P(x) ∧ Q(x)) |
| no | ∀x (P(x) → ¬Q(x)) |
| some + predicate-attached not | ∃x (P(x) ∧ ¬Q(x)) |

This mapping is **supplied** by `controlled_literal_v1`. Universals have no existential import. Universal + not and negative-determiner + not are withheld because attachment alone cannot establish semantic scope; initial not-every and other scope forms are not compiled. A formal proof checks the selected typed formula only, not the correspondence between English and the formula. Lexical sense and semantic correctness remain unverified. No world facts are committed.

Bounds: at most 16 premises, 1024 bytes and 24 tokens per sentence, 512 lexical combinations and 16 complete candidates per sentence, 8 unary predicates per accepted bundle. All limits explicitly withhold; no truncated candidate set is treated as decisive.

## Development exposure and verification

Unit tests in the module use **synthetic source evidence**: they check exact formula structures, shared symbolic lemma mapping across number forms, negative attachment requirements, sparse evidence rejection, alternative lexical reading rejection, whole-request withholding, complete whitespace/byte spans and malformed offset rejection. They must not be reported as actual learned EWT support or independent corpus evaluation.

Exact authored source texts are recorded in the accompanying exposure delta. The first actual registered-prior smoke withheld all 10 authored controls (4 had complete projected structure but competing grammatical readings and/or sparse lexical support). Those results remain separately recorded; the second prospective engineering pass excludes incompatible terminal-boundary and externally functioning multiword annotations and permits explicit controlled symbolic consensus only when all surviving alternatives have identical formulas, noun readings and sufficient support. No independent document threshold is lowered. Six further common-noun development controls are separately exposed. An abstention on a grammatically reasonable authored sentence is a valid result when acquired source projections are insufficient; do not substitute invented grammar to make fixture scores look better.
