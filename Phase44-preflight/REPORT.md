# Phase 44 — Grounded real-world graph transfer

**All five preregistered gates passed in their stated scope.** The evaluation is GQA v1.2 generated English questions grounded in human-crowdsourced real-world scene graphs, not human-written English or raw visual perception. We do not claim unrestricted comprehension. The same weight-free program architecture now runs over named objects, attributes and directed relationships rather than just a small geometric vocabulary.

## Independent result

Official balanced validation member, held out from training and parser development. 132,062 questions / 10,234 scenes in the source member; fixed image SHA sample selected 27,168 questions. Strict earlier exposure filter excluded 13,694 known question strings and 43 sample duplicates, leaving **13,431 fresh distinct question strings in 1,871 scenes**. All earlier phase fingerprints and complete GQA balanced train member text/IDs were used for novelty filtering; all official val member text/IDs have now been added to the cumulative ledger. No gold semantic program, annotation ID, or question-answer pointer is used by the executable parser.

| Configuration | Correct / answered | Answer precision | Answer coverage | Correct overall |
|---|---:|---:|---:|---:|
| Learned graph + traversal | 4,720 / 4,833 | **97.66%** | **35.98%** | **35.14%** |
| Literal traversal, same learned kinds | 4,688 / 4,801 | 97.65% | 35.75% | 34.90% |
| Learned traversal, no learned kinds | 3,646 / 3,768 | 96.76% | 28.05% | 27.15% |
| No traversal or kind learning | 3,626 / 3,748 | 96.74% | 27.91% | 27.00% |

Full learner gains **1,094 more exact answers** over the combined no-learning control on the same scenes (+8.15 percentage points overall, +8.08 points coverage), 1,074 more over the no-kind-learning control, and 32 more over literal traversal. It parsed 6,684 questions (49.77%), leaving 1,851 parsed but unanswered; 6,747 unparsed. The dominant remaining coverage problem is still parsing or determinate execution, not confidence adjustment. These are generated GQA questions and are not directly comparable to Phase43's human-worded precision.

## What was actually learned

- 165 provisional category/name graph edges from 1,967 distinct type-scene evidence records: answer-derived proposals from raw human-readable category heads and observed object names, at least two distinct scenes per accepted edge. They are evidence-backed hypotheses, not logically proven universal categories.
- Nine accepted traversal programs after 847 discriminating scene records and 4,258 independently checked candidate outcomes; seven reconfirm the supplied literal direction/edge reading. Two actually add new lexical surfaces, **wear** and **wears** -> **wearing**, rather than accepting a frequency score. 48 candidate decisions were independently recomputed.
- The actual prior Phase43 Grafeo graph was read to recover the learned GapAware/Previous/Restrict/FollowingPredicate rule. Size aliases are usable only in compatible observed context; toy-world shape/material aliases are not imported as universal.
- Cold Grafeo graph digest 8a1e5bb477c1f5d6696c4a8758bbdafa5c666e87041d69f1bda997ee36ba827f; actual typed nodes and IS_KIND_OF_CANDIDATE relationships independently recovered from database. Graph and prior unchanged after final evaluation; a second cold process reproduced the entire test report byte-for-byte. No neural parameters, no classic LLM. Supplied grammar, typed attribute vocabulary, candidate families and observed scene labels remain substantial priors.

## Execution and independent semantic checks

All 13,431 predictions were independently reconstructed by the Python relational interpreter from emitted executable queries and observed graphs. 8,666 programs, 4,911 calls involving accepted traversal operators (including literal confirmations), and 1,086 uses of relative attachment. Raw question and scene are the only parser input. The original source reports 6,682/6,684 parsed queries have a matching reference terminal operation family; this does not prove complete semantic equivalence. The official released v1.2 relation argument format (target,label,s/o (ID)) differs from the published schema example; preregistered reference evaluation returned no parseable relation directions. An evaluator-only schema correction (no change to frozen learner or predictions) found **4,365/4,522** relation-bearing parsed cases with an exact relation-label multiset, also matching the supported direction convention where relate steps can be compared. Relation choice or unmapped formats would be excluded rather than guessed. Label overlap can admit explicit operator unions and is not unique-program equivalence. Both original and corrected evaluator outputs retained.

Controlled post-freeze diagnostics: **42/49** exact results (85.71%), including all **4/4** intended missing/ambiguous property-reference abstentions. Independently authored interventions show correct changes after removing real directed edges, changing colors, and retaining irrelevant object changes. Failures are explicit: two left-of cases abstained because token split permitted an alternative absolute-side plus of reading; a reversed near edge failed intended symmetry; all four unsupplied hold base-verb cases abstained. No post-test grammar modification.

## Five preregistered gates

1. Fresh held-out evaluation >=1,000 questions/100 scenes; all source, freeze and exposure checks passed: 13,431 / 1,871.
2. >=85% answered exact accuracy, >=35% coverage, >=29.75% correct overall: **97.66%, 35.98%, 35.14%**.
3. >=2 newly acquired relation surfaces, >=50 category graph edges, >=50 exact answers over no-kind ablation, precision loss <=3pp: **2, 165, +1,074, +0.90pp**.
4. Independent interpreter matches all emitted outcomes and training decisions, graph cold reconstruction and full Rust suite: **72 native tests**, all independent checks passed.
5. Controlled intervention >=80% incl. abstention and all missing/ambiguous property cases abstain: **85.71%; 4/4**.

## Data provenance and limitations

GQA: Drew A. Hudson and Christopher D. Manning, *GQA: A New Dataset for Real-World Visual Reasoning and Compositional Question Answering* (CVPR 2019). [Paper](https://cs.stanford.edu/people/dorarad/gqa/gqaPaper.pdf), [official v1.2 source and schema](https://cs.stanford.edu/people/dorarad/gqa/download.html), [dataset purpose](https://cs.stanford.edu/~dorarad/gqa/about.html). Official question v1.2 archive, locked ETag and CRC; only balanced train and post-freeze balanced validation members read. Scene archive exact source SHA. Raw annotation samples, images (none fetched), graph memory/evidence and cumulative ledger excluded from public source publication. Publicly available archive readmes do not state a data license, so raw annotation files are kept in private research storage. Source authored locally and public only under user authorization.

This remains a bounded and largely supplied grammar. We accept categorical labels in observed scene graphs, not visual recognition from pixels. The finite property vocabulary, observed-object labels, relation candidates, grammar AST constructors and bounding-box left/center/right thresholds are provided, not learned. Benchmark closed-world interpretation permits a negative verify/existence when an observed graph omits an edge or attribute; it cannot establish that the real world lacks that fact. Unknown definite references or disagreement among legal readings abstains. Root family and relation overlap are descriptive; accuracy alone does not establish semantic truth. Neural networks are not used; the dominant future task is learning productive syntax and abstract concepts and testing independently human-authored language.

Next: distinct Phase45 grammar-acquisition experiment with active discriminating observations, all Boolean truth functions as executable candidates rather than an imposed English token mapping, shared reference/attribute slot induction and incomplete observations. Use already-exposed Cornell NLVR human-language material only for development: all official splits were previously used in Phases40–41, so no independent claim. A new separately licensed, strictly novel human-language test or independent synthetic controlled test must be frozen before access. No Phase44 val tuning. See Phase45 preflight plan.
