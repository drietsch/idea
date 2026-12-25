# Phase41 — Recursive grammar replaces whole-sentence template learning
Four of five gates passed. Coverage narrowly missed the 40% gate by two answers.

## Architectural change
The new Rust compiler gives raw English a recursive typed AST instead of looking up a previously learned sentence template. Quantifiers, attributes, object sets, box/tower scopes, local predicates, conjunction/disjunction and negation are executable. It evaluates exact-cardinality and lower-bounded interpretations of ambiguous plain numerals and abstains if they disagree. No neural or statistical semantic ranking, no LLM, no sentence-template retrieval. 
The formal grammar and lexical aliases are explicitly supplied in code; not claimed to be discovered from the corpus. Crucially, Phase39's actual learned relation programs are now loaded from the persistent Grafeo graph, bound to contextual spatial measurements, and called by the new AST interpreter. Right/below reverse prior learned left/above arguments. Contact/tower/region predicates remain supplied; integer center/area representations are explicit. Past graph files remained byte-identical.
Source: Cornell NLVR v1.0, [public corpus](https://github.com/lil-lab/nlvr/tree/master/nlvr), human-written statements and synthetic structured scenes under CC-BY-4.0. No images, no external model. Development-only comparison: strict 266/287, lower 263/287, consensus 263/284 on 539 novel development examples. Consensus chosen before test to retain explicit ambiguity.

## Independent hidden split
After preregistration, source, executable, graph, protocol, and independent evaluator freeze, fetch the separately published hidden split. Of 985 rows, 514 (141 distinct human sentences) are novel relative to the cumulative previous text/ID ledger. 
- 190/204 answered correctly, **93.14% precision**, **39.69% coverage**, **36.96% overall correct**. 210 parsed; six abstentions from divergent cardinal interpretations, 304 unparsed.
- All rows including earlier-exposed sentences: 553/570 answered correct, 97.02% precision, 57.87% coverage. This is not the independent novelty result.
- Phase40's previous separate held-out assessment had 4.58% coverage and 4.58% overall; Phase41 uses a different independent split, so this is not paired improvement measurement.
- Independent Python AST executor confirmed all 514 outputs, 321 emitted candidate programs, including 23 uses of learned Phase39 spatial relations. Native parser test passed; repeated cold Grafeo results byte-identical; freeze valid. 
- Gates passed for novelty size, overall, independent procedure reuse, and cold recovery; the combined precision/coverage gate missed only the coverage threshold (204 answers vs 206 required).

## Remaining limitation
310 human-labeled examples in a modest visual-world domain remain unsupported or unresolved. This demonstrates that recursive grammar materially expands coverage without statistical semantic weights. The grammar is still hand-specified. Future work should expand typed grammar coverage via counterexamples, induce compositional constructions from evidence instead of hand-authoring an encyclopedia, add true grounding beyond structured scenes, and verify on new independent corpora. Do not equate this with unrestricted English understanding.
