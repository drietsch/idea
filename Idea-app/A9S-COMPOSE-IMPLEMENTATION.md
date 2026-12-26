# A9s — composition over exact lexical syntax classes

A9s is an opt-in compositor distinct from frozen A9r. A9r bounded each span at
eight exact lexical evidence readings, so multiple provenance records for the
same exact syntactic reading could consume the ambiguity budget. A9s retains
that fixed bound over **eight distinct syntax classes**, grouping only exact
field equality of raw span, surface, lemma (and its digest), UPOS, XPOS and
the entire morphological feature map. This is a syntactic quotient, not word
sense disambiguation, semantic equivalence, embedding similarity or weights.
No lexical source record is deleted or replaced by a chosen representative.

## Search and complete evidence

`Rust-Research/src/idea/a9s_compose.rs` preserves A9r's explicit fragment
joins, exact root and directed edge coverage, complete basic child-star
closure (including direction, adjacency and multiplicity), protected cues,
all competing tokenization paths and resource/refusal logic. The original
`a9r_compose.rs` is unchanged. Before search, A9s independently checks the
provided exact lexical partition using the quotient's pure verification
function. The live application separately replays the original A9r lexical
lattice against the registered source; the pure composer does not authenticate
an external source by a digest alone.

The pure API is `a9s_compose::compose_finite(catalog,lattice,raw_text,limits)`.
`ComposeResult` schema `idea-a9s-compose-v1` pins the exact quotient receipt,
original lexical-lattice receipt, source bytes, fragment catalogue, declared
limits and actual deterministic work counters. Tree identity is the exact
serde-serialized `Tree{span_indices,class_ids,root,edges}`, SHA-256 prefixed
`a9sc-`. Fragment instance mappings refer to exact class IDs at selected
path-local vertices, rather than one arbitrary evidence ID. All typed source
fragments, including nonreusable alternatives, are considered; no scoring or
frequency preference chooses a parse.

Each candidate preserves all exactly compatible diagnostic placements and a
separate reusable/admitted proof subset. Its `class_evidence` is aligned with
the complete selected tokenization path, giving every global lattice span
index, exact class ID, **all** original member IDs and all admitted member IDs.
The embedded original source lattice retains the complete provenance records
and weak/strong distinctions for those IDs. A class is admitted only if at
least one original member is admitted. Identical exact syntax with different
provenance no longer creates different candidate trees; a genuinely different
weak-only syntax class remains a separate competitor whenever it supports a
complete tree. A unique weak-only candidate is unadmitted. Weak and reusable
wrapper analyses remain unresolved and block conditional admission, as does
an alternate exact tokenization with unresolved lexical inventory.

The fixed proof-reference cap now charges every diagnostic/admitting placement
reference and every member/admitted-member ID reference in all output candidates.
No class evidence is truncated. Other A9r bounds remain unchanged, including
16 path-local tokens, 4,096 placed instances, 65,536 search states/mapping/join
trials, 128 complete candidates, 4,096 total proof references and 1,000,000
catalogue examinations. A ninth distinct class on a span preserves the
complete quotient/source receipt but causes resource abstention before search.
The parser returns no truncated complete candidate set on any cap. Syntax
candidate status remains `syntax_candidate_requires_independent_verification`;
the separately implemented verifier must establish exact proof/candidate-set
coverage and exhaustion before any unique syntax admission.

## Predeclared authored mechanics tests

Five new pure tests reuse the prior invented `XevYul zix` raw text and source
typed fragments with fabricated, explicitly test-only provenance. They check:

* Twelve original provenance members of one exact class (one admitted):
  A9r's eight-reading cap refuses, while A9s should form exactly one candidate
  with every member ID preserved, complete proof and deterministic output;
  a smaller proof cap must refuse rather than omit member evidence.
* A genuinely distinct weak syntax class with the same POS remains a complete
  competing alternative; an all-weak identical class remains unadmitted.
* Nine distinct exact classes preserve the complete quotient but refuse search.
* Tampering with class membership or asserting semantic equivalence refuses
  before search.
* A complete merged-token parse does not suppress the competing orthographic
  tokenization whose lexical inventory is unresolved.

These are operational controls, not evidence of English or human semantics.
Native and actual application results must be reported separately after the
shared build, independent verifier and source replay. No new corpus or raw
human source was accessed by this compositor task; independent evaluation
remains separate from all authored development.
